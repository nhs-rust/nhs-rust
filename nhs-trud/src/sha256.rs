//! SHA-256 helpers.

use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::Path;

/// Uppercase hex SHA-256 of bytes, the form TRUD uses for `archiveFileSha256`.
///
/// ```
/// assert_eq!(
///     nhs_trud::sha256_hex(b"abc"),
///     "BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD"
/// );
/// ```
pub fn sha256_hex(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

/// Uppercase hex SHA-256 of everything a reader yields.
pub fn sha256_reader<R: Read>(mut reader: R) -> std::io::Result<String> {
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex(&hasher.finalize()))
}

/// Uppercase hex SHA-256 of a file.
pub fn sha256_file(path: impl AsRef<Path>) -> std::io::Result<String> {
    sha256_reader(std::fs::File::open(path)?)
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789ABCDEF";
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push(DIGITS[(b >> 4) as usize] as char);
        s.push(DIGITS[(b & 0xf) as usize] as char);
    }
    s
}
