use std::path::Path;

use anyhow::{Context, Result, bail};
use lr_domain::LibraryId;
use lr_platform::{LibraryManifest, LibraryPaths};
use lr_store_sqlite::LibraryDatabase;

/// Creates the directory layout, database and manifest for a new library.
///
/// The database is created before the manifest. If manifest creation fails,
/// a retry reuses the `library_id` already stored in `library_meta`, so the
/// two files cannot disagree.
pub async fn run(root: &Path) -> Result<()> {
    let paths = LibraryPaths::new(root);
    if paths.manifest().exists() {
        bail!(
            "E-LIB-002: thư viện đã được khởi tạo tại {}",
            paths.manifest().display()
        );
    }

    paths
        .create_directories()
        .context("E-LIB-001: không tạo được cấu trúc thư mục")?;

    let database = LibraryDatabase::open(&paths.database())
        .await
        .context("E-LIB-001: không mở được database")?;

    let library_id = if let Some(value) = database
        .get_meta("library_id")
        .await
        .context("E-LIB-003: không đọc được library_id")?
    {
        LibraryId::parse(&value).context("E-LIB-003: library_id trong database không hợp lệ")?
    } else {
        let library_id = LibraryId::new();
        database
            .set_meta("library_id", &library_id.to_string())
            .await
            .context("E-LIB-003: không ghi được library_id")?;
        library_id
    };

    database
        .set_meta("app_version", env!("CARGO_PKG_VERSION"))
        .await
        .context("E-LIB-003: không ghi được app_version")?;

    let schema_version = database
        .schema_version()
        .await
        .context("E-LIB-003: database chưa có schema_version")?;
    let schema_version =
        u32::try_from(schema_version).context("E-LIB-003: schema_version nằm ngoài phạm vi u32")?;

    LibraryManifest::new(library_id, schema_version, env!("CARGO_PKG_VERSION"))
        .save(&paths.manifest())
        .context("E-LIB-001: không ghi được library.json")?;

    database.close().await;

    println!("Đã khởi tạo thư viện LibraRust.");
    println!("  Thư mục : {}", paths.root().display());
    println!("  Library : {library_id}");
    println!("  Schema  : {schema_version}");
    println!();
    println!("Cấu trúc chuẩn:");
    for entry in [
        "library.json",
        "library.db",
        "originals/",
        "derived/",
        "index/",
        "cache/",
        "trash/",
        "backups/",
        "logs/",
        "plugins/",
        "ai/",
    ] {
        println!("  {entry}");
    }

    Ok(())
}
