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

fn shared_barcode(c: &mut Criterion) {
    for count in [256, 4096] {
        let mut release = nhs_dmd::Release::from_dir(DIR).unwrap();
        let packs = &mut release.ampp.ampps.items;
        let mappings = &mut release.gtin.as_mut().unwrap().ampps.items;
        let pack = packs[0].clone();
        let mapping = mappings[0].clone();
        let barcode = &mapping.gtins[0].gtin;
        packs.clear();
        mappings.clear();
        for i in 1..=count {
            let id = nhs_dmd::AmppId(i);
            packs.push(nhs_dmd::ampp::Ampp { id, ..pack.clone() });
            mappings.push(nhs_dmd::gtin::GtinAmpp {
                ampp_id: id,
                ..mapping.clone()
            });
        }
        let index = release.index();
        assert_eq!(index.ampps_by_gtin(barcode).len(), count as usize);
        c.bench_function(&format!("shared GTIN/{count}"), |b| {
            b.iter(|| index.ampps_by_gtin(black_box(barcode)))
        });
    }
}

criterion_group!(benches, release_from_dir, history_order, shared_barcode);
criterion_main!(benches);
