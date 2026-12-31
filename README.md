# nhs

Rust crates for the National Health Service (NHS) in England: its organisation codes, its medicines dictionary, its prescribing data, and the service that distributes its reference files.

- Website: https://nhs-rust.github.io/ (in English, Chinese, Hindi, Welsh, and Arabic)
- Repository: https://github.com/nhs-rust/nhs-rust

## The four UK health services

The UK has no single NHS. Health is devolved, so each of the four UK nations runs its own public health service, with its own bodies, rules, and data:

- **NHS England** (England): the primary focus of these crates — ODS exports, the English Prescribing Dataset (EPD), dm+d, and TRUD.
- **NHS Wales** (*GIG Cymru*, Wales): supported via the ODS exports for Welsh local health boards and sites (`wlhb.csv`, `wlhbsite.csv`), shared England-and-Wales GP practice, dispensary/pharmacy, and trust exports (`epraccur.csv`, `edispensary.csv`, `etr.csv`, `ets.csv`), the NWSSP Monthly GP Prescribing Data Extract (`nhs-wpd`), and the UK-wide dm+d dictionary.
- **NHS Scotland** (Scotland): supported via `nhs-ods` 0.3.1+ for Scottish health board (`RO190`) and GP practice (`RO227`) records from saved ORD XML (`ord`) or FHIR R4 JSON (`fhir`), and the UK-wide dm+d dictionary.
- **Health and Social Care in Northern Ireland** (HSC / HSCNI, Northern Ireland): Northern Ireland's public health service is named *Health and Social Care in Northern Ireland* rather than "NHS Northern Ireland". It is represented explicitly alongside the other three services in `nhs_core::HealthService` (re-exported as `nhs::HealthService` and `nhs_ods::HealthService`), and Northern Ireland also uses the UK-wide dm+d dictionary.

The organisations behind the NHS England data:

- **Department of Health and Social Care (DHSC)**: the government department responsible for the NHS in England. In March 2025 the government announced that NHS England would be merged into DHSC, with completion planned for 2027.
- **NHS England**: runs the NHS in England day to day, and sets its data standards.
- **NHS England Digital** (formerly NHS Digital): publishes the Organisation Data Service (ODS) and runs TRUD, the service that distributes NHS terminologies.
- **NHS Business Services Authority (NHSBSA)**: pays pharmacies for the prescriptions they dispense, maintains the Dictionary of Medicines and Devices (dm+d), and publishes prescribing data such as the English Prescribing Dataset.

The organisations that provide care:

- **GP practices**: general practice, the first point of contact for most patients. Practices group into primary care networks (PCNs).
- **NHS trusts**: run hospitals, mental health services, community services, and ambulance services.
- **Integrated care boards (ICBs)**: plan and pay for health services for their area's population.

How a prescription becomes data: a GP or other prescriber writes a prescription, a community pharmacy dispenses it, and NHSBSA pays the pharmacy. NHSBSA then publishes each month's dispensed items, by practice and product, as the English Prescribing Dataset. Each row names the practice by its ODS code and the product by its dm+d code, which is how the crates below fit together.

## Crates

| Crate | Purpose |
|---|---|
| [`nhs`](https://crates.io/crates/nhs) | Thin wrapper: every crate below, behind feature flags. |
| [`nhs-core`](nhs-core/) | Shared types and rules: ODS codes, NHS numbers, UK health services, dates. |
| [`nhs-ods`](nhs-ods/) | Offline Organisation Data Service lookup: GP practices, NHS trusts, Sub-ICB locations, NHS England regions, primary care networks, Welsh local health boards and sites by ODS code. |
| [`nhs-dmd`](nhs-dmd/) | Types and parsers for the Dictionary of Medicines and Devices (dm+d) weekly XML release. |
| [`nhs-trud`](nhs-trud/) | Client for the TRUD API: list releases, download one, verify its SHA-256 checksum, optionally verify PGP signatures, and unzip archives. |
| [`nhs-epd`](nhs-epd/) | Streaming reader for the English Prescribing Dataset (EPD) monthly CSV files, with exact decimal costs. |
| [`nhs-wpd`](nhs-wpd/) | Streaming reader for the NWSSP NHS Wales Monthly GP Prescribing Data Extract CSV files (`GPData`, `ChemSubstance`, `Address`), with exact decimal costs. |
| [`nhs-cli`](nhs-cli/) | The `nhs` command. `nhs fake` generates fake data; `nhs ods` looks ODS codes up. |
| [`nhs-fake`](nhs-fake/) | Deterministic fake data for tests: ODS exports, dm+d releases, prescribing rows, and NHS numbers. |

### nhs

A thin wrapper. It always includes `nhs-core` at the crate root (`nhs::OdsCode`, `nhs::NhsNumber`, `nhs::HealthService`, `nhs::Date`), and adds the other crates as modules when you turn on their features:

| Feature | Module | Crate |
|---|---|---|
| `ods` (default) | `nhs::ods` | `nhs-ods` |
| `dmd` | `nhs::dmd` | `nhs-dmd` |
| `epd` | `nhs::epd` | `nhs-epd` |
| `wpd` | `nhs::wpd` | `nhs-wpd` |
| `trud` | `nhs::trud` | `nhs-trud`, with unzip |
| `pgp` | `nhs::trud` | adds PGP signature verification |
| `fake` | `nhs::fake` | `nhs-fake` |
| `cli` | `nhs::cli` | `nhs-cli`, as a library |
| `full` | all of the above | |

```sh
cargo add nhs                          # ODS lookups
cargo add nhs --features dmd,epd       # plus medicines and prescribing
cargo add nhs --features full          # everything
```

The [`fake_prescribing`](examples/fake_prescribing.rs) example joins fake practices to fake prescribing rows:

```sh
cargo run --example fake_prescribing --features epd,fake
```

### nhs-ods: who is this organisation?

Every NHS organisation has an **ODS code**: for example, a GP practice has a code like `A81001`, and an NHS trust has a code like `RJ1`. Other NHS datasets name organisations only by these codes, so to turn a code into a name, a type, and an open or closed status, you need ODS.

`nhs-ods` loads the ODS CSV exports (`epraccur.csv` for GP practices, `etr.csv` for NHS trusts, `eccg.csv` for Sub-ICB locations, `eauth.csv` for NHS England regions, `epcn.csv` for primary care networks, and `wlhb.csv` for Welsh local health boards) into a `Directory`, then `lookup` tells you whether a code is open, closed, or unknown (`lookup_on` checks as of a given date, and `by_kind`, `by_health_service`, and `open_on` filter the directory). It works offline. Download the exports from NHS England Digital.

`nhs-ods` 0.3.1 or later also reads NHS trust sites (`ets.csv`) and Welsh local health board sites (`wlhbsite.csv`), and adds the optional `ord` feature for saved ORD XML and the optional `fhir` feature for saved FHIR R4 JSON (including CodeSystem role histories) for Scottish boards, Scottish GP practices and integrated care boards (ICBs). Site generation and lookup require `nhs-cli` 0.2.5 or later.

### nhs-dmd: what is this medicine?

The **Dictionary of Medicines and Devices (dm+d)** is the NHS standard list of medicines and medical devices, with a code for each. It is UK-wide, and NHSBSA maintains it with NHS England. It describes each product at five levels, from the substance (for example, "paracetamol") down to a specific brand in a specific pack, and every code is a SNOMED CT identifier.

`nhs-dmd` parses a weekly dm+d release (the unzipped XML files) into Rust types with the lookup tables for its coded fields, and provides `release.index()` for lookups by SNOMED CT code (including historic IDs), GTIN barcode, or supplementary BNF code. Finding a key takes expected O(1) time. Processing k matches takes expected O(k).

### nhs-trud: getting the reference files

**TRUD** (Technology Reference Update Distribution) is how NHS England Digital distributes terminologies such as dm+d and SNOMED CT UK Edition. You need a TRUD account, a subscription to each item (accepting its licence), and an API key.

`nhs-trud` lists an item's releases, downloads one, verifies its size and SHA-256 checksum before keeping the file, can check the archive with TRUD's PGP signature (via the optional `pgp` feature), and can unzip the archive (via the default `unzip` feature, including `download_and_unzip`). It is the companion to `nhs-dmd`: fetch and unzip the dm+d archive with `nhs-trud`, then parse it with `nhs-dmd`.

### nhs-epd: what was prescribed, where, and at what cost?

The **English Prescribing Dataset (EPD)** lists every prescription item written in English primary care and dispensed in the community, by month, practice, and product: the number of items, the quantity, and the cost. NHSBSA publishes it monthly under the Open Government Licence. Each monthly file is about 17 million rows and 7 GB.

`nhs-epd` streams a file one row at a time, so memory stays flat, and reads costs as exact decimals. Each row has Serde support, converts its reporting month cleanly via `YearMonth::first_day` / `last_day`, and gives the practice's ODS code (`nhs-ods`) and, from July 2025, the product's dm+d code (`nhs-dmd`).

### nhs-wpd: what was prescribed in Wales?

The NHS Wales Shared Services Partnership (**NWSSP**) publishes the **Monthly GP Prescribing Data Extract** under the Open Government Licence: presentation-level dispensing rows (`GPDataYYYYMM`) plus companion chemical substance (`ChemSubstance`) and practice address (`Address`) lookup CSVs.

`nhs-wpd` streams `GPData` one row at a time with exact decimal costs (`rust_decimal`), reads both companion lookup tables, and converts health board and practice codes to `OdsCode` values for offline `nhs-ods` lookups.

### nhs-cli and nhs-fake: data to test with

Tests and demos should not need real NHS data. `nhs-fake` generates invented ODS exports, dm+d releases, prescribing rows, and NHS numbers, the same every time for a given seed. `nhs-cli` provides it as a command:

```sh
brew install nhs-rust/tap/nhs   # Homebrew, on macOS or Linux
sudo apt install nhs            # apt, on Debian or Ubuntu (after adding the repository)
winget install nhs              # winget, on Windows
choco install nhs               # Chocolatey, on Windows
scoop install nhs-rust/nhs      # Scoop, on Windows (after adding the nhs-rust bucket)
cargo install nhs-cli           # or with Cargo
podman run --rm ghcr.io/nhs-rust/nhs fake nhs-england-gp-practices -n 10   # requires GHCR read access
nhs fake nhs-england-gp-practices -n 100 -o epraccur.csv
```

The GHCR image is private. Without package access, run `bin/container build` from a checkout and use `nhs:latest` locally. See the [container instructions](nhs-cli/README.md#with-podman-or-docker).

The winget package is [waiting for Microsoft's approval](https://github.com/microsoft/winget-pkgs/pull/515209), and the Scoop bucket (`nhs-rust/scoop-bucket`) awaits initial publishing. Chocolatey moderates each release, so it can lag: on 31 December 2026 it offered 0.2.6, which has the older, shorter `nhs fake` kind names, and 0.3.0 was still in moderation. For the latest release on Windows, [download the ZIP file](nhs-cli/README.md#windows).

On Debian or Ubuntu, add the [signed apt repository](nhs-cli/README.md#debian-and-ubuntu) (`https://nhs-rust.github.io/apt`, OpenPGP key `82BF111F447042D14B08AF68D2724C1A0E3153FD`) and run `sudo apt install nhs`. Shell and PowerShell installers built with `cargo-dist` ship from `nhs-cli` 0.2.6.

## Data

This repository contains code only. Download the data from its publishers:

- ODS exports: NHS England Digital, under the Open Government Licence v3.0
- dm+d: NHS TRUD, under its licence
- EPD: the NHSBSA Open Data Portal, under the Open Government Licence v3.0
- Welsh GP prescribing: NWSSP Primary Care Services, under the Open Government Licence v3.0

## Repository layout

- `nhs-core/`: types shared by the crates
- `nhs-cli/`: the `nhs` command
- `nhs-fake/`: the fake data generator
- `nhs-dmd/`: the dm+d crate, with its research notes in `nhs-dmd/docs/research.md`
- `nhs-epd/`: the English Prescribing Dataset reader
- `nhs-wpd/`: the NWSSP NHS Wales Monthly GP Prescribing Data Extract reader
- `nhs-ods/`: the ODS lookup
- `nhs-trud/`: the TRUD API client that downloads dm+d (and other TRUD items)
- `locales/<code>/`: translated documentation; see `spec/locale/index.md`
- `nhs-rust.github.io/`: the website source, published with `make publish`; see `spec/monorepo-github-pages/index.md`
- `spec/`: project specs; see `spec/index.md`
- `skills/`: agent skills for users (`nhs-rust-skill`) and maintainers (`nhs-rust-maintainer-skill`)
- `bin/`: scripts behind the `make` targets
- `AGENTS.md`: guidance for coding agents; `llms.txt` and `llms.json`: machine-readable summary
- `CHANGELOG.md`: what changed in each release
- `tasks.md`: pending work

## Development

The toolchain is pinned in `rust-toolchain.toml` (Rust 1.101.0). The minimum supported Rust version is 1.99.

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
make ci-minimum-supported-rust-version   # check with Rust 1.99 and 1.100
make test-benchmarks                     # criterion benchmarks
make test-coverage                       # cargo-llvm-cov report
```

See `CONTRIBUTING.md` before opening a pull request, and `CODE_OF_CONDUCT.md` for how we treat each other.

## License

MIT OR Apache-2.0 OR GPL-2.0 OR GPL-3.0 OR BSD-3-Clause, at your choice. See `LICENSE.md`.
