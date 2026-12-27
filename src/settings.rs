//! Settings that the simulator remembers between runs.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// The settings file lives in the folder the simulator is started from.
pub const SETTINGS_FILE: &str = "pi-simulator-settings.json";

/// What the user can configure.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    /// Where each pin's level is written. `None` means do not write files.
    pub output_folder: Option<PathBuf>,
}

impl Settings {
    /// Reads settings from a file. A missing file gives the defaults.
    pub fn load(path: &Path) -> Result<Settings, String> {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Settings::default());
            }
            Err(error) => return Err(format!("cannot read settings: {error}")),
        };
        serde_json::from_str(&text).map_err(|error| format!("settings file is not valid: {error}"))
    }

    /// Writes the settings to a file, replacing what was there.
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let text = serde_json::to_string_pretty(self)
            .map_err(|error| format!("cannot save settings: {error}"))?;
        std::fs::write(path, text).map_err(|error| format!("cannot save settings: {error}"))
    }
}

#[cfg(test)]
mod test;
