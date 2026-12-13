use thiserror::Error;

/// User-visible application error with a stable code.
///
/// Codes follow `E-<AREA>-NNN`, for example `E-LIB-001`. Messages are safe to
/// show in the UI and must never contain secrets or document content.
#[derive(Debug, Error)]
pub enum AppError {
    #[error("[{code}] {message}")]
    Validation { code: &'static str, message: String },

    #[error("[{code}] {message}")]
    NotFound { code: &'static str, message: String },

    #[error("[{code}] {message}")]
    Conflict { code: &'static str, message: String },

    #[error("[{code}] internal error")]
    Internal {
        code: &'static str,
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },
}

impl AppError {
    #[must_use]
    pub fn validation(code: &'static str, message: impl Into<String>) -> Self {
        Self::Validation {
            code,
            message: message.into(),
        }
    }

    #[must_use]
    pub fn not_found(code: &'static str, message: impl Into<String>) -> Self {
        Self::NotFound {
            code,
            message: message.into(),
        }
    }

    #[must_use]
    pub fn conflict(code: &'static str, message: impl Into<String>) -> Self {
        Self::Conflict {
            code,
            message: message.into(),
        }
    }

    #[must_use]
    pub fn internal(
        code: &'static str,
        source: impl std::error::Error + Send + Sync + 'static,
    ) -> Self {
        Self::Internal {
            code,
            source: Box::new(source),
        }
    }

    /// Returns the stable error code.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Validation { code, .. }
            | Self::NotFound { code, .. }
            | Self::Conflict { code, .. }
            | Self::Internal { code, .. } => code,
        }
    }
}

/// Convenience alias for application results.
pub type AppResult<T> = Result<T, AppError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposes_error_code() {
        let error = AppError::validation("E-TEST-001", "bad input");
        assert_eq!(error.code(), "E-TEST-001");
        assert_eq!(error.to_string(), "[E-TEST-001] bad input");
    }
}
