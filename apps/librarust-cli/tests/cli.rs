use std::process::Command;

fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_librarust-cli"))
}

#[test]
fn init_doctor_info_round_trip() {
    let dir = tempfile::tempdir().expect("temp dir");
    let library = dir.path().join("library");

    let init = cli().arg("init").arg(&library).output().expect("run init");
    assert!(
        init.status.success(),
        "init failed: {}",
        String::from_utf8_lossy(&init.stderr)
    );
    assert!(library.join("library.json").is_file());
    assert!(library.join("library.db").is_file());
    assert!(library.join("originals").is_dir());
    assert!(library.join("derived").join("text").is_dir());

    let second = cli()
        .arg("init")
        .arg(&library)
        .output()
        .expect("run init again");
    assert!(!second.status.success(), "second init must fail");

    let doctor = cli()
        .arg("doctor")
        .arg("--library")
        .arg(&library)
        .output()
        .expect("run doctor");
    assert!(
        doctor.status.success(),
        "doctor failed:\n{}\n{}",
        String::from_utf8_lossy(&doctor.stdout),
        String::from_utf8_lossy(&doctor.stderr)
    );
    let stdout = String::from_utf8_lossy(&doctor.stdout);
    assert!(stdout.contains("integrity"));
    assert!(stdout.contains("foreign-keys"));

    let info = cli()
        .arg("info")
        .arg("--library")
        .arg(&library)
        .output()
        .expect("run info");
    assert!(
        info.status.success(),
        "info failed: {}",
        String::from_utf8_lossy(&info.stderr)
    );
    let stdout = String::from_utf8_lossy(&info.stdout);
    assert!(stdout.contains("Works"));
    assert!(stdout.contains("Schema"));
}

#[test]
fn doctor_fails_for_missing_library() {
    let dir = tempfile::tempdir().expect("temp dir");
    let library = dir.path().join("missing");

    let output = cli()
        .arg("doctor")
        .arg("--library")
        .arg(&library)
        .output()
        .expect("run doctor");
    assert!(!output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("manifest"));
    assert!(stdout.contains("database"));
}
