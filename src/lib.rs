//! # nhs
//!
//! United Kingdom (UK) National Health Service (NHS) umbrella crate.
//!
//! This version is a placeholder. Planned subcrates include:
//!
//! * `nhs-dmd` — NHS Dictionary of Medicines and Devices (dm+d).

/// NHS Organisation Data Service (ODS): an offline lookup of GP practices,
/// NHS trusts, and local health boards by ODS code. Re-exports [`nhs_ods`].
pub use nhs_ods as ods;
