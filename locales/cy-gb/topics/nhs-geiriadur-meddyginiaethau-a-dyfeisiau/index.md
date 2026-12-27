# nhs-dmd

Mathau a dosrannwyr Rust ar gyfer **Geiriadur Meddyginiaethau a Dyfeisiau (dm+d)** y GIG.

Mae dm+d yn eiriadur safonol y GIG (SCCI0052) o ddisgrifiadau a chodau ar gyfer meddyginiaethau a dyfeisiau a ddefnyddir ar draws GIG y Deyrnas Unedig. Mae Awdurdod Gwasanaethau Busnes y GIG (NHSBSA) yn ei gynnal mewn partneriaeth â NHS England. Caiff ei gyhoeddi bob wythnos fel XML ar [NHS TRUD](https://isd.digital.nhs.uk/trud/).

Mae'r crate hwn yn dilyn *Technical specification of data files for Release 2 of the dictionary of medicines and devices (dm+d)*, Rhyddhad 2.0 Fersiwn 5.0, Gorffennaf 2026.

- Crate: https://crates.io/crates/nhs-dmd
- Dogfennaeth: https://docs.rs/nhs-dmd

## Model

| Cysyniad | Talfyriad | Math Rust | Allwedd | Rhiant |
|---|---|---|---|---|
| Moiety Therapiwtig Rhithwir | VTM | `vtm::Vtm` | `VTMID` | |
| Cynnyrch Meddyginiaethol Rhithwir | VMP | `vmp::Vmp` | `VPID` | VTM (dewisol) |
| Cynnyrch Meddyginiaethol Gwirioneddol | AMP | `amp::Amp` | `APID` | VMP |
| Pecyn Cynnyrch Meddyginiaethol Rhithwir | VMPP | `vmpp::Vmpp` | `VPPID` | VMP |
| Pecyn Cynnyrch Meddyginiaethol Gwirioneddol | AMPP | `ampp::Ampp` | `APPID` | AMP a VMPP |

Mae pob allwedd yn ddynodydd SNOMED CT.

Ffeiliau: VTM, VMP, AMP, VMPP, AMPP, Cynhwysyn, Chwilio (Lookup), a GTIN. Ffeiliau atodol: BNF/ATC, Codau hanesyddol, Cynhwysion VTM, a Theulu Masnach (Trade Family).

## Defnydd

```rust
let release = nhs_dmd::Release::from_dir("path/to/unzipped/release")?;
for vmp in &release.vmp.vmps.items {
    println!("{} {}", vmp.id, vmp.name);
}
```

Mae `Release::from_dir` yn adnabod pob ffeil XML yn ôl ei helfen wraidd, nid yn ôl enw'r ffeil. Galwch `release.index()` i adeiladu `Index` ar gyfer chwiliadau yn ôl dynodydd wedi'i deipio, cod SNOMED CT `u64` (gan gynnwys codau hanesyddol o `V*IDPREV` a `HISTORY`), cod bar GTIN (`ampps_by_gtin` a `ampps_by_gtin_on`), neu god BNF atodol (`bnf_for_vmp` a `vmps_by_bnf`). Gallwch hefyd ddosrannu un ffeil gyda `nhs_dmd::from_str` neu `nhs_dmd::from_reader`. Dilynir cadwyni o godau hanesyddol hyd at y cod cyfredol, ac mae GTIN yn cyfateb gyda'r sero arweiniol neu hebddo. Yr amser disgwyliedig i ddod o hyd i allwedd yw O(1). Yr amser disgwyliedig i brosesu k cofnod GTIN neu BNF cyfatebol yw O(k).

Mae'r ffeiliau craidd yn gofyn am `VTM`, `ING`, `VMPS/VMP`, `AMPS/AMP`, `VMPPS/VMPP`, `AMPPS/AMPP`, `UNIT_OF_MEASURE`, `SUPPLIER`. Mae angen `AMPPS/AMPP` ar ffeil GTIN. Gall `VMPS` ac `AMPS` fod yn absennol o'r ffeil BNF atodol. Daw elfennau XML dewisol gwag yn `None`. Mae JSON yn cadw llinynnau gwag a bylchau.

## Trwydded data

Nid yw'r crate hwn yn cynnwys unrhyw ddata dm+d. Lawrlwythwch dm+d o NHS TRUD o dan delerau trwydded TRUD. Mae'r data prawf yn synthetig.

## Nodiadau ymchwil

Gweler [Nodiadau ymchwil dm+d](../nodiadau-ymchwil-dmd/).

Cyfieithiadau: [العربية](../../../ar-001/topics/nhs-قاموس-الأدوية-والأجهزة/), [Cymraeg](../../../cy-001/topics/nhs-geiriadur-meddyginiaethau-a-dyfeisiau/), [English](../../../en-001/topics/nhs-dmd/), [हिन्दी](../../../hi-001/topics/nhs-औषधि-और-उपकरण-शब्दकोश/), [中文](../../../zh-001/topics/nhs-药品与器械字典/)
