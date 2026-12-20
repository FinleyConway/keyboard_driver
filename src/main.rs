use std::ops::Range;
use std::thread;
use std::time::Duration;

use hidapi::{HidApi, HidDevice, HidError};

mod driver_constants;
use driver_constants::{COMMAND_LENGTH, PRODUCT_ID, VENDOR_ID, WIRED_COMMAND_USAGE_PAGE};

struct DeviceCommunication {
    device: HidDevice,
}

impl DeviceCommunication {
    fn new() -> Option<Self> {
        let api = match HidApi::new() {
            Ok(api) => api,
            Err(e) => {
                eprintln!("Error: {e}");
                return None;
            }
        };

        let device = Self::try_open_device(&api)?;

        return Some(Self { device });
    }

    fn send_packet(&self, packet: &Packet, delay: Option<Duration>) -> Result<(), HidError> {
        thread::sleep(delay.unwrap_or(Duration::from_millis(35)));

        let mut report = [0u8; COMMAND_LENGTH + 1];
        report[1..].copy_from_slice(packet.data());

        self.device.send_feature_report(&report)
    }

    fn confirm_packet(&self, packet: &Packet) -> Result<(), HidError> {
        self.send_packet(packet, None)?;

        const RETRIES: usize = 6;

        for _ in 0..RETRIES {
            thread::sleep(Duration::from_millis(50));

            let mut report = [0u8; COMMAND_LENGTH + 1];
            let n = self.device.get_feature_report(&mut report)?;

            if self.is_ack(&report[..n], packet) {
                return Ok(());
            }
        }

        // no acknowledge
        // TODO: Want a better error return type?
        return Err(HidError::HidApiErrorEmpty);
    }

    fn is_ack(&self, report: &[u8], packet: &Packet) -> bool {
        // if the first byte is 0, ignore it so report[0] is the first byte
        let report = match report {
            [0, rest @ ..] => rest,
            _ => report,
        };
        let p = packet.data();

        matches!(report, [a, b, _, 1, ..] if *a == p[0] && *b == p[1])
    }

    fn try_open_device(api: &HidApi) -> Option<HidDevice> {
        let info = api.device_list().find(|d| {
            d.vendor_id() == VENDOR_ID
                && d.product_id() == PRODUCT_ID
                && d.usage_page() == WIRED_COMMAND_USAGE_PAGE
        })?;

        return match info.open_device(api) {
            Ok(dev) => Some(dev),
            Err(e) => {
                eprintln!("Failed to open device: {e}");
                None
            }
        };
    }
}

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

struct Rgb {
    r: u8,
    g: u8,
    b: u8,
}

impl Rgb {
    const RED: Rgb = Rgb { r: 255, g: 0, b: 0 };
    const ORANGE: Rgb = Rgb {
        r: 255,
        g: 165,
        b: 0,
    };
    const YELLOW: Rgb = Rgb {
        r: 255,
        g: 255,
        b: 0,
    };
    const GREEN: Rgb = Rgb { r: 0, g: 255, b: 0 };
    const CYAN: Rgb = Rgb {
        r: 0,
        g: 255,
        b: 255,
    };
    const BLUE: Rgb = Rgb { r: 0, g: 0, b: 255 };
    const PURPLE: Rgb = Rgb {
        r: 128,
        g: 0,
        b: 128,
    };
    const WHITE: Rgb = Rgb {
        r: 255,
        g: 255,
        b: 255,
    };

    fn to_bytes(&self) -> [u8; 3] {
        return [self.r, self.g, self.b];
    }
}

struct LightSpec {
    mode: LightingMode,
    rgb: Rgb,
    brightness: u8,
    speed: u8,
    direction: u8,
    colourful: bool,
}

struct Packet {
    data: [u8; COMMAND_LENGTH],
}

impl Packet {
    fn new() -> Self {
        return Self {
            data: [0; COMMAND_LENGTH],
        };
    }

    fn new_with(opcode: u8, page_count: Option<u8>) -> Self {
        let mut packet = Self {
            data: [0; COMMAND_LENGTH],
        };

        packet.write_byte(0, 0x04);
        packet.write_byte(1, opcode);
        packet.write_byte(8, page_count.unwrap_or(0));

        return packet;
    }

    fn data(&self) -> &[u8; COMMAND_LENGTH] {
        return &self.data;
    }

    fn write_byte(&mut self, index: usize, byte: u8) {
        self.data[index] = byte;
    }

    fn write_bytes(&mut self, range: Range<usize>, bytes: &[u8]) {
        self.data[range].copy_from_slice(bytes);
    }

    fn write_end(&mut self, index: usize) {
        const END_BYTES: [u8; 2] = [0xAA, 0x55];

        self.write_bytes(index..index + END_BYTES.len(), &END_BYTES);
    }
}

fn set_lighting(device: &DeviceCommunication, spec: &LightSpec) -> Result<(), HidError> {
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
    thread::sleep(Duration::from_millis(40));

    device.confirm_packet(&Packet::new_with(0x02, None))?;
    device.confirm_packet(&Packet::new_with(0xF0, None))?;

    return Ok(());
}

fn main() {
    let keyboard = DeviceCommunication::new().unwrap();

    let spec = LightSpec {
        mode: LightingMode::Glittering,
        rgb: Rgb::RED,
        brightness: 3,
        speed: 3,
        direction: 0,
        colourful: false,
    };

    set_lighting(&keyboard, &spec).unwrap();
}
