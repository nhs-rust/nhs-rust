# Tasks

Pending work for the nhs-rust monorepo, in priority order within each section. Updated 2027-01-01. The order of the larger steps is in `plan.md`.

## Next: release the fixes

Committed and pushed, not yet published. Wait until 12:04 UTC on 2 January 2027, when `nhs-trud` 0.4.2 reaches the 2-day publish age. Do not override that rule. Follow the Release section of `skills/nhs-rust-maintainer-skill/SKILL.md`.

- [ ] Bump `nhs` 0.4.0 to 0.4.1, `nhs-ods` 0.3.2 to 0.3.3, `nhs-wpd` 0.1.0 to 0.1.1, `nhs-fake` 0.3.2 to 0.3.3 and `nhs-cli` 0.3.0 to 0.3.1, with the `version` of each path dependency on them, `ARG VERSION` in `Containerfile` and `Cargo.lock`. Move the "Unreleased" entries in `CHANGELOG.md` under a heading for these versions. On 2027-01-01 `cargo semver-checks` asked for no more than a patch release of `nhs-ods`, `nhs-wpd`, `nhs-fake` and `nhs-cli`.
- [ ] Publish the five crates in one command, after a dry run, and tag each one `<crate>-v<version>`. Push `nhs-cli-v0.3.1` on its own to start the binary and container workflows.
- [ ] Publish the Homebrew formula, apt repository, winget manifests and Chocolatey package for 0.3.1, then `make publish`. Signing the apt repository may ask for the key's passphrase. Scoop waits for its bucket (see [Release process](#release-process)).
- [ ] Decide whether to yank `nhs-wpd` 0.1.0, which cannot read the published files, once 0.1.1 is out.

## December 31 audit

A1–A15, S1 and S2 refer to the [audit of 2026-12-31](https://github.com/nhs-rust/nhs-rust/blob/2255154/docs/audits/2026-12-31.md), which includes reproductions and proposed regression tests.

### P0

- [x] A1. `nhs-wpd` reads the published `ChemSubstance.csv` and `Address.csv`, checked on archives for June 2019, June 2023 and October 2026.
- [ ] Release the fixes below; see [Next](#next-release-the-fixes). `nhs-trud` 0.4.2 was released on 31 December.

### P1

- [x] A2. Welsh records are classified from the commissioning board and the Welsh trust codes, checked against the live exports of 31 December 2026.
- [x] A3. The NHS Wales ethnic group and administrative category lists are the published ones.
- [x] A4. The fixtures follow the published files.
- [x] A5. The pre-push hook takes its crate list from `bin/ci-changes`, which a self-test compares with the workspace.

### P2

- [x] A6. `nhs fake --force` keeps the file mode.
- [x] A7. `nhs fake` says that `--count` does not apply to the fixed lists.
- [x] A8. `wales-dd-organisations.csv` covers the boards in `wpd.csv`.
- [x] A9. Fake boards open before any month of prescribing rows.
- [x] A10. `read_gp_practices_with_settings` keeps the published setting. `RO331` has no legacy number, so none was invented.
- [x] A11. The invented-data statements name the two published lists.
- [x] A12. The Chocolatey notices give the state on 31 December.
- [x] A13. Winget validation passed for 0.3.0 ([run `52976418767`](https://github.com/nhs-rust/nhs-rust/actions/runs/52976418767)), and the winget pull request now offers it.
- [x] A14. The publishing order and data reader spec include `nhs-wpd`, and the generator version is corrected.
- [x] A15. Scoop publishing refuses a version that is not newer.
- [x] S1. Fixed in `nhs-trud` 0.4.2; see [GHSA-5538-wp6x-g7jc](https://github.com/nhs-rust/nhs-rust/security/advisories/GHSA-5538-wp6x-g7jc).
- [x] S2. See `spec/security/index.md`.

### Follow-up to A1

- [x] A third-party downloader reports that some monthly archives are Latin-1, which `nhs-wpd` would reject. Checked on 2026-12-31: every file in all 103 monthly archives from April 2018 to October 2026 is UTF-8, so no change is needed. December 2025 is published as `gp-data-extract-dec-2025`, not under the usual month name.

## December 26 audit and follow-up review

R1–R16 refer to the [audit of 2026-12-26](https://github.com/nhs-rust/nhs-rust/blob/3ecf3c9/docs/audits/2026-12-26.md), which includes reproductions and proposed regression tests. The follow-up review compared changes with their parent commits.

### P0

- [x] R1. Both TRUD list methods now require successful HTTP and API statuses and an explicit `releases` array. Regression tests cover HTTP 503 with a success body, missing and null arrays, a valid empty list and structured API errors.

### P1

- [x] R2. `bin/ci-local` and the pre-push hook propagate change-classification failures, including an invalid base in `--list` mode.
- [x] R3. Check each pushed commit in a clean checkout. Reuse results only for that commit and runner options. Tests cover a dirty checkout, multiple tips and lagging mirrors.
- [ ] R4. The installation docs explain private GHCR access and a local build. On 2026-12-30 `bin/check-container-access 0.2.6` still received HTTP 401. The checker now verifies the manifests, configurations and layers for both architectures. Tested offline with a simulated registry and a local arm64 Podman export. Repeat against GHCR after the [visibility change](#release-process).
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

- [x] Rechecked both packages on 2026-12-29. Cargo updated `ureq` to 3.6.1. `cargo audit` and `bin/check-crypto` passed.
- [x] Updated `proc-macro2` to 1.0.113 on 2026-12-29 after it reached the two-day minimum age.
- [x] Updated `Cargo.lock` dependencies (`flate2` 1.2.0, `syn` 3.0.12, `thiserror` 2.0.27, `tokio` 1.55.1) on 2026-12-30 (`09ad684`). `cargo audit`, `bin/check-crypto` and `bin/ci-local --full` passed.
- [ ] TRUD's server accepts only TLS 1.2 with a classical key exchange (measured 2026-12-24; see `spec/post-quantum-cryptography/inventory.md`). Consider asking NHS England for TLS 1.3 with `X25519MLKEM768`. Measure again, and review the inventory, by 2027-12-24.

## Speed

- [ ] Run the [reader experiments](spec/tests/reader-performance/index.md) on an idle machine and decide whether to adopt each change. The correctness checks passed on the fixtures and the synthetic release.

## Quality

- [x] Reviewed the EPD and FHIR readers on 2026-12-29. Added regression tests for duplicate chemical columns in mixed layouts, invalid exponent signs and related organisations marked `include` in search pages.
- [x] Fixed `bin/ci-local` skipping Markdown checks for checkouts under `build` or `target`. It now prunes generated directories inside the checkout and reads each Markdown file once.
- [x] Count both paths of a rename in `bin/ci-changes`, matching the pre-push hook. Moving a Rust file to a documentation path still triggers checks for its original crate.
- [x] Checked all 89 pages with axe-core in Chromium at 320 pixels in light mode and 1,280 pixels in dark mode on 2026-12-28. Added keyboard regression tests for the skip link, scrolling and pickers in English and Arabic (`nhs-rust.github.io/scripts/test-accessibility.py`).
- [ ] Check spoken output with a screen reader, including language changes, option announcements, tables and code blocks. The automated checks cover the accessibility tree only.

## Data validation (needs the maintainer's accounts or downloads)

- [x] Added a synthetic end-to-end check of the `download_dmd` example. A loopback server supplies an archive, a signed checksum and a test key. The example checks the download and parses the weekly XML and nested GTIN archive in an empty temporary directory.
- [ ] With a TRUD item 24 subscription and `TRUD_API_KEY` in the environment, run `cargo run --release -p nhs-trud --features pgp --example download_dmd -- --parse downloads`. Confirm that `verify_archive_signature` accepts TRUD's live PGP key and signature.
- [ ] Confirm that the same command parses a real weekly dm+d release and fix any schema mismatches. For existing extracted files use `cargo run --release -p nhs-trud --example download_dmd -- --parse-only DIR`. This offline mode skips archive verification.
- [x] On 2026-12-28, verified the SHA-256 of [NHSBSA’s corrected September 2026 EPD](https://opendata.nhsbsa.net/dataset/english-prescribing-dataset-epd-with-snomed-code), reissued on 23 December as resource `73286f36-5d52-464e-800b-666c7e20fa67`. `nhs-epd` parsed all 18,386,869 rows as September. Item, NIC and actual cost totals accumulated without overflow or loss of precision, both overall and for rows marked `UNIDENTIFIED=Y`. The check covered the replacement file only. NHSBSA Copyright 2021-2026.

## Features

- [x] Read NHS trust and Welsh local health board sites in `nhs-ods`. On 2026-12-28 the lookup example loaded all 46,605 rows of `ets.csv` and 924 rows of `wlhbsite.csv`. Open and closed samples matched both reports.
- [x] Add `ets.csv` and `wlhbsite.csv` to `nhs ods`, `nhs fake` and `nhs fake all`. Distinct site codes and operating trust links are tested. A seeded comparison confirmed that the 19 existing files are unchanged.
- [x] Read explicit integrated care board roles (`RO318`) from [ORD organisation XML](https://digital.nhs.uk/services/organisation-data-service/organisation-data-service-apis/technical-guidance-ord/organisation-endpoint). Checked all 48 records from the role search on 2026-12-28. The search summaries give primary role `RO261`. Use detail records for role dates and distinguish operational from legal periods.
- [x] Read saved ORD search and detail XML for Scottish organisations with the optional `nhs-ods` feature `ord`. Checked all 14 Scottish board records (`RO190`) and two Scottish GP practices (`RO227`), one active and one inactive.
- [x] Reviewed the [ORD transition to FHIR R4](spec/data-readers/ord-to-fhir.md) on 2026-12-28. Keep the saved XML readers.
- [x] Added optional `nhs-ods` feature `fhir` for saved R4 search pages, organisations and historical CodeSystem lookups. [Compared three organisations and six role assignments](spec/data-readers/ord-to-fhir.md#comparison-on-29-december-2026) with ORD on 2026-12-29. Operational histories agreed. FHIR supplied additional legal dates.
- [ ] nhs-cli: a command to look medicines up in a dm+d release, once a real release has been parsed (see Data validation).

## Documentation

- [ ] README and locale home pages: revisit the NHS England merger into DHSC once the planned 2027 transition completes.
- [ ] Have native speakers review the home pages, Welsh health board terminology, ODS (including FHIR) and TRUD updates, and prescribing example, and the nhs-cli and nhs-fake topics in zh-cn, hi-in, cy-gb, and ar-eg.

## Release process

- [x] On 2026-12-29, regenerated the 0.2.4 packages from the six public CLI archives. The Homebrew formula, four bottle hashes and three winget manifests matched the saved release. Added offline regression tests for failed downloads, checksums and packaging.
- [x] On 2026-12-29, tested apt rebuild recovery across eight simulated failures. Rebuilt an isolated repository from the 0.2.4 packages with a disposable key, verified both signatures and package hashes, and installed and ran the CLI offline in Debian containers on amd64 and arm64.
- [x] On 2026-12-29, verified the checksums and extraction of all five pinned cargo-dist 0.33.1 host archives. Fixed Windows ZIP extraction and checked the draft workflow with simulated 0.2.5 assets for six targets. No release was published.
- [ ] GHCR. The [0.2.4 release](https://github.com/nhs-rust/nhs-rust/actions/runs/52036398621) is private. Authenticated reads confirmed that `0.2.4` and `latest` reference the same Linux image index. The index and both images (amd64 and arm64) passed provenance verification. A package administrator needs to enable public access in [package settings](https://github.com/orgs/nhs-rust/packages/container/package/nhs/settings). Then run `bin/check-container-access 0.2.4` and verify a pull and the provenance of `ghcr.io/nhs-rust/nhs:0.2.4` without registry credentials. Update the installation docs and translations when public pulls work.
- [ ] winget. [Microsoft PR #515209](https://github.com/microsoft/winget-pkgs/pull/515209), updated to 0.3.0, was merged on 1 January 2027. [Windows validation, installation, execution and removal](https://github.com/nhs-rust/nhs-rust/actions/runs/52036705994) passed. The current commit also passed Microsoft's CLA check. Once `winget install --id nhs-rust.nhs -e` works from the public catalog (not yet tried; it needs Windows), remove the approval notices in the root and CLI READMEs, `llms.txt`, `llms.json`, `skills/nhs-rust-skill/SKILL.md` and the corresponding pages in all 11 locales. Republish the website.
- [ ] Chocolatey. Follow moderation on the Chocolatey Community Repository (0.2.6 was approved on 30 December 2026; 0.3.0 was still in moderation on 31 December). Once `choco install nhs` gives the latest release, drop the dated lag notices in the root and CLI READMEs, `llms.txt`, `llms.json` and the `nhs-cli` pages in all 11 locales, and republish the website.
- [ ] Scoop. Create the `nhs-rust/scoop-bucket` repository, configure the `SCOOP_BUCKET_TOKEN` repository secret (with `contents: write` on `nhs-rust/scoop-bucket`), and run `gh workflow run scoop.yml -f tag=nhs-cli-vVERSION -f publish=true` after a published CLI release. Once `scoop bucket add nhs-rust https://github.com/nhs-rust/scoop-bucket` and `scoop install nhs-rust/nhs` work, remove the pending notices in the root and CLI READMEs, `llms.txt`, `llms.json`, `skills/nhs-rust-skill/SKILL.md` and the corresponding pages in all 11 locales, and republish the website.
- [x] Push the CLI release tag separately to trigger the binary and container workflows. Both ran for `nhs-cli-v0.2.4`. GitHub skips tag workflows when more than three tags are pushed at once.
- [x] apt: published the signed Debian and Ubuntu (`amd64`, `arm64`) `apt` repository in `nhs-rust/apt` (`https://nhs-rust.github.io/apt`), signed with OpenPGP key `82BF111F447042D14B08AF68D2724C1A0E3153FD`, and updated the READMEs and all 11 locales. Keep the key backed up: users must trust a new one if it is lost.
- [x] After pushing the monorepo, `make publish` now dispatches the Pages workflow when the site subtree is unchanged. Tested offline.
- [x] Confirm the first locale-only deployment on GitHub after the publish script changes land. Confirmed on 2026-12-30: after pushing doc and locale-only changes (`7f3a60f`), `make publish` detected the unchanged `nhs-rust.github.io` subtree and dispatched [`deploy.yml` run `52694195883`](https://github.com/nhs-rust/nhs-rust.github.io/actions/runs/52694195883), which rebuilt and deployed the updated site.

## Translations

- [ ] Deferred: the other 35 languages in `spec/locales-for-global-sharing-with-svelte/locales.tsv`. Translate them only when asked.
- [ ] Keep the 11 locales in step when crate docs change (see `spec/locale/index.md`).

## Handoff from Codex (2026-12-29)

At handoff, local `main` was five commits ahead of `origin/main`. The working tree was clean before this handoff edit. Nothing was pushed, tagged, published or deployed during this work.

| Commit | Completed work |
|---|---|
| `6887d5c` | Added ODS sites, ORD and FHIR role histories, CLI and generator support, dm+d validation examples and translations. Prepared the coordinated release and fixed Pages and Windows packaging. |
| `315be56` | Rejected ambiguous EPD chemical columns and malformed exponents. Excluded related FHIR entries from search matches. |
| `e5acd8f` | Staged apt rebuilds and added rollback tests. |
| `71ecc89` | Checked Homebrew and winget downloads against release checksums and preserved prior bottles on failure. |
| `dcc0a66` | Verified anonymous container downloads through the image layers for both Linux architectures. |

After the reader fixes, 224 workspace tests and 18 doctests passed, along with Clippy, Rust 1.99 and 1.100 checks, the site build and checks of both updated topics in all 11 locales. At `dcc0a66`, `bin/test-ci-local` passed 210 assertions and eight registry tests. The registry tests used synthetic responses. A separate loopback check used a local arm64 image and confirmed that redirects omitted the token.

### Follow-up review fixes (2026-12-29)

- Fixed `bin/ci-local`, `bin/test-coverage` and `bin/make-ci-minimum-supported-rust-version` to strip `kache/shims` and prefer `rustup`’s `cargo` over system/Homebrew `cargo`, fixing `bin/ci-local --full`’s `msrv` gate and ensuring local checks use the pinned `1.101.0` toolchain.
- Added an automated `N-2` MSRV (`1.99` / `1.100` for Rust `1.101.0`) consistency check and `kache/shims` check to `bin/test-ci-local`. Verified that `1.101.0` is still the latest stable Rust release (`1.102.0` is scheduled for 2027-02-04), so `N-2` remains `1.99`.
- Added the missing `fhir` reader summary to `README.md`, all 11 locale home pages (`locales/*/index.md`) and `nhs-rust.github.io/src/lib/schema.ts`, and unified Chinese ICB terminology and spacing.
- Refreshed `spec/tests/reader-performance/experiment.patch` to apply with zero offset and re-verified reader experiment correctness (`--test`); machine load remained high so idle timings stay pending.
- Updated `proc-macro2` to `1.0.113`. Re-checked `bin/check-container-access 0.2.4` (`HTTP 401`, still private), `microsoft/winget-pkgs#515209` (`OPEN`) and `nhs-rust/nhs-rust#8` (`OPEN`).

### Where to resume

- [x] Run `bin/ci-local --full` and repeat `cargo publish --locked --dry-run -p nhs-ods -p nhs-fake -p nhs-cli` from a clean checkout before release. Both passed on 2026-12-29 after the review fixes and `proc-macro2` 1.0.113 update (15/15 `bin/ci-local --full` gates, 99.39% line coverage via `COVERAGE_MIN=99 bin/test-coverage`, and `bin/container build` + `bin/container test` on `nhs:0.2.5`). The `nhs-epd` changes in `315be56` are outside that three-crate release.
- [x] Retry `cargo update -p proc-macro2` after 2026-12-29 18:43:48 UTC. Updated to `1.0.113`. See [Security and supply chain](#security-and-supply-chain).
- [ ] Resume [real dm+d validation](#data-validation-needs-the-maintainers-accounts-or-downloads) when a TRUD item 24 key or extracted weekly release is available. Neither was available locally. Keep the medicine lookup command pending until a real release parses.
- [ ] Run the [reader comparisons](spec/tests/reader-performance/index.md) twice on an idle machine. Correctness passed. The last 25 samples peaked at 79% idle, so no timings were recorded. Record both decisions in `plan.md`.
- [ ] Follow the [release process](#release-process) for GHCR and winget. On 2026-12-30, `bin/check-container-access 0.2.6` still returned HTTP 401 anonymously and `microsoft/winget-pkgs#515209` remained open; Windows winget validation passed for `nhs-cli-v0.2.6` ([run `52648899967`](https://github.com/nhs-rust/nhs-rust/actions/runs/52648899967)), and locale-only Pages deployment passed ([run `52694195883`](https://github.com/nhs-rust/nhs-rust.github.io/actions/runs/52694195883)).

### Carried over from Claude (2026-12-28)

- [x] Release `nhs-ods` 0.3.1, `nhs-fake` 0.3.1 and `nhs-cli` 0.2.5 together for the site readers, ORD and FHIR support, generators and release-profile fix (`ecdf16a`). Published `nhs-ods` 0.3.1, `nhs-fake` 0.3.1 and `nhs-cli` 0.2.5 to crates.io on 2026-12-30, then followed up with `nhs-cli` 0.2.6 (`0da21b5`, adding `precise-builds = true` in `dist-workspace.toml`) across crates.io, GitHub Releases (`nhs-cli-v0.2.6`), GHCR, GitHub Pages, `nhs-rust/apt`, `nhs-rust/homebrew-tap` and Windows winget validation ([run `52648899967`](https://github.com/nhs-rust/nhs-rust/actions/runs/52648899967)).
- [x] Resolve [PR #8](https://github.com/nhs-rust/nhs-rust/pull/8). Closed on 2026-12-30 and deleted the `container-crate-list` branch; its lockfile change is incorporated on `main` with a passing Linux arm64 smoke test.
- [x] Updated `cc` to 1.16.0, `curve25519-dalek` to 5.1.1, `proc-macro2` to 1.0.112 and `ureq-proto` to 0.7.3.
