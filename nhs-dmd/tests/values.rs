//! Optional and missing values, flags, and the JSON that the types write.

use nhs_dmd::*;
use serde::{Serialize, de::DeserializeOwned};

fn vtm(fields: &str) -> Result<vtm::VtmFile, Error> {
    from_str(&format!(
        "<VIRTUAL_THERAPEUTIC_MOIETIES><VTM><VTMID>1</VTMID><NM>X</NM>{fields}</VTM></VIRTUAL_THERAPEUTIC_MOIETIES>"
    ))
}

fn vmpp(fields: &str) -> Result<vmpp::VmppFile, Error> {
    from_str(&format!(
        "<VIRTUAL_MED_PRODUCT_PACK><VMPPS><VMPP><VPPID>1</VPPID><NM>X</NM><VPID>2</VPID>{fields}</VMPP></VMPPS></VIRTUAL_MED_PRODUCT_PACK>"
    ))
}

#[test]
fn empty_optional_elements_are_none() {
    let expected = vtm("").unwrap();
    for fields in [
        "<VTMIDPREV/><VTMIDDT/><ABBREVNM/>",
        "<VTMIDPREV></VTMIDPREV><VTMIDDT> </VTMIDDT><ABBREVNM>\n</ABBREVNM>",
    ] {
        assert_eq!(vtm(fields).unwrap(), expected, "{fields}");
    }
    let expected = vmpp("").unwrap();
    let empty = vmpp("<QTYVAL/><QTY_UOMCD/><COMBPACKCD/>").unwrap();
    assert_eq!(empty, expected);

    let prices = "<ACTUAL_MEDICINAL_PROD_PACKS><AMPPS><AMPP><APPID>1</APPID><NM>X</NM><VPPID>2</VPPID><APID>3</APID><LEGAL_CATCD>0001</LEGAL_CATCD></AMPP></AMPPS><REIMBURSEMENT_INFO><REIMB_INFO><APPID>1</APPID><PX_CHRGS/><DISP_FEES>2</DISP_FEES></REIMB_INFO></REIMBURSEMENT_INFO></ACTUAL_MEDICINAL_PROD_PACKS>";
    let file: ampp::AmppFile = from_str(prices).unwrap();
    let info = &file.reimbursement_info.items[0];
    assert_eq!(
        (info.prescription_charges, info.dispensing_fees),
        (None, Some(2))
    );
}

#[test]
fn optional_elements_with_bad_values_are_errors() {
    for fields in [
        "<VTMIDPREV>x</VTMIDPREV>",
        "<VTMIDPREV>-1</VTMIDPREV>",
        "<VTMIDDT>2025-02-29</VTMIDDT>",
    ] {
        assert!(matches!(vtm(fields), Err(Error::Xml(_))), "{fields}");
    }
    // Too many digits to hold exactly.
    let precise = "<QTYVAL>0.12345678901234567890123456789</QTYVAL>";
    let error = vmpp(precise).unwrap_err().to_string();
    assert!(
        error.contains("optional") && error.contains("Decimal"),
        "{error}"
    );
}

#[test]
fn flags_are_zero_one_or_empty() {
    for (text, expected) in [("1", true), (" 1 ", true), ("0", false), ("", false)] {
        let file = vtm(&format!("<INVALID>{text}</INVALID>")).unwrap();
        assert_eq!(file.items[0].invalid, expected, "{text:?}");
    }
    let error = vtm("<INVALID>2</INVALID>").unwrap_err().to_string();
    assert!(error.contains("a flag, 0 or 1"), "{error}");
}

#[test]
fn files_without_their_main_section_are_errors() {
    fn missing<T: DeserializeOwned>(xml: &str, section: &str) {
        let Err(Error::Xml(error)) = from_str::<T>(xml) else {
            panic!("{section}: expected an error");
        };
        let expected = format!("missing field `{section}`");
        assert!(error.to_string().contains(&expected), "{error}");
    }
    missing::<vtm::VtmFile>("<VIRTUAL_THERAPEUTIC_MOIETIES/>", "VTM");
    missing::<ingredient::IngredientFile>("<INGREDIENT_SUBSTANCES/>", "ING");
    missing::<vmp::VmpFile>("<VIRTUAL_MED_PRODUCTS><X/></VIRTUAL_MED_PRODUCTS>", "VMPS");
    missing::<vmp::VmpFile>(
        "<VIRTUAL_MED_PRODUCTS><VMPS><X/></VMPS></VIRTUAL_MED_PRODUCTS>",
        "VMP",
    );
    missing::<amp::AmpFile>("<ACTUAL_MEDICINAL_PRODUCTS/>", "AMPS");
    missing::<vmpp::VmppFile>("<VIRTUAL_MED_PRODUCT_PACK/>", "VMPPS");
    missing::<ampp::AmppFile>("<ACTUAL_MEDICINAL_PROD_PACKS/>", "AMPPS");
    missing::<gtin::GtinFile>("<GTIN_DETAILS/>", "AMPPS");
    missing::<lookup::LookupFile>("<LOOKUP/>", "UNIT_OF_MEASURE");
    missing::<lookup::LookupFile>("<LOOKUP><UNIT_OF_MEASURE/></LOOKUP>", "SUPPLIER");
}

#[test]
fn every_file_type_survives_a_json_round_trip() {
    #[track_caller]
    fn check<T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug>(file: &T) {
        let json = serde_json::to_string(file).unwrap();
        assert_eq!(&serde_json::from_str::<T>(&json).unwrap(), file);
    }
    let r = Release::from_dir("tests/fixtures/release").unwrap();
    check(&r.vtm);
    check(&r.vmp);
    check(&r.amp);
    check(&r.vmpp);
    check(&r.ampp);
    check(&r.ingredient);
    check(&r.lookup);
    check(&r.gtin.unwrap());
    check(&r.bnf.unwrap());
    check(&r.history.unwrap());
    check(&r.vtm_ingredient.unwrap());
    check(&r.trade_family.unwrap());
}

#[test]
fn json_numbers_that_do_not_fit_are_errors() {
    let json = r#"{"APPID":1,"PX_CHRGS":256}"#;
    let error = serde_json::from_str::<ampp::ReimbursementInfo>(json).unwrap_err();
    assert!(error.to_string().contains("256"), "{error}");
    let json = r#"{"VTMID":1,"NM":"X","ABBREVNM":2}"#;
    assert!(serde_json::from_str::<vtm::Vtm>(json).is_err());
}

#[test]
fn a_damaged_supplementary_file_is_an_error() {
    let source = std::path::Path::new("tests/fixtures/release");
    let supplementary = source.join("supplementary");
    let dir = tempfile::tempdir().unwrap();
    let files = |from: &std::path::Path| -> Vec<std::path::PathBuf> {
        std::fs::read_dir(from)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|e| e == "xml"))
            .collect()
    };
    let all: Vec<_> = files(source)
        .into_iter()
        .chain(files(&supplementary))
        .collect();
    for path in &all {
        std::fs::copy(path, dir.path().join(path.file_name().unwrap())).unwrap();
    }
    Release::from_dir(dir.path()).unwrap();
    // Every file matters, so cut each one short in turn.
    for path in &all {
        let copy = dir.path().join(path.file_name().unwrap());
        let whole = std::fs::read_to_string(path).unwrap();
        let end = whole.rfind("</").unwrap();
        std::fs::write(&copy, &whole[..end]).unwrap();
        let result = Release::from_dir(dir.path());
        assert!(matches!(result, Err(Error::Xml(_))), "{}", path.display());
        std::fs::write(&copy, whole).unwrap();
    }
}

#[test]
fn a_file_that_cannot_be_read_is_an_io_error() {
    struct Broken;
    impl std::io::Read for Broken {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            Err(std::io::ErrorKind::TimedOut.into())
        }
    }
    let result = nhs_dmd::from_reader::<vtm::VtmFile, _>(std::io::BufReader::new(Broken));
    let Err(Error::Io(error)) = result else {
        panic!("{result:?}");
    };
    assert_eq!(error.kind(), std::io::ErrorKind::TimedOut);
}

#[test]
fn supplementary_bnf_sections_are_optional() {
    assert_eq!(
        from_str::<bnf::BnfFile>("<BNF_DETAILS/>").unwrap(),
        bnf::BnfFile::default()
    );
}

#[test]
fn optional_strings_distinguish_json_strings_from_empty_xml() {
    for text in ["", "  \t", " X "] {
        let value = bnf::BnfVmp {
            vmp_id: VmpId(1),
            bnf: Some(text.into()),
            atc: None,
            ddd: None,
            ddd_uom: None,
        };
        let json = serde_json::to_string(&value).unwrap();
        assert_eq!(serde_json::from_str::<bnf::BnfVmp>(&json).unwrap(), value);
        let json = serde_json::json!({"VTMID":1, "NM":"X", "ABBREVNM":text});
        let item: vtm::Vtm = serde_json::from_value(json).unwrap();
        assert_eq!(serde_json::to_value(item).unwrap()["ABBREVNM"], text);
    }
    let value: bnf::BnfVmp = from_str("<VMP><VPID>1</VPID><BNF> </BNF><ATC/></VMP>").unwrap();
    assert_eq!((value.bnf, value.atc), (None, None));
}

#[test]
fn xml_errors_keep_the_parse_cause() {
    let error = from_str::<vtm::VtmFile>("<broken>").unwrap_err();
    assert!(
        std::error::Error::source(&error)
            .unwrap()
            .is::<quick_xml::DeError>()
    );
}
