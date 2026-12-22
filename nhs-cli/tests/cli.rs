use std::process::{Command, Output, Stdio};

fn nhs(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_nhs"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn fake_alone_prints_gp_practices() {
    let out = nhs(&["fake"]);
    assert!(out.status.success(), "{out:?}");
    let rows = nhs_ods::read_gp_practices(out.stdout.as_slice()).unwrap();
    assert_eq!(rows.len(), 10);
}

#[test]
fn all_writes_readable_files_and_will_not_overwrite() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_str().unwrap();
    let out = nhs(&["fake", "all", "-n", "20", "--output", path]);
    assert!(out.status.success(), "{out:?}");
    let epd = nhs_epd::Reader::from_path(dir.path().join("epd.csv")).unwrap();
    assert_eq!(epd.map(Result::unwrap).count(), 20);
    let numbers = std::fs::read_to_string(dir.path().join("nhs-numbers.txt")).unwrap();
    assert_eq!(numbers.lines().count(), 20);

    let again = nhs(&["fake", "all", "--output", path]);
    assert!(!again.status.success());
    assert!(String::from_utf8_lossy(&again.stderr).contains("--force"));
    assert!(
        nhs(&["fake", "all", "--force", "--output", path])
            .status
            .success()
    );
}

#[test]
fn bad_arguments_fail() {
    for args in [
        &["fake", "epd", "--month", "2026-13"][..],
        &["fake", "epd", "--practices", "0"],
        &["fake", "all"],
        &["fake", "patients"],
    ] {
        assert!(!nhs(args).status.success(), "{args:?}");
    }
}

#[test]
fn a_closed_pipe_is_not_an_error() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_nhs"))
        .args(["fake", "epd", "-n", "100000"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
}
