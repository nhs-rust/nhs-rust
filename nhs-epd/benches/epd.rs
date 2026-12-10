//! Benchmark: stream the synthetic EPD sample rows.

use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;

const SNOMED: &str = include_str!("../tests/fixtures/epd_snomed_sample.csv");

fn read_rows(c: &mut Criterion) {
    c.bench_function("Reader rows", |b| {
        b.iter(|| {
            nhs_epd::Reader::new(black_box(SNOMED.as_bytes()))
                .unwrap()
                .collect::<Result<Vec<_>, _>>()
                .unwrap()
        })
    });
}

criterion_group!(benches, read_rows);
criterion_main!(benches);
