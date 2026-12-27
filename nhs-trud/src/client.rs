//! The HTTP client.

use crate::{Error, Limits, Release, parse_releases, redact, sha256::hex};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// The TRUD API base URL.
pub const DEFAULT_BASE_URL: &str = "https://isd.digital.nhs.uk/trud/api/v1";

/// A TRUD API client for one account's API key.
///
/// `Debug` does not show the key.
#[derive(Clone)]
pub struct Client {
    api_key: String,
    base_url: String,
    limits: Limits,
    agent: ureq::Agent,
}

impl std::fmt::Debug for Client {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Client")
            .field("api_key", &"***")
            .field("base_url", &self.redact(&self.base_url))
            .field("limits", &self.limits)
            .finish_non_exhaustive()
    }
}

impl Client {
    /// A client for the TRUD API with this account's API key.
    ///
    /// Spaces and newlines around the key are ignored.
    pub fn new(api_key: impl Into<String>) -> Self {
        Self::with_base_url(api_key, DEFAULT_BASE_URL)
    }

    /// A client for another base URL, such as a local test server.
    pub fn with_base_url(api_key: impl Into<String>, base_url: impl Into<String>) -> Self {
        let limits = Limits::default();
        Self {
            api_key: api_key.into().trim().to_owned(),
            base_url: base_url.into().trim_end_matches('/').to_owned(),
            limits,
            agent: agent(&limits),
        }
    }

    /// Change the timeouts and size limits.
    pub fn with_limits(mut self, limits: Limits) -> Self {
        self.agent = agent(&limits);
        self.limits = limits;
        self
    }

    fn releases_url(&self, item: u32, latest: bool) -> String {
        format!(
            "{}/keys/{}/items/{}/releases{}",
            self.base_url,
            self.api_key,
            item,
            if latest { "?latest" } else { "" }
        )
    }

    fn redact(&self, s: &str) -> String {
        redact(s, Some(&self.api_key))
    }

    /// GET `url`, turning an error status into [`Error::Download`].
    fn get_file(&self, url: &str) -> Result<ureq::Body, Error> {
        let response = self.agent.get(url).call().map_err(|e| self.http_error(e))?;
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(Error::Download {
                status,
                url: self.redact(url),
            });
        }
        Ok(response.into_body())
    }

    fn http_error(&self, error: impl std::fmt::Display) -> Error {
        Error::Http(self.redact(&error.to_string()))
    }

    fn get_releases(&self, item: u32, latest: bool) -> Result<Vec<Release>, Error> {
        let url = self.releases_url(item, latest);
        let mut response = self
            .agent
            .get(&url)
            .call()
            .map_err(|e| self.http_error(e))?;
        let status = response.status().as_u16();
        let body = response
            .body_mut()
            .read_to_string()
            .map_err(|e| self.http_error(e))?;
        match parse_releases(&body, Some(&self.api_key)) {
            // Preserve structured API errors, but a success body cannot
            // override a failed HTTP request.
            Ok(parsed) if !(200..300).contains(&status) => Err(Error::UnexpectedResponse {
                status,
                error: serde::de::Error::custom(format!(
                    "body reported success (httpStatus {})",
                    parsed.http_status
                )),
            }),
            Ok(parsed) => Ok(parsed.releases),
            Err(Error::Json(error)) => Err(Error::UnexpectedResponse { status, error }),
            Err(other) => Err(other),
        }
    }

    /// List an item's releases, newest first.
    pub fn releases(&self, item: u32) -> Result<Vec<Release>, Error> {
        self.get_releases(item, false)
    }

    /// The item's latest release.
    pub fn latest_release(&self, item: u32) -> Result<Release, Error> {
        self.get_releases(item, true)?
            .into_iter()
            .next()
            .ok_or(Error::NoReleases(item))
    }

    /// Download a release's archive into `dir` and verify its size and SHA-256.
    ///
    /// The file is written under a temporary name ending in `.part`, unique to
    /// this call, and renamed only after it verifies. So a failed or interrupted
    /// download never leaves a file under the final name, and several downloads
    /// of one release can run at once. If the final file already exists and
    /// verifies, it is kept and not downloaded again.
    ///
    /// The download stops with [`Error::TooLarge`] if it passes the release's
    /// stated size.
    pub fn download(&self, release: &Release, dir: impl AsRef<Path>) -> Result<PathBuf, Error> {
        let dir = dir.as_ref();
        let name = release.safe_file_name()?;
        let path = dir.join(name);
        if path.is_file() && release.verify_file(&path).is_ok() {
            return Ok(path);
        }
        std::fs::create_dir_all(dir)?;
        let (part, file) = create_part(dir, name)?;
        let result = self
            .download_to(release, file)
            .and_then(|()| Ok(std::fs::rename(&part, &path)?));
        if result.is_err() {
            let _ = std::fs::remove_file(&part);
        }
        result.map(|()| path)
    }

    /// Download a release's archive into `dir`, verify its size and SHA-256, and
    /// extract it into a subdirectory of `dir`.
    ///
    /// Nested `.zip` files (such as dm+d's GTIN sub-archive) are also extracted
    /// one level deep, so the returned directory can be passed straight to
    /// `nhs_dmd::Release::from_dir`.
    #[cfg(feature = "unzip")]
    pub fn download_and_unzip(
        &self,
        release: &Release,
        dir: impl AsRef<Path>,
    ) -> Result<PathBuf, Error> {
        let dir = dir.as_ref();
        let archive = self.download(release, dir)?;
        let name = release.safe_file_name()?;
        let path = Path::new(name);
        let subdir = match path
            .extension()
            .and(path.file_stem())
            .and_then(|s| s.to_str())
        {
            Some(stem) => stem.to_owned(),
            None => format!("{name}_extracted"),
        };
        crate::unzip_with_limit(&archive, dir.join(subdir), self.limits.max_extracted_bytes)
    }

    /// Check a downloaded `archive` against the release's signed checksum file,
    /// using a caller-supplied TRUD `public_key` (armored or binary).
    ///
    /// Downloads the checksum file and its detached PGP signature, verifies the
    /// signature, then hashes `archive` and compares it with the signed entry.
    ///
    /// TRUD's checksum files hold only MD5 or SHA-1, which are weak: someone able
    /// to craft two archives with the same hash could defeat this check. Use it
    /// as well as the SHA-256 check in [`Client::download`], not instead of it.
    #[cfg(feature = "pgp")]
    pub fn verify_archive_signature_with_key(
        &self,
        release: &Release,
        archive: impl AsRef<Path>,
        public_key: &[u8],
    ) -> Result<(), Error> {
        let archive = std::fs::File::open(archive)?;
        let checksum = self.verify_checksum_signature_with_key(release, public_key)?;
        crate::fciv::check(&checksum, &release.archive_file_name, archive)
    }

    /// Like [`Client::verify_archive_signature_with_key`], but with the public
    /// key that the release links to.
    ///
    /// That key comes from the same server as the archive, so this does not
    /// protect against a compromised server. A pinned key does.
    #[cfg(feature = "pgp")]
    pub fn verify_archive_signature(
        &self,
        release: &Release,
        archive: impl AsRef<Path>,
    ) -> Result<(), Error> {
        let public_key = self.fetch_public_key(release)?;
        self.verify_archive_signature_with_key(release, archive, &public_key)
    }

    /// Download a release's checksum file, detached PGP signature, and public key
    /// from the release metadata URLs, verify the signature, and return the
    /// verified checksum file bytes.
    ///
    /// This does not look at the archive. To check the archive too, call
    /// [`Client::verify_archive_signature`] or, with a pinned key,
    /// [`Client::verify_archive_signature_with_key`].
    #[cfg(feature = "pgp")]
    pub fn verify_checksum_signature(&self, release: &Release) -> Result<Vec<u8>, Error> {
        let public_key = self.fetch_public_key(release)?;
        self.verify_checksum_signature_with_key(release, &public_key)
    }

    #[cfg(feature = "pgp")]
    fn fetch_public_key(&self, release: &Release) -> Result<Vec<u8>, Error> {
        let key_url = release
            .public_key_file_url
            .as_deref()
            .ok_or(Error::MissingMetadata("publicKeyFileUrl"))?;
        let key_label = release
            .public_key_file_name
            .as_deref()
            .unwrap_or("publicKeyFileUrl");
        self.fetch_bytes(key_url, key_label, release.public_key_file_size_bytes)
    }

    /// Download a release's checksum file and detached PGP signature, verify the
    /// signature against a caller-supplied `public_key` (armored or binary),
    /// and return the verified checksum file bytes.
    ///
    /// This does not look at the archive. To check the archive too, call
    /// [`Client::verify_archive_signature_with_key`].
    #[cfg(feature = "pgp")]
    pub fn verify_checksum_signature_with_key(
        &self,
        release: &Release,
        public_key: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let checksum_url = release
            .checksum_file_url
            .as_deref()
            .ok_or(Error::MissingMetadata("checksumFileUrl"))?;
        let sig_url = release
            .signature_file_url
            .as_deref()
            .ok_or(Error::MissingMetadata("signatureFileUrl"))?;
        let checksum_label = release
            .checksum_file_name
            .as_deref()
            .unwrap_or("checksumFileUrl");
        let sig_label = release
            .signature_file_name
            .as_deref()
            .unwrap_or("signatureFileUrl");
        let checksum = self.fetch_bytes(
            checksum_url,
            checksum_label,
            release.checksum_file_size_bytes,
        )?;
        let signature = self.fetch_bytes(sig_url, sig_label, release.signature_file_size_bytes)?;
        crate::verify_pgp_signature(&checksum, &signature, public_key)?;
        Ok(checksum)
    }

    #[cfg(feature = "pgp")]
    fn fetch_bytes(
        &self,
        url: &str,
        file_label: &str,
        expected_size: Option<u64>,
    ) -> Result<Vec<u8>, Error> {
        let limit = self.limits.max_metadata_bytes;
        let mut bytes = Vec::new();
        self.get_file(url)?
            .into_reader()
            .take(limit.saturating_add(1))
            .read_to_end(&mut bytes)
            .map_err(|e| self.http_error(e))?;
        if bytes.len() as u64 > limit {
            return Err(Error::TooLarge {
                file: file_label.to_owned(),
                limit,
            });
        }
        if let Some(expected) = expected_size
            && bytes.len() as u64 != expected
        {
            return Err(Error::SizeMismatch {
                file: file_label.to_owned(),
                expected,
                actual: bytes.len() as u64,
            });
        }
        Ok(bytes)
    }

    fn download_to(&self, release: &Release, file: std::fs::File) -> Result<(), Error> {
        let expected = release.archive_file_size_bytes;
        let mut reader = self.get_file(&release.archive_file_url)?.into_reader();
        let mut file = std::io::BufWriter::new(file);
        let mut hasher = Sha256::new();
        let mut size: u64 = 0;
        let mut buf = vec![0u8; 64 * 1024];
        loop {
            let n = reader.read(&mut buf).map_err(|e| self.http_error(e))?;
            if n == 0 {
                break;
            }
            size += n as u64;
            if size > expected {
                return Err(Error::TooLarge {
                    file: release.archive_file_name.clone(),
                    limit: expected,
                });
            }
            hasher.update(&buf[..n]);
            file.write_all(&buf[..n])?;
        }
        file.flush()?;
        if size != expected {
            return Err(Error::SizeMismatch {
                file: release.archive_file_name.clone(),
                expected,
                actual: size,
            });
        }
        release.check_sha256(&hex(&hasher.finalize()))
    }
}

fn agent(limits: &Limits) -> ureq::Agent {
    ureq::Agent::config_builder()
        .http_status_as_error(false)
        .timeout_connect(Some(limits.connect_timeout))
        .timeout_recv_response(Some(limits.response_timeout))
        .timeout_per_read(Some(limits.stall_timeout))
        .timeout_per_write(Some(limits.stall_timeout))
        .user_agent(concat!("nhs-trud/", env!("CARGO_PKG_VERSION")))
        .build()
        .into()
}

/// Create a new temporary file for a download of `name`.
fn create_part(dir: &Path, name: &str) -> std::io::Result<(PathBuf, std::fs::File)> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let process = std::process::id();
    loop {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let part = dir.join(format!("{name}.{process}-{n}.part"));
        match std::fs::File::create_new(&part) {
            // Left behind by an earlier process that had the same id.
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            result => return result.map(|file| (part, file)),
        }
    }
}
