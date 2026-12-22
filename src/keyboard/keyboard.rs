use super::layout::Layout;
use super::live::{Frame, RestoreOnDrop, Tick};
use crate::keyboard::layout;
use crate::transport::{CommError, HidTransport, Packet};
use crate::{LightSpec, LightingMode};
use std::ops::ControlFlow;
use std::thread;
use std::time::{Duration, Instant};

pub struct Keyboard {
    transport: HidTransport,
    layout: Layout,
}

impl Keyboard {
    pub fn connect() -> Result<Self, CommError> {
        return Ok(Self {
            transport: HidTransport::open()?,
            layout: Layout::new(),
        });
    }

    pub fn layout(&self) -> &Layout {
        return &self.layout;
    }
    
    pub fn set_lighting(&self, spec: &LightSpec) -> Result<(), CommError> {
        let mut packet = Packet::new();

        // set mode
        packet.write_byte(0, spec.mode as u8);

        if spec.mode != LightingMode::LedOff {
            // set rgb values
            packet.write_bytes(1..4, &spec.rgb.to_bytes());

            // set colourful mode
            packet.write_byte(8, spec.colourful as u8);

            // set lighting modifiers
            packet.write_bytes(9..12, &[spec.brightness, spec.speed, spec.direction]);
        }

        // end of packet
        packet.write_end(14);

        // send packet to keyboard
        self.transport
            .confirm_packet(&Packet::new_with(0x18, None))?;
        self.transport
            .confirm_packet(&Packet::new_with(0x13, Some(1)))?;

        self.transport.send_packet(&packet, None)?;

        // source reference doesnt state why these sleep durations
        // assuming to give usb transfer/firmware processing some time
        thread::sleep(Duration::from_millis(40));

        self.transport
            .confirm_packet(&Packet::new_with(0x02, None))?;
        self.transport
            .confirm_packet(&Packet::new_with(0xF0, None))?;

        return Ok(());
    }

    pub fn live_lighting<F>(&self, restore: &LightSpec, mut next: F) -> Result<(), CommError>
    where
        F: FnMut(&mut Frame<'_>, Tick) -> ControlFlow<()>,
    {
        self.transport.live_begin()?;

        let guard = RestoreOnDrop {
            keyboard: self,
            spec: restore,
            armed: true,
        };
        let mut frame = Frame::new(&self.layout);
        let start = Instant::now();
        let mut index: u64 = 0;

        let result = loop {
            let tick = Tick {
                index,
                elapsed: start.elapsed(),
            };

            if next(&mut frame, tick).is_break() {
                break Ok(());
            }
            if let Err(e) = self.transport.live_frame(&frame.encode()) {
                break Err(e);
            }

            index += 1;
        };

        // a failed frame takes priority over a failed restore
        let restored = guard.finish();
        return result.and(restored);
    }
}
