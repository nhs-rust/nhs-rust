/// Errors from the TRUD client.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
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
    /// A download or an extracted archive went past its size limit, so it was stopped.
    #[error("{file} is larger than {limit} bytes")]
    TooLarge {
        /// File name.
        file: String,
        /// The most bytes allowed.
        limit: u64,
    },
    /// A release's file name, or a name inside an archive, could lead outside
    /// the chosen directory.
    #[error("unsafe file name in release: {0:?}")]
    UnsafeFileName(String),
    /// A release lacks an optional metadata URL needed for verification.
    #[error("release is missing {0}")]
    MissingMetadata(&'static str),
    /// A PGP key or detached signature could not be parsed or verified.
    #[cfg(feature = "pgp")]
    #[error("PGP error: {0}")]
    Pgp(#[source] Box<dyn std::error::Error + Send + Sync>),
    /// The signed checksum file could not be read, or does not list the archive.
    #[cfg(feature = "pgp")]
    #[error("checksum file: {0}")]
    ChecksumFile(String),
    /// The archive does not match the hash in the signed checksum file.
    #[cfg(feature = "pgp")]
    #[error("{algorithm} of {file} does not match the signed checksum file")]
    SignedChecksumMismatch {
        /// File name.
        file: String,
        /// `"MD5"` or `"SHA-1"`.
        algorithm: &'static str,
    },
    /// The release list response was malformed or claimed success on an HTTP error.
    #[error("unexpected TRUD release response (HTTP {status}): {error}")]
    UnexpectedResponse {
        /// HTTP status code.
        status: u16,
        /// Why the response body was rejected (with the API key redacted).
        #[source]
        error: serde_json::Error,
    },
    /// An HTTP transport error or timeout (with the API key redacted).
    #[error("HTTP error: {0}")]
    Http(String),
    /// A JSON error.
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    /// A ZIP archive could not be extracted.
    #[cfg(feature = "unzip")]
    #[error("ZIP error: {0}")]
    Zip(#[source] Box<dyn std::error::Error + Send + Sync>),
    /// An I/O error.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}
