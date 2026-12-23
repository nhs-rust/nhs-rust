# Tasks

Pending work for the nhs-rust monorepo, in priority order within each section. Updated 2026-12-22.

## Audit of 2026-12-22

Findings are in `docs/audits/2026-12-22.md`, and the order of work is in `plan.md`. The code fixes are written and tested. What is left:

- [ ] S1, S2 nhs-trud: publish 0.0.7, then a GitHub security advisory. Affected: 0.0.4 to 0.0.6.
- [ ] R6 Raise the `nhs-dmd` `<=0.0.7` limit in `Cargo.toml`, `nhs-epd/Cargo.toml` and `nhs-trud/Cargo.toml` with the next `nhs-dmd` release.
- [ ] Release every crate that changed. nhs-ods, nhs-epd, nhs-dmd and nhs-core have behaviour changes that need a note: see step 2 of `plan.md`.
- [ ] R1 Publish `nhs-fake`, `nhs-cli` and `nhs` to crates.io; until then `cargo install nhs-cli` in the docs fails.
- [ ] P1 nhs-trud: update `pgp` when it no longer needs the three packages with advisories, then remove them from `.cargo/audit.toml`.
- [ ] Decide whether to pin GitHub Actions to commit hashes. Recommended: yes, with Dependabot to update them.
- [ ] R4, R5: watch the next release of nhs-cli. The new steps in `release.yml` (attestation, `SHA256SUMS`, and the refusal to replace a published release) have not run yet.
- [ ] Benchmark a borrowed EPD row type and parallel dm+d parsing on an idle machine.

## Quality

- [ ] Decide whether to add a `CODE_OF_CONDUCT.md`.

## Data validation (needs the maintainer's accounts or downloads)

- [ ] nhs-dmd: parse a real weekly dm+d release from TRUD (item 24) and fix any schema mismatches. Today's fixtures are synthetic.
- [ ] nhs-trud: run `examples/download_dmd` with `--features pgp` (which calls `verify_archive_signature`) against the live TRUD API with a real `TRUD_API_KEY`, confirming compatibility with TRUD's live PGP public key and signature.
- [ ] nhs-epd: NHSBSA flagged a data-quality issue in the September 2026 EPD (about 50k items, about £2m NIC, overstated as unidentified). Re-run the check when the corrected file is published.

## Features

- [ ] nhs-ods: non-standard ODS datasets (for example PCNs, full ICB role reports, and Scotland's ODS API/XML feed). PCNs are downloadable as `getReport?report=epcn` from ODS Data Search and Export (12 columns, no header). Adding a kind changes the length of `OrganisationKind::ALL`.
- [ ] nhs-fake: fake dm+d XML releases and TRUD release JSON; `nhs fake` covers ODS, EPD, and NHS numbers today.
- [ ] nhs-cli: commands beyond `fake` (for example ODS lookup).

## Documentation

- [ ] Add topic pages for nhs-cli and nhs-fake in all 11 locales (the home pages have a short section each).
- [ ] README and locale home pages: revisit the NHS England merger into DHSC once the planned 2027 transition completes.
- [ ] Have native speakers review the home pages, Welsh health board terminology, ODS/TRUD updates, and prescribing example in zh-cn, hi-in, cy-gb, and ar-eg.

## Release process

- [ ] winget: release nhs-cli 0.0.3, the first version with Windows binaries, by pushing the tag `nhs-cli-v0.0.3`. Then run `bin/winget-manifests 0.0.3`, check the result on Windows with `winget validate` and `winget install --manifest`, and open a pull request to `microsoft/winget-pkgs`. Once it is merged, add `winget install nhs-rust.nhs` to the READMEs, `llms.txt` and all 11 locales.
- [ ] apt: choose a signing key and a host for the repository (for example GitHub Pages on a new `nhs-rust/apt`), run `bin/build-deb` and `bin/apt-repo KEY_ID`, publish `target/apt/`, then replace the build-it-yourself steps in the READMEs with the repository setup and `apt install nhs` (all 11 locales). Back up the key: users must trust a new one if it is lost.
- [ ] Remote mirrors: `origin` pushes to GitHub, GitLab, and Codefloe. Create `nhs-rust/nhs-rust` on Codeberg before re-adding `git@codeberg.org:nhs-rust/nhs-rust.git` as a `pushurl`.
- [ ] Site deploys need `gh workflow run deploy.yml -R nhs-rust/nhs-rust.github.io` after locale or crate changes, because pushes to this repo do not trigger the pages repo. Consider automating that (for example a `repository_dispatch` from this repo's CI).

## Translations

- [ ] Deferred: the other 35 languages in `spec/locales-for-global-sharing-with-svelte/locales.tsv`. Translate them only when asked.
- [ ] Keep the 11 locales in step when crate docs change (see `spec/locale/index.md`).
