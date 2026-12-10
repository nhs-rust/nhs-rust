# Tasks

Pending work for the nhs-rust monorepo, in priority order within each section. Updated 2026-12-10.

## Quality (from the 2026-12-10 update)

- [ ] Raise test coverage (86% of lines overall, `make test-coverage`). Lowest: `nhs-dmd/src/ids.rs` (20%), `nhs-dmd/src/lib.rs` (62%), `nhs-ods/src/organisation.rs` (62%), `nhs-ods/src/code.rs` (67%), `nhs-epd/src/year_month.rs` (71%), `nhs-ods/src/directory.rs` (79%).
- [ ] Add property or fuzz tests for the parsers (ODS CSV, dm+d XML, EPD CSV); there are no fuzz targets yet.
- [ ] Try `cargo mutants --profile mutants` (the profile exists in `Cargo.toml`) and fix surviving mutants.
- [ ] Website: TypeScript 7.0 is out (the site is on 6.0.3). Upgrade once `svelte-check` supports it.
- [ ] Decide whether to add a `CODE_OF_CONDUCT.md`.

## Data validation (needs the maintainer's accounts or downloads)

- [ ] nhs-dmd: parse a real weekly dm+d release from TRUD (item 24) and fix any schema mismatches. Today's fixtures are synthetic.
- [ ] nhs-trud: run `examples/download_dmd` against the live TRUD API with a real `TRUD_API_KEY`.
- [ ] nhs-ods: confirm the 27-column layout against a real `epraccur.csv`, `etr.csv`, and `wlhb.csv` download, especially the GP-only columns (status, prescribing setting) and the trust and health board files. The layout came from two third-party parsers, because digital.nhs.uk blocks automated fetches.
- [ ] nhs-ods: confirm the ODS data licence and state it in the README.
- [ ] nhs-epd: run `examples/nic_by_practice` on a full monthly file (about 7.7 GB). So far only the first 100 MB of September 2026 was tested; its totals matched an independent sum exactly.
- [ ] nhs-epd: NHSBSA flagged a data-quality issue in the September 2026 EPD (about 50k items, about £2m NIC, overstated as unidentified). Re-run the check when the corrected file is published.

## Features

- [ ] Prescribing example: join EPD rows to ODS (`Row::practice_ods_code` + `Directory::lookup`) and dm+d (`Row::snomed_code`) to report cost by open/closed practice and product.
- [ ] nhs-trud: optional PGP signature verification of the checksum file (`signatureFileUrl`, `publicKeyFileUrl`).
- [ ] nhs-trud: optional unzip helper, so a download goes straight to `nhs_dmd::Release::from_dir`.
- [ ] nhs-ods: more exports (for example Scottish health boards, ICBs, PCNs) and date-relative lookups (open on a given date).
- [ ] nhs: decide whether to re-export nhs-dmd, nhs-epd, and nhs-trud as `nhs::dmd`, `nhs::epd`, `nhs::trud` (only `nhs::ods` today).

## Documentation

- [ ] README and locale home pages: confirm the status of the NHS England merger into DHSC (announced March 2025) and update the sentence if it has progressed.
- [ ] nhs-ods: the crate README and code still cover the Welsh local health boards export (`wlhb.csv`, `read_local_health_boards`), but the workspace README and locale pages no longer mention it. Decide whether to keep it in the crate or remove it.
- [ ] Have native speakers review the new home-page sections (NHS in England, crate explanations) in zh-cn, hi-in, cy-gb, and ar-eg.

## Release process

- [ ] Add git tags for the older published versions (nhs 0.0.2, nhs-dmd 0.0.2, nhs-ods 0.0.1, nhs-epd 0.0.1, nhs-trud 0.0.1).
- [ ] Site deploys need `gh workflow run deploy.yml -R nhs-rust/nhs-rust.github.io` after locale or crate changes, because pushes to this repo do not trigger the pages repo. Consider automating that (for example a `repository_dispatch` from this repo's CI).

## Translations

- [ ] Deferred: the other 35 languages in `spec/locales-for-global-sharing-with-svelte/locales.tsv`. Translate them only when asked.
- [ ] Keep the 11 locales in step when crate docs change (see `spec/locale/index.md`).
