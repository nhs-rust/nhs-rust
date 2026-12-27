//! Slow, broken, and oversized responses, and downloads that run together.

use crate::api::{release_for, serve};
use nhs_trud::{Client, Error, Limits};
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Barrier};
use std::time::{Duration, Instant};

/// Run `respond` for each connection, in its own thread, once the request has arrived.
pub(crate) fn serve_with(respond: impl Fn(TcpStream) + Send + Sync + 'static) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let respond = Arc::new(respond);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let stream = stream.unwrap();
            let respond = respond.clone();
            std::thread::spawn(move || {
                let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
                while lines.next().is_some_and(|l| !l.unwrap().is_empty()) {}
                respond(stream);
            });
        }
    });
    base
}

pub(crate) fn part_files(dir: &std::path::Path) -> usize {
    std::fs::read_dir(dir)
        .unwrap()
        .filter(|e| {
            let path = e.as_ref().unwrap().path();
            path.extension().is_some_and(|e| e == "part")
        })
        .count()
}

#[test]
fn a_stalled_server_times_out() {
    let mut limits = Limits::default();
    limits.stall_timeout = Duration::from_millis(200);
    // Nothing at all, headers only, and half a body.
    for sent in [
        "",
        "HTTP/1.1 200 OK\r\nContent-Length: 8\r\n\r\n",
        "HTTP/1.1 200 OK\r\nContent-Length: 8\r\n\r\nhalf",
    ] {
        let base = serve_with(move |mut stream| {
            stream.write_all(sent.as_bytes()).unwrap();
            std::thread::sleep(Duration::from_secs(20));
        });
        let client = Client::with_base_url("k3y", &base).with_limits(limits);
        let dir = tempfile::tempdir().unwrap();
        let start = Instant::now();
        for error in [
            client.releases(24).unwrap_err(),
            client
                .download(&release_for(&base, "a.zip", b"complete"), dir.path())
                .unwrap_err(),
        ] {
            assert!(
                matches!(&error, Error::Http(m) if m.contains("timeout")),
                "{sent:?}: {error:?}"
            );
        }
        assert!(start.elapsed() < Duration::from_secs(10), "{sent:?}");
        assert_eq!(part_files(dir.path()), 0);
    }
}

#[test]
fn headers_that_trickle_in_time_out() {
    let base = serve_with(|mut stream| {
        stream.write_all(b"HTTP/1.1 200 OK\r\nX-Slow: ").unwrap();
        while stream.write_all(b"x").is_ok() {
            std::thread::sleep(Duration::from_millis(20));
        }
    });
    let mut limits = Limits::default();
    limits.response_timeout = Duration::from_millis(300);
    let client = Client::with_base_url("k3y", base).with_limits(limits);
    let error = client.releases(24).unwrap_err();
    assert!(
        matches!(&error, Error::Http(m) if m.contains("timeout")),
        "{error:?}"
    );
}

#[test]
fn a_slow_but_steady_body_is_not_cut_off() {
    let base = serve_with(|mut stream| {
        stream
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 8\r\n\r\n")
            .unwrap();
        for byte in b"complete" {
            std::thread::sleep(Duration::from_millis(100));
            stream.write_all(&[*byte]).unwrap();
        }
    });
    let mut limits = Limits::default();
    limits.stall_timeout = Duration::from_millis(500);
    limits.response_timeout = Duration::from_millis(500);
    let client = Client::with_base_url("k3y", &base).with_limits(limits);
    let dir = tempfile::tempdir().unwrap();
    client
        .download(&release_for(&base, "a.zip", b"complete"), dir.path())
        .unwrap();
}

#[test]
fn a_response_that_is_not_a_release_list_reports_its_status() {
    for status in [200, 503] {
        let (base, _) = serve(vec![(
            "/".into(),
            status,
            b"<html>Down for maintenance</html>".to_vec(),
        )]);
        let error = Client::with_base_url("k3y", base).releases(24).unwrap_err();
        assert!(
            matches!(error, Error::UnexpectedResponse { status: s, .. } if s == status),
            "{error:?}"
        );
        assert!(error.to_string().contains(&status.to_string()), "{error}");
    }
}

#[test]
fn the_api_key_is_trimmed() {
    let ok = include_bytes!("fixtures/releases-ok.json").to_vec();
    let (base, log) = serve(vec![("/".into(), 200, ok)]);
    Client::with_base_url(" k3y\r\n", base)
        .releases(24)
        .unwrap();
    assert_eq!(*log.lock().unwrap(), ["/keys/k3y/items/24/releases"]);
}

#[test]
fn a_download_stops_when_it_passes_the_stated_size() {
    // An endless body: only stopping early can end this test.
    let base = serve_with(|mut stream| {
        let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n");
        while stream.write_all(&[0; 4096]).is_ok() {}
    });
    let client = Client::with_base_url("k3y", &base);
    let dir = tempfile::tempdir().unwrap();
    let error = client
        .download(&release_for(&base, "a.zip", b"ten bytes."), dir.path())
        .unwrap_err();
    assert!(
        matches!(&error, Error::TooLarge { file, limit: 10 } if file == "a.zip"),
        "{error:?}"
    );
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn downloads_of_one_release_can_run_together() {
    // Both responses start only when both requests have arrived.
    let both = Barrier::new(2);
    let base = serve_with(move |mut stream| {
        both.wait();
        stream
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 8\r\n\r\ncomplete")
            .unwrap();
    });
    let client = Client::with_base_url("k3y", &base);
    let release = release_for(&base, "a.zip", b"complete");
    let dir = tempfile::tempdir().unwrap();
    std::thread::scope(|scope| {
        let runs = [(); 2].map(|()| scope.spawn(|| client.download(&release, dir.path())));
        for run in runs {
            assert_eq!(run.join().unwrap().unwrap(), dir.path().join("a.zip"));
        }
    });
    assert_eq!(
        std::fs::read(dir.path().join("a.zip")).unwrap(),
        b"complete"
    );
    assert_eq!(part_files(dir.path()), 0);
}

#[test]
fn temporary_files_left_by_another_process_are_kept() {
    let (base, _) = serve(vec![("/".into(), 200, b"complete".to_vec())]);
    let dir = tempfile::tempdir().unwrap();
    let stale = |n: u32| {
        dir.path()
            .join(format!("a.zip.{}-{n}.part", std::process::id()))
    };
    for n in 0..500 {
        std::fs::write(stale(n), b"stale").unwrap();
    }
    Client::with_base_url("k3y", &base)
        .download(&release_for(&base, "a.zip", b"complete"), dir.path())
        .unwrap();
    assert_eq!(part_files(dir.path()), 500);
    assert_eq!(std::fs::read(stale(0)).unwrap(), b"stale");
}

#[cfg(feature = "unzip")]
#[test]
fn download_and_unzip_uses_the_clients_limit() {
    let archive = crate::unzip::zip_of(&[("a.xml", &[b' '; 1000])]);
    let (base, _) = serve(vec![("/".into(), 200, archive.clone())]);
    let release = release_for(&base, "a.zip", &archive);
    let dir = tempfile::tempdir().unwrap();
    let mut limits = Limits::default();
    limits.max_extracted_bytes = 999;
    let client = Client::with_base_url("k3y", &base).with_limits(limits);
    assert!(matches!(
        client.download_and_unzip(&release, dir.path()),
        Err(Error::TooLarge { limit: 999, .. })
    ));
}

#[test]
fn a_file_name_the_disk_cannot_hold_is_an_error() {
    // Any failure except "already exists" must stop the search for a free name.
    // Nothing listens here, because the file comes first.
    let base = "http://127.0.0.1:9";
    let release = release_for(base, &format!("{}.zip", "a".repeat(400)), b"x");
    let dir = tempfile::tempdir().unwrap();
    let result = Client::with_base_url("k3y", base).download(&release, dir.path());
    assert!(matches!(result, Err(Error::Io(_))), "{result:?}");
}
