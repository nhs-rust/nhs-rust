//! Timeouts and size limits.

use std::time::Duration;

/// Timeouts and size limits for a [`Client`](crate::Client).
///
/// There is no limit on the total time, because archives are large.
///
/// ```
/// use nhs_trud::{Client, Limits};
/// use std::time::Duration;
///
/// let mut limits = Limits::default();
/// limits.stall_timeout = Duration::from_secs(300);
/// let client = Client::new("my-api-key").with_limits(limits);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Limits {
    /// Longest time to connect, including TLS. Default 30 seconds.
    pub connect_timeout: Duration,
    /// Longest wait for the response headers. Default 60 seconds.
    pub response_timeout: Duration,
    /// Longest wait for more data at any point, so it also caps the wait for
    /// the first response header. Default 60 seconds.
    pub stall_timeout: Duration,
    /// Largest checksum, signature, or public key file. Default 1 MiB.
    pub max_metadata_bytes: u64,
    /// Most bytes to extract from one archive, including nested archives.
    /// Default 32 GiB.
    pub max_extracted_bytes: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            connect_timeout: Duration::from_secs(30),
            response_timeout: Duration::from_secs(60),
            stall_timeout: Duration::from_secs(60),
            max_metadata_bytes: 1 << 20,
            max_extracted_bytes: 32 << 30,
        }
    }
}
