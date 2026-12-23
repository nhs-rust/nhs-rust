//! The checksum files that TRUD signs.
//!
//! TRUD makes them with Microsoft's File Checksum Integrity Verifier (FCIV),
//! which writes MD5 and SHA-1 only, in base64:
//!
//! ```xml
//! <FCIV><FILE_ENTRY><name>a.zip</name><SHA1>qZk+NkcGgWq6PiVxeFDCbJzQ2J0=</SHA1></FILE_ENTRY></FCIV>
//! ```

use crate::Error;
use base64::{Engine, engine::general_purpose::STANDARD};
use md5::{Digest, Md5};
use serde::Deserialize;
use sha1::Sha1;
use std::io::Read;

#[derive(Deserialize)]
struct Fciv {
    #[serde(rename = "FILE_ENTRY", default)]
    entries: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
    name: String,
    #[serde(rename = "MD5")]
    md5: Option<String>,
    #[serde(rename = "SHA1")]
    sha1: Option<String>,
}

/// Check `archive` against the entry for `file_name` in an FCIV checksum file.
///
/// Every hash in the entry must match, and there must be at least one.
pub(crate) fn check(checksum: &[u8], file_name: &str, mut archive: impl Read) -> Result<(), Error> {
    let fciv: Fciv = quick_xml::de::from_reader(checksum)
        .map_err(|e| Error::ChecksumFile(format!("not an FCIV checksum file: {e}")))?;
    // FCIV can record a whole Windows path.
    let entry = fciv
        .entries
        .iter()
        .find(|e| e.name.trim().rsplit(['\\', '/']).next() == Some(file_name))
        .ok_or_else(|| Error::ChecksumFile(format!("no entry for {file_name:?}")))?;
    if entry.md5.is_none() && entry.sha1.is_none() {
        return Err(Error::ChecksumFile(format!("no hash for {file_name:?}")));
    }

    let (mut md5, mut sha1) = (Md5::new(), Sha1::new());
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = archive.read(&mut buf)?;
        if n == 0 {
            break;
        }
        md5.update(&buf[..n]);
        sha1.update(&buf[..n]);
    }
    let hashes = [
        ("MD5", &entry.md5, STANDARD.encode(md5.finalize())),
        ("SHA-1", &entry.sha1, STANDARD.encode(sha1.finalize())),
    ];
    for (algorithm, signed, actual) in hashes {
        if signed.as_deref().is_some_and(|s| s.trim() != actual) {
            return Err(Error::SignedChecksumMismatch {
                file: file_name.to_owned(),
                algorithm,
            });
        }
    }
    Ok(())
}
