use crate::driver_constants::{COMMAND_LENGTH, PRODUCT_ID, VENDOR_ID, WIRED_COMMAND_USAGE_PAGE};
use hidapi::{HidApi, HidDevice, HidError};

use std::thread;
use std::time::Duration;

use crate::packet::Packet;

pub struct DeviceCommunication {
    device: HidDevice,
}

impl DeviceCommunication {
    pub fn new() -> Option<Self> {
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

    pub fn send_packet(&self, packet: &Packet, delay: Option<Duration>) -> Result<(), HidError> {
        thread::sleep(delay.unwrap_or(Duration::from_millis(35)));

        let mut report = [0u8; COMMAND_LENGTH + 1];
        report[1..].copy_from_slice(packet.data());

        self.device.send_feature_report(&report)
    }

    pub fn confirm_packet(&self, packet: &Packet) -> Result<(), HidError> {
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
