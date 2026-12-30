# nhs

Rust crates for the National Health Service (NHS) in England.

Look up a GP practice by its ODS code, find a medicine in the dm+d dictionary, or read monthly prescribing data. The TRUD client downloads reference files.

Translations: [العربية](../ar-001/), [Cymraeg](../cy-001/), [English](../en-001/), [हिन्दी](../hi-001/), [中文](../zh-001/)

## The four UK health services

The UK has no single NHS. Health is devolved, so each of the four UK nations runs its own public health service, with its own bodies, rules, and data:

- **NHS England** (England): the primary focus of these crates — ODS exports, the English Prescribing Dataset (EPD), dm+d, and TRUD.
- **NHS Wales** (*GIG Cymru*, Wales): supported via the ODS exports for Welsh local health boards and sites (`wlhb.csv`, `wlhbsite.csv`), shared England-and-Wales GP practice, dispensary/pharmacy, and trust exports (`epraccur.csv`, `edispensary.csv`, `etr.csv`, `ets.csv`), the NWSSP Monthly GP Prescribing Data Extract (`nhs-wpd`), and the UK-wide dm+d dictionary.
- **NHS Scotland** (Scotland): supported via `nhs-ods` 0.3.1+ for Scottish health board (`RO190`) and GP practice (`RO227`) records from saved ORD XML (`ord`) or FHIR R4 JSON (`fhir`), and the UK-wide dm+d dictionary.
- **Health and Social Care in Northern Ireland** (HSC / HSCNI, Northern Ireland): Northern Ireland's public health service is named *Health and Social Care in Northern Ireland* rather than "NHS Northern Ireland". It is represented explicitly alongside the other three services in `nhs_core::HealthService` (`nhs::HealthService`), and Northern Ireland also uses the UK-wide dm+d dictionary.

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

The `nhs` crate is a thin wrapper that re-exports the other crates, each behind a feature: `ods` (on by default), `dmd`, `epd`, `wpd`, `trud`, `pgp`, `fake`, `cli`, or `full` for all of them. `nhs-core` holds the types they share, such as ODS codes, NHS numbers, and `HealthService` (the four UK public health services), and is always included.

### [nhs-ods](topics/nhs-ods/): who is this organisation?

Every NHS organisation has an **ODS code**: for example, a GP practice has a code like `A81001`, and an NHS trust has a code like `RJ1`. Other NHS datasets name organisations only by these codes, so to turn a code into a name, a type, and an open or closed status, you need ODS.

`nhs-ods` loads the ODS CSV exports (`epraccur.csv` for GP practices, `etr.csv` for NHS trusts, `eccg.csv` for Sub-ICB locations, `eauth.csv` for NHS England regions, `epcn.csv` for primary care networks, and `wlhb.csv` for Welsh local health boards) into a `Directory`, then `lookup` tells you whether a code is open, closed, or unknown (`lookup_on` checks as of a given date, and `by_kind`, `by_health_service`, and `open_on` filter the directory). It works offline. Download the exports from NHS England Digital.

`nhs-ods` 0.3.1 or later also reads NHS trust sites (`ets.csv`) and Welsh local health board sites (`wlhbsite.csv`), and adds the optional `ord` feature for saved ORD XML and the optional `fhir` feature for saved FHIR R4 JSON (including CodeSystem role histories) for Scottish boards, Scottish GP practices and integrated care boards (ICBs). Site generation and lookup require `nhs-cli` 0.2.5 or later.

### [nhs-dmd](topics/nhs-dmd/): what is this medicine?

The **Dictionary of Medicines and Devices (dm+d)** is the NHS standard list of medicines and medical devices, with a code for each. It is UK-wide, and NHSBSA maintains it with NHS England. It describes each product at five levels, from the substance (for example, "paracetamol") down to a specific brand in a specific pack, and every code is a SNOMED CT identifier.

`nhs-dmd` parses a weekly dm+d release (the unzipped XML files) into Rust types with the lookup tables for its coded fields, and provides `release.index()` for lookups by SNOMED CT code (including historic IDs), GTIN barcode, or supplementary BNF code. Finding a key takes expected O(1) time. Processing k GTIN or BNF matches takes expected O(k) time.

### [nhs-trud](topics/nhs-trud/): getting the reference files

**TRUD** (Technology Reference Update Distribution) is how NHS England Digital distributes terminologies such as dm+d and SNOMED CT UK Edition. You need a TRUD account, a subscription to each item (accepting its licence), and an API key.

`nhs-trud` lists an item's releases, downloads one, verifies its size and SHA-256 checksum before keeping the file, can verify the checksum file's PGP signature (via the optional `pgp` feature), and can unzip the archive (`download_and_unzip`, via the default `unzip` feature). It is the companion to `nhs-dmd`: fetch and unzip the dm+d archive with `nhs-trud`, then parse it with `nhs-dmd`.

### [nhs-epd](topics/nhs-epd/): what was prescribed, where, and at what cost?

The **English Prescribing Dataset (EPD)** lists every prescription item written in English primary care and dispensed in the community, by month, practice, and product: the number of items, the quantity, and the cost. NHSBSA publishes it monthly under the Open Government Licence. Each monthly file is about 17 million rows and 7 GB.

`nhs-epd` streams a file one row at a time, so memory stays flat, and reads costs as exact decimals. Each row has Serde support, converts its reporting month cleanly via `YearMonth::first_day` / `last_day`, and gives the practice's ODS code (`nhs-ods`) and, from July 2025, the product's dm+d code (`nhs-dmd`). For NHS Wales, `nhs-wpd` (`wpd` feature) streams the NWSSP Monthly GP Prescribing Data Extract (`GPDataFile`, `ChemSubstance`, and `Address`) with exact decimals and ODS code helpers.

### [nhs-cli](topics/nhs-cli/) and [nhs-fake](topics/nhs-fake/): data to test with

Tests and demos should not need real NHS data. `nhs-fake` generates invented ODS exports, dm+d releases, prescribing rows, and NHS numbers, the same every time for a given seed. `nhs-cli` provides it as the `nhs fake` command. Its `nhs ods` command looks up ODS codes in the CSV exports:

```sh
brew install nhs-rust/tap/nhs   # Homebrew (macOS, Linux)
sudo apt install nhs            # apt (Debian, Ubuntu)
winget install nhs              # winget (Windows), once Microsoft approves the package
choco install nhs               # Chocolatey (Windows), once published to the Chocolatey Community Repository
scoop install nhs-rust/nhs      # Scoop (Windows), once the nhs-rust/scoop-bucket repository is published
cargo install nhs-cli           # Cargo
podman run --rm ghcr.io/nhs-rust/nhs fake nhs-england-gp-practices -n 10   # Podman (or docker)
nhs fake nhs-england-gp-practices -n 100 -o epraccur.csv
nhs ods ZZ0001
```

On Debian and Ubuntu, add the signed `apt` repository at `https://nhs-rust.github.io/apt` first (setup commands are on the [nhs-cli page](topics/nhs-cli/)).

The GHCR image is private and requires a login with package read access. From a checkout you can run `bin/container build` and use `nhs:latest` locally.

## Data

These crates contain code only. Download the data from its publishers:

- ODS exports: NHS England Digital, under the Open Government Licence v3.0
- dm+d: NHS TRUD, under its licence
- EPD: the NHSBSA Open Data Portal, under the Open Government Licence v3.0

## Notes

- [dm+d research notes](topics/dmd-research-notes/): what dm+d is, how it is distributed, and its XML file structure.

## Licence

MIT OR Apache-2.0 OR GPL-2.0 OR GPL-3.0 OR BSD-3-Clause
