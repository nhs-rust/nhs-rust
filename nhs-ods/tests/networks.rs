use nhs_ods::*;

fn fixture(name: &str) -> std::fs::File {
    std::fs::File::open(format!(
        "{}/tests/fixtures/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

#[test]
fn reads_network_fields() {
    let networks = read_primary_care_networks(fixture("epcn.csv")).unwrap();
    assert_eq!(networks.len(), 3);
    assert_eq!(
        networks[0],
        Organisation {
            code: "U99001".parse().unwrap(),
            name: "EXAMPLE NORTH PCN".to_owned(),
            kind: OrganisationKind::PrimaryCareNetwork,
            national_grouping: String::new(),
            high_level_health_geography: String::new(),
            address: ["THE HEALTH CENTRE", "1 HIGH STREET", "EXAMPLETOWN"]
                .map(str::to_owned)
                .to_vec(),
            postcode: "ZZ1 1AA".to_owned(),
            open_date: Some(Date::constant(2019, 7, 1)),
            close_date: None,
            status: None,
            commissioner: Some("99Z".parse().unwrap()),
            telephone: String::new(),
            prescribing_setting: None,
        }
    );
    // Two networks in the real export have no Sub-ICB location.
    assert_eq!(networks[2].commissioner, None);

    let ods: Directory = networks.into_iter().collect();
    assert!(ods.lookup("u99001").is_open());
    assert!(ods.lookup("U99002").is_closed());
    let last_day = Date::constant(2023, 3, 31);
    assert!(ods.lookup_on("U99002", last_day).is_open());
    assert!(ods.lookup_on("U99003", last_day).is_closed());
}

#[test]
fn practices_have_a_commissioner() {
    let row = |commissioner: &str| {
        let csv = format!("Y99001,X,,,,,,,,,19740401,,ACTIVE,B,{commissioner},,\n");
        let found = read_gp_practices(csv.as_bytes());
        // Other kinds have something else, or nothing, in that column.
        let trust = read_nhs_trusts(csv.as_bytes()).unwrap().remove(0);
        assert_eq!(trust.commissioner, None);
        found.map(|mut rows| rows.remove(0).commissioner)
    };
    assert_eq!(row("99z").unwrap(), Some("99Z".parse().unwrap()));
    assert_eq!(row("").unwrap(), None);
    assert!(matches!(
        row("9-9"),
        Err(Error::InvalidCodeAt { line: 1, value }) if value == "9-9"
    ));
}

#[test]
fn memberships_say_which_network_a_practice_was_in() {
    let memberships = read_network_memberships(fixture("epcncorepartnerdetails.csv")).unwrap();
    assert_eq!(memberships.len(), 3);
    crate::assert_json_round_trip(&memberships);
    let on = |date| -> Vec<&str> {
        memberships
            .iter()
            .filter(|m| m.practice.as_str() == "Y99001" && m.is_current_on(date))
            .map(|m| m.network.as_str())
            .collect()
    };
    assert!(on(Date::constant(2019, 6, 30)).is_empty());
    assert_eq!(on(Date::constant(2019, 7, 1)), ["U99002"]);
    assert_eq!(on(Date::constant(2023, 3, 31)), ["U99002"]);
    assert_eq!(on(Date::constant(2023, 4, 1)), ["U99001"]);

    let undated = NetworkMembership {
        start_date: None,
        end_date: None,
        ..memberships[0].clone()
    };
    assert!(undated.is_current_on(Date::constant(2000, 1, 1)));
}

#[test]
fn damaged_memberships_are_errors() {
    let read = |csv: &str| read_network_memberships(csv.as_bytes());
    assert!(read("\n,,\n").unwrap().is_empty());
    assert!(matches!(
        read("Y99001,X,99Z,,U99001,Y,99Z,,20190701\n"),
        Err(Error::TooFewColumns {
            line: 1,
            expected: 10,
            found: 9
        })
    ));
    assert!(matches!(
        read("Y99001,X,99Z,,,Y,99Z,,20190701,,TRUE\n"),
        Err(Error::InvalidCodeAt { line: 1, .. })
    ));
    for (start, end, name) in [("2019", "", "start date"), ("20190701", "x", "end date")] {
        let csv = format!("Y99001,X,99Z,,U99001,Y,99Z,,{start},{end},TRUE\n");
        assert!(
            matches!(read(&csv), Err(Error::InvalidDate { line: 1, column, .. }) if column == name),
            "{name}"
        );
    }
}

/// Each layout has something other than a date where the other has its dates.
#[test]
fn a_file_in_the_other_layout_is_an_error() {
    assert!(read_gp_practices(fixture("epcn.csv")).is_err());
    assert!(read_primary_care_networks(fixture("epraccur.csv")).is_err());
}
