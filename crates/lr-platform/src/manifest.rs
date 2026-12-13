use std::path::Path;

use jiff::Timestamp;
use lr_domain::LibraryId;
use serde::{Deserialize, Serialize};

use crate::PlatformError;
use crate::error::{io_error, json_error};

/// Format identifier written to every `library.json`.
pub const LIBRARY_FORMAT: &str = "librarust-library";

/// Version of the library manifest format.
pub const LIBRARY_FORMAT_VERSION: u32 = 1;

/// Manifest stored at the root of every library.
///
/// The manifest is intentionally small: metadata of record lives in SQLite.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LibraryManifest {
    pub format: String,
    pub format_version: u32,
    pub library_id: LibraryId,
    pub schema_version: u32,
    pub app_version: String,
    pub created_at: Timestamp,
}

impl LibraryManifest {
    #[must_use]
    pub fn new(library_id: LibraryId, schema_version: u32, app_version: impl Into<String>) -> Self {
        Self {
            format: LIBRARY_FORMAT.to_owned(),
            format_version: LIBRARY_FORMAT_VERSION,
            library_id,
            schema_version,
            app_version: app_version.into(),
            created_at: Timestamp::now(),
        }
    }

    /// Loads and validates a manifest.
    pub fn load(path: &Path) -> Result<Self, PlatformError> {
        let raw = std::fs::read_to_string(path).map_err(|error| io_error(path, error))?;
        let manifest: Self = serde_json::from_str(&raw).map_err(|error| json_error(path, error))?;
        manifest.validate()?;
        Ok(manifest)
    }

    /// Checks the format marker and format version.
    pub fn validate(&self) -> Result<(), PlatformError> {
        if self.format != LIBRARY_FORMAT {
            return Err(PlatformError::InvalidManifest(format!(
                "unexpected format `{}`, expected `{LIBRARY_FORMAT}`",
                self.format
            )));
        }
        if self.format_version != LIBRARY_FORMAT_VERSION {
            return Err(PlatformError::UnsupportedManifestVersion(
                self.format_version,
            ));
        }
        Ok(())
    }

    /// Writes the manifest atomically (temp file + rename).
    pub fn save(&self, path: &Path) -> Result<(), PlatformError> {
        let parent = path.parent().ok_or_else(|| {
            PlatformError::InvalidManifest("manifest path has no parent".to_owned())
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
    fn save_load_and_validate() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("library.json");
        let manifest = LibraryManifest::new(LibraryId::new(), 1, "0.1.0");
        manifest.save(&path).expect("save");

        let loaded = LibraryManifest::load(&path).expect("load");
        assert_eq!(loaded.library_id, manifest.library_id);
        assert_eq!(loaded.schema_version, 1);
        assert_eq!(loaded.format, LIBRARY_FORMAT);
    }

    #[test]
    fn rejects_wrong_format() {
        let mut manifest = LibraryManifest::new(LibraryId::new(), 1, "0.1.0");
        manifest.format = "something-else".to_owned();
        assert!(manifest.validate().is_err());
    }
}
