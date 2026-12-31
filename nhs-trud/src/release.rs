//! The release list response.

use crate::{Error, redact, redact_url};
use jiff::{Timestamp, civil::Date};
use serde::{Deserialize, Serialize};

/// The release list endpoint's JSON response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", try_from = "WireResponse")]
pub struct ReleasesResponse {
    /// API version, such as `"1"`.
    pub api_version: String,
    /// Releases, newest first. A successful response must include this array.
    pub releases: Vec<Release>,
    /// HTTP status, repeated in the body.
    pub http_status: u16,
    /// Status message, such as `"OK"`.
    pub message: String,
}

// TRUD can omit the list on errors. Keep absence distinct from an empty list
// until we know the API status, regardless of JSON field order.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WireResponse {
    api_version: String,
    releases: Option<Vec<Release>>,
    http_status: u16,
    message: String,
}

impl TryFrom<WireResponse> for ReleasesResponse {
    type Error = &'static str;

    fn try_from(response: WireResponse) -> Result<Self, Self::Error> {
        if (200..300).contains(&response.http_status) && response.releases.is_none() {
            return Err("successful TRUD response requires a releases array");
        }
        Ok(Self {
            api_version: response.api_version,
            releases: response.releases.unwrap_or_default(),
            http_status: response.http_status,
            message: response.message,
        })
    }
}

/// One release of a TRUD item.
///
/// `Debug` redacts the API key in every URL.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Release {
    /// Release id, usually the archive file name.
    pub id: String,
    /// Display name, such as `"Release 5.2.0"`.
    pub name: String,
    /// Release date.
    pub release_date: Date,
    /// Download URL for the archive. Contains the API key.
    pub archive_file_url: String,
    /// Archive file name.
    pub archive_file_name: String,
    /// Archive size in bytes.
    pub archive_file_size_bytes: u64,
    /// Archive SHA-256, uppercase hex.
    pub archive_file_sha256: String,
    /// Archive last-modified time.
    pub archive_file_last_modified_timestamp: Option<Timestamp>,
    /// Download URL for the checksum XML file. Contains the API key.
    pub checksum_file_url: Option<String>,
    /// Checksum file name.
    pub checksum_file_name: Option<String>,
    /// Checksum file size in bytes.
    pub checksum_file_size_bytes: Option<u64>,
    /// Checksum file last-modified time.
    pub checksum_file_last_modified_timestamp: Option<Timestamp>,
    /// Download URL for the checksum file's PGP signature. Contains the API key.
    pub signature_file_url: Option<String>,
    /// Signature file name.
    pub signature_file_name: Option<String>,
    /// Signature file size in bytes.
    pub signature_file_size_bytes: Option<u64>,
    /// Signature file last-modified time.
    pub signature_file_last_modified_timestamp: Option<Timestamp>,
    /// Download URL for the TRUD PGP public key. Contains the API key.
    pub public_key_file_url: Option<String>,
    /// Public key file name.
    pub public_key_file_name: Option<String>,
    /// Public key file size in bytes.
    pub public_key_file_size_bytes: Option<u64>,
    /// Public key id.
    pub public_key_id: Option<u32>,
}

impl std::fmt::Debug for Release {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let url = |u: &Option<String>| u.as_deref().map(redact_url);
        f.debug_struct("Release")
            .field("id", &self.id)
            .field("name", &self.name)
            .field("release_date", &self.release_date)
            .field("archive_file_url", &redact_url(&self.archive_file_url))
            .field("archive_file_name", &self.archive_file_name)
            .field("archive_file_size_bytes", &self.archive_file_size_bytes)
            .field("archive_file_sha256", &self.archive_file_sha256)
            .field(
                "archive_file_last_modified_timestamp",
                &self.archive_file_last_modified_timestamp,
            )
            .field("checksum_file_url", &url(&self.checksum_file_url))
            .field("signature_file_url", &url(&self.signature_file_url))
            .field("public_key_file_url", &url(&self.public_key_file_url))
            .field("public_key_id", &self.public_key_id)
            .finish_non_exhaustive()
    }
}

impl Release {
    /// Check that a file's size and SHA-256 match this release's archive.
    pub fn verify_file(&self, path: impl AsRef<std::path::Path>) -> Result<(), Error> {
        let path = path.as_ref();
        let actual_size = std::fs::metadata(path)?.len();
        if actual_size != self.archive_file_size_bytes {
            return Err(Error::SizeMismatch {
                file: self.archive_file_name.clone(),
                expected: self.archive_file_size_bytes,
                actual: actual_size,
            });
        }
        self.check_sha256(&crate::sha256_file(path)?)
    }

    pub(crate) fn check_sha256(&self, actual: &str) -> Result<(), Error> {
        if actual.eq_ignore_ascii_case(self.archive_file_sha256.trim()) {
            Ok(())
        } else {
            Err(Error::ChecksumMismatch {
                file: self.archive_file_name.clone(),
                expected: self.archive_file_sha256.trim().to_ascii_uppercase(),
                actual: actual.to_ascii_uppercase(),
            })
        }
    }

    /// The archive file name, if it is a plain file name with no path or drive.
    pub(crate) fn safe_file_name(&self) -> Result<&str, Error> {
        let name = self.archive_file_name.as_str();
        let plain = !name.is_empty()
            && name != "."
            && name != ".."
            && !name.contains(['/', '\\', ':', '\0'])
            && !name.starts_with('.');
        if plain {
            Ok(name)
        } else {
            Err(Error::UnsafeFileName(name.to_owned()))
        }
    }
}

/// Parse a release list response, turning an error `httpStatus` into [`Error::Api`].
///
/// `api_key`, if given, is redacted from any error message.
pub fn parse_releases(json: &str, api_key: Option<&str>) -> Result<ReleasesResponse, Error> {
    let response: ReleasesResponse =
        serde_json::from_str(json).map_err(|error: serde_json::Error| {
            // Serde may include the rejected field value in a type error.
            let message = error.to_string();
            let safe = redact(&message, api_key);
            if safe == message {
                error
            } else {
                serde::de::Error::custom(safe)
            }
        })?;
    if !(200..300).contains(&response.http_status) {
        let message = redact(&response.message, api_key);
        return Err(Error::Api {
            status: response.http_status,
            message,
        });
    }
    Ok(response)
}
