# nhs

United Kingdom (UK) National Health Service (NHS) crates for Rust.

The `nhs` crate is the umbrella crate. It re-exports nhs-ods as `nhs::ods`.

Translations: [العربية](../ar-001/), [Cymraeg](../cy-001/), [English](../en-001/), [हिन्दी](../hi-001/), [中文](../zh-001/)

## Crates

- [nhs-dmd](topics/nhs-dmd/): Rust types and parsers for the NHS Dictionary of Medicines and Devices (dm+d).
- [nhs-trud](topics/nhs-trud/): a client for the NHS TRUD API: list releases, download a release, and verify its SHA-256 checksum.
- [nhs-ods](topics/nhs-ods/): an offline lookup of GP practices, NHS trusts, and local health boards by ODS code.
- [nhs-epd](topics/nhs-epd/): a streaming reader for the English Prescribing Dataset (EPD), with exact decimal costs.

## Notes

- [dm+d research notes](topics/dmd-research-notes/): what dm+d is, how it is distributed, and its XML file structure.

## Licence

MIT OR Apache-2.0 OR GPL-2.0 OR GPL-3.0 OR BSD-3-Clause
