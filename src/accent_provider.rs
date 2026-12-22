use crate::rgb::Rgb;
use notify::{Event, EventKind, RecursiveMode, Watcher};
use std::path::PathBuf;
use std::sync::mpsc;
use std::{env, fs, io};

pub struct AccentProvider;

#[allow(unused)]
impl AccentProvider {
    const CONFIG_FILE: &'static str = "kdeglobals";
    const CONFIG_FILE_CHANGE: &'static str = "kdeglobals.lock";

    pub fn get_accent_color(&self) -> io::Result<Rgb> {
        let path = self.get_config_directory()?.join(Self::CONFIG_FILE);
        let file = fs::read_to_string(path)?;

        return self
            .find_value(&file, "General", "AccentColor")
            .and_then(|v| self.parse_rgb(&v))
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Failed to parse color"));
    }

    pub fn on_config_change(&self, mut on_change: impl FnMut()) -> notify::Result<()> {
        let directory = self.get_config_directory()?;
        let (tx, rx) = mpsc::channel::<notify::Result<Event>>();
        let mut watcher = notify::recommended_watcher(tx)?;
        watcher.watch(&directory, RecursiveMode::NonRecursive)?;

        let mut applied = false;

        for res in rx {
            match res {
                Ok(event) => self.handle_event(&event, &mut applied, &mut on_change),
                Err(e) => eprintln!("Watch error: {e}"),
            }
        }

        return Ok(());
    }

    fn handle_event(&self, event: &Event, applied: &mut bool, on_change: &mut impl FnMut()) {
        // ignore all access events
        if event.kind.is_access() {
            return;
        }

        let matches_config = |suffix: &str| event.paths.iter().any(|p| p.ends_with(suffix));

        return match event.kind {
            // file has been modified
            EventKind::Modify(_) if matches_config(Self::CONFIG_FILE) => {
                if !*applied {
                    on_change();
                    *applied = true;
                }
            }
            // a simple check so prevent multiple modification calls
            EventKind::Remove(_) if matches_config(Self::CONFIG_FILE_CHANGE) => {
                *applied = false;
            }
            _ => {}
        };
    }

    fn parse_rgb(&self, s: &str) -> Option<Rgb> {
        // get each string value and then parse it as a u8
        let mut parts = s.split(',').map(|p| p.trim().parse::<u8>());

        return Some(Rgb::new(
            parts.next()?.ok()?, // r
            parts.next()?.ok()?, // g
            parts.next()?.ok()?, // b
        ));
    }

    fn find_value(&self, file: &str, section: &str, key: &str) -> Option<String> {
        let header_format = format!("[{section}]");
        let mut in_section = false;

        // for each line
        for line in file.lines().map(str::trim) {
            // have we hit a section and is the expected header?
            if line.starts_with('[') {
                in_section = line == header_format;
            }
            // are in the expected section
            else if in_section {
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

    fn get_config_directory(&self) -> io::Result<PathBuf> {
        return env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "No config directory"));
    }
}
