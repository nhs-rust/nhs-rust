//! First acceptance test: load a GP practice export, then look up one open
//! practice and one closed practice, and tell both apart from an unknown code.

use chrono::NaiveDate;
use nhs_ods::{Directory, Lookup, OrganisationKind, read_gp_practices};

fn gp_directory() -> Directory {
    let file = std::fs::File::open(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/epraccur.csv"
    ))
    .unwrap();
    read_gp_practices(file).unwrap().into_iter().collect()
}

fn date(s: &str) -> NaiveDate {
    s.parse().unwrap()
}

#[test]
fn open_closed_and_unknown_gp_practices() {
    let ods = gp_directory();
    assert_eq!(ods.len(), 3);

    let Lookup::Open(open) = ods.lookup("Y99001") else {
        panic!("Y99001 should be open: {:?}", ods.lookup("Y99001"));
    };
    assert_eq!(open.name, "EXAMPLE SURGERY");
    assert_eq!(open.kind, OrganisationKind::GpPractice);
    assert_eq!(open.open_date, Some(date("1974-04-01")));
    assert_eq!(open.close_date, None);

    let Lookup::Closed(closed) = ods.lookup("Y99002") else {
        panic!("Y99002 should be closed: {:?}", ods.lookup("Y99002"));
    };
    assert_eq!(closed.name, "THE OLD MILL PRACTICE, NORTH");
    assert_eq!(closed.kind, OrganisationKind::GpPractice);
    assert_eq!(closed.open_date, Some(date("1974-04-01")));
    assert_eq!(closed.close_date, Some(date("2020-03-31")));

    assert_eq!(ods.lookup("Y99999"), Lookup::Unknown);
}
