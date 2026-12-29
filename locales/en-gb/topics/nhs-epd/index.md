# nhs-epd

A streaming Rust reader for the NHSBSA **English Prescribing Dataset** (EPD): every prescription item written by NHS primary care prescribers in England and dispensed in the community, aggregated by month, practice, and presentation.

Each monthly file is a CSV of about 17 million rows and 7 GB. `Reader` holds one row at a time, so memory use does not grow with the file, and costs are exact `Decimal`s. `Row` and `YearMonth` implement `serde::Serialize` and `serde::Deserialize`, and `YearMonth::first_day`, `YearMonth::last_day`, and `YearMonth::contains` convert to and from `Date` (`jiff::civil::Date`).

- Crate: https://crates.io/crates/nhs-epd
- Documentation: https://docs.rs/nhs-epd

## Dataset

- EPD with SNOMED code (July 2025 onwards): https://opendata.nhsbsa.net/dataset/english-prescribing-dataset-epd-with-snomed-code
- Retired EPD (January 2014 to June 2025): https://opendata.nhsbsa.net/dataset/english-prescribing-data-epd
- Licence: Open Government Licence v3.0. If you reuse the data, include the statement "NHSBSA Copyright 2021-2026".

## Fields

Each `Row` has the reporting month, the practice code, the BNF chemical substance and presentation codes, the SNOMED CT code (a dm+d product, for [nhs-dmd](../nhs-dmd/)), the item count, the quantity, the total quantity, ADQ usage, net ingredient cost (NIC), actual cost, and an unidentified-prescriber flag. `practice_ods_code()` gives an ODS code for [nhs-ods](../nhs-ods/).

Columns are found by header name, so both the current and the retired layouts work.

These are errors that give the line number: a row with too few or too many columns, an empty practice code or presentation code, and an `UNIDENTIFIED` value that is not `Y`, `N`, or empty.

## Usage

```rust
use nhs_epd::{Decimal, Reader};

let mut nic = Decimal::ZERO;
for row in Reader::from_path("epd_snomed_202609.csv")? {
    let value = row?.nic;
    let scale = nic.scale().max(value.scale());
    nic = nic.checked_add(value).filter(|sum| sum.scale() >= scale)
        .ok_or("NIC total outside exact decimal range")?;
}
```

## Example: net ingredient cost by practice

```sh
cargo run --release -p nhs-epd --example nic_by_practice -- epd_snomed_202609.csv > nic.csv
```

From version 0.1.1, the reader rejects duplicate recognised columns and underscores in decimals. `nic_by_practice` accepts only one month per file.

In files with `BNF_CODE`, `BNF_CHEMICAL_SUBSTANCE` holds a code. In files with `BNF_PRESENTATION_CODE`, it holds a description. The development version rejects duplicate columns for either field and malformed exponents such as `2e-+1`.

Both reports stop before writing CSV if a cost total exceeds 96 bits at the finer input scale (0–28 decimal places) or a count exceeds `u64`. The streaming benchmark checks totals for 16,384 synthetic rows.

## Costs by practice status and product

```sh
cargo run --release -p nhs-epd --example cost_by_product -- epd.csv epraccur.csv dmd/ > costs.csv
```

Use an unzipped dm+d release. The report totals NIC and actual cost by month, practice status in the supplied ODS file (checked as of `row.year_month.last_day()` via `Directory::lookup_on`), and product (`nhs_dmd::Index::resolve_concept`, covering VMP, AMP, and historic SNOMED CT codes). It keeps unmatched rows as `unknown` and uses the BNF presentation code when the SNOMED code is missing.

Translations: [العربية](../../../ar-001/topics/nhs-مجموعة-بيانات-الوصفات-في-إنجلترا/), [Cymraeg](../../../cy-001/topics/nhs-set-ddata-rhagnodi-lloegr/), [English](../../../en-001/topics/nhs-epd/), [हिन्दी](../../../hi-001/topics/nhs-इंग्लैंड-प्रिस्क्रिप्शन-डेटासेट/), [中文](../../../zh-001/topics/nhs-英格兰处方数据集/)
