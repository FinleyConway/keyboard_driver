use super::driver_constants::COMMAND_LENGTH;
use std::ops::Range;

pub struct Packet {
    data: [u8; COMMAND_LENGTH],
}

impl Packet {
    pub fn new() -> Self {
        return Self {
            data: [0; COMMAND_LENGTH],
        };
    }

    pub fn new_with(opcode: u8, page_count: Option<u8>) -> Self {
        let mut packet = Self {
            data: [0; COMMAND_LENGTH],
        };

        packet.write_byte(0, 0x04);
        packet.write_byte(1, opcode);
        packet.write_byte(8, page_count.unwrap_or(0));

        return packet;
    }

    pub fn data(&self) -> &[u8; COMMAND_LENGTH] {
        return &self.data;
    }

    pub fn write_byte(&mut self, index: usize, byte: u8) {
        self.data[index] = byte;
    }

    pub fn write_bytes(&mut self, range: Range<usize>, bytes: &[u8]) {
        self.data[range].copy_from_slice(bytes);
    }

    pub fn write_end(&mut self, index: usize) {
        const END_BYTES: [u8; 2] = [0xAA, 0x55];

        self.write_bytes(index..index + END_BYTES.len(), &END_BYTES);
    }
}
