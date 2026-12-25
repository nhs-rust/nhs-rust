use nhs_fake::Fake;
use nhs_trud::{Client, Release, items, parse_releases};
use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::net::TcpListener;

fn json(seed: u64, base_url: &str, count: usize) -> String {
    let mut out = Vec::new();
    Fake::new(seed)
        .write_trud_releases(base_url, count, &mut out)
        .unwrap();
    String::from_utf8(out).unwrap()
}

fn releases(seed: u64, count: usize) -> Vec<Release> {
    let json = json(seed, "http://localhost", count);
    parse_releases(&json, None).unwrap().releases
}

/// A server that answers as TRUD does, for the key `k3y`.
fn serve() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let url = base.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut lines = BufReader::new(stream.try_clone().unwrap())
                .lines()
                .map(Result::unwrap);
            let request = lines.next().unwrap();
            while lines.next().is_some_and(|line| !line.is_empty()) {}
            let path = request.split(' ').nth(1).unwrap();
            let (status, body) = match path {
                "/keys/k3y/items/24/releases" => (200, json(1, &url, 5).into_bytes()),
                "/keys/k3y/items/24/releases?latest" => (200, json(1, &url, 1).into_bytes()),
                _ if path.starts_with("/keys/deadc0de/content/items/24/") => {
                    (200, Fake::TRUD_ARCHIVE.to_vec())
                }
                _ => (404, Vec::new()),
            };
            let length = body.len();
            write!(
                stream,
                "HTTP/1.1 {status} X\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n"
            )
            .unwrap();
            stream.write_all(&body).unwrap();
        }
    });
    base
}

#[test]
fn the_trud_client_lists_and_downloads_fake_releases() {
    let client = Client::with_base_url("k3y", serve());
    let all = client.releases(items::DMD).unwrap();
    assert_eq!(all.len(), 5);
    assert_eq!(client.latest_release(items::DMD).unwrap(), all[0]);

    let dir = tempfile::tempdir().unwrap();
    let unzipped = client.download_and_unzip(&all[4], &dir).unwrap();
    assert_eq!(std::fs::read_dir(unzipped).unwrap().count(), 0);
    assert!(dir.path().join(&all[4].archive_file_name).is_file());
}

#[test]
fn releases_are_weekly_and_newest_first() {
    let all = releases(1, Fake::MAX_TRUD_RELEASES);
    assert_eq!(all.len(), Fake::MAX_TRUD_RELEASES);
    for pair in all.windows(2) {
        let gap = pair[0].release_date - pair[1].release_date;
        assert_eq!(gap.get_days(), 7, "{pair:?}");
    }
    let names: std::collections::HashSet<_> = all.iter().map(|r| &r.name).collect();
    assert_eq!(names.len(), all.len());
    // A longer list only adds older releases.
    assert_eq!(releases(1, 10), all[..10]);
    assert_ne!(releases(2, 10), all[..10]);
    assert!(releases(1, 0).is_empty());
}

const LIST: &str = r#"{
  "apiVersion" : "1",
  "releases" : [ {
    "id" : "nhsbsa_dmd_10.51.0_20260101000001.zip",
    "name" : "Release 10.51.0",
    "releaseDate" : "2026-01-01",
    "archiveFileUrl" : "http://localhost:8080/keys/deadc0de/content/items/24/nhsbsa_dmd_10.51.0_20260101000001.zip",
    "archiveFileName" : "nhsbsa_dmd_10.51.0_20260101000001.zip",
    "archiveFileSizeBytes" : 22,
    "archiveFileSha256" : "8739C76E681F900923B900C9DF0EF75CF421D39CABB54650C4B9AD19B6A76D85",
    "archiveFileLastModifiedTimestamp" : "2026-01-01T06:04:39.000Z"
  }, {
    "id" : "nhsbsa_dmd_10.50.0_20251225000001.zip",
    "name" : "Release 10.50.0",
    "releaseDate" : "2025-12-25",
    "archiveFileUrl" : "http://localhost:8080/keys/deadc0de/content/items/24/nhsbsa_dmd_10.50.0_20251225000001.zip",
    "archiveFileName" : "nhsbsa_dmd_10.50.0_20251225000001.zip",
    "archiveFileSizeBytes" : 22,
    "archiveFileSha256" : "8739C76E681F900923B900C9DF0EF75CF421D39CABB54650C4B9AD19B6A76D85",
    "archiveFileLastModifiedTimestamp" : "2025-12-25T11:56:20.000Z"
  } ],
  "httpStatus" : 200,
  "message" : "OK"
}
"#;

#[test]
fn a_seed_always_gives_the_same_list() {
    // People keep fixtures made with a seed, so a change here is a breaking one.
    assert_eq!(json(42, "http://localhost:8080/", 2), LIST);
}

#[test]
fn bad_arguments_write_nothing() {
    let too_many = Fake::MAX_TRUD_RELEASES + 1;
    for (base_url, count) in [
        ("http://localhost", too_many),
        ("http://local\"host", 1),
        ("http://local\\host", 1),
        ("http://localhost\n", 1),
    ] {
        let mut out = Vec::new();
        let error = Fake::new(1)
            .write_trud_releases(base_url, count, &mut out)
            .unwrap_err();
        assert_eq!(error.kind(), ErrorKind::InvalidInput, "{base_url:?}");
        assert!(out.is_empty());
    }
}

#[test]
fn write_errors_in_a_release_or_the_trailer_are_reported() {
    let url = "http://localhost";
    let list = json(1, url, 1);
    for n in [list.find("archiveFileName").unwrap(), list.len() - 1] {
        let mut short = vec![0; n];
        let err = Fake::new(1)
            .write_trud_releases(url, 1, short.as_mut_slice())
            .unwrap_err();
        assert_eq!(err.kind(), ErrorKind::WriteZero);
    }
}
