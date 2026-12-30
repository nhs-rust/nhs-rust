/// Errors from reading an NWSSP Welsh GP prescribing extract file.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The header row lacks a required column.
    #[error("missing column {0} in the header row")]
    MissingColumn(&'static str),
    /// A row does not have the same number of columns as the header, as when a
    /// download was cut short.
    #[error("line {line}: expected {expected} columns, found {found}")]
    ColumnCount {
        /// 1-based physical line number in the file.
        line: u64,
        /// Number of columns in the header row.
        expected: usize,
        /// Number of columns in this row.
        found: usize,
    },
    /// A value could not be parsed, or a required value is empty.
    #[error("line {line}: invalid {column} {value:?}")]
    InvalidValue {
        /// 1-based physical line number in the file.
        line: u64,
        /// Column name.
        column: &'static str,
        /// The value.
        value: String,
    },
    /// A reporting period is not `YYYYMM` or `YYYY-MM`.
    #[error("invalid year and month {0:?}")]
    InvalidYearMonth(String),
    /// A CSV error.
    #[error("CSV error: {0}")]
    Csv(#[from] csv::Error),
    /// An I/O error.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}
