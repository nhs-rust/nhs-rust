# nhs-epd

A streaming Rust reader for the NHSBSA **English Prescribing Dataset** (EPD): every prescription item written by NHS primary care prescribers in England and dispensed in the community, aggregated by month, practice, and presentation.

Each monthly file is a CSV with a header row: about 17 million rows and 7 GB. `Reader` holds one row at a time, so memory use does not grow with the file, and costs are exact `Decimal`s. `YearMonth` and `Row` implement `serde::Serialize` and `serde::Deserialize`, and `YearMonth::first_day`, `YearMonth::last_day`, and `YearMonth::contains` convert to and from `Date` (`jiff::civil::Date`).

Also available as `nhs::epd`, with the `epd` feature of the [`nhs`](https://crates.io/crates/nhs) crate.

## Dataset

- **EPD with SNOMED code** (July 2025 onwards): https://opendata.nhsbsa.net/dataset/english-prescribing-dataset-epd-with-snomed-code
- **Retired EPD** (January 2014 to June 2025): https://opendata.nhsbsa.net/dataset/english-prescribing-data-epd
- Published monthly by the NHS Business Services Authority (NHSBSA), around the 20th, two months in arrears.
- Licence: Open Government Licence v3.0. If you reuse the data, you must include the statement "NHSBSA Copyright 2021-2026" (see the dataset page).

Download a month from the dataset page; each resource is named like `EPD_SNOMED_202609`.

## Fields

| `Row` field | Column | Notes |
|---|---|---|
| `year_month` | `YEAR_MONTH` | `YearMonth`; `2026-09` or (retired) `202506` |
| `practice_code` | `PRACTICE_CODE` | Usually an ODS code; `-` for some unidentified prescribers. `practice_ods_code()` gives an `OdsCode` for use with `nhs-ods` |
| `practice_name` | `PRACTICE_NAME` | |
| `bnf_chemical_substance_code` | `BNF_CHEMICAL_SUBSTANCE_CODE` (retired: `BNF_CHEMICAL_SUBSTANCE`) | |
| `bnf_presentation_code` | `BNF_PRESENTATION_CODE` (retired: `BNF_CODE`) | 15-character BNF code |
| `bnf_presentation_name` | `BNF_PRESENTATION_NAME` (retired: `BNF_DESCRIPTION`) | |
| `snomed_code` | `SNOMED_CODE` | dm+d product id (VMP or AMP), for use with `nhs-dmd`; `None` in the retired EPD |
| `items` | `ITEMS` | Number of prescription items |
| `quantity` | `QUANTITY` | Quantity per item |
| `total_quantity` | `TOTAL_QUANTITY` | `items × quantity` |
| `adq_usage` | `ADQ_USAGE` (retired: `ADQUSAGE`) | Average daily quantities |
| `nic` | `NIC` | Net ingredient cost, £: the basic price before discounts |
| `actual_cost` | `ACTUAL_COST` | £: NIC less discount, plus container allowances |
| `unidentified` | `UNIDENTIFIED` | `Y` when the prescriber could not be identified |

Columns are found by header name, so either layout works, and extra columns are ignored.

These are errors that give the line number: a row with more or fewer columns than the header, an empty practice code or presentation code, and an `UNIDENTIFIED` value that is not `Y`, `N`, or empty. Blank rows are skipped.

## Usage

```rust,no_run
use nhs_epd::{Decimal, Reader};

let mut nic = Decimal::ZERO;
for row in Reader::from_path("epd_snomed_202609.csv")? {
    let row = row?;
    if row.bnf_chemical_substance_code == "0603020T0" { // prednisolone
        let scale = nic.scale().max(row.nic.scale());
        nic = nic.checked_add(row.nic).filter(|sum| sum.scale() >= scale)
            .ok_or("NIC total outside exact decimal range")?;
    }
}
println!("prednisolone NIC: £{nic}");
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Example: net ingredient cost by practice

```sh
cargo run --release -p nhs-epd --example nic_by_practice -- epd_snomed_202609.csv > nic.csv
```

From version 0.1.1, the reader rejects duplicate recognised columns and underscores in decimals. `nic_by_practice` accepts only one month per file.

In files with `BNF_CODE`, `BNF_CHEMICAL_SUBSTANCE` holds a code. In files with `BNF_PRESENTATION_CODE`, it holds a description. The development version rejects duplicate columns for either field and malformed exponents such as `2e-+1`.

It prints `YEAR_MONTH,PRACTICE_CODE,PRACTICE_NAME,ITEMS,NIC` per practice, plus a summary on stderr. Its memory grows with the number of practices, not rows. Pass `-` to read standard input, for example piped from `curl`.

Both reports reject overflow and loss of precision before writing CSV. Every intermediate cost total must fit a 96-bit unsigned magnitude at the finer input scale (0–28 decimal places), with either sign. Item and row counts must fit `u64`.

Run `cargo bench -p nhs-epd --bench epd` to measure setup and collection of four rows separately from streaming 16,384 synthetic rows. The streaming benchmark checks row count, item count and total NIC on every pass.

## Costs by practice status and product

```sh
cargo run --release -p nhs-epd --example cost_by_product -- epd.csv epraccur.csv dmd/ > costs.csv
```

Use an unzipped dm+d release. The report totals NIC and actual cost by month, practice status in the supplied ODS file (checked as of `row.year_month.last_day()` via `Directory::lookup_on`), and product (`nhs_dmd::Index::resolve_concept`, covering VMP, AMP, and historic SNOMED CT codes). It keeps unmatched rows as `unknown` and uses the BNF presentation code when the SNOMED code is missing.

## Tests

The fixtures in `tests/fixtures/` use the published header rows and quoting (for example `"60."` quantities), with made-up practices and costs.

## License

MIT OR Apache-2.0 OR GPL-2.0 OR GPL-3.0 OR BSD-3-Clause
