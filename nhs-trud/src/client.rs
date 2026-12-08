//! The HTTP client.

use crate::{Error, Release, parse_releases, redact_url, sha256::hex};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The TRUD API base URL.
pub const DEFAULT_BASE_URL: &str = "https://isd.digital.nhs.uk/trud/api/v1";

/// A TRUD API client for one account's API key.
///
/// `Debug` does not show the key.
#[derive(Clone)]
pub struct Client {
    api_key: String,
    base_url: String,
    agent: ureq::Agent,
}

impl std::fmt::Debug for Client {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Client")
            .field("api_key", &"***")
            .field("base_url", &self.base_url)
            .finish_non_exhaustive()
    }
}

impl Client {
    /// A client for the TRUD API with this account's API key.
    pub fn new(api_key: impl Into<String>) -> Self {
        Self::with_base_url(api_key, DEFAULT_BASE_URL)
    }

    /// A client for another base URL, such as a local test server.
    pub fn with_base_url(api_key: impl Into<String>, base_url: impl Into<String>) -> Self {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .timeout_connect(Some(Duration::from_secs(30)))
            .user_agent(concat!("nhs-trud/", env!("CARGO_PKG_VERSION")))
            .build()
            .into();
        Self {
            api_key: api_key.into(),
            base_url: base_url.into().trim_end_matches('/').to_owned(),
            agent,
        }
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
        let s = if self.api_key.is_empty() {
            s.to_owned()
        } else {
            s.replace(&self.api_key, "***")
        };
        redact_url(&s)
    }

    fn get_releases(&self, item: u32, latest: bool) -> Result<Vec<Release>, Error> {
        let url = self.releases_url(item, latest);
        let mut response = self
            .agent
            .get(&url)
            .call()
            .map_err(|e| Error::Http(self.redact(&e.to_string())))?;
        let body = response
            .body_mut()
            .read_to_string()
            .map_err(|e| Error::Http(self.redact(&e.to_string())))?;
        let parsed = parse_releases(&body, Some(&self.api_key))?;
        Ok(parsed.releases)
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
    /// The file is written as `<name>.part` and renamed only after it
    /// verifies, so a failed or interrupted download never leaves a file under
    /// the final name. If the final file already exists and verifies, it is
    /// kept and not downloaded again.
    pub fn download(&self, release: &Release, dir: impl AsRef<Path>) -> Result<PathBuf, Error> {
        let dir = dir.as_ref();
        let name = release.safe_file_name()?;
        let path = dir.join(name);
        if path.is_file() && release.verify_file(&path).is_ok() {
            return Ok(path);
        }
        std::fs::create_dir_all(dir)?;
        let part = dir.join(format!("{name}.part"));
        let result = self.download_to(release, &part);
        match result {
            Ok(()) => {
                std::fs::rename(&part, &path)?;
                Ok(path)
            }
            Err(e) => {
                let _ = std::fs::remove_file(&part);
                Err(e)
            }
        }
    }

    fn download_to(&self, release: &Release, part: &Path) -> Result<(), Error> {
        let url = &release.archive_file_url;
        let mut response = self
            .agent
            .get(url)
            .call()
            .map_err(|e| Error::Http(self.redact(&e.to_string())))?;
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(Error::Download {
                status,
                url: self.redact(url),
            });
        }
        let mut reader = response.body_mut().as_reader();
        let mut file = std::io::BufWriter::new(std::fs::File::create(part)?);
        let mut hasher = Sha256::new();
        let mut size: u64 = 0;
        let mut buf = vec![0u8; 64 * 1024];
        loop {
            let n = reader
                .read(&mut buf)
                .map_err(|e| Error::Http(self.redact(&e.to_string())))?;
            if n == 0 {
                break;
            }
            hasher.update(&buf[..n]);
            file.write_all(&buf[..n])?;
            size += n as u64;
        }
        file.flush()?;
        if size != release.archive_file_size_bytes {
            return Err(Error::SizeMismatch {
                file: release.archive_file_name.clone(),
                expected: release.archive_file_size_bytes,
                actual: size,
            });
        }
        release.check_sha256(&hex(&hasher.finalize()))
    }
}
