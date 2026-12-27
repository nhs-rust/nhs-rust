# nhs-ods

Chwilio all-lein yng **Ngwasanaeth Data Sefydliadau** y GIG (Organisation Data Service, ODS). Llwythwch yr allforion CSV cyhoeddedig, yna chwiliwch am sefydliad yn ôl ei god ODS i gael ei enw, ei fath, a'i ddyddiadau agor a chau.

Ar gael hefyd fel `nhs::ods`.

- Crate: https://crates.io/crates/nhs-ods
- Dogfennaeth: https://docs.rs/nhs-ods

## Allforion a gefnogir

Mae pob un yn defnyddio cynllun CSV safonol 27 colofn ODS, ac eithrio rhwydweithiau gofal sylfaenol, sydd â 12 colofn. Nid oes rhes bennawd, ac mae'r dyddiadau ar ffurf `YYYYMMDD`.

| Allforio | Ffeil | Darllenydd |
|---|---|---|
| Practisau meddygon teulu | `epraccur.csv` | `read_gp_practices` |
| Ymddiriedolaethau'r GIG | `etr.csv` | `read_nhs_trusts` |
| Byrddau iechyd lleol Cymru | `wlhb.csv` | `read_local_health_boards` |
| Lleoliadau Sub-ICB | `eccg.csv` | `read_sub_icb_locations` |
| Rhanbarthau NHS England | `eauth.csv` | `read_nhs_england_regions` |
| Rhwydweithiau gofal sylfaenol | `epcn.csv` | `read_primary_care_networks` |

Mae `read_nhs_england_regions` yn dychwelyd rhestr wag ar gyfer mewnbwn gwag neu resi gwag yn unig. Os oes rhesi nad ydynt yn wag ond dim rhanbarthau, mae'n dychwelyd `Error::NoRegions`.

Mae `read_network_memberships` yn darllen pa bractisau meddygon teulu sydd ym mha rwydwaith, o `epcncorepartnerdetails.csv`. Mae angen fersiwn 0.2.0 neu ddiweddarach ar gyfer rhwydweithiau gofal sylfaenol.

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
