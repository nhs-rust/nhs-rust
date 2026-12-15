# nhs-ods

An offline lookup for the NHS **Organisation Data Service** (ODS). Load the published CSV exports, then look an organisation up by its ODS code to get its name, type, and open and close dates.

Also available as `nhs::ods`.

## Supported exports

All use the ODS standard 27-column CSV layout, with no header row and `YYYYMMDD` dates.

| Export | File | Reader |
|---|---|---|
| GP practices | `epraccur.csv` | `read_gp_practices` |
| NHS trusts | `etr.csv` | `read_nhs_trusts` |
| Local health boards (Wales) | `wlhb.csv` | `read_local_health_boards` |
| Sub-ICB locations | `eccg.csv` | `read_sub_icb_locations` |
| NHS England regions | `eauth.csv` | `read_nhs_england_regions` |

Download them from the ODS CSV downloads page on NHS England Digital (https://digital.nhs.uk/services/organisation-data-service/export-data-files/csv-downloads) and unzip them.

## Usage

```rust,no_run
use nhs_ods::{Date, Directory, Lookup, read_gp_practices};

let mut ods = Directory::new();
ods.extend(read_gp_practices(std::fs::File::open("epraccur.csv")?)?);

match ods.lookup("A81001") {
    Lookup::Open(org) => println!("{} is an open {}, since {:?}", org.name, org.kind, org.open_date),
    Lookup::Closed(org) => println!("{} closed on {:?}", org.name, org.close_date),
    Lookup::Unknown => println!("unknown code"),
}

// Date-relative lookup using inclusive open and close dates.
let as_of = ods.lookup_on("A81001", Date::constant(2020, 3, 31));
# Ok::<(), Box<dyn std::error::Error>>(())
```

`lookup` trims and uppercases the code. An organisation is closed if it has a close date, or (for GP practices) status code `C`. `lookup_on(code, date)` and `Organisation::is_open_on(date)` treat open and close dates as inclusive (an organisation closing on `2020-03-31` is open through 31 March 2020 and closed from 1 April 2020). `Directory` also supports iterating (`for org in &ods`) and filtering with `by_kind` and `open_on`. A string that is not a valid ODS code is `Unknown`; use `OdsCode::new` to check for that yourself.

## Example

```sh
cargo run -p nhs-ods --example lookup -- path/to/csv-dir A81001 RJ1 7A1
```

## Data licence

This crate contains no ODS data. NHS England Digital publishes the ODS CSV exports under the Open Government Licence v3.0.

## Column layout

See the `reader` module docs. The layout was checked against two independent parsers of `epraccur.csv`: OpenPrescribing's importer, and the GSS-Cogs CSVW metadata. The NHS England Digital documentation page could not be fetched by automated tools, so confirm the layout against it, and against a real download, before relying on the GP-only columns.

## Tests

The fixtures in `tests/fixtures/` are synthetic rows: made-up codes, names, and postcodes. `tests/acceptance.rs` is the first acceptance test. It loads a GP practice export, looks up one open practice and one closed practice, and tells both apart from an unknown code.

## License

MIT OR Apache-2.0 OR GPL-2.0 OR GPL-3.0 OR BSD-3-Clause
