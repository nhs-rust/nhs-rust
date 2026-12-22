# Tasks

Pending work for the nhs-rust monorepo, in priority order within each section. Updated 2026-12-21.

## Quality

- [ ] Decide whether to add a `CODE_OF_CONDUCT.md`.

## Data validation (needs the maintainer's accounts or downloads)

- [ ] nhs-dmd: parse a real weekly dm+d release from TRUD (item 24) and fix any schema mismatches. Today's fixtures are synthetic.
- [ ] nhs-trud: run `examples/download_dmd` and `verify_checksum_signature` against the live TRUD API with a real `TRUD_API_KEY`, confirming compatibility with TRUD's live PGP public key and signature.
- [ ] nhs-epd: NHSBSA flagged a data-quality issue in the September 2026 EPD (about 50k items, about £2m NIC, overstated as unidentified). Re-run the check when the corrected file is published.

## Features

- [ ] nhs-ods: non-standard ODS datasets (for example PCNs, full ICB role reports, and Scotland's ODS API/XML feed). PCNs are downloadable as `getReport?report=epcn` from ODS Data Search and Export (12 columns, no header). Adding a kind changes the length of `OrganisationKind::ALL`.
- [ ] nhs-fake: fake dm+d XML releases and TRUD release JSON; `nhs fake` covers ODS, EPD, and NHS numbers today.
- [ ] nhs-cli: commands beyond `fake` (for example ODS lookup).
- [ ] nhs: decide whether to re-export nhs-dmd, nhs-epd, and nhs-trud as `nhs::dmd`, `nhs::epd`, `nhs::trud` (only `nhs::ods` today).

## Documentation

- [ ] Add topic pages for nhs-cli and nhs-fake in all 11 locales (the home pages have a short section each).
- [ ] README and locale home pages: revisit the NHS England merger into DHSC once the planned 2027 transition completes.
- [ ] Have native speakers review the home pages, Welsh health board terminology, ODS/TRUD updates, and prescribing example in zh-cn, hi-in, cy-gb, and ar-eg.

## Release process

- [ ] Release the nhs-ods fix for current ODS exports (status names, role ids, `eauth.csv`): the published 0.0.5 cannot read the real `eauth.csv` and does not see `INACTIVE`. Then publish nhs-fake and nhs-cli (neither is on crates.io yet).
- [ ] Homebrew: tag `nhs-cli-v0.0.1`, create the public tap `nhs-rust/homebrew-tap` with `Formula/nhs.rb` from `bin/brew-formula 0.0.1`, check `brew install nhs-rust/tap/nhs` and `brew test nhs`, then add the install command to the READMEs (all 11 locales).
- [ ] apt: choose a signing key and a host for the repository (for example GitHub Pages on a new `nhs-rust/apt`), run `bin/build-deb` and `bin/apt-repo KEY_ID`, publish `target/apt/`, then document the setup steps and `apt install nhs` in the READMEs (all 11 locales). Back up the key: users must trust a new one if it is lost.
- [ ] Remote mirrors: `origin` pushes to GitHub, GitLab, and Codefloe. Create `nhs-rust/nhs-rust` on Codeberg before re-adding `git@codeberg.org:nhs-rust/nhs-rust.git` as a `pushurl`.
- [ ] Site deploys need `gh workflow run deploy.yml -R nhs-rust/nhs-rust.github.io` after locale or crate changes, because pushes to this repo do not trigger the pages repo. Consider automating that (for example a `repository_dispatch` from this repo's CI).

## Translations

- [ ] Deferred: the other 35 languages in `spec/locales-for-global-sharing-with-svelte/locales.tsv`. Translate them only when asked.
- [ ] Keep the 11 locales in step when crate docs change (see `spec/locale/index.md`).
