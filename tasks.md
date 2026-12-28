# Tasks

Pending work for the nhs-rust monorepo, in priority order within each section. Updated 2026-12-27. The order of the larger steps is in `plan.md`.

## December 26 audit and follow-up review

R1–R16 refer to the [audit of 2026-12-26](https://github.com/nhs-rust/nhs-rust/blob/3ecf3c9/docs/audits/2026-12-26.md), which includes reproductions and proposed regression tests. The follow-up review compared changes with their parent commits.

### P0

- [x] R1. Both TRUD list methods now require successful HTTP and API statuses and an explicit `releases` array. Regression tests cover HTTP 503 with a success body, missing and null arrays, a valid empty list and structured API errors.

### P1

- [x] R2. `bin/ci-local` and the pre-push hook propagate change-classification failures, including an invalid base in `--list` mode.
- [x] R3. Check each pushed commit in a clean checkout. Reuse results only for that commit and runner options. Tests cover a dirty checkout, multiple tips and lagging mirrors.
- [ ] R4. The installation docs now explain private GHCR access and a local build. On 2026-12-27 GitHub still reported `private` and `bin/check-container-access` received HTTP 401. After the [visibility change](#release-process), verify both tags and architectures anonymously.
- [x] R5. Both container jobs require a confirmed missing manifest. The self-tests simulate a missing version, an existing tag and an unavailable registry.
- [x] R6. Hosted and local CI run `bin/test-trud-minimal`, which checks that the named integration test passed and builds all targets without default features.
- [x] R7. Replace the three obsolete fixed `.part` assertions from `3df271c` with directory checks that also preserve an unrelated partial download.
- [x] R8. Check the image user, seeded numbers, actual written CSV, nonempty bundle files and exact ODS fields. Test each failure independently.
- [x] R9. Use the retired presentation header to identify a chemical code even without the description. Test the current name-only layout separately.
- [x] Preserve empty and whitespace-only optional strings across dm+d JSON round trips while retaining the XML empty-element convention from `82b79f2`. Cover `BnfVmp` and the shared deserializer.
- [x] Correct the core-to-ODS conversion from `ab2e9d8` and its assertion from `82b79f2`. An invalid NHS number has its own error and keeps the digits hidden.

### P2

- [x] R10. Document the ODS region reader’s empty-input exception in the README and all locales.
- [x] R11. Count lone CR, LF and CRLF correctly in both CSV readers, including quoted and mixed endings.
- [x] R12. Reject zero medicines before creating a standalone fake dm+d release, even with `--force`.
- [x] R13. Document required dm+d sections in the README and all locales. Test the empty supplementary BNF case.
- [x] R14. Qualify lookup complexity for multiple matches and deduplicate GTIN packs with a hash set. Benchmark 256 and 4,096 distinct packs.
- [x] R15. Check intermediate and summary totals before writing either EPD report. Test loss of precision and overflow.
- [x] R16. Separate EPD setup and collection from a sustained streaming benchmark with verified synthetic totals and throughput.
- [x] Restore XML, ZIP and PGP error sources lost in `f87c3bc` via boxed errors. Test the original causes and check TRUD key redaction through the error chain.

### Already fixed in `0e13065` on December 25

- [x] Validate fake EPD requests before opening output and preserve existing files on a failed `--force` replacement. The month check in `7690783` could run after truncation.
- [x] Replace repeated scans of unresolved dm+d history links from `82b79f2` with a linear traversal. Cover both chain orders and branching histories.

## Security and supply chain

The [audit of 2026-12-22](https://github.com/nhs-rust/nhs-rust/blob/c45e382/docs/audits/2026-12-22.md) is closed: everything it found is fixed, or is a task here.

The [audit of 2026-12-25](https://github.com/nhs-rust/nhs-rust/blob/227d526/docs/audits/2026-12-25.md) is closed. All 12 findings are fixed. For R5, `bin/test-ci-local` verifies offline that all three jobs refuse a published tag without requesting any changes. No live release was modified.

- [ ] Recheck `cc`, `curve25519-dalek`, `proc-macro2`, `ureq` and `ureq-proto` with `cargo update` on or after 2026-12-29. The newer versions were below the two-day minimum dependency age on December 27. Cargo audit and Dependabot reported no open advisories.
- [ ] TRUD's server accepts only TLS 1.2 with a classical key exchange (measured 2026-12-24; see `spec/post-quantum-cryptography/inventory.md`). Consider asking NHS England for TLS 1.3 with `X25519MLKEM768`. Measure again, and review the inventory, by 2027-12-24.

## Speed

- [ ] Benchmark a borrowed EPD row type and parallel dm+d parsing on an idle machine. `nhs fake dmd -n 20000` makes 80 MB of dm+d files to parse.

## Quality

- [ ] Review the website's accessibility in full: contrast, keyboard use, and screen readers. Only its structure has been checked.

## Data validation (needs the maintainer's accounts or downloads)

- [ ] nhs-dmd: parse a real weekly dm+d release from TRUD (item 24) and fix any schema mismatches. Today's fixtures are synthetic.
- [ ] nhs-trud: run `examples/download_dmd` with `--features pgp` (which calls `verify_archive_signature`) against the live TRUD API with a real `TRUD_API_KEY`, confirming compatibility with TRUD's live PGP public key and signature.
- [ ] nhs-epd: NHSBSA flagged a data-quality issue in the September 2026 EPD (about 50k items, about £2m NIC, overstated as unidentified). Re-run the check when the corrected file is published.

## Features

- [ ] nhs-ods: more ODS datasets (for example full ICB role reports, and Scotland's ODS API/XML feed). A new kind is no longer a breaking change.
- [ ] nhs-cli: a command to look medicines up in a dm+d release, once a real release has been parsed (see Data validation).

## Documentation

- [ ] README and locale home pages: revisit the NHS England merger into DHSC once the planned 2027 transition completes.
- [ ] Have native speakers review the home pages, Welsh health board terminology, ODS/TRUD updates, and prescribing example, and the nhs-cli and nhs-fake topics in zh-cn, hi-in, cy-gb, and ar-eg.

## Release process

- [ ] GHCR. The [0.2.4 release](https://github.com/nhs-rust/nhs-rust/actions/runs/52036398621) is private. Authenticated reads confirmed that `0.2.4` and `latest` reference the same Linux image index. The index and both images (amd64 and arm64) passed provenance verification. A package administrator needs to enable public access in [package settings](https://github.com/orgs/nhs-rust/packages/container/package/nhs/settings). Then run `bin/check-container-access` and verify a pull and the provenance of `ghcr.io/nhs-rust/nhs:0.2.4` without registry credentials. Update the installation docs and translations when public pulls work.
- [ ] winget. Follow [Microsoft PR #515209](https://github.com/microsoft/winget-pkgs/pull/515209), now updated to 0.2.4. [Windows validation, installation, execution and removal](https://github.com/nhs-rust/nhs-rust/actions/runs/52036705994) passed. The current commit also passed Microsoft's CLA check. After the PR merges and `winget install --id nhs-rust.nhs -e` works from the public catalog, remove the approval notices in the root and CLI READMEs, `llms.txt`, `llms.json`, `skills/nhs-rust-skill/SKILL.md` and the corresponding pages in all 11 locales. Republish the website.
- [x] Push the CLI release tag separately to trigger the binary and container workflows. Both ran for `nhs-cli-v0.2.4`. GitHub skips tag workflows when more than three tags are pushed at once.
- [x] apt: published the signed Debian and Ubuntu (`amd64`, `arm64`) `apt` repository in `nhs-rust/apt` (`https://nhs-rust.github.io/apt`), signed with OpenPGP key `82BF111F447042D14B08AF68D2724C1A0E3153FD`, and updated the READMEs and all 11 locales. Keep the key backed up: users must trust a new one if it is lost.
- [ ] Site deploys need `gh workflow run deploy.yml -R nhs-rust/nhs-rust.github.io` after locale or crate changes, because pushes to this repo do not trigger the pages repo. Consider automating that (for example a `repository_dispatch` from this repo's CI).

## Translations

- [ ] Deferred: the other 35 languages in `spec/locales-for-global-sharing-with-svelte/locales.tsv`. Translate them only when asked.
- [ ] Keep the 11 locales in step when crate docs change (see `spec/locale/index.md`).

## Handoff from Claude (2026-12-28)

Codex was editing this repository at handoff; its uncommitted changes were left as they were.

- [ ] Release a new `nhs-cli` so `cargo install` gets the release-profile fix (`ecdf16a`).
- [ ] Merge or close PR #8 (`container-crate-list`).
- [ ] Take the compatible updates: `cc`, `curve25519-dalek`, `proc-macro2`, `ureq-proto`.
