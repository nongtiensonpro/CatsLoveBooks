use std::path::Path;
use std::process::ExitCode;

use lr_domain::LibraryId;
use lr_platform::{LibraryManifest, LibraryPaths};
use lr_store_sqlite::{LibraryDatabase, SCHEMA_VERSION, foreign_key_violations, integrity_check};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Status {
    Ok,
    Warn,
    Fail,
}

struct Check {
    name: &'static str,
    status: Status,
    detail: String,
}

#[derive(Default)]
struct Report {
    checks: Vec<Check>,
}

impl Report {
    fn ok(&mut self, name: &'static str, detail: impl Into<String>) {
        self.push(name, Status::Ok, detail);
    }

    fn warn(&mut self, name: &'static str, detail: impl Into<String>) {
        self.push(name, Status::Warn, detail);
    }

    fn fail(&mut self, name: &'static str, detail: impl Into<String>) {
        self.push(name, Status::Fail, detail);
    }

    fn push(&mut self, name: &'static str, status: Status, detail: impl Into<String>) {
        self.checks.push(Check {
            name,
            status,
            detail: detail.into(),
        });
    }

    fn count(&self, status: Status) -> usize {
        self.checks
            .iter()
            .filter(|check| check.status == status)
            .count()
    }

    fn print(&self, root: &Path) {
        println!("LibraRust doctor");
        println!("Thư viện: {}", root.display());
        println!();

        for check in &self.checks {
            let tag = match check.status {
                Status::Ok => "ok",
                Status::Warn => "warn",
                Status::Fail => "fail",
            };
            println!("[{tag:>4}] {:<12} {}", check.name, check.detail);
        }

        println!();
        println!(
            "Kết quả: {} đạt, {} cảnh báo, {} lỗi",
            self.count(Status::Ok),
            self.count(Status::Warn),
            self.count(Status::Fail),
        );
    }
}

/// Diagnoses a library without modifying it.
///
/// The command exits with failure when at least one check fails; warnings do
/// not change the exit code.
pub async fn run(root: &Path) -> ExitCode {
    let paths = LibraryPaths::new(root);
    let mut report = Report::default();

    let manifest = check_manifest(&paths, &mut report);
    check_directories(&paths, &mut report);
    let database = check_database(&paths, &mut report).await;
    if let Some(database) = database.as_ref() {
        check_schema(manifest.as_ref(), database, &mut report).await;
        check_integrity(database, &mut report).await;
    }
    check_writable(&paths, &mut report);

    if let Some(database) = database {
        database.close().await;
    }

    report.print(paths.root());
    if report.count(Status::Fail) == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn check_manifest(paths: &LibraryPaths, report: &mut Report) -> Option<LibraryManifest> {
    match LibraryManifest::load(&paths.manifest()) {
        Ok(manifest) => {
            report.ok("manifest", format!("format v{}", manifest.format_version));
            Some(manifest)
        }
        Err(error) => {
            report.fail("manifest", error.to_string());
            None
        }
    }
}

fn check_directories(paths: &LibraryPaths, report: &mut Report) {
    let required = paths.required_directories();
    let total = required.len();
    let missing: Vec<String> = required
        .into_iter()
        .filter(|path| !path.is_dir())
        .map(|path| {
            path.strip_prefix(paths.root())
                .unwrap_or(&path)
                .display()
                .to_string()
        })
        .collect();

    if missing.is_empty() {
        report.ok("directories", format!("{total}/{total} thư mục tồn tại"));
    } else {
        report.fail("directories", format!("thiếu: {}", missing.join(", ")));
    }
}

async fn check_database(paths: &LibraryPaths, report: &mut Report) -> Option<LibraryDatabase> {
    let path = paths.database();
    if !path.is_file() {
        report.fail("database", format!("không tìm thấy {}", path.display()));
        return None;
    }

    let size = std::fs::metadata(&path).map_or(0, |metadata| metadata.len());

    match LibraryDatabase::open_read_only(&path).await {
        Ok(database) => {
            report.ok("database", format!("{size} bytes"));
            Some(database)
        }
        Err(error) => {
            report.fail("database", error.to_string());
            None
        }
    }
}

async fn check_schema(
    manifest: Option<&LibraryManifest>,
    database: &LibraryDatabase,
    report: &mut Report,
) {
    let version = match database.schema_version().await {
        Ok(version) => {
            if version == SCHEMA_VERSION {
                report.ok("schema", format!("schema_version = {version}"));
            } else {
                report.fail(
                    "schema",
                    format!("schema_version = {version}, hỗ trợ {SCHEMA_VERSION}"),
                );
            }
            Some(version)
        }
        Err(error) => {
            report.fail("schema", error.to_string());
            None
        }
    };

    if let (Some(manifest), Some(version)) = (manifest, version) {
        if i64::from(manifest.schema_version) == version {
            report.ok("manifest-schema", "khớp database");
        } else {
            report.fail(
                "manifest-schema",
                format!(
                    "manifest = {}, database = {version}",
                    manifest.schema_version
                ),
            );
        }
    }

    match database.get_meta("library_id").await {
        Ok(Some(value)) => match (LibraryId::parse(&value), manifest) {
            (Ok(id), Some(manifest)) if id == manifest.library_id => {
                report.ok("library-id", "manifest và database khớp");
            }
            (Ok(id), Some(manifest)) => {
                report.fail(
                    "library-id",
                    format!("manifest = {}, database = {id}", manifest.library_id),
                );
            }
            (Ok(_), None) => {
                report.warn("library-id", "không có manifest để đối chiếu");
            }
            (Err(error), _) => {
                report.fail("library-id", format!("giá trị không hợp lệ: {error}"));
            }
        },
        Ok(None) => {
            report.fail("library-id", "library_meta.library_id bị thiếu");
        }
        Err(error) => {
            report.fail("library-id", error.to_string());
        }
    }
}

async fn check_integrity(database: &LibraryDatabase, report: &mut Report) {
    match integrity_check(database.pool()).await {
        Ok(result) if result == "ok" => {
            report.ok("integrity", "integrity_check = ok");
        }
        Ok(result) => {
            report.fail("integrity", format!("integrity_check = {result}"));
        }
        Err(error) => {
            report.fail("integrity", error.to_string());
        }
    }

    match foreign_key_violations(database.pool()).await {
        Ok(0) => {
            report.ok("foreign-keys", "không có vi phạm");
        }
        Ok(count) => {
            report.fail("foreign-keys", format!("{count} vi phạm"));
        }
        Err(error) => {
            report.fail("foreign-keys", error.to_string());
        }
    }
}

fn check_writable(paths: &LibraryPaths, report: &mut Report) {
    let probe = paths
        .tmp()
        .join(format!("doctor-{}.tmp", std::process::id()));
    let result = std::fs::write(&probe, b"ok").and_then(|()| std::fs::remove_file(&probe));

    match result {
        Ok(()) => {
            report.ok("writable", format!("{} ghi được", paths.tmp().display()));
        }
        Err(error) => {
            report.fail("writable", format!("{}: {error}", paths.tmp().display()));
        }
    }
}
