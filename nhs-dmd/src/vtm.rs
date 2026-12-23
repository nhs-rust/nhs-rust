//! Virtual Therapeutic Moiety (VTM) file: root `<VIRTUAL_THERAPEUTIC_MOIETIES>`.

use crate::*;
use serde::{Deserialize, Serialize};

/// The VTM file.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct VtmFile {
    /// Every VTM.
    #[serde(rename = "VTM")]
    pub items: Vec<Vtm>,
}

/// A Virtual Therapeutic Moiety: the substance(s) of a medicine, such as "Paracetamol".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Vtm {
    /// Identifier.
    #[serde(rename = "VTMID")]
    pub id: VtmId,
    /// Invalidity flag.
    #[serde(rename = "INVALID", default, deserialize_with = "crate::de::flag")]
    pub invalid: bool,
    /// Name (max 255 characters).
    #[serde(rename = "NM")]
    pub name: String,
    /// Abbreviated name (max 60 characters).
    #[serde(rename = "ABBREVNM", default, deserialize_with = "crate::de::optional")]
    pub abbreviated_name: Option<String>,
    /// Previous identifier.
    #[serde(
        rename = "VTMIDPREV",
        default,
        deserialize_with = "crate::de::optional"
    )]
    pub id_previous: Option<VtmId>,
    /// Date the identifier became valid.
    #[serde(rename = "VTMIDDT", default, deserialize_with = "crate::de::optional")]
    pub id_date: Option<Date>,
}
