//! Benchmark: parse a release list and hash bytes.

use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;

const OK: &str = include_str!("../tests/fixtures/releases-ok.json");

fn parse_and_hash(c: &mut Criterion) {
    c.bench_function("parse_releases", |b| {
        b.iter(|| nhs_trud::parse_releases(black_box(OK), None).unwrap())
    });
    let bytes = vec![0u8; 1 << 20];
    c.bench_function("sha256_hex 1 MiB", |b| {
        b.iter(|| nhs_trud::sha256_hex(black_box(&bytes)))
    });
    let url = "https://isd.digital.nhs.uk/trud/api/v1/keys/deadc0de/items/24/releases?latest";
    c.bench_function("redact_url", |b| {
        b.iter(|| nhs_trud::redact_url(black_box(url)))
    });
    #[cfg(feature = "unzip")]
    {
        use std::io::{Cursor, Write};
        use zip::write::SimpleFileOptions;

        let dir = tempfile::tempdir().unwrap();
        let archive = dir.path().join("sample.zip");
        let mut buf = Cursor::new(Vec::new());
        {
            let mut zw = zip::ZipWriter::new(&mut buf);
            zw.start_file("sample.xml", SimpleFileOptions::default())
                .unwrap();
            zw.write_all(b"<VIRTUAL_THERAPEUTIC_MOIETIES/>").unwrap();
            zw.finish().unwrap();
        }
        std::fs::write(&archive, buf.into_inner()).unwrap();
        let out = dir.path().join("out");
        c.bench_function("unzip small archive", |b| {
            b.iter(|| nhs_trud::unzip(black_box(&archive), black_box(&out)).unwrap())
        });
    }
}

criterion_group!(benches, parse_and_hash);
criterion_main!(benches);
