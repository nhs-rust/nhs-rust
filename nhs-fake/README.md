# nhs-fake

Deterministic fake NHS data for tests, demos, and benchmarks: ODS CSV exports, English Prescribing Dataset rows, and NHS numbers. Everything is invented. No real organisation, patient, medicine, or price is included.

Also available as `nhs::fake`, with the `fake` feature of the `nhs` crate.

For the command line, see [nhs-cli](../nhs-cli/): `nhs fake`.

## Usage

```rust,no_run
use nhs_fake::{Fake, OrganisationKind};

let fake = Fake::new(42);
let practices = std::fs::File::create("epraccur.csv")?;
fake.write_ods(OrganisationKind::GpPractice, 100, practices)?;

// 1,000 prescribing rows for September 2026, over the first 100 practices.
let epd = std::io::BufWriter::new(std::fs::File::create("epd.csv")?);
fake.write_epd(2026, 9, 100, 1_000, epd)?;

let numbers: Vec<String> = fake.nhs_numbers().take(10).collect();
# Ok::<(), std::io::Error>(())
```

The same seed always gives the same data. Practice codes and names depend only on the seed and the row number, so prescribing rows join to the practice export made with the same seed. Every eighth organisation is closed, and prescribing rows use only the practices that were open in the month.

## What marks the data as fake

| Field | Value |
|---|---|
| Organisation code | Starts `ZZ`, `ZT`, `ZW`, `ZS`, or `ZR` |
| Organisation name | Starts `EXAMPLE` |
| Postcode | Starts `ZZ99` |
| Telephone | `01632 960000` to `960999`, reserved by Ofcom for drama |
| NHS number | Starts `999`, not issued to patients; valid check digit |
| BNF and SNOMED CT codes | Placeholders that identify no product |

The prescribing rows have the columns that `nhs-epd` reads, plus the practice address: a subset of the published dataset.

## License

MIT OR Apache-2.0 OR GPL-2.0 OR GPL-3.0 OR BSD-3-Clause
