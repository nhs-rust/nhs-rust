# nhs

United Kingdom (UK) National Health Service (NHS) crates for Rust.

- Website: https://nhs-rust.github.io/ (in English, Chinese, Hindi, Welsh, and Arabic)
- Repository: https://github.com/nhs-rust/nhs-rust

## Crates

| Crate | Purpose |
|---|---|
| [`nhs`](https://crates.io/crates/nhs) | Umbrella crate. Version 0.0.1 is a placeholder that reserves the name. |
| [`nhs-dmd`](nhs-dmd/) | Rust types and parsers for the NHS Dictionary of Medicines and Devices (dm+d) weekly XML release files. |
| [`nhs-epd`](nhs-epd/) | Streaming reader for the NHSBSA English Prescribing Dataset (EPD) monthly CSV files, with exact decimal costs. |
| [`nhs-ods`](nhs-ods/) | Offline NHS Organisation Data Service (ODS) lookup: GP practices, NHS trusts, and local health boards by ODS code. Re-exported as `nhs::ods`. |
| [`nhs-trud`](nhs-trud/) | Client for the NHS TRUD API: list an item's releases, download a release, and verify its SHA-256 checksum. |

This repository contains code only. Download the data from its publishers: dm+d from NHS TRUD under its licence, ODS exports from NHS England Digital, and the EPD from the NHSBSA Open Data Portal (Open Government Licence v3.0).

## Repository layout

- `nhs-dmd/`: the dm+d crate, with its research notes in `nhs-dmd/docs/research.md`
- `nhs-epd/`: the English Prescribing Dataset reader
- `nhs-ods/`: the ODS lookup
- `nhs-trud/`: the TRUD API client that downloads dm+d (and other TRUD items)
- `locales/<code>/`: translated documentation; see `spec/locale/index.md`
- `nhs-rust.github.io/`: the website source, published with `make publish`; see `spec/monorepo-github-pages/index.md`
- `spec/`: project specs

## License

MIT OR Apache-2.0 OR GPL-2.0 OR GPL-3.0 OR BSD-3-Clause
