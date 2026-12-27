//! Benchmark: stream the synthetic EPD sample rows.

use criterion::{BatchSize, Criterion, Throughput, criterion_group, criterion_main};
use std::hint::black_box;

const SNOMED: &str = include_str!("../tests/fixtures/epd_snomed_sample.csv");

fn read_rows(c: &mut Criterion) {
    c.bench_function("setup and collect four EPD rows", |b| {
        b.iter(|| {
            nhs_epd::Reader::new(black_box(SNOMED.as_bytes()))
                .unwrap()
                .collect::<Result<Vec<_>, _>>()
                .unwrap()
        })
    });

    let (header, rows) = SNOMED.split_once('\n').unwrap();
    let repeats = 4096;
    let sample = format!(
        "{header}\n{}",
        (rows.trim_end().to_owned() + "\n").repeat(repeats)
    );
    let expected = (
        4 * repeats,
        7 * repeats as u64,
        nhs_epd::Decimal::new(2799 * repeats as i64, 2),
    );
    let mut group = c.benchmark_group("EPD stream");
    group.throughput(Throughput::Elements(expected.0 as u64));
    group.bench_function("fold rows", |b| {
        b.iter_batched(
            || nhs_epd::Reader::new(sample.as_bytes()).unwrap(),
            |reader| {
                let mut totals = (0, 0, nhs_epd::Decimal::ZERO);
                for row in reader {
                    let row = row.unwrap();
                    totals.0 += 1;
                    totals.1 += row.items;
                    totals.2 += row.nic;
                }
                assert_eq!(totals, expected);
            },
            BatchSize::PerIteration,
        );
    });
    group.finish();
}

criterion_group!(benches, read_rows);
criterion_main!(benches);
