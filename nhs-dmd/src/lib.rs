//! # nhs-dmd
//!
//! Rust types and parsers for the NHS **Dictionary of Medicines and Devices (dm+d)**.
//!
//! dm+d is the NHS standard (SCCI0052) dictionary of descriptions and codes
//! for medicines and devices used across the UK NHS. It is maintained by the
//! NHS Business Services Authority (NHSBSA) in partnership with NHS England,
//! and distributed weekly as XML files via NHS TRUD.
//!
//! This crate follows the NHSBSA document *Technical specification of data
//! files for Release 2 of the dictionary of medicines and devices (dm+d)*,
//! Release 2.0 Version 5.0, July 2026.
//!
//! ## Model
//!
//! The five main concepts, each identified by a SNOMED CT identifier:
//!
//! | Concept | Type | Identifier | Parent(s) |
//! |---|---|---|---|
//! | Virtual Therapeutic Moiety | [`vtm::Vtm`] | [`VtmId`] | |
//! | Virtual Medicinal Product | [`vmp::Vmp`] | [`VmpId`] | VTM (0..1) |
//! | Actual Medicinal Product | [`amp::Amp`] | [`AmpId`] | VMP |
//! | Virtual Medicinal Product Pack | [`vmpp::Vmpp`] | [`VmppId`] | VMP |
//! | Actual Medicinal Product Pack | [`ampp::Ampp`] | [`AmppId`] | AMP and VMPP |
//!
//! Supporting files: [`ingredient`], [`lookup`], [`gtin`]. Supplementary
//! files: [`bnf`] (BNF/ATC), [`history`] (historic codes),
//! [`vtm_ingredient`], and [`trade_family`].
//!
//! ## Example
//!
//! ```no_run
//! let release = nhs_dmd::Release::from_dir("path/to/unzipped/dmd/release")?;
//! let index = release.index();
//! for vmp in &release.vmp.vmps.items {
//!     println!("{} {}", vmp.id, vmp.name);
//! }
//! let _ = index.resolve_concept(200000001); // O(1) lookup (including historic IDs)
//! # Ok::<(), nhs_dmd::Error>(())
//! ```
//!
//! Call [`Release::index`] to build an [`Index`] for lookups by typed
//! identifier (`vmp`, `amp`, `vtm`, `vmpp`, `ampp`, `ingredient`), untyped
//! SNOMED CT `u64` ([`Index::concept`] / [`Index::resolve_concept`]), GTIN
//! barcode ([`Index::ampps_by_gtin`] / [`Index::ampps_by_gtin_on`]), or
//! supplementary BNF code ([`Index::bnf_for_vmp`] / [`Index::vmps_by_bnf`]).
//!
//! Finding a key takes expected O(1) time. Processing k GTIN or BNF matches takes expected O(k) time.
//!
//! ## Licensing of the data
//!
//! This crate contains no dm+d data. Obtain the data from NHS TRUD under its
//! licence terms. The test fixtures in this repository are synthetic.

pub mod amp;
pub mod ampp;
pub mod bnf;
mod de;
mod error;
pub mod gtin;
pub mod history;
mod ids;
mod index;
pub mod ingredient;
pub mod lookup;
mod release;
pub mod trade_family;
pub mod vmp;
pub mod vmpp;
pub mod vtm;
pub mod vtm_ingredient;

pub use error::Error;
pub use ids::*;
pub use index::{Concept, Index};
pub use release::{FileKind, Release};

/// A date in a dm+d file (format `CCYY-MM-DD`).
pub type Date = jiff::civil::Date;

/// A decimal value, such as a strength or a pack quantity.
pub type Decimal = rust_decimal::Decimal;

/// Parse any dm+d XML file into its matching type.
///
/// ```
/// let xml = "<VIRTUAL_THERAPEUTIC_MOIETIES><VTM><VTMID>1</VTMID><NM>X</NM></VTM></VIRTUAL_THERAPEUTIC_MOIETIES>";
/// let file: nhs_dmd::vtm::VtmFile = nhs_dmd::from_str(xml).unwrap();
/// assert_eq!(file.items.len(), 1);
/// ```
pub fn from_str<T: serde::de::DeserializeOwned>(xml: &str) -> Result<T, Error> {
    document(quick_xml::de::Deserializer::from_str(xml))
}

/// Parse any dm+d XML file from a buffered reader.
pub fn from_reader<T: serde::de::DeserializeOwned, R: std::io::BufRead>(
    reader: R,
) -> Result<T, Error> {
    document(quick_xml::de::Deserializer::from_reader(reader))
}

fn document<'de, T: serde::de::DeserializeOwned, R: quick_xml::de::XmlRead<'de>>(
    mut de: quick_xml::de::Deserializer<'de, R>,
) -> Result<T, Error> {
    use serde::de::{IgnoredAny, SeqAccess};

    let value = T::deserialize(&mut de).map_err(error::xml)?;
    // SeqAccess skips trailing XML whitespace and propagates lookahead errors.
    if (&mut de)
        .next_element::<IgnoredAny>()
        .map_err(error::xml)?
        .is_some()
    {
        return Err(Error::Xml(
            "unexpected content after the root element".into(),
        ));
    }
    Ok(value)
}
