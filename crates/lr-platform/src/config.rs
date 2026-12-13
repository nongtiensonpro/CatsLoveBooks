use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::PlatformError;
use crate::error::{io_error, json_error};

/// Application-level configuration stored outside the library.
///
/// Secrets are never stored here; they belong in Windows Credential Manager.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub schema_version: u32,
    pub language: String,
    pub theme: Theme,
    pub recent_libraries: Vec<PathBuf>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            schema_version: 1,
            language: "vi".to_owned(),
            theme: Theme::System,
            recent_libraries: Vec::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

impl AppConfig {
    /// Loads configuration, returning defaults when the file does not exist.
    pub fn load(path: &Path) -> Result<Self, PlatformError> {
        match std::fs::read_to_string(path) {
            Ok(raw) => serde_json::from_str(&raw).map_err(|error| json_error(path, error)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(io_error(path, error)),
        }
    }

    /// Writes configuration atomically (temp file + rename).
    pub fn save(&self, path: &Path) -> Result<(), PlatformError> {
        let parent = path.parent().ok_or_else(|| {
            PlatformError::InvalidManifest("config path has no parent".to_owned())
        })?;
        std::fs::create_dir_all(parent).map_err(|error| io_error(parent, error))?;

        let json = serde_json::to_string_pretty(self).map_err(|error| json_error(path, error))?;
        let temporary = path.with_extension("json.tmp");
        std::fs::write(&temporary, json).map_err(|error| io_error(&temporary, error))?;
        std::fs::rename(&temporary, path).map_err(|error| io_error(path, error))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_returns_defaults() {
        let dir = tempfile::tempdir().expect("temp dir");
        let config = AppConfig::load(&dir.path().join("config.json")).expect("load");
        assert_eq!(config.language, "vi");
        assert_eq!(config.theme, Theme::System);
    }

    #[test]
    fn save_and_load_round_trip() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("config.json");
        let config = AppConfig {
            theme: Theme::Dark,
            language: "en".to_owned(),
            ..AppConfig::default()
        };
        config.save(&path).expect("save");

        let loaded = AppConfig::load(&path).expect("load");
        assert_eq!(loaded.theme, Theme::Dark);
        assert_eq!(loaded.language, "en");
    }
}
