# nhs-fake

Fake NHS data for tests, demos, and benchmarks: ODS exports, dm+d releases, English Prescribing Dataset rows, and NHS numbers. Everything is invented: no real organization, patient, medicine, or price is included. The exception is the NHS Wales Data Dictionary Administrative Category and Ethnic Group code lists, which are the published codes.

Also available as `nhs::fake`, with the `fake` feature of the `nhs` crate, and from the command line as [`nhs fake`](../nhs-cli/).

- Crate: https://crates.io/crates/nhs-fake
- Documentation: https://docs.rs/nhs-fake

## Usage

```rust
use nhs_fake::{DmdFile, Fake, OrganisationKind};

let fake = Fake::new(42);
fake.write_ods(OrganisationKind::GpPractice, 100, std::fs::File::create("epraccur.csv")?)?;
fake.write_epd(2026, 9, 100, 1_000, std::fs::File::create("epd.csv")?)?;
for file in DmdFile::ALL {
    fake.write_dmd(*file, 10, std::fs::File::create(file.file_name())?)?;
}
let numbers: Vec<String> = fake.nhs_numbers().take(10).collect();
```

The same seed always gives the same data, and the parts fit together. Prescribing rows name practices in the practice export made with the same seed. Their medicines are the first six in the dm+d release, so write at least six medicines to join the two. Every eighth organization is closed.

`write_dmd` needs version 0.1.1 or later. `write_network_memberships` and `write_trud_releases` need 0.2.0 or later. `write_trud_releases` writes a list of releases as the TRUD API gives it, to test code that uses `nhs-trud` against your own server.

Starting with `nhs-fake` 0.3.1, `Fake::write_ods` accepts `OrganisationKind::NhsTrustSite` and `OrganisationKind::LocalHealthBoardSite`. Generate `etr.csv` and `ets.csv` with the same seed and row count to match each site to its operating trust in column 15. Welsh sites in `wlhbsite.csv` leave that column blank.

From version 0.2.1, use `Fake::validate_epd` to check the arguments before creating files. ODS exports and prescribing practice pools are limited to 99,999,999 organizations each.

## What marks the data as fake

| Field | Value |
|---|---|
| Organization code | Starts `ZZ`, `ZT`, `ZW`, `ZH`, `ZB`, `ZS`, `ZR`, or `ZP` |
| Organization name | Starts `EXAMPLE` |
| Postcode | Starts `ZZ99` |
| Telephone | `01632 960000` to `960999`, reserved by Ofcom for drama |
| NHS number | Starts `999`, not issued to patients; valid check digit |
| BNF and SNOMED CT codes | Placeholders that identify no product |
| Barcode (GTIN) | Starts `952`, which GS1 keeps for examples; valid check digit |

Translations: [العربية](../../../ar-001/topics/nhs-بيانات-وهمية/), [Cymraeg](../../../cy-001/topics/nhs-data-ffug/), [English](../../../en-001/topics/nhs-fake/), [हिन्दी](../../../hi-001/topics/nhs-काल्पनिक-डेटा/), [中文](../../../zh-001/topics/nhs-虚构数据/)
