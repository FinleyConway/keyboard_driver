#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Key {
    pub(super) name: &'static str,
    pub(super) led_index: u8,
    pub(super) row: usize,
    pub(super) column: usize,
}

#[allow(unused)]
impl Key {
    pub const fn name(&self) -> &'static str {
        return self.name;
    }

    pub const fn led_index(&self) -> u8 {
        return self.led_index;
    }

    pub const fn row(&self) -> usize {
        return self.row;
    }

    pub const fn column(&self) -> usize {
        return self.column;
    }
}
