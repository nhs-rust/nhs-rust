//! Supplementary BNF/ATC file: root `<BNF_DETAILS>`.

use crate::*;
use serde::{Deserialize, Serialize};

/// The BNF/ATC file.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BnfFile {
    /// `<VMPS>`
    #[serde(rename = "VMPS", default)]
    pub vmps: BnfVmps,
    /// `<AMPS>` (AMP mappings are no longer released).
    #[serde(rename = "AMPS", default)]
    pub amps: BnfAmps,
}

/// VMPs with BNF or ATC details.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BnfVmps {
    /// Items.
    #[serde(rename = "VMP", default)]
    pub items: Vec<BnfVmp>,
}

/// BNF and ATC details for a VMP.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BnfVmp {
    /// VMP.
    #[serde(rename = "VPID")]
    pub vmp_id: VmpId,
    /// BNF code.
    #[serde(rename = "BNF", default, deserialize_with = "crate::de::optional")]
    pub bnf: Option<String>,
    /// ATC code.
    #[serde(rename = "ATC", default, deserialize_with = "crate::de::optional")]
    pub atc: Option<String>,
    /// Defined daily dose for the ATC code.
    #[serde(rename = "DDD", default, deserialize_with = "crate::de::optional")]
    pub ddd: Option<Decimal>,
    /// Defined daily dose unit.
    #[serde(
        rename = "DDD_UOMCD",
        default,
        deserialize_with = "crate::de::optional"
    )]
    pub ddd_uom: Option<UnitOfMeasureId>,
}

/// AMPs with BNF details.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BnfAmps {
    /// Items.
    #[serde(rename = "AMP", default)]
    pub items: Vec<BnfAmp>,
}

/// BNF details for an AMP.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BnfAmp {
    /// AMP.
    #[serde(rename = "APID")]
    pub amp_id: AmpId,
    /// BNF code.
    #[serde(rename = "BNF")]
    pub bnf: String,
}
