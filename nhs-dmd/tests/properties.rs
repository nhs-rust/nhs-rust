use nhs_dmd::{VtmId, from_reader, from_str, vtm::VtmFile};
use proptest::prelude::*;

proptest! {
    #[test]
    fn vtm_xml_preserves_ids_names_and_flags(
        id in any::<u64>(),
        text in "[a-zA-Z0-9&<>é中]{1,40}",
        flag in 0..=1u8,
    ) {
        let escaped = quick_xml::escape::escape(&text);
        let xml = format!("<VIRTUAL_THERAPEUTIC_MOIETIES><VTM><VTMID>{id}</VTMID><NM>{escaped}</NM><INVALID>{flag}</INVALID></VTM></VIRTUAL_THERAPEUTIC_MOIETIES>");
        let file: VtmFile = from_str(&xml).unwrap();
        prop_assert_eq!(file.items.len(), 1);
        prop_assert_eq!(file.items[0].id, VtmId(id));
        prop_assert_eq!(&file.items[0].name, &text);
        prop_assert_eq!(file.items[0].invalid, flag == 1);
        prop_assert_eq!(file, from_reader::<VtmFile, _>(xml.as_bytes()).unwrap());
    }
}
