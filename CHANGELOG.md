# Changelog

What changed for people who use the crates or the `nhs` command. Each crate has its own version, and releases are tagged `<crate>-v<version>`. Releases before 23 December 2026 are not listed.

From 0.1.0, Cargo treats `0.1.x` releases as compatible. A breaking change moves a crate to 0.2.0.

## Unreleased

- `nhs-wpd` reads NWSSP's published `ChemSubstance.csv` and `Address.csv`. Version 0.1.0 rejected both. `Address.csv` has no practice name column, so `PracticeAddress::practice_name` is empty and the name, when NWSSP has one, is in `street`. An address row with no practice code is now returned with an empty `practice_code` instead of an error.
- `nhs-fake` and `nhs fake` write the published column layout for Welsh chemical substances and addresses, with three-character locality codes. Output for the same seed differs from 0.3.2.
- `nhs-ods` recognises Welsh records in current exports, which leave the national grouping blank. `Organisation::health_service` returns `NhsWales` for a GP practice or dispensary commissioned by a Welsh local health board (including a few practices with an English grouping, which were `NhsEngland`), for the three Welsh NHS trusts, and for trust sites whose codes start with theirs. The new `TrustSite::health_service` also finds sites by their operator. `Organisation::commissioner` is now set for dispensaries, from column 24.
- `nhs-ods` adds `read_gp_practices_with_settings`, which also returns each practice's prescribing setting as published. `Organisation::prescribing_setting` is `None` both for a blank column and for a role with no legacy number, such as `RO331` (PCC pharmacy).
- `nhs-fake` and `nhs fake` write the published NHS Wales Data Dictionary Administrative Category (`01` to `04`) and Ethnic Group (17 codes) lists, with the dates they became valid. Earlier releases had wrong codes and meanings (`BZ`, for example, is "Gypsy or Irish Traveller", not "Irish"), so replace any copy made from them.
- `nhs fake --force` keeps the permissions of the file it replaces. It used to leave the file readable only by its owner.
- `nhs fake` says so when `--count` is given for a fixed code list, which is written whole.
- `nhs fake all` lists in `wales-dd-organisations.csv` every board that its prescribing rows use.
- Fake Welsh local health boards open on 1 April 1975, so prescribing rows for any month name an open board. Their open dates differ from 0.3.2 for the same seed.
- `nhs ods` with no arguments prints its help and exits with status 0, as `nhs` does. It used to report the missing code and exit with status 2. With any option and no code, it still does.

## nhs-trud 0.4.2 (2026-12-31)

- Security: `Client::download` and `download_and_unzip` now reject an archive file name that contains `:`. On Windows, a release naming a file such as `C:x.zip` would have written it outside the chosen directory. Versions 0.4.1 and earlier are affected.

## nhs 0.4.0, nhs-core 0.1.4, nhs-ods 0.3.2, nhs-epd 0.1.4, nhs-wpd 0.1.0, nhs-trud 0.4.1, nhs-fake 0.3.2 and nhs-cli 0.3.0 (2026-12-30)

- Added `nhs-wpd` (re-exported as `nhs::wpd` behind the `wpd` feature and included in `full`): streaming reader for the NWSSP NHS Wales Monthly GP Prescribing Data Extract (`GPDataFileYYYYMM`, `ChemSubstanceYYYYMM`, and `AddressYYYYMM`) with exact decimal costs, `YearMonth` month bounds, and ODS code helpers.
- `nhs-ods` adds `OrganisationKind::Dispensary` and `read_dispensaries` for `edispensary.csv` (community pharmacies and dispensing appliance contractors across England and Wales), plus `nhs_ods::roles` with published UK role constants (including Welsh `RO142` / `RO148` and `RO182` / `RO94`) and `roles::health_service`.
- `nhs-fake` and `nhs-cli` add dispensary (`nhs-england-and-wales-dispensaries`, `edispensary.csv` in `nhs ods` and `nhs fake all`), NHS Wales prescribing (`nhs-wales-prescribing-dataset`, `nhs-wales-prescribing-chemical-substances`, `nhs-wales-prescribing-addresses`), and NHS Wales Data Dictionary (`datadictionary.wales.nhs.uk`) reference code list (`nhs-wales-data-dictionary-organisations`, `nhs-wales-data-dictionary-specialties`, `nhs-wales-data-dictionary-administrative-categories`, `nhs-wales-data-dictionary-ethnic-groups`, `nhs-wales-data-dictionary-health-geographies`) generation.
- `nhs-core`, `nhs-ods`, and `nhs` add `HealthService` to explicitly distinguish the four devolved UK public health services: **NHS England** (`NhsEngland`), **NHS Wales** (`NhsWales`), **NHS Scotland** (`NhsScotland`), and **Health and Social Care in Northern Ireland** (`HealthAndSocialCareNorthernIreland`). `nhs-ods` adds `OrganisationKind::health_service`, `Organisation::health_service`, and `Directory::by_health_service`.
- Breaking change in `nhs-cli`: renamed all `nhs fake` kinds to long descriptive kebab-case names (`nhs-england-gp-practices`, `nhs-england-trusts`, `nhs-wales-local-health-boards`, `nhs-england-trust-sites`, `nhs-wales-local-health-board-sites`, `nhs-england-sub-icb-locations`, `nhs-england-regions`, `nhs-england-primary-care-networks`, `nhs-england-primary-care-network-memberships`, `nhs-england-prescribing-dataset`, `nhs-uk-dictionary-of-medicines-and-devices`, `nhs-numbers`, and `all`) and removed the previous short names (`epraccur`, `etr`, `wlhb`, `ets`, `wlhbsite`, `eccg`, `eauth`, `epcn`, `epcncorepartnerdetails`, `epd`, `dmd`, `nhs-number`). Updated `nhs fake --help` to move all ODS references to a dedicated end section explaining what ODS is, where it comes from, why it matters, and how `nhs fake` uses it.
- `nhs-epd` rejects ambiguous chemical columns in mixed CSV layouts and invalid decimal exponents such as `2e-+1`, which previously read as `0.2`.
- Added Windows Chocolatey (`choco`) package generation (`bin/choco-package`) and validation/publishing workflow (`.github/workflows/choco.yml`) for `nhs` (`x86_64` and `aarch64`), verifying release archives against `SHA256SUMS`, attesting the `.nupkg`, and pushing to the Chocolatey Community Repository on manual dispatch with `publish=true`.
- Added Windows Scoop (`scoop`) manifest generation (`bin/scoop-manifest`) and validation/publishing workflow (`.github/workflows/scoop.yml`) for `nhs` (`64bit` and `arm64`), verifying release archives against `SHA256SUMS`, attesting `nhs.json`, and pushing `bucket/nhs.json` to `nhs-rust/scoop-bucket` on manual dispatch with `publish=true`.
- The `nhs-trud` example `download_dmd` accepts `--parse` to parse the verified download in a fresh temporary directory and `--parse-only DIR` to check extracted XML offline. Both report record counts.

## nhs-cli 0.2.6 (2026-12-29)

- Set `precise-builds = true` in `dist-workspace.toml` so `cargo-dist` release builds compile only `nhs-cli` instead of the entire workspace.

## nhs-ods 0.3.1, nhs-fake 0.3.1 and nhs-cli 0.2.5 (2026-12-29)

- `nhs-ods` reads NHS trust sites (`ets.csv`) and Welsh local health board sites (`wlhbsite.csv`). Use `read_nhs_trust_sites_with_operators` to keep the operating trust code when supplied.
- The optional `ord` feature in `nhs-ods` reads saved ORD search and organisation XML. It supports date-specific role lookups for Scottish health boards, Scottish GP practices and integrated care boards.
- The optional `fhir` feature in `nhs-ods` reads saved FHIR R4 JSON search pages, organisations and CodeSystem lookups. Historical queries check the operational dates of both the organisation and its role. Search results exclude related organisations marked `include` while still accepting pages that omit the search mode.
- `nhs-cli` 0.2.5 adds `ets` and `wlhbsite` to `nhs fake`, includes both in `nhs fake all`, and reads both CSV files in `nhs ods`. In `nhs-fake` 0.3.1 the two kinds use distinct codes, and each trust site links to its operating trust.
- `cargo install` of the command builds with integer overflow checks again: the published crate now repeats the release profile, which crates.io drops from the workspace root.
- `nhs-cli` 0.2.5 ships shell and PowerShell installers from `cargo-dist`. The release workflow verifies each installer archive against the release manifest, its individual checksum and `sha256.sum`, compares the Homebrew and winget archives with the build outputs, and includes both installers in `SHA256SUMS`.
- The container includes the workspace `Cargo.lock` for package scanners, and Docker builds exclude the same local files as Podman. `bin/check-container-access` verifies both Linux image architectures through their layers.
- Published the signed Debian and Ubuntu `apt` repository (`amd64` and `arm64`) at `https://nhs-rust.github.io/apt`, signed with OpenPGP key `82BF111F447042D14B08AF68D2724C1A0E3153FD` (`sudo apt install nhs`). `bin/apt-repo`, `bin/brew-formula`, and `bin/winget-manifests` verify archives/outputs and stage replacements safely before overwriting.
- `make publish` catches untracked site files before publishing and dispatches a Pages rebuild when only monorepo content changed. Keyboard users can focus scrollable examples and tables, and picker menus stay on screen at narrow widths.

## nhs 0.3.0, nhs-core 0.1.3, nhs-ods 0.3.0, nhs-dmd 0.4.0, nhs-epd 0.1.3, nhs-trud 0.4.0, nhs-fake 0.3.0 and nhs-cli 0.2.4 (2026-12-27)

- `nhs fake dmd` rejects a count of zero before it writes any files.
- `nhs-epd` reads chemical codes from reduced retired exports. The cost examples return an error before writing a report if a total overflows or loses decimal precision.
- `nhs-epd` and `nhs-ods` report physical line numbers for CSV files with lone CR line endings.
- `nhs-dmd` preserves empty and whitespace-only optional JSON strings. GTIN lookup deduplicates packs in expected linear time while preserving their order.
- Breaking change for exhaustive matches on `nhs_ods::Error`. The new `InvalidNhsNumber` variant keeps invalid NHS numbers distinct from invalid ODS codes and hides their digits.
- Breaking change for users of `nhs_dmd::Error::Xml`, `nhs_trud::Error::Zip` and `nhs_trud::Error::Pgp`. Their payloads are now boxed errors. Use `Error::source` for the cause or `to_string()` for the message.
- `nhs-trud` rejects release lists returned with an HTTP error. Successful responses must include a `releases` array. An explicit empty array still means there are no releases.

## nhs 0.2.3, nhs-core 0.1.2, nhs-ods 0.2.2, nhs-dmd 0.3.2, nhs-epd 0.1.2, nhs-trud 0.3.2, nhs-fake 0.2.2 and nhs-cli 0.2.3 (2026-12-26)

- Added a Podman-first OCI container image (`Containerfile` and `.containerignore`) for the `nhs` command: a static musl binary running as non-root (`65532:65532`) on `scratch`.
- Added `bin/container-engine` (prefers `podman`, falls back to `docker`, honours `CONTAINER_ENGINE`), `bin/container` (`build` and `test`), and `make container-build` / `make container-test`.
- Migrated `bin/build-deb` and `bin/apt-repo` to use `bin/container-engine` with fully qualified `docker.io/library/...` base images.
- Added `.github/workflows/container.yml` to build, smoke-test, attest, and publish multi-architecture images (`linux/amd64`, `linux/arm64`) to `ghcr.io/nhs-rust/nhs` on `nhs-cli-v*` releases.
- Updated `thiserror` to 2.0.24.

## nhs 0.2.2 and nhs-cli 0.2.2 (2026-12-25)

- `nhs fake all` and `nhs fake dmd` now name the output path if directory creation fails. On Windows a file in place of a directory could produce an error without the path.

## nhs 0.2.1, nhs-core 0.1.1, nhs-ods 0.2.1, nhs-dmd 0.3.1, nhs-epd 0.1.1, nhs-trud 0.3.1, nhs-fake 0.2.1 and nhs-cli 0.2.1 (2026-12-25)

### All crates

- The minimum supported Rust version is now 1.99, which is two versions before the current one.

### nhs-cli and nhs-fake

- `nhs fake epd` and `nhs fake all` check the reporting month and practice count before creating files. Library callers can use `Fake::validate_epd` for the same check.
- `--force` replaces each regular file only after successfully writing and flushing its replacement. It refuses symlinks and other non-regular files.
- Small `nhs fake all` exports include at least six medicines and enough practices, memberships, networks and Sub-ICB locations to resolve the prescribing rows. `-n` still sets the number of prescribing rows and NHS numbers.
- ODS exports and prescribing practice pools now reject counts above 99,999,999 so generated codes fit in ten characters.

### nhs-epd and nhs-ods

- CSV validation errors now report the physical start line of the row, including after CRLF endings, blank lines and quoted multiline fields.
- The EPD reader rejects duplicate recognised columns, including aliases, and underscores in decimal fields.
- The `nic_by_practice` example rejects files spanning multiple months and quotes CSV fields where needed.

### nhs-dmd

- Both XML readers reject extra records or malformed content after the root element.
- Building an index for long chains of historic identifiers now takes linear time in either order.

### nhs-trud

- ZIP extraction now stops at the configured byte limit, including for nested archives. Previously it wrote one extra byte on overflow.

## nhs 0.2.0, nhs-ods 0.2.0, nhs-dmd 0.3.0, nhs-trud 0.3.0, nhs-fake 0.2.0 and nhs-cli 0.2.0 (2026-12-24)

### nhs

- The `dmd`, `trud`, `pgp`, `ods`, `fake` and `cli` features use the new versions of those crates, so the changes below and in nhs-dmd 0.2.0 and nhs-trud 0.2.0 apply.

### nhs-dmd and nhs-trud

- `nhs_dmd::Error::Xml`, `nhs_trud::Error::Pgp` and `nhs_trud::Error::Zip` now hold the message as a `String`, not an error from `quick-xml`, `pgp` or `zip`. The text is the same. So an update to one of those packages will no longer be a breaking change here.
- The `From` conversions from those packages' errors are gone.
- Both `Error` types are now `#[non_exhaustive]`, so a `match` on one needs a `_` arm.
- A dm+d file or archive that cannot be read, as when a disk fails, is now always `Error::Io`.

### nhs-ods

- Added primary care networks: `OrganisationKind::PrimaryCareNetwork` and `read_primary_care_networks`, for `epcn.csv`.
- Added `read_network_memberships` and `NetworkMembership`, which say which GP practices are in which network (`epcncorepartnerdetails.csv`).
- Added `Organisation::commissioner`, the Sub-ICB location or Welsh local health board that commissions a GP practice or network. If your code builds an `Organisation`, add this field. A practice whose commissioner is not a valid ODS code is now an error.
- `OrganisationKind` is now `#[non_exhaustive]`, so a `match` on it needs a `_` arm, and a new kind will not be a breaking change again. `OrganisationKind::ALL` is now a slice: write `for &kind in OrganisationKind::ALL`.

### nhs-fake

- Added fake primary care networks, and `Fake::write_network_memberships` for the practices in them. Everything else is the same as before for each seed. It is 0.2.0 because it re-exports `OrganisationKind`.
- Added `Fake::write_trud_releases` and `Fake::TRUD_ARCHIVE`, to test code that uses nhs-trud with a server of your own instead of TRUD's.

### nhs-cli

- `nhs fake` now gives different data on each run. It prints the seed that it picked to standard error, and `--seed` with that number and the same options repeats the run exactly. Before, a run without `--seed` always used seed 1: if you rely on that, add `--seed 1`.
- `nhs ods` also reads `epcn.csv`.
- Added `nhs fake epcn` and `nhs fake epcncorepartnerdetails`. `nhs fake all` writes them too.

## nhs-dmd 0.2.0 and nhs-trud 0.2.0 (2026-12-24)

Nothing changes in how they read or check data. They are 0.2.0 because their error types contain types from the updated packages.

### nhs-dmd

- Updated `quick-xml` to 0.43. `Error::Xml` holds its `DeError`, so if your own code uses `quick-xml` with that error, update it too.

### nhs-trud

- Updated `pgp` to 0.23, for the optional `pgp` feature. It no longer brings in the versions of `rsa`, `crypto-bigint` and `curve25519-dalek` that have security advisories (RUSTSEC-2023-0071, RUSTSEC-2026-0387 and RUSTSEC-2026-0620). They were not known to affect this crate, which only checks signatures. `Error::Pgp` holds an error from `pgp`, so if your own code uses `pgp` with that error, update it too.

## nhs 0.1.1 (December 2026)

- The `cli` and `fake` features now require nhs-cli 0.1.1 and nhs-fake 0.1.1, so `nhs::cli` has `nhs ods` and `nhs::fake` has `write_dmd`.

## nhs-cli 0.1.1 and nhs-fake 0.1.1 (2026-12-23)

### nhs-cli

- Added `nhs fake dmd`, which writes a fake dm+d release. `nhs fake all` writes one too, in `dmd` inside the output directory.
- Added `nhs ods`, which looks ODS codes up in the published CSV exports and says whether each organisation was open on a date.
- `nhs` with no arguments still prints its help, but now to standard output and with exit status 0. It was status 2, on standard error.

### nhs-fake

- Added `Fake::write_dmd` and `DmdFile`, for fake dm+d releases that `nhs-dmd` reads. The medicines in the prescribing rows are in them.

## 0.1.0 (2026-12-23)

Every crate moved to 0.1.0 together. The readers now report damaged data that they used to accept, so a file that loaded before may now return an error.

### Changes that may need action

- **nhs-ods**
  - `Dormant` and `Proposed` organisations no longer count as open. If a dormant organisation has a close date, `is_open_on` and `lookup_on` use that date.
  - A region export (`eauth.csv`) in which no row is a region is an error, `Error::NoRegions`.
  - Status names ignore case, so `active` is `Status::Active` and not `Status::Other`.
- **nhs-epd**
  - A row with a different number of columns from the header is an error, as when a download was cut short.
  - A row with no practice code or no presentation code is an error, and so is an `UNIDENTIFIED` value that is not known.
  - `YearMonth::new` returns `None` for years after 9999.
- **nhs-dmd**
  - A release file without its main section is an error, not an empty list.
  - GTINs match with or without a leading zero, so 13 and 14 digit forms of a code find the same pack.
  - Historic codes are followed through chains: if 1 became 2 and 2 became 3, then 1 finds 3.
- **nhs-core**
  - `0000000000` is not a valid NHS number. It passes the check digit test, but is used as a placeholder.
- **nhs-fake**
  - Prescribing rows differ from earlier versions for the same seed. ODS exports and NHS numbers do not.

If you match every variant of `nhs_ods::Error` or `nhs_epd::Error`, add the new ones.

## nhs-cli 0.0.3 (2026-12-23)

- Added Windows binaries, for x64 and Arm.

## nhs-trud 0.0.7 (2026-12-23)

A security release. Update if you use 0.0.4 to 0.0.6: see [GHSA-64xr-ffwh-p66c](https://github.com/nhs-rust/nhs-rust/security/advisories/GHSA-64xr-ffwh-p66c).

- Added `verify_archive_signature` and `verify_archive_signature_with_key` (feature `pgp`), which check the archive itself against TRUD's signed checksum file.
- Added `Limits` and `Client::with_limits` for timeouts and size limits, and `unzip_with_limit`. Downloads and extraction now stop with `Error::TooLarge` at a limit.
- Several downloads of one release can run at once.
- If you match every variant of `nhs_trud::Error`, add the new ones.
