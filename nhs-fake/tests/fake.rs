use nhs_fake::{Fake, OrganisationKind};
use nhs_ods::{Directory, Lookup, read_standard};
use std::collections::HashSet;

fn ods(seed: u64, kind: OrganisationKind, count: usize) -> Vec<u8> {
    let mut out = Vec::new();
    Fake::new(seed).write_ods(kind, count, &mut out).unwrap();
    out
}

#[test]
fn every_kind_reads_back() {
    for kind in OrganisationKind::ALL {
        let rows = read_standard(ods(1, kind, 16).as_slice(), kind).unwrap();
        assert_eq!(rows.len(), 16, "{kind}");
        assert_eq!(rows.iter().filter(|o| o.is_closed()).count(), 2, "{kind}");
        assert!(rows.iter().all(|o| o.name.starts_with("EXAMPLE ")));
    }
}

#[test]
fn seed_decides_the_data() {
    let gp = OrganisationKind::GpPractice;
    assert_eq!(ods(7, gp, 20), ods(7, gp, 20));
    assert_ne!(ods(7, gp, 20), ods(8, gp, 20));
    // A longer export starts with the shorter one.
    assert!(ods(7, gp, 20).starts_with(&ods(7, gp, 5)));
}

#[test]
fn prescribing_rows_join_to_practices() {
    let gp = OrganisationKind::GpPractice;
    let directory: Directory = read_standard(ods(3, gp, 4).as_slice(), gp)
        .unwrap()
        .into_iter()
        .collect();
    let mut epd = Vec::new();
    Fake::new(3).write_epd(2026, 9, 4, 50, &mut epd).unwrap();
    let rows: Vec<_> = nhs_epd::Reader::new(epd.as_slice())
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(rows.len(), 50);
    for row in rows {
        let code = row.practice_ods_code().unwrap();
        let practice = match directory.lookup(code.as_str()) {
            Lookup::Open(o) | Lookup::Closed(o) => o,
            Lookup::Unknown => panic!("unknown practice {code}"),
        };
        assert_eq!(practice.name, row.practice_name);
        assert_eq!(
            row.total_quantity,
            row.quantity * nhs_epd::Decimal::from(row.items)
        );
        assert!(row.actual_cost <= row.nic);
    }
}

#[test]
fn bad_prescribing_arguments_are_errors() {
    let fake = Fake::new(0);
    assert!(fake.write_epd(2026, 13, 1, 1, Vec::new()).is_err());
    assert!(fake.write_epd(2026, 1, 0, 1, Vec::new()).is_err());
}

#[test]
fn nhs_numbers_are_valid_and_distinct() {
    let numbers: Vec<_> = Fake::new(5).nhs_numbers().take(5_000).collect();
    assert_eq!(numbers.iter().collect::<HashSet<_>>().len(), 5_000);
    for n in &numbers {
        assert_eq!(n.len(), 10);
        assert!(n.starts_with("999"));
        let digits: Vec<u32> = n.chars().map(|c| c.to_digit(10).unwrap()).collect();
        let sum: u32 = digits.iter().zip((1..=10).rev()).map(|(d, w)| d * w).sum();
        assert_eq!(sum % 11, 0, "{n}");
    }
}
