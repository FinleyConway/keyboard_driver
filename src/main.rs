mod keyboard;
mod rgb;
mod transport;

use keyboard::Keyboard;
use rgb::Rgb;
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

fn main() -> Result<(), CommError> {
    let keyboard = Keyboard::connect()?;

    let spec = LightSpec {
        mode: LightingMode::Glittering,
        rgb: Rgb::RED,
        brightness: 3,
        speed: 3,
        direction: 0,
        colourful: false,
    };

    keyboard.set_lighting(&spec)?;

    return Ok(());
}
