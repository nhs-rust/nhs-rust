//! Offline tests: the documented sample responses, and a loopback HTTP server.

use nhs_trud::*;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::Arc;

const OK: &str = include_str!("fixtures/releases-ok.json");
const EMPTY: &str = r#"{"apiVersion":"1","httpStatus":200,"message":"OK","releases":[]}"#;
const INVALID_KEY: &str = include_str!("fixtures/error-invalid-key.json");
const INVALID_ITEM: &str = include_str!("fixtures/error-invalid-item.json");
const NOT_SUBSCRIBED: &str = include_str!("fixtures/error-not-subscribed.json");

#[test]
fn parses_documented_release_list() {
    let r = parse_releases(OK, None).unwrap();
    assert_eq!(r.api_version, "1");
    assert_eq!(r.http_status, 200);
    assert_eq!(r.message, "OK");
    let rel = &r.releases[0];
    assert_eq!(rel.id, "nhs_odsweekly_5.2.0_20250508000001.zip");
    assert_eq!(rel.name, "Release 5.2.0");
    assert_eq!(rel.release_date.to_string(), "2025-05-08");
    assert_eq!(
        rel.archive_file_name,
        "nhs_odsweekly_5.2.0_20250508000001.zip"
    );
    assert_eq!(rel.archive_file_size_bytes, 12_728_891);
    assert_eq!(
        rel.archive_file_sha256,
        "285354105EA8ED362CDD5E517DC687266DB6188B1B80133D2C55AE730A508159"
    );
    assert_eq!(
        rel.archive_file_last_modified_timestamp
            .unwrap()
            .to_string(),
        "2025-05-07T08:51:21Z"
    );
    assert_eq!(rel.checksum_file_size_bytes, Some(187));
    assert_eq!(
        rel.signature_file_name.as_deref(),
        Some("trud_nhs_odsweekly_5.2.0_20250508000001.sig")
    );
    assert_eq!(
        rel.public_key_file_name.as_deref(),
        Some("trud-public-key-2013-04-01.pgp")
    );
    assert_eq!(rel.public_key_id, Some(6));
}

#[test]
fn documented_errors_become_api_errors() {
    match parse_releases(INVALID_KEY, None) {
        Err(Error::Api {
            status: 400,
            message,
        }) => assert_eq!(message, "BAD REQUEST"),
        other => panic!("{other:?}"),
    }
    for json in [INVALID_ITEM, NOT_SUBSCRIBED] {
        match parse_releases(json, Some("deadc0de")) {
            Err(Error::Api {
                status: 404,
                message,
            }) => {
                assert!(message.starts_with("NOT FOUND: No releases found for API key ***, item "));
                assert!(!message.contains("deadc0de"));
            }
            other => panic!("{other:?}"),
        }
    }
}

#[test]
fn debug_redacts_api_key() {
    let r = parse_releases(OK, None).unwrap();
    let debug = format!("{:?}", r.releases[0]);
    assert!(!debug.contains("deadc0de"), "{debug}");
    assert!(debug.contains("/keys/***/content/items/58/"));
    let client = format!("{:?}", Client::new("deadc0de"));
    assert!(!client.contains("deadc0de"), "{client}");
    assert!(client.contains(DEFAULT_BASE_URL));
    assert!(client.contains("***"));
    let custom = Client::with_base_url("deadc0de", "https://example.test/keys/deadc0de");
    assert!(!format!("{custom:?}").contains("deadc0de"));
}

#[test]
fn redact_url_handles_query_and_end() {
    assert_eq!(
        redact_url("https://x/keys/abc?latest"),
        "https://x/keys/***?latest"
    );
    assert_eq!(redact_url("https://x/keys/abc"), "https://x/keys/***");
    assert_eq!(redact_url("https://x/no-key"), "https://x/no-key");
    assert_eq!(
        redact_url("/keys/one/items/keys/two#part"),
        "/keys/***/items/keys/***#part"
    );
}

#[test]
fn sha256_helpers() {
    assert_eq!(
        sha256_hex(b""),
        "E3B0C44298FC1C149AFBF4C8996FB92427AE41E4649B934CA495991B7852B855"
    );
    assert_eq!(sha256_reader(&b"abc"[..]).unwrap(), sha256_hex(b"abc"));
}

// ---------- loopback server ----------

/// Serve canned responses on 127.0.0.1. Each route is (path prefix, status, body).
/// Returns the base URL and a log of request paths.
pub(crate) fn serve(
    routes: Vec<(String, u16, Vec<u8>)>,
) -> (String, Arc<std::sync::Mutex<Vec<String>>>) {
    serve_with_length_adjustment(routes, 0)
}

// A positive adjustment simulates an interrupted response body.
fn serve_with_length_adjustment(
    routes: Vec<(String, u16, Vec<u8>)>,
    extra_bytes: usize,
) -> (String, Arc<std::sync::Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let log = Arc::new(std::sync::Mutex::new(Vec::new()));
    let log2 = log.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            let path = line.split_whitespace().nth(1).unwrap_or("").to_owned();
            loop {
                let mut h = String::new();
                if reader.read_line(&mut h).unwrap() == 0 || h == "\r\n" {
                    break;
                }
            }
            log2.lock().unwrap().push(path.clone());
            let (status, body) = routes
                .iter()
                .find(|(p, _, _)| path.starts_with(p.as_str()))
                .map(|(_, s, b)| (*s, b.clone()))
                .unwrap_or((404, b"not found".to_vec()));
            let head = format!(
                "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len() + extra_bytes
            );
            let _ = stream.write_all(head.as_bytes());
            let _ = stream.write_all(&body);
        }
    });
    (base, log)
}

pub(crate) fn release_for(base: &str, name: &str, body: &[u8]) -> Release {
    let mut r = parse_releases(OK, None).unwrap().releases.remove(0);
    r.archive_file_url = format!("{base}/download/api/v1/keys/k3y/content/items/24/{name}");
    r.archive_file_name = name.to_owned();
    r.archive_file_size_bytes = body.len() as u64;
    r.archive_file_sha256 = sha256_hex(body);
    r
}

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("nhs-trud-test-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("unrelated.zip.123-0.part"), b"keep").unwrap();
    d
}

fn assert_no_new_parts(dir: &std::path::Path) {
    assert_eq!(crate::client::part_files(dir), 1);
    assert_eq!(
        std::fs::read(dir.join("unrelated.zip.123-0.part")).unwrap(),
        b"keep"
    );
}

#[test]
fn lists_releases_from_server() {
    let (base, log) = serve(vec![
        (
            "/trud/api/v1/keys/k3y/items/24/releases".into(),
            200,
            OK.as_bytes().to_vec(),
        ),
        (
            "/trud/api/v1/keys/k3y/items/999/releases".into(),
            404,
            INVALID_ITEM.as_bytes().to_vec(),
        ),
    ]);
    let client = Client::with_base_url("k3y", format!("{base}/trud/api/v1"));
    assert_eq!(client.releases(24).unwrap().len(), 1);
    assert_eq!(client.latest_release(24).unwrap().name, "Release 5.2.0");
    assert!(matches!(
        client.releases(999),
        Err(Error::Api { status: 404, .. })
    ));
    let log = log.lock().unwrap();
    assert!(log.contains(&"/trud/api/v1/keys/k3y/items/24/releases".to_owned()));
    assert!(log.contains(&"/trud/api/v1/keys/k3y/items/24/releases?latest".to_owned()));
}

#[test]
fn release_list_rejects_http_errors_even_with_a_success_body() {
    for body in [EMPTY, OK] {
        let (base, _) = serve(vec![("/".into(), 503, body.as_bytes().to_vec())]);
        let client = Client::with_base_url("k3y", base);
        for error in [
            client.releases(24).unwrap_err(),
            client.latest_release(24).unwrap_err(),
        ] {
            assert!(matches!(
                error,
                Error::UnexpectedResponse { status: 503, .. }
            ));
        }
    }
}

#[test]
fn release_list_requires_an_array_on_success() {
    for body in [
        r#"{"apiVersion":"1","httpStatus":200,"message":"OK"}"#,
        r#"{"apiVersion":"1","httpStatus":200,"message":"OK","releases":null}"#,
    ] {
        assert!(matches!(parse_releases(body, None), Err(Error::Json(_))));
        assert!(serde_json::from_str::<ReleasesResponse>(body).is_err());
        let (base, _) = serve(vec![("/".into(), 200, body.as_bytes().to_vec())]);
        let client = Client::with_base_url("k3y", base);
        for error in [
            client.releases(24).unwrap_err(),
            client.latest_release(24).unwrap_err(),
        ] {
            assert!(matches!(
                error,
                Error::UnexpectedResponse { status: 200, .. }
            ));
        }
    }
}

#[test]
fn release_list_distinguishes_empty_success_from_api_errors() {
    let (base, _) = serve(vec![("/".into(), 200, EMPTY.as_bytes().to_vec())]);
    let client = Client::with_base_url("k3y", base);
    assert!(client.releases(24).unwrap().is_empty());
    assert!(matches!(
        client.latest_release(24),
        Err(Error::NoReleases(24))
    ));

    for status in [200, 404] {
        let (base, _) = serve(vec![("/".into(), status, INVALID_ITEM.as_bytes().to_vec())]);
        let client = Client::with_base_url("deadc0de", base);
        for error in [
            client.releases(24).unwrap_err(),
            client.latest_release(24).unwrap_err(),
        ] {
            assert!(matches!(error, Error::Api { status: 404, .. }));
            assert!(!format!("{error:?} {error}").contains("deadc0de"));
            assert!(std::error::Error::source(&error).is_none());
        }
    }
}

#[test]
fn downloads_and_verifies() {
    let body = b"PK fake dm+d archive bytes".to_vec();
    let (base, log) = serve(vec![("/download/".into(), 200, body.clone())]);
    let client = Client::with_base_url("k3y", format!("{base}/trud/api/v1"));
    let release = release_for(&base, "nhsbsa_dmd_test.zip", &body);
    let dir = temp_dir("ok");
    let path = client.download(&release, &dir).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), body);
    assert_no_new_parts(&dir);
    release.verify_file(&path).unwrap();
    // A second download finds the verified file and skips the request.
    client.download(&release, &dir).unwrap();
    assert_eq!(log.lock().unwrap().len(), 1);
    // A cached file needs both a matching size and a matching digest.
    std::fs::write(&path, b"short").unwrap();
    assert!(matches!(
        release.verify_file(&path),
        Err(Error::SizeMismatch { actual: 5, .. })
    ));
    std::fs::write(&path, vec![0; body.len()]).unwrap();
    assert!(matches!(
        release.verify_file(&path),
        Err(Error::ChecksumMismatch { .. })
    ));
    assert_eq!(client.download(&release, &dir).unwrap(), path);
    assert_eq!(std::fs::read(&path).unwrap(), body);
    assert_eq!(log.lock().unwrap().len(), 2);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn checksum_mismatch_leaves_no_file() {
    let body = b"tampered".to_vec();
    let (base, _) = serve(vec![("/download/".into(), 200, body.clone())]);
    let client = Client::with_base_url("k3y", format!("{base}/trud/api/v1"));
    let mut release = release_for(&base, "bad.zip", &body);
    release.archive_file_sha256 = sha256_hex(b"original");
    let dir = temp_dir("bad");
    match client.download(&release, &dir) {
        Err(Error::ChecksumMismatch {
            expected, actual, ..
        }) => {
            assert_eq!(expected, sha256_hex(b"original"));
            assert_eq!(actual, sha256_hex(&body));
        }
        other => panic!("{other:?}"),
    }
    assert!(!dir.join("bad.zip").exists());
    assert_no_new_parts(&dir);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn size_mismatch_and_http_errors() {
    let body = b"short".to_vec();
    let (base, _) = serve(vec![(
        "/download/api/v1/keys/k3y/content/items/24/short.zip".into(),
        200,
        body.clone(),
    )]);
    let client = Client::with_base_url("k3y", format!("{base}/trud/api/v1"));
    let mut release = release_for(&base, "short.zip", &body);
    release.archive_file_size_bytes += 1;
    let dir = temp_dir("size");
    assert!(matches!(
        client.download(&release, &dir),
        Err(Error::SizeMismatch { .. })
    ));
    assert_no_new_parts(&dir);
    let missing = release_for(&base, "missing.zip", &body);
    match client.download(&missing, &dir) {
        Err(Error::Download { status: 404, url }) => {
            assert!(!url.contains("k3y"), "{url}");
            assert!(url.contains("/keys/***/"));
        }
        other => panic!("{other:?}"),
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn rejects_unsafe_file_names() {
    let client = Client::new("k3y");
    let mut release = parse_releases(OK, None).unwrap().releases.remove(0);
    // Nothing listens here, so a name that gets through asks nobody else.
    release.archive_file_url = "http://127.0.0.1:1/release.zip".to_owned();
    for bad in [
        "../evil.zip",
        "a/b.zip",
        "a\\b.zip",
        ".hidden",
        "",
        "C:evil.zip",
        "a.zip:b",
    ] {
        release.archive_file_name = bad.to_owned();
        assert!(
            matches!(
                client.download(&release, std::env::temp_dir()),
                Err(Error::UnsafeFileName(_))
            ),
            "{bad}"
        );
    }
}

#[test]
fn errors_redact_keys_in_malformed_responses_and_leave_empty_keys_alone() {
    let malformed = OK.replace("12728891", r#""deadc0de""#);
    let error = parse_releases(&malformed, Some("deadc0de")).unwrap_err();
    assert!(matches!(error, Error::Json(_)));
    assert!(!format!("{error:?} {error}").contains("deadc0de"));
    let source = std::error::Error::source(&error).unwrap();
    assert!(!format!("{source:?} {source}").contains("deadc0de"));

    let json_error = parse_releases("{", None).unwrap_err();
    assert!(matches!(json_error, Error::Json(e) if e.is_eof()));

    let error = parse_releases(INVALID_KEY, Some("")).unwrap_err();
    assert!(matches!(error, Error::Api { message, .. } if message == "BAD REQUEST"));

    let url = INVALID_KEY.replace("BAD REQUEST", "/keys/deadc0de/items");
    let error = parse_releases(&url, None).unwrap_err();
    assert!(matches!(error, Error::Api { message, .. } if message == "/keys/***/items"));
}

#[test]
fn transport_errors_hide_keys_and_leave_no_partial_downloads() {
    let (truncated, _) =
        serve_with_length_adjustment(vec![("/".into(), 200, b"partial".to_vec())], 10);
    for base in ["http://invalid host", &truncated] {
        let client = Client::with_base_url("k3y", base);
        let release = release_for(base, "partial.zip", b"complete");
        let dir = temp_dir("interrupted");
        let errors = [
            client.releases(24).unwrap_err(),
            client.download(&release, &dir).unwrap_err(),
        ];
        for error in errors {
            assert!(matches!(error, Error::Http(_)), "{error:?}");
            assert!(!format!("{error:?}").contains("k3y"));
        }
        assert!(!dir.join("partial.zip").exists());
        assert_no_new_parts(&dir);
        std::fs::remove_dir_all(dir).unwrap();
    }
}

#[path = "../examples/download_dmd/check.rs"]
pub(crate) mod dmd_check;

pub(crate) const DMD_COUNTS: &str =
    "VTMs 2\nVMPs 1\nAMPs 1\nVMPPs 1\nAMPPs 1\ningredients 1\nGTIN packs 1";

#[test]
fn parses_extracted_dm_d_without_a_client() {
    let release =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../nhs-dmd/tests/fixtures/release");
    assert_eq!(dmd_check::directory(&release).unwrap(), DMD_COUNTS);
    let dir = tempfile::tempdir().unwrap();
    assert!(matches!(
        dmd_check::directory(dir.path()),
        Err(nhs_dmd::Error::MissingFile(nhs_dmd::FileKind::Vtm))
    ));
    for entry in std::fs::read_dir(release).unwrap() {
        let path = entry.unwrap().path();
        if path.is_file()
            && nhs_dmd::FileKind::detect(&path).unwrap() != Some(nhs_dmd::FileKind::Gtin)
        {
            std::fs::copy(&path, dir.path().join(path.file_name().unwrap())).unwrap();
        }
    }
    assert_eq!(
        dmd_check::directory(dir.path()).unwrap(),
        DMD_COUNTS.replace("GTIN packs 1", "GTIN packs file absent")
    );
}

#[test]
fn example_rejects_invalid_archive_before_parsing() {
    let (base, _) = serve(vec![(
        "/download/api/v1/keys/k3y/content/items/24/a.zip".into(),
        200,
        b"bad".to_vec(),
    )]);
    let client = Client::with_base_url("k3y", &base);
    let release = release_for(&base, "a.zip", b"abc");
    let dir = tempfile::tempdir().unwrap();
    let error = dmd_check::download(&client, &release, dir.path()).unwrap_err();
    assert!(matches!(
        error.downcast_ref::<Error>(),
        Some(Error::ChecksumMismatch { .. })
    ));
    assert!(!dir.path().join("a.zip").exists());
}

#[cfg(feature = "unzip")]
pub(crate) fn dmd_archive() -> Vec<u8> {
    use std::io::{Cursor, Write};
    use zip::write::SimpleFileOptions;

    let dmd_dir = std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../nhs-dmd/tests/fixtures/release"
    ));

    // Build nested f_gtin2_0011226.zip first, matching real weekly dm+d layout.
    let mut gtin_buf = Cursor::new(Vec::new());
    {
        let mut zw = zip::ZipWriter::new(&mut gtin_buf);
        zw.start_file("f_gtin2_0011226.xml", SimpleFileOptions::default())
            .unwrap();
        zw.write_all(&std::fs::read(dmd_dir.join("f_gtin2_0011226.xml")).unwrap())
            .unwrap();
        zw.finish().unwrap();
    }

    let mut outer_buf = Cursor::new(Vec::new());
    {
        let mut zw = zip::ZipWriter::new(&mut outer_buf);
        for name in [
            "f_vtm2_3011226.xml",
            "f_vmp2_3011226.xml",
            "f_amp2_3011226.xml",
            "f_vmpp2_3011226.xml",
            "f_ampp2_3011226.xml",
            "f_ingredient2_3011226.xml",
            "f_lookup2_3011226.xml",
        ] {
            zw.start_file(name, SimpleFileOptions::default()).unwrap();
            zw.write_all(&std::fs::read(dmd_dir.join(name)).unwrap())
                .unwrap();
        }
        zw.start_file("f_gtin2_0011226.zip", SimpleFileOptions::default())
            .unwrap();
        zw.write_all(&gtin_buf.into_inner()).unwrap();
        zw.finish().unwrap();
    }
    outer_buf.into_inner()
}

#[cfg(feature = "unzip")]
#[test]
fn downloads_unzips_nested_gtin_and_parses_dmd_release() {
    let archive_bytes = dmd_archive();

    let (base, _) = serve(vec![(
        "/download/api/v1/keys/k3y/content/items/24/nhsbsa_dmd_test.zip".into(),
        200,
        archive_bytes.clone(),
    )]);
    let client = Client::with_base_url("k3y", format!("{base}/trud/api/v1"));
    let release = release_for(&base, "nhsbsa_dmd_test.zip", &archive_bytes);
    let dir = tempfile::tempdir().unwrap();
    let extracted = client.download_and_unzip(&release, dir.path()).unwrap();
    assert_eq!(extracted, dir.path().join("nhsbsa_dmd_test"));

    let archive = dir.path().join("nhsbsa_dmd_test.zip");
    assert_eq!(
        dmd_check::archive(&archive, dir.path()).unwrap(),
        DMD_COUNTS
    );

    // A subsequent incomplete archive must fail even beside a complete
    // extraction. The temporary directory is removed on both paths.
    let empty = dir.path().join("empty.zip");
    zip::ZipWriter::new(std::fs::File::create(&empty).unwrap())
        .finish()
        .unwrap();
    let error = dmd_check::archive(&empty, dir.path()).unwrap_err();
    assert!(matches!(
        error.downcast_ref::<nhs_dmd::Error>(),
        Some(nhs_dmd::Error::MissingFile(nhs_dmd::FileKind::Vtm))
    ));
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 3);

    let dmd = nhs_dmd::Release::from_dir(&extracted).unwrap();
    assert!(!dmd.vtm.items.is_empty());
    assert!(dmd.gtin.is_some());
}

#[cfg(feature = "unzip")]
#[test]
fn unzip_rejects_path_traversal_and_symlinks() {
    use std::io::{Cursor, Write};
    use zip::write::SimpleFileOptions;

    let parent = tempfile::tempdir().unwrap();
    let out_dir = parent.path().join("out");

    // Path traversal entry.
    let traversal_zip = parent.path().join("traversal.zip");
    {
        let mut buf = Cursor::new(Vec::new());
        let mut zw = zip::ZipWriter::new(&mut buf);
        zw.start_file("../evil.xml", SimpleFileOptions::default())
            .unwrap();
        zw.write_all(b"<EVIL/>").unwrap();
        zw.finish().unwrap();
        std::fs::write(&traversal_zip, buf.into_inner()).unwrap();
    }
    assert!(matches!(
        nhs_trud::unzip(&traversal_zip, &out_dir),
        Err(Error::UnsafeFileName(name)) if name == "../evil.xml"
    ));
    assert!(!parent.path().join("evil.xml").exists());

    // Symlink entry.
    let symlink_zip = parent.path().join("symlink.zip");
    {
        let mut buf = Cursor::new(Vec::new());
        let mut zw = zip::ZipWriter::new(&mut buf);
        zw.add_symlink("link.xml", "/etc/passwd", SimpleFileOptions::default())
            .unwrap();
        zw.finish().unwrap();
        std::fs::write(&symlink_zip, buf.into_inner()).unwrap();
    }
    assert!(matches!(
        nhs_trud::unzip(&symlink_zip, &out_dir),
        Err(Error::UnsafeFileName(name)) if name == "link.xml"
    ));
}

#[cfg(feature = "unzip")]
#[test]
fn download_and_unzip_handles_extensionless_archives_and_one_nested_level() {
    use std::io::{Cursor, Write};
    use zip::write::SimpleFileOptions;

    // Second-level zip contains invalid bytes to prove unzip stops after one nested level.
    let mut inner_buf = Cursor::new(Vec::new());
    {
        let mut zw = zip::ZipWriter::new(&mut inner_buf);
        zw.start_file("sub.xml", SimpleFileOptions::default())
            .unwrap();
        zw.write_all(b"<SUB/>").unwrap();
        zw.start_file("deeper.zip", SimpleFileOptions::default())
            .unwrap();
        zw.write_all(b"not-a-zip").unwrap();
        zw.finish().unwrap();
    }

    let mut outer_buf = Cursor::new(Vec::new());
    {
        let mut zw = zip::ZipWriter::new(&mut outer_buf);
        zw.start_file("sub", SimpleFileOptions::default()).unwrap();
        zw.write_all(b"blocker-file").unwrap();
        zw.start_file("sub.zip", SimpleFileOptions::default())
            .unwrap();
        zw.write_all(&inner_buf.into_inner()).unwrap();
        zw.finish().unwrap();
    }
    let archive_bytes = outer_buf.into_inner();

    let (base, _) = serve(vec![(
        "/download/api/v1/keys/k3y/content/items/24/dmd_bundle".into(),
        200,
        archive_bytes.clone(),
    )]);
    let client = Client::with_base_url("k3y", format!("{base}/trud/api/v1"));
    let release = release_for(&base, "dmd_bundle", &archive_bytes);
    let dir = tempfile::tempdir().unwrap();
    let extracted = client.download_and_unzip(&release, dir.path()).unwrap();
    assert_eq!(extracted, dir.path().join("dmd_bundle_extracted"));
    assert_eq!(
        std::fs::read(extracted.join("sub")).unwrap(),
        b"blocker-file"
    );
    assert_eq!(
        std::fs::read(extracted.join("sub_extracted/sub.xml")).unwrap(),
        b"<SUB/>"
    );
    assert!(!extracted.join("sub_extracted/deeper").exists());
}

#[cfg(feature = "pgp")]
fn make_test_pgp_key(with_signing_subkey: bool) -> pgp::composed::SignedSecretKey {
    use pgp::composed::{KeyType, SecretKeyParamsBuilder, SubkeyParamsBuilder};

    let mut builder = SecretKeyParamsBuilder::default();
    builder
        .key_type(KeyType::Ed25519Legacy)
        .can_certify(true)
        .can_sign(true)
        .primary_user_id("TRUD Test <trud@example.test>".to_owned());
    if with_signing_subkey {
        let sub = SubkeyParamsBuilder::default()
            .key_type(KeyType::Ed25519Legacy)
            .can_sign(true)
            .build()
            .unwrap();
        builder.subkey(sub);
    }
    let params = builder.build().unwrap();
    params.generate(&mut rand::rng()).unwrap()
}

#[cfg(feature = "pgp")]
#[test]
fn rejects_revoked_unbound_and_non_signing_pgp_keys() {
    use pgp::composed::{DetachedSignature, KeyType, SecretKeyParamsBuilder, SubkeyParamsBuilder};
    use pgp::crypto::hash::HashAlgorithm;
    use pgp::packet::{SignatureConfig, SignatureType, Subpacket, SubpacketData};
    use pgp::ser::Serialize;
    use pgp::types::{KeyDetails, Password, Timestamp};

    let checksum = b"<FileHash><file>nhs.zip</file></FileHash>";
    let primary_sec = make_test_pgp_key(false);
    let primary_sig = DetachedSignature::sign_binary_data(
        &mut rand::rng(),
        &primary_sec.primary_key,
        &Password::empty(),
        HashAlgorithm::Sha256,
        &checksum[..],
    )
    .unwrap()
    .to_bytes()
    .unwrap();

    let sub_sec = make_test_pgp_key(true);
    let sub_sig = DetachedSignature::sign_binary_data(
        &mut rand::rng(),
        &sub_sec.secret_subkeys[0].key,
        &Password::empty(),
        HashAlgorithm::Sha256,
        &checksum[..],
    )
    .unwrap()
    .to_bytes()
    .unwrap();

    // 1. Forged/unbound subkey attached to an unrelated primary key fails binding check.
    let mut forged_cert = primary_sec.to_public_key();
    forged_cert
        .public_subkeys
        .push(sub_sec.to_public_key().public_subkeys[0].clone());
    let forged_pub = forged_cert.to_bytes().unwrap();
    assert!(matches!(
        nhs_trud::verify_pgp_signature(checksum, &sub_sig, &forged_pub),
        Err(Error::Pgp(_))
    ));

    // 2. Revoked primary key is rejected even with a valid data signature.
    let mut revoked_primary = primary_sec.to_public_key();
    let mut rev_cfg = SignatureConfig::from_key(
        &mut rand::rng(),
        &primary_sec.primary_key,
        SignatureType::KeyRevocation,
    )
    .unwrap();
    rev_cfg
        .hashed_subpackets
        .push(Subpacket::regular(SubpacketData::SignatureCreationTime(Timestamp::now())).unwrap());
    rev_cfg.hashed_subpackets.push(
        Subpacket::regular(SubpacketData::IssuerFingerprint(
            primary_sec.primary_key.fingerprint(),
        ))
        .unwrap(),
    );
    let rev_sig = rev_cfg
        .sign_key(
            &primary_sec.primary_key,
            &Password::empty(),
            primary_sec.primary_key.public_key(),
        )
        .unwrap();
    revoked_primary.details.revocation_signatures.push(rev_sig);
    let revoked_primary_pub = revoked_primary.to_bytes().unwrap();
    assert!(matches!(
        nhs_trud::verify_pgp_signature(checksum, &primary_sig, &revoked_primary_pub),
        Err(Error::Pgp(_))
    ));

    // 3. Revoked signing subkey is rejected.
    let mut revoked_sub = sub_sec.to_public_key();
    let mut sub_rev_cfg = SignatureConfig::from_key(
        &mut rand::rng(),
        &sub_sec.primary_key,
        SignatureType::SubkeyRevocation,
    )
    .unwrap();
    sub_rev_cfg
        .hashed_subpackets
        .push(Subpacket::regular(SubpacketData::SignatureCreationTime(Timestamp::now())).unwrap());
    sub_rev_cfg.hashed_subpackets.push(
        Subpacket::regular(SubpacketData::IssuerFingerprint(
            sub_sec.primary_key.fingerprint(),
        ))
        .unwrap(),
    );
    let sub_rev_sig = sub_rev_cfg
        .sign_subkey_binding(
            &sub_sec.primary_key,
            sub_sec.primary_key.public_key(),
            &Password::empty(),
            &revoked_sub.public_subkeys[0].key,
        )
        .unwrap();
    revoked_sub.public_subkeys[0].signatures.push(sub_rev_sig);
    let revoked_sub_pub = revoked_sub.to_bytes().unwrap();
    assert!(matches!(
        nhs_trud::verify_pgp_signature(checksum, &sub_sig, &revoked_sub_pub),
        Err(Error::Pgp(_))
    ));

    // 4. Non-signing subkey (authentication-only) cannot verify data signatures.
    let mut auth_builder = SecretKeyParamsBuilder::default();
    auth_builder
        .key_type(KeyType::Ed25519Legacy)
        .can_certify(true)
        .can_sign(true)
        .primary_user_id("TRUD Auth Test <trud@example.test>".to_owned())
        .subkey(
            SubkeyParamsBuilder::default()
                .key_type(KeyType::Ed25519Legacy)
                .can_sign(false)
                .can_authenticate(true)
                .build()
                .unwrap(),
        );
    let auth_sec = auth_builder
        .build()
        .unwrap()
        .generate(&mut rand::rng())
        .unwrap();
    let auth_pub = auth_sec.to_public_key().to_bytes().unwrap();
    let auth_sig = DetachedSignature::sign_binary_data(
        &mut rand::rng(),
        &auth_sec.secret_subkeys[0].key,
        &Password::empty(),
        HashAlgorithm::Sha256,
        &checksum[..],
    )
    .unwrap()
    .to_bytes()
    .unwrap();
    assert!(matches!(
        nhs_trud::verify_pgp_signature(checksum, &auth_sig, &auth_pub),
        Err(Error::Pgp(_))
    ));
}

#[cfg(feature = "pgp")]
#[test]
fn verifies_armored_primary_and_binary_subkey_pgp_signatures() {
    use pgp::composed::{ArmorOptions, DetachedSignature};
    use pgp::crypto::hash::HashAlgorithm;
    use pgp::ser::Serialize;
    use pgp::types::Password;

    let checksum = b"<FileHash><file>nhs.zip</file></FileHash>";

    // 1. Primary key, ASCII-armored public key and detached .asc signature.
    let primary_sec = make_test_pgp_key(false);
    let primary_pub = primary_sec
        .to_public_key()
        .to_armored_bytes(ArmorOptions::default())
        .unwrap();
    let primary_sig = DetachedSignature::sign_binary_data(
        &mut rand::rng(),
        &primary_sec.primary_key,
        &Password::empty(),
        HashAlgorithm::Sha256,
        &checksum[..],
    )
    .unwrap()
    .to_armored_bytes(ArmorOptions::default())
    .unwrap();
    nhs_trud::verify_pgp_signature(checksum, &primary_sig, &primary_pub).unwrap();
    assert!(matches!(
        nhs_trud::verify_pgp_signature(b"tampered", &primary_sig, &primary_pub),
        Err(Error::Pgp(_))
    ));
    assert!(matches!(
        nhs_trud::verify_pgp_signature(checksum, b"bad sig", &primary_pub),
        Err(Error::Pgp(_))
    ));
    assert!(matches!(
        nhs_trud::verify_pgp_signature(checksum, &primary_sig, b"bad key"),
        Err(Error::Pgp(_))
    ));

    // 2. Bound signing subkey, binary OpenPGP public key and detached .sig signature.
    let sub_sec = make_test_pgp_key(true);
    let sub_pub = sub_sec.to_public_key().to_bytes().unwrap();
    let sub_sig = DetachedSignature::sign_binary_data(
        &mut rand::rng(),
        &sub_sec.secret_subkeys[0].key,
        &Password::empty(),
        HashAlgorithm::Sha256,
        &checksum[..],
    )
    .unwrap()
    .to_bytes()
    .unwrap();
    nhs_trud::verify_pgp_signature(checksum, &sub_sig, &sub_pub).unwrap();
    assert!(matches!(
        nhs_trud::verify_pgp_signature(b"tampered", &sub_sig, &sub_pub),
        Err(Error::Pgp(_))
    ));
    // Wrong public key rejects signature.
    assert!(matches!(
        nhs_trud::verify_pgp_signature(checksum, &sub_sig, &primary_pub),
        Err(Error::Pgp(_))
    ));
}

#[cfg(feature = "pgp")]
#[test]
fn verifies_checksum_signature_over_http_and_checks_metadata() {
    use pgp::composed::{ArmorOptions, DetachedSignature};
    use pgp::crypto::hash::HashAlgorithm;
    use pgp::types::Password;

    let sec = make_test_pgp_key(false);
    let pub_bytes = sec
        .to_public_key()
        .to_armored_bytes(ArmorOptions::default())
        .unwrap();
    let checksum = b"<FileHash><sha256>ABCD</sha256></FileHash>".to_vec();
    let sig_bytes = DetachedSignature::sign_binary_data(
        &mut rand::rng(),
        &sec.primary_key,
        &Password::empty(),
        HashAlgorithm::Sha256,
        &checksum[..],
    )
    .unwrap()
    .to_armored_bytes(ArmorOptions::default())
    .unwrap();

    let (base, _) = serve(vec![
        (
            "/download/api/v1/keys/k3y/content/items/24/checksum.xml.asc".into(),
            200,
            sig_bytes.clone(),
        ),
        (
            "/download/api/v1/keys/k3y/content/items/24/checksum.xml".into(),
            200,
            checksum.clone(),
        ),
        (
            "/download/api/v1/keys/k3y/content/public-keys/trud.pgp".into(),
            200,
            pub_bytes.clone(),
        ),
    ]);
    let client = Client::with_base_url("k3y", format!("{base}/trud/api/v1"));
    let mut release = release_for(&base, "release.zip", b"zip");
    release.checksum_file_url = Some(format!(
        "{base}/download/api/v1/keys/k3y/content/items/24/checksum.xml"
    ));
    release.checksum_file_name = Some("checksum.xml".to_owned());
    release.checksum_file_size_bytes = Some(checksum.len() as u64);
    release.signature_file_url = Some(format!(
        "{base}/download/api/v1/keys/k3y/content/items/24/checksum.xml.asc"
    ));
    release.signature_file_name = Some("checksum.xml.asc".to_owned());
    release.signature_file_size_bytes = Some(sig_bytes.len() as u64);
    release.public_key_file_url = Some(format!(
        "{base}/download/api/v1/keys/k3y/content/public-keys/trud.pgp"
    ));
    release.public_key_file_name = Some("trud.pgp".to_owned());
    release.public_key_file_size_bytes = Some(pub_bytes.len() as u64);

    assert_eq!(
        client.verify_checksum_signature(&release).unwrap(),
        checksum
    );
    assert_eq!(
        client
            .verify_checksum_signature_with_key(&release, &pub_bytes)
            .unwrap(),
        checksum
    );

    // Size mismatch on checksum file.
    let mut wrong_size = release.clone();
    wrong_size.checksum_file_size_bytes = Some(checksum.len() as u64 + 1);
    assert!(matches!(
        client.verify_checksum_signature_with_key(&wrong_size, &pub_bytes),
        Err(Error::SizeMismatch { .. })
    ));

    // HTTP 404 redacts key.
    let mut missing_remote = release.clone();
    missing_remote.checksum_file_url = Some(format!(
        "{base}/download/api/v1/keys/k3y/content/items/24/missing.xml"
    ));
    match client.verify_checksum_signature_with_key(&missing_remote, &pub_bytes) {
        Err(Error::Download { status: 404, url }) => {
            assert!(!url.contains("k3y"), "{url}");
            assert!(url.contains("/keys/***/"), "{url}");
        }
        other => panic!("{other:?}"),
    }

    // Missing metadata URLs report MissingMetadata.
    let mut no_key = release.clone();
    no_key.public_key_file_url = None;
    assert!(matches!(
        client.verify_checksum_signature(&no_key),
        Err(Error::MissingMetadata("publicKeyFileUrl"))
    ));
    let mut no_sig = release.clone();
    no_sig.signature_file_url = None;
    assert!(matches!(
        client.verify_checksum_signature_with_key(&no_sig, &pub_bytes),
        Err(Error::MissingMetadata("signatureFileUrl"))
    ));
    let mut no_chk = release;
    no_chk.checksum_file_url = None;
    assert!(matches!(
        client.verify_checksum_signature_with_key(&no_chk, &pub_bytes),
        Err(Error::MissingMetadata("checksumFileUrl"))
    ));
}
