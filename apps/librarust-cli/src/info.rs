use std::path::Path;

use anyhow::{Context, Result};
use lr_platform::{LibraryManifest, LibraryPaths};
use lr_store_sqlite::LibraryDatabase;

/// Prints the manifest, schema version and row counts of a library.
pub async fn run(root: &Path) -> Result<()> {
    let paths = LibraryPaths::new(root);
    let manifest = LibraryManifest::load(&paths.manifest())
        .with_context(|| format!("E-LIB-004: không đọc được {}", paths.manifest().display()))?;

    let database = LibraryDatabase::open_read_only(&paths.database())
        .await
        .context("E-LIB-004: không mở được database")?;
    let schema_version = database
        .schema_version()
        .await
        .context("E-LIB-004: không đọc được schema_version")?;
    let counts = database
        .counts()
        .await
        .context("E-LIB-004: không đọc được thống kê")?;
    let database_library_id = database
        .get_meta("library_id")
        .await
        .context("E-LIB-004: không đọc được library_id")?;
    database.close().await;

    let database_bytes = std::fs::metadata(paths.database()).map_or(0, |metadata| metadata.len());

    println!("LibraRust library");
    println!("  Path        : {}", paths.root().display());
    println!("  Library ID  : {}", manifest.library_id);
    println!("  App version : {}", manifest.app_version);
    println!("  Schema      : {}", manifest.schema_version);
    println!("  DB schema   : {schema_version}");
    println!("  Created at  : {}", manifest.created_at);
    println!("  Database    : {database_bytes} bytes");
    println!();
    println!("  Works       : {}", counts.works);
    println!("  Editions    : {}", counts.editions);
    println!("  Assets      : {}", counts.digital_assets);
    println!("  Annotations : {}", counts.annotations);
    println!("  Jobs queued : {}", counts.queued_jobs);
    println!("  Jobs running: {}", counts.running_jobs);

    match database_library_id {
        Some(value) if value == manifest.library_id.to_string() => {}
        Some(value) => println!(
            "\n  Cảnh báo: library_id trong database ({value}) khác manifest ({}).",
            manifest.library_id
        ),
        None => println!("\n  Cảnh báo: database thiếu library_id."),
    }

    Ok(())
}
