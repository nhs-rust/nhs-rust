Synthetic fixtures for the CSV files in a monthly NHS Wales Shared Services
Partnership (NWSSP) GP Prescribing Data Extract archive:

- `gp_data_sample.csv`: presentation-level prescribing rows (`GPDataYYYYMM.csv`)
- `chem_substance_sample.csv`: 9-character BNF chemical substance lookup (`ChemSubstance.csv`)
- `address_sample.csv`: practice name and address (`Address.csv`)

The column names follow NWSSP's
[explanatory notes](https://nwssp.nhs.wales/ourservices/primary-care-services/primary-care-services-documents/explanatory-notes-for-the-gp-data-extract/)
and published archives checked on 31 December 2026: 15 months from June 2018 to
October 2026. Those from June 2023 onwards add `PsuPracticeCode` and
`ClusterID` to `Address.csv`, as this sample does. The archives also hold
`BNF.csv`, which the crate does not read. The space before `Chemical` is as
published. Published files also use CRLF endings and pad the names with spaces;
`tests/reader.rs` covers both.

All health boards, practices, names, addresses, postcodes, quantities, and costs
are invented. No real NHS Wales data is included.
