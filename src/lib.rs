//! # nhs
//!
//! United Kingdom (UK) National Health Service (NHS) umbrella crate.
//!
//! Use [`ods`] to look up NHS organisations offline. The other workspace
//! crates (`nhs-dmd`, `nhs-epd` and `nhs-trud`) are available separately.

/// NHS Organisation Data Service (ODS): an offline lookup of GP practices,
/// NHS trusts, Sub-ICB locations, NHS England regions, and Welsh local health
/// boards by ODS code. Re-exports [`nhs_ods`].
pub use nhs_ods as ods;
