//! # nhs-ods
//!
//! An offline lookup for the NHS **Organisation Data Service** (ODS). Load the
//! published CSV exports, then look an organisation up by its ODS code to get
//! its name, type, and open and close dates.
//!
//! Supported exports, all in the ODS standard 27-column layout with no header row:
//!
//! | Export | File | Reader | Kind |
//! |---|---|---|---|
//! | GP practices | `epraccur.csv` | [`read_gp_practices`] | [`OrganisationKind::GpPractice`] |
//! | NHS trusts | `etr.csv` | [`read_nhs_trusts`] | [`OrganisationKind::NhsTrust`] |
//! | Local health boards (Wales) | `wlhb.csv` | [`read_local_health_boards`] | [`OrganisationKind::LocalHealthBoard`] |
//!
//! ## Example
//!
//! ```
//! use nhs_ods::{Directory, Lookup, read_gp_practices};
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
//! assert!(matches!(ods.lookup("Y99999"), Lookup::Unknown));
//! # Ok::<(), nhs_ods::Error>(())
//! ```

mod code;
mod directory;
mod error;
mod organisation;
mod reader;

pub use code::OdsCode;
pub use directory::{Directory, Lookup};
pub use error::Error;
pub use organisation::{Organisation, OrganisationKind, Status};
pub use reader::{read_gp_practices, read_local_health_boards, read_nhs_trusts, read_standard};
