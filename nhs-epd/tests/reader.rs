use nhs_epd::*;
use std::collections::BTreeMap;
use std::str::FromStr;

const SNOMED: &str = include_str!("fixtures/epd_snomed_sample.csv");
const RETIRED: &str = include_str!("fixtures/epd_retired_sample.csv");

fn d(s: &str) -> Decimal {
    Decimal::from_str(s).unwrap()
}

#[test]
fn reads_snomed_layout() {
    let rows: Vec<Row> = Reader::new(SNOMED.as_bytes())
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(rows.len(), 4);
    let r = &rows[0];
    assert_eq!(r.year_month, YearMonth::new(2026, 9).unwrap());
    assert_eq!(r.practice_code, "Y99001");
    assert_eq!(r.practice_ods_code().unwrap().as_str(), "Y99001");
    assert_eq!(r.practice_name, "EXAMPLE SURGERY");
    assert_eq!(r.bnf_chemical_substance_code, "0603020T0");
    assert_eq!(r.bnf_presentation_code, "0603020T0AAACAC");
    assert_eq!(r.bnf_presentation_name, "Prednisolone 5mg tablets");
    assert_eq!(r.snomed_code, Some(42087311000001104));
    assert_eq!(r.items, 3);
    assert_eq!(r.quantity, d("28"));
    assert_eq!(r.total_quantity, d("84"));
    assert_eq!(r.adq_usage, Some(Decimal::ZERO));
    assert_eq!(r.nic, d("0.1"));
    assert_eq!(r.actual_cost, d("0.09"));
    assert!(!r.unidentified);
    assert_eq!(
        rows[1].bnf_presentation_name,
        "Example film dressing 6cm x 7cm, sterile"
    );
    assert_eq!(rows[2].actual_cost.to_string(), "23.80671");

    let u = &rows[3];
    assert!(u.unidentified);
    assert_eq!(u.practice_code, "-");
    assert_eq!(u.practice_ods_code(), None);
    assert_eq!(u.snomed_code, None);
}

#[test]
fn reads_retired_layout() {
    let rows: Vec<Row> = Reader::new(RETIRED.as_bytes())
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].year_month.to_string(), "2025-06");
    assert_eq!(rows[0].bnf_chemical_substance_code, "0603020T0");
    assert_eq!(rows[0].bnf_presentation_code, "0603020T0AAACAC");
    assert_eq!(rows[0].bnf_presentation_name, "Prednisolone 5mg tablets");
    assert_eq!(rows[0].snomed_code, None);
    assert_eq!(rows[0].adq_usage, Some(Decimal::ZERO));
    assert!(rows[1].unidentified);
    assert_eq!(rows[1].nic, d("11.34"));
}

#[test]
fn totals_are_exact() {
    let mut nic: BTreeMap<String, Decimal> = BTreeMap::new();
    let mut items = 0;
    for row in Reader::new(SNOMED.as_bytes()).unwrap() {
        let row = row.unwrap();
        items += row.items;
        *nic.entry(row.practice_code).or_default() += row.nic;
    }
    assert_eq!(items, 7);
    assert_eq!(nic["Y99001"], d("0.3"));
    assert_eq!(nic["Y99002"], d("26.4"));
    assert_eq!(nic["-"], d("1.29"));
    assert_eq!(nic.values().sum::<Decimal>(), d("27.99"));
}

#[test]
fn errors() {
    let missing = "YEAR_MONTH,PRACTICE_CODE\n2026-09,Y99001\n";
    assert!(matches!(
        Reader::new(missing.as_bytes()),
        Err(Error::MissingColumn("BNF_PRESENTATION_CODE"))
    ));

    let header = "YEAR_MONTH,PRACTICE_CODE,BNF_PRESENTATION_CODE,QUANTITY,ITEMS,TOTAL_QUANTITY,NIC,ACTUAL_COST\n";
    let bad_nic = format!("{header}2026-09,Y99001,X,1,1,1,1.0,1\n2026-09,Y99001,X,1,1,1,£1,1\n");
    let mut reader = Reader::new(bad_nic.as_bytes()).unwrap();
    assert!(reader.next().unwrap().is_ok());
    match reader.next().unwrap() {
        Err(Error::InvalidValue {
            line: 3,
            column: "NIC",
            value,
        }) => assert_eq!(value, "£1"),
        other => panic!("{other:?}"),
    }

    let bad_month = format!("{header}2026-13,Y99001,X,1,1,1,1,1\n");
    assert!(matches!(
        Reader::new(bad_month.as_bytes()).unwrap().next(),
        Some(Err(Error::InvalidValue {
            column: "YEAR_MONTH",
            ..
        }))
    ));
}

#[test]
fn year_month() {
    assert!("2026-00".parse::<YearMonth>().is_err());
    assert!("2026/09".parse::<YearMonth>().is_err());
    assert!("26-09".parse::<YearMonth>().is_err());
    assert!(YearMonth::new(2026, 9) < YearMonth::new(2026, 10));
}
