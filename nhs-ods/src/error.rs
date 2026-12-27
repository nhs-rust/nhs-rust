/// Errors from reading ODS exports.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// A string is not a valid ODS code.
    #[error("invalid ODS code: {0:?}")]
    InvalidCode(String),
    /// An invalid NHS number converted from a shared validation error.
    #[error("invalid NHS number")]
    InvalidNhsNumber,
    /// A row has too few columns.
    #[error("line {line}: expected at least {expected} columns, found {found}")]
    TooFewColumns {
        /// 1-based line number.
        line: u64,
        /// Minimum number of columns.
        expected: usize,
        /// Number of columns found.
        found: usize,
    },
    /// A row has an invalid ODS code.
    #[error("line {line}: invalid ODS code {value:?}")]
    InvalidCodeAt {
        /// 1-based line number.
        line: u64,
        /// The value.
        value: String,
    },
    /// A date is not `YYYYMMDD`.
    #[error("line {line}: invalid {column} {value:?} (expected YYYYMMDD)")]
    InvalidDate {
        /// 1-based line number.
        line: u64,
        /// Column name.
        column: &'static str,
        /// The value.
        value: String,
    },
    /// No row in an NHS England region export was a region, so it is probably
    /// another export.
    #[error("no NHS England regions found; is this the eauth export?")]
    NoRegions,
    /// A CSV error, including text that is not UTF-8.
    #[error("CSV error: {0}")]
    Csv(#[from] csv::Error),
    /// An I/O error.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

impl From<nhs_core::Error> for Error {
    fn from(e: nhs_core::Error) -> Self {
        match e {
            nhs_core::Error::InvalidOdsCode(code) => Self::InvalidCode(code),
            nhs_core::Error::InvalidNhsNumber => Self::InvalidNhsNumber,
        }
    }
}
