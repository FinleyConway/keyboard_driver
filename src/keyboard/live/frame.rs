use crate::keyboard::{Key, layout::Layout};
use crate::rgb::Rgb;

pub const LED_COUNT: usize = 128;

pub struct Frame<'a> {
    layout: &'a Layout,
    colors: [Rgb; LED_COUNT],
}

#[allow(unused)]
impl<'a> Frame<'a> {
    pub fn new(layout: &'a Layout) -> Self {
        return Self {
            layout,
            colors: [Rgb::BLACK; LED_COUNT],
        };
    }

    pub fn layout(&self) -> &'a Layout {
        self.layout
    }

    pub fn set_at(&mut self, row: usize, col: usize, rgb: Rgb) -> &mut Self {
        let key = self
            .layout
            .get_key(row, col)
            .unwrap_or_else(|| panic!("no key at row {row}, column {col}")); // probably want to return a result

        return self.set_key(key, rgb);
    }

    pub fn set_many(&mut self, keys: &[(usize, usize)], rgb: Rgb) -> &mut Self {
        for key in keys {
            self.set_at(key.0, key.1, rgb);
        }

        return self;
    }

    pub fn set_key(&mut self, key: &Key, rgb: Rgb) -> &mut Self {
        return self.set_led(key.led_index(), rgb);
    }

    pub fn set_led(&mut self, led: u8, rgb: Rgb) -> &mut Self {
        // probably want to return a result
        assert!((led as usize) < LED_COUNT, "LED index {led} out of range");

        self.colors[led as usize] = rgb;

        return self;
    }

    pub fn fill(&mut self, rgb: Rgb) -> &mut Self {
        self.colors = [rgb; LED_COUNT];

        return self;
    }

    pub fn clear(&mut self) -> &mut Self {
        return self.fill(Rgb::BLACK);
    }

    pub(crate) fn encode(&self) -> [u8; 512] {
        let mut data = [0u8; 512];

        for (i, &led) in self.layout.led_order().iter().enumerate() {
            let [r, g, b] = self.colors[led as usize].to_bytes();
            data[i * 4..i * 4 + 4].copy_from_slice(&[led, r, g, b]);
        }

        return data;
    }
}
