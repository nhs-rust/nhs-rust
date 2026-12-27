# nhs-dmd

Rust types and parsers for the NHS **Dictionary of Medicines and Devices (dm+d)**.

dm+d is the NHS standard (SCCI0052) dictionary of descriptions and codes for medicines and devices used across the UK NHS. NHS Business Services Authority (NHSBSA) maintains it in partnership with NHS England. It is published weekly as XML on [NHS TRUD](https://isd.digital.nhs.uk/trud/).

This crate follows *Technical specification of data files for Release 2 of the dictionary of medicines and devices (dm+d)*, Release 2.0 Version 5.0, July 2026.

- Crate: https://crates.io/crates/nhs-dmd
- Documentation: https://docs.rs/nhs-dmd

## Model

| Concept | Abbreviation | Rust type | Key | Parent |
|---|---|---|---|---|
| Virtual Therapeutic Moiety | VTM | `vtm::Vtm` | `VTMID` | |
| Virtual Medicinal Product | VMP | `vmp::Vmp` | `VPID` | VTM (optional) |
| Actual Medicinal Product | AMP | `amp::Amp` | `APID` | VMP |
| Virtual Medicinal Product Pack | VMPP | `vmpp::Vmpp` | `VPPID` | VMP |
| Actual Medicinal Product Pack | AMPP | `ampp::Ampp` | `APPID` | AMP and VMPP |

Every key is a SNOMED CT identifier.

Files: VTM, VMP, AMP, VMPP, AMPP, Ingredient, Lookup, and GTIN. Supplementary files: BNF/ATC, Historic codes, VTM Ingredient, and Trade Family.

## Usage

```rust
let release = nhs_dmd::Release::from_dir("path/to/unzipped/release")?;
for vmp in &release.vmp.vmps.items {
    println!("{} {}", vmp.id, vmp.name);
}
```

`Release::from_dir` identifies each XML file by its root element, not by its file name. Call `release.index()` to build an `Index` for lookups by typed identifier, untyped SNOMED CT `u64` (including historic IDs from `V*IDPREV` and supplementary `HISTORY`), GTIN barcode (`ampps_by_gtin` and `ampps_by_gtin_on`), or supplementary BNF code (`bnf_for_vmp` and `vmps_by_bnf`). You can also parse a single file with `nhs_dmd::from_str` or `nhs_dmd::from_reader`. Historic codes are followed through chains, and a GTIN matches with or without its leading zero. Finding a key takes expected O(1) time. Processing k GTIN or BNF matches takes expected O(k) time.

The core files require `VTM`, `ING`, `VMPS/VMP`, `AMPS/AMP`, `VMPPS/VMPP`, `AMPPS/AMPP`, `UNIT_OF_MEASURE`, `SUPPLIER`. A GTIN file requires `AMPPS/AMPP`. The supplementary BNF file may omit both `VMPS` and `AMPS`. Blank optional XML elements become `None`. JSON preserves empty strings and whitespace.

## Data licence

This crate contains no dm+d data. Download dm+d from NHS TRUD under TRUD's licence terms. The test fixtures are synthetic.

## Research notes

See [dm+d research notes](../dmd-research-notes/).

Translations: [العربية](../../../ar-001/topics/nhs-قاموس-الأدوية-والأجهزة/), [Cymraeg](../../../cy-001/topics/nhs-geiriadur-meddyginiaethau-a-dyfeisiau/), [English](../../../en-001/topics/nhs-dmd/), [हिन्दी](../../../hi-001/topics/nhs-औषधि-और-उपकरण-शब्दकोश/), [中文](../../../zh-001/topics/nhs-药品与器械字典/)
