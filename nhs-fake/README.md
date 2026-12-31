# nhs-fake

Deterministic fake NHS data for tests, demos, and benchmarks: ODS CSV exports, dm+d releases, English Prescribing Dataset rows, NWSSP NHS Wales GP prescribing files, NHS numbers, and TRUD release lists. Everything is invented, with no real organisation, patient, medicine, or price, except two code lists: the NHS Wales Data Dictionary's [Administrative Category](https://www.datadictionary.wales.nhs.uk/WordDocuments/administrativecategory.htm) and [Ethnic Group](https://www.datadictionary.wales.nhs.uk/WordDocuments/ethnicgroup.htm) lists are the published codes.

Also available as `nhs::fake`, with the `fake` feature of the `nhs` crate.

For the command line, see [nhs-cli](../nhs-cli/): `nhs fake`.

## Usage

```rust,no_run
use nhs_fake::{DmdFile, Fake, OrganisationKind};

let fake = Fake::new(42);
let practices = std::fs::File::create("epraccur.csv")?;
fake.write_ods(OrganisationKind::GpPractice, 100, practices)?;

// 1,000 prescribing rows for September 2026, over the first 100 practices.
let epd = std::io::BufWriter::new(std::fs::File::create("epd.csv")?);
fake.write_epd(2026, 9, 100, 1_000, epd)?;

// A dm+d release of 10 medicines, as XML files.
for file in DmdFile::ALL {
    let out = std::io::BufWriter::new(std::fs::File::create(file.file_name())?);
    fake.write_dmd(*file, 10, out)?;
}

// The latest five releases, as a test server at this address would list them.
let list = std::fs::File::create("releases.json")?;
fake.write_trud_releases("http://127.0.0.1:8080", 5, list)?;

let numbers: Vec<String> = fake.nhs_numbers().take(10).collect();
# Ok::<(), std::io::Error>(())
```

The same seed always gives the same data. Practice codes and names depend only on the seed and the row number, so prescribing rows join to the practice export made with the same seed. Every eighth organisation is closed, and prescribing rows use only the practices that were open in the month.

Primary care networks (`OrganisationKind::PrimaryCareNetwork`) and `write_network_memberships`, which says which practice is in which network, need version 0.2.0 or later. Networks join to the Sub-ICB locations, and memberships to the practices and networks, of the same seed and count.

Starting with `nhs-fake` 0.3.1, `Fake::write_ods` accepts `OrganisationKind::NhsTrustSite` and `OrganisationKind::LocalHealthBoardSite`. Generate `etr.csv` and `ets.csv` with the same seed and row count to match each site to its operating trust in column 15. Welsh sites in `wlhbsite.csv` leave that column blank. Starting with 0.3.2, `Fake::write_ods` also supports `OrganisationKind::Dispensary` (`edispensary.csv`, `ZD...` codes), `Fake::write_wpd`, `Fake::write_wpd_chemical_substances`, and `Fake::write_wpd_addresses` generate matching NWSSP NHS Wales GP prescribing extracts, and `Fake::write_wales_dd_organisations`, `Fake::write_wales_dd_specialties`, `Fake::write_wales_dd_administrative_categories`, `Fake::write_wales_dd_ethnic_groups`, and `Fake::write_wales_dd_health_geographies` generate NHS Wales Data Dictionary (`datadictionary.wales.nhs.uk`) reference code lists.

The first six medicines of a dm+d release are the ones in the prescribing rows, with the same codes, names, and prices, so write at least six to join them. Each medicine has two pack sizes and two suppliers. Every eighth has a historic code, and every eighth actual pack is discontinued. The release has the seven main files, barcodes, BNF codes, and historic codes, but not the VTM ingredient or trade family files. `write_dmd` needs version 0.1.1 or later.

`write_trud_releases` writes a list of weekly dm+d releases as the TRUD API gives it, to test code that uses [nhs-trud](../nhs-trud/) without an account or an API key. Every archive in the list is `Fake::TRUD_ARCHIVE`, a ZIP file with nothing in it, so a test server can answer its downloads and `nhs-trud` accepts them. There are no PGP signatures. It needs version 0.2.0 or later.

From version 0.2.1, use `Fake::validate_epd` to check the arguments before creating files. ODS exports and prescribing practice pools are limited to 99,999,999 organisations each.

## What marks the data as fake

| Field | Value |
|---|---|
| Organisation code | Starts `ZZ`, `ZD`, `ZT`, `ZW`, `ZH`, `ZB`, `ZS`, `ZR`, or `ZP` |
| Organisation name | Starts `EXAMPLE` |
| Postcode | Starts `ZZ99` |
| Telephone | `01632 960000` to `960999`, reserved by Ofcom for drama |
| NHS number | Starts `999`, not issued to patients; valid check digit |
| BNF and SNOMED CT codes | Placeholders that identify no product |
| Barcode (GTIN) | Starts `952`, which GS1 keeps for examples; valid check digit |
| TRUD release | API key `deadc0de`, from TRUD's documentation; the archive is empty |
| Supplier and lookup descriptions | Contain `Example`, except units, forms, and routes |

The prescribing rows have the columns that `nhs-epd` reads, plus the practice address: a subset of the published dataset.

## License

MIT OR Apache-2.0 OR GPL-2.0 OR GPL-3.0 OR BSD-3-Clause
