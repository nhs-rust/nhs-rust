# Plan

The order of work for the nhs-rust monorepo, and what must be true before each step counts as done. Single tasks are in [tasks.md](tasks.md); rules are in [spec/](spec/index.md). IDs such as T1 refer to the [audit of 2026-12-22](https://github.com/nhs-rust/nhs-rust/blob/c45e382/docs/audits/2026-12-22.md), which is now only in the git history.

Updated 2026-12-24.

## 1. Security release of nhs-trud

S1 and S2 are fixed, with tests that failed before the fix. T1 to T6 are fixed too, and add to the public API.

Done 2026-12-23: `nhs-trud` 0.0.7 is on crates.io, and [GHSA-64xr-ffwh-p66c](https://github.com/nhs-rust/nhs-rust/security/advisories/GHSA-64xr-ffwh-p66c) names the affected versions.

## 2. Release every crate as 0.1.0

These changes affect callers, so name them in the release notes:

- nhs-ods: `Dormant` and `Proposed` organisations are no longer open (O1). An export with no regions is an error (O5). Status names ignore case (O4).
- nhs-epd: rows with the wrong number of columns, no practice code, no presentation code, or an unknown `UNIDENTIFIED` value are errors (E1, E2). `YearMonth::new` returns `None` after the year 9999 (E3).
- nhs-dmd: a file without its main section is an error (D4). GTINs match with or without a leading zero (D3), and historic codes are followed through chains (D5).
- nhs-core: `0000000000` is not a valid NHS number (N2).
- nhs-fake: prescribing rows differ from earlier versions for the same seed (F1, F2). ODS exports and NHS numbers do not.

All eight crates move to 0.1.0 together. From here, Cargo treats `0.1.x` releases as compatible: a fix raises the last number, and a breaking change moves to 0.2.0. Publish all eight in one command, because Cargo does not otherwise use a version less than 2 days old.

Done 2026-12-23: every crate is on crates.io at 0.1.0, and `cargo install nhs-cli` works (R1).

## 3. Real data

V1. Needs the maintainer's TRUD account.

Done when: a real weekly dm+d release parses, a live TRUD signature and checksum file verify, and any schema differences are covered by new synthetic fixtures. No real data is committed.

Step 2 was done first, so 0.1.0 has not been tried on real data. The stricter dm+d rules (D4) and the checksum file format (T3) have only been tested on synthetic files.

## 4. Speed

Measure first, on an idle machine, then decide whether to change anything. Candidates are a borrowed EPD row type and parallel dm+d parsing.

Done when: there is a benchmark result for each candidate, and a decision to do it or drop it.
