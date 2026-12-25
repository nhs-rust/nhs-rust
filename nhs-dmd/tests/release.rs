use nhs_dmd::*;

fn release() -> Release {
    Release::from_dir(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/release"
    ))
    .unwrap()
}

#[test]
fn vtm() {
    let r = release();
    assert_eq!(r.vtm.items.len(), 2);
    let v = &r.vtm.items[0];
    assert_eq!(v.id, VtmId(100000001));
    assert_eq!(v.name, "Examplamol");
    assert!(!v.invalid);
    assert_eq!(v.id_previous, Some(VtmId(100000000)));
    assert_eq!(v.id_date, Some(jiff::civil::date(2020, 1, 1)));
    assert!(r.vtm.items[1].invalid);
    assert_eq!(r.vtm.items[1].abbreviated_name.as_deref(), Some("Old"));
}

#[test]
fn vmp() {
    let r = release();
    let v = &r.vmp.vmps.items[0];
    assert_eq!(v.vtm_id, Some(VtmId(100000001)));
    assert_eq!(v.basis_code, Code::from("0001"));
    assert!(v.sugar_free);
    assert!(!v.gluten_free);
    assert_eq!(v.unit_dose_form_size, Some("1.000".parse().unwrap()));
    let i = &r.vmp.ingredients.items[0];
    assert_eq!(i.ingredient_id, IngredientId(300000001));
    assert_eq!(i.strength_numerator_value, Some("500".parse().unwrap()));
    assert_eq!(i.strength_denominator_value, None);
    assert_eq!(
        r.vmp.ontology_forms.items[0].form_route_code,
        Code::from("0022")
    );
    assert_eq!(r.vmp.drug_forms.items[0].form_id, FormId(385055001));
    assert_eq!(r.vmp.drug_routes.items[0].route_id, RouteId(26643006));
    assert_eq!(
        r.vmp.control_drug_info.items[0].category_code,
        Code::from("0000")
    );
}

#[test]
fn amp_with_empty_collections() {
    let r = release();
    let a = &r.amp.amps.items[0];
    assert_eq!(a.vmp_id, VmpId(200000001));
    assert_eq!(a.supplier_id, SupplierId(500000001));
    assert!(a.ema_additional_monitoring);
    assert!(!a.parallel_import);
    assert!(r.amp.ingredients.items.is_empty());
    assert!(r.amp.appliance_info.items.is_empty());
    assert_eq!(r.amp.licensed_routes.items.len(), 1);
}

#[test]
fn vmpp_and_ampp() {
    let r = release();
    let v = &r.vmpp.vmpps.items[0];
    assert_eq!(v.quantity_value, Some("32".parse().unwrap()));
    assert_eq!(r.vmpp.drug_tariff_info.items[0].price, Some(87));
    assert_eq!(r.vmpp.combination_content.items[0].child, VmppId(600000002));
    let a = &r.ampp.ampps.items[0];
    assert_eq!(a.amp_id, AmpId(400000001));
    assert_eq!(a.vmpp_id, VmppId(600000001));
    assert_eq!(a.discontinued_date, Some(jiff::civil::date(2026, 6, 30)));
    let p = &r.ampp.prescribing_info.items[0];
    assert!(p.nurse_formulary && p.dental_formulary && !p.hospital);
    assert_eq!(r.ampp.price_info.items[0].price, Some(120));
    let re = &r.ampp.reimbursement_info.items[0];
    assert!(re.calendar_pack && !re.broken_bulk);
    assert_eq!(re.discount_not_deducted_code, Some(Code::from("0001")));
}

#[test]
fn ingredient_and_lookup() {
    let r = release();
    assert_eq!(r.ingredient.items[0].name, "Examplamol");
    assert_eq!(
        r.lookup.unit_of_measure.description("428673006"),
        Some("tablet")
    );
    assert!(r.lookup.supplier.items[0].invalid);
    assert!(r.lookup.flavour.items.is_empty());
}

#[test]
fn gtin() {
    let g = release().gtin.unwrap();
    let a = &g.ampps.items[0];
    assert_eq!(a.ampp_id, AmppId(700000001));
    assert_eq!(a.gtins.len(), 2);
    assert_eq!(a.gtins[1].gtin, "05000000000018");
    assert_eq!(a.gtins[1].end_date, None);
}

#[test]
fn supplementary() {
    let r = release();
    let h = r.history.unwrap();
    assert_eq!(h.vtms.items[0].id_current, 100000001);
    assert!(h.vmps.items.is_empty());
    assert_eq!(h.units_of_measure.items.len(), 2);
    assert!(h.routes.items.is_empty());
    let b = r.bnf.unwrap();
    assert_eq!(b.vmps.items[0].atc.as_deref(), Some("N02BE01"));
    assert_eq!(
        r.vtm_ingredient.unwrap().items[0].ingredient_id,
        IngredientId(300000001)
    );
    let tf = r.trade_family.unwrap();
    assert_eq!(
        tf.trade_families.items[0].group_id,
        Some(TradeFamilyGroupId(900000001))
    );
    assert_eq!(tf.amps.items[0].amp_id, AmpId(400000001));
}

#[test]
fn missing_required_file() {
    let dir = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/release/supplementary"
    );
    assert!(matches!(
        Release::from_dir(dir),
        Err(Error::MissingFile(FileKind::Vtm))
    ));
}

#[test]
fn detection_skips_comments_and_processing_instructions() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("file.xml");
    std::fs::write(&path, "<!-- no root -->").unwrap();
    assert_eq!(FileKind::detect(&path).unwrap(), None);
    for comment in ["<LOOKUP/>".to_owned(), "x".repeat(5000)] {
        let xml = format!("<?xml version=\"1.0\"?>\n<!--{comment}--><?test attr?><HISTORY/>");
        std::fs::write(&path, xml).unwrap();
        assert_eq!(FileKind::detect(&path).unwrap(), Some(FileKind::History));
    }
    std::fs::write(&path, "<UNKNOWN><LOOKUP/></UNKNOWN>").unwrap();
    assert_eq!(FileKind::detect(&path).unwrap(), None);
}

#[test]
fn duplicate_roots_in_nested_directories_are_ambiguous() {
    let dir = tempfile::tempdir().unwrap();
    let nested = dir.path().join("nested");
    std::fs::create_dir(&nested).unwrap();
    let first = dir.path().join("first.xml");
    let second = nested.join("second.XML");
    for path in [&first, &second] {
        std::fs::write(path, "<VIRTUAL_THERAPEUTIC_MOIETIES/>").unwrap();
    }
    let Err(Error::AmbiguousFile(FileKind::Vtm, paths)) = Release::from_dir(dir.path()) else {
        panic!("expected duplicate VTM files");
    };
    assert_eq!(paths.len(), 2);
    assert!(paths.contains(&first) && paths.contains(&second));
}

#[test]
fn identifiers_round_trip_and_lookup_codes_keep_leading_zeros() {
    let id = VmpId::from(u64::MAX);
    assert_eq!(format!(" {id} ").parse::<VmpId>().unwrap(), id);
    for invalid in ["", "-1", "1.2", "18446744073709551616"] {
        assert!(invalid.parse::<VmpId>().is_err());
    }
    assert_eq!(Code::from("0001").to_string(), "0001");
}

#[test]
fn invalid_xml_values_fail_for_both_readers() {
    for field in [
        "<VTMID>bad</VTMID>",
        "<VTMID>1</VTMID><VTMIDDT>2025-02-29</VTMIDDT>",
    ] {
        let xml = format!(
            "<VIRTUAL_THERAPEUTIC_MOIETIES><VTM>{field}<NM>X</NM></VTM></VIRTUAL_THERAPEUTIC_MOIETIES>"
        );
        assert!(matches!(from_str::<vtm::VtmFile>(&xml), Err(Error::Xml(_))));
        assert!(matches!(
            from_reader::<vtm::VtmFile, _>(xml.as_bytes()),
            Err(Error::Xml(_))
        ));
    }
}

#[test]
fn required_files_alone_form_a_release() {
    let dir = tempfile::tempdir().unwrap();
    for entry in std::fs::read_dir("tests/fixtures/release").unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if path.is_file() && FileKind::detect(&path).unwrap() != Some(FileKind::Gtin) {
            std::fs::copy(&path, dir.path().join(entry.file_name())).unwrap();
        }
    }
    std::fs::write(dir.path().join("other.xml"), "<UNRELATED/>").unwrap();
    std::fs::write(dir.path().join("notes.txt"), "<LOOKUP/>").unwrap();
    let release = Release::from_dir(dir.path()).unwrap();
    assert!(release.gtin.is_none());
    assert!(release.history.is_none());
    assert!(release.bnf.is_none());
    assert!(release.trade_family.is_none());
    assert!(release.vtm_ingredient.is_none());
}

#[test]
fn ignores_macos_resource_fork_xml_files() {
    let dir = tempfile::tempdir().unwrap();
    for entry in std::fs::read_dir("tests/fixtures/release").unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if path.is_file() {
            std::fs::copy(&path, dir.path().join(entry.file_name())).unwrap();
        }
    }
    let macosx = dir.path().join("__MACOSX");
    std::fs::create_dir(&macosx).unwrap();
    let junk = b"\x00\x05\x16\x07<broken\xff";
    std::fs::write(macosx.join("._f_vtm2_3011226.xml"), junk).unwrap();
    std::fs::write(macosx.join("f_vtm2_3011226.xml"), junk).unwrap();
    std::fs::write(dir.path().join("._f_lookup2_3011226.xml"), junk).unwrap();
    assert!(Release::from_dir(dir.path()).is_ok());
}

#[test]
fn exactly_one_xml_document() {
    let doc = "<VIRTUAL_THERAPEUTIC_MOIETIES><VTM><VTMID>1</VTMID><NM>X</NM></VTM></VIRTUAL_THERAPEUTIC_MOIETIES>";
    let dir = tempfile::tempdir().unwrap();
    for tail in [doc, "text", "<broken>", "<", "<OTHER/>"] {
        let xml = format!("{doc}\n{tail}");
        assert!(
            matches!(from_str::<vtm::VtmFile>(&xml), Err(Error::Xml(_))),
            "{tail}"
        );
        assert!(
            matches!(
                from_reader::<vtm::VtmFile, _>(xml.as_bytes()),
                Err(Error::Xml(_))
            ),
            "{tail}"
        );
        std::fs::write(dir.path().join("a.xml"), xml).unwrap();
        assert!(
            matches!(Release::from_dir(dir.path()), Err(Error::Xml(_))),
            "{tail}"
        );
    }
    let legal = format!("{doc}\r\n<!-- end --> <?test ok?>\n");
    assert_eq!(
        from_str::<vtm::VtmFile>(&legal).unwrap(),
        from_reader(legal.as_bytes()).unwrap()
    );
}
