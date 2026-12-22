//! Each feature exposes its module. Run with `--all-features` to check all.

#[test]
fn core_is_always_available() {
    assert_eq!(nhs::OdsCode::new("rj1").unwrap().as_str(), "RJ1");
    assert!(nhs::NhsNumber::new("9990000018").is_ok());
}

#[cfg(feature = "ods")]
#[test]
fn ods_shares_the_core_code_type() {
    let code: nhs::ods::OdsCode = nhs::OdsCode::new("RJ1").unwrap();
    assert!(nhs::ods::Directory::new().get(&code).is_none());
}

#[cfg(all(feature = "epd", feature = "fake"))]
#[test]
fn fake_rows_read_back() {
    let mut csv = Vec::new();
    nhs::fake::Fake::new(1)
        .write_epd(2026, 9, 2, 3, &mut csv)
        .unwrap();
    let reader = nhs::epd::Reader::new(csv.as_slice()).unwrap();
    assert_eq!(reader.count(), 3);
}

#[cfg(feature = "dmd")]
#[test]
fn dmd_is_exposed() {
    assert!(nhs::dmd::Release::from_dir("no-such-directory").is_err());
}

#[cfg(feature = "trud")]
#[test]
fn trud_is_exposed() {
    assert_eq!(nhs::trud::items::DMD, 24);
}

#[cfg(feature = "cli")]
#[test]
fn cli_is_exposed() {
    let _: fn() -> std::process::ExitCode = nhs::cli::run;
}
