//! # nhs-wpd
//!
//! A streaming reader for the NHS Wales Shared Services Partnership (NWSSP)
//! **Monthly GP Prescribing Data Extract**: presentation-level primary care
//! prescribing for NHS Wales, listing what each Welsh GP practice prescribed,
//! how many items, the quantity, and the cost.
//!
//! [`Reader`] reads one [`Row`] at a time, so memory use stays flat on large
//! monthly `GPDataFileYYYYMM` files. Costs and quantities are exact
//! [`Decimal`]s. Companion functions [`read_chemical_substances`] and
//! [`read_practice_addresses`] read the `ChemSubstance` and `Address` lookup
//! files shipped in the same monthly NWSSP archive.
//!
//! ## Example: total net ingredient cost by Welsh GP practice
//!
//! ```
//! use nhs_wpd::{Decimal, Reader};
//! use std::collections::BTreeMap;
//!
//! let csv = "\
//! HB,Locality,PracticeID,BNFCode,BNFName,Items,NIC,ActCost,Quantity,DDD,ADQ,Period
//! 7Z1,7Z101,W99001,0407010H0AAAMAM,Paracetamol 500mg tablets,1,0.10,0.09,28,7.0,9.3,202609
//! 7Z1,7Z101,W99001,0407010H0AAAMAM,Paracetamol 500mg tablets,2,0.20,0.18,56,14.0,18.6,202609
//! ";
//! let mut nic: BTreeMap<String, Decimal> = BTreeMap::new();
//! for row in Reader::new(csv.as_bytes())? {
//!     let row = row?;
//!     *nic.entry(row.practice_code).or_default() += row.nic;
//! }
//! assert_eq!(nic["W99001"].to_string(), "0.30");
//! # Ok::<(), nhs_wpd::Error>(())
//! ```

mod error;
mod reader;
mod row;
mod year_month;

/// A calendar date for month-boundary conversions and ODS date lookups.
pub type Date = nhs_core::Date;

pub use error::Error;
pub use nhs_core::OdsCode;
pub use reader::{Reader, read_chemical_substances, read_practice_addresses};
pub use row::{ChemicalSubstance, PracticeAddress, Row};
pub use rust_decimal::Decimal;
pub use year_month::YearMonth;
