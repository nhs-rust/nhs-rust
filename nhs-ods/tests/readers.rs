use nhs_ods::*;

fn fixture(name: &str) -> std::fs::File {
    std::fs::File::open(format!(
        "{}/tests/fixtures/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

#[test]
fn reads_gp_practice_fields() {
    let gps = read_gp_practices(fixture("epraccur.csv")).unwrap();
    let a = &gps[0];
    assert_eq!(a.code.as_str(), "Y99001");
    assert_eq!(
        a.address,
        ["THE HEALTH CENTRE", "1 HIGH STREET", "EXAMPLETOWN"]
    );
    assert_eq!(a.postcode, "ZZ1 1AA");
    assert_eq!(a.status, Some(Status::Active));
    assert_eq!(a.telephone, "01234 567890");
    assert_eq!(a.prescribing_setting, Some(4));
    assert_eq!(gps[1].status, Some(Status::Closed));
    assert_eq!(gps[2].prescribing_setting, Some(1));
}

#[test]
fn reads_trusts_and_health_boards_into_one_directory() {
    let mut ods = Directory::new();
    ods.extend(read_gp_practices(fixture("epraccur.csv")).unwrap());
    ods.extend(read_nhs_trusts(fixture("etr.csv")).unwrap());
    ods.extend(read_local_health_boards(fixture("wlhb.csv")).unwrap());
    assert_eq!(ods.len(), 6);

    let trust = ods.lookup("rzz").organisation().unwrap();
    assert_eq!(trust.kind, OrganisationKind::NhsTrust);
    assert_eq!(trust.status, None);
    assert!(ods.lookup("RZZ").is_open());
    assert!(ods.lookup("RZY").is_closed());

    let board = ods.lookup("7Z1");
    assert!(board.is_open());
    assert_eq!(
        board.organisation().unwrap().kind.to_string(),
        "local health board"
    );
}

#[test]
fn invalid_codes_are_unknown() {
    let ods: Directory = read_gp_practices(fixture("epraccur.csv"))
        .unwrap()
        .into_iter()
        .collect();
    for code in ["", "Y9", "Y99-001", "Y99001Y99001"] {
        assert!(ods.lookup(code).is_unknown(), "{code:?}");
    }
    assert!(ods.lookup("  y99001 ").is_open());
}

#[test]
fn errors_name_the_line() {
    let bad_date = "Y99001,X,,,,,,,,,1974-04-01,\n";
    match read_gp_practices(bad_date.as_bytes()) {
        Err(Error::InvalidDate {
            line: 1,
            column: "open date",
            ..
        }) => {}
        other => panic!("{other:?}"),
    }
    let short = "Y99001,X,,,\n";
    assert!(matches!(
        read_gp_practices(short.as_bytes()),
        Err(Error::TooFewColumns { line: 1, .. })
    ));
    let bad_code = "\nY9-01,X,,,,,,,,,19740401,\n";
    assert!(matches!(
        read_gp_practices(bad_code.as_bytes()),
        Err(Error::InvalidCodeAt { .. })
    ));
}

#[test]
fn ods_code_parsing() {
    let code: OdsCode = "rj1".parse().unwrap();
    assert_eq!(code.to_string(), "RJ1");
    assert!(OdsCode::new("AB").is_err());
    assert!(OdsCode::new("ABCDEFGHIJK").is_err());
}
