# nhs-epd

Darllenydd Rust ffrydio ar gyfer **Set Ddata Rhagnodi Lloegr** NHSBSA (English Prescribing Dataset, EPD): pob eitem bresgripsiwn a ysgrifennwyd gan ragnodwyr gofal sylfaenol y GIG yn Lloegr ac a weinyddwyd yn y gymuned, wedi'i chrynhoi fesul mis, practis, a chyflwyniad.

Mae pob ffeil fisol yn CSV o tua 17 miliwn o resi a 7 GB. Mae `Reader` yn dal un rhes ar y tro, felly nid yw'r defnydd o'r cof yn tyfu gyda'r ffeil, ac mae'r costau'n werthoedd `Decimal` union. Mae `Row` a `YearMonth` yn gweithredu `serde::Serialize` a `serde::Deserialize`, ac mae `YearMonth::first_day`, `YearMonth::last_day`, a `YearMonth::contains` yn trosi i ac o `Date` (`jiff::civil::Date`).

- Crate: https://crates.io/crates/nhs-epd
- Dogfennaeth: https://docs.rs/nhs-epd

## Set ddata

- EPD gyda chod SNOMED (o fis Gorffennaf 2025): https://opendata.nhsbsa.net/dataset/english-prescribing-dataset-epd-with-snomed-code
- EPD a ymddeolwyd (Ionawr 2014 i Fehefin 2025): https://opendata.nhsbsa.net/dataset/english-prescribing-data-epd
- Trwydded: Open Government Licence v3.0. Os byddwch yn ailddefnyddio'r data, cynhwyswch y datganiad "NHSBSA Copyright 2021-2026".

## Meysydd

Mae gan bob `Row` y mis adrodd, cod y practis, codau sylwedd cemegol a chyflwyniad BNF, y cod SNOMED CT (cynnyrch dm+d, ar gyfer [nhs-dmd](../nhs-geiriadur-meddyginiaethau-a-dyfeisiau/)), nifer yr eitemau, y swm, cyfanswm y swm, defnydd ADQ, cost net cynhwysion (NIC), y gost wirioneddol, a baner rhagnodwr anhysbys. Mae `practice_ods_code()` yn rhoi cod ODS ar gyfer [nhs-ods](../nhs-gwasanaeth-data-sefydliadau/).

Caiff colofnau eu canfod yn ôl enw'r pennawd, felly mae'r cynllun presennol a'r cynllun a ymddeolwyd yn gweithio.

Mae'r rhain yn wallau sy'n rhoi rhif y llinell: rhes â rhy ychydig neu ormod o golofnau, cod practis neu god cyflwyniad gwag, a gwerth `UNIDENTIFIED` nad yw'n `Y`, yn `N`, nac yn wag.

## Defnydd

```rust
use nhs_epd::{Decimal, Reader};

let mut nic = Decimal::ZERO;
for row in Reader::from_path("epd_snomed_202609.csv")? {
    let value = row?.nic;
    let scale = nic.scale().max(value.scale());
    nic = nic.checked_add(value).filter(|sum| sum.scale() >= scale)
        .ok_or("NIC total outside exact decimal range")?;
}
```

## Enghraifft: cost net cynhwysion fesul practis

```sh
cargo run --release -p nhs-epd --example nic_by_practice -- epd_snomed_202609.csv > nic.csv
```

O fersiwn 0.1.1 ymlaen, mae’r darllenydd yn gwrthod colofnau cydnabyddedig sy’n ymddangos fwy nag unwaith a thanlinellau mewn rhifau degol. Dim ond un mis fesul ffeil y mae `nic_by_practice` yn ei dderbyn.

Mewn ffeiliau â `BNF_CODE`, mae `BNF_CHEMICAL_SUBSTANCE` yn cynnwys cod. Mewn ffeiliau â `BNF_PRESENTATION_CODE`, mae’n cynnwys disgrifiad. Mae’r fersiwn ddatblygu yn gwrthod colofnau dyblyg ar gyfer y naill faes neu’r llall ac esbonyddion annilys fel `2e-+1`.

Mae'r ddau adroddiad yn stopio cyn ysgrifennu CSV os yw cyfanswm cost yn fwy na 96 did ar raddfa fwyaf manwl y mewnbynnau (0–28 lle degol) neu os yw cyfrif yn fwy na therfyn `u64`. Mae'r meincnod ffrydio'n gwirio cyfansymiau 16,384 o resi synthetig.

## Costau yn ôl statws y practis a’r cynnyrch

```sh
cargo run --release -p nhs-epd --example cost_by_product -- epd.csv epraccur.csv dmd/ > costs.csv
```

Defnyddiwch ffeiliau dm+d wedi’u dadsipio. Mae’r adroddiad yn adio’r NIC a’r gost wirioneddol yn ôl mis, statws y practis yn y ffeil ODS a ddarparwyd (wedi'i wirio ar `row.year_month.last_day()` drwy `Directory::lookup_on`), a’r cynnyrch (`nhs_dmd::Index::resolve_concept`, yn cynnwys VMP, AMP, a chodau SNOMED CT hanesyddol). Mae’n cadw rhesi heb gyfatebiaeth fel `unknown` ac yn defnyddio cod cyflwyniad BNF pan fo’r cod SNOMED ar goll.

Cyfieithiadau: [العربية](../../../ar-001/topics/nhs-مجموعة-بيانات-الوصفات-في-إنجلترا/), [Cymraeg](../../../cy-001/topics/nhs-set-ddata-rhagnodi-lloegr/), [English](../../../en-001/topics/nhs-epd/), [हिन्दी](../../../hi-001/topics/nhs-इंग्लैंड-प्रिस्क्रिप्शन-डेटासेट/), [中文](../../../zh-001/topics/nhs-英格兰处方数据集/)
