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

fn history_order(c: &mut Criterion) {
    use nhs_dmd::history::HistoryEntry;
    let mut release = nhs_dmd::Release::from_dir(DIR).unwrap();
    let mut chain: Vec<_> = (1..=2000)
        .map(|id| HistoryEntry {
            id_previous: id,
            id_current: if id == 2000 {
                release.vtm.items[0].id.0
            } else {
                id + 1
            },
            start_date: nhs_dmd::Date::constant(2026, 1, 1),
            end_date: None,
        })
        .collect();
    for order in ["oldest-first", "newest-first"] {
        release
            .history
            .as_mut()
            .unwrap()
            .vtms
            .items
            .clone_from(&chain);
        c.bench_function(&format!("history/{order}"), |b| {
            b.iter(|| black_box(&release).index())
        });
        chain.reverse();
    }
}

criterion_group!(benches, release_from_dir, history_order);
criterion_main!(benches);
