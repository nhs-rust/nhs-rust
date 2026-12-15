//! Benchmark: read the GP practice fixture and look up codes.

use criterion::{Criterion, criterion_group, criterion_main};
use nhs_ods::{Date, Directory, read_gp_practices};
use std::hint::black_box;

const EPRACCUR: &str = include_str!("../tests/fixtures/epraccur.csv");

fn read_and_lookup(c: &mut Criterion) {
    c.bench_function("read_gp_practices", |b| {
        b.iter(|| read_gp_practices(black_box(EPRACCUR.as_bytes())).unwrap())
    });
    let ods: Directory = read_gp_practices(EPRACCUR.as_bytes())
        .unwrap()
        .into_iter()
        .collect();
    c.bench_function("Directory::lookup", |b| {
        b.iter(|| ods.lookup(black_box("Y99001")).is_open())
    });
    c.bench_function("Directory::lookup_on", |b| {
        let date = Date::constant(2019, 6, 1);
        b.iter(|| {
            ods.lookup_on(black_box("Y99002"), black_box(date))
                .is_open()
        })
    });
}

criterion_group!(benches, read_and_lookup);
criterion_main!(benches);
