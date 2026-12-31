use nhs_wpd::{
    ChemicalSubstance, Date, Decimal, Error, PracticeAddress, Reader, Row, YearMonth,
    read_chemical_substances, read_practice_addresses,
};
use std::collections::HashMap;
use std::path::PathBuf;

fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

#[test]
fn reads_all_three_nwssp_files_and_joins_them() {
    let mut reader = Reader::from_path(fixture_path("gp_data_sample.csv")).unwrap();
    assert_eq!(reader.headers().unwrap().len(), 12);
    let rows: Vec<Row> = reader.map(Result::unwrap).collect();
    assert_eq!(rows.len(), 3);

    let first = &rows[0];
    assert_eq!(first.health_board, "7Z1");
    assert_eq!(first.health_board_ods_code().unwrap().as_str(), "7Z1");
    assert_eq!(first.locality, "Z01");
    assert_eq!(first.practice_code, "W99001");
    assert_eq!(first.practice_ods_code().unwrap().as_str(), "W99001");
    assert_eq!(first.bnf_code, "0407010H0AAAMAM");
    assert_eq!(first.chemical_substance_code(), "0407010H0");
    assert_eq!(first.bnf_name, "Paracetamol 500mg tablets");
    assert_eq!(first.items, 3);
    assert_eq!(first.nic.to_string(), "4.20");
    assert_eq!(first.actual_cost.to_string(), "3.90");
    assert_eq!(first.quantity.to_string(), "84");
    assert_eq!(first.ddd.unwrap().to_string(), "21.0");
    assert_eq!(first.adq.unwrap().to_string(), "28.0");
    assert_eq!(first.period, YearMonth::new(2026, 9).unwrap());
    assert_eq!(rows[1].ddd, None);
    assert_eq!(rows[2].adq, None);

    let chemicals: HashMap<_, _> = read_chemical_substances(
        std::fs::File::open(fixture_path("chem_substance_sample.csv")).unwrap(),
    )
    .unwrap()
    .into_iter()
    .map(|c| (c.code.clone(), c))
    .collect();
    assert_eq!(
        chemicals[first.chemical_substance_code()].name,
        "Paracetamol"
    );

    let addresses: HashMap<_, _> =
        read_practice_addresses(std::fs::File::open(fixture_path("address_sample.csv")).unwrap())
            .unwrap()
            .into_iter()
            .map(|a| (a.practice_code.clone(), a))
            .collect();
    let addr = &addresses["W99001"];
    assert_eq!(addr.period, Some(YearMonth::new(2026, 9).unwrap()));
    // Published files have no practice name column: the name is in `Street`.
    assert_eq!(addr.practice_name, "");
    assert_eq!(addr.locality, "");
    assert_eq!(addr.street, "EXAMPLE CARDIFF SURGERY");
    assert_eq!(addr.area, "10 QUEEN STREET");
    assert_eq!(addr.posttown, "EXAMPLECARDIFF");
    assert_eq!(addr.county, "SOUTH GLAMORGAN");
    assert_eq!(addr.postcode, "ZZ3 1AA");
    assert_eq!(addr.practice_ods_code().unwrap().as_str(), "W99001");
    assert_eq!(addr.health_board, "");
    assert_eq!(addr.health_board_ods_code(), None);

    // Round-trip Serde for all three types.
    let row_json = serde_json::to_string(first).unwrap();
    assert_eq!(serde_json::from_str::<Row>(&row_json).unwrap(), *first);
    let chem_json = serde_json::to_string(&chemicals["0407010H0"]).unwrap();
    assert_eq!(
        serde_json::from_str::<ChemicalSubstance>(&chem_json).unwrap(),
        chemicals["0407010H0"]
    );
    let addr_json = serde_json::to_string(addr).unwrap();
    assert_eq!(
        serde_json::from_str::<PracticeAddress>(&addr_json).unwrap(),
        *addr
    );
}

#[test]
fn reads_the_documented_companion_headers() {
    let chemicals =
        read_chemical_substances("BNFChemical,Chemical\n0212000B0,Example statin\n".as_bytes())
            .unwrap();
    assert_eq!(chemicals[0].code, "0212000B0");
    assert_eq!(chemicals[0].name, "Example statin");
    // As published: CRLF endings, a space in the header and padded names.
    let padded = read_chemical_substances(
        "BNFChemical, Chemical\r\n0212000B0,Example statin      \r\n".as_bytes(),
    )
    .unwrap();
    assert_eq!(padded, chemicals);

    // The layout in NWSSP's notes, and in archives up to 2022.
    let csv = "\
Period,PracticeID,Locality,Street,Area,Posttown,County,Postcode
202002,W99001,EXAMPLE BOARD,EXAMPLE SURGERY,1 HIGH ST,EXAMPLETOWN,,ZZ99 9ZZ
";
    let addresses = read_practice_addresses(csv.as_bytes()).unwrap();
    assert_eq!(addresses[0].practice_code, "W99001");
    assert_eq!(addresses[0].locality, "EXAMPLE BOARD");
    assert_eq!(addresses[0].street, "EXAMPLE SURGERY");

    // An address file must say who or where the practice is.
    assert!(matches!(
        read_practice_addresses("PracticeID,Postcode\nW99001,ZZ99 9ZZ\n".as_bytes()),
        Err(Error::MissingColumn("Street"))
    ));
}

#[test]
fn short_bnf_codes_and_header_aliases_work() {
    let csv = "\
HealthBoard,PracticeCode,BNF_CODE,BNFDescription,Items,NIC,ActualCost,Quantity,YearMonth
7Z1,W99001,2101,Appliance,2.0,1.5e1,1.4e+1,10,2026-09
, , , , , , , ,
7Z1,W99002,0407010H0AAAMAM,Paracetamol,1,0.50,0.45,10,202609
";
    let rows: Vec<_> = Reader::new(csv.as_bytes())
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].chemical_substance_code(), "2101");
    assert_eq!(rows[0].nic, Decimal::from(15));
    assert_eq!(rows[0].actual_cost, Decimal::from(14));
    assert_eq!(rows[0].locality, "");
    assert_eq!(rows[0].ddd, None);
    assert_eq!(rows[0].adq, None);
    assert_eq!(rows[0].period, rows[1].period);
}

#[test]
fn reports_header_column_count_and_value_errors_with_physical_lines() {
    // Missing required column.
    assert!(matches!(
        Reader::new("PracticeID,BNFCode,Items,NIC,ActCost,Quantity,Period\n".as_bytes()),
        Err(Error::MissingColumn("HB"))
    ));

    // Duplicate header alias.
    assert!(matches!(
        Reader::new(
            "HB,HealthBoard,PracticeID,BNFCode,Items,NIC,ActCost,Quantity,Period\n".as_bytes()
        ),
        Err(Error::InvalidValue {
            line: 1,
            column: "header",
            ..
        })
    ));

    // Column count mismatch and bad values across blank lines and CRLF / CR.
    let csv = "HB,PracticeID,BNFCode,Items,NIC,ActCost,Quantity,DDD,Period\r\n\
               \r\n\
               7Z1,W99001,0407010H0AAAMAM,1,1.0,0.9,10\r\n\
               7Z1,,0407010H0AAAMAM,1,1.0,0.9,10,,202609\r\n\
               7Z1,W99001,0407010H0AAAMAM,bad,1.0,0.9,10,,202609\r\n\
               7Z1,W99001,0407010H0AAAMAM,1,1_000,0.9,10,,202609\r\n\
               7Z1,W99001,0407010H0AAAMAM,1,2e-+1,0.9,10,,202609\r\n\
               7Z1,W99001,0407010H0AAAMAM,1,1.0,0.9,10,bad,202609\r\n\
               7Z1,W99001,0407010H0AAAMAM,1,1.0,0.9,10,,202613\r\n\
               7Z1,W99001,0407010H0AAAMAM,1,1.0,0.9,10,,202609\r\n";
    let results: Vec<_> = Reader::new(csv.as_bytes()).unwrap().collect();
    assert!(matches!(
        results[0],
        Err(Error::ColumnCount {
            line: 3,
            expected: 9,
            found: 7
        })
    ));
    assert!(matches!(
        results[1],
        Err(Error::InvalidValue {
            line: 4,
            column: "PracticeID",
            ..
        })
    ));
    assert!(matches!(
        results[2],
        Err(Error::InvalidValue {
            line: 5,
            column: "Items",
            ..
        })
    ));
    assert!(matches!(
        results[3],
        Err(Error::InvalidValue {
            line: 6,
            column: "NIC",
            ..
        })
    ));
    assert!(matches!(
        results[4],
        Err(Error::InvalidValue {
            line: 7,
            column: "NIC",
            ..
        })
    ));
    assert!(matches!(
        results[5],
        Err(Error::InvalidValue {
            line: 8,
            column: "DDD",
            ..
        })
    ));
    assert!(matches!(
        results[6],
        Err(Error::InvalidValue {
            line: 9,
            column: "Period",
            ..
        })
    ));
    assert!(results[7].is_ok());

    // Companion readers validate columns, blank rows, and empty required fields.
    assert_eq!(
        read_chemical_substances("ChemSub,ChemName\n\n0407010H0,Paracetamol\n".as_bytes())
            .unwrap()
            .len(),
        1
    );
    assert!(matches!(
        read_chemical_substances("ChemSub,ChemName\n0407010H0\n".as_bytes()),
        Err(Error::ColumnCount { line: 2, .. })
    ));
    assert!(matches!(
        read_chemical_substances("ChemSub,ChemName\n,Paracetamol\n".as_bytes()),
        Err(Error::InvalidValue {
            line: 2,
            column: "BNFChemical",
            ..
        })
    ));
    assert!(matches!(
        read_chemical_substances("ChemSub,ChemName\n0407010H0,\n".as_bytes()),
        Err(Error::InvalidValue {
            line: 2,
            column: "Chemical",
            ..
        })
    ));

    assert_eq!(
        read_practice_addresses("PracticeID,PracticeName\n\nW99001,SURGERY\n".as_bytes()).unwrap()
            [0]
        .period,
        None
    );
    assert!(matches!(
        read_practice_addresses("PracticeID,PracticeName\nW99001\n".as_bytes()),
        Err(Error::ColumnCount { line: 2, .. })
    ));
    // Published files hold an address with no practice code. It is kept.
    let unnumbered =
        read_practice_addresses("PracticeID,PracticeName\n,SURGERY\n".as_bytes()).unwrap();
    assert_eq!(unnumbered[0].practice_code, "");
    assert_eq!(unnumbered[0].practice_ods_code(), None);
    assert!(matches!(
        read_practice_addresses(
            "Period,PracticeID,PracticeName\n202699,W99001,SURGERY\n".as_bytes()
        ),
        Err(Error::InvalidValue {
            line: 2,
            column: "Period",
            ..
        })
    ));
}

#[test]
fn year_month_date_conversions_and_serde() {
    let ym: YearMonth = "202609".parse().unwrap();
    assert_eq!(ym.year(), 2026);
    assert_eq!(ym.month(), 9);
    assert_eq!(ym.first_day(), Some(Date::constant(2026, 9, 1)));
    assert_eq!(ym.last_day(), Some(Date::constant(2026, 9, 30)));
    assert!(ym.contains(Date::constant(2026, 9, 15)));
    assert!(!ym.contains(Date::constant(2026, 10, 1)));
    assert_eq!(
        YearMonth::try_from(Date::constant(2026, 9, 15)).unwrap(),
        ym
    );
    assert!(YearMonth::try_from(Date::constant(-1, 1, 1)).is_err());
    assert_eq!(YearMonth::try_from("2026-09".to_owned()).unwrap(), ym);
    assert_eq!(String::from(ym), "2026-09");
    let json = serde_json::to_string(&ym).unwrap();
    assert_eq!(json, "\"2026-09\"");
    assert_eq!(serde_json::from_str::<YearMonth>(&json).unwrap(), ym);
    for bad in [
        "", "2026", "2026-00", "2026-13", "+026-09", "2026-+9", "abcd09", "2026ab",
    ] {
        assert!(bad.parse::<YearMonth>().is_err(), "{bad:?}");
    }
    assert_eq!(YearMonth::new(10_000, 1), None);
}
