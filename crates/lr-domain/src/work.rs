use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::{DomainError, WorkId};

/// An abstract work: the intellectual content, independent of any edition.
///
/// A work may have zero or more editions; each edition may have zero or more
/// digital assets. `Work` never references a file directly.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Work {
    id: WorkId,
    title: String,
    subtitle: Option<String>,
    language_code: Option<String>,
    created_at: Timestamp,
    updated_at: Timestamp,
}

impl Work {
    /// Creates a work with a trimmed, non-empty title.
    pub fn new(title: impl Into<String>, created_at: Timestamp) -> Result<Self, DomainError> {
        let title = title.into().trim().to_owned();
        if title.is_empty() {
            return Err(DomainError::EmptyTitle);
        }

        Ok(Self {
            id: WorkId::new(),
            title,
            subtitle: None,
            language_code: None,
            created_at,
            updated_at: created_at,
        })
    }

    #[must_use]
    pub const fn id(&self) -> WorkId {
        self.id
    }

    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    #[must_use]
    pub fn subtitle(&self) -> Option<&str> {
        self.subtitle.as_deref()
    }

    #[must_use]
    pub fn language_code(&self) -> Option<&str> {
        self.language_code.as_deref()
    }

    #[must_use]
    pub const fn created_at(&self) -> Timestamp {
        self.created_at
    }

    #[must_use]
    pub const fn updated_at(&self) -> Timestamp {
        self.updated_at
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn now() -> Timestamp {
        Timestamp::from_second(1_800_000_000).expect("valid timestamp")
    }

    #[test]
    fn trims_title_and_sets_timestamps() {
        let work = Work::new("  Lịch sử Việt Nam  ", now()).expect("valid work");
        assert_eq!(work.title(), "Lịch sử Việt Nam");
        assert_eq!(work.created_at(), now());
        assert_eq!(work.updated_at(), now());
        assert_eq!(work.id().as_uuid().get_version_num(), 7);
    }

    #[test]
    fn rejects_empty_or_whitespace_title() {
        assert_eq!(Work::new("", now()).unwrap_err(), DomainError::EmptyTitle);
        assert_eq!(
            Work::new("   ", now()).unwrap_err(),
            DomainError::EmptyTitle
        );
    }
}
