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

    let release = nhs_dmd::Release::from_dir(dir.path().join("dmd")).unwrap();
    assert_eq!(release.vmp.vmps.items.len(), 20);

    let memberships = std::fs::File::open(dir.path().join("epcncorepartnerdetails.csv")).unwrap();
    let memberships = nhs_ods::read_network_memberships(memberships).unwrap();
    assert_eq!(memberships[0].network.as_str(), "ZP0001");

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
        &["fake", "dmd"],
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

#[test]
fn no_arguments_prints_help() {
    let out = nhs(&[]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    let help = String::from_utf8(out.stdout).unwrap();
    assert!(help.contains("Usage: nhs"), "{help}");
    assert!(help.contains("fake") && help.contains("ods"), "{help}");
}

const PRACTICES: &str = "\
Y99001,EXAMPLE SURGERY,Y56,QWE,1 HIGH STREET,,TOWN,,,AB1 2CD,19740401,,ACTIVE
Y99002,FORMER SURGERY,Y56,QWE,2 HIGH STREET,,TOWN,,,AB1 2CE,19740401,20200331,INACTIVE
Y99003,\"ODD\tNAME\",Y56,QWE,3 HIGH STREET,,TOWN,,,AB1 2CF,,,ACTIVE
Y99004,CLOSING SURGERY,Y56,QWE,4 HIGH STREET,,TOWN,,,AB1 2CG,19740401,99990101,ACTIVE
";

#[test]
fn ods_looks_codes_up() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("epraccur.csv"), PRACTICES).unwrap();
    let path = dir.path().to_str().unwrap();

    let out = nhs(&["ods", "--dir", path, "y99001", "Y99002", "Y99003", "Y99004"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "Y99001\topen\t1974-04-01\t\tGP practice\tEXAMPLE SURGERY\n\
         Y99002\tclosed\t1974-04-01\t2020-03-31\tGP practice\tFORMER SURGERY\n\
         Y99003\topen\t\t\tGP practice\tODD NAME\n\
         Y99004\topen\t1974-04-01\t9999-01-01\tGP practice\tCLOSING SURGERY\n"
    );

    // The close date is the last open day.
    for (day, state) in [("2020-03-31", "open"), ("2020-04-01", "closed")] {
        let out = nhs(&["ods", "--dir", path, "--on", day, "Y99002"]);
        let line = String::from_utf8(out.stdout).unwrap();
        assert_eq!(line.split('\t').nth(1), Some(state), "{day}");
    }
}

#[test]
fn ods_prints_every_code_then_fails_if_one_is_unknown() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("epraccur.csv"), PRACTICES).unwrap();
    let path = dir.path().to_str().unwrap();
    let out = nhs(&["ods", "--dir", path, "Z\u{1b}Z", "Y99001"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    let text = String::from_utf8(out.stdout).unwrap();
    let lines: Vec<_> = text.lines().collect();
    assert_eq!(lines[0], "Z Z\tunknown\t\t\t\t");
    assert!(lines[1].starts_with("Y99001\topen\t"), "{text}");
}

#[test]
fn ods_reads_what_fake_writes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_str().unwrap();
    assert!(nhs(&["fake", "all", "-o", path]).status.success());
    let mut codes = Vec::new();
    for name in ["epraccur", "etr", "wlhb", "eccg", "eauth", "epcn"] {
        let text = std::fs::read_to_string(dir.path().join(format!("{name}.csv"))).unwrap();
        let code = text.split(',').next().unwrap().trim_matches('"');
        codes.push(code.to_owned());
    }
    let mut args = vec!["ods", "--dir", path];
    args.extend(codes.iter().map(String::as_str));
    let out = nhs(&args);
    assert!(out.status.success(), "{out:?}");
    let text = String::from_utf8(out.stdout).unwrap();
    let kinds: Vec<_> = text
        .lines()
        .map(|l| l.split('\t').nth(4).unwrap())
        .collect();
    assert_eq!(
        kinds,
        [
            "GP practice",
            "NHS trust",
            "local health board",
            "Sub-ICB location",
            "NHS England region",
            "primary care network"
        ]
    );
}

#[test]
fn ods_errors_name_the_problem() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_str().unwrap();
    let fails = |args: &[&str], status, needle: &str| {
        let out = nhs(args);
        assert_eq!(out.status.code(), Some(status), "{out:?}");
        assert!(out.stdout.is_empty(), "{out:?}");
        let message = String::from_utf8(out.stderr).unwrap();
        assert!(message.contains(needle), "{message}");
    };
    fails(&["ods", "--dir", path, "Y99001"], 1, "epraccur.csv");
    fails(&["ods", "--dir", path], 2, "CODE");
    fails(
        &["ods", "--dir", path, "--on", "2026-13-01", "A1"],
        2,
        "--on",
    );
    std::fs::write(dir.path().join("etr.csv"), "RZZ01,SHORT ROW\n").unwrap();
    fails(&["ods", "--dir", path, "RZZ01"], 1, "etr.csv: line 1");
}

#[test]
fn dmd_writes_a_release_and_will_not_overwrite() {
    let dir = tempfile::tempdir().unwrap();
    let out_dir = dir.path().join("release");
    let path = out_dir.to_str().unwrap();
    let out = nhs(&["fake", "dmd", "-n", "1000000", "-o", path]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(!out_dir.exists());

    let out = nhs(&["fake", "dmd", "-n", "3", "-o", path]);
    assert!(out.status.success(), "{out:?}");
    let release = nhs_dmd::Release::from_dir(&out_dir).unwrap();
    assert_eq!(release.ampp.ampps.items.len(), 12);

    // One file that is already there stops all of them.
    let vtm = out_dir.join("f_vtm2_3010126.xml");
    std::fs::remove_file(&vtm).unwrap();
    let out = nhs(&["fake", "dmd", "-n", "4", "-o", path]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("--force"));
    assert!(!vtm.exists());
    assert!(
        nhs(&["fake", "dmd", "--force", "-o", path])
            .status
            .success()
    );
}
