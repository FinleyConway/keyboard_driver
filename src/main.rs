mod accent_provider;
mod frame_provider;
mod keyboard;
mod rgb;
mod transport;

use accent_provider::AccentProvider;
use keyboard::{Frame, Keyboard, Tick};
use rgb::Rgb;
use std::ops::ControlFlow::{Break, Continue};
use transport::CommError;

use crate::frame_provider::CachedFrame;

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

    kb.live_lighting(&restore, |frame: &mut Frame, tick: Tick| {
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

fn main() -> Result<(), CommError> {
    let kb = Keyboard::connect()?;
    let frames = frame_provider::read_image(
        &kb,
        "/var/home/finley/Desktop/pacman_keyboard_animation.png",
    );

    return animate(&kb, &frames);
}
