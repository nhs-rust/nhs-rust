#[path = "../examples/nic_by_practice/report.rs"]
mod report;

const INPUT: &str = r#"YEAR_MONTH,PRACTICE_CODE,PRACTICE_NAME,BNF_CODE,QUANTITY,ITEMS,TOTAL_QUANTITY,NIC,ACTUAL_COST
202609,"ZZ,123","A ""test""",X,1,1,1,2,1
2026-09,"ZZ,123",,X,1,2,2,4,2
"#;

#[test]
fn practice_fields_round_trip_as_csv() {
    let mut out = Vec::new();
    report::write(INPUT.as_bytes(), &mut out).unwrap();
    let mut csv = csv::Reader::from_reader(out.as_slice());
    let rows = csv.records().collect::<Result<Vec<_>, _>>().unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        rows[0].iter().collect::<Vec<_>>(),
        ["2026-09", "ZZ,123", "A \"test\"", "3", "6"]
    );
}

#[test]
fn no_report_for_mixed_months() {
    let mut out = Vec::new();
    let input = format!("{INPUT}202610,ZZ456,B,X,1,1,1,1,1");
    let err = report::write(input.as_bytes(), &mut out).unwrap_err();
    assert!(err.to_string().contains("2026-09 and 2026-10"));
    assert!(out.is_empty());
}

#[test]
fn totals_fail_before_output_on_rounding_or_overflow() {
    for (cost, items) in [
        ("9999999999999999999999999999", 1),
        ("79228162514264337593543950335", 1),
        ("1", u64::MAX),
    ] {
        for practice in ["AAA", "BBB"] {
            let input = format!(
                "YEAR_MONTH,PRACTICE_CODE,BNF_CODE,QUANTITY,ITEMS,TOTAL_QUANTITY,NIC,ACTUAL_COST\n202609,AAA,X,1,{items},1,{cost},0\n202609,{practice},X,1,1,1,0.01,0\n"
            );
            let mut out = Vec::new();
            assert!(report::write(input.as_bytes(), &mut out).is_err());
            assert!(out.is_empty());
        }
    }
}
