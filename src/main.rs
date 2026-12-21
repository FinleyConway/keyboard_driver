mod keyboard;
mod layout;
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

use notify::{Event, EventKind, RecursiveMode, Watcher};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;
use std::{env, ffi::OsStr, fs, io};

fn get_config_directory() -> io::Result<PathBuf> {
    return env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "No config directory"));
}

fn find_value(file: &str, section: &str, key: &str) -> Option<String> {
    let header_format = format!("[{section}]");
    let mut in_section = false;

    // for each line
    for line in file.lines().map(str::trim) {
        // have we hit a section and is the expected header?
        if line.starts_with('[') {
            in_section = line == header_format;
        } else if in_section {
            // get the value from the pair
            if let Some((k, v)) = line.split_once('=') {
                if k.trim() == key {
                    return Some(v.trim().to_string());
                }
            }
        }
    }

    return None;
}

fn parse_rgb(s: &str) -> Option<Rgb> {
    // get each string value and then parse it as a u8
    let mut parts = s.split(',').map(|p| p.trim().parse::<u8>());

    return Some(Rgb::new(
        parts.next()?.ok()?, // r
        parts.next()?.ok()?, // g
        parts.next()?.ok()?, // b
    ));
}

fn get_kde_accent_color() -> io::Result<Rgb> {
    let path = get_config_directory()?.join("kdeglobals");
    let file = fs::read_to_string(path)?;

    return find_value(&file, "General", "AccentColor")
        .and_then(|v| parse_rgb(&v))
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Failed to parse color"));
}

fn watch_kde_config() -> notify::Result<()> {
    let directory = "/var/home/finley/.config/";

    let (tx, rx) = mpsc::channel::<notify::Result<Event>>();
    let mut watcher = notify::recommended_watcher(tx)?;
    watcher.watch(&Path::new(&directory), RecursiveMode::NonRecursive)?;

    let mut applied = false;

    let keyboard = Keyboard::connect().unwrap();

    for res in &rx {
        let event = match res {
            Ok(event) => event,
            Err(e) => {
                eprintln!("Watch error: {e}");
                continue;
            }
        };

        if event.kind.is_access() {
            continue;
        }

        let changed = matches!(event.kind, EventKind::Modify(_))
            && event.paths.iter().any(|p| p.ends_with("kdeglobals"));

        let removed = matches!(event.kind, EventKind::Remove(_))
            && event.paths.iter().any(|p| p.ends_with("kdeglobals.lock"));

        if changed && !applied {
            let rgb = get_kde_accent_color().unwrap();

            let spec = LightSpec {
                mode: LightingMode::Glittering,
                rgb: rgb,
                brightness: 3,
                speed: 3,
                direction: 0,
                colourful: false,
            };

            keyboard.set_lighting(&spec).unwrap();

            println!("Applied");

            applied = true;
        }

        if removed {
            applied = false;
        }
    }

    return Ok(());
}

fn main() -> Result<(), CommError> {
    watch_kde_config().unwrap();

    //     let keyboard = Keyboard::connect()?;
    //
    //     let spec = LightSpec {
    //         mode: LightingMode::Glittering,
    //         rgb: Rgb::new(162, 77, 21),
    //         brightness: 3,
    //         speed: 3,
    //         direction: 0,
    //         colourful: false,
    //     };
    //
    //     keyboard.set_lighting(&spec)?;

    println!("done");

    return Ok(());
}
