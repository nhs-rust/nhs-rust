#![doc = include_str!("../README.md")]

mod csv_input;
#[doc(hidden)]
pub use csv_input::CsvInput;

mod health_service;
mod nhs_number;
mod ods_code;

/// A calendar date.
pub type Date = jiff::civil::Date;

pub use health_service::HealthService;
pub use nhs_number::NhsNumber;
pub use ods_code::OdsCode;

/// A value that is not a valid code or number.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// A string is not a valid ODS code.
    #[error("invalid ODS code: {0:?}")]
    InvalidOdsCode(String),
    /// A string is not a valid NHS number. The value is left out, so that
    /// patient identifiers do not reach logs.
    #[error("invalid NHS number")]
    InvalidNhsNumber,
}
