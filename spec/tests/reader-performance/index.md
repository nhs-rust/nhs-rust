# Reader performance experiments

The [experiment](experiment.patch) is for a disposable copy of the workspace.
It changes the row type and adds a parallel loader only in that copy. Neither
prototype is a supported API.

## What to compare

- EPD uses the same CSV reader and validation in both cases. Five text fields
  either own strings or borrow slices of the reusable CSV record until the
  next read. The benchmark checks all four sample rows field by field via
  JSON before folding 16,384 rows and checking the count, items and exact
  net ingredient cost. Reader setup is outside the timer.
- dm+d compares the sequential loader with three scoped threads for AMPP,
  AMP and VMP while the caller parses the other files. The timer includes
  directory discovery, thread creation, XML parsing, joining and dropping
  the release. Before timing, both parsers must return identical releases
  on the small fixture and on 20,000 synthetic medicines with 80,000 packs.

## Reproduce

Run from the monorepo root with the pinned Rust toolchain. The first block
prepares the experiment and checks correctness without collecting timings.

```sh
set -eu
mkdir -p target
study=$(mktemp -d "$PWD/target/reader-study.XXXXXX")
git archive HEAD -- Cargo.toml Cargo.lock rust-toolchain.toml src tests examples \
  nhs-cli nhs-core nhs-dmd nhs-epd nhs-fake nhs-ods nhs-trud > "$study/source.tar"
tar -xf "$study/source.tar" -C "$study"
patch -d "$study" -p1 < spec/tests/reader-performance/experiment.patch
cd "$study"
cargo run --locked --release -p nhs-cli -- fake nhs-uk-dictionary-of-medicines-and-devices -n 20000 --seed 42 -o synthetic
cargo bench --locked -p nhs-epd -p nhs-dmd --bench epd --bench dmd -- --test
```

When the machine is idle, run in the same directory. Keep the synthetic files
on local storage. Run twice with the same CPU and power settings to check
repeatability. The inputs will usually be in the filesystem cache.

```sh
cargo bench --locked -p nhs-epd --bench epd -- 'EPD stream'
cargo bench --locked -p nhs-dmd --bench dmd -- 'dm\+d parsing'
```

Record the machine, toolchain and Criterion time intervals for each pair.
Consider the cost of borrowing for callers that keep rows, and the overhead
of threads for small releases. Record the decision for each reader in
[the plan](../../../plan.md).

## Status

Both comparisons passed the correctness checks again on 2026-12-29 after
the EPD header and decimal changes. Timings and decisions are pending an
idle machine.
