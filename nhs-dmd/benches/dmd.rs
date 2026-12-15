//! Benchmark: parse the synthetic dm+d release fixtures.

use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/release");

fn release_from_dir(c: &mut Criterion) {
    c.bench_function("Release::from_dir", |b| {
        b.iter(|| nhs_dmd::Release::from_dir(black_box(DIR)).unwrap())
    });
    let release = nhs_dmd::Release::from_dir(DIR).unwrap();
    c.bench_function("Release::index", |b| b.iter(|| black_box(&release).index()));
    let index = release.index();
    c.bench_function("Index::resolve_concept", |b| {
        b.iter(|| index.resolve_concept(black_box(100000000)))
    });
}

criterion_group!(benches, release_from_dir);
criterion_main!(benches);
