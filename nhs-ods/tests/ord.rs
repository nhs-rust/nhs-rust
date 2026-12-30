use nhs_ods::{
    Date, Error,
    ord::{read_organisation, read_search_codes},
};
use std::io::ErrorKind;

const SEARCH: &[u8] = include_bytes!("fixtures/ord-search.xml");
const ICB: &str = include_str!("fixtures/ord-icb.xml");
const BOARD: &str = include_str!("fixtures/ord-scotland.xml");
const WELSH_BOARD: &str = include_str!("fixtures/ord-wales.xml");

#[test]
fn search_pages_preserve_order_and_require_valid_codes() {
    let codes = read_search_codes(SEARCH).unwrap();
    assert_eq!(
        codes.iter().map(|c| c.as_str()).collect::<Vec<_>>(),
        ["ZZ9", "ZZ8"]
    );
    assert!(
        read_search_codes(&b"<Organisations/>"[..])
            .unwrap()
            .is_empty()
    );
    for input in [
        "<Organisation/>",
        "<Organisations><Error/></Organisations>",
        "<Organisations><Organisation/></Organisations>",
        "<Organisations><Organisation><OrgId>!</OrgId></Organisation></Organisations>",
        BOARD,
    ] {
        assert!(read_search_codes(input.as_bytes()).is_err());
    }
    assert!(read_organisation(SEARCH).is_err());
}

#[test]
fn icb_role_has_its_own_history() {
    let org = read_organisation(ICB.as_bytes()).unwrap();
    assert_eq!(org.code.as_str(), "ZZ9");
    assert_eq!(org.name, "EXAMPLE NORTH & SOUTH");
    assert_eq!(
        org.address,
        ["EXAMPLE HOUSE", "EXAMPLE ROAD", "EXAMPLETOWN"]
    );
    assert_eq!(org.postcode.as_deref(), Some("ZZ1 1ZZ"));
    assert!(org.active);
    assert_eq!(org.roles.len(), 3);
    assert!(org.roles[0].primary);
    assert!(!org.roles[1].active);
    let change = Date::constant(2022, 7, 1);
    let prior = Date::constant(2022, 6, 30);
    assert!(org.has_operational_role_on("RO262", prior));
    assert!(!org.has_operational_role_on("RO262", change));
    assert!(!org.has_operational_role_on("RO318", prior));
    assert!(org.has_operational_role_on("RO318", change));
    let icb = &org.roles[2];
    assert!(!icb.primary);
    assert!(icb.active);
    assert_eq!(org.legal, icb.legal);
    let after = Date::constant(2026, 4, 1);
    assert!(!icb.legal.unwrap().contains(after));
    assert!(org.has_operational_role_on("RO318", after));
    crate::assert_json_round_trip(&org);
}

#[test]
fn scottish_board_and_practice_use_primary_roles() {
    let xml = format!("{BOARD}\n<!-- end --><?done?>");
    let board = read_organisation(xml.as_bytes()).unwrap();
    assert_eq!(board.code.as_str(), "ZZ8");
    assert!(board.address.is_empty());
    assert_eq!(board.postcode, None);
    assert_eq!(board.legal, None);
    assert_eq!(board.roles[0].legal, None);
    assert!(board.has_operational_role_on("RO190", Date::constant(2004, 4, 1)));
    assert!(!board.has_operational_role_on("RO190", Date::constant(2004, 3, 31)));
    crate::assert_json_round_trip(&board);

    let xml = BOARD
        .replace("RO190", "RO227")
        .replacen("</Date>", r#"<End value="2019-03-31"/></Date>"#, 1)
        .replace("Active", "Inactive");
    let practice = read_organisation(xml.as_bytes()).unwrap();
    assert!(!practice.active);
    assert!(practice.has_operational_role_on("RO227", Date::constant(2019, 3, 31)));
    assert!(!practice.has_operational_role_on("RO227", Date::constant(2019, 4, 1)));
}

#[test]
fn welsh_local_health_board_uses_ro142() {
    let board = read_organisation(WELSH_BOARD.as_bytes()).unwrap();
    assert_eq!(board.code.as_str(), "7Z1");
    assert!(board.has_operational_role_on(
        nhs_ods::roles::WELSH_LOCAL_HEALTH_BOARD,
        Date::constant(2009, 10, 1)
    ));
    assert!(!board.has_operational_role_on(
        nhs_ods::roles::WELSH_LOCAL_HEALTH_BOARD,
        Date::constant(2009, 9, 30)
    ));
    assert_eq!(
        nhs_ods::roles::health_service(&board.roles[0].id),
        Some(nhs_ods::HealthService::NhsWales)
    );
}

#[test]
fn rejects_invalid_documents_and_periods() {
    for bad in [
        BOARD.replace("Organisation", "Unexpected"),
        BOARD.replace("EXAMPLE BOARD", "  "),
        BOARD.replace("ZZ8", "-"),
        BOARD.replace("OrgId extension", "OrgId wrong"),
        BOARD.replace("Roles", "Other"),
        BOARD.replace("Start", "Other"),
        BOARD.replace("RO190", " "),
        BOARD.replace("Active", "Unknown"),
        BOARD.replace("2004-04-01", "2004-02-30"),
        BOARD.replace("2004-04-01", "2004-04-01T12:30:00"),
        BOARD.replace("Operational", "Legal"),
        BOARD.replace("Operational", "Unknown"),
        BOARD.replace("</Date>", r#"<End value="2001-01-01"/></Date>"#),
        ICB.replace("Legal", "Operational"),
        BOARD.replace("</Organisation>", ""),
        format!("{BOARD}{BOARD}"),
        format!("{BOARD} trailing"),
        format!("{BOARD}<"),
    ] {
        assert!(
            matches!(read_organisation(bad.as_bytes()), Err(Error::Io(e)) if e.kind()==ErrorKind::InvalidData),
            "{bad}"
        );
    }
    let mut bytes = BOARD.as_bytes().to_vec();
    bytes.push(255);
    assert!(read_organisation(bytes.as_slice()).is_err());
}
