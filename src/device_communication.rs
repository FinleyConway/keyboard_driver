use crate::comm_error::CommError;
use crate::driver_constants::{COMMAND_LENGTH, PRODUCT_ID, VENDOR_ID, WIRED_COMMAND_USAGE_PAGE};
use crate::packet::Packet;
use hidapi::{HidApi, HidDevice};
use std::thread;
use std::time::Duration;

pub struct DeviceCommunication {
    device: HidDevice,
}

impl DeviceCommunication {
    pub fn new() -> Result<Self, CommError> {
        let api = HidApi::new()?;
        let device = Self::try_open_device(&api)?;
    
        return Ok(Self { device });
    }

    pub fn send_packet(&self, packet: &Packet, delay: Option<Duration>) -> Result<(), CommError> {
        // source reference doesnt state why these sleep durations
        // assuming to give usb transfer/firmware processing some time 
        thread::sleep(delay.unwrap_or(Duration::from_millis(35)));

        let mut report = [0u8; COMMAND_LENGTH + 1];
        report[1..].copy_from_slice(packet.data());

        self.device.send_feature_report(&report)?;

        return Ok(());
    }

    pub fn confirm_packet(&self, packet: &Packet) -> Result<(), CommError> {
        self.send_packet(packet, None)?;

        const RETRIES: usize = 6;

        for _ in 0..RETRIES {
            // source reference doesnt state why these sleep durations
            // assuming to give usb transfer/firmware processing some time 
            thread::sleep(Duration::from_millis(50));

            let mut report = [0u8; COMMAND_LENGTH + 1];
            let n = self.device.get_feature_report(&mut report)?;

            if self.is_ack(&report[..n], packet) {
                return Ok(());
            }
        }

        return Err(CommError::NoAck);
    }

    pub fn exchange_packet(&self, packet: &Packet) -> Result<(), CommError> {
        self.send_packet(packet, None)?;

        // drain status reply
        let mut buf = [0u8; COMMAND_LENGTH + 1];
        self.device.get_feature_report(&mut buf)?;
    
        return Ok(());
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

    fn try_open_device(api: &HidApi) -> Result<HidDevice, CommError> {
        let info = api
            .device_list()
            .find(|d| {
                d.vendor_id() == VENDOR_ID
                    && d.product_id() == PRODUCT_ID
                    && d.usage_page() == WIRED_COMMAND_USAGE_PAGE
            })
            .ok_or(CommError::DeviceNotFound)?;

        return Ok(info.open_device(api)?);
    }
}
