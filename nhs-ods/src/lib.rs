//! # nhs-ods
//!
//! An offline lookup for the NHS **Organisation Data Service** (ODS). Load the
//! published CSV exports, then look an organisation up by its ODS code to get
//! its name, type, and open and close dates.
//!
//! Supported exports, none of which has a header row:
//!
//! | Export | File | Reader | Kind |
//! |---|---|---|---|
//! | GP practices | `epraccur.csv` | [`read_gp_practices`] | [`OrganisationKind::GpPractice`] |
//! | Dispensaries / pharmacies | `edispensary.csv` | [`read_dispensaries`] | [`OrganisationKind::Dispensary`] |
//! | NHS trusts | `etr.csv` | [`read_nhs_trusts`] | [`OrganisationKind::NhsTrust`] |
//! | Local health boards (Wales) | `wlhb.csv` | [`read_local_health_boards`] | [`OrganisationKind::LocalHealthBoard`] |
//! | NHS trust sites | `ets.csv` | [`read_nhs_trust_sites`] | [`OrganisationKind::NhsTrustSite`] |
//! | Local health board sites (Wales) | `wlhbsite.csv` | [`read_local_health_board_sites`] | [`OrganisationKind::LocalHealthBoardSite`] |
//! | Sub-ICB locations | `eccg.csv` | [`read_sub_icb_locations`] | [`OrganisationKind::SubIcbLocation`] |
//! | NHS England regions | `eauth.csv` | [`read_nhs_england_regions`] | [`OrganisationKind::NhsEnglandRegion`] |
//! | Primary care networks | `epcn.csv` | [`read_primary_care_networks`] | [`OrganisationKind::PrimaryCareNetwork`] |
//!
//! [`read_nhs_trust_sites_with_operators`] keeps the operating trust code from
//! `ets.csv`. The Welsh site report omits the operating board code.
//!
//! [`read_network_memberships`] reads which GP practices are in which network, from
//! `epcncorepartnerdetails.csv`.
//!
//! Enable the `ord` feature for offline reading of Organisation Reference Data
//! search and organisation XML, including Scottish boards and ICB role histories.
//! Enable `fhir` to read saved NHS Organisation Data Terminology FHIR R4 JSON.
//!
//! ## Example
//!
//! ```
//! use nhs_ods::{Date, Directory, Lookup, read_gp_practices};
//!
//! let csv = "\
//! Y99001,EXAMPLE SURGERY,Y56,QWE,1 HIGH STREET,,TOWN,,,AB1 2CD,19740401,,A,B,99A,20130401,,01234 567890,,,,0,,Y99,,4,
//! Y99002,FORMER SURGERY,Y56,QWE,2 HIGH STREET,,TOWN,,,AB1 2CE,19740401,20200331,C,B,99A,20130401,20200331,,,,,0,,Y99,,4,
//! ";
//! let mut ods = Directory::new();
//! ods.extend(read_gp_practices(csv.as_bytes())?);
//!
//! match ods.lookup("y99001") {
//!     Lookup::Open(org) => assert_eq!(org.name, "EXAMPLE SURGERY"),
//!     other => panic!("{other:?}"),
//! }
//! assert!(matches!(ods.lookup("Y99002"), Lookup::Closed(_)));
//! assert!(matches!(ods.lookup_on("Y99002", Date::constant(2020, 3, 31)), Lookup::Open(_)));
//! assert!(matches!(ods.lookup("Y99999"), Lookup::Unknown));
//! assert_eq!(ods.open_on(Date::constant(2020, 3, 31)).count(), 2);
//! # Ok::<(), nhs_ods::Error>(())
//! ```
//!
//! ## Licensing of the data
//!
//! This crate contains no ODS data. NHS England Digital publishes the ODS CSV
//! exports under the Open Government Licence v3.0.

mod directory;
mod error;
#[cfg(feature = "fhir")]
pub mod fhir;
mod membership;
#[cfg(feature = "ord")]
pub mod ord;
mod organisation;
#[cfg(any(feature = "ord", feature = "fhir"))]
mod period;
mod reader;
pub mod roles;

/// A calendar date in an ODS export (`YYYYMMDD` in CSV, `YYYY-MM-DD` in ORD XML and FHIR JSON).
pub type Date = nhs_core::Date;

pub use directory::{Directory, Lookup};
pub use error::Error;
pub use membership::NetworkMembership;
pub use nhs_core::{HealthService, OdsCode};
pub use organisation::{Organisation, OrganisationKind, PracticeSetting, Status, TrustSite};
pub use reader::{
    read_dispensaries, read_gp_practices, read_gp_practices_with_settings,
    read_local_health_board_sites, read_local_health_boards, read_network_memberships,
    read_nhs_england_regions, read_nhs_trust_sites, read_nhs_trust_sites_with_operators,
    read_nhs_trusts, read_primary_care_networks, read_standard, read_sub_icb_locations,
};
