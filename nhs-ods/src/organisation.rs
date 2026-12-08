//! Organisations.

use crate::OdsCode;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

/// Which export an organisation came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OrganisationKind {
    /// A GP practice (`epraccur`).
    GpPractice,
    /// An NHS trust (`etr`).
    NhsTrust,
    /// A Welsh local health board (`wlhb`).
    LocalHealthBoard,
}

impl OrganisationKind {
    /// A display name, such as `"GP practice"`.
    pub fn name(self) -> &'static str {
        match self {
            Self::GpPractice => "GP practice",
            Self::NhsTrust => "NHS trust",
            Self::LocalHealthBoard => "local health board",
        }
    }
}

impl std::fmt::Display for OrganisationKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

/// A GP practice's status code (`epraccur` column 13).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Status {
    /// `A`: active.
    Active,
    /// `C`: closed.
    Closed,
    /// `D`: dormant.
    Dormant,
    /// `P`: proposed.
    Proposed,
    /// Any other code.
    Other(String),
}

impl Status {
    /// Parse a status code; an empty string is `None`.
    pub fn from_code(code: &str) -> Option<Self> {
        Some(match code {
            "" => return None,
            "A" => Self::Active,
            "C" => Self::Closed,
            "D" => Self::Dormant,
            "P" => Self::Proposed,
            other => Self::Other(other.to_owned()),
        })
    }
}

/// One organisation from an ODS export.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Organisation {
    /// ODS code (column 1).
    pub code: OdsCode,
    /// Name (column 2).
    pub name: String,
    /// Which export the organisation came from.
    pub kind: OrganisationKind,
    /// National grouping (column 3).
    pub national_grouping: String,
    /// High level health geography (column 4).
    pub high_level_health_geography: String,
    /// Address lines (columns 5 to 9), without empty lines.
    pub address: Vec<String>,
    /// Postcode (column 10).
    pub postcode: String,
    /// Open date (column 11).
    pub open_date: Option<NaiveDate>,
    /// Close date (column 12).
    pub close_date: Option<NaiveDate>,
    /// Status (column 13, GP practices only).
    pub status: Option<Status>,
    /// Contact telephone number (column 18).
    pub telephone: String,
    /// Prescribing setting (column 26, GP practices only); 4 is a GP practice.
    pub prescribing_setting: Option<u8>,
}

impl Organisation {
    /// True if the organisation is closed: its status is closed, or it has a close date.
    pub fn is_closed(&self) -> bool {
        self.status == Some(Status::Closed) || self.close_date.is_some()
    }

    /// True if the organisation is not closed.
    pub fn is_open(&self) -> bool {
        !self.is_closed()
    }
}
