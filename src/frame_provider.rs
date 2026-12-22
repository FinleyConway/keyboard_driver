use crate::keyboard::Keyboard;
use crate::rgb::Rgb;
use image::{GenericImageView, Pixel};
use std::path::Path;

// (pixel: [x, y])
#[rustfmt::skip]
pub const PIXEL_POS: [&[(u32, u32)]; 6] = [
    // row 0
    &[(2, 2), (82, 2), (146, 2), (210, 2), (274, 2), (354, 2), (418, 2),
      (482, 2), (546, 2), (626, 2), (690, 2), (754, 2), (818, 2)],
    // row 1
    &[(2, 66), (66, 66), (130, 66), (194, 66), (258, 66), (322, 66), (386, 66),
      (450, 66), (514, 66), (578, 66), (642, 66), (706, 66), (770, 66),
      (834, 66), (962, 66)],
    // row 2
    &[(2, 130), (98, 130), (162, 130), (226, 130), (290, 130), (354, 130), (418, 130),
      (482, 130), (546, 130), (610, 130), (674, 130), (738, 130), (802, 130),
      (866, 130), (962, 130)],
    // row 3
    &[(2, 194), (114, 194), (178, 194), (242, 194), (306, 194), (370, 194), (434, 194),
      (498, 194), (562, 194), (626, 194), (690, 194), (754, 194), (818, 194), (962, 194)],
    // row 4
    &[(2, 258), (146, 258), (210, 258), (274, 258), (338, 258), (402, 258), (466, 258),
      (530, 258), (594, 258), (658, 258), (722, 258), (786, 258), (898, 258), (962, 258)],
    // row 5
    &[(2, 322), (82, 322), (162, 322), (242, 322), (642, 322), (706, 322),
      (834, 322), (898, 322), (962, 322)],
];

const LED_COUNT: usize = 128;

pub struct CachedFrame {
    pub keys: [Rgb; LED_COUNT],
}

pub fn read_image(keyboard: &Keyboard, image_path: &str) -> Vec<CachedFrame> {
    let layout = keyboard.layout();
    let img = image::open(&Path::new(image_path)).unwrap();

    let frame_height = 384;
    let frame_count = img.height() / frame_height;

    let mut frames = Vec::new();

    for frame_idx in 0..frame_count {
        let mut keys: [Rgb; LED_COUNT] = [Rgb::new(0, 0, 0); LED_COUNT];

        for (row_idx, row) in PIXEL_POS.iter().enumerate() {
            for (col_idx, &(x, y)) in row.iter().enumerate() {
                let pixel = img.get_pixel(x, y as u32 + (frame_idx * frame_height));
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
