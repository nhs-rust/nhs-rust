//! Organisations.

use crate::{HealthService, OdsCode};
use jiff::civil::Date;
use serde::{Deserialize, Serialize};

/// Which export an organisation came from.
///
/// More kinds may be added, so a `match` needs a `_` arm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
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
    /// A primary care network of GP practices (`epcn`).
    PrimaryCareNetwork,
    /// An NHS trust site (`ets`).
    NhsTrustSite,
    /// A Welsh local health board site (`wlhbsite`).
    LocalHealthBoardSite,
    /// A community pharmacy or dispensing appliance contractor (`edispensary`).
    Dispensary,
}

impl OrganisationKind {
    /// Every kind that [`read_standard`](crate::read_standard) reads.
    pub const ALL: &'static [OrganisationKind] = &[
        Self::GpPractice,
        Self::NhsTrust,
        Self::LocalHealthBoard,
        Self::SubIcbLocation,
        Self::NhsEnglandRegion,
        Self::PrimaryCareNetwork,
        Self::NhsTrustSite,
        Self::LocalHealthBoardSite,
        Self::Dispensary,
    ];

    /// A display name, such as `"GP practice"`.
    pub fn name(self) -> &'static str {
        match self {
            Self::GpPractice => "GP practice",
            Self::NhsTrust => "NHS trust",
            Self::LocalHealthBoard => "local health board",
            Self::SubIcbLocation => "Sub-ICB location",
            Self::NhsEnglandRegion => "NHS England region",
            Self::PrimaryCareNetwork => "primary care network",
            Self::NhsTrustSite => "NHS trust site",
            Self::LocalHealthBoardSite => "local health board site",
            Self::Dispensary => "dispensary",
        }
    }

    /// The UK health service for kinds that belong to a single nation's
    /// service.
    ///
    /// Returns `None` for exports shared across NHS England and NHS Wales
    /// (`GpPractice`, `Dispensary`, `NhsTrust`, and `NhsTrustSite`). For a
    /// loaded record, use [`Organisation::health_service`], which also checks
    /// its national grouping.
    pub const fn health_service(self) -> Option<HealthService> {
        match self {
            Self::SubIcbLocation | Self::NhsEnglandRegion | Self::PrimaryCareNetwork => {
                Some(HealthService::NhsEngland)
            }
            Self::LocalHealthBoard | Self::LocalHealthBoardSite => Some(HealthService::NhsWales),
            Self::GpPractice | Self::Dispensary | Self::NhsTrust | Self::NhsTrustSite => None,
        }
    }
}

impl std::fmt::Display for OrganisationKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

/// The NHS Wales trusts: Velindre (`RQF`), the Welsh Ambulance Services
/// (`RT4`) and Public Health Wales (`RYT`).
const WELSH_TRUSTS: [&str; 3] = ["RQF", "RT4", "RYT"];

/// A site and its operator from [`read_nhs_trust_sites_with_operators`](crate::read_nhs_trust_sites_with_operators).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrustSite {
    /// The site itself, suitable for lookup in a [`Directory`](crate::Directory).
    pub site: Organisation,
    /// The trust running the site (`ets` column 15, relationship RE6), if supplied.
    /// The site code prefix does not reliably identify this trust.
    pub operator: Option<OdsCode>,
}

impl TrustSite {
    /// The UK health service of the site, using the operating trust as well as
    /// [`Organisation::health_service`].
    ///
    /// A site whose operator is an NHS Wales trust is
    /// [`HealthService::NhsWales`], whatever its code.
    pub fn health_service(&self) -> Option<HealthService> {
        match &self.operator {
            Some(trust) if WELSH_TRUSTS.contains(&trust.as_str()) => Some(HealthService::NhsWales),
            _ => self.site.health_service(),
        }
    }
}

/// A GP practice and its prescribing setting as published, from
/// [`read_gp_practices_with_settings`](crate::read_gp_practices_with_settings).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PracticeSetting {
    /// The practice itself, suitable for lookup in a [`Directory`](crate::Directory).
    pub practice: Organisation,
    /// Column 26 as published: role ids such as `RO76` separated by `|`, or a
    /// legacy digit. Empty if the column is blank.
    pub published_setting: String,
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
    /// Parse a status code or name, ignoring case; an empty string is `None`.
    pub fn from_code(code: &str) -> Option<Self> {
        Some(match code.to_ascii_uppercase().as_str() {
            "" => return None,
            "A" | "ACTIVE" => Self::Active,
            "C" | "INACTIVE" => Self::Closed,
            "D" | "DORMANT" => Self::Dormant,
            "P" | "PROPOSED" => Self::Proposed,
            _ => Self::Other(code.to_owned()),
        })
    }
}

/// One organisation from an ODS export.
///
/// The column numbers are those of the standard layout. Primary care networks
/// have their own; see [`read_primary_care_networks`](crate::read_primary_care_networks).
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
    /// Status (column 13, GP practices and dispensaries).
    pub status: Option<Status>,
    /// The organisation that commissions this one, for GP practices, primary
    /// care networks and dispensaries. For a practice or network (column 15) it
    /// is a Sub-ICB location, or a local health board for a practice in Wales.
    /// For a dispensary it is the current care organisation (column 24), which
    /// is a local health board in Wales.
    pub commissioner: Option<OdsCode>,
    /// Contact telephone number (column 18).
    pub telephone: String,
    /// Prescribing setting (column 26, GP practices only); 4 is a GP practice.
    /// Role ids in current exports are mapped to these legacy numbers. `None`
    /// is a blank column or a role with no legacy number, such as `RO331` (PCC
    /// pharmacy); [`read_gp_practices_with_settings`](crate::read_gp_practices_with_settings)
    /// tells them apart.
    pub prescribing_setting: Option<u8>,
}

impl Organisation {
    /// True if the export does not show the organisation as open: its status is
    /// closed, dormant, or proposed, or it has a close date.
    ///
    /// This does not know today's date, so an organisation that is due to close
    /// in the future counts as closed already. To ask about a date, including
    /// today, use [`Organisation::is_open_on`].
    pub fn is_closed(&self) -> bool {
        self.is_inactive() || self.close_date.is_some()
    }

    /// True if the export shows the organisation as open: the opposite of
    /// [`Organisation::is_closed`].
    pub fn is_open(&self) -> bool {
        !self.is_closed()
    }

    /// True if the organisation was open on `date`.
    ///
    /// Open and close dates are inclusive: an organisation with close date
    /// `2020-03-31` is open through 31 March 2020 and closed from 1 April 2020.
    ///
    /// The status describes the day of the export, not `date`, so a close date
    /// takes precedence over [`Status::Closed`] and [`Status::Dormant`]. Without
    /// a close date, those are not open on any date. A [`Status::Proposed`]
    /// organisation has never opened, so it is not open on any date either.
    pub fn is_open_on(&self, date: Date) -> bool {
        if self.status == Some(Status::Proposed) || self.open_date.is_some_and(|open| date < open) {
            return false;
        }
        match self.close_date {
            Some(close) => date <= close,
            None => !self.is_inactive(),
        }
    }

    fn is_inactive(&self) -> bool {
        matches!(
            self.status,
            Some(Status::Closed | Status::Dormant | Status::Proposed)
        )
    }

    /// True if the organisation was not open on `date` (not yet opened, or already closed).
    pub fn is_closed_on(&self, date: Date) -> bool {
        !self.is_open_on(date)
    }

    /// The UK health service that this organisation belongs to, when the
    /// record says.
    ///
    /// Kinds specific to one service return that service directly. The other
    /// kinds share exports between NHS England and NHS Wales, and current
    /// exports leave the national grouping of Welsh records blank. A record is
    /// [`HealthService::NhsWales`] if it is:
    ///
    /// - a GP practice or dispensary whose [`commissioner`](Self::commissioner)
    ///   is a Welsh local health board (`7A` and one more character), even if
    ///   its postcode gives it an English grouping;
    /// - an NHS Wales trust (`RQF`, `RT4` or `RYT`);
    /// - a trust site whose code starts with one of those (every such site in
    ///   the export of 31 December 2026 was run by that trust). Some sites of
    ///   those trusts have other codes; [`TrustSite::health_service`] also finds
    ///   them, by their operator.
    ///
    /// Otherwise the national grouping decides: `Y54`–`Y63` is
    /// [`HealthService::NhsEngland`], and `W00` is also read as NHS Wales.
    /// Returns `None` for anything else, such as a practice in the Channel
    /// Islands or the Isle of Man.
    pub fn health_service(&self) -> Option<HealthService> {
        if let Some(service) = self.kind.health_service() {
            return Some(service);
        }
        if self.is_welsh() {
            return Some(HealthService::NhsWales);
        }
        match self.national_grouping.trim().to_ascii_uppercase().as_str() {
            "W00" => Some(HealthService::NhsWales),
            "Y54" | "Y55" | "Y56" | "Y57" | "Y58" | "Y59" | "Y60" | "Y61" | "Y62" | "Y63" => {
                Some(HealthService::NhsEngland)
            }
            _ => None,
        }
    }

    /// Whether the codes of a shared-export record show it is Welsh.
    fn is_welsh(&self) -> bool {
        let code = self.code.as_str();
        match self.kind {
            OrganisationKind::NhsTrust => WELSH_TRUSTS.contains(&code),
            OrganisationKind::NhsTrustSite => {
                WELSH_TRUSTS.iter().any(|trust| code.starts_with(trust))
            }
            _ => self
                .commissioner
                .as_ref()
                .is_some_and(|board| board.as_str().len() == 3 && board.as_str().starts_with("7A")),
        }
    }
}
