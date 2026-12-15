//! Offline tests: the documented sample responses, and a loopback HTTP server.

use nhs_trud::*;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::Arc;

const OK: &str = include_str!("fixtures/releases-ok.json");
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
fn serve(routes: Vec<(String, u16, Vec<u8>)>) -> (String, Arc<std::sync::Mutex<Vec<String>>>) {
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

fn release_for(base: &str, name: &str, body: &[u8]) -> Release {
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
    d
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
fn downloads_and_verifies() {
    let body = b"PK fake dm+d archive bytes".to_vec();
    let (base, log) = serve(vec![("/download/".into(), 200, body.clone())]);
    let client = Client::with_base_url("k3y", format!("{base}/trud/api/v1"));
    let release = release_for(&base, "nhsbsa_dmd_test.zip", &body);
    let dir = temp_dir("ok");
    let path = client.download(&release, &dir).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), body);
    assert!(!dir.join("nhsbsa_dmd_test.zip.part").exists());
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
    assert!(!dir.join("bad.zip.part").exists());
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
    for bad in ["../evil.zip", "a/b.zip", "a\\b.zip", ".hidden", ""] {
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
        assert!(!dir.join("partial.zip.part").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
