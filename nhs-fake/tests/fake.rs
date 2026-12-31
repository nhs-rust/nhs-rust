use nhs_fake::{Fake, OrganisationKind};
use nhs_ods::{Directory, Lookup, read_network_memberships, read_standard};
use std::collections::HashSet;

fn ods(seed: u64, kind: OrganisationKind, count: usize) -> Vec<u8> {
    let mut out = Vec::new();
    Fake::new(seed).write_ods(kind, count, &mut out).unwrap();
    out
}

#[test]
fn every_kind_reads_back() {
    let mut codes = HashSet::new();
    for &kind in OrganisationKind::ALL {
        let rows = read_standard(ods(1, kind, 16).as_slice(), kind).unwrap();
        assert_eq!(rows.len(), 16, "{kind}");
        assert!(
            rows.iter().all(|row| codes.insert(row.code.clone())),
            "{kind}"
        );
        assert_eq!(rows.iter().filter(|o| o.is_closed()).count(), 2, "{kind}");
        assert!(rows.iter().all(|o| o.name.starts_with("EXAMPLE ")));
    }
}

#[test]
fn sites_join_to_trusts_and_match_the_published_layouts() {
    use OrganisationKind::*;
    for seed in [0, 42, u64::MAX] {
        let count = 100;
        let trusts: Directory = read_standard(&ods(seed, NhsTrust, count)[..], NhsTrust)
            .unwrap()
            .into_iter()
            .collect();
        let csv = ods(seed, NhsTrustSite, count);
        let sites = nhs_ods::read_nhs_trust_sites_with_operators(&csv[..]).unwrap();
        assert_eq!(sites.len(), count);
        assert_eq!(sites[0].site.code.as_str(), "ZH001");
        let mut operators = HashSet::new();
        for entry in &sites {
            let operator = entry.operator.as_ref().unwrap();
            operators.insert(operator);
            let trust = trusts.get(operator).unwrap();
            assert!(trust.is_open());
            assert!(trust.is_open_on(entry.site.open_date.unwrap()));
            if let Some(close) = entry.site.close_date {
                assert!(entry.site.open_date.unwrap() <= close);
                assert!(trust.is_open_on(close));
            }
            assert_eq!(entry.site.commissioner, None);
        }
        assert!(operators.len() > 1 && operators.len() < count);
        let welsh = ods(seed, LocalHealthBoardSite, count);
        let boards = nhs_ods::read_local_health_board_sites(&welsh[..]).unwrap();
        assert_eq!(boards[0].code.as_str(), "ZB001");
        assert!(boards.iter().all(|site| site.telephone.is_empty()));
        for (data, kind) in [(&csv, NhsTrustSite), (&welsh, LocalHealthBoardSite)] {
            assert!(data.starts_with(&ods(seed, kind, 9)));
            for row in std::str::from_utf8(data).unwrap().lines() {
                let columns: Vec<_> = row.split(',').collect();
                assert_eq!(columns.len(), 27);
                if kind == LocalHealthBoardSite {
                    assert_eq!(columns[14], r#""""#);
                }
            }
        }
    }
}

#[test]
fn seed_decides_the_data() {
    let gp = OrganisationKind::GpPractice;
    assert_eq!(ods(7, gp, 20), ods(7, gp, 20));
    assert_ne!(ods(7, gp, 20), ods(8, gp, 20));
    // A longer export starts with the shorter one.
    assert!(ods(7, gp, 20).starts_with(&ods(7, gp, 5)));
}

#[test]
fn prescribing_rows_join_to_practices() {
    let gp = OrganisationKind::GpPractice;
    let directory: Directory = read_standard(ods(3, gp, 4).as_slice(), gp)
        .unwrap()
        .into_iter()
        .collect();
    let mut epd = Vec::new();
    Fake::new(3).write_epd(2026, 9, 4, 50, &mut epd).unwrap();
    let rows: Vec<_> = nhs_epd::Reader::new(epd.as_slice())
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(rows.len(), 50);
    for row in rows {
        let code = row.practice_ods_code().unwrap();
        let practice = match directory.lookup(code.as_str()) {
            Lookup::Open(o) | Lookup::Closed(o) => o,
            Lookup::Unknown => panic!("unknown practice {code}"),
        };
        assert_eq!(practice.name, row.practice_name);
        assert_eq!(
            row.total_quantity,
            row.quantity * nhs_epd::Decimal::from(row.items)
        );
        assert!(row.actual_cost <= row.nic);
    }
}

#[test]
fn networks_join_to_practices_and_sub_icb_locations() {
    use OrganisationKind::*;
    let count = 100;
    let mut directory = Directory::new();
    for kind in [GpPractice, SubIcbLocation, PrimaryCareNetwork] {
        directory.extend(read_standard(ods(3, kind, count).as_slice(), kind).unwrap());
    }
    for network in directory.by_kind(PrimaryCareNetwork) {
        let sub_icb = directory.lookup(network.commissioner.as_ref().unwrap());
        assert!(sub_icb.is_open(), "{network:?}");
        assert_eq!(sub_icb.organisation().unwrap().kind, SubIcbLocation);
    }

    let mut csv = Vec::new();
    Fake::new(3)
        .write_network_memberships(count, &mut csv)
        .unwrap();
    let memberships = read_network_memberships(csv.as_slice()).unwrap();
    let mut practices = HashSet::new();
    for m in &memberships {
        assert!(practices.insert(&m.practice), "{m:?}");
        let practice = directory.get(&m.practice).unwrap();
        assert_eq!(practice.kind, GpPractice);
        assert_eq!(practice.close_date, m.end_date);
        let network = directory.get(&m.network).unwrap();
        assert_eq!(network.kind, PrimaryCareNetwork);
        assert!(network.is_open());
        assert!(network.open_date <= m.start_date);
        assert!(m.end_date.is_none_or(|end| Some(end) > m.start_date));
    }
    // Only a practice that closed before networks began has no row.
    let began = memberships[0].start_date;
    for practice in directory.by_kind(GpPractice) {
        let too_early = practice.close_date.is_some() && practice.close_date < began;
        assert_eq!(practices.contains(&practice.code), !too_early);
    }
    assert!(memberships.iter().any(|m| m.end_date.is_some()));
    assert!(memberships.len() < count);
}

#[test]
fn bad_prescribing_arguments_are_errors() {
    let fake = Fake::new(0);
    assert!(fake.write_epd(2026, 13, 1, 1, Vec::new()).is_err());
    assert!(fake.write_epd(2026, 1, 0, 1, Vec::new()).is_err());
}

#[test]
fn nhs_numbers_are_valid_and_distinct() {
    let numbers: Vec<_> = Fake::new(5).nhs_numbers().take(5_000).collect();
    assert_eq!(numbers.iter().collect::<HashSet<_>>().len(), 5_000);
    for n in &numbers {
        assert_eq!(n.len(), 10);
        assert!(n.starts_with("999"));
        let digits: Vec<u32> = n.chars().map(|c| c.to_digit(10).unwrap()).collect();
        let sum: u32 = digits.iter().zip((1..=10).rev()).map(|(d, w)| d * w).sum();
        assert_eq!(sum % 11, 0, "{n}");
    }
}

#[test]
fn output_for_a_seed_does_not_change_between_releases() {
    // People keep fixtures made with a seed, so a change here is a breaking one.
    let last = |kind, count| {
        let csv = String::from_utf8(ods(42, kind, count)).unwrap();
        csv.lines().last().unwrap().to_owned()
    };
    for (kind, count, expected) in [
        (
            OrganisationKind::GpPractice,
            1,
            r#""ZZ0001","EXAMPLE FOXLEY SURGERY 1","","","100 CHURCH STREET","","","EXAMPLE FOXLEY","","ZZ99 1TJ","20060401","","ACTIVE","B","","","","01632 960140","","","","1","","","","RO76","""#,
        ),
        (
            OrganisationKind::GpPractice,
            8,
            r#""ZZ0008","EXAMPLE BRIARWOOD SURGERY 8","","","125 STATION ROAD","","","EXAMPLE BRIARWOOD","","ZZ99 2MM","20020401","20250331","INACTIVE","B","","","","01632 960875","","","","1","","","","RO76","""#,
        ),
        (
            OrganisationKind::NhsTrust,
            1,
            r#""ZT001","EXAMPLE CEDARHOLM NHS TRUST 1","","","73 STATION ROAD","","","EXAMPLE CEDARHOLM","","ZZ99 4EK","20030401","","","","","","","01632 960380","","","","1","","","","","""#,
        ),
        (
            OrganisationKind::LocalHealthBoard,
            1,
            r#""ZW001","EXAMPLE BRIARWOOD LOCAL HEALTH BOARD 1","","","19 BRIDGE STREET","","","EXAMPLE BRIARWOOD","","ZZ99 5EV","19750401","","","","","","","01632 960938","","","","1","","","","","""#,
        ),
        (
            OrganisationKind::SubIcbLocation,
            1,
            r#""ZS001","EXAMPLE HOLLOWAY SUB ICB LOCATION 1","","","136 MILL LANE","","","EXAMPLE HOLLOWAY","","ZZ99 2KR","19970401","","","","","","","01632 960637","","","","1","","","","","""#,
        ),
        (
            OrganisationKind::NhsEnglandRegion,
            1,
            r#""ZR001","EXAMPLE FOXLEY COMMISSIONING REGION 1","","","125 MILL LANE","","","EXAMPLE FOXLEY","","ZZ99 3JY","19980401","","","","","","","01632 960493","","","","1","","","","","""#,
        ),
        (
            OrganisationKind::PrimaryCareNetwork,
            8,
            r#""ZP0008","EXAMPLE FOXLEY PCN 8","ZS001","EXAMPLE HOLLOWAY SUB ICB LOCATION 1","20190701","20220331","106 CHURCH STREET","","","EXAMPLE FOXLEY","","ZZ99 0BH""#,
        ),
    ] {
        assert_eq!(last(kind, count), expected);
    }
    let mut memberships = Vec::new();
    Fake::new(42)
        .write_network_memberships(1, &mut memberships)
        .unwrap();
    assert_eq!(
        String::from_utf8(memberships).unwrap(),
        "\"ZZ0001\",\"EXAMPLE FOXLEY SURGERY 1\",\"ZS001\",\"EXAMPLE HOLLOWAY SUB ICB LOCATION 1\",\"ZP0001\",\"EXAMPLE FOXLEY PCN 1\",\"ZS001\",\"EXAMPLE HOLLOWAY SUB ICB LOCATION 1\",\"20190701\",\"\",\"TRUE\"\n"
    );
    let numbers: Vec<_> = Fake::new(42).nhs_numbers().take(5).collect();
    assert_eq!(
        numbers,
        [
            "9998204771",
            "9994324306",
            "9990443831",
            "9996563367",
            "9992682892"
        ]
    );
    let epd = prescribing(42, 2026, 9, 5, 4);
    let rows: Vec<_> = epd.lines().skip(1).collect();
    assert_eq!(
        rows,
        [
            "2026-09,EXAMPLE ELMSTEAD SURGERY 2,ZZ0002,194 HIGH STREET,EXAMPLE ELMSTEAD,ZZ99 4WP,ZZ0000003,Mockicillin,ZZ0000003AAAAAA,Mockicillin 250mg capsules,7,20,140,140,12.60,11.71,N,999000003",
            "2026-09,EXAMPLE ELMSTEAD SURGERY 2,ZZ0002,194 HIGH STREET,EXAMPLE ELMSTEAD,ZZ99 4WP,ZZ0000004,Samplastatin,ZZ0000004AAAAAA,Samplastatin 20mg tablets,14,13,182,182,9.10,8.46,N,999000004",
            "2026-09,EXAMPLE BRIARWOOD SURGERY 5,ZZ0005,13 BRIDGE STREET,EXAMPLE BRIARWOOD,ZZ99 4PF,ZZ0000003,Mockicillin,ZZ0000003AAAAAA,Mockicillin 250mg capsules,56,14,784,784,70.56,65.62,N,999000003",
            "2026-09,EXAMPLE ASHFIELD SURGERY 3,ZZ0003,55 HIGH STREET,EXAMPLE ASHFIELD,ZZ99 3OF,ZZ0000001,Examplamol,ZZ0000001AAAAAA,Examplamol 500mg tablets,14,10,140,140,4.20,3.90,N,999000001",
        ]
    );
}

fn prescribing(seed: u64, year: u16, month: u8, practices: usize, rows: usize) -> String {
    let mut out = Vec::new();
    Fake::new(seed)
        .write_epd(year, month, practices, rows, &mut out)
        .unwrap();
    String::from_utf8(out).unwrap()
}

#[test]
fn seeds_and_months_do_not_repeat_each_others_rows() {
    // The seeds differ by exactly the difference between the two months.
    let (august, september) = (202608_u64, 202609_u64);
    let without_month = |epd: String| -> Vec<String> {
        epd.lines()
            .skip(1)
            // From the product onward: practices differ by seed anyway.
            .map(|row| row.splitn(7, ',').last().unwrap().to_owned())
            .collect()
    };
    let a = without_month(prescribing(1, 2026, 8, 5, 50));
    let b = without_month(prescribing(1 ^ august ^ september, 2026, 9, 5, 50));
    assert_ne!(a, b);
    let c = without_month(prescribing(1, 2026, 9, 5, 50));
    assert_ne!(a, c);
}

#[test]
fn prescribing_rows_come_from_practices_open_in_the_month() {
    let gp = OrganisationKind::GpPractice;
    let practices = read_standard(ods(3, gp, 64).as_slice(), gp).unwrap();
    for (year, month) in [(1985, 3), (1985, 4), (2020, 3), (2020, 4), (2026, 9)] {
        let first = nhs_core::Date::new(year, month as i8, 1).unwrap();
        let open: HashSet<_> = practices
            .iter()
            .filter(|p| p.is_open_on(first) || p.is_open_on(first.last_of_month()))
            .map(|p| p.code.as_str().to_owned())
            .collect();
        let epd = prescribing(3, year as u16, month, 64, 4_000);
        let used: HashSet<_> = epd
            .lines()
            .skip(1)
            .map(|row| row.split(',').nth(2).unwrap().to_owned())
            .collect();
        // With this many rows, every open practice is used at least once.
        assert_eq!(used, open, "{year}-{month}");
    }
}

#[test]
fn prescribing_needs_a_practice_that_was_open() {
    let fake = Fake::new(1);
    for (year, month, practices) in [(1975, 3, 1_000), (2026, 9, 0), (10_000, 1, 5)] {
        let mut out = Vec::new();
        let error = fake
            .write_epd(year, month, practices, 1, &mut out)
            .unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
        assert!(out.is_empty(), "{year}-{month}");
    }
    // The last year that nhs-epd can read.
    let last = prescribing(1, 9999, 12, 5, 2);
    assert!(last.lines().skip(1).all(|row| row.starts_with("9999-12,")));
    assert_eq!(last.lines().count(), 3);
    // With no rows to write, there is only a header.
    assert_eq!(prescribing(1, 2026, 9, 0, 0).lines().count(), 1);
}

#[test]
fn the_nhs_number_count_is_exact() {
    let numbers: Vec<_> = Fake::new(0).nhs_numbers().collect();
    assert_eq!(numbers.len(), Fake::NHS_NUMBER_COUNT);
    assert_eq!(
        numbers.iter().collect::<HashSet<_>>().len(),
        Fake::NHS_NUMBER_COUNT
    );
}

#[test]
fn organisation_counts_must_fit_in_ten_characters() {
    let fake = Fake::new(1);
    let mut out = Vec::new();
    let max = Fake::MAX_ORGANISATIONS;
    assert_eq!(max, 99_999_999);
    fake.write_epd(2026, 9, max, 1, &mut out).unwrap();
    let row = nhs_epd::Reader::new(out.as_slice())
        .unwrap()
        .next()
        .unwrap()
        .unwrap();
    assert!(row.practice_ods_code().is_some());
    out.clear();
    for error in [
        fake.write_epd(2026, 9, max + 1, 1, &mut out),
        fake.write_ods(OrganisationKind::GpPractice, max + 1, &mut out),
        fake.write_network_memberships(max + 1, &mut out),
    ] {
        assert_eq!(error.unwrap_err().kind(), std::io::ErrorKind::InvalidInput);
    }
    assert!(out.is_empty());
}

#[test]
fn welsh_prescribing_files_join_to_boards_practices_and_substances() {
    use OrganisationKind::*;
    let fake = Fake::new(7);
    let practices = 40;

    let mut boards = Directory::new();
    boards.extend(
        read_standard(
            ods(7, LocalHealthBoard, practices).as_slice(),
            LocalHealthBoard,
        )
        .unwrap(),
    );
    let mut gps = Directory::new();
    gps.extend(read_standard(ods(7, GpPractice, practices).as_slice(), GpPractice).unwrap());

    let mut wpd = Vec::new();
    fake.write_wpd(2026, 9, practices, 50, &mut wpd).unwrap();
    let rows: Vec<_> = nhs_wpd::Reader::new(wpd.as_slice())
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(rows.len(), 50);

    let mut chem_csv = Vec::new();
    fake.write_wpd_chemical_substances(&mut chem_csv).unwrap();
    let chemicals: std::collections::HashMap<_, _> =
        nhs_wpd::read_chemical_substances(chem_csv.as_slice())
            .unwrap()
            .into_iter()
            .map(|c| (c.code, c.name))
            .collect();

    let mut addr_csv = Vec::new();
    fake.write_wpd_addresses(2026, 9, practices, &mut addr_csv)
        .unwrap();
    let addresses: std::collections::HashMap<_, _> =
        nhs_wpd::read_practice_addresses(addr_csv.as_slice())
            .unwrap()
            .into_iter()
            .map(|a| (a.practice_code.clone(), a))
            .collect();
    assert_eq!(addresses.len(), practices);

    // The header rows NWSSP publishes, as in its archive for October 2026.
    let header = |csv: &[u8]| {
        let text = std::str::from_utf8(csv).unwrap();
        text.lines().next().unwrap().to_owned()
    };
    assert_eq!(header(&chem_csv), "BNFChemical, Chemical");
    assert_eq!(
        header(&addr_csv),
        "Period,PsuPracticeCode,PracticeId,Locality,Street,Area,Posttown,County,Postcode,ClusterID"
    );

    for row in &rows {
        let hb = boards.get(&row.health_board_ods_code().unwrap()).unwrap();
        assert!(hb.is_open());
        assert_eq!(hb.kind, LocalHealthBoard);
        let practice = gps.get(&row.practice_ods_code().unwrap()).unwrap();
        assert_eq!(addresses[&row.practice_code].street, practice.name);
        assert_eq!(row.locality.len(), 3, "{}", row.locality);
        assert!(chemicals.contains_key(row.chemical_substance_code()));
        assert!(row.actual_cost <= row.nic);
    }

    // Invalid address arguments fail without writing.
    let mut bad = Vec::new();
    for err in [
        fake.write_wpd_addresses(2026, 0, 5, &mut bad),
        fake.write_wpd_addresses(10_000, 9, 5, &mut bad),
        fake.write_wpd_addresses(2026, 9, Fake::MAX_ORGANISATIONS + 1, &mut bad),
    ] {
        assert_eq!(err.unwrap_err().kind(), std::io::ErrorKind::InvalidInput);
    }
    assert!(bad.is_empty());

    // Dispensaries read back with ACTIVE/INACTIVE status.
    let disp_csv = ods(7, Dispensary, 16);
    let dispensaries = nhs_ods::read_dispensaries(disp_csv.as_slice()).unwrap();
    assert_eq!(dispensaries.len(), 16);
    assert_eq!(dispensaries[0].code.as_str(), "ZD0001");
    assert_eq!(dispensaries[0].status, Some(nhs_ods::Status::Active));
    assert_eq!(dispensaries[7].status, Some(nhs_ods::Status::Closed));
}

#[test]
fn wales_data_dictionary_reference_code_lists_are_deterministic_and_join_to_boards() {
    let fake = Fake::new(11);
    let boards: Directory = read_standard(
        ods(11, OrganisationKind::LocalHealthBoard, 20).as_slice(),
        OrganisationKind::LocalHealthBoard,
    )
    .unwrap()
    .into_iter()
    .collect();

    let mut orgs = Vec::new();
    fake.write_wales_dd_organisations(45, &mut orgs).unwrap();
    let orgs_text = String::from_utf8(orgs).unwrap();
    let org_lines: Vec<_> = orgs_text.lines().collect();
    assert_eq!(org_lines.len(), 46);
    assert!(org_lines[0].starts_with("Code,Name,OrganisationType,NationalGrouping"));
    assert!(
        org_lines
            .iter()
            .any(|l| l.contains(",Local Health Board,W00,"))
    );
    assert!(org_lines.iter().any(|l| l.contains(",NHS Trust,W00,")));
    assert!(
        org_lines
            .iter()
            .any(|l| l.contains(",Special Health Authority,W00,"))
    );
    assert!(org_lines.iter().any(|l| l.contains(",INACTIVE,")));
    let first_lhb_code = org_lines[1].split(',').next().unwrap();
    assert!(boards.lookup(first_lhb_code).is_open());

    let mut specs = Vec::new();
    fake.write_wales_dd_specialties(16, &mut specs).unwrap();
    let specs_text = String::from_utf8(specs).unwrap();
    assert_eq!(specs_text.lines().count(), 17);
    assert!(specs_text.contains(",Main Specialty,"));
    assert!(specs_text.contains(",Treatment Function,"));
    assert!(specs_text.contains(",INACTIVE,"));

    let mut admin = Vec::new();
    fake.write_wales_dd_administrative_categories(&mut admin)
        .unwrap();
    // The whole list, as published by the NHS Wales Data Dictionary.
    assert_eq!(
        String::from_utf8(admin).unwrap(),
        "Code,Description,Status,EffectiveFrom,EffectiveTo\n\
         01,NHS Patient,ACTIVE,1999-04-01,\n\
         02,Private Patient,ACTIVE,1999-04-01,\n\
         03,Amenity Patient,ACTIVE,1999-04-01,\n\
         04,Category II patient (for diagnostic requests only),ACTIVE,1999-04-01,\n"
    );

    let mut ethnic = Vec::new();
    fake.write_wales_dd_ethnic_groups(&mut ethnic).unwrap();
    let ethnic_text = String::from_utf8(ethnic).unwrap();
    let codes: Vec<&str> = ethnic_text.lines().skip(1).map(|l| &l[1..3]).collect();
    assert_eq!(
        codes,
        [
            "AZ", "BZ", "DZ", "EZ", "FZ", "GZ", "HZ", "JZ", "KZ", "RZ", "LZ", "MZ", "NZ", "PZ",
            "TZ", "SZ", "ZZ"
        ]
    );
    assert!(
        ethnic_text
            .contains("\"BZ\",\"White\",\"Gypsy or Irish Traveller\",\"ACTIVE\",\"2017-04-01\"")
    );
    assert!(
        ethnic_text
            .contains("\"RZ\",\"Asian or Asian British\",\"Chinese\",\"ACTIVE\",\"2002-04-01\"")
    );

    let mut geos = Vec::new();
    fake.write_wales_dd_health_geographies(50, &mut geos)
        .unwrap();
    let geos_text = String::from_utf8(geos).unwrap();
    let geo_lines: Vec<_> = geos_text.lines().collect();
    assert_eq!(geo_lines.len(), 51);
    for row in geo_lines.iter().skip(1) {
        let cols: Vec<_> = row.split(',').collect();
        assert_eq!(cols.len(), 8);
        assert!(cols[0].starts_with("ZC"));
        assert!(boards.lookup(cols[2]).is_open(), "{row}");
    }

    // Seed determinism and count validation.
    let mut again = Vec::new();
    Fake::new(11)
        .write_wales_dd_specialties(16, &mut again)
        .unwrap();
    assert_eq!(String::from_utf8(again).unwrap(), specs_text);

    let mut bad = Vec::new();
    for err in [
        fake.write_wales_dd_organisations(Fake::MAX_ORGANISATIONS + 1, &mut bad),
        fake.write_wales_dd_specialties(Fake::MAX_ORGANISATIONS + 1, &mut bad),
        fake.write_wales_dd_health_geographies(Fake::MAX_ORGANISATIONS + 1, &mut bad),
    ] {
        assert_eq!(err.unwrap_err().kind(), std::io::ErrorKind::InvalidInput);
    }
    assert!(bad.is_empty());
}

#[test]
fn welsh_prescribing_names_only_boards_open_in_the_month() {
    for seed in 0..5 {
        let fake = Fake::new(seed);
        let mut boards = Vec::new();
        fake.write_ods(OrganisationKind::LocalHealthBoard, 40, &mut boards)
            .unwrap();
        let boards: Directory =
            read_standard(boards.as_slice(), OrganisationKind::LocalHealthBoard)
                .unwrap()
                .into_iter()
                .collect();
        // Long before most fake organisations of other kinds had opened.
        let mut wpd = Vec::new();
        fake.write_wpd(1985, 1, 40, 200, &mut wpd).unwrap();
        let on = nhs_ods::Date::constant(1985, 1, 31);
        for line in String::from_utf8(wpd).unwrap().lines().skip(1) {
            let code = line.split(',').next().unwrap();
            assert!(
                matches!(boards.lookup_on(code, on), Lookup::Open(_)),
                "seed {seed}: {line}"
            );
        }
    }
}
