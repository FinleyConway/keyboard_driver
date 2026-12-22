#[derive(Clone, Copy)]
pub enum Cell {
    Key {
        id: &'static str,
        led: u8,
        width: f32,
    },
    Gap(f32),
}

impl Cell {
    pub const fn k(id: &'static str, led: u8) -> Self {
        Self::kw(id, led, 1.0)
    }

    pub const fn kw(id: &'static str, led: u8, width: f32) -> Self {
        Self::Key { id, led, width }
    }

    pub const fn gap(width: f32) -> Self {
        Self::Gap(width)
    }
}
