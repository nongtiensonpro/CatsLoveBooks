//! LibraRust application layer.
//!
//! Use cases orchestrate domain objects through port traits. This crate must
//! not depend on concrete adapters (SQLite, PDFium, Tantivy, HTTP, UI).

#![forbid(unsafe_code)]

mod error;
mod ports;

pub use error::{AppError, AppResult};
pub use ports::{Clock, RepositoryError, SecretError, SecretStore, WorkRepository};
