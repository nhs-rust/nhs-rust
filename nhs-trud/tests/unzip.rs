//! Archive extraction: where files may be written, and how much.

use nhs_trud::{Error, unzip, unzip_with_limit};
use std::io::{Cursor, Write};
use std::path::Path;
use zip::write::SimpleFileOptions;

pub(crate) fn zip_of(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut zw = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, body) in entries {
        zw.start_file(*name, SimpleFileOptions::default()).unwrap();
        zw.write_all(body).unwrap();
    }
    zw.finish().unwrap().into_inner()
}

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

#[test]
fn nested_archive_names_cannot_lead_out_of_the_directory() {
    let inner = zip_of(&[("escaped.xml", b"<X/>")]);
    // The part before ".zip" would name the nested directory.
    for name in ["...zip", "..zip", ".. .zip", " .zip", "sub/...zip"] {
        let parent = tempfile::tempdir().unwrap();
        let archive = parent.path().join("a.zip");
        std::fs::write(&archive, zip_of(&[(name, &inner)])).unwrap();
        let out = parent.path().join("x/out");
        let result = unzip(&archive, &out);
        assert!(
            matches!(&result, Err(Error::UnsafeFileName(n)) if n == name),
            "{name:?}: {result:?}"
        );
        assert_eq!(names(parent.path()), ["a.zip", "x"], "{name:?}");
        assert_eq!(names(&parent.path().join("x")), ["out"], "{name:?}");
        assert!(!out.join("escaped.xml").exists(), "{name:?}");
    }
}

#[test]
fn extraction_stops_at_the_limit() {
    let dir = tempfile::tempdir().unwrap();
    let archive = dir.path().join("a.zip");
    let inner = zip_of(&[("c.xml", &[b' '; 1000])]);
    std::fs::write(
        &archive,
        zip_of(&[("a.xml", &[b' '; 1000]), ("b.zip", &inner)]),
    )
    .unwrap();
    // Both files, plus the nested archive itself.
    let total = 2000 + inner.len() as u64;

    let out = dir.path().join("enough");
    unzip_with_limit(&archive, &out, total).unwrap();
    assert_eq!(std::fs::read(out.join("b/c.xml")).unwrap().len(), 1000);

    for limit in [0, 999, total - 1] {
        let out = dir.path().join(limit.to_string());
        let result = unzip_with_limit(&archive, &out, limit);
        let written: u64 = ["a.xml", "b.zip", "b/c.xml"]
            .iter()
            .filter_map(|name| std::fs::metadata(out.join(name)).ok())
            .map(|meta| meta.len())
            .sum();
        assert_eq!(written, limit);
        assert!(
            matches!(&result, Err(Error::TooLarge { file, limit: l }) if file == "a.zip" && *l == limit),
            "{limit}: {result:?}"
        );
    }
}

#[test]
fn directories_are_made_and_nameless_entries_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    let archive = dir.path().join("a.zip");
    let mut zw = zip::ZipWriter::new(Cursor::new(Vec::new()));
    zw.add_directory("empty/inside", SimpleFileOptions::default())
        .unwrap();
    std::fs::write(&archive, zw.finish().unwrap().into_inner()).unwrap();
    let out = dir.path().join("out");
    unzip(&archive, &out).unwrap();
    assert!(out.join("empty/inside").is_dir());

    for name in [".", "./", "a/.."] {
        std::fs::write(&archive, zip_of(&[(name, b"x")])).unwrap();
        let result = unzip(&archive, dir.path().join("nameless"));
        assert!(
            matches!(result, Err(Error::UnsafeFileName(_))),
            "{name:?}: {result:?}"
        );
    }
}

#[test]
fn archives_that_cannot_be_read_are_errors() {
    let dir = tempfile::tempdir().unwrap();
    let archive = dir.path().join("a.zip");
    std::fs::write(&archive, "<html>Sorry</html>").unwrap();
    let result = unzip(&archive, dir.path().join("out"));
    assert!(matches!(&result, Err(Error::Zip(_))), "{result:?}");
    let error = result.unwrap_err();
    let cause = std::error::Error::source(&error).unwrap();
    assert!(cause.is::<zip::result::ZipError>());

    let result = unzip(dir.path().join("missing.zip"), dir.path().join("out"));
    assert!(matches!(&result, Err(Error::Io(_))), "{result:?}");
}
