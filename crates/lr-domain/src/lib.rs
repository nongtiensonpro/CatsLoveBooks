//! LibraRust domain model.
//!
//! This crate is intentionally free of I/O, async runtimes, databases and UI
//! frameworks. It contains entities, value objects and invariants only.
//!
//! Dependency rule: `lr-domain` must not depend on any other internal crate.

#![forbid(unsafe_code)]

mod error;
mod ids;
mod page;
mod sha256;
mod work;

pub use error::DomainError;
pub use ids::{
    AgentId, AnnotationId, AssetId, BackupRunId, ChunkId, CollectionId, ConversationId,
    DerivativeId, EditionId, ImportBatchId, ImportItemId, IntegrityReportId, JobId, LibraryId,
    MessageId, NoteId, PluginId, ProviderId, SubjectId, TagId, WorkId,
};
pub use page::{PageIndex, PageNumber};
pub use sha256::Sha256;
pub use work::Work;
