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

#[test]
fn months_are_checked_and_used() {
    let out = nhs(&["fake", "epd", "-n", "3", "--month", "2024-02"]);
    assert!(out.status.success(), "{out:?}");
    let rows: Vec<_> = nhs_epd::Reader::new(out.stdout.as_slice())
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(rows.len(), 3);
    assert!(rows.iter().all(|r| r.year_month.to_string() == "2024-02"));
    for month in [
        "2026-00",
        "2026-9",
        "26-09",
        "202609",
        "2026-09-01",
        "+026-09",
    ] {
        let out = nhs(&["fake", "epd", "--month", month]);
        assert_eq!(out.status.code(), Some(2), "{month}");
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("2026-09"),
            "{month}"
        );
    }
}

#[test]
fn too_many_nhs_numbers_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("numbers.txt");
    let all = dir.path().join("all");
    for (kind, output) in [("nhs-number", &file), ("all", &all)] {
        let out = nhs(&["fake", kind, "-n", "909092", "-o", output.to_str().unwrap()]);
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        assert!(String::from_utf8_lossy(&out.stderr).contains("909091"));
        assert!(!output.exists(), "{kind}");
    }
    let out = nhs(&["fake", "nhs-number", "-n", "909091"]);
    assert!(out.status.success());
    assert_eq!(out.stdout.iter().filter(|&&b| b == b'\n').count(), 909_091);
}

#[test]
fn a_single_file_is_kept_unless_forced() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("etr.csv");
    let path = file.to_str().unwrap();
    std::fs::write(&file, "keep me").unwrap();
    let out = nhs(&["fake", "etr", "-o", path]);
    assert_eq!(out.status.code(), Some(1));
    let message = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(
        message.contains(path) && message.contains("--force"),
        "{message}"
    );
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "keep me");

    assert!(
        nhs(&["fake", "etr", "--force", "-n", "1", "-o", path])
            .status
            .success()
    );
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(
        text.starts_with("\"ZT001\"") && text.lines().count() == 1,
        "{text}"
    );

    // Other errors name the file and do not suggest --force.
    let missing = dir.path().join("no/such/dir.csv");
    let out = nhs(&["fake", "etr", "-o", missing.to_str().unwrap()]);
    let message = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(
        message.contains("dir.csv") && !message.contains("--force"),
        "{message}"
    );
}
