/// Errors from reading an EPD file.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The header row lacks a required column.
    #[error("missing column {0} in the header row")]
    MissingColumn(&'static str),
    /// A value could not be parsed.
    #[error("line {line}: invalid {column} {value:?}")]
    InvalidValue {
        /// 1-based line number in the file.
        line: u64,
        /// Column name.
        column: &'static str,
        /// The value.
        value: String,
    },
    /// A reporting month is not `YYYY-MM` or `YYYYMM`.
    #[error("invalid year and month {0:?}")]
    InvalidYearMonth(String),
    /// A CSV error.
    #[error("CSV error: {0}")]
    Csv(#[from] csv::Error),
    /// An I/O error.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}
