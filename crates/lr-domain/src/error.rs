use thiserror::Error;

/// Errors raised by domain invariants.
///
/// Domain errors never contain user content, secrets or I/O details.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum DomainError {
    #[error("SHA-256 must be exactly 64 hexadecimal characters")]
    InvalidSha256,

    #[error("title must not be empty")]
    EmptyTitle,

    #[error("page number is one-based and must be greater than zero")]
    InvalidPageNumber,
}
