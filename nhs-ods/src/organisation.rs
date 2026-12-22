//! Organisations.

use crate::OdsCode;
use jiff::civil::Date;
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
    /// A Sub-ICB location, formerly a CCG (`eccg`).
    SubIcbLocation,
    /// An NHS England region (`eauth`).
    NhsEnglandRegion,
}

impl OrganisationKind {
    /// All organisation kinds supported by the 27-column readers.
    pub const ALL: [OrganisationKind; 5] = [
        Self::GpPractice,
        Self::NhsTrust,
        Self::LocalHealthBoard,
        Self::SubIcbLocation,
        Self::NhsEnglandRegion,
    ];

    /// A display name, such as `"GP practice"`.
    pub fn name(self) -> &'static str {
        match self {
            Self::GpPractice => "GP practice",
            Self::NhsTrust => "NHS trust",
            Self::LocalHealthBoard => "local health board",
            Self::SubIcbLocation => "Sub-ICB location",
            Self::NhsEnglandRegion => "NHS England region",
        }
    }
}

impl std::fmt::Display for OrganisationKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

/// A GP practice's status (`epraccur` column 13).
///
/// Legacy files used one letter; the current ODS Data Search and Export
/// reports give the name in full. Both are accepted.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Status {
    /// `A` or `ACTIVE`.
    Active,
    /// `C` or `INACTIVE`.
    Closed,
    /// `D` or `DORMANT`.
    Dormant,
    /// `P` or `PROPOSED`.
    Proposed,
    /// Any other code.
    Other(String),
}

impl Status {
    /// Parse a status code; an empty string is `None`.
    pub fn from_code(code: &str) -> Option<Self> {
        Some(match code {
            "" => return None,
            "A" | "ACTIVE" => Self::Active,
            "C" | "INACTIVE" => Self::Closed,
            "D" | "DORMANT" => Self::Dormant,
            "P" | "PROPOSED" => Self::Proposed,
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
    pub open_date: Option<Date>,
    /// Close date (column 12).
    pub close_date: Option<Date>,
    /// Status (column 13, GP practices only).
    pub status: Option<Status>,
    /// Contact telephone number (column 18).
    pub telephone: String,
    /// Prescribing setting (column 26, GP practices only); 4 is a GP practice.
    /// Role ids in current exports are mapped to these legacy numbers.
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

    /// True if the organisation was open on `date`.
    ///
    /// Open and close dates are inclusive: an organisation with close date
    /// `2020-03-31` is open through 31 March 2020 and closed from 1 April 2020.
    /// When a close date is present, it takes precedence over the snapshot
    /// [`Status::Closed`] flag.
    pub fn is_open_on(&self, date: Date) -> bool {
        if self.open_date.is_some_and(|open| date < open) {
            return false;
        }
        match self.close_date {
            Some(close) => date <= close,
            None => self.status != Some(Status::Closed),
        }
    }

    /// True if the organisation was not open on `date` (not yet opened, or already closed).
    pub fn is_closed_on(&self, date: Date) -> bool {
        !self.is_open_on(date)
    }
}
