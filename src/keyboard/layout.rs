use super::key::Key;
use super::key_matrix::MATRIX;

#[derive(Debug)]
pub struct Layout {
    keys: Vec<Vec<Key>>,
    led_order: Vec<u8>,
}

#[allow(unused)]
impl Layout {
    // LEDs that exist on the board but have no key in the layout.
    const UNMAPPED_LEDS: [u8; 2] = [97, 98];
    // The vendor app always sends these last, after the unmapped LEDs.
    const ARROW_LEDS: [u8; 3] = [99, 100, 102];

    pub fn new() -> Self {
        //
        let keys: Vec<Vec<Key>> = MATRIX
            .iter()
            .enumerate()
            .map(|(row, cells)| {
                cells
                    .iter()
                    .enumerate()
                    .map(|(column, &(name, led_index))| Key {
                        name,
                        led_index,
                        row,
                        column,
                    })
                    .collect()
            })
            .collect();

        // led frame order for live led updates
        let mut led_order: Vec<u8> = keys
            .iter()
            .flatten()
            .map(|key| key.led_index)
            .filter(|led_index| !Self::ARROW_LEDS.contains(led_index))
            .collect();
        led_order.extend(Self::UNMAPPED_LEDS);
        led_order.extend(Self::ARROW_LEDS);

        return Self { keys, led_order };
    }

    pub fn get_key(&self, row: usize, column: usize) -> Option<&Key> {
        return self.keys.get(row)?.get(column);
    }

    pub fn iter(&self) -> impl Iterator<Item = &Key> {
        self.keys.iter().flatten()
    }

    pub fn row(&self, row: usize) -> &[Key] {
        self.keys.get(row).map(Vec::as_slice).unwrap_or(&[])
    }

    pub fn row_count(&self) -> usize {
        self.keys.len()
    }

    pub fn col_count(&self) -> usize {
        self.keys.iter().map(Vec::len).max().unwrap_or(0)
    }

    pub fn led_order(&self) -> &[u8] {
        return &self.led_order;
    }
}
