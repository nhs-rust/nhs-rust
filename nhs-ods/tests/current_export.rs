//! The layout of the current ODS Data Search and Export reports, which write
//! status names and role ids where the legacy files had single characters.

use nhs_ods::{
    Directory, Error, Lookup, OrganisationKind, Status, read_gp_practices,
    read_nhs_england_regions, read_standard,
};

fn row(code: &str, close: &str, status: &str, setting: &str) -> String {
    let mut columns = [""; 27];
    columns[0] = code;
    columns[1] = "EXAMPLE SURGERY";
    columns[10] = "19740401";
    columns[11] = close;
    columns[12] = status;
    columns[25] = setting;
    columns.map(|c| format!("\"{c}\"")).join(",") + "\n"
}

#[test]
fn status_names_and_role_ids() {
    let csv = [
        row("Y99001", "", "ACTIVE", "RO76"),
        row("Y99002", "20200331", "INACTIVE", "RO80|RO87"),
        row("Y99003", "", "DORMANT", "RO76|RO268"),
        row("Y99004", "", "INACTIVE", "RO268"),
    ]
    .concat();
    let rows = read_gp_practices(csv.as_bytes()).unwrap();
    let got: Vec<_> = rows
        .iter()
        .map(|o| (o.status.clone(), o.prescribing_setting))
        .collect();
    assert_eq!(
        got,
        [
            (Some(Status::Active), Some(4)),
            (Some(Status::Closed), Some(3)),
            (Some(Status::Dormant), Some(4)),
            (Some(Status::Closed), None),
        ]
    );
    let ods: nhs_ods::Directory = rows.into_iter().collect();
    assert!(matches!(ods.lookup("Y99004"), Lookup::Closed(_)));
}

#[test]
fn eauth_keeps_only_nhs_england_regions() {
    let csv = "\
A,EXAMPLE GOVERNMENT OFFICE REGION,,,,,,,,,19940401,
W01,EXAMPLE GOVERNMENT,,,,,,,,,20030401,
Y99,EXAMPLE COMMISSIONING REGION,,,,,,,,,20121001,
";
    let rows = read_nhs_england_regions(csv.as_bytes()).unwrap();
    let codes: Vec<_> = rows.iter().map(|o| o.code.as_str()).collect();
    assert_eq!(codes, ["Y99"]);
}

#[test]
fn an_export_without_regions_is_an_error() {
    let csv = row("Y99001", "", "ACTIVE", "RO76");
    assert!(matches!(
        read_nhs_england_regions(csv.as_bytes()),
        Err(Error::NoRegions)
    ));
    assert!(read_nhs_england_regions(&b""[..]).unwrap().is_empty());
    assert!(read_nhs_england_regions(&b"\n,,\n"[..]).unwrap().is_empty());
}

#[test]
fn text_must_be_utf8() {
    let latin1 = b"Y99001,CAF\xc9 SURGERY,,,,,,,,,19740401,\n";
    let result = read_gp_practices(&latin1[..]);
    assert!(matches!(result, Err(Error::Csv(_))), "{result:?}");
}

/// The mapping table in the ODS Reference Data Catalogue, "GP Practices
/// (Prescribing Cost Centres)", field 26, last updated on 17 February 2026.
#[test]
fn prescribing_settings_follow_the_ods_catalogue() {
    let table = [
        (0, "RO72"),
        (1, "RO87"),
        (2, "RO80"),
        (3, "RO87|RO80"),
        (4, "RO76"),
        (8, "RO255"),
        (9, "RO247"),
        (10, "RO250"),
        (11, "RO252"),
        (12, "RO259"),
        (13, "RO249"),
        (14, "RO246"),
        (15, "RO245"),
        (16, "RO260"),
        (17, "RO257"),
        (18, "RO256"),
        (19, "RO251"),
        (20, "RO248"),
        (21, "RO254"),
        (22, "RO258"),
        (24, "RO253"),
        (25, "RO82"),
        (26, "RO321"),
        (27, "RO323"),
    ];
    let setting = |value: &str| {
        let csv = row("Y99001", "", "ACTIVE", value);
        read_gp_practices(csv.as_bytes()).unwrap()[0].prescribing_setting
    };
    for (number, roles) in table {
        assert_eq!(setting(roles), Some(number), "{roles}");
        assert_eq!(setting(&number.to_string()), Some(number));
        // A role with no legacy number does not hide one that has.
        assert_eq!(setting(&format!("RO268|{roles}")), Some(number), "{roles}");
    }
    for none in ["", "RO268", "RO7", "RO760"] {
        assert_eq!(setting(none), None, "{none}");
    }
    // Only GP practices have a setting and a status.
    let csv = row("RZZ", "", "ACTIVE", "RO76");
    let trust = &read_standard(csv.as_bytes(), OrganisationKind::NhsTrust).unwrap()[0];
    assert_eq!((trust.prescribing_setting, &trust.status), (None, &None));
}

#[test]
fn only_active_organisations_are_open() {
    let csv = [
        row("Y99001", "", "Active", ""),
        row("Y99002", "", "Inactive", ""),
        row("Y99003", "", "dormant", ""),
        row("Y99004", "", "proposed", ""),
        row("Y99005", "20200331", "DORMANT", ""),
        row("Y99006", "20200331", "PROPOSED", ""),
        row("Y99007", "20991231", "ACTIVE", ""),
    ]
    .concat();
    let ods: Directory = read_gp_practices(csv.as_bytes())
        .unwrap()
        .into_iter()
        .collect();
    let open = |date: Option<&str>| -> Vec<String> {
        let mut codes: Vec<_> = ods
            .iter()
            .filter(|o| match date {
                Some(date) => ods.lookup_on(&o.code, date.parse().unwrap()).is_open(),
                None => ods.lookup(&o.code).is_open(),
            })
            .map(|o| o.code.to_string())
            .collect();
        codes.sort();
        codes
    };
    // From the export alone, a close date means closed, even in 2099.
    assert_eq!(open(None), ["Y99001"]);
    // On a date, the close date decides; a proposed practice never opened.
    assert_eq!(open(Some("2020-03-31")), ["Y99001", "Y99005", "Y99007"]);
    assert_eq!(open(Some("2020-04-01")), ["Y99001", "Y99007"]);
    assert_eq!(open(Some("2099-12-31")), ["Y99001", "Y99007"]);
    assert_eq!(open(Some("2100-01-01")), ["Y99001"]);
}

#[test]
fn status_names_ignore_case() {
    for (text, status) in [
        ("a", Status::Active),
        ("Active", Status::Active),
        ("inactive", Status::Closed),
        ("c", Status::Closed),
        ("Dormant", Status::Dormant),
        ("Proposed", Status::Proposed),
        ("Merged", Status::Other("Merged".to_owned())),
    ] {
        assert_eq!(Status::from_code(text), Some(status), "{text}");
    }
}

#[test]
fn core_errors_convert_to_ods_errors() {
    let error = Error::from(nhs_ods::OdsCode::new("A8-1").unwrap_err());
    assert_eq!(error.to_string(), "invalid ODS code: \"A8-1\"");
    let digits = "0000000000";
    let error = Error::from(nhs_core::NhsNumber::new(digits).unwrap_err());
    assert_eq!(error.to_string(), "invalid NHS number");
    assert!(!format!("{error:?}").contains(digits));
}
