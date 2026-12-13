//! SQLite adapter.
//!
//! The database is the source of truth for metadata, jobs and audit events.
//! Migrations are forward-only and embedded into the binary at build time.

#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};
use std::time::Duration;

use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous};

/// Schema version written by the latest embedded migration.
///
/// Increment this only together with a new migration. The value is stored in
/// `library_meta.schema_version` and in `library.json`.
pub const SCHEMA_VERSION: i64 = 1;

/// Embedded migrations. Never edit a migration that has been released.
pub static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("../../migrations");

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("migration error: {0}")]
    Migration(#[from] sqlx::migrate::MigrateError),

    #[error("database does not exist: {0}")]
    MissingDatabase(PathBuf),

    #[error("schema_version is missing from library_meta")]
    MissingSchemaVersion,

    #[error("invalid schema_version: {0}")]
    InvalidSchemaVersion(String),
}

/// Row counts used by diagnostics and the CLI.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LibraryCounts {
    pub works: i64,
    pub editions: i64,
    pub digital_assets: i64,
    pub annotations: i64,
    pub queued_jobs: i64,
    pub running_jobs: i64,
}

/// A migrated library database.
#[derive(Clone, Debug)]
pub struct LibraryDatabase {
    pool: SqlitePool,
}

impl LibraryDatabase {
    /// Opens (creating when needed) a library database and runs migrations.
    ///
    /// WAL mode and foreign keys are enabled per connection. Reads may run
    /// concurrently; write transactions must stay short.
    pub async fn open(path: &Path) -> Result<Self, StoreError> {
        if let Some(parent) = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
        {
            std::fs::create_dir_all(parent)?;
        }

        let options = SqliteConnectOptions::new()
            .filename(path)
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal)
            .synchronous(SqliteSynchronous::Normal)
            .foreign_keys(true)
            .busy_timeout(Duration::from_secs(5));

        let pool = SqlitePoolOptions::new()
            .max_connections(4)
            .acquire_timeout(Duration::from_secs(10))
            .connect_with(options)
            .await?;

        MIGRATOR.run(&pool).await?;

        Ok(Self { pool })
    }

    /// Opens an existing database without running migrations or writing to it.
    ///
    /// Read-only diagnostics must not repair or mutate the library.
    pub async fn open_read_only(path: &Path) -> Result<Self, StoreError> {
        if !path.is_file() {
            return Err(StoreError::MissingDatabase(path.to_path_buf()));
        }

        let options = SqliteConnectOptions::new()
            .filename(path)
            .read_only(true)
            .foreign_keys(true)
            .busy_timeout(Duration::from_secs(5));

        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .acquire_timeout(Duration::from_secs(5))
            .connect_with(options)
            .await?;

        Ok(Self { pool })
    }

    #[must_use]
    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    /// Closes all connections, flushing the WAL.
    pub async fn close(self) {
        self.pool.close().await;
    }

    /// Reads the schema version recorded by migration `0001`.
    pub async fn schema_version(&self) -> Result<i64, StoreError> {
        match self.get_meta("schema_version").await? {
            Some(value) => value
                .parse()
                .map_err(|_| StoreError::InvalidSchemaVersion(value)),
            None => Err(StoreError::MissingSchemaVersion),
        }
    }

    pub async fn get_meta(&self, key: &str) -> Result<Option<String>, StoreError> {
        let value =
            sqlx::query_scalar::<_, String>("SELECT value FROM library_meta WHERE key = ?1")
                .bind(key)
                .fetch_optional(&self.pool)
                .await?;
        Ok(value)
    }

    pub async fn set_meta(&self, key: &str, value: &str) -> Result<(), StoreError> {
        sqlx::query(
            "INSERT INTO library_meta (key, value) VALUES (?1, ?2) \
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        )
        .bind(key)
        .bind(value)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Reads row counts with a single pooled connection per query.
    pub async fn counts(&self) -> Result<LibraryCounts, StoreError> {
        let works = sqlx::query_scalar::<_, i64>("SELECT count(*) FROM works")
            .fetch_one(&self.pool)
            .await?;
        let editions = sqlx::query_scalar::<_, i64>("SELECT count(*) FROM editions")
            .fetch_one(&self.pool)
            .await?;
        let digital_assets = sqlx::query_scalar::<_, i64>("SELECT count(*) FROM digital_assets")
            .fetch_one(&self.pool)
            .await?;
        let annotations = sqlx::query_scalar::<_, i64>("SELECT count(*) FROM annotations")
            .fetch_one(&self.pool)
            .await?;
        let queued_jobs = sqlx::query_scalar::<_, i64>(
            "SELECT count(*) FROM processing_jobs WHERE state = 'queued'",
        )
        .fetch_one(&self.pool)
        .await?;
        let running_jobs = sqlx::query_scalar::<_, i64>(
            "SELECT count(*) FROM processing_jobs WHERE state = 'running'",
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(LibraryCounts {
            works,
            editions,
            digital_assets,
            annotations,
            queued_jobs,
            running_jobs,
        })
    }
}

/// Runs `PRAGMA integrity_check` and returns the first result row.
pub async fn integrity_check(pool: &SqlitePool) -> Result<String, StoreError> {
    let result = sqlx::query_scalar::<_, String>("PRAGMA integrity_check")
        .fetch_one(pool)
        .await?;
    Ok(result)
}

/// Runs `PRAGMA foreign_key_check` and returns the number of violations.
pub async fn foreign_key_violations(pool: &SqlitePool) -> Result<i64, StoreError> {
    let count = sqlx::query_scalar::<_, i64>("SELECT count(*) FROM pragma_foreign_key_check")
        .fetch_one(pool)
        .await?;
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn migrations_create_core_tables() {
        let dir = tempfile::tempdir().expect("temp dir");
        let database = LibraryDatabase::open(&dir.path().join("library.db"))
            .await
            .expect("open database");

        assert_eq!(
            database.schema_version().await.expect("schema version"),
            SCHEMA_VERSION
        );

        let counts = database.counts().await.expect("counts");
        assert_eq!(counts, LibraryCounts::default());

        let foreign_keys: i64 = sqlx::query_scalar("PRAGMA foreign_keys")
            .fetch_one(database.pool())
            .await
            .expect("pragma foreign_keys");
        assert_eq!(foreign_keys, 1);

        database.close().await;
    }

    #[tokio::test]
    async fn meta_round_trips() {
        let dir = tempfile::tempdir().expect("temp dir");
        let database = LibraryDatabase::open(&dir.path().join("library.db"))
            .await
            .expect("open database");

        database
            .set_meta("library_id", "test-library")
            .await
            .expect("set meta");
        assert_eq!(
            database.get_meta("library_id").await.expect("get meta"),
            Some("test-library".to_owned())
        );

        database.close().await;
    }

    #[tokio::test]
    async fn note_links_unique_index_treats_null_page_as_equal() {
        let dir = tempfile::tempdir().expect("temp dir");
        let database = LibraryDatabase::open(&dir.path().join("library.db"))
            .await
            .expect("open database");

        sqlx::query(
            "INSERT INTO notes (id, title, created_at, updated_at) \
             VALUES ('note-1', 'Ghi chú', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        )
        .execute(database.pool())
        .await
        .expect("insert note");

        let insert = "INSERT INTO note_links (note_id, target_type, target_id, page_index) \
                      VALUES ('note-1', 'work', 'work-1', ?1)";

        sqlx::query(insert)
            .bind(Option::<i64>::None)
            .execute(database.pool())
            .await
            .expect("insert first link");
        let duplicate = sqlx::query(insert)
            .bind(Option::<i64>::None)
            .execute(database.pool())
            .await;
        assert!(duplicate.is_err(), "NULL page_index must stay unique");

        sqlx::query(insert)
            .bind(0_i64)
            .execute(database.pool())
            .await
            .expect("page 0 is a different link");
        let duplicate_page = sqlx::query(insert)
            .bind(0_i64)
            .execute(database.pool())
            .await;
        assert!(duplicate_page.is_err(), "duplicate page link must fail");

        database.close().await;
    }

    #[tokio::test]
    async fn read_only_connection_cannot_write() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("library.db");
        let database = LibraryDatabase::open(&path).await.expect("open");
        database
            .set_meta("library_id", "test-library")
            .await
            .expect("set meta");
        database.close().await;

        let database = LibraryDatabase::open_read_only(&path)
            .await
            .expect("open read-only");
        assert_eq!(
            database.schema_version().await.expect("schema version"),
            SCHEMA_VERSION
        );
        assert!(database.set_meta("key", "value").await.is_err());
        database.close().await;
    }

    #[tokio::test]
    async fn read_only_open_rejects_missing_file() {
        let dir = tempfile::tempdir().expect("temp dir");
        let result = LibraryDatabase::open_read_only(&dir.path().join("missing.db")).await;
        assert!(matches!(result, Err(StoreError::MissingDatabase(_))));
    }
}
