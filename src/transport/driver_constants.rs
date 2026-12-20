pub const VENDOR_ID: u16 = 0x0C45;
pub const PRODUCT_ID: u16 = 0x800A;
pub const WIRED_COMMAND_USAGE_PAGE: u16 = 0xFF13;
//pub const WIRES_RAW_USAGE_PAGE: u16 = 0xFF68;
//pub const VENDOR_USAGE: u8 = 0x61;

pub const COMMAND_LENGTH: usize = 64;

pub const DISPLAY_WIDTH: u16 = 128;
pub const DISPLAY_HEIGHT: u16 = 128;
pub const FRAME_BUFFER_SIZE: u16 = DISPLAY_WIDTH * DISPLAY_HEIGHT;
pub const MAX_FRAMES: u8 = 255;