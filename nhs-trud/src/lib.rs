//! # nhs-trud
//!
//! A small client for the NHS **TRUD** (Technology Reference Update
//! Distribution) API: given a subscriber's API key and an item number, list
//! the item's releases, download a release, and verify its SHA-256 checksum.
//!
//! TRUD distributes NHS terminologies such as the NHS Dictionary of Medicines
//! and Devices (dm+d), SNOMED CT UK Edition, and NHS classifications. You need
//! a TRUD account, a subscription to each item, and the account's API key
//! (shown on the TRUD "Your account" page).
//!
//! The API is documented at
//! <https://isd.digital.nhs.uk/trud/users/guest/filters/0/api>.
//!
//! ## Example: download the latest weekly dm+d release
//!
//! ```no_run
//! use nhs_trud::{Client, items};
//!
//! let client = Client::new(std::env::var("TRUD_API_KEY")?);
//! let release = client.latest_release(items::DMD)?;
//! println!("{} ({})", release.name, release.release_date);
//! let path = client.download(&release, "downloads")?; // verifies SHA-256
//! println!("saved {}", path.display());
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! Or call [`Client::download_and_unzip`] (enabled by the default `unzip`
//! Cargo feature) to download, verify, and extract the archive (including
//! nested `.zip` files) into a directory ready for `nhs_dmd::Release::from_dir`.
//! Enable the optional `pgp` feature to check a downloaded archive against the
//! release's PGP-signed checksum file with `Client::verify_archive_signature_with_key`.
//!
//! Every request has timeouts, and downloads and extraction have size limits.
//! Change them with [`Client::with_limits`].
//!
//! ## Security
//!
//! The API key is part of every TRUD URL, including the download URLs in each
//! release. This crate redacts the key in `Debug` output and in error
//! messages. Keep it out of logs of your own.

mod client;
mod error;
#[cfg(feature = "pgp")]
mod fciv;
mod limits;
#[cfg(feature = "pgp")]
mod pgp_verify;
mod release;
mod sha256;
#[cfg(feature = "unzip")]
mod unzip;

pub use client::{Client, DEFAULT_BASE_URL};
pub use error::Error;
pub use limits::Limits;
#[cfg(feature = "pgp")]
pub use pgp_verify::verify_pgp_signature;
pub use release::{Release, ReleasesResponse, parse_releases};
pub use sha256::{sha256_file, sha256_hex, sha256_reader};
#[cfg(feature = "unzip")]
pub use unzip::{unzip, unzip_with_limit};

/// TRUD item numbers. An item's number is in its releases page URL, such as
/// `.../categories/6/items/24/releases`.
pub mod items {
    /// NHSBSA dm+d: the weekly dm+d XML release (parse it with `nhs-dmd`).
    pub const DMD: u32 = 24;
    /// NHSBSA dm+d supplementary: BNF/ATC, historic codes, VTM ingredients, Trade Family.
    pub const DMD_SUPPLEMENTARY: u32 = 25;
    /// NHSBSA dm+d test files.
    pub const DMD_TEST_FILES: u32 = 272;
    /// dm+d XML transformation tool.
    pub const DMD_XML_TRANSFORMATION_TOOL: u32 = 239;
}

/// Replace the path segment after `/keys/` with `***`, so a TRUD URL can be shown safely.
///
/// ```
/// assert_eq!(
///     nhs_trud::redact_url("https://isd.digital.nhs.uk/trud/api/v1/keys/deadc0de/items/24/releases"),
///     "https://isd.digital.nhs.uk/trud/api/v1/keys/***/items/24/releases"
/// );
/// ```
pub fn redact_url(url: &str) -> String {
    let mut out = String::with_capacity(url.len());
    let mut rest = url;
    while let Some((prefix, after)) = rest.split_once("/keys/") {
        out.push_str(prefix);
        out.push_str("/keys/***");
        rest = &after[after.find(['/', '?', '#']).unwrap_or(after.len())..];
    }
    out.push_str(rest);
    out
}

// TRUD errors can quote either a whole URL or the API key on its own.
fn redact(message: &str, api_key: Option<&str>) -> String {
    let message = redact_url(message);
    match api_key {
        Some(key) if !key.is_empty() => message.replace(key, "***"),
        _ => message,
    }
}
