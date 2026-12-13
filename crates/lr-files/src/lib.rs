//! Content-addressed blob storage.
//!
//! Layout: `originals/<aa>/<bb>/<sha256>.<ext>` where `aa` and `bb` are the
//! first four hex characters of the digest. Blobs are immutable and read-only
//! after they are written. The database stores the relative path; the file
//! name never comes from the user.

#![forbid(unsafe_code)]

use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};

use lr_domain::Sha256;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256 as Sha2};
use thiserror::Error;

const BUFFER_SIZE: usize = 1024 * 1024;

#[derive(Debug, Error)]
pub enum BlobError {
    #[error("I/O error at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("invalid MIME type: {0}")]
    InvalidMime(String),

    #[error("invalid relative blob path: {0}")]
    InvalidPath(String),

    #[error("existing blob has a different size than the source (possible SHA-256 collision)")]
    HashCollision,

    #[error("blob size overflowed u64")]
    SizeOverflow,
}

fn io_error(path: &Path, source: std::io::Error) -> BlobError {
    BlobError::Io {
        path: path.to_path_buf(),
        source,
    }
}

/// A blob written to the store, ready to be recorded in `blobs`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BlobRef {
    pub sha256: Sha256,
    pub rel_path: String,
    pub byte_size: u64,
    pub mime_type: String,
}

/// Result of verifying a blob on disk.
#[derive(Clone, Copy, Debug)]
pub struct VerifyResult {
    pub exists: bool,
    pub hash_matches: bool,
    pub actual_size: Option<u64>,
}

/// Content-addressed store rooted at a library directory.
#[derive(Clone, Debug)]
pub struct BlobStore {
    root: PathBuf,
    originals: PathBuf,
    temporary: PathBuf,
}

impl BlobStore {
    #[must_use]
    pub fn new(library_root: impl Into<PathBuf>) -> Self {
        let root = library_root.into();
        let originals = root.join("originals");
        let temporary = root.join("cache").join("tmp");
        Self {
            root,
            originals,
            temporary,
        }
    }

    /// Copies a file into the store, returning its digest and relative path.
    ///
    /// The file is read once, hashed while copying to a temporary file, then
    /// renamed into place. Identical content is never written twice.
    pub fn put_file(&self, source: &Path, mime_type: &str) -> Result<BlobRef, BlobError> {
        let mime_type = normalize_mime(mime_type)?;
        fs::create_dir_all(&self.temporary).map_err(|error| io_error(&self.temporary, error))?;

        let mut input = File::open(source).map_err(|error| io_error(source, error))?;
        let mut temporary = tempfile::NamedTempFile::new_in(&self.temporary)
            .map_err(|error| io_error(source, error))?;

        let mut hasher = Sha2::new();
        let mut buffer = vec![0_u8; BUFFER_SIZE];
        let mut byte_size: u64 = 0;

        loop {
            let read = input
                .read(&mut buffer)
                .map_err(|error| io_error(source, error))?;
            if read == 0 {
                break;
            }
            hasher.update(&buffer[..read]);
            temporary
                .write_all(&buffer[..read])
                .map_err(|error| io_error(source, error))?;
            let read = u64::try_from(read).map_err(|_| BlobError::SizeOverflow)?;
            byte_size = byte_size.checked_add(read).ok_or(BlobError::SizeOverflow)?;
        }

        temporary
            .as_file()
            .sync_all()
            .map_err(|error| io_error(source, error))?;

        let digest = hasher.finalize();
        let mut bytes = [0_u8; 32];
        bytes.copy_from_slice(&digest);
        let sha256 = Sha256::from_bytes(bytes);
        let hex = sha256.to_hex();

        if let Some(existing) = self.find_path(&sha256)? {
            let metadata = fs::metadata(&existing).map_err(|error| io_error(&existing, error))?;
            if metadata.len() != byte_size {
                return Err(BlobError::HashCollision);
            }
            drop(temporary);
            return Ok(BlobRef {
                sha256,
                rel_path: self.relative_path(&existing)?,
                byte_size,
                mime_type,
            });
        }

        let directory = self.originals.join(&hex[0..2]).join(&hex[2..4]);
        fs::create_dir_all(&directory).map_err(|error| io_error(&directory, error))?;

        let extension = extension_for(&mime_type, source);
        let destination = directory.join(format!("{hex}.{extension}"));
        temporary
            .persist(&destination)
            .map_err(|error| io_error(&destination, error.error))?;
        mark_read_only(&destination)?;

        Ok(BlobRef {
            sha256,
            rel_path: self.relative_path(&destination)?,
            byte_size,
            mime_type,
        })
    }

    /// Re-hashes a stored blob and compares it with its name.
    pub fn verify(&self, sha256: &Sha256) -> Result<VerifyResult, BlobError> {
        let Some(path) = self.find_path(sha256)? else {
            return Ok(VerifyResult {
                exists: false,
                hash_matches: false,
                actual_size: None,
            });
        };

        let metadata = fs::metadata(&path).map_err(|error| io_error(&path, error))?;
        let mut file = File::open(&path).map_err(|error| io_error(&path, error))?;
        let mut hasher = Sha2::new();
        let mut buffer = vec![0_u8; BUFFER_SIZE];

        loop {
            let read = file
                .read(&mut buffer)
                .map_err(|error| io_error(&path, error))?;
            if read == 0 {
                break;
            }
            hasher.update(&buffer[..read]);
        }

        let digest = hasher.finalize();
        let mut bytes = [0_u8; 32];
        bytes.copy_from_slice(&digest);
        let computed = Sha256::from_bytes(bytes);

        Ok(VerifyResult {
            exists: true,
            hash_matches: &computed == sha256,
            actual_size: Some(metadata.len()),
        })
    }

    /// Opens a stored blob for reading.
    pub fn open(&self, sha256: &Sha256) -> Result<Option<File>, BlobError> {
        let Some(path) = self.find_path(sha256)? else {
            return Ok(None);
        };
        File::open(&path)
            .map(Some)
            .map_err(|error| io_error(&path, error))
    }

    /// Resolves a relative path from `BlobRef` against the library root,
    /// rejecting absolute paths, parent traversal and Windows prefixes.
    pub fn path_for(&self, blob: &BlobRef) -> Result<PathBuf, BlobError> {
        let relative = Path::new(&blob.rel_path);
        let unsafe_path = relative.is_absolute()
            || relative.components().any(|component| {
                matches!(
                    component,
                    Component::ParentDir | Component::RootDir | Component::Prefix(_)
                )
            });
        if unsafe_path {
            return Err(BlobError::InvalidPath(blob.rel_path.clone()));
        }
        Ok(self.root.join(relative))
    }

    fn find_path(&self, sha256: &Sha256) -> Result<Option<PathBuf>, BlobError> {
        let hex = sha256.to_hex();
        let directory = self.originals.join(&hex[0..2]).join(&hex[2..4]);

        let entries = match fs::read_dir(&directory) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(io_error(&directory, error)),
        };

        for entry in entries {
            let entry = entry.map_err(|error| io_error(&directory, error))?;
            let name = entry.file_name();
            let Some(name) = name.to_str() else {
                continue;
            };
            if name.starts_with(&hex) {
                return Ok(Some(entry.path()));
            }
        }
        Ok(None)
    }

    fn relative_path(&self, path: &Path) -> Result<String, BlobError> {
        let relative = path
            .strip_prefix(&self.root)
            .map_err(|_| BlobError::InvalidPath(path.display().to_string()))?;
        Ok(relative.to_string_lossy().replace('\\', "/"))
    }
}

fn normalize_mime(value: &str) -> Result<String, BlobError> {
    let mime = value.trim().to_ascii_lowercase();
    let invalid = mime.is_empty()
        || mime.len() > 127
        || mime
            .chars()
            .any(|character| character.is_control() || character == ' ');
    if invalid {
        return Err(BlobError::InvalidMime(value.to_owned()));
    }
    Ok(mime)
}

fn extension_for(mime: &str, source: &Path) -> String {
    let from_mime = match mime {
        "application/pdf" => Some("pdf"),
        "application/epub+zip" => Some("epub"),
        "image/tiff" => Some("tiff"),
        "image/png" => Some("png"),
        "image/jpeg" => Some("jpg"),
        "image/webp" => Some("webp"),
        _ => None,
    };
    if let Some(extension) = from_mime {
        return extension.to_owned();
    }

    source
        .extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_lowercase)
        .filter(|extension| {
            !extension.is_empty()
                && extension.len() <= 10
                && extension
                    .chars()
                    .all(|character| character.is_ascii_alphanumeric())
        })
        .unwrap_or_else(|| "bin".to_owned())
}

fn mark_read_only(path: &Path) -> Result<(), BlobError> {
    let mut permissions = fs::metadata(path)
        .map_err(|error| io_error(path, error))?
        .permissions();
    permissions.set_readonly(true);
    fs::set_permissions(path, permissions).map_err(|error| io_error(path, error))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EMPTY_SHA256: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

    fn write_sample(root: &Path) -> PathBuf {
        let path = root.join("sample.pdf");
        fs::write(&path, b"%PDF-1.4\nLibraRust sample\n").expect("write sample");
        path
    }

    #[test]
    fn deduplicates_identical_content() {
        let dir = tempfile::tempdir().expect("temp dir");
        let store = BlobStore::new(dir.path());
        let source = write_sample(dir.path());

        let first = store
            .put_file(&source, "application/pdf")
            .expect("first put");
        let second = store
            .put_file(&source, "application/pdf")
            .expect("second put");

        assert_eq!(first.sha256, second.sha256);
        assert_eq!(first.rel_path, second.rel_path);
        assert!(dir.path().join(&first.rel_path).is_file());
        assert!(
            std::path::Path::new(&first.rel_path)
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("pdf"))
        );
    }

    #[test]
    fn empty_file_matches_known_digest() {
        let dir = tempfile::tempdir().expect("temp dir");
        let store = BlobStore::new(dir.path());
        let source = dir.path().join("empty.bin");
        fs::write(&source, b"").expect("write empty");

        let blob = store
            .put_file(&source, "application/octet-stream")
            .expect("put");
        assert_eq!(blob.sha256.to_hex(), EMPTY_SHA256);
        assert_eq!(blob.byte_size, 0);
    }

    #[test]
    #[allow(clippy::permissions_set_readonly_false)]
    fn verify_detects_tampering() {
        let dir = tempfile::tempdir().expect("temp dir");
        let store = BlobStore::new(dir.path());
        let source = write_sample(dir.path());
        let blob = store.put_file(&source, "application/pdf").expect("put");
        let stored = dir.path().join(&blob.rel_path);

        // Blobs are stored read-only. This test deliberately clears the
        // attribute to simulate tampering on Windows, then appends bytes.
        let mut permissions = fs::metadata(&stored).expect("metadata").permissions();
        permissions.set_readonly(false);
        fs::set_permissions(&stored, permissions).expect("make writable");
        let mut file = fs::OpenOptions::new()
            .append(true)
            .open(&stored)
            .expect("open append");
        file.write_all(b"tampered").expect("append");
        drop(file);

        let result = store.verify(&blob.sha256).expect("verify");
        assert!(result.exists);
        assert!(!result.hash_matches);
        assert_eq!(result.actual_size, Some(blob.byte_size + 8));
    }

    #[test]
    fn same_content_with_different_mime_reuses_blob() {
        let dir = tempfile::tempdir().expect("temp dir");
        let store = BlobStore::new(dir.path());
        let source = write_sample(dir.path());

        let first = store.put_file(&source, "application/pdf").expect("first");
        let second = store
            .put_file(&source, "application/octet-stream")
            .expect("second");

        assert_eq!(first.sha256, second.sha256);
        assert_eq!(first.rel_path, second.rel_path);
    }

    #[test]
    fn rejects_traversal_in_blob_ref() {
        let dir = tempfile::tempdir().expect("temp dir");
        let store = BlobStore::new(dir.path());
        let blob = BlobRef {
            sha256: Sha256::from_hex(EMPTY_SHA256).expect("digest"),
            rel_path: "../outside.pdf".to_owned(),
            byte_size: 0,
            mime_type: "application/pdf".to_owned(),
        };
        assert!(matches!(
            store.path_for(&blob),
            Err(BlobError::InvalidPath(_))
        ));
    }
}
