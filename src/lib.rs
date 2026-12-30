//! # nhs
//!
//! United Kingdom (UK) National Health Service (NHS) data in one crate. This is
//! a thin wrapper: it re-exports the nhs-rust crates, each behind a feature.
//!
//! | Feature | Module | Crate |
//! |---|---|---|
//! | always | the crate root | `nhs-core`: [`OdsCode`], [`NhsNumber`], [`Date`], [`HealthService`] |
//! | `ods` (default) | `nhs::ods` | `nhs-ods` |
//! | `dmd` | `nhs::dmd` | `nhs-dmd` |
//! | `epd` | `nhs::epd` | `nhs-epd` |
//! | `wpd` | `nhs::wpd` | `nhs-wpd` |
//! | `trud` | `nhs::trud` | `nhs-trud`, with unzip |
//! | `pgp` | `nhs::trud` | adds PGP signature verification |
//! | `fake` | `nhs::fake` | `nhs-fake` |
//! | `cli` | `nhs::cli` | `nhs-cli` |
//! | `full` | all of the above | |
//!
//! To install the `nhs` command itself, install the `nhs-cli` crate.

pub use nhs_core::{Date, Error, HealthService, NhsNumber, OdsCode};

/// The command line, as a library. Re-exports [`nhs_cli`].
#[cfg(feature = "cli")]
pub use nhs_cli as cli;

/// Dictionary of Medicines and Devices (dm+d). Re-exports [`nhs_dmd`].
#[cfg(feature = "dmd")]
pub use nhs_dmd as dmd;

/// English Prescribing Dataset. Re-exports [`nhs_epd`].
#[cfg(feature = "epd")]
pub use nhs_epd as epd;

/// Welsh GP Prescribing Data Extract (NWSSP). Re-exports [`nhs_wpd`].
#[cfg(feature = "wpd")]
pub use nhs_wpd as wpd;

/// Fake data for tests and demos. Re-exports [`nhs_fake`].
#[cfg(feature = "fake")]
pub use nhs_fake as fake;

/// Organisation Data Service (ODS) lookups. Re-exports [`nhs_ods`].
#[cfg(feature = "ods")]
pub use nhs_ods as ods;

/// Technology Reference Update Distribution (TRUD) client. Re-exports
/// [`nhs_trud`].
#[cfg(feature = "trud")]
pub use nhs_trud as trud;
