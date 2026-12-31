Synthetic rows in the ODS standard 27-column layout (no header row, YYYYMMDD
dates). Includes `epraccur.csv` (GP practices), `edispensary.csv` (community
pharmacies and dispensing appliance contractors in England and Wales), `etr.csv`
(NHS trusts), `wlhb.csv` (Welsh local health boards), `eccg.csv` (Sub-ICB
locations), and `eauth.csv` (NHS England regions). The codes, names, addresses,
and postcodes are made up; they are not real organisations.

Welsh rows follow the exports downloaded on 2026-12-31: the national grouping
(column 3) is blank, and a dispensary names its local health board in column 24
("Current Care Organisation" in the Reference Data Catalogue). Board codes start
`7A`; the fixtures use `7A9`, which no board has.

`epcn.csv` (primary care networks, 12 columns) and `epcncorepartnerdetails.csv`
(the GP practices in them, 11 columns) are synthetic too, in the layout of the
ODS Data Search and Export reports downloaded on 2026-12-24.

The synthetic site rows follow the ODS Reference Data Catalogue for
[NHS trust sites](https://www.odsdatasearchandexport.nhs.uk/referenceDataCatalogue/NHS-Trusts-and-NHS-Trust-Sites_565791609.html)
(`ets.csv`, optional operating trust in column 15) and
[Welsh local health board sites](https://www.odsdatasearchandexport.nhs.uk/referenceDataCatalogue/Welsh-Local-Health-Boards-and-Sites_571326072.html)
(`wlhbsite.csv`, column 15 blank).

`ord-search.xml`, `ord-icb.xml` and `ord-scotland.xml` are synthetic responses
based on the ORD [search](https://digital.nhs.uk/services/organisation-data-service/organisation-data-service-apis/technical-guidance-ord/search-endpoint)
and [organisation](https://digital.nhs.uk/services/organisation-data-service/organisation-data-service-apis/technical-guidance-ord/organisation-endpoint)
endpoints. The examples use published role identifiers and invented organisations.

`fhir-icb.json` and the JSON built in `tests/fhir.rs` follow the NHS England
[Organisation Data Terminology examples](https://digital.nhs.uk/restapi/oas/581286)
and the sandbox CodeSystem `$lookup` response with `property=*`. They use
invented identifiers and the same role dates as the synthetic ORD examples.
