# nhs-fake

Data GIG ffug ar gyfer profion, arddangosiadau a meincnodau: allforion ODS, rhyddhadau dm+d, rhesi Set Ddata Rhagnodi Lloegr, a rhifau GIG. Mae'r cyfan yn ddychmygol: nid oes unrhyw sefydliad, claf, meddyginiaeth na phris go iawn wedi'i gynnwys. Yr eithriad yw rhestrau codau Categori Gweinyddol a Grŵp Ethnig Geiriadur Data NHS Wales, sef y codau a gyhoeddwyd.

Ar gael hefyd fel `nhs::fake`, gyda nodwedd `fake` y crate `nhs`, ac o'r llinell orchymyn fel [`nhs fake`](../nhs-llinell-orchymyn/).

- Crate: https://crates.io/crates/nhs-fake
- Dogfennaeth: https://docs.rs/nhs-fake

## Defnydd

```rust
use nhs_fake::{DmdFile, Fake, OrganisationKind};

let fake = Fake::new(42);
fake.write_ods(OrganisationKind::GpPractice, 100, std::fs::File::create("epraccur.csv")?)?;
fake.write_epd(2026, 9, 100, 1_000, std::fs::File::create("epd.csv")?)?;
for file in DmdFile::ALL {
    fake.write_dmd(*file, 10, std::fs::File::create(file.file_name())?)?;
}
let numbers: Vec<String> = fake.nhs_numbers().take(10).collect();
```

Mae'r un hedyn bob amser yn rhoi'r un data, ac mae'r rhannau'n cyd-fynd â'i gilydd. Mae'r practisau yn y rhesi rhagnodi i'w cael yn yr allforio practisau a wnaed gyda'r un hedyn. Eu meddyginiaethau yw'r chwech cyntaf yn y rhyddhad dm+d, felly ysgrifennwch o leiaf chwe meddyginiaeth i gysylltu'r ddau. Mae pob wythfed sefydliad ar gau.

Mae angen fersiwn 0.1.1 neu ddiweddarach ar `write_dmd`, a fersiwn 0.2.0 neu ddiweddarach ar `write_network_memberships` a `write_trud_releases`. Mae `write_trud_releases` yn ysgrifennu rhestr o ryddhadau fel y mae API TRUD yn ei rhoi, i brofi cod sy'n defnyddio `nhs-trud` gyda'ch gweinydd eich hun.

O fersiwn 0.3.1 o `nhs-fake` ymlaen, mae `Fake::write_ods` yn derbyn `OrganisationKind::NhsTrustSite` ac `OrganisationKind::LocalHealthBoardSite`. Cynhyrchwch `etr.csv` ac `ets.csv` gyda’r un hedyn a’r un nifer o resi i gysylltu pob safle â’r ymddiriedolaeth sy’n ei redeg drwy’r cod yng ngholofn 15. Mae’r golofn hon yn wag ar gyfer safleoedd Cymru yn `wlhbsite.csv`.

O fersiwn 0.2.1 ymlaen, defnyddiwch `Fake::validate_epd` i wirio’r dadleuon cyn creu ffeiliau. Y terfyn ar gyfer pob allforyn ODS a phob grŵp o bractisau rhagnodi yw 99,999,999 o sefydliadau.

## Beth sy'n dangos bod y data'n ffug

| Maes | Gwerth |
|---|---|
| Cod sefydliad | Yn dechrau â `ZZ`, `ZT`, `ZW`, `ZH`, `ZB`, `ZS`, `ZR` neu `ZP` |
| Enw sefydliad | Yn dechrau ag `EXAMPLE` |
| Cod post | Yn dechrau â `ZZ99` |
| Ffôn | `01632 960000` i `960999`, a gedwir gan Ofcom ar gyfer dramâu |
| Rhif GIG | Yn dechrau â `999`, nas rhoddir i gleifion; digid gwirio dilys |
| Codau BNF a SNOMED CT | Dalfannau nad ydynt yn dynodi unrhyw gynnyrch |
| Cod bar (GTIN) | Yn dechrau â `952`, a gedwir gan GS1 ar gyfer enghreifftiau; digid gwirio dilys |

Cyfieithiadau: [العربية](../../../ar-001/topics/nhs-بيانات-وهمية/), [Cymraeg](../../../cy-001/topics/nhs-data-ffug/), [English](../../../en-001/topics/nhs-fake/), [हिन्दी](../../../hi-001/topics/nhs-काल्पनिक-डेटा/), [中文](../../../zh-001/topics/nhs-虚构数据/)
