use std::path::{Path, PathBuf};

use thiserror::Error;

/// Errors raised by platform utilities.
#[derive(Debug, Error)]
pub enum PlatformError {
    #[error("environment variable {0} is not set")]
    MissingEnv(String),

    #[error("I/O error at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("invalid JSON in {path}: {source}")]
    Json {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },

    #[error("library manifest already exists: {0}")]
    ManifestExists(PathBuf),

    #[error("invalid library manifest: {0}")]
    InvalidManifest(String),

    #[error("unsupported library format version: {0}")]
    UnsupportedManifestVersion(u32),
}

pub(crate) fn io_error(path: &Path, source: std::io::Error) -> PlatformError {
    PlatformError::Io {
        path: path.to_path_buf(),
        source,
    }
}

pub(crate) fn json_error(path: &Path, source: serde_json::Error) -> PlatformError {
    PlatformError::Json {
        path: path.to_path_buf(),
        source,
    }
}
