# Tasks

Pending work for the nhs-rust monorepo, in priority order within each section. Updated 2026-12-23.

## Audit of 2026-12-22

Findings are in `docs/audits/2026-12-22.md`, and the order of work is in `plan.md`. The code fixes are written and tested. What is left:

- [ ] Tell users about the behaviour changes in 0.1.0. They are in `CHANGELOG.md`, but the GitHub release does not mention them. Link the changelog there once it is on `main`.
- [ ] P1 nhs-trud: update `pgp` when it no longer needs the three packages with advisories, then remove them from `.cargo/audit.toml`.
- [ ] Decide whether to pin GitHub Actions to commit hashes. Recommended: yes, with Dependabot to update them.
- [ ] R4, R5: the refusal in `release.yml` to replace a published release has not been tried. Attestation and `SHA256SUMS` worked for nhs-cli 0.0.3.
- [ ] Benchmark a borrowed EPD row type and parallel dm+d parsing on an idle machine. `nhs fake dmd -n 20000` makes 80 MB of dm+d files to parse.

## Quality

- [ ] Decide whether to add a `CODE_OF_CONDUCT.md`.

## Data validation (needs the maintainer's accounts or downloads)

- [ ] nhs-dmd: parse a real weekly dm+d release from TRUD (item 24) and fix any schema mismatches. Today's fixtures are synthetic.
- [ ] nhs-trud: run `examples/download_dmd` with `--features pgp` (which calls `verify_archive_signature`) against the live TRUD API with a real `TRUD_API_KEY`, confirming compatibility with TRUD's live PGP public key and signature.
- [ ] nhs-epd: NHSBSA flagged a data-quality issue in the September 2026 EPD (about 50k items, about £2m NIC, overstated as unidentified). Re-run the check when the corrected file is published.

## Features

- [ ] nhs-ods: non-standard ODS datasets (for example PCNs, full ICB role reports, and Scotland's ODS API/XML feed). PCNs are downloadable as `getReport?report=epcn` from ODS Data Search and Export (12 columns, no header). Adding a kind changes the length of `OrganisationKind::ALL`.
- [ ] nhs-fake: fake TRUD release JSON.
- [ ] nhs-cli: a command to look medicines up in a dm+d release, once a real release has been parsed (see Data validation).

## Documentation

- [ ] Add topic pages for nhs-cli and nhs-fake in all 11 locales (the home pages have a short section each), and mention `nhs ods` and `nhs fake dmd` there once nhs-cli 0.1.1 is released.
- [ ] README and locale home pages: revisit the NHS England merger into DHSC once the planned 2027 transition completes.
- [ ] Have native speakers review the home pages, Welsh health board terminology, ODS/TRUD updates, and prescribing example in zh-cn, hi-in, cy-gb, and ar-eg.

## Release process

- [ ] Release nhs-fake 0.1.1 and nhs-cli 0.1.1, with `nhs ods`, `nhs fake dmd`, and a plain `nhs` that exits with status 0. nhs-cli must then require nhs-fake 0.1.1. Submit that version to winget, not 0.1.0, which would probably get `Validation-Executable-Error` again.
- [ ] winget: `nhs-rust.nhs` 0.0.3 is submitted as https://github.com/microsoft/winget-pkgs/pull/515209. It has the label `Validation-Executable-Error`, probably because `nhs` with no arguments exits with status 2; a comment naming `nhs.exe --version` asks an administrator to clear it. Once it is merged, submit the next version, and remove the "waiting for approval" notes from `README.md`, `nhs-cli/README.md`, `llms.txt`, `llms.json` and `skills/nhs-rust-skill/SKILL.md`. The locale pages have no such note, so publish the website after the merge.
- [ ] apt: choose a signing key and a host for the repository (for example GitHub Pages on a new `nhs-rust/apt`), run `bin/build-deb` and `bin/apt-repo KEY_ID`, publish `target/apt/`, then replace the build-it-yourself steps in the READMEs with the repository setup and `apt install nhs` (all 11 locales). Back up the key: users must trust a new one if it is lost.
- [ ] Remote mirrors: `origin` pushes to GitHub, GitLab, and Codefloe. Create `nhs-rust/nhs-rust` on Codeberg before re-adding `git@codeberg.org:nhs-rust/nhs-rust.git` as a `pushurl`.
- [ ] Site deploys need `gh workflow run deploy.yml -R nhs-rust/nhs-rust.github.io` after locale or crate changes, because pushes to this repo do not trigger the pages repo. Consider automating that (for example a `repository_dispatch` from this repo's CI).

## Translations

- [ ] Deferred: the other 35 languages in `spec/locales-for-global-sharing-with-svelte/locales.tsv`. Translate them only when asked.
- [ ] Keep the 11 locales in step when crate docs change (see `spec/locale/index.md`).
