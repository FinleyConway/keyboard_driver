use crate::rgb::Rgb;

use super::comm_error::CommError;
use super::driver_constants::{COMMAND_LENGTH, PRODUCT_ID, VENDOR_ID, WIRED_COMMAND_USAGE_PAGE};
use super::packet::Packet;
use hidapi::{HidApi, HidDevice};
use std::collections::HashMap;
use std::thread;
use std::time::Duration;

//
// fn time_page() -> Packet {
//     let mut packet = Packet::new();
//
//     packet.write_bytes(1..2, &[0x01, 0x5A]);
// }

pub struct HidTransport {
    device: HidDevice,
}

impl HidTransport {
    pub fn open() -> Result<Self, CommError> {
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

    //     pub fn exchange_packet(&self, packet: &Packet) -> Result<(), CommError> {
    //         self.send_packet(packet, None)?;
    //
    //         // drain status reply
    //         let mut report = [0u8; COMMAND_LENGTH + 1];
    //         self.device.get_feature_report(&mut report)?;
    //
    //         return Ok(());
    //     }

    pub fn live_begin(&self) -> Result<(), CommError> {
        self.live(&Packet::new_with(0x18, None), None)?;
        self.live(&Packet::new_with(0x02, None), None)?;

        // source reference doesnt state why these sleep durations
        // assuming to give usb transfer/firmware processing some time
        thread::sleep(Duration::from_millis(20));

        return Ok(());
    }

    pub fn live_frame(&self, order: &[u8], colors: &HashMap<u8, Rgb>) -> Result<(), CommError> {
        // 128 LED records of [led, r, g, b], zero padded
        let mut data = [0u8; 512];

        for (i, led) in order.iter().enumerate() {
            let [r, g, b] = colors.get(led).copied().unwrap_or(Rgb::BLACK).to_bytes();
            data[i * 4..i * 4 + 4].copy_from_slice(&[*led, r, g, b]);
        }

        // announce 8 data pages
        self.live(&Packet::new_with(0x20, Some(8)), None)?;

        for chunk in data.chunks_exact(COMMAND_LENGTH) {
            let mut page = Packet::new();

            page.write_bytes(0..COMMAND_LENGTH, chunk);
            self.send_packet(&page, Some(Duration::from_millis(3)))?;
        }

        thread::sleep(Duration::from_millis(6));

        // commit
        self.live(&Packet::new_with(0x02, None), None)?;

        return Ok(());
    }

    pub fn live(&self, packet: &Packet, delay: Option<Duration>) -> Result<(), CommError> {
        self.send_packet(packet, delay)?;

        // source reference doesnt state why these sleep durations
        // assuming to give usb transfer/firmware processing some time
        thread::sleep(Duration::from_millis(7));

        // drain status reply
        let mut report = [0u8; COMMAND_LENGTH + 1];
        self.device.get_feature_report(&mut report)?;

        return Ok(());
    }

    fn is_ack(&self, report: &[u8], packet: &Packet) -> bool {
        // if the first byte is 0, skip it so report[0] is the first data byte
        let report = if report.first() == Some(&0) {
            &report[1..]
        } else {
            report
        };

        let sent = packet.data();

        // the reply must be at least 4 bytes long
        if report.len() < 4 {
            return false;
        }

        let has_echoed = report[0] == sent[0] && report[1] == sent[1];
        let has_accepted = report[3] == 1;

        return has_echoed && has_accepted;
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
