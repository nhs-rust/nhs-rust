use nhs_ods::*;

fn fixture(name: &str) -> std::fs::File {
    std::fs::File::open(format!(
        "{}/tests/fixtures/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

#[test]
fn reads_gp_practice_fields() {
    let gps = read_gp_practices(fixture("epraccur.csv")).unwrap();
    let a = &gps[0];
    assert_eq!(a.code.as_str(), "Y99001");
    assert_eq!(
        a.address,
        ["THE HEALTH CENTRE", "1 HIGH STREET", "EXAMPLETOWN"]
    );
    assert_eq!(a.postcode, "ZZ1 1AA");
    assert_eq!(a.status, Some(Status::Active));
    assert_eq!(a.telephone, "01234 567890");
    assert_eq!(a.prescribing_setting, Some(4));
    assert_eq!(gps[1].status, Some(Status::Closed));
    assert_eq!(gps[2].prescribing_setting, Some(1));
}

#[test]
fn reads_trusts_and_health_boards_into_one_directory() {
    let mut ods = Directory::new();
    ods.extend(read_gp_practices(fixture("epraccur.csv")).unwrap());
    ods.extend(read_nhs_trusts(fixture("etr.csv")).unwrap());
    ods.extend(read_local_health_boards(fixture("wlhb.csv")).unwrap());
    ods.extend(read_sub_icb_locations(fixture("eccg.csv")).unwrap());
    ods.extend(read_nhs_england_regions(fixture("eauth.csv")).unwrap());
    assert_eq!(ods.len(), 9);

    let trust = ods.lookup("rzz").organisation().unwrap();
    assert_eq!(trust.kind, OrganisationKind::NhsTrust);
    assert_eq!(trust.status, None);
    assert!(ods.lookup("RZZ").is_open());
    assert!(ods.lookup("RZY").is_closed());

    let board = ods.lookup("7Z1");
    assert!(board.is_open());
    assert_eq!(
        board.organisation().unwrap().kind.to_string(),
        "local health board"
    );

    let sub_icb = ods.lookup("99z");
    assert!(sub_icb.is_open());
    assert_eq!(
        sub_icb.organisation().unwrap().kind,
        OrganisationKind::SubIcbLocation
    );
    assert!(ods.lookup("99Y").is_closed());

    let region = ods.lookup("y99");
    assert!(region.is_open());
    assert_eq!(
        region.organisation().unwrap().kind,
        OrganisationKind::NhsEnglandRegion
    );
}

#[test]
fn invalid_codes_are_unknown() {
    let ods: Directory = read_gp_practices(fixture("epraccur.csv"))
        .unwrap()
        .into_iter()
        .collect();
    for code in ["", "Y9", "Y99-001", "Y99001Y99001"] {
        assert!(ods.lookup(code).is_unknown(), "{code:?}");
    }
    assert!(ods.lookup("  y99001 ").is_open());
}

#[test]
fn errors_name_the_line() {
    let bad_date = "Y99001,X,,,,,,,,,1974-04-01,\n";
    match read_gp_practices(bad_date.as_bytes()) {
        Err(Error::InvalidDate {
            line: 1,
            column: "open date",
            ..
        }) => {}
        other => panic!("{other:?}"),
    }
    let short = "Y99001,X,,,\n";
    assert!(matches!(
        read_gp_practices(short.as_bytes()),
        Err(Error::TooFewColumns { line: 1, .. })
    ));
    let bad_code = "\nY9-01,X,,,,,,,,,19740401,\n";
    assert!(matches!(
        read_gp_practices(bad_code.as_bytes()),
        Err(Error::InvalidCodeAt { .. })
    ));
}

#[test]
fn ods_code_parsing() {
    let code: OdsCode = "rj1".parse().unwrap();
    assert_eq!(code.to_string(), "RJ1");
    assert!(OdsCode::new("AB").is_err());
    assert!(OdsCode::new("ABCDEFGHIJK").is_err());
}

#[test]
fn dates_need_eight_digits_and_a_valid_calendar_date() {
    for invalid in ["2024011", "20230229", "20240101x", "2024 101"] {
        let input = format!("Y99001,X,,,,,,,,,20240229,{invalid}\n");
        assert!(
            matches!(
                read_gp_practices(input.as_bytes()),
                Err(Error::InvalidDate { line: 1, column: "close date", value }) if value == invalid
            ),
            "{invalid}"
        );
    }
}

#[test]
fn directory_replaces_an_organisation_with_the_same_code() {
    let mut ods = Directory::new();
    assert!(ods.is_empty());
    let unknown = ods.lookup("Y99001");
    assert_eq!(unknown.organisation(), None);
    assert!(!unknown.is_open() && !unknown.is_closed());

    let mut practice = read_gp_practices(fixture("epraccur.csv"))
        .unwrap()
        .remove(0);
    let code = OdsCode::try_from(" y99001 ".to_owned()).unwrap();
    ods.extend([practice.clone()]);
    assert!(!ods.is_empty());
    assert_eq!(ods.get(&code), Some(&practice));
    assert!(practice.is_open());
    assert!(!ods.lookup(&code).is_unknown());

    practice.status = Some(Status::Closed);
    assert!(!practice.is_open());
    ods.extend([practice.clone()]);
    assert_eq!(ods.iter().collect::<Vec<_>>(), [&practice]);
    assert_eq!(ods.lookup(&code), Lookup::Closed(&practice));
    assert_eq!(String::from(code), "Y99001");
}

#[test]
fn kind_names_and_practice_status_codes() {
    assert_eq!(OrganisationKind::GpPractice.name(), "GP practice");
    assert_eq!(OrganisationKind::NhsTrust.name(), "NHS trust");
    assert_eq!(
        OrganisationKind::LocalHealthBoard.name(),
        "local health board"
    );
    assert_eq!(OrganisationKind::SubIcbLocation.name(), "Sub-ICB location");
    assert_eq!(
        OrganisationKind::NhsEnglandRegion.name(),
        "NHS England region"
    );
    assert_eq!(
        OrganisationKind::PrimaryCareNetwork.name(),
        "primary care network"
    );
    assert_eq!(OrganisationKind::Dispensary.name(), "dispensary");
    assert_eq!(Status::from_code(""), None);
    assert_eq!(Status::from_code("D"), Some(Status::Dormant));
    assert_eq!(Status::from_code("P"), Some(Status::Proposed));
    assert_eq!(Status::from_code("Z"), Some(Status::Other("Z".to_owned())));
}

#[test]
fn date_relative_lookups_respect_inclusive_open_and_close_dates() {
    let mut ods = Directory::new();
    ods.extend(read_gp_practices(fixture("epraccur.csv")).unwrap());
    // Y99002: open 1974-04-01, close 2020-03-31, status C.
    assert!(
        ods.lookup_on("Y99002", Date::constant(1974, 3, 31))
            .is_closed()
    );
    assert!(
        ods.lookup_on("Y99002", Date::constant(1974, 4, 1))
            .is_open()
    );
    assert!(
        ods.lookup_on("Y99002", Date::constant(2019, 12, 1))
            .is_open()
    );
    assert!(
        ods.lookup_on("Y99002", Date::constant(2020, 3, 31))
            .is_open()
    );
    assert!(
        ods.lookup_on("Y99002", Date::constant(2020, 4, 1))
            .is_closed()
    );
    assert!(
        ods.lookup_on("MISSING", Date::constant(2020, 3, 31))
            .is_unknown()
    );
    assert!(
        ods.lookup_on("bad-code", Date::constant(2020, 3, 31))
            .is_unknown()
    );

    let mut org = ods.lookup("Y99001").organisation().unwrap().clone();
    assert!(org.is_open_on(Date::constant(2025, 1, 1)));
    assert!(!org.is_closed_on(Date::constant(2025, 1, 1)));
    org.close_date = None;
    org.status = Some(Status::Closed);
    assert!(!org.is_open_on(Date::constant(2025, 1, 1)));
    assert!(org.is_closed_on(Date::constant(2025, 1, 1)));
}

#[test]
fn skips_empty_records_without_skipping_minimal_rows() {
    let input = ", ,\nABC,X,,,,,,,,,,\n , , \n";
    let rows = read_gp_practices(input.as_bytes()).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].code.as_str(), "ABC");
    assert_eq!(rows[0].open_date, None);
    assert_eq!(rows[0].status, None);
}

#[test]
fn filters_by_kind_and_date_and_iterates_directory() {
    let mut ods = Directory::new();
    ods.extend(read_gp_practices(fixture("epraccur.csv")).unwrap());
    ods.extend(read_nhs_trusts(fixture("etr.csv")).unwrap());
    ods.extend(read_local_health_boards(fixture("wlhb.csv")).unwrap());
    ods.extend(read_sub_icb_locations(fixture("eccg.csv")).unwrap());
    ods.extend(read_nhs_england_regions(fixture("eauth.csv")).unwrap());
    ods.extend(read_primary_care_networks(fixture("epcn.csv")).unwrap());

    ods.extend(read_nhs_trust_sites(fixture("ets.csv")).unwrap());
    ods.extend(read_local_health_board_sites(fixture("wlhbsite.csv")).unwrap());
    ods.extend(read_dispensaries(fixture("edispensary.csv")).unwrap());

    for &kind in OrganisationKind::ALL {
        let count = ods.by_kind(kind).count();
        assert!(count > 0, "expected entries for {kind:?}");
        assert!(ods.by_kind(kind).all(|o| o.kind == kind));
    }

    let open_2019: Vec<_> = ods
        .open_on(Date::constant(2019, 6, 1))
        .map(|o| o.code.as_str())
        .collect();
    let open_2025: Vec<_> = ods
        .open_on(Date::constant(2025, 6, 1))
        .map(|o| o.code.as_str())
        .collect();
    assert!(open_2019.contains(&"Y99002"));
    assert!(!open_2025.contains(&"Y99002"));

    let mut via_ref = 0usize;
    for org in &ods {
        crate::assert_json_round_trip(org);
        via_ref += 1;
    }
    assert_eq!(via_ref, ods.len());

    let total = ods.len();
    let mut via_owned = 0usize;
    for _org in ods {
        via_owned += 1;
    }
    assert_eq!(via_owned, total);
}

#[test]
fn physical_lines_include_blank_lines_and_quoted_newlines() {
    for nl in ["\n", "\r\n", "\r"] {
        for end in [nl, ""] {
            let data = format!("Y99001,OPEN,,,,,,,,,,{nl}{nl}BAD,\"a{nl}b\"{end}");
            let got = read_gp_practices(data.as_bytes());
            assert!(
                matches!(got, Err(Error::TooFewColumns { line: 3, .. })),
                "{got:?}"
            );
        }
        let data = format!("{nl}Y99001,X,99Z,,U99001,Y,99Z,,bad,,TRUE{nl}");
        assert!(matches!(
            nhs_ods::read_network_memberships(data.as_bytes()),
            Err(Error::InvalidDate { line: 2, .. })
        ));
    }
}

#[test]
fn health_service_classification_and_directory_filtering() {
    assert_eq!(
        OrganisationKind::SubIcbLocation.health_service(),
        Some(HealthService::NhsEngland)
    );
    assert_eq!(
        OrganisationKind::NhsEnglandRegion.health_service(),
        Some(HealthService::NhsEngland)
    );
    assert_eq!(
        OrganisationKind::PrimaryCareNetwork.health_service(),
        Some(HealthService::NhsEngland)
    );
    assert_eq!(
        OrganisationKind::LocalHealthBoard.health_service(),
        Some(HealthService::NhsWales)
    );
    assert_eq!(
        OrganisationKind::LocalHealthBoardSite.health_service(),
        Some(HealthService::NhsWales)
    );
    assert_eq!(OrganisationKind::GpPractice.health_service(), None);
    assert_eq!(OrganisationKind::Dispensary.health_service(), None);
    assert_eq!(OrganisationKind::NhsTrust.health_service(), None);
    assert_eq!(OrganisationKind::NhsTrustSite.health_service(), None);

    let mut ods = Directory::new();
    ods.extend(read_gp_practices(fixture("epraccur.csv")).unwrap());
    ods.extend(read_dispensaries(fixture("edispensary.csv")).unwrap());
    ods.extend(read_nhs_trusts(fixture("etr.csv")).unwrap());
    ods.extend(read_local_health_boards(fixture("wlhb.csv")).unwrap());
    ods.extend(read_local_health_board_sites(fixture("wlhbsite.csv")).unwrap());
    ods.extend(read_sub_icb_locations(fixture("eccg.csv")).unwrap());
    ods.extend(read_nhs_england_regions(fixture("eauth.csv")).unwrap());
    ods.extend(read_primary_care_networks(fixture("epcn.csv")).unwrap());
    ods.extend(
        read_gp_practices(
            "W99001,WELSH SURGERY,w00,7A1,,,,,,,20010401,,ACTIVE\n\
             X99001,UNKNOWN GROUPING,,,,,,,,,,20010401,,ACTIVE\n"
                .as_bytes(),
        )
        .unwrap(),
    );

    assert_eq!(
        ods.lookup("Y99001")
            .organisation()
            .unwrap()
            .health_service(),
        Some(HealthService::NhsEngland)
    );
    assert_eq!(
        ods.lookup("W99001")
            .organisation()
            .unwrap()
            .health_service(),
        Some(HealthService::NhsWales)
    );
    assert_eq!(
        ods.lookup("X99001")
            .organisation()
            .unwrap()
            .health_service(),
        None
    );
    assert_eq!(
        ods.lookup("7Z1").organisation().unwrap().health_service(),
        Some(HealthService::NhsWales)
    );
    assert_eq!(
        ods.lookup("FZ9901")
            .organisation()
            .unwrap()
            .health_service(),
        Some(HealthService::NhsEngland)
    );
    assert_eq!(
        ods.lookup("FZ9902")
            .organisation()
            .unwrap()
            .health_service(),
        Some(HealthService::NhsWales)
    );
    assert!(ods.lookup("FZ9902").is_open());
    assert!(ods.lookup("FZ9903").is_closed());
    assert_eq!(
        ods.lookup("FZ9903").organisation().unwrap().status,
        Some(Status::Closed)
    );

    assert_eq!(
        roles::health_service(roles::WELSH_LOCAL_HEALTH_BOARD),
        Some(HealthService::NhsWales)
    );
    assert_eq!(
        roles::health_service(roles::WELSH_LOCAL_HEALTH_BOARD_SITE),
        Some(HealthService::NhsWales)
    );
    assert_eq!(
        roles::health_service(" ro144 "),
        Some(HealthService::NhsWales)
    );
    assert_eq!(
        roles::health_service(roles::INTEGRATED_CARE_BOARD),
        Some(HealthService::NhsEngland)
    );
    assert_eq!(
        roles::health_service(roles::SCOTTISH_HEALTH_BOARD),
        Some(HealthService::NhsScotland)
    );
    assert_eq!(
        roles::health_service(roles::SCOTTISH_GP_PRACTICE),
        Some(HealthService::NhsScotland)
    );
    assert_eq!(roles::health_service(roles::PHARMACY), None);
    assert_eq!(roles::health_service(roles::GP_PRACTICE), None);

    let england_codes: Vec<_> = ods
        .by_health_service(HealthService::NhsEngland)
        .map(|o| o.code.as_str())
        .collect();
    assert!(england_codes.contains(&"Y99001"));
    assert!(england_codes.contains(&"RZZ"));
    assert!(!england_codes.contains(&"7Z1"));
    assert!(!england_codes.contains(&"W99001"));
    assert!(!england_codes.contains(&"X99001"));

    let wales_codes: Vec<_> = ods
        .by_health_service(HealthService::NhsWales)
        .map(|o| o.code.as_str())
        .collect();
    assert!(wales_codes.contains(&"7Z1"));
    assert!(wales_codes.contains(&"W99001"));
    assert!(!wales_codes.contains(&"Y99001"));

    assert_eq!(ods.by_health_service(HealthService::NhsScotland).count(), 0);
    assert_eq!(
        ods.by_health_service(HealthService::HealthAndSocialCareNorthernIreland)
            .count(),
        0
    );
}

/// Welsh rows in current exports have a blank national grouping.
#[test]
fn welsh_records_are_found_without_a_national_grouping() {
    let gp = |code: &str, grouping: &str, commissioner: &str| {
        format!(
            "{code},EXAMPLE SURGERY,{grouping},,,,,,,,20010401,,ACTIVE,B,{commissioner},,,,,,,,,,,RO76,\n"
        )
    };
    let gps = [
        gp("W99001", "", "7A9"),
        // Commissioned by a Welsh board, from a postcode in England.
        gp("W99002", "Y60", "7A9"),
        // A Crown dependency practice also has a blank grouping.
        gp("J99001", "", ""),
        gp("A99001", "Y60", "99Z"),
    ]
    .concat();
    let services: Vec<_> = read_gp_practices(gps.as_bytes())
        .unwrap()
        .iter()
        .map(Organisation::health_service)
        .collect();
    let wales = Some(HealthService::NhsWales);
    let england = Some(HealthService::NhsEngland);
    assert_eq!(services, [wales, wales, None, england]);

    // A dispensary names its care organisation in column 24, not column 15.
    let pharmacy = |code: &str, grouping: &str, care: &str| {
        format!(
            "{code},EXAMPLE PHARMACY,{grouping},,,,,,,,20010401,,ACTIVE,RO182,P999,,,,,,,1,,{care},,,\n"
        )
    };
    let pharmacies = [
        pharmacy("FZ999", "", "7A9"),
        pharmacy("FZ998", "Y60", "QZZ"),
    ]
    .concat();
    let found = read_dispensaries(pharmacies.as_bytes()).unwrap();
    assert_eq!(found[0].commissioner, Some("7A9".parse().unwrap()));
    assert_eq!(found[0].health_service(), wales);
    assert_eq!(found[1].commissioner, Some("QZZ".parse().unwrap()));
    assert_eq!(found[1].health_service(), england);

    // The three NHS Wales trusts, and another blank row.
    let row =
        |code: &str, operator: &str| format!("{code},EXAMPLE,,,,,,,,,20010401,,,,{operator},,\n");
    let trusts = ["RQF", "RT4", "RYT", "RZZ"]
        .map(|code| row(code, ""))
        .concat();
    let services: Vec<_> = read_nhs_trusts(trusts.as_bytes())
        .unwrap()
        .iter()
        .map(Organisation::health_service)
        .collect();
    assert_eq!(services, [wales, wales, wales, None]);

    let sites = [
        row("RT401", "RT4"),
        row("Z1A0Z", "RT4"),
        row("RZZ01", "RZZ"),
    ]
    .concat();
    let found = read_nhs_trust_sites_with_operators(sites.as_bytes()).unwrap();
    let by_site: Vec<_> = found.iter().map(|s| s.site.health_service()).collect();
    assert_eq!(by_site, [wales, None, None]);
    let by_operator: Vec<_> = found.iter().map(TrustSite::health_service).collect();
    assert_eq!(by_operator, [wales, wales, None]);
}

/// Some settings, such as `RO331` (PCC pharmacy), have no legacy number.
#[test]
fn an_unnumbered_prescribing_setting_can_be_told_from_a_blank_one() {
    let row = |setting: &str| {
        let mut columns = [""; 27];
        (columns[0], columns[1], columns[25]) = ("Y99001", "EXAMPLE", setting);
        columns.join(",") + "\n"
    };
    let csv = [row("RO331"), row(""), row("RO76")].concat();
    let found = read_gp_practices_with_settings(csv.as_bytes()).unwrap();
    let got: Vec<_> = found
        .iter()
        .map(|p| (p.practice.prescribing_setting, p.published_setting.as_str()))
        .collect();
    assert_eq!(got, [(None, "RO331"), (None, ""), (Some(4), "RO76")]);
    let json = serde_json::to_string(&found).unwrap();
    assert_eq!(
        serde_json::from_str::<Vec<PracticeSetting>>(&json).unwrap(),
        found
    );
}
