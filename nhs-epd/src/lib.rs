//! # nhs-epd
//!
//! A streaming reader for the NHSBSA **English Prescribing Dataset** (EPD):
//! one CSV file a month, about 17 million rows and 7 GB, listing what each
//! practice prescribed, how many items, the quantity, and the cost.
//!
//! [`Reader`] reads one row at a time, so memory use does not grow with the
//! file. Costs and quantities are exact [`Decimal`]s, so totals add up to the
//! penny. [`YearMonth`] and [`Row`] implement `serde::Serialize` and
//! `serde::Deserialize`, and [`YearMonth::first_day`], [`YearMonth::last_day`],
//! and [`YearMonth::contains`] convert to and from [`Date`] (`jiff::civil::Date`).
//!
//! ## Example: total net ingredient cost by practice
//!
//! ```
//! use nhs_epd::{Decimal, Reader};
//! use std::collections::BTreeMap;
//!
//! let csv = "\
//! YEAR_MONTH,PRACTICE_CODE,BNF_PRESENTATION_CODE,QUANTITY,ITEMS,TOTAL_QUANTITY,NIC,ACTUAL_COST
//! 2026-09,Y99001,0603020T0AAACAC,28.,1,28.,0.1,0.09
//! 2026-09,Y99001,0603020T0AAACAC,56.,2,112.,0.2,0.18
//! ";
//! let mut nic: BTreeMap<String, Decimal> = BTreeMap::new();
//! for row in Reader::new(csv.as_bytes())? {
//!     let row = row?;
//!     *nic.entry(row.practice_code).or_default() += row.nic;
//! }
//! assert_eq!(nic["Y99001"].to_string(), "0.3"); // exact, not 0.30000000000000004
//! # Ok::<(), nhs_epd::Error>(())
//! ```
//!
//! ## Layouts
//!
//! Columns are found by header name, so both layouts work:
//!
//! - **EPD with SNOMED code** (from July 2025 data): `BNF_PRESENTATION_CODE`,
//!   `BNF_CHEMICAL_SUBSTANCE_CODE`, `ADQ_USAGE`, `SNOMED_CODE`, and
//!   `YEAR_MONTH` like `2026-09`.
//! - **Retired EPD** (January 2014 to June 2025): `BNF_CODE`,
//!   `BNF_CHEMICAL_SUBSTANCE` (the code), `ADQUSAGE`, no SNOMED code, and
//!   `YEAR_MONTH` like `202506`.

mod error;
mod reader;
mod row;
mod year_month;

/// A calendar date for month-boundary conversions and ODS date lookups.
pub type Date = jiff::civil::Date;

pub use error::Error;
pub use nhs_ods::OdsCode;
pub use reader::Reader;
pub use row::Row;
pub use rust_decimal::Decimal;
pub use year_month::YearMonth;
