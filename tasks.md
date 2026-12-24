# Tasks

Pending work for the nhs-rust monorepo, in priority order within each section. Updated 2026-12-24. The order of the larger steps is in `plan.md`.

## Security and supply chain

The [audit of 2026-12-22](https://github.com/nhs-rust/nhs-rust/blob/c45e382/docs/audits/2026-12-22.md) is closed: everything it found is fixed, or is a task here.

- [ ] Decide whether to pin GitHub Actions to commit hashes. Recommended: yes, with Dependabot to update them. Dependabot alerts are off for both repositories; turning them on would also cover the website's packages, which nothing checks on a schedule today.
- [ ] R5: the refusal in `release.yml` to replace a published release has not been tried.
- [ ] TRUD's server accepts only TLS 1.2 with a classical key exchange (measured 2026-12-24; see `spec/post-quantum-cryptography/inventory.md`). Consider asking NHS England for TLS 1.3 with `X25519MLKEM768`. Measure again, and review the inventory, by 2027-12-24.
- [ ] Decide whether `nhs_dmd::Error` and `nhs_trud::Error` should stop holding error types from `quick-xml`, `pgp` and `zip`. While they do, each breaking update of those packages is a breaking release here, as 0.2.0 was.

## Speed

- [ ] Benchmark a borrowed EPD row type and parallel dm+d parsing on an idle machine. `nhs fake dmd -n 20000` makes 80 MB of dm+d files to parse.

## Quality

- [ ] Decide whether to add a `CODE_OF_CONDUCT.md`.
- [ ] Review the website's accessibility in full: contrast, keyboard use, and screen readers. Only its structure has been checked.

## Data validation (needs the maintainer's accounts or downloads)

- [ ] nhs-dmd: parse a real weekly dm+d release from TRUD (item 24) and fix any schema mismatches. Today's fixtures are synthetic.
- [ ] nhs-trud: run `examples/download_dmd` with `--features pgp` (which calls `verify_archive_signature`) against the live TRUD API with a real `TRUD_API_KEY`, confirming compatibility with TRUD's live PGP public key and signature.
- [ ] nhs-epd: NHSBSA flagged a data-quality issue in the September 2026 EPD (about 50k items, about £2m NIC, overstated as unidentified). Re-run the check when the corrected file is published.

## Features

- [ ] nhs-ods: more ODS datasets (for example full ICB role reports, and Scotland's ODS API/XML feed). A new kind is no longer a breaking change.
- [ ] nhs-fake: fake TRUD release JSON.
- [ ] nhs-cli: a command to look medicines up in a dm+d release, once a real release has been parsed (see Data validation).

## Documentation

- [ ] README and locale home pages: revisit the NHS England merger into DHSC once the planned 2027 transition completes.
- [ ] Have native speakers review the home pages, Welsh health board terminology, ODS/TRUD updates, and prescribing example, and the nhs-cli and nhs-fake topics in zh-cn, hi-in, cy-gb, and ar-eg.

## Release process

- [ ] From 2026-12-26 09:10 UTC, when the two-day age rule accepts `nhs-dmd` and `nhs-trud` 0.2.0, publish `nhs-ods` 0.2.0, `nhs-fake` 0.2.0, `nhs-cli` 0.1.2 and `nhs` 0.2.0, in one `cargo publish` command so that they accept each other. Tag that commit `nhs-ods-v0.2.0`, `nhs-fake-v0.2.0`, `nhs-cli-v0.1.2` and `nhs-v0.2.0`; update the Homebrew formula once `release.yml` finishes; then run `make publish`, because the website already describes these versions. Until then, the `dmd`, `trud` and `pgp` features of `nhs` 0.1.1 use the 0.1.0 crates.
- [ ] winget: `nhs-rust.nhs` 0.0.3 is submitted as https://github.com/microsoft/winget-pkgs/pull/515209. It has the label `Validation-Executable-Error`, probably because `nhs` with no arguments exits with status 2; a comment naming `nhs.exe --version` asks an administrator to clear it. Once it is merged, submit the latest version (0.1.1 or later, in which `nhs` with no arguments exits with status 0; 0.1.0 has the same problem as 0.0.3), and remove the "waiting for approval" notes from `README.md`, `nhs-cli/README.md`, `llms.txt`, `llms.json` and `skills/nhs-rust-skill/SKILL.md`. The 11 locale home pages and nhs-cli topics say the same, so change them too, then publish the website.
- [ ] apt: choose a signing key and a host for the repository (for example GitHub Pages on a new `nhs-rust/apt`), run `bin/build-deb` and `bin/apt-repo KEY_ID`, publish `target/apt/`, then replace the build-it-yourself steps in the READMEs with the repository setup and `apt install nhs` (all 11 locales). Back up the key: users must trust a new one if it is lost.
- [ ] Site deploys need `gh workflow run deploy.yml -R nhs-rust/nhs-rust.github.io` after locale or crate changes, because pushes to this repo do not trigger the pages repo. Consider automating that (for example a `repository_dispatch` from this repo's CI).

## Translations

- [ ] Deferred: the other 35 languages in `spec/locales-for-global-sharing-with-svelte/locales.tsv`. Translate them only when asked.
- [ ] Keep the 11 locales in step when crate docs change (see `spec/locale/index.md`).
