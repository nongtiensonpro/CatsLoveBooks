use std::path::{Path, PathBuf};

use crate::PlatformError;
use crate::error::io_error;

/// Per-user application directories outside any library.
#[derive(Clone, Debug)]
pub struct AppPaths {
    app_data: PathBuf,
    local_app_data: PathBuf,
}

impl AppPaths {
    /// Resolves `%APPDATA%\LibraRust` and `%LOCALAPPDATA%\LibraRust`.
    pub fn current() -> Result<Self, PlatformError> {
        let app_data = required_env("APPDATA")?.join("LibraRust");
        let local_app_data = required_env("LOCALAPPDATA")?.join("LibraRust");
        Ok(Self {
            app_data,
            local_app_data,
        })
    }

    #[must_use]
    pub fn app_data(&self) -> &Path {
        &self.app_data
    }

    #[must_use]
    pub fn local_app_data(&self) -> &Path {
        &self.local_app_data
    }

    #[must_use]
    pub fn config_file(&self) -> PathBuf {
        self.app_data.join("config.json")
    }

    #[must_use]
    pub fn logs_dir(&self) -> PathBuf {
        self.local_app_data.join("logs")
    }

    #[must_use]
    pub fn cache_dir(&self) -> PathBuf {
        self.local_app_data.join("cache")
    }
}

fn required_env(name: &str) -> Result<PathBuf, PlatformError> {
    std::env::var_os(name)
        .map(PathBuf::from)
        .ok_or_else(|| PlatformError::MissingEnv(name.to_owned()))
}

/// Standard directory layout inside a library root.
#[derive(Clone, Debug)]
pub struct LibraryPaths {
    root: PathBuf,
}

impl LibraryPaths {
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    #[must_use]
    pub fn manifest(&self) -> PathBuf {
        self.root.join("library.json")
    }

    #[must_use]
    pub fn database(&self) -> PathBuf {
        self.root.join("library.db")
    }

    #[must_use]
    pub fn originals(&self) -> PathBuf {
        self.root.join("originals")
    }

    #[must_use]
    pub fn derived(&self) -> PathBuf {
        self.root.join("derived")
    }

    #[must_use]
    pub fn derived_text(&self) -> PathBuf {
        self.derived().join("text")
    }

    #[must_use]
    pub fn derived_ocr(&self) -> PathBuf {
        self.derived().join("ocr")
    }

    #[must_use]
    pub fn derived_ocr_pdf(&self) -> PathBuf {
        self.derived().join("ocr_pdf")
    }

    #[must_use]
    pub fn thumbnails(&self) -> PathBuf {
        self.derived().join("thumbnails")
    }

    #[must_use]
    pub fn index(&self) -> PathBuf {
        self.root.join("index")
    }

    #[must_use]
    pub fn cache(&self) -> PathBuf {
        self.root.join("cache")
    }

    #[must_use]
    pub fn renders(&self) -> PathBuf {
        self.cache().join("renders")
    }

    #[must_use]
    pub fn tmp(&self) -> PathBuf {
        self.cache().join("tmp")
    }

    #[must_use]
    pub fn trash(&self) -> PathBuf {
        self.root.join("trash")
    }

    #[must_use]
    pub fn backups(&self) -> PathBuf {
        self.root.join("backups")
    }

    #[must_use]
    pub fn logs(&self) -> PathBuf {
        self.root.join("logs")
    }

    #[must_use]
    pub fn plugins(&self) -> PathBuf {
        self.root.join("plugins")
    }

    #[must_use]
    pub fn ai(&self) -> PathBuf {
        self.root.join("ai")
    }

    /// Directories that must exist for a healthy library.
    #[must_use]
    pub fn required_directories(&self) -> Vec<PathBuf> {
        vec![
            self.originals(),
            self.derived(),
            self.derived_text(),
            self.derived_ocr(),
            self.derived_ocr_pdf(),
            self.thumbnails(),
            self.index(),
            self.cache(),
            self.renders(),
            self.tmp(),
            self.trash(),
            self.backups(),
            self.logs(),
            self.plugins(),
            self.ai(),
        ]
    }

    /// Creates the standard directory layout, including the library root.
    pub fn create_directories(&self) -> Result<(), PlatformError> {
        std::fs::create_dir_all(&self.root).map_err(|error| io_error(&self.root, error))?;
        for directory in self.required_directories() {
            std::fs::create_dir_all(&directory).map_err(|error| io_error(&directory, error))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_standard_directories() {
        let dir = tempfile::tempdir().expect("temp dir");
        let root = dir.path().join("library");
        let paths = LibraryPaths::new(&root);
        paths.create_directories().expect("create dirs");

        assert!(paths.manifest().parent().is_some());
        assert!(paths.originals().is_dir());
        assert!(paths.derived_text().is_dir());
        assert!(paths.tmp().is_dir());
        assert!(paths.plugins().is_dir());
        assert!(paths.ai().is_dir());
    }
}
