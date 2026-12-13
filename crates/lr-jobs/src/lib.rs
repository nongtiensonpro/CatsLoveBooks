//! Background job state machine.
//!
//! Jobs are persisted in SQLite; this crate contains only the pure state
//! machine and the vocabulary shared by the queue and the workers. It performs
//! no I/O and knows nothing about the database or the runtime.
//!
//! ```text
//! queued ──► running ──► succeeded
//!   │          │
//!   │          ├──► failed ──► queued (retry)
//!   │          │        └────► cancelled
//!   │          ├──► interrupted ──► queued (resume)
//!   │          └──► cancelled
//!   └──► cancelled
//! ```

#![forbid(unsafe_code)]

use lr_domain::JobId;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Kinds of work the queue can run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobKind {
    Import,
    PdfText,
    Ocr,
    Thumbnail,
    Index,
    Embedding,
    Export,
    Backup,
    Restore,
    Integrity,
    Gc,
}

impl JobKind {
    /// Stable string stored in `processing_jobs.kind`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Import => "import",
            Self::PdfText => "pdf_text",
            Self::Ocr => "ocr",
            Self::Thumbnail => "thumbnail",
            Self::Index => "index",
            Self::Embedding => "embedding",
            Self::Export => "export",
            Self::Backup => "backup",
            Self::Restore => "restore",
            Self::Integrity => "integrity",
            Self::Gc => "gc",
        }
    }

    pub fn parse(value: &str) -> Result<Self, JobError> {
        match value {
            "import" => Ok(Self::Import),
            "pdf_text" => Ok(Self::PdfText),
            "ocr" => Ok(Self::Ocr),
            "thumbnail" => Ok(Self::Thumbnail),
            "index" => Ok(Self::Index),
            "embedding" => Ok(Self::Embedding),
            "export" => Ok(Self::Export),
            "backup" => Ok(Self::Backup),
            "restore" => Ok(Self::Restore),
            "integrity" => Ok(Self::Integrity),
            "gc" => Ok(Self::Gc),
            other => Err(JobError::UnknownKind(other.to_owned())),
        }
    }
}

impl std::fmt::Display for JobKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Persisted state of a job.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobState {
    Queued,
    Running,
    Succeeded,
    Failed,
    Cancelled,
    Interrupted,
}

impl JobState {
    /// Stable string stored in `processing_jobs.state`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Running => "running",
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
            Self::Interrupted => "interrupted",
        }
    }

    pub fn parse(value: &str) -> Result<Self, JobError> {
        match value {
            "queued" => Ok(Self::Queued),
            "running" => Ok(Self::Running),
            "succeeded" => Ok(Self::Succeeded),
            "failed" => Ok(Self::Failed),
            "cancelled" => Ok(Self::Cancelled),
            "interrupted" => Ok(Self::Interrupted),
            other => Err(JobError::UnknownState(other.to_owned())),
        }
    }

    /// Terminal states never move again.
    #[must_use]
    pub const fn is_terminal(self) -> bool {
        matches!(self, Self::Succeeded | Self::Cancelled)
    }

    /// Returns whether the state machine allows this edge.
    #[must_use]
    pub const fn can_transition_to(self, next: Self) -> bool {
        matches!(
            (self, next),
            (Self::Queued, Self::Running | Self::Cancelled)
                | (
                    Self::Running,
                    Self::Succeeded | Self::Failed | Self::Cancelled | Self::Interrupted
                )
                | (
                    Self::Failed | Self::Interrupted,
                    Self::Queued | Self::Cancelled
                )
        )
    }
}

impl std::fmt::Display for JobState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// What the queue should do after a failed attempt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RetryDecision {
    /// Attempts remain: move the job back to `queued`.
    Retry,
    /// No attempts remain: leave the job in `failed`.
    Exhausted,
}

/// A job and its lifecycle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Job {
    id: JobId,
    kind: JobKind,
    state: JobState,
    attempts: u32,
    max_attempts: u32,
}

impl Job {
    /// Creates a queued job with at least one allowed attempt.
    pub fn queued(kind: JobKind, max_attempts: u32) -> Result<Self, JobError> {
        if max_attempts == 0 {
            return Err(JobError::InvalidMaxAttempts);
        }
        Ok(Self {
            id: JobId::new(),
            kind,
            state: JobState::Queued,
            attempts: 0,
            max_attempts,
        })
    }

    #[must_use]
    pub const fn id(&self) -> JobId {
        self.id
    }

    #[must_use]
    pub const fn kind(&self) -> JobKind {
        self.kind
    }

    #[must_use]
    pub const fn state(&self) -> JobState {
        self.state
    }

    #[must_use]
    pub const fn attempts(&self) -> u32 {
        self.attempts
    }

    #[must_use]
    pub const fn max_attempts(&self) -> u32 {
        self.max_attempts
    }

    /// Moves the job to `next`, rejecting edges not in the state machine.
    pub fn transition(&mut self, next: JobState) -> Result<(), JobError> {
        if !self.state.can_transition_to(next) {
            return Err(JobError::InvalidTransition {
                from: self.state,
                to: next,
            });
        }
        self.state = next;
        Ok(())
    }

    pub fn start(&mut self) -> Result<(), JobError> {
        self.transition(JobState::Running)
    }

    pub fn succeed(&mut self) -> Result<(), JobError> {
        self.transition(JobState::Succeeded)
    }

    /// Records a failed attempt and tells the caller whether to retry.
    ///
    /// On `Retry` the caller is responsible for calling [`Self::requeue`] once
    /// the backoff delay has elapsed.
    pub fn fail(&mut self) -> Result<RetryDecision, JobError> {
        self.transition(JobState::Failed)?;
        self.attempts = self.attempts.saturating_add(1);
        if self.attempts < self.max_attempts {
            Ok(RetryDecision::Retry)
        } else {
            Ok(RetryDecision::Exhausted)
        }
    }

    pub fn requeue(&mut self) -> Result<(), JobError> {
        if self.state == JobState::Failed && self.attempts >= self.max_attempts {
            return Err(JobError::AttemptsExhausted {
                attempts: self.attempts,
                max_attempts: self.max_attempts,
            });
        }
        self.transition(JobState::Queued)
    }

    pub fn interrupt(&mut self) -> Result<(), JobError> {
        self.transition(JobState::Interrupted)
    }

    pub fn cancel(&mut self) -> Result<(), JobError> {
        self.transition(JobState::Cancelled)
    }
}

/// Errors raised by the job state machine.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum JobError {
    #[error("unknown job kind `{0}`")]
    UnknownKind(String),

    #[error("unknown job state `{0}`")]
    UnknownState(String),

    #[error("invalid job transition {from} -> {to}")]
    InvalidTransition { from: JobState, to: JobState },

    #[error("max_attempts must be at least 1")]
    InvalidMaxAttempts,

    #[error("job has no attempts left ({attempts}/{max_attempts})")]
    AttemptsExhausted { attempts: u32, max_attempts: u32 },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kind_round_trips_through_database_strings() {
        for kind in [
            JobKind::Import,
            JobKind::PdfText,
            JobKind::Ocr,
            JobKind::Thumbnail,
            JobKind::Index,
            JobKind::Embedding,
            JobKind::Export,
            JobKind::Backup,
            JobKind::Restore,
            JobKind::Integrity,
            JobKind::Gc,
        ] {
            assert_eq!(JobKind::parse(kind.as_str()), Ok(kind));
        }
        assert!(matches!(
            JobKind::parse("unknown"),
            Err(JobError::UnknownKind(_))
        ));
    }

    #[test]
    fn state_round_trips_through_database_strings() {
        for state in [
            JobState::Queued,
            JobState::Running,
            JobState::Succeeded,
            JobState::Failed,
            JobState::Cancelled,
            JobState::Interrupted,
        ] {
            assert_eq!(JobState::parse(state.as_str()), Ok(state));
        }
        assert!(matches!(
            JobState::parse("unknown"),
            Err(JobError::UnknownState(_))
        ));
    }

    #[test]
    fn happy_path_runs_to_success() {
        let mut job = Job::queued(JobKind::Ocr, 3).expect("valid job");
        job.start().expect("start");
        assert_eq!(job.state(), JobState::Running);
        job.succeed().expect("succeed");
        assert_eq!(job.state(), JobState::Succeeded);
        assert!(job.state().is_terminal());
        assert!(job.start().is_err());
    }

    #[test]
    fn failed_job_retries_until_attempts_are_exhausted() {
        let mut job = Job::queued(JobKind::Index, 2).expect("valid job");

        job.start().expect("start");
        assert_eq!(job.fail(), Ok(RetryDecision::Retry));
        assert_eq!(job.attempts(), 1);
        job.requeue().expect("requeue");

        job.start().expect("start again");
        assert_eq!(job.fail(), Ok(RetryDecision::Exhausted));
        assert_eq!(job.attempts(), 2);
        assert!(matches!(
            job.requeue(),
            Err(JobError::AttemptsExhausted {
                attempts: 2,
                max_attempts: 2
            })
        ));
    }

    #[test]
    fn interrupted_job_can_resume() {
        let mut job = Job::queued(JobKind::Backup, 1).expect("valid job");
        job.start().expect("start");
        job.interrupt().expect("interrupt");
        job.requeue().expect("resume");
        assert_eq!(job.state(), JobState::Queued);
    }

    #[test]
    fn rejects_invalid_edges_and_zero_attempts() {
        assert_eq!(
            Job::queued(JobKind::Gc, 0).unwrap_err(),
            JobError::InvalidMaxAttempts
        );
        let mut job = Job::queued(JobKind::Gc, 1).expect("valid job");
        assert!(job.succeed().is_err());
        job.cancel().expect("cancel queued job");
        assert!(job.start().is_err());
    }

    #[test]
    fn transition_matrix_is_symmetric_with_terminal_states() {
        let states = [
            JobState::Queued,
            JobState::Running,
            JobState::Succeeded,
            JobState::Failed,
            JobState::Cancelled,
            JobState::Interrupted,
        ];
        for state in states {
            for next in states {
                if state.is_terminal() {
                    assert!(!state.can_transition_to(next));
                }
            }
        }
    }
}
