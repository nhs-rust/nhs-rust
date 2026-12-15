/// Errors from the TRUD client.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The API answered with an error status, such as 400 for an invalid API
    /// key, or 404 for an unknown item or one the account is not subscribed to.
    #[error("TRUD API error {status}: {message}")]
    Api {
        /// The response's `httpStatus`.
        status: u16,
        /// The response's `message` (with the API key redacted).
        message: String,
    },
    /// The item has no releases.
    #[error("TRUD item {0} has no releases")]
    NoReleases(u32),
    /// A download failed with an HTTP status (TRUD answers 404 for every download error).
    #[error("TRUD download failed with HTTP {status}: {url}")]
    Download {
        /// HTTP status code.
        status: u16,
        /// The download URL (with the API key redacted).
        url: String,
    },
    /// The downloaded file's SHA-256 does not match the release's `archiveFileSha256`.
    #[error("SHA-256 mismatch for {file}: expected {expected}, got {actual}")]
    ChecksumMismatch {
        /// File name.
        file: String,
        /// Expected SHA-256, uppercase hex.
        expected: String,
        /// Actual SHA-256, uppercase hex.
        actual: String,
    },
    /// The downloaded file's size does not match the release's `archiveFileSizeBytes`.
    #[error("size mismatch for {file}: expected {expected} bytes, got {actual}")]
    SizeMismatch {
        /// File name.
        file: String,
        /// Expected size.
        expected: u64,
        /// Actual size.
        actual: u64,
    },
    /// The release's file name is not a plain file name (it contains a path).
    #[error("unsafe file name in release: {0:?}")]
    UnsafeFileName(String),
    /// A release lacks an optional metadata URL needed for verification.
    #[error("release is missing {0}")]
    MissingMetadata(&'static str),
    /// A PGP key or detached signature could not be parsed or verified.
    #[cfg(feature = "pgp")]
    #[error("PGP error: {0}")]
    Pgp(#[from] ::pgp::errors::Error),
    /// An HTTP transport error (with the API key redacted).
    #[error("HTTP error: {0}")]
    Http(String),
    /// A JSON error.
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    /// A ZIP archive could not be extracted.
    #[cfg(feature = "unzip")]
    #[error("ZIP error: {0}")]
    Zip(#[from] zip::result::ZipError),
    /// An I/O error.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}
