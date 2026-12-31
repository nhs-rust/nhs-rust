# nhs-ods

An offline lookup for the NHS **Organisation Data Service** (ODS). Load the published CSV exports, then look an organisation up by its ODS code to get its name, type, and open and close dates.

Also available as `nhs::ods`, the default feature of the `nhs` crate. `OdsCode` and `HealthService` come from [`nhs-core`](https://crates.io/crates/nhs-core).

## UK health services

The UK has four devolved public health services, represented by `HealthService`:

- **NHS England** (`HealthService::NhsEngland`)
- **NHS Wales** (`HealthService::NhsWales`)
- **NHS Scotland** (`HealthService::NhsScotland`)
- **Health and Social Care in Northern Ireland** (`HealthService::HealthAndSocialCareNorthernIreland`; Northern Ireland's public health service is named *Health and Social Care in Northern Ireland*, not "NHS Northern Ireland")

Use `OrganisationKind::health_service` for single-service export kinds, `Organisation::health_service` to resolve shared England-and-Wales CSV records (`epraccur.csv`, `edispensary.csv`, `etr.csv`, `ets.csv`), and `Directory::by_health_service` to filter a directory by service. Current exports leave the national grouping of Welsh records blank, so NHS Wales is recognised by the local health board (`7A*`) that commissions a GP practice or pharmacy, or by the trust code (`RQF`, `RT4` or `RYT`); `Y54`–`Y63` means NHS England. Some sites of Welsh trusts have other codes, and only `TrustSite::health_service`, which checks the operator, finds those. Records from the Channel Islands, the Isle of Man and some others have no health service.

## Supported CSV exports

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

The site readers need version 0.3.1 or later. Use `read_nhs_trust_sites_with_operators` to keep the operating trust’s ODS code from column 15 of `ets.csv`. The Welsh report omits the board code. A site code’s prefix cannot reliably identify its operator.

`read_gp_practices_with_settings` also returns each practice's prescribing setting as published, so that a role with no legacy number, such as `RO331` (PCC pharmacy), can be told from a blank one.

The two site readers in the table return organisations for `Directory::extend`. The additional trust reader returns `TrustSite` values. Use `entry.site` for the site and `entry.operator.as_ref().and_then(|code| trusts.get(code))` to find its operator in a `Directory` loaded from `etr.csv`. A missing operator is `None`.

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

`lookup` trims and uppercases the code. An organisation is closed if it has a close date, or (for GP practices) if its status is closed (`C` or `INACTIVE`), dormant, or proposed. `lookup` answers from the export alone and does not know today's date, so it treats a future close date as closed. To ask about a date, including today, use `lookup_on`. `lookup_on(code, date)` and `Organisation::is_open_on(date)` treat open and close dates as inclusive (an organisation closing on `2020-03-31` is open through 31 March 2020 and closed from 1 April 2020). `Directory` also supports iterating (`for org in &ods`) and filtering with `by_kind`, `by_health_service`, and `open_on`. A string that is not a valid ODS code is `Unknown`; use `OdsCode::new` to check for that yourself.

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

`Organisation::commissioner` is the ODS code of the Sub-ICB location that commissions a GP practice or primary care network, or of the local health board for a practice in Wales. For a dispensary it is the "Current Care Organisation" of the export (column 24). It is `None` for other kinds.

## ORD XML and role dates

From version 0.3.1, enable the `ord` feature on `nhs-ods`. Use `ord::read_search_codes` for one page of search results and `ord::read_organisation` for one detail response. Save the XML first using `_format=xml`. Both readers work offline.

Use `has_operational_role_on` with constants from `nhs_ods::roles` to check Welsh local health board (`roles::WELSH_LOCAL_HEALTH_BOARD`, `RO142`), Welsh local health board site (`RO148`), Scottish health board (`RO190`), Scottish GP practice (`RO227`), or integrated care board (`RO318`) roles on a date. Use `roles::health_service` to map single-nation role codes to a `HealthService`. It checks the operational dates of the organisation and the role, including both endpoints. Legal dates are available separately.

The [ORD search endpoint](https://digital.nhs.uk/services/organisation-data-service/organisation-data-service-apis/technical-guidance-ord/search-endpoint) reports only the primary role in its summaries. An ICB can have primary role `RO261` and a separate `RO318` role. To check the dates, save a search page as `search.xml` and the [detail response](https://digital.nhs.uk/services/organisation-data-service/organisation-data-service-apis/technical-guidance-ord/organisation-endpoint) for each code as `details/CODE.xml`.

```sh
cargo run -p nhs-ods --features ord --example ord_roles -- RO318 2024-04-01 search.xml details
```

For example, start with `https://directory.spineservices.nhs.uk/ORD/2-0-0/organisations?Roles=RO318&Limit=100&_format=xml`. Follow the pagination headers for further pages. The detail URL ends in `/organisations/CODE?_format=xml`. These readers expect individual ORD API responses. Bulk TRUD releases and FHIR resources use other layouts.

## FHIR R4 JSON

From version 0.3.1, enable the `fhir` feature on `nhs-ods` to read saved JSON offline. Use `fhir::read_search` for a results page and its next link, or `fhir::read_organisation` for one organisation and its roles.

The reader keeps organisations with `search.mode` set to `match` or with no mode. It skips related organisations marked `include`.

For historical queries, use `fhir::read_history` with the CodeSystem `$lookup` responses for the organisation and every role assignment, including retired ones. Request `property=*` and the same `version` for each lookup. Use `History::check_against` with a complete Organization resource to detect missing secondary roles.

The [Organisation Data Terminology API](https://digital.nhs.uk/developer/api-catalogue/organisation-data-terminology) publishes organisation dates in `ods-organization-code` and role histories in `organization-role-instance`. Use each role’s `instanceID` as its lookup code. The two CodeSystems can have different default versions. The reader checks the organisation code, version and primary role count.

```rust,no_run
use nhs_ods::{Date, fhir};
use std::fs::File;

let organisation = File::open("organisation-lookup.json")?;
let roles = [File::open("primary.json")?, File::open("icb.json")?];
let history = fhir::read_history(organisation, roles)?;
let detail = fhir::read_organisation(File::open("organisation.json")?)?;
history.check_against(&detail)?;
let day = Date::constant(2024, 4, 1);
println!("{}", history.has_operational_role_on("RO318", day));
# Ok::<(), nhs_ods::Error>(())
```

## Example

```sh
cargo run -p nhs-ods --example lookup -- path/to/csv-dir A81001 RJ1 7A1
```

## Data licence

This crate contains no ODS data. NHS England Digital publishes the ODS CSV exports under the Open Government Licence v3.0.

## Column layout

We checked the readers against [ODS Data Search and Export](https://www.odsdatasearchandexport.nhs.uk/) reports on 21 December 2026, the two primary care network reports on 24 December and the two site reports on 28 December. The [NHS trust site](https://www.odsdatasearchandexport.nhs.uk/referenceDataCatalogue/NHS-Trusts-and-NHS-Trust-Sites_565791609.html) and [Welsh board site](https://www.odsdatasearchandexport.nhs.uk/referenceDataCatalogue/Welsh-Local-Health-Boards-and-Sites_571326072.html) layouts differ in column 15.

The GP-only columns follow the [reference data catalogue](https://www.odsdatasearchandexport.nhs.uk/referenceDataCatalogue/565791179.html). Current GP reports give the status as `ACTIVE`, `INACTIVE`, `DORMANT`, or `PROPOSED`, and the prescribing setting as role ids such as `RO76` (GP practice); the legacy single characters are still accepted.

## Tests

The fixtures in `tests/fixtures/` are synthetic rows: made-up codes, names, and postcodes. `tests/acceptance.rs` is the first acceptance test. It loads a GP practice export, looks up one open practice and one closed practice, and tells both apart from an unknown code.

## License

MIT OR Apache-2.0 OR GPL-2.0 OR GPL-3.0 OR BSD-3-Clause
