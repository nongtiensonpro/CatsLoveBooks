use std::{fmt, str::FromStr};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

macro_rules! define_id {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(Uuid);

        impl $name {
            /// Creates a new time-ordered identifier.
            #[must_use]
            pub fn new() -> Self {
                Self(Uuid::now_v7())
            }

            /// Wraps an existing UUID.
            #[must_use]
            pub const fn from_uuid(value: Uuid) -> Self {
                Self(value)
            }

            /// Returns the underlying UUID.
            #[must_use]
            pub const fn as_uuid(&self) -> &Uuid {
                &self.0
            }

            /// Parses a hyphenated or simple UUID string.
            pub fn parse(value: &str) -> Result<Self, uuid::Error> {
                Ok(Self(Uuid::parse_str(value)?))
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(f)
            }
        }

        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, concat!(stringify!($name), "({})"), self.0)
            }
        }

        impl FromStr for $name {
            type Err = uuid::Error;

            fn from_str(value: &str) -> Result<Self, Self::Err> {
                Self::parse(value)
            }
        }

        impl From<Uuid> for $name {
            fn from(value: Uuid) -> Self {
                Self(value)
            }
        }

        impl From<$name> for Uuid {
            fn from(value: $name) -> Self {
                value.0
            }
        }
    };
}

define_id!(
    /// Identifies a library (one database plus its blob store).
    LibraryId
);
define_id!(
    /// Identifies an abstract work, independent of any edition.
    WorkId
);
define_id!(
    /// Identifies a concrete edition of a work.
    EditionId
);
define_id!(
    /// Identifies a digital file attached to an edition.
    AssetId
);
define_id!(
    /// Identifies a person or organization (author, translator, publisher).
    AgentId
);
define_id!(
    /// Identifies a collection.
    CollectionId
);
define_id!(
    /// Identifies a tag.
    TagId
);
define_id!(
    /// Identifies a subject heading.
    SubjectId
);
define_id!(
    /// Identifies an annotation (highlight, note, bookmark, drawing).
    AnnotationId
);
define_id!(
    /// Identifies a standalone markdown note.
    NoteId
);
define_id!(
    /// Identifies a batch import.
    ImportBatchId
);
define_id!(
    /// Identifies one item inside an import batch.
    ImportItemId
);
define_id!(
    /// Identifies a background processing job.
    JobId
);
define_id!(
    /// Identifies an AI conversation.
    ConversationId
);
define_id!(
    /// Identifies one message inside a conversation.
    MessageId
);
define_id!(
    /// Identifies a configured AI provider entry.
    ProviderId
);
define_id!(
    /// Identifies a text chunk used for retrieval.
    ChunkId
);
define_id!(
    /// Identifies an installed plugin.
    PluginId
);
define_id!(
    /// Identifies a derived asset record.
    DerivativeId
);
define_id!(
    /// Identifies a backup run.
    BackupRunId
);
define_id!(
    /// Identifies an integrity report.
    IntegrityReportId
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_ids_are_uuid_v7() {
        let id = WorkId::new();
        assert_eq!(id.as_uuid().get_version_num(), 7);
    }

    #[test]
    fn id_round_trips_through_string() {
        let id = AssetId::new();
        let parsed = AssetId::parse(&id.to_string()).expect("valid id");
        assert_eq!(id, parsed);
    }

    #[test]
    fn distinct_id_types_do_not_mix() {
        let work = WorkId::new();
        let edition = EditionId::new();
        assert_ne!(work.as_uuid(), edition.as_uuid());
    }
}
