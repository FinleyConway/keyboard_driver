#[derive(Debug, Clone, Copy)]
#[allow(unused)]
pub struct Tick {
    pub index: u64,
    // Time since the session started. Animate from this, not from `index`,
    // so the speed doesn't depend on the frame rate.
    pub elapsed: std::time::Duration,
}
