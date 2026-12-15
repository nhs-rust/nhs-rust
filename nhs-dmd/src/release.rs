//! Load a whole dm+d release from a directory.

use crate::{
    Error, amp::AmpFile, ampp::AmppFile, bnf::BnfFile, gtin::GtinFile, history::HistoryFile,
    ingredient::IngredientFile, lookup::LookupFile, trade_family::TradeFamilyFile, vmp::VmpFile,
    vmpp::VmppFile, vtm::VtmFile, vtm_ingredient::VtmIngredientFile,
};
use quick_xml::events::Event;
use std::io::BufReader;
use std::path::{Path, PathBuf};

/// The kinds of dm+d XML file, identified by root element.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FileKind {
    /// `<VIRTUAL_THERAPEUTIC_MOIETIES>`
    Vtm,
    /// `<VIRTUAL_MED_PRODUCTS>`
    Vmp,
    /// `<ACTUAL_MEDICINAL_PRODUCTS>`
    Amp,
    /// `<VIRTUAL_MED_PRODUCT_PACK>`
    Vmpp,
    /// `<ACTUAL_MEDICINAL_PROD_PACKS>`
    Ampp,
    /// `<INGREDIENT_SUBSTANCES>`
    Ingredient,
    /// `<LOOKUP>`
    Lookup,
    /// `<GTIN_DETAILS>`
    Gtin,
    /// `<BNF_DETAILS>` (supplementary)
    Bnf,
    /// `<HISTORY>` (supplementary)
    History,
    /// `<VTM_INGREDIENTS>` (supplementary)
    VtmIngredient,
    /// `<TRADE_FAMILY>` (supplementary)
    TradeFamily,
}

impl FileKind {
    /// The root element name.
    pub fn root_element(self) -> &'static str {
        match self {
            Self::Vtm => "VIRTUAL_THERAPEUTIC_MOIETIES",
            Self::Vmp => "VIRTUAL_MED_PRODUCTS",
            Self::Amp => "ACTUAL_MEDICINAL_PRODUCTS",
            Self::Vmpp => "VIRTUAL_MED_PRODUCT_PACK",
            Self::Ampp => "ACTUAL_MEDICINAL_PROD_PACKS",
            Self::Ingredient => "INGREDIENT_SUBSTANCES",
            Self::Lookup => "LOOKUP",
            Self::Gtin => "GTIN_DETAILS",
            Self::Bnf => "BNF_DETAILS",
            Self::History => "HISTORY",
            Self::VtmIngredient => "VTM_INGREDIENTS",
            Self::TradeFamily => "TRADE_FAMILY",
        }
    }

    /// All kinds.
    pub const ALL: [FileKind; 12] = [
        Self::Vtm,
        Self::Vmp,
        Self::Amp,
        Self::Vmpp,
        Self::Ampp,
        Self::Ingredient,
        Self::Lookup,
        Self::Gtin,
        Self::Bnf,
        Self::History,
        Self::VtmIngredient,
        Self::TradeFamily,
    ];

    /// Find the kind for a root element name.
    pub fn from_root_element(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.root_element() == name)
    }

    /// Identify an XML file by reading its root element.
    pub fn detect(path: impl AsRef<Path>) -> Result<Option<Self>, Error> {
        let file = BufReader::new(std::fs::File::open(path)?);
        let mut reader = quick_xml::Reader::from_reader(file);
        let mut buf = Vec::new();
        loop {
            match reader
                .read_event_into(&mut buf)
                .map_err(quick_xml::DeError::from)?
            {
                Event::Start(tag) | Event::Empty(tag) => {
                    return Ok(Self::from_root_element(tag.name().as_ref()));
                }
                Event::Decl(_)
                | Event::Comment(_)
                | Event::PI(_)
                | Event::DocType(_)
                | Event::Text(_) => buf.clear(),
                _ => return Ok(None),
            }
        }
    }
}

/// A whole dm+d release: the main weekly files and, when present, the supplementary files.
#[derive(Debug, Clone, Default)]
pub struct Release {
    /// VTM file.
    pub vtm: VtmFile,
    /// VMP file.
    pub vmp: VmpFile,
    /// AMP file.
    pub amp: AmpFile,
    /// VMPP file.
    pub vmpp: VmppFile,
    /// AMPP file.
    pub ampp: AmppFile,
    /// Ingredient file.
    pub ingredient: IngredientFile,
    /// Lookup file.
    pub lookup: LookupFile,
    /// GTIN file, if present.
    pub gtin: Option<GtinFile>,
    /// Supplementary BNF/ATC file, if present.
    pub bnf: Option<BnfFile>,
    /// Supplementary historic codes file, if present.
    pub history: Option<HistoryFile>,
    /// Supplementary VTM ingredient file, if present.
    pub vtm_ingredient: Option<VtmIngredientFile>,
    /// Supplementary Trade Family file, if present.
    pub trade_family: Option<TradeFamilyFile>,
}

impl Release {
    /// Load a release from a directory (searched recursively) of unzipped XML files.
    ///
    /// Files are identified by root element, not file name. The seven main
    /// files are required; the GTIN and supplementary files are optional.
    pub fn from_dir(dir: impl AsRef<Path>) -> Result<Self, Error> {
        let mut found: Vec<(FileKind, PathBuf)> = Vec::new();
        let mut stack = vec![dir.as_ref().to_path_buf()];
        while let Some(d) = stack.pop() {
            for entry in std::fs::read_dir(&d)? {
                let entry = entry?;
                let name = entry.file_name();
                let bytes = name.as_encoded_bytes();
                if bytes == b"__MACOSX" || bytes.starts_with(b"._") {
                    continue;
                }
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else if path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("xml"))
                    && let Some(kind) = FileKind::detect(&path)?
                {
                    found.push((kind, path));
                }
            }
        }
        let path = |kind: FileKind| -> Result<Option<&PathBuf>, Error> {
            let paths: Vec<&PathBuf> = found
                .iter()
                .filter(|(k, _)| *k == kind)
                .map(|(_, p)| p)
                .collect();
            match paths.as_slice() {
                [] => Ok(None),
                [p] => Ok(Some(*p)),
                _ => Err(Error::AmbiguousFile(
                    kind,
                    paths.into_iter().cloned().collect(),
                )),
            }
        };
        fn load<T: serde::de::DeserializeOwned>(p: &Path) -> Result<T, Error> {
            crate::from_reader(BufReader::new(std::fs::File::open(p)?))
        }
        let required = |kind| path(kind)?.ok_or(Error::MissingFile(kind));
        Ok(Self {
            vtm: load(required(FileKind::Vtm)?)?,
            vmp: load(required(FileKind::Vmp)?)?,
            amp: load(required(FileKind::Amp)?)?,
            vmpp: load(required(FileKind::Vmpp)?)?,
            ampp: load(required(FileKind::Ampp)?)?,
            ingredient: load(required(FileKind::Ingredient)?)?,
            lookup: load(required(FileKind::Lookup)?)?,
            gtin: path(FileKind::Gtin)?.map(|p| load(p)).transpose()?,
            bnf: path(FileKind::Bnf)?.map(|p| load(p)).transpose()?,
            history: path(FileKind::History)?.map(|p| load(p)).transpose()?,
            vtm_ingredient: path(FileKind::VtmIngredient)?
                .map(|p| load(p))
                .transpose()?,
            trade_family: path(FileKind::TradeFamily)?.map(|p| load(p)).transpose()?,
        })
    }

    /// Build zero-copy hash indexes over this release for fast SNOMED CT, GTIN, and BNF lookups.
    pub fn index(&self) -> crate::Index<'_> {
        crate::Index::new(self)
    }
}
