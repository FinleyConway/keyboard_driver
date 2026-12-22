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

    let layout = kb.layout();

    let mut keys = HashMap::new();

    keys.insert(layout.get_key("1").unwrap().led(), Rgb::WHITE);
    keys.insert(layout.get_key("Q").unwrap().led(), Rgb::WHITE);
    keys.insert(layout.get_key("A").unwrap().led(), Rgb::WHITE);
    keys.insert(layout.get_key("Z").unwrap().led(), Rgb::WHITE);
    keys.insert(layout.get_key("S").unwrap().led(), Rgb::WHITE);
    keys.insert(layout.get_key("3").unwrap().led(), Rgb::WHITE);
    keys.insert(layout.get_key("E").unwrap().led(), Rgb::WHITE);
    keys.insert(layout.get_key("D").unwrap().led(), Rgb::WHITE);
    keys.insert(layout.get_key("C").unwrap().led(), Rgb::WHITE);

    keys.insert(layout.get_key("5").unwrap().led(), Rgb::WHITE);
    keys.insert(layout.get_key("T").unwrap().led(), Rgb::WHITE);
    keys.insert(layout.get_key("G").unwrap().led(), Rgb::WHITE);
    keys.insert(layout.get_key("B").unwrap().led(), Rgb::WHITE);

    for _ in 0..1000 {
        kb.live_frame(&keys)?;
    }

    return Ok(());
}

fn main() -> Result<(), CommError> {
    let kb = Keyboard::connect()?;
    let result = animate(&kb);

    kb.set_lighting(&LightSpec {
        mode: LightingMode::Static,
        rgb: Rgb::new(255, 0, 0),
        colourful: false,
        brightness: 3,
        speed: 3,
        direction: 0,
    })?;

    return result;
}
