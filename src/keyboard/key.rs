#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Key {
    pub(super) id: &'static str,
    pub(super) led: u8,
    pub(super) row: usize,
    pub(super) left: f32,
    pub(super) width: f32,
}

#[allow(unused)]
impl Key {
    pub const fn id(&self) -> &'static str {
        self.id
    }

    pub const fn led(&self) -> u8 {
        self.led
    }

    pub const fn row(&self) -> usize {
        self.row
    }

    pub const fn left(&self) -> f32 {
        self.left
    }

    pub const fn width(&self) -> f32 {
        self.width
    }

    pub fn right(&self) -> f32 {
        self.left + self.width
    }

    pub fn center(&self) -> f32 {
        self.left + self.width / 2.0
    }
}
