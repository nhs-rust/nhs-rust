# nhs-ods

An offline lookup for the NHS **Organisation Data Service** (ODS). Load the published CSV exports, then look an organisation up by its ODS code to get its name, type, and open and close dates.

Also available as `nhs::ods`.

- Crate: https://crates.io/crates/nhs-ods
- Documentation: https://docs.rs/nhs-ods

## UK health services

The UK has four devolved public health services, represented by `HealthService`:

- **NHS England** (`HealthService::NhsEngland`)
- **NHS Wales** (`HealthService::NhsWales`)
- **NHS Scotland** (`HealthService::NhsScotland`)
- **Health and Social Care in Northern Ireland** (`HealthService::HealthAndSocialCareNorthernIreland`; Northern Ireland's public health service is named *Health and Social Care in Northern Ireland*, not "NHS Northern Ireland")

Use `OrganisationKind::health_service` for single-service kinds, `Organisation::health_service` to classify shared England-and-Wales CSV records, and `Directory::by_health_service` to filter a directory by service. Current exports leave the national grouping of Welsh records blank, so NHS Wales is recognised by the local health board (`7A*`) that commissions a GP practice or pharmacy, or by the trust code (`RQF`, `RT4` or `RYT`); `Y54`–`Y63` means NHS England. For a Welsh trust site with another code, use `TrustSite::health_service`, which checks the operator.

## Supported exports

All use the ODS standard 27-column CSV layout, except for primary care networks, which have 12 columns. There is no header row, and dates are `YYYYMMDD`.

| Export | File | Reader |
|---|---|---|
| GP practices | `epraccur.csv` | `read_gp_practices` |
| Dispensaries / pharmacies | `edispensary.csv` | `read_dispensaries` |
| NHS trusts | `etr.csv` | `read_nhs_trusts` |
| Local health boards (Wales) | `wlhb.csv` | `read_local_health_boards` |
| Sub-ICB locations | `eccg.csv` | `read_sub_icb_locations` |
| NHS England regions | `eauth.csv` | `read_nhs_england_regions` |
| Primary care networks | `epcn.csv` | `read_primary_care_networks` |
| NHS trust sites | `ets.csv` | `read_nhs_trust_sites` |
| Local health board sites (Wales) | `wlhbsite.csv` | `read_local_health_board_sites` |

The site readers need version 0.3.1 or later. Use `read_nhs_trust_sites_with_operators` to keep the operating trust’s ODS code from column 15 of `ets.csv`. The Welsh report omits the board code. A site code’s prefix cannot reliably identify its operator. `read_gp_practices_with_settings` also returns each practice's prescribing setting as published, so that a role with no legacy number, such as `RO331` (PCC pharmacy), can be told from a blank one.

`read_nhs_england_regions` returns an empty list for empty or blank input. Nonblank input with no regions returns `Error::NoRegions`.

`read_network_memberships` reads which GP practices are in which network, from `epcncorepartnerdetails.csv`. Primary care networks need version 0.2.0 or later.

## ORD XML and role dates

From version 0.3.1, enable the `ord` feature on `nhs-ods`. Use `ord::read_search_codes` for one page of search results and `ord::read_organisation` for one detail response. Save the XML first using `_format=xml`. Both readers work offline.

Use `has_operational_role_on` with constants from `nhs_ods::roles` to check Welsh local health board (`RO142`), Welsh local health board site (`RO148`), Scottish health board (`RO190`), Scottish GP practice (`RO227`), or integrated care board (`RO318`) roles on a date. It checks the operational dates of the organisation and the role, including both endpoints. Legal dates are available separately.

## FHIR R4 JSON

From version 0.3.1, enable the `fhir` feature on `nhs-ods` to read saved JSON offline. Use `fhir::read_search` for a results page and its next link, or `fhir::read_organisation` for one organisation and its roles.

The reader keeps organisations with `search.mode` set to `match` or with no mode. It skips related organisations marked `include`.

For historical queries, use `fhir::read_history` with the CodeSystem `$lookup` responses for the organisation and every role assignment, including retired ones. Request `property=*` and the same `version` for each lookup. Use `History::check_against` with a complete Organization resource to detect missing secondary roles.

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
