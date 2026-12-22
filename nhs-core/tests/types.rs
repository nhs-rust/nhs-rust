use nhs_core::{Error, NhsNumber, OdsCode};

#[test]
fn ods_codes_are_normalised() {
    assert_eq!(OdsCode::new(" rj1 ").unwrap().as_str(), "RJ1");
    assert_eq!(
        OdsCode::new("A8-1001"),
        Err(Error::InvalidOdsCode("A8-1001".to_owned()))
    );
}

#[test]
fn nhs_numbers_need_a_valid_check_digit() {
    for good in ["9990000018", "999 000 0018", "999-000-0018"] {
        assert_eq!(NhsNumber::new(good).unwrap().as_str(), "9990000018");
    }
    for bad in ["", "9990000019", "999000001", "99900000180", "999000001x"] {
        assert_eq!(NhsNumber::new(bad), Err(Error::InvalidNhsNumber), "{bad}");
    }
}

#[test]
fn check_digit_rejects_bad_stems() {
    assert_eq!(NhsNumber::check_digit("999000001"), Some(8));
    assert_eq!(NhsNumber::check_digit("99900000"), None);
    assert_eq!(NhsNumber::check_digit("99900000é"), None);
}

#[test]
fn debug_hides_the_digits() {
    let number = NhsNumber::new("9990000018").unwrap();
    assert!(!format!("{number:?}").contains("999"));
}
