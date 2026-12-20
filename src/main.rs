mod comm_error;
mod device_communication;
mod driver_constants;
mod packet;
mod rgb;

use comm_error::CommError;
use device_communication::DeviceCommunication;
use packet::Packet;
use rgb::Rgb;
use std::thread;
use std::time::Duration;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LightingMode {
    LedOff = 0,
    Static,
    SingleOn,
    SingleOff,
    Glittering,
    Falling,
    Colourful,
    Breath,
    Spectrum,
    Outward,
    Scrolling,
    Rolling,
    Rotating,
    Explode,
    Launch,
    Ripples,
    Flowing,
    Pulsating,
    Tilt,
    Shuttle,
}

struct LightSpec {
    mode: LightingMode,
    rgb: Rgb,
    brightness: u8,
    speed: u8,
    direction: u8,
    colourful: bool,
}

fn set_lighting(device: &DeviceCommunication, spec: &LightSpec) -> Result<(), CommError> {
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
    device.confirm_packet(&Packet::new_with(0x18, None))?;
    device.confirm_packet(&Packet::new_with(0x13, Some(1)))?;

    device.send_packet(&packet, None)?;

    // source reference doesnt state why these sleep durations
    // assuming to give usb transfer/firmware processing some time 
    thread::sleep(Duration::from_millis(40));

    device.confirm_packet(&Packet::new_with(0x02, None))?;
    device.confirm_packet(&Packet::new_with(0xF0, None))?;

    return Ok(());
}

fn main() -> Result<(), CommError> {
    let keyboard = match DeviceCommunication::new() {
        Ok(comms) => comms,
        Err(e) => {
            eprintln!("Failed to connect to keyboard: {e}");
            std::process::exit(1);
        }
    };

    let spec = LightSpec {
        mode: LightingMode::Glittering,
        rgb: Rgb::RED,
        brightness: 3,
        speed: 3,
        direction: 0,
        colourful: false,
    };

    set_lighting(&keyboard, &spec)?;

    return Ok(());
}
