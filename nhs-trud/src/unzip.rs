//! ZIP archive extraction for downloaded TRUD releases.

use crate::{Error, Limits};
use std::fs::File;
use std::io::{BufWriter, Read, Write};
use std::path::{Path, PathBuf};

/// Extract a downloaded TRUD `.zip` archive into `dir`, returning `dir`.
///
/// Rejects path traversal entries (`..`, rooted paths) and symlinks with
/// [`Error::UnsafeFileName`]. Nested `.zip` files at the top level (such as
/// dm+d's `f_gtin2_*.zip` sub-archive) are also extracted into matching
/// subdirectories, one level deep.
///
/// Stops with [`Error::TooLarge`] after the default
/// [`Limits::max_extracted_bytes`]; use [`unzip_with_limit`] to change that.
/// After an error, files already extracted are left in `dir`.
pub fn unzip(archive: impl AsRef<Path>, dir: impl AsRef<Path>) -> Result<PathBuf, Error> {
    unzip_with_limit(archive, dir, Limits::default().max_extracted_bytes)
}

/// Like [`unzip`], but writes at most `max_bytes` in total, counting the
/// contents of nested archives too.
pub fn unzip_with_limit(
    archive: impl AsRef<Path>,
    dir: impl AsRef<Path>,
    max_bytes: u64,
) -> Result<PathBuf, Error> {
    let archive = archive.as_ref();
    let dir = dir.as_ref();
    let mut budget = Budget {
        left: max_bytes,
        limit: max_bytes,
        file: archive
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned(),
    };
    extract_archive(archive, dir, true, &mut budget)?;
    Ok(dir.to_path_buf())
}

/// How many more bytes may be written.
struct Budget {
    left: u64,
    limit: u64,
    file: String,
}

impl Budget {
    fn copy(&mut self, mut from: impl Read, to: &mut impl Write) -> Result<(), Error> {
        self.left -= std::io::copy(&mut from.by_ref().take(self.left), to)?;
        // Probe for more data without writing the extra byte to disk.
        if self.left == 0 && from.read(&mut [0])? != 0 {
            return Err(Error::TooLarge {
                file: self.file.clone(),
                limit: self.limit,
            });
        }
        Ok(())
    }
}

fn extract_archive(
    archive: &Path,
    dir: &Path,
    extract_nested_zips: bool,
    budget: &mut Budget,
) -> Result<(), Error> {
    std::fs::create_dir_all(dir)?;
    let mut zip = zip::ZipArchive::new(File::open(archive)?).map_err(zip_error)?;
    let mut nested_zips = Vec::new();
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(zip_error)?;
        let name = entry.name().map_err(zip_error)?.into_owned();
        if entry.is_symlink() {
            return Err(Error::UnsafeFileName(name));
        }
        let Some(rel) = entry.enclosed_name() else {
            return Err(Error::UnsafeFileName(name));
        };
        if rel.as_os_str().is_empty() {
            return Err(Error::UnsafeFileName(name));
        }
        let out_path = dir.join(&rel);
        if entry.is_dir() {
            std::fs::create_dir_all(&out_path)?;
            continue;
        }
        if extract_nested_zips
            && out_path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("zip"))
        {
            nested_zips.push(nested_dir(&out_path).ok_or(Error::UnsafeFileName(name))?);
        }
        std::fs::create_dir_all(out_path.parent().unwrap_or(dir))?;
        let mut out = BufWriter::new(File::create(&out_path)?);
        budget.copy(&mut entry, &mut out)?;
        out.flush()?;
    }
    for (nested, mut nested_dir) in nested_zips {
        if nested_dir.is_file() {
            nested_dir.as_mut_os_string().push("_extracted");
        }
        extract_archive(&nested, &nested_dir, false, budget)?;
    }
    Ok(())
}

// Not a `From` impl, which would make `zip` part of the public API.
fn zip_error(error: zip::result::ZipError) -> Error {
    match error {
        zip::result::ZipError::Io(e) => Error::Io(e),
        e => Error::Zip(e.to_string()),
    }
}

/// A nested archive and the directory to extract it into, which is its path
/// without `.zip`.
///
/// `None` if that would not name a new directory beside the archive: the stem of
/// `...zip` is `..`, and Windows ignores dots and spaces at the end of a name.
fn nested_dir(archive: &Path) -> Option<(PathBuf, PathBuf)> {
    let stem = archive.file_stem()?.to_str()?;
    if stem.trim_matches(['.', ' ']).is_empty() {
        return None;
    }
    Some((archive.to_path_buf(), archive.with_file_name(stem)))
}

#[test]
fn zip_io_errors_preserve_the_original_kind() {
    use std::io::ErrorKind;
    let error = zip_error(zip::result::ZipError::Io(ErrorKind::TimedOut.into()));
    assert!(matches!(error, Error::Io(e) if e.kind() == ErrorKind::TimedOut));
}
