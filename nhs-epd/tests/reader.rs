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
    for invalid in [
        "202x-01", "2026-0x", "26-09", "2026-9", "2026009", "2026+9", "+02609", "202609x",
    ] {
        assert!(invalid.parse::<YearMonth>().is_err(), "{invalid}");
    }
    assert!(YearMonth::new(2026, 9) < YearMonth::new(2026, 10));
}

#[test]
fn malformed_fields_report_the_column_and_allow_the_next_row() {
    for (column, value) in [
        ("YEAR_MONTH", "202é9"),
        ("ITEMS", "1.5"),
        ("SNOMED_CODE", "18446744073709551616"),
        ("ADQ_USAGE", "unknown"),
        ("NIC", "0.00000000000000000000000000001"),
        ("NIC", "1_2"),
        ("ADQ_USAGE", "1_2e-1"),
        ("NIC", "2e-+1"),
        ("QUANTITY", "1.2E--1"),
        ("TOTAL_QUANTITY", "1e++2"),
        ("ACTUAL_COST", "2e+-1"),
        ("ADQ_USAGE", "3e+"),
    ] {
        let header = "YEAR_MONTH,PRACTICE_CODE,BNF_CODE,QUANTITY,ITEMS,TOTAL_QUANTITY,NIC,ACTUAL_COST,SNOMED_CODE,ADQ_USAGE";
        let good = "202609,Y99001,X,2,1,2,0.20,0.18,123,0.";
        let mut fields: Vec<_> = good.split(',').collect();
        fields[header.split(',').position(|c| c == column).unwrap()] = value;
        let input = format!("{header}\n{}\n, ,\n{good}\n", fields.join(","));
        let mut rows = Reader::new(input.as_bytes()).unwrap();
        match rows.read_row() {
            Err(Error::InvalidValue {
                line: 2,
                column: c,
                value: v,
            }) => {
                assert_eq!(c, column);
                assert_eq!(v, value);
            }
            other => panic!("{column}: {other:?}"),
        }
        assert_eq!(rows.read_row().unwrap().unwrap().nic, d("0.20"));
        assert_eq!(rows.read_row().unwrap(), None);
    }
}

#[test]
fn file_reader_preserves_headers() {
    let mut reader = Reader::from_path("tests/fixtures/epd_snomed_sample.csv").unwrap();
    assert_eq!(
        reader.headers().unwrap().iter().next_back(),
        Some("SNOMED_CODE")
    );
    assert_eq!(reader.next().unwrap().unwrap().practice_code, "Y99001");
}

#[test]
fn scientific_notation_is_exact_or_rejected() {
    let input = "YEAR_MONTH,PRACTICE_CODE,BNF_CODE,QUANTITY,ITEMS,TOTAL_QUANTITY,NIC,ACTUAL_COST
202609,Y99001,X,1,1,1,2.5E-1,0.2
202609,Y99001,X,1,1,1,2.5e+1,0.2
202609,Y99001,X,1,1,1,1e-29,0.2";
    let mut rows = Reader::new(input.as_bytes()).unwrap();
    assert_eq!(rows.next().unwrap().unwrap().nic, d("0.25"));
    assert_eq!(rows.next().unwrap().unwrap().nic, d("25"));
    assert!(matches!(
        rows.next(),
        Some(Err(Error::InvalidValue { column: "NIC", .. }))
    ));
}

#[test]
fn year_month_date_conversions_and_serde_preserve_boundaries_and_decimals() {
    let leap_feb = YearMonth::new(2024, 2).unwrap();
    assert_eq!(leap_feb.first_day(), Some(Date::constant(2024, 2, 1)));
    assert_eq!(leap_feb.last_day(), Some(Date::constant(2024, 2, 29)));
    assert!(leap_feb.contains(Date::constant(2024, 2, 29)));
    assert!(!leap_feb.contains(Date::constant(2024, 3, 1)));
    assert!(!leap_feb.contains(Date::constant(2025, 2, 1)));

    let std_feb = YearMonth::new(2026, 2).unwrap();
    assert_eq!(std_feb.last_day(), Some(Date::constant(2026, 2, 28)));

    let sep = YearMonth::new(2026, 9).unwrap();
    assert_eq!(sep.first_day(), Some(Date::constant(2026, 9, 1)));
    assert_eq!(sep.last_day(), Some(Date::constant(2026, 9, 30)));
    assert_eq!(
        YearMonth::try_from(Date::constant(2026, 9, 15)).unwrap(),
        sep
    );

    // Extreme and negative dates.
    let zero = YearMonth::new(0, 1).unwrap();
    assert_eq!(zero.first_day(), Some(Date::constant(0, 1, 1)));
    assert_eq!(YearMonth::try_from(Date::constant(0, 1, 31)).unwrap(), zero);
    let max_year = YearMonth::new(9999, 12).unwrap();
    assert_eq!(max_year.last_day(), Some(Date::constant(9999, 12, 31)));
    // Five digits could not be read back.
    assert_eq!(YearMonth::new(10000, 1), None);

    let bce = Date::constant(-1, 2, 15);
    assert!(!std_feb.contains(bce));
    assert!(YearMonth::try_from(bce).is_err());

    // Serde round-trip for YearMonth and Row.
    let parsed_retired: YearMonth = serde_json::from_str("\"202609\"").unwrap();
    assert_eq!(parsed_retired, sep);
    assert_eq!(
        serde_json::to_string(&parsed_retired).unwrap(),
        "\"2026-09\""
    );
    assert!(serde_json::from_str::<YearMonth>("\"2026-13\"").is_err());

    let mut rows = Reader::new(SNOMED.as_bytes()).unwrap();
    let row = rows.next().unwrap().unwrap();
    let json = serde_json::to_string(&row).unwrap();
    assert!(json.contains("\"year_month\":\"2026-09\""));
    let decoded: Row = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, row);
}

const HEADER: &str =
    "YEAR_MONTH,PRACTICE_CODE,BNF_CODE,QUANTITY,ITEMS,TOTAL_QUANTITY,NIC,UNIDENTIFIED,ACTUAL_COST";
const GOOD: &str = "202609,Y99001,X,2,1,2,0.20,N,123.45";

fn read(row: &str) -> Result<Row, Error> {
    let input = format!("{HEADER}\n{row}");
    Reader::new(input.as_bytes()).unwrap().next().unwrap()
}

#[test]
fn rows_must_have_as_many_columns_as_the_header() {
    // The file ends part way through a row, at every possible place.
    for end in 1..GOOD.rfind(',').unwrap() {
        let result = read(&GOOD[..end]);
        assert!(
            matches!(
                result,
                Err(Error::ColumnCount { line: 2, expected: 9, found }) if found < 9
            ),
            "{}: {result:?}",
            &GOOD[..end]
        );
    }
    let long = read(&format!("{GOOD},1")).unwrap_err();
    assert_eq!(long.to_string(), "line 2: expected 9 columns, found 10");

    let input = format!("{HEADER}\n202609,Y99001\n{GOOD}\n");
    let mut rows = Reader::new(input.as_bytes()).unwrap();
    assert!(rows.next().unwrap().is_err());
    assert_eq!(rows.next().unwrap().unwrap().actual_cost, d("123.45"));
    assert!(rows.next().is_none());
}

#[test]
fn rows_need_a_practice_code_and_a_presentation_code() {
    for (code, column) in [("Y99001", "PRACTICE_CODE"), ("X", "BNF_PRESENTATION_CODE")] {
        for empty in [",,", ", ,"] {
            let result = read(&GOOD.replace(&format!(",{code},"), empty));
            assert!(
                matches!(&result, Err(Error::InvalidValue { line: 2, column: c, value }) if *c == column && value.is_empty()),
                "{result:?}"
            );
        }
    }
}

#[test]
fn unidentified_is_y_n_or_empty() {
    for (text, expected) in [
        ("Y", true),
        ("y", true),
        ("N", false),
        ("n", false),
        ("", false),
    ] {
        let row = read(&GOOD.replace(",N,", &format!(",{text},"))).unwrap();
        assert_eq!(row.unidentified, expected, "{text:?}");
    }
    let result = read(&GOOD.replace(",N,", ",Yes,"));
    assert!(
        matches!(&result, Err(Error::InvalidValue { column: "UNIDENTIFIED", value, .. }) if value == "Yes"),
        "{result:?}"
    );
}

#[test]
fn header_names_must_be_unambiguous() {
    for (duplicate, name, pos) in [
        (" nic ", "NIC", 7),
        ("BNF_PRESENTATION_CODE", "BNF_PRESENTATION_CODE", 3),
        ("unidentified", "UNIDENTIFIED", 8),
    ] {
        let input = format!("{HEADER},{duplicate}\n");
        let error = Reader::new(input.as_bytes()).err().unwrap();
        assert!(
            error
                .to_string()
                .contains(&format!("duplicate {name} in columns {pos} and 10"))
        );
    }
    let input = format!("{HEADER},extra,extra\n{GOOD},a,b");
    assert_eq!(
        Reader::new(input.as_bytes())
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .nic,
        d("0.20")
    );
    assert!(matches!(
        Reader::new(&b""[..]),
        Err(Error::MissingColumn("YEAR_MONTH"))
    ));
}

#[test]
fn physical_lines_include_blank_lines_and_quoted_newlines() {
    for nl in ["\n", "\r\n", "\r"] {
        for end in [nl, ""] {
            let data = format!("{HEADER}{nl}{GOOD}{nl}{nl}202609,\"Z{nl}Z\",X,1,1,1,bad,N,1{end}");
            let mut rows = Reader::new(data.as_bytes()).unwrap();
            rows.next().unwrap().unwrap();
            assert!(matches!(
                rows.next(),
                Some(Err(Error::InvalidValue { line: 4, .. }))
            ));
        }
    }
}

#[test]
fn physical_lines_across_reads_and_at_eof() {
    use std::io::Read;
    let header = format!("\u{feff}{HEADER}\r");
    let rest = b"\n\r\n202609,\"unfinished\n";
    let mut rows = Reader::new(header.as_bytes().chain(&rest[..])).unwrap();
    assert!(matches!(
        rows.next(),
        Some(Err(Error::ColumnCount { line: 3, .. }))
    ));
}

#[test]
fn chemical_aliases_depend_on_the_presentation_header() {
    for (layout, alias) in [
        ("BNF_CODE", "BNF_CHEMICAL_SUBSTANCE_CODE"),
        ("BNF_PRESENTATION_CODE", "CHEMICAL_SUBSTANCE_BNF_DESCR"),
    ] {
        let header = HEADER.replace("BNF_CODE", layout);
        for columns in [
            format!("{alias}, bnf_chemical_substance "),
            format!("bnf_chemical_substance,{alias}"),
        ] {
            let input = format!("\r\n{header},{columns}\n");
            assert!(
                matches!(
                    Reader::new(input.as_bytes()),
                    Err(Error::InvalidValue { line: 2, column: "header", value })
                        if value.contains("columns 10 and 11")
                ),
                "{input}"
            );
        }
    }
}

#[test]
fn reduced_layouts_distinguish_chemical_codes_from_names() {
    for (column, value, expected) in [
        ("BNF_CODE", "ZZ0000001", "ZZ0000001"),
        ("BNF_PRESENTATION_CODE", "Prednisolone", ""),
    ] {
        let csv = format!(
            "YEAR_MONTH,PRACTICE_CODE,{column},ITEMS,QUANTITY,TOTAL_QUANTITY,NIC,ACTUAL_COST,BNF_CHEMICAL_SUBSTANCE\n202506,ABC,XYZ,1,1,1,0.1,0.09,{value}\n"
        );
        let row = Reader::new(csv.as_bytes())
            .unwrap()
            .next()
            .unwrap()
            .unwrap();
        assert_eq!(row.bnf_chemical_substance_code, expected);
    }
}

#[test]
fn mixed_line_endings_across_buffers() {
    use std::io::Read;
    let head = format!("{HEADER}\r{GOOD}\r");
    let data = head.as_bytes().chain(&b"\n\rX\r"[..]);
    let mut rows = Reader::new(data).unwrap();
    rows.next().unwrap().unwrap();
    assert!(matches!(
        rows.next(),
        Some(Err(Error::ColumnCount { line: 4, .. }))
    ));
}
