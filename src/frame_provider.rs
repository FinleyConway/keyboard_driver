use crate::keyboard::Keyboard;
use crate::rgb::Rgb;
use image::{GenericImageView, Pixel};
use std::path::Path;

// (pixel: [x, y])
#[rustfmt::skip]
pub const PIXEL_POS: [&[(u32, u32)]; 6] = [
    // row 0
    &[(1, 1), (21, 1), (37, 1), (53, 1), (69, 1), (89, 1), (105, 1),
      (121, 1), (137, 1), (157, 1), (173, 1), (189, 1), (205, 1)],

    // row 1
    &[(1, 17), (17, 17), (33, 17), (49, 17), (65, 17), (81, 17), (97, 17),
      (113, 17), (129, 17), (145, 17), (161, 17), (177, 17), (193, 17),
      (209, 17), (241, 17)],

    // row 2
    &[(1, 33), (25, 33), (41, 33), (57, 33), (73, 33), (89, 33), (105, 33),
      (121, 33), (137, 33), (153, 33), (169, 33), (185, 33), (201, 33),
      (217, 33), (241, 33)],

    // row 3
    &[(1, 49), (29, 49), (45, 49), (61, 49), (77, 49), (93, 49), (109, 49),
      (125, 49), (141, 49), (157, 49), (173, 49), (189, 49), (205, 49),
      (241, 49)],

    // row 4
    &[(1, 65), (37, 65), (53, 65), (69, 65), (85, 65), (101, 65), (117, 65),
      (133, 65), (149, 65), (165, 65), (181, 65), (197, 65), (225, 65),
      (241, 65)],

    // row 5
    &[(1, 81), (21, 81), (41, 81), (61, 81), (161, 81), (177, 81),
      (209, 81), (225, 81), (241, 81)],
];

const LED_COUNT: usize = 128;
const FRAME_HEIGHT: u32 = 96;

pub struct CachedFrame {
    pub keys: [Rgb; LED_COUNT],
}

pub fn read_image(keyboard: &Keyboard, image_path: &str) -> Vec<CachedFrame> {
    let layout = keyboard.layout();
    let img = image::open(&Path::new(image_path)).unwrap();

    let frame_count = img.height() / FRAME_HEIGHT;

    let mut frames = Vec::new();

    for frame_idx in 0..frame_count {
        let mut keys: [Rgb; LED_COUNT] = [Rgb::new(0, 0, 0); LED_COUNT];

        for (row_idx, row) in PIXEL_POS.iter().enumerate() {
            for (col_idx, &(x, y)) in row.iter().enumerate() {
                let pixel = img.get_pixel(x, y as u32 + (frame_idx * FRAME_HEIGHT));
                let rgb = {
                    let [r, g, b] = pixel.to_rgb().0;
                    Rgb::new(r, g, b)
                };

                let key = layout.get_key(row_idx, col_idx).unwrap();
                let led_index = key.led_index() as usize;

                keys[led_index] = rgb;
            }
        }

        frames.push(CachedFrame { keys });
    }

    return frames;
}
