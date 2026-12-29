use nhs_ods::*;

const TRUST_SITES: &[u8] = include_bytes!("fixtures/ets.csv");
const BOARD_SITES: &[u8] = include_bytes!("fixtures/wlhbsite.csv");

#[test]
fn trust_sites_link_to_operators_by_explicit_code() {
    let sites = read_nhs_trust_sites_with_operators(TRUST_SITES).unwrap();
    assert_eq!(sites.len(), 2);
    crate::assert_json_round_trip(&sites);
    let first = &sites[0];
    assert_eq!(first.site.code.as_str(), "Z9Z01");
    assert_eq!(first.site.name, "EXAMPLE CLINIC, EAST");
    assert_eq!(first.site.kind, OrganisationKind::NhsTrustSite);
    assert_eq!(first.site.kind.name(), "NHS trust site");
    assert_eq!(first.site.high_level_health_geography, "Q71");
    assert_eq!(first.site.telephone, "01632 960000");
    assert_eq!(first.site.commissioner, None);
    assert_eq!(first.site.status, None);
    let mut directory = Directory::new();
    directory.extend(read_nhs_trusts(&include_bytes!("fixtures/etr.csv")[..]).unwrap());
    let trust = directory.get(first.operator.as_ref().unwrap()).unwrap();
    assert_eq!(trust.kind, OrganisationKind::NhsTrust);
    assert_eq!(trust.code.as_str(), "RZZ");
    assert!(sites[1].site.is_closed());
    assert_eq!(sites[1].operator, None);

    let organisations = read_nhs_trust_sites(TRUST_SITES).unwrap();
    assert!(organisations.iter().eq(sites.iter().map(|s| &s.site)));
    directory.extend(organisations);
    assert!(directory.lookup("z9z01").is_open());
    assert!(directory.lookup("z9z02").is_closed());
}

#[test]
fn welsh_sites_have_their_own_kind_and_inclusive_dates() {
    let sites = read_local_health_board_sites(BOARD_SITES).unwrap();
    let site = &sites[0];
    assert_eq!(site.kind, OrganisationKind::LocalHealthBoardSite);
    assert_eq!(site.kind.name(), "local health board site");
    assert_eq!(site.address, ["3 STRYD ENGHRAIFFT", "TREF"]);
    assert_eq!(site.postcode, "ZZ3 3AZ");
    assert_eq!(site.commissioner, None);
    assert!(!site.is_open_on(Date::constant(2012, 3, 31)));
    assert!(site.is_open_on(Date::constant(2012, 4, 1)));
    assert!(site.is_open_on(Date::constant(2020, 3, 31)));
    assert!(!site.is_open_on(Date::constant(2020, 4, 1)));
}

#[test]
fn operator_can_be_omitted_but_must_be_a_valid_code_when_present() {
    let csv = " , ,\rZ9Z01,CLINIC,,,,,,,,,20100401,";
    let sites = read_nhs_trust_sites_with_operators(csv.as_bytes()).unwrap();
    assert_eq!(sites.len(), 1);
    assert_eq!(sites[0].operator, None);
    let csv = format!("{csv},,,BAD CODE");
    let err = read_nhs_trust_sites_with_operators(csv.as_bytes()).unwrap_err();
    assert!(matches!(err, Error::InvalidCodeAt { line: 2, value } if value == "BAD CODE"));
    assert!(matches!(
        read_nhs_trust_sites(csv.as_bytes()),
        Err(Error::InvalidCodeAt { line: 2, .. })
    ));
}
