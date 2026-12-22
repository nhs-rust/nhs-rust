//! The layout of the current ODS Data Search and Export reports, which write
//! status names and role ids where the legacy files had single characters.

use nhs_ods::{Lookup, Status, read_gp_practices, read_nhs_england_regions};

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
