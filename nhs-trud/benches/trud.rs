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
}

criterion_group!(benches, parse_and_hash);
criterion_main!(benches);
