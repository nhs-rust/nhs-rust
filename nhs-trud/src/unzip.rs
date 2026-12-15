//! ZIP archive extraction for downloaded TRUD releases.

use crate::Error;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

/// Extract a downloaded TRUD `.zip` archive into `dir`, returning `dir`.
///
/// Rejects path traversal entries (`..`, rooted paths) and symlinks with
/// [`Error::UnsafeFileName`]. Nested `.zip` files at the top level (such as
/// dm+d's `f_gtin2_*.zip` sub-archive) are also extracted into matching
/// subdirectories, one level deep.
pub fn unzip(archive: impl AsRef<Path>, dir: impl AsRef<Path>) -> Result<PathBuf, Error> {
    let dir = dir.as_ref();
    extract_archive(archive.as_ref(), dir, true)?;
    Ok(dir.to_path_buf())
}

fn extract_archive(archive: &Path, dir: &Path, extract_nested_zips: bool) -> Result<(), Error> {
    std::fs::create_dir_all(dir)?;
    let mut zip = zip::ZipArchive::new(File::open(archive)?)?;
    let mut nested_zips = Vec::new();
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i)?;
        let name = entry.name()?.into_owned();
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
        } else {
            if let Some(parent) = out_path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let mut out = BufWriter::new(File::create(&out_path)?);
            std::io::copy(&mut entry, &mut out)?;
            out.flush()?;
            if extract_nested_zips
                && out_path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("zip"))
            {
                nested_zips.push(out_path);
            }
        }
    }
    for nested in nested_zips {
        let stem = nested
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("nested");
        let parent = nested.parent().unwrap_or(dir);
        let mut nested_dir = parent.join(stem);
        if nested_dir.is_file() {
            nested_dir = parent.join(format!("{stem}_extracted"));
        }
        extract_archive(&nested, &nested_dir, false)?;
    }
    Ok(())
}
