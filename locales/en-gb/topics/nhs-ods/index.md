# nhs-ods

An offline lookup for the NHS **Organisation Data Service** (ODS). Load the published CSV exports, then look an organisation up by its ODS code to get its name, type, and open and close dates.

Also available as `nhs::ods`.

- Crate: https://crates.io/crates/nhs-ods
- Documentation: https://docs.rs/nhs-ods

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

`read_nhs_england_regions` returns an empty list for empty or blank input. Nonblank input with no regions returns `Error::NoRegions`.

`read_network_memberships` reads which GP practices are in which network, from `epcncorepartnerdetails.csv`. Primary care networks need version 0.2.0 or later.

## Usage

```rust
use nhs_ods::{Date, Directory, Lookup, read_gp_practices};

let mut ods = Directory::new();
ods.extend(read_gp_practices(std::fs::File::open("epraccur.csv")?)?);
match ods.lookup("A81001") {
    Lookup::Open(org) => println!("{} {:?}", org.name, org.open_date),
    Lookup::Closed(org) => println!("{} {:?}", org.name, org.close_date),
    Lookup::Unknown => println!("?"),
}
let on_date = ods.lookup_on("A81001", Date::constant(2020, 3, 31));
```

`lookup` trims and uppercases the code. An organisation is closed if it has a close date, or (for GP practices) if its status is closed, dormant, or proposed. `lookup` does not know today's date, so it treats a future close date as closed. To ask about a date, including today, use `lookup_on(code, date)`, which treats open and close dates as inclusive. A string that is not a valid ODS code is `Unknown`. ODS exports are published by NHS England Digital under the Open Government Licence v3.0.

## Tests

The test data is synthetic. The first acceptance test loads a GP practice export, looks up one open practice and one closed practice, and tells both apart from an unknown code.

Translations: [العربية](../../../ar-001/topics/nhs-خدمة-بيانات-المؤسسات/), [Cymraeg](../../../cy-001/topics/nhs-gwasanaeth-data-sefydliadau/), [English](../../../en-001/topics/nhs-ods/), [हिन्दी](../../../hi-001/topics/nhs-संगठन-डेटा-सेवा/), [中文](../../../zh-001/topics/nhs-机构数据服务/)
