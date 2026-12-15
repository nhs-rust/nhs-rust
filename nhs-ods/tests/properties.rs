use nhs_ods::read_gp_practices;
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
}
