mod accent_provider;
mod keyboard;
mod rgb;
mod transport;

use accent_provider::AccentProvider;
use keyboard::Keyboard;
use rgb::Rgb;
use std::collections::HashMap;
use transport::CommError;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LightingMode {
    LedOff = 0,
    Static,
    SingleOn,
    SingleOff,
    Glittering,
    Falling,
    Colourful,
    Breath,
    Spectrum,
    Outward,
    Scrolling,
    Rolling,
    Rotating,
    Explode,
    Launch,
    Ripples,
    Flowing,
    Pulsating,
    Tilt,
    Shuttle,
}

struct LightSpec {
    mode: LightingMode,
    rgb: Rgb,
    brightness: u8,
    speed: u8,
    direction: u8,
    colourful: bool,
}

fn accent_sync() -> Result<(), Box<dyn std::error::Error>> {
    let keyboard = Keyboard::connect()?;
    let accent = AccentProvider;

    accent.on_config_change(&|| {
        let rgb = match accent.get_accent_color() {
            Ok(rgb) => rgb,
            Err(e) => {
                eprintln!("Error: {e}");
                return;
            }
        };

        let spec = LightSpec {
            mode: LightingMode::Glittering,
            rgb: rgb,
            brightness: 3,
            speed: 3,
            direction: 0,
            colourful: false,
        };

        if keyboard.set_lighting(&spec).is_ok() {
            println!("Lighting set");
        }
    })?;

    return Ok(());
}

fn animate(kb: &Keyboard) -> Result<(), CommError> {
    kb.live_begin()?;

//     // 1) Light a single key: look up its LED index, put it in the map
//     let esc = kb.layout().get_key("Esc").expect("Esc key").led();
//     let mut one_key = HashMap::new();
// 
//     one_key.insert(esc, Rgb::RED);
// 
//     for _ in 0..100 {
//         kb.live_frame(&one_key)?;
//     }
// 
//     // 2) Rainbow sweep for 10 seconds, left to right
    let start = std::time::Instant::now();

    loop {
        let t = start.elapsed().as_secs_f32();
        let mut colors = HashMap::new();

        for key in kb.layout().iter() {
            let hue = kb.layout().norm_x(key) + t / 2.0; // from_hsv wraps the hue
            colors.insert(key.led(), Rgb::from_hsv(hue, 1.0, 1.0));
        }

        kb.live_frame(&colors)?;
    }
}

fn main() -> Result<(), CommError> {
    let kb = Keyboard::connect()?;

    // Run the animation, but always restore your lighting afterwards,
    // even if a frame failed halfway (restore is one saved write).
    let result = animate(&kb);

    kb.set_lighting(&LightSpec {
        mode: LightingMode::Static,
        rgb: Rgb::new(255, 0, 0),
        colourful: false,
        brightness: 3,
        speed: 3,
        direction: 0,
    })?;

    result
}
