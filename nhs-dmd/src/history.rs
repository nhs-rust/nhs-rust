//! Supplementary historic codes file: root `<HISTORY>`. Current and previous identifiers.

use crate::*;
use serde::{Deserialize, Serialize};

/// The historic codes file.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct HistoryFile {
    /// Historic VTM identifiers.
    #[serde(rename = "VTMS", default)]
    pub vtms: History,
    /// Historic VMP identifiers.
    #[serde(rename = "VMPS", default)]
    pub vmps: History,
    /// Historic ingredient identifiers.
    #[serde(rename = "INGS", default)]
    pub ingredients: History,
    /// Historic supplier identifiers.
    #[serde(rename = "SUPPS", default)]
    pub suppliers: History,
    /// Historic formulation identifiers.
    #[serde(rename = "FORMS", default)]
    pub forms: History,
    /// Historic route identifiers.
    #[serde(rename = "ROUTES", default)]
    pub routes: History,
    /// Historic unit of measure identifiers.
    #[serde(rename = "UOMS", default)]
    pub units_of_measure: History,
}

/// A collection of historic identifiers. The item tag varies by section.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct History {
    /// Entries.
    #[serde(rename = "$value", default)]
    pub items: Vec<HistoryEntry>,
}

/// A current identifier and one previous identifier.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HistoryEntry {
    /// Current identifier.
    #[serde(rename = "IDCURRENT")]
    pub id_current: u64,
    /// Previous identifier.
    #[serde(rename = "IDPREVIOUS")]
    pub id_previous: u64,
    /// Date the identifier became valid.
    #[serde(rename = "STARTDT")]
    pub start_date: Date,
    /// Date the identifier ended.
    #[serde(rename = "ENDDT", default, deserialize_with = "crate::de::optional")]
    pub end_date: Option<Date>,
}

impl HistoryEntry {
    /// True if this identifier mapping was valid on `date` (inclusive start and end dates).
    pub fn is_valid_on(&self, date: Date) -> bool {
        date >= self.start_date && self.end_date.is_none_or(|end| date <= end)
    }
}
