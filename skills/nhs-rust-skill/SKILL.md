---
name: nhs-rust-skill
description: Use the nhs-rust crates (nhs-ods, nhs-dmd, nhs-trud, nhs-epd) to work with NHS England data in Rust - look up ODS organisation codes, parse dm+d medicines releases, download from TRUD, and stream English Prescribing Dataset files. Use when a task involves NHS ODS codes, GP practices, NHS trusts, dm+d, SNOMED medicine codes, TRUD, or EPD prescribing costs in Rust.
---

# Using the nhs-rust crates

Add `nhs` with the features you need (`ods` by default, `dmd`, `epd`, `trud`, `pgp`, `fake`, `cli`, or `full`), or add the single crates. Shared types (`OdsCode`, `NhsNumber`, `HealthService`, `Date`) are in `nhs-core`, at the root of `nhs`. `HealthService` distinguishes the four UK public health services: **NHS England**, **NHS Wales**, **NHS Scotland**, and **Health and Social Care in Northern Ireland** (not "NHS Northern Ireland").

Pick the crate by the question:

| Question | Crate | Start with |
|---|---|---|
| Which organisation is ODS code `A81001`? Is it open? | `nhs-ods` | `read_gp_practices(file)` into a `Directory`, then `lookup(code)` or `lookup_on(code, date)`; or the command `nhs ods --dir DIR CODE` (`nhs-cli` 0.1.1 or later) |
| How can I test site lookups? | `nhs-cli` 0.2.5 or later | `nhs fake all --seed 1 -o sample` then `nhs ods --dir sample ZH001 ZB001` |
| Which trust operates a site? | `nhs-ods` 0.3.1 or later | `read_nhs_trust_sites_with_operators(file)` on `ets.csv`, then look up `operator` in a directory loaded from `etr.csv` |
| How can I read saved ODS FHIR R4 JSON? | `nhs-ods` 0.3.1+ with `fhir` | Use `fhir::read_search`, `fhir::read_organisation` or `fhir::read_history` for version-matched CodeSystem lookups. |
| Which organisations operated as ICBs or Scottish health boards on a date? | `nhs-ods` 0.3.1+ with `ord` | Read saved ORD XML via `ord::read_organisation` and call `has_operational_role_on` with `RO318` for ICBs or `RO190` for Scottish boards. Legal dates are separate. |
| Which primary care network is practice `A81001` in? | `nhs-ods` 0.2.0 or later | `read_network_memberships(file)`, then keep the rows whose `practice` matches and where `is_current_on(date)` is true |
| What medicine is this dm+d / SNOMED code? | `nhs-dmd` | `Release::from_dir(unzipped_release)`, then `.index().resolve_concept(id)` |
| How do I check an extracted dm+d release offline? | `nhs-trud` example (development version) | `cargo run --release -p nhs-trud --example download_dmd -- --parse-only DIR` reports record counts. |
| How do I download the latest dm+d? | `nhs-trud` | `Client::new(key).latest_release(24)`, then `download_and_unzip(&release, dir)` |
| What was prescribed, where, at what cost? | `nhs-epd` | `Reader::from_path(csv)`, iterate `Row`s |
| What was prescribed in NHS Wales (NWSSP)? | `nhs-wpd` | `Reader::from_path(gp_data)`, `read_chemical_substances`, `read_practice_addresses` |
| I need test data, with no real records | `nhs-fake` | `Fake::new(seed)`, or `nhs fake` with descriptive kebab-case kinds such as `nhs-england-gp-practices` and `nhs-wales-local-health-boards` (`nhs-cli`) |

To install the `nhs` command: `brew install nhs-rust/tap/nhs` (macOS, Linux), `sudo apt install nhs` (Debian, Ubuntu; via the signed repository at `https://nhs-rust.github.io/apt`, OpenPGP key `82BF111F447042D14B08AF68D2724C1A0E3153FD`), `winget install nhs` (Windows, once the package is approved), `choco install nhs` (Chocolatey on Windows, once published to the Chocolatey Community Repository), `scoop bucket add nhs-rust https://github.com/nhs-rust/scoop-bucket && scoop install nhs-rust/nhs` (Scoop on Windows, once the bucket is published), `cargo install nhs-cli`, or log in with read access to the private GHCR package and run `podman run --rm ghcr.io/nhs-rust/nhs` (or `docker`). Shell and PowerShell installers built with `cargo-dist` ship from `nhs-cli` 0.2.6.

## Typical pipeline

1. `nhs-trud`: download and unzip the dm+d archive (TRUD item 24) with a `TRUD_API_KEY`; the download is size- and SHA-256-checked, `download_and_unzip` extracts nested archives too, and with the optional `pgp` feature, `verify_archive_signature_with_key` checks the archive against TRUD's PGP signature.
2. `nhs-dmd`: parse the extracted XML files with `Release::from_dir`, and build a hash index with `release.index()` (for current/historic SNOMED CT codes, GTIN barcodes, and BNF codes).
3. Download `epraccur.csv` from NHS England Digital; `nhs-ods` loads it.
4. Stream an EPD month with `nhs-epd`; check practice status as of `row.year_month.last_day()` via `directory.lookup_on(code, day)` and resolve `row.snomed_code` via `index.resolve_concept(id)`.

## Things to know

- With nhs-cli 0.2.1 or later, `nhs fake all -n 1 --seed 1 -o sample` creates a prescribing row with matching practice and medicine records. In nhs-fake 0.2.1 or later, call `Fake::validate_epd` before opening output files.
- Dates are `jiff::civil::Date`; TRUD timestamps are `jiff::Timestamp`.
- EPD costs and quantities are `rust_decimal::Decimal`; sum them, never convert to `f64` first.
- An EPD month is about 7 GB; the reader streams, so memory stays flat. Do not collect a whole month into a `Vec`.
- dm+d needs a TRUD account, a subscription to item 24, and an API key. Never log or commit the key; `nhs-trud` redacts it in errors.
- The crates hold code only; download data from its publishers.

Docs: https://docs.rs/nhs-ods, https://docs.rs/nhs-dmd, https://docs.rs/nhs-trud, https://docs.rs/nhs-epd
