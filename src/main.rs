mod keyboard;
mod rgb;
mod transport;

use keyboard::{AccentProvider, CachedFrame, Frame, FrameProvider, Keyboard};
use rgb::Rgb;
use std::ops::ControlFlow::Continue;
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

#[allow(unused)]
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

fn animate(kb: &Keyboard, frames: &[CachedFrame]) -> Result<(), CommError> {
    let restore = &LightSpec {
        mode: LightingMode::Static,
        rgb: Rgb::new(255, 0, 0),
        colourful: false,
        brightness: 3,
        speed: 3,
        direction: 0,
    };

    let mut current_frame_idx = 0;

    kb.live_lighting(&restore, |frame: &mut Frame, _| {
        if current_frame_idx >= frames.len() {
            current_frame_idx = 0;
        }

        let current_frame = &frames[current_frame_idx].keys;

        for (i, rgb) in current_frame.iter().enumerate() {
            frame.set_led(i as u8, *rgb);
        }

        current_frame_idx += 1;

        return Continue(());
    })?;

    return Ok(());
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let kb = Keyboard::connect()?;
    let frames = FrameProvider::read_image(
        &kb,
        "/var/home/finley/Projects/Git/keyboard_driver/assets/eye_keyboard_animation.png",
    )?;

    animate(&kb, &frames)?;

    return Ok(());
}
