//! GTIN file: root `<GTIN_DETAILS>`. Maps AMPPs to Global Trade Item Numbers.

use crate::*;
use serde::{Deserialize, Serialize};

/// The GTIN file.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct GtinFile {
    /// `<AMPPS>`
    #[serde(rename = "AMPPS")]
    pub ampps: GtinAmpps,
}

/// AMPPs that have GTINs.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct GtinAmpps {
    /// Items.
    #[serde(rename = "AMPP")]
    pub items: Vec<GtinAmpp>,
}

/// An AMPP and its GTINs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GtinAmpp {
    /// AMPP.
    #[serde(rename = "AMPPID")]
    pub ampp_id: AmppId,
    /// GTIN records. (The specification table omits the opening
    /// `<GTINDATA>` tag but shows its closing tag.)
    #[serde(rename = "GTINDATA", default)]
    pub gtins: Vec<Gtin>,
}

/// A GTIN and its validity dates.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Gtin {
    /// GTIN: 13 or 14 digits, the rightmost a check digit.
    #[serde(rename = "GTIN")]
    pub gtin: String,
    /// Date the GTIN became valid.
    #[serde(rename = "STARTDT")]
    pub start_date: Date,
    /// Date the GTIN became invalid.
    #[serde(rename = "ENDDT", default, deserialize_with = "crate::de::optional")]
    pub end_date: Option<Date>,
}

impl Gtin {
    /// True if this GTIN mapping was valid on `date` (inclusive start and end dates).
    pub fn is_valid_on(&self, date: Date) -> bool {
        date >= self.start_date && self.end_date.is_none_or(|end| date <= end)
    }
}
