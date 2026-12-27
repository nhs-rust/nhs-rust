# nhs-dmd

Rust types and parsers for the NHS **Dictionary of Medicines and Devices (dm+d)**.

dm+d is the NHS standard (SCCI0052) dictionary of descriptions and codes for medicines and devices used across the UK NHS. NHS Business Services Authority (NHSBSA) maintains it in partnership with NHS England. It is published weekly as XML on [NHS TRUD](https://isd.digital.nhs.uk/trud/).

This crate follows *Technical specification of data files for Release 2 of the dictionary of medicines and devices (dm+d)*, Release 2.0 Version 5.0, July 2026.

Also available as `nhs::dmd`, with the `dmd` feature of the [`nhs`](https://crates.io/crates/nhs) crate.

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

```rust,no_run
let release = nhs_dmd::Release::from_dir("path/to/unzipped/release")?;
for vmp in &release.vmp.vmps.items {
    let status = release.lookup.virtual_product_pres_status.description(&vmp.prescribing_status_code.0);
    println!("{} {} {:?}", vmp.id, vmp.name, status);
}
# Ok::<(), nhs_dmd::Error>(())
```

`Release::from_dir` identifies each XML file by its root element, not by its file name. Call `release.index()` to build an `Index` for lookups by typed identifier, untyped SNOMED CT `u64` (including historic IDs from `V*IDPREV` and supplementary `HISTORY`), GTIN barcode (`ampps_by_gtin` and `ampps_by_gtin_on`), or supplementary BNF code (`bnf_for_vmp` and `vmps_by_bnf`). You can also parse a single file with `nhs_dmd::from_str` or `nhs_dmd::from_reader`.

- Historic codes are followed through chains: if 1 became 2 and 2 became 3, then 1 finds 3.
- A GTIN matches with or without its leading zero, so 13 and 14 digit forms are the same.
- Finding a key takes expected O(1) time. GTIN filtering and deduplication take expected O(k) time for k matching records. Returning k BNF matches takes O(k).
- The seven core files require `VTM`, `ING`, `VMPS/VMP`, `AMPS/AMP`, `VMPPS/VMPP`, `AMPPS/AMPP`, and both `UNIT_OF_MEASURE` and `SUPPLIER` in the lookup file. A supplied GTIN file requires `AMPPS/AMPP`. The supplementary BNF file allows either or both of `VMPS` and `AMPS` to be absent, so `<BNF_DETAILS/>` is valid.
- A missing or blank optional XML element becomes `None`. JSON preserves empty and whitespace-only strings.
- Every type reads back the JSON that it writes with Serde.

## Data licence

This crate contains no dm+d data. Download dm+d from NHS TRUD under TRUD's licence terms; the [`nhs-trud`](../nhs-trud/) crate can download and verify it. The test fixtures are synthetic.

## Research notes

See [docs/research.md](docs/research.md).

## License

MIT OR Apache-2.0 OR GPL-2.0 OR GPL-3.0 OR BSD-3-Clause
