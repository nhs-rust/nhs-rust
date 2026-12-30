use nhs_core::{Error, HealthService, NhsNumber, OdsCode};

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
    // Without the length and digit checks, some of these would give a digit.
    for bad in [
        "",
        "1",
        "12345678",
        "1234567890",
        "99900000x",
        "9990000x1",
        "99900 001",
    ] {
        assert_eq!(NhsNumber::check_digit(bad), None, "{bad:?}");
    }
}

#[test]
fn debug_hides_the_digits() {
    let number = NhsNumber::new("9990000018").unwrap();
    assert_eq!(format!("{number:?}"), "NhsNumber(**********)");
}

#[test]
fn the_all_zero_placeholder_is_not_an_nhs_number() {
    assert_eq!(NhsNumber::new("0000000000"), Err(Error::InvalidNhsNumber));
    assert_eq!(NhsNumber::new("000 000 0000"), Err(Error::InvalidNhsNumber));
    assert_eq!(NhsNumber::check_digit("000000000"), None);
    // Other numbers may start with zeros, or end in a check digit of zero.
    assert_eq!(NhsNumber::check_digit("000000001"), Some(9));
    assert_eq!(NhsNumber::check_digit("000000031"), Some(0));
    assert_eq!(NhsNumber::check_digit("000000040"), None);
}

#[test]
fn nhs_numbers_convert_to_and_from_text() {
    let number: NhsNumber = "999 000 0018".parse().unwrap();
    assert_eq!(
        NhsNumber::try_from("9990000018".to_owned()),
        Ok(number.clone())
    );
    assert_eq!(
        NhsNumber::try_from("9990000019".to_owned()),
        Err(Error::InvalidNhsNumber)
    );
    assert_eq!(number.to_string(), "9990000018");
    assert_eq!(String::from(number), "9990000018");
}

#[test]
fn ods_codes_convert_to_and_from_text() {
    let code: OdsCode = " a81001 ".parse().unwrap();
    assert_eq!(OdsCode::try_from("a81001".to_owned()), Ok(code.clone()));
    assert_eq!(code.to_string(), "A81001");
    assert_eq!(AsRef::<str>::as_ref(&code), "A81001");
    assert_eq!(serde_json::to_string(&code).unwrap(), "\"A81001\"");
    assert_eq!(String::from(code), "A81001");
}

#[test]
fn json_errors_do_not_show_nhs_numbers() {
    let number: NhsNumber = serde_json::from_str("\"999 000 0018\"").unwrap();
    assert_eq!(serde_json::to_string(&number).unwrap(), "\"9990000018\"");
    for json in [
        "9990000018",
        "-9990000018",
        "9990000018.5",
        "\"9990000019\"",
        "[9990000018]",
        "{\"9990000018\":1}",
        "null",
    ] {
        let error = serde_json::from_str::<NhsNumber>(json).unwrap_err();
        let text = format!("{error} {error:?}");
        assert!(text.contains("invalid NHS number"), "{json}: {text}");
        assert!(!text.contains("999000001"), "{json}: {text}");
    }
}

#[test]
fn health_services_cover_all_four_uk_nations() {
    assert_eq!(
        HealthService::ALL,
        &[
            HealthService::NhsEngland,
            HealthService::NhsWales,
            HealthService::NhsScotland,
            HealthService::HealthAndSocialCareNorthernIreland,
        ]
    );
    let expected = [
        (
            HealthService::NhsEngland,
            "NHS England",
            "England",
            "nhs-england",
        ),
        (HealthService::NhsWales, "NHS Wales", "Wales", "nhs-wales"),
        (
            HealthService::NhsScotland,
            "NHS Scotland",
            "Scotland",
            "nhs-scotland",
        ),
        (
            HealthService::HealthAndSocialCareNorthernIreland,
            "Health and Social Care in Northern Ireland",
            "Northern Ireland",
            "hsc-northern-ireland",
        ),
    ];
    for (service, name, nation, slug) in expected {
        assert_eq!(service.name(), name);
        assert_eq!(service.to_string(), name);
        assert_eq!(service.nation(), nation);
        assert_eq!(service.slug(), slug);
        assert_eq!(HealthService::from_slug(slug), Some(service));
        assert_eq!(
            HealthService::from_slug(&format!(" {} ", slug.to_ascii_uppercase())),
            Some(service)
        );
        let json = serde_json::to_string(&service).unwrap();
        let round_trip: HealthService = serde_json::from_str(&json).unwrap();
        assert_eq!(round_trip, service);
    }
    for unknown in [
        "",
        "nhs",
        "nhs-northern-ireland",
        "health-and-social-care-northern-ireland",
        "uk",
    ] {
        assert_eq!(HealthService::from_slug(unknown), None, "{unknown:?}");
    }
}
