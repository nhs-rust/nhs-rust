use nhs_ods::{Date, Directory, Lookup, Organisation, OrganisationKind, Status, read_gp_practices};
use proptest::prelude::*;

proptest! {
    #[test]
    fn standard_rows_normalise_codes_and_decode_quoted_names(
        code in "[a-zA-Z0-9]{3,10}",
        name in "[a-zA-Z0-9, \"é中]{1,40}",
        closed in any::<bool>(),
    ) {
        let mut csv = csv::Writer::from_writer(Vec::new());
        let close = if closed { "20240229" } else { "" };
        csv.write_record([&format!(" {code} "), &name, "", "", "", "", "", "", "", "", "20000101", close]).unwrap();
        let bytes = csv.into_inner().unwrap();
        let rows = read_gp_practices(&bytes[..]).unwrap();
        prop_assert_eq!(rows.len(), 1);
        prop_assert_eq!(rows[0].code.as_str(), code.to_ascii_uppercase());
        prop_assert_eq!(rows[0].name.as_str(), name.trim());
        prop_assert_eq!(rows[0].is_closed(), closed);
    }

    #[test]
    fn open_on_matches_inclusive_date_interval(
        open_day in 1..=28i8,
        close_day in 1..=28i8,
        query_day in 1..=28i8,
        open_month in 1..=6i8,
        close_month in 7..=12i8,
        query_month in 1..=12i8,
    ) {
        let open = Date::new(2020, open_month, open_day).unwrap();
        let close = Date::new(2020, close_month, close_day).unwrap();
        let query = Date::new(2020, query_month, query_day).unwrap();
        let org = Organisation {
            code: "Y99001".parse().unwrap(),
            name: "TEST".to_owned(),
            kind: OrganisationKind::GpPractice,
            national_grouping: String::new(),
            high_level_health_geography: String::new(),
            address: Vec::new(),
            postcode: String::new(),
            open_date: Some(open),
            close_date: Some(close),
            status: Some(Status::Closed),
            commissioner: None,
            telephone: String::new(),
            prescribing_setting: None,
        };
        let expected = query >= open && query <= close;
        prop_assert_eq!(org.is_open_on(query), expected);
        prop_assert_eq!(org.is_closed_on(query), !expected);

        let dir: Directory = [org].into_iter().collect();
        prop_assert_eq!(
            matches!(dir.lookup_on(" y99001 ", query), Lookup::Open(_)),
            expected
        );
    }
}
