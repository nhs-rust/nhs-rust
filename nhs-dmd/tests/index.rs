use nhs_dmd::bnf::{BnfFile, BnfVmp, BnfVmps};
use nhs_dmd::gtin::Gtin;
use nhs_dmd::history::{HistoryEntry, HistoryFile};
use nhs_dmd::*;

fn fixture_release() -> Release {
    Release::from_dir(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/release"
    ))
    .unwrap()
}

#[test]
fn typed_and_concept_lookups_cover_all_kinds_and_hierarchy() {
    let release = fixture_release();
    let index = release.index();

    assert_eq!(index.vtm(VtmId(100000001)).unwrap().name, "Examplamol");
    assert_eq!(index.vtm(VtmId(999999999)), None);
    assert_eq!(
        index.vmp(VmpId(200000001)).unwrap().name,
        "Examplamol 500mg tablets"
    );
    assert_eq!(index.vmp(VmpId(999999999)), None);
    assert_eq!(
        index.amp(AmpId(400000001)).unwrap().name,
        "Examplamol 500mg tablets"
    );
    assert_eq!(index.amp(AmpId(999999999)), None);
    assert_eq!(
        index.vmpp(VmppId(600000001)).unwrap().name,
        "Examplamol 500mg tablets 32 tablet"
    );
    assert_eq!(index.vmpp(VmppId(999999999)), None);
    assert_eq!(
        index.ampp(AmppId(700000001)).unwrap().name,
        "Examplamol 500mg tablets (Example Pharma Ltd) 32 tablet"
    );
    assert_eq!(index.ampp(AmppId(999999999)), None);
    assert_eq!(
        index.ingredient(IngredientId(300000001)).unwrap().name,
        "Examplamol"
    );
    assert_eq!(index.ingredient(IngredientId(999999999)), None);

    let cases = [
        (100000001, "VTM", "Examplamol", false),
        (100000002, "VTM", "Old moiety", true),
        (200000001, "VMP", "Examplamol 500mg tablets", false),
        (400000001, "AMP", "Examplamol 500mg tablets", false),
        (
            600000001,
            "VMPP",
            "Examplamol 500mg tablets 32 tablet",
            false,
        ),
        (
            700000001,
            "AMPP",
            "Examplamol 500mg tablets (Example Pharma Ltd) 32 tablet",
            false,
        ),
        (300000001, "Ingredient", "Examplamol", false),
    ];
    for (id, kind_name, name, invalid) in cases {
        let concept = index.concept(id).unwrap();
        assert_eq!(concept.id(), id);
        assert_eq!(concept.kind_name(), kind_name);
        assert_eq!(concept.name(), name);
        assert_eq!(concept.is_invalid(), invalid);
    }
    assert_eq!(index.concept(999999999), None);

    // Hierarchy traversal through VMP to VTM.
    let expected_vmp = index.vmp(VmpId(200000001)).unwrap();
    let expected_vtm = index.vtm(VtmId(100000001)).unwrap();
    for id in [200000001, 400000001, 600000001, 700000001] {
        let c = index.concept(id).unwrap();
        assert_eq!(c.vmp(&index), Some(expected_vmp));
        assert_eq!(c.vtm(&index), Some(expected_vtm));
    }
    assert_eq!(index.concept(100000001).unwrap().vmp(&index), None);
    assert_eq!(
        index.concept(100000001).unwrap().vtm(&index),
        Some(expected_vtm)
    );
    assert_eq!(index.concept(300000001).unwrap().vmp(&index), None);
    assert_eq!(index.concept(300000001).unwrap().vtm(&index), None);

    // Invalid flag branches for VMP, AMP, VMPP, AMPP, Ingredient, plus VMP without VTM.
    let mut custom = release.clone();
    custom.vmp.vmps.items[0].invalid = true;
    custom.vmp.vmps.items[0].vtm_id = None;
    custom.amp.amps.items[0].invalid = true;
    custom.vmpp.vmpps.items[0].invalid = true;
    custom.ampp.ampps.items[0].invalid = true;
    custom.ingredient.items[0].invalid = true;
    let custom_idx = custom.index();
    for id in [200000001, 400000001, 600000001, 700000001, 300000001] {
        assert!(custom_idx.concept(id).unwrap().is_invalid());
    }
    assert_eq!(
        custom_idx.concept(700000001).unwrap().vtm(&custom_idx),
        None
    );
}

#[test]
fn resolves_historic_identifiers_via_prev_fields_and_history_file() {
    let mut release = fixture_release();
    release.vmp.vmps.items[0].id_previous = Some(VmpId(200000000));
    release.ingredient.items[0].id_previous = Some(IngredientId(300000000));

    let history = release.history.get_or_insert_with(HistoryFile::default);
    history.vtms.items.push(HistoryEntry {
        id_current: 100000001,
        id_previous: 100000099,
        start_date: jiff::civil::date(2019, 1, 1),
        end_date: Some(jiff::civil::date(2020, 1, 1)),
    });
    history.vmps.items.push(HistoryEntry {
        id_current: 200000001,
        id_previous: 200000099,
        start_date: jiff::civil::date(2020, 1, 1),
        end_date: Some(jiff::civil::date(2021, 2, 3)),
    });
    history.ingredients.items.push(HistoryEntry {
        id_current: 300000001,
        id_previous: 300000099,
        start_date: jiff::civil::date(2018, 1, 1),
        end_date: None,
    });

    let index = release.index();
    for vtm_id in [100000001, 100000000, 100000099] {
        assert_eq!(index.resolve_vtm(VtmId(vtm_id)).unwrap().id.0, 100000001);
        assert_eq!(index.resolve_concept(vtm_id).unwrap().id(), 100000001);
    }
    for vmp_id in [200000001, 200000000, 200000099] {
        assert_eq!(index.resolve_vmp(VmpId(vmp_id)).unwrap().id.0, 200000001);
        assert_eq!(index.resolve_concept(vmp_id).unwrap().id(), 200000001);
    }
    for ing_id in [300000001, 300000000, 300000099] {
        assert_eq!(
            index.resolve_ingredient(IngredientId(ing_id)).unwrap().id.0,
            300000001
        );
        assert_eq!(index.resolve_concept(ing_id).unwrap().id(), 300000001);
    }
    assert_eq!(index.resolve_vtm(VtmId(999999999)), None);
    assert_eq!(index.resolve_vmp(VmpId(999999999)), None);
    assert_eq!(index.resolve_ingredient(IngredientId(999999999)), None);
    assert_eq!(index.resolve_concept(999999999), None);
}

#[test]
fn date_bounds_on_gtin_and_history_entries_are_inclusive() {
    let gtin = Gtin {
        gtin: "5000000000001".to_owned(),
        start_date: jiff::civil::date(2020, 1, 1),
        end_date: Some(jiff::civil::date(2021, 1, 1)),
    };
    assert!(!gtin.is_valid_on(jiff::civil::date(2019, 12, 31)));
    assert!(gtin.is_valid_on(jiff::civil::date(2020, 1, 1)));
    assert!(gtin.is_valid_on(jiff::civil::date(2021, 1, 1)));
    assert!(!gtin.is_valid_on(jiff::civil::date(2021, 1, 2)));

    let open_gtin = Gtin {
        end_date: None,
        ..gtin
    };
    assert!(!open_gtin.is_valid_on(jiff::civil::date(2019, 12, 31)));
    assert!(open_gtin.is_valid_on(jiff::civil::date(2099, 1, 1)));

    let hist = HistoryEntry {
        id_current: 2,
        id_previous: 1,
        start_date: jiff::civil::date(2010, 1, 1),
        end_date: Some(jiff::civil::date(2011, 1, 1)),
    };
    assert!(!hist.is_valid_on(jiff::civil::date(2009, 12, 31)));
    assert!(hist.is_valid_on(jiff::civil::date(2010, 1, 1)));
    assert!(hist.is_valid_on(jiff::civil::date(2011, 1, 1)));
    assert!(!hist.is_valid_on(jiff::civil::date(2011, 1, 2)));

    let open_hist = HistoryEntry {
        end_date: None,
        ..hist
    };
    assert!(!open_hist.is_valid_on(jiff::civil::date(2009, 12, 31)));
    assert!(open_hist.is_valid_on(jiff::civil::date(2099, 1, 1)));
}

#[test]
fn gtin_and_bnf_lookups_work_with_optional_supplementary_files() {
    let mut release = fixture_release();
    // Duplicate same GTIN on the same AMPP to ensure ampps_by_gtin deduplicates by AMPP ID.
    release.gtin.as_mut().unwrap().ampps.items[0]
        .gtins
        .push(Gtin {
            gtin: "05000000000018".to_owned(),
            start_date: jiff::civil::date(2022, 1, 1),
            end_date: None,
        });
    // Also check empty/whitespace BNF codes are skipped in vmps_by_bnf.
    let mut blank_bnf_vmp = release.vmp.vmps.items[0].clone();
    blank_bnf_vmp.id = VmpId(200000002);
    release.vmp.vmps.items.push(blank_bnf_vmp);
    release.bnf.as_mut().unwrap().vmps.items.push(BnfVmp {
        vmp_id: VmpId(200000002),
        bnf: Some("   ".to_owned()),
        atc: None,
        ddd: None,
        ddd_uom: None,
    });

    let index = release.index();
    assert_eq!(index.ampps_by_gtin("5000000000001").len(), 1);
    assert_eq!(index.ampps_by_gtin(" 05000000000018 ").len(), 1);
    assert!(index.ampps_by_gtin("9999999999999").is_empty());

    assert_eq!(
        index
            .ampps_by_gtin_on("5000000000001", jiff::civil::date(2021, 1, 1))
            .len(),
        1
    );
    assert!(
        index
            .ampps_by_gtin_on("5000000000001", jiff::civil::date(2021, 1, 2))
            .is_empty()
    );
    assert!(
        index
            .ampps_by_gtin_on("05000000000018", jiff::civil::date(2020, 12, 31))
            .is_empty()
    );
    assert_eq!(
        index
            .ampps_by_gtin_on("05000000000018", jiff::civil::date(2025, 1, 1))
            .len(),
        1
    );

    assert_eq!(
        index.bnf_for_vmp(VmpId(200000001)).unwrap().atc.as_deref(),
        Some("N02BE01")
    );
    assert_eq!(index.bnf_for_vmp(VmpId(999999999)), None);
    let vmps = index.vmps_by_bnf(" 04070100 ");
    assert_eq!(vmps.len(), 1);
    assert_eq!(vmps[0].id, VmpId(200000001));
    assert!(index.vmps_by_bnf("99999999").is_empty());
    assert!(index.vmps_by_bnf("").is_empty());

    // When optional gtin and bnf files are absent.
    release.gtin = None;
    release.bnf = Some(BnfFile {
        vmps: BnfVmps::default(),
        amps: Default::default(),
    });
    let sparse = release.index();
    assert!(sparse.ampps_by_gtin("5000000000001").is_empty());
    assert_eq!(sparse.bnf_for_vmp(VmpId(200000001)), None);
    assert!(sparse.vmps_by_bnf("04070100").is_empty());
}

#[test]
fn gtins_match_with_or_without_the_leading_zero() {
    let release = fixture_release();
    let index = release.index();
    // Stored with 13 digits, and with 14.
    for gtin in [
        "5000000000001",
        "05000000000001",
        "5000000000018",
        "05000000000018",
    ] {
        assert_eq!(index.ampps_by_gtin(gtin).len(), 1, "{gtin}");
    }
    for gtin in ["50000000000010", "500000000001", "", "0"] {
        assert!(index.ampps_by_gtin(gtin).is_empty(), "{gtin}");
    }
    let date = jiff::civil::date(2020, 6, 1);
    assert_eq!(index.ampps_by_gtin_on("05000000000001", date).len(), 1);
}

#[test]
fn chains_of_historic_identifiers_are_followed() {
    let mut release = fixture_release();
    let entry = |id_previous, id_current| HistoryEntry {
        id_current,
        id_previous,
        start_date: jiff::civil::date(2010, 1, 1),
        end_date: None,
    };
    let history = release.history.get_or_insert_with(HistoryFile::default);
    history.vtms.items = vec![
        // 1 -> 2 -> 3 -> 100000001, in an order that needs several passes.
        entry(1, 2),
        entry(2, 3),
        entry(3, 100000001),
        // Joins the chain through the VTM file's own VTMIDPREV.
        entry(4, 100000000),
        // A loop, and an identifier that no longer exists.
        entry(5, 6),
        entry(6, 5),
        entry(7, 7),
        entry(8, 999),
    ];
    history.vmps.items = vec![entry(11, 12), entry(12, 200000001)];
    history.ingredients.items = vec![entry(21, 22), entry(22, 300000001)];

    let index = release.index();
    for id in 1..=4 {
        assert_eq!(index.resolve_vtm(VtmId(id)).unwrap().id, VtmId(100000001));
        assert_eq!(index.resolve_concept(id).unwrap().id(), 100000001);
    }
    for id in 5..=8 {
        assert_eq!(index.resolve_vtm(VtmId(id)), None, "{id}");
    }
    assert_eq!(index.resolve_vmp(VmpId(11)).unwrap().id, VmpId(200000001));
    let ingredient = index.resolve_ingredient(IngredientId(21)).unwrap();
    assert_eq!(ingredient.id, IngredientId(300000001));
}

#[test]
fn gtins_of_unknown_packs_are_left_out() {
    let mut release = fixture_release();
    let ampps = &mut release.gtin.as_mut().unwrap().ampps.items;
    let mut unknown = ampps[0].clone();
    unknown.ampp_id = AmppId(1);
    unknown.gtins[0].gtin = "00000000000123".to_owned();
    ampps.push(unknown);
    assert!(release.index().ampps_by_gtin("00000000000123").is_empty());
}

#[test]
fn branching_history_resolves_in_either_order() {
    let mut release = fixture_release();
    let mut entries: Vec<_> = [(1, 3), (2, 3), (3, 4), (4, 100000001), (4, 100000001)]
        .into_iter()
        .map(|(id_previous, id_current)| HistoryEntry {
            id_current,
            id_previous,
            start_date: jiff::civil::date(2026, 1, 1),
            end_date: None,
        })
        .collect();
    for _ in 0..2 {
        release
            .history
            .as_mut()
            .unwrap()
            .vtms
            .items
            .clone_from(&entries);
        let index = release.index();
        for id in 1..=4 {
            assert_eq!(index.resolve_vtm(VtmId(id)).unwrap().id, VtmId(100000001));
        }
        entries.reverse();
    }
}
