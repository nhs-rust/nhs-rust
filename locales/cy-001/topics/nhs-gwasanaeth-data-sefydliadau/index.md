# nhs-ods

Chwilio all-lein yng **Ngwasanaeth Data Sefydliadau** y GIG (Organisation Data Service, ODS). Llwythwch yr allforion CSV cyhoeddedig, yna chwiliwch am sefydliad yn ôl ei god ODS i gael ei enw, ei fath, a'i ddyddiadau agor a chau.

Ar gael hefyd fel `nhs::ods`.

- Crate: https://crates.io/crates/nhs-ods
- Dogfennaeth: https://docs.rs/nhs-ods

## Gwasanaethau iechyd y DU

Mae gan y DU bedwar gwasanaeth iechyd cyhoeddus datganoledig, wedi'u cynrychioli gan `HealthService`:

- **NHS England** (`HealthService::NhsEngland`)
- **NHS Wales** / GIG Cymru (`HealthService::NhsWales`)
- **NHS Scotland** (`HealthService::NhsScotland`)
- **Health and Social Care in Northern Ireland** (`HealthService::HealthAndSocialCareNorthernIreland`; enw gwasanaeth iechyd cyhoeddus Gogledd Iwerddon yw *Health and Social Care in Northern Ireland*, nid "NHS Northern Ireland")

Defnyddiwch `OrganisationKind::health_service` ar gyfer mathau un gwasanaeth, `Organisation::health_service` i ddosbarthu cofnodion CSV a rennir rhwng Lloegr a Chymru, a `Directory::by_health_service` i hidlo cyfeiriadur yn ôl gwasanaeth. Mae'r allforion presennol yn gadael grwpio cenedlaethol cofnodion Cymru yn wag, felly adnabyddir NHS Wales drwy'r bwrdd iechyd lleol (`7A*`) sy'n comisiynu practis meddyg teulu neu fferyllfa, neu drwy god yr ymddiriedolaeth (`RQF`, `RT4` neu `RYT`); mae `Y54`–`Y63` yn golygu NHS England. Ar gyfer safle ymddiriedolaeth yng Nghymru sydd â chod arall, defnyddiwch `TrustSite::health_service`, sy'n gwirio'r gweithredwr.

## Allforion a gefnogir

Mae pob un yn defnyddio cynllun CSV safonol 27 colofn ODS, ac eithrio rhwydweithiau gofal sylfaenol, sydd â 12 colofn. Nid oes rhes bennawd, ac mae'r dyddiadau ar ffurf `YYYYMMDD`.

| Allforio | Ffeil | Darllenydd |
|---|---|---|
| Practisau meddygon teulu | `epraccur.csv` | `read_gp_practices` |
| Fferyllfeydd / gweinyddu | `edispensary.csv` | `read_dispensaries` |
| Ymddiriedolaethau'r GIG | `etr.csv` | `read_nhs_trusts` |
| Byrddau iechyd lleol Cymru | `wlhb.csv` | `read_local_health_boards` |
| Lleoliadau Sub-ICB | `eccg.csv` | `read_sub_icb_locations` |
| Rhanbarthau NHS England | `eauth.csv` | `read_nhs_england_regions` |
| Rhwydweithiau gofal sylfaenol | `epcn.csv` | `read_primary_care_networks` |
| Safleoedd ymddiriedolaethau’r GIG | `ets.csv` | `read_nhs_trust_sites` |
| Safleoedd byrddau iechyd lleol Cymru | `wlhbsite.csv` | `read_local_health_board_sites` |

Mae angen fersiwn 0.3.1 neu ddiweddarach ar gyfer y darllenwyr safleoedd. Defnyddiwch `read_nhs_trust_sites_with_operators` i gadw cod ODS yr ymddiriedolaeth sy’n rhedeg y safle o golofn 15 yn `ets.csv`. Nid yw adroddiad Cymru yn cynnwys cod y bwrdd. Nid yw rhagddodiad cod y safle yn ffordd ddibynadwy o adnabod y corff sy’n ei redeg. Mae `read_gp_practices_with_settings` hefyd yn dychwelyd lleoliad rhagnodi pob practis fel y'i cyhoeddwyd, fel y gellir gwahaniaethu rhwng rôl heb rif etifeddol, megis `RO331` (fferyllfa PCC), a cholofn wag.

Mae `read_nhs_england_regions` yn dychwelyd rhestr wag ar gyfer mewnbwn gwag neu resi gwag yn unig. Os oes rhesi nad ydynt yn wag ond dim rhanbarthau, mae'n dychwelyd `Error::NoRegions`.

Mae `read_network_memberships` yn darllen pa bractisau meddygon teulu sydd ym mha rwydwaith, o `epcncorepartnerdetails.csv`. Mae angen fersiwn 0.2.0 neu ddiweddarach ar gyfer rhwydweithiau gofal sylfaenol.

## XML ORD a dyddiadau rolau

O fersiwn 0.3.1 ymlaen, galluogwch y nodwedd `ord` yn `nhs-ods`. Defnyddiwch `ord::read_search_codes` i ddarllen un dudalen o ganlyniadau chwilio ac `ord::read_organisation` i ddarllen manylion un sefydliad. Cadwch yr XML yn gyntaf gan ddefnyddio `_format=xml`. Mae’r ddau ddarllenydd yn gweithio all-lein.

Defnyddiwch `has_operational_role_on` gyda chysonion `nhs_ods::roles` i wirio rôl bwrdd iechyd lleol Cymru (`RO142`), safle bwrdd iechyd lleol Cymru (`RO148`), bwrdd iechyd yn yr Alban (`RO190`), practis meddygon teulu yn yr Alban (`RO227`) neu fwrdd gofal integredig (`RO318`) ar ddyddiad penodol. Mae’n gwirio dyddiadau gweithredu’r sefydliad a’r rôl, gan gynnwys y diwrnod cyntaf a’r olaf. Mae’r dyddiadau cyfreithiol ar gael ar wahân.

## JSON FHIR R4

O fersiwn 0.3.1 ymlaen, galluogwch y nodwedd `fhir` yn `nhs-ods` i ddarllen ffeiliau JSON sydd wedi’u cadw all-lein. Defnyddiwch `fhir::read_search` i ddarllen tudalen o ganlyniadau a’r ddolen i’r dudalen nesaf, neu `fhir::read_organisation` i ddarllen un sefydliad a’i rolau.

Mae’r darllenydd yn cadw sefydliadau pan fo `search.mode` yn `match` neu pan nad oes modd wedi’i nodi. Mae’n hepgor sefydliadau cysylltiedig sydd wedi’u marcio’n `include`.

I holi am yr hanes, rhowch ymatebion `$lookup` y CodeSystem ar gyfer y sefydliad a phob rôl a neilltuwyd iddo, gan gynnwys rhai sydd wedi dod i ben, i `fhir::read_history`. Defnyddiwch `property=*` a’r un `version` ym mhob cais. Defnyddiwch `History::check_against` gydag adnodd Organization cyflawn i ganfod rolau eilaidd sydd ar goll.

## Defnydd

```rust
use nhs_ods::{Date, Directory, Lookup, read_gp_practices};

let mut ods = Directory::new();
ods.extend(read_gp_practices(std::fs::File::open("epraccur.csv")?)?);
match ods.lookup("A81001") {
    Lookup::Open(org) => println!("{} {:?}", org.name, org.open_date),
    Lookup::Closed(org) => println!("{} {:?}", org.name, org.close_date),
    Lookup::Unknown => println!("?"),
}
let on_date = ods.lookup_on("A81001", Date::constant(2020, 3, 31));
```

Mae `lookup` yn tocio'r cod ac yn ei droi'n briflythrennau. Mae sefydliad ar gau os oes ganddo ddyddiad cau, neu (ar gyfer practisau meddygon teulu) os yw ei statws ar gau, yn segur, neu'n arfaethedig. Nid yw `lookup` yn gwybod y dyddiad heddiw, felly mae'n trin dyddiad cau yn y dyfodol fel un sydd ar gau. I holi am ddyddiad, gan gynnwys heddiw, defnyddiwch `lookup_on(code, date)`, sy'n trin dyddiadau agor a chau fel rhai cynhwysol. Mae llinyn nad yw'n god ODS dilys yn `Unknown`. Cyhoeddir allforion ODS gan NHS England Digital o dan y Drwydded Llywodraeth Agored v3.0.

## Profion

Mae'r data prawf yn ffug. Mae'r prawf derbyn cyntaf yn llwytho allforio practisau meddygon teulu, yn chwilio am un practis agored ac un practis caeedig, ac yn gwahaniaethu'r ddau oddi wrth god anhysbys.

Cyfieithiadau: [العربية](../../../ar-001/topics/nhs-خدمة-بيانات-المؤسسات/), [Cymraeg](../../../cy-001/topics/nhs-gwasanaeth-data-sefydliadau/), [English](../../../en-001/topics/nhs-ods/), [हिन्दी](../../../hi-001/topics/nhs-संगठन-डेटा-सेवा/), [中文](../../../zh-001/topics/nhs-机构数据服务/)
