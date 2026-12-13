use async_trait::async_trait;
use jiff::Timestamp;
use lr_domain::{Work, WorkId};
use thiserror::Error;

/// Time source. Implementations must return UTC timestamps.
pub trait Clock: Send + Sync {
    fn now(&self) -> Timestamp;
}

/// Persistence errors raised by repository adapters.
#[derive(Debug, Error)]
pub enum RepositoryError {
    #[error("record not found")]
    NotFound,

    #[error("conflict: {0}")]
    Conflict(String),

    #[error("storage failure: {0}")]
    Storage(String),
}

/// Persistence port for works.
#[async_trait]
pub trait WorkRepository: Send + Sync {
    async fn insert(&self, work: &Work) -> Result<(), RepositoryError>;
    async fn get(&self, id: WorkId) -> Result<Option<Work>, RepositoryError>;
}

/// Errors raised by a secret store.
#[derive(Debug, Error)]
pub enum SecretError {
    #[error("secret store is unavailable: {0}")]
    Unavailable(String),

    #[error("secret not found")]
    NotFound,

    #[error("secret store failure: {0}")]
    Failure(String),
}

/// Port for Windows Credential Manager (or a test double).
///
/// Values must never be logged or written to the database.
pub trait SecretStore: Send + Sync {
    fn set(&self, key: &str, value: &str) -> Result<(), SecretError>;
    fn get(&self, key: &str) -> Result<Option<String>, SecretError>;
    fn delete(&self, key: &str) -> Result<(), SecretError>;
}
