use thiserror::Error;

#[derive(Debug, Error)]
pub enum CommError {
    #[error("HID error: {0}")]
    Hid(#[from] hidapi::HidError),

    #[error("Aula-F75-Max not found")]
    DeviceNotFound,

    #[error("device did not acknowledge packet")]
    NoAck,
}
