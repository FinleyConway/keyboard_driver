mod accent_provider;
mod keyboard;
mod rgb;
mod transport;

use accent_provider::AccentProvider;
use keyboard::Keyboard;
use rgb::Rgb;
use std::ops::ControlFlow::{Break, Continue};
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
    let restore = &LightSpec {
        mode: LightingMode::Static,
        rgb: Rgb::new(255, 0, 0),
        colourful: false,
        brightness: 3,
        speed: 3,
        direction: 0,
    };

    kb.live_lighting(&restore, |frame, tick| {
        if tick.index == 0 {
            frame.set_at(0, 0, Rgb::RED);
        }
        if tick.index >= 100 {
            Break(())
        } else {
            Continue(())
        }
    })?;

    return Ok(());
}

fn main() -> Result<(), CommError> {
    let kb = Keyboard::connect()?;

    return animate(&kb);
}
