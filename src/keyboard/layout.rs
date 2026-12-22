use super::cell::Cell;
use super::key::Key;
use super::key_rows::ROWS;
use std::collections::HashMap;

#[derive(Debug)]
pub struct Layout {
    keys: Vec<Key>,
    by_id: HashMap<&'static str, usize>,
    by_led: HashMap<u8, usize>,
    led_order: Vec<u8>,
    width: f32,
    row_count: usize,
}

#[allow(unused)]
impl Layout {
    // LEDs that exist on the board but have no key in the layout.
    const UNMAPPED_LEDS: [u8; 2] = [97, 98];
    // The vendor app always sends these last, after the unmapped LEDs.
    const ARROW_LEDS: [u8; 3] = [99, 100, 102];

    pub fn new() -> Self {
        let mut layout = Self::from_rows(&ROWS);

        // Frame order used by the vendor app: keys in layout order (arrows
        // excluded), then the unmapped LEDs, then the arrows.
        let mut order: Vec<u8> = layout
            .keys
            .iter()
            .map(|key| key.led)
            .filter(|led| !Self::ARROW_LEDS.contains(led))
            .collect();
        order.extend(Self::UNMAPPED_LEDS);
        order.extend(Self::ARROW_LEDS);
        layout.led_order = order;

        return layout;
    }

    fn from_rows(rows: &[&[Cell]]) -> Self {
        let mut keys = Vec::new();
        let mut width: f32 = 0.0;

        for (row, cells) in rows.iter().enumerate() {
            let mut x = 0.0;

            for cell in cells.iter() {
                match *cell {
                    Cell::Key { id, led, width: w } => {
                        keys.push(Key {
                            id,
                            led,
                            row,
                            left: x,
                            width: w,
                        });
                        x += w;
                    }
                    Cell::Gap(w) => x += w,
                }
            }
            width = width.max(x);
        }

        let mut by_id = HashMap::new();
        let mut by_led = HashMap::new();

        for (i, key) in keys.iter().enumerate() {
            assert!(
                by_id.insert(key.id, i).is_none(),
                "duplicate key id {:?}",
                key.id
            );
            assert!(
                by_led.insert(key.led, i).is_none(),
                "duplicate LED {}",
                key.led
            );
        }

        let led_order = keys.iter().map(|key| key.led).collect();

        return Self {
            keys,
            by_id,
            by_led,
            led_order,
            width,
            row_count: rows.len(),
        };
    }

    pub fn get_key(&self, id: &str) -> Option<&Key> {
        return self.by_id.get(id).map(|&i| &self.keys[i]);
    }

    pub fn get_key_by_led(&self, led: u8) -> Option<&Key> {
        return self.by_led.get(&led).map(|&i| &self.keys[i]);
    }

    pub fn iter(&self) -> impl Iterator<Item = &Key> {
        return self.keys.iter();
    }

    pub fn row(&self, row: usize) -> impl Iterator<Item = &Key> {
        return self.keys.iter().filter(move |key| key.row == row);
    }

    pub fn keys_between(&self, start: f32, end: f32) -> impl Iterator<Item = &Key> {
        let width = self.width;

        return self.keys.iter().filter(move |key| {
            let x = key.center() / width;
            x >= start && x < end
        });
    }

    pub fn norm_x(&self, key: &Key) -> f32 {
        return key.center() / self.width;
    }

    pub fn width(&self) -> f32 {
        return self.width;
    }

    pub fn row_count(&self) -> usize {
        return self.row_count;
    }

    pub fn led_order(&self) -> &[u8] {
        &self.led_order
    }
}
