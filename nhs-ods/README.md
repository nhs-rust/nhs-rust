# nhs-ods

An offline lookup for the NHS **Organisation Data Service** (ODS). Load the published CSV exports, then look an organisation up by its ODS code to get its name, type, and open and close dates.

Also available as `nhs::ods`, the default feature of the `nhs` crate. `OdsCode` comes from [`nhs-core`](https://crates.io/crates/nhs-core).

## Supported exports

All use the ODS standard 27-column CSV layout, except for primary care networks, which have 12 columns. There is no header row, and dates are `YYYYMMDD`.

| Export | File | Reader |
|---|---|---|
| GP practices | `epraccur.csv` | `read_gp_practices` |
| NHS trusts | `etr.csv` | `read_nhs_trusts` |
| Local health boards (Wales) | `wlhb.csv` | `read_local_health_boards` |
| Sub-ICB locations | `eccg.csv` | `read_sub_icb_locations` |
| NHS England regions | `eauth.csv` | `read_nhs_england_regions` |
| Primary care networks | `epcn.csv` | `read_primary_care_networks` |

Download each report as CSV from ODS Data Search and Export, for example `https://www.odsdatasearchandexport.nhs.uk/api/getReport?report=epraccur`. `eauth.csv` also lists government office regions and other bodies, which `read_nhs_england_regions` skips. Empty or blank input returns an empty list. If there are nonblank rows but no regions, the reader returns `Error::NoRegions`. Files must be UTF-8, as these reports are.

Primary care networks need version 0.2.0 or later.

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

`lookup` trims and uppercases the code. An organisation is closed if it has a close date, or (for GP practices) if its status is closed (`C` or `INACTIVE`), dormant, or proposed. `lookup` answers from the export alone and does not know today's date, so it treats a future close date as closed. To ask about a date, including today, use `lookup_on`. `lookup_on(code, date)` and `Organisation::is_open_on(date)` treat open and close dates as inclusive (an organisation closing on `2020-03-31` is open through 31 March 2020 and closed from 1 April 2020). `Directory` also supports iterating (`for org in &ods`) and filtering with `by_kind` and `open_on`. A string that is not a valid ODS code is `Unknown`; use `OdsCode::new` to check for that yourself.

## Primary care networks and commissioners

`read_network_memberships` reads `epcncorepartnerdetails.csv`, which says which GP practices are, or were, core partners of which network. To find a practice's network on a date:

```rust,no_run
use nhs_ods::{Date, read_network_memberships};

let memberships = read_network_memberships(std::fs::File::open("epcncorepartnerdetails.csv")?)?;
let today = Date::constant(2026, 12, 24);
for m in memberships.iter().filter(|m| m.practice.as_str() == "A81001" && m.is_current_on(today)) {
    println!("{} is in {}", m.practice, m.network);
}
# Ok::<(), Box<dyn std::error::Error>>(())
```

A practice that is changing network can be in two for a time, and some are in none.

`Organisation::commissioner` is the ODS code of the Sub-ICB location that commissions a GP practice or primary care network, or of the local health board for a practice in Wales. It is `None` for other kinds.

## Example

```sh
cargo run -p nhs-ods --example lookup -- path/to/csv-dir A81001 RJ1 7A1
```

## Data licence

This crate contains no ODS data. NHS England Digital publishes the ODS CSV exports under the Open Government Licence v3.0.

## Column layout

See the `reader` module docs. Every export was read successfully from the [ODS Data Search and Export](https://www.odsdatasearchandexport.nhs.uk/) reports downloaded on 2026-12-21, or on 2026-12-24 for the two about primary care networks, and the GP-only columns follow its [reference data catalogue](https://www.odsdatasearchandexport.nhs.uk/referenceDataCatalogue/565791179.html). Those reports give the status as `ACTIVE`, `INACTIVE`, `DORMANT`, or `PROPOSED`, and the prescribing setting as role ids such as `RO76` (GP practice); the legacy single characters are still accepted.

## Tests

The fixtures in `tests/fixtures/` are synthetic rows: made-up codes, names, and postcodes. `tests/acceptance.rs` is the first acceptance test. It loads a GP practice export, looks up one open practice and one closed practice, and tells both apart from an unknown code.

## License

MIT OR Apache-2.0 OR GPL-2.0 OR GPL-3.0 OR BSD-3-Clause
