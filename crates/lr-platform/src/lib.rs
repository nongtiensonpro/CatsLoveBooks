//! Platform utilities shared by the desktop app and CLI.
//!
//! This crate owns OS-specific paths, configuration files, the library
//! manifest, logging setup and the system clock.

#![forbid(unsafe_code)]

pub mod clock;
pub mod config;
mod error;
pub mod logging;
pub mod manifest;
pub mod paths;

pub use clock::SystemClock;
pub use config::{AppConfig, Theme};
pub use error::PlatformError;
pub use manifest::LibraryManifest;
pub use paths::{AppPaths, LibraryPaths};
