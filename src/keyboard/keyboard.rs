use super::Layout;
use crate::rgb::Rgb;
use crate::transport::{CommError, HidTransport, Packet};
use crate::{LightSpec, LightingMode};
use std::collections::HashMap;
use std::thread;
use std::time::Duration;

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

    pub fn live_begin(&self) -> Result<(), CommError> {
        return self.transport.live_begin();
    }

    pub fn live_frame(&self, colors: &HashMap<u8, Rgb>) -> Result<(), CommError> {
        return self.transport.live_frame(&self.layout.led_order(), &colors);
    }
}
