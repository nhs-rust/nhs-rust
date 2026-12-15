# Tasks

Pending work for the nhs-rust monorepo, in priority order within each section. Updated 2026-12-15.

## Quality

- [ ] Upgrade the site to TypeScript 7 when supported. The installed `svelte-check` 4.7.9 lists TypeScript 5 and 6 as peers.
- [ ] Decide whether to add a `CODE_OF_CONDUCT.md`.

## Data validation (needs the maintainer's accounts or downloads)

- [ ] nhs-dmd: parse a real weekly dm+d release from TRUD (item 24) and fix any schema mismatches. Today's fixtures are synthetic.
- [ ] nhs-trud: run `examples/download_dmd` and `verify_checksum_signature` against the live TRUD API with a real `TRUD_API_KEY`, confirming compatibility with TRUD's live PGP public key and signature.
- [ ] nhs-ods: confirm the 27-column layout against real `epraccur.csv`, `etr.csv`, `eccg.csv`, `eauth.csv`, and `wlhb.csv` downloads, especially the GP-only columns (status, prescribing setting) and the trust, Sub-ICB, region, and health board files. The layout came from two third-party parsers, because digital.nhs.uk blocks automated fetches.
- [ ] nhs-epd: run `examples/nic_by_practice` on a full monthly file (about 7.7 GB). So far only the first 100 MB of September 2026 was tested; its totals matched an independent sum exactly.
- [ ] nhs-epd: NHSBSA flagged a data-quality issue in the September 2026 EPD (about 50k items, about £2m NIC, overstated as unidentified). Re-run the check when the corrected file is published.

## Features

- [ ] nhs-ods: non-standard ODS datasets (for example PCNs via DSE/`epcn`, full ICB role reports, and Scotland's ODS API/XML feed).
- [ ] nhs: decide whether to re-export nhs-dmd, nhs-epd, and nhs-trud as `nhs::dmd`, `nhs::epd`, `nhs::trud` (only `nhs::ods` today).

## Documentation

- [ ] README and locale home pages: revisit the NHS England merger into DHSC once the planned 2027 transition completes.
- [ ] Have native speakers review the home pages, Welsh health board terminology, ODS/TRUD updates, and prescribing example in zh-cn, hi-in, cy-gb, and ar-eg.

## Release process

- [ ] Remote mirrors: `origin` pushes to GitHub, GitLab, and Codefloe, while `codeberg.org:nhs-rust/nhs-rust.git` fails with `Forgejo: Cannot find repository: nhs-rust/nhs-rust`. Create the repository on Codeberg or remove its `pushurl` from `.git/config`.
- [ ] Site deploys need `gh workflow run deploy.yml -R nhs-rust/nhs-rust.github.io` after locale or crate changes, because pushes to this repo do not trigger the pages repo. Consider automating that (for example a `repository_dispatch` from this repo's CI).

## Translations

- [ ] Deferred: the other 35 languages in `spec/locales-for-global-sharing-with-svelte/locales.tsv`. Translate them only when asked.
- [ ] Keep the 11 locales in step when crate docs change (see `spec/locale/index.md`).
