# nhs-trud

Cleient Rust bach ar gyfer API **TRUD** y GIG (Technology Reference Update Distribution). O gael allwedd API tanysgrifiwr a rhif eitem, mae'n rhestru rhyddhadau'r eitem, yn lawrlwytho rhyddhad, ac yn gwirio ei swm gwirio SHA-256.

Mae TRUD yn dosbarthu terminolegau'r GIG, fel dm+d, Argraffiad DU SNOMED CT, a dosbarthiadau'r GIG. Mae'r crate hwn yn gydymaith i [nhs-dmd](../nhs-geiriadur-meddyginiaethau-a-dyfeisiau/): lawrlwythwch archif wythnosol dm+d yma, yna ei ddosrannu yno.

- Crate: https://crates.io/crates/nhs-trud
- Dogfennaeth: https://docs.rs/nhs-trud

## Beth sydd ei angen arnoch

- Cyfrif TRUD: https://isd.digital.nhs.uk/trud/
- Tanysgrifiad i bob eitem rydych am ei chael (gan dderbyn ei thrwydded)
- Eich allwedd API, a ddangosir ar dudalen "Your account" TRUD

## Defnydd

```rust
use nhs_trud::{Client, items};

let client = Client::new(std::env::var("TRUD_API_KEY")?);
let latest = client.latest_release(items::DMD)?;
let dir = client.download_and_unzip(&latest, "downloads")?;
```

Dim ond pan fo statws HTTP a `httpStatus` ill dau yn yr ystod 2xx y mae'r cleient yn derbyn rhestr o ryddhadau. Rhaid i'r ymateb gynnwys arae `releases`. Mae arae wag yn golygu nad oes unrhyw ryddhadau.

Mae `download` yn ysgrifennu ffeil `.part` dros dro ac yn ei hailenwi dim ond ar ôl i'r maint a'r SHA-256 gyfateb i'r rhyddhad, felly nid yw lawrlwythiad aflwyddiannus byth yn gadael ffeil dan yr enw terfynol. Os oes ffeil wedi'i gwirio yno eisoes, ni chaiff ei lawrlwytho eto. Gyda'r nodwedd ddiofyn `unzip` wedi'i galluogi, mae `download_and_unzip` a `nhs_trud::unzip` yn dadsipio'r archif (gan gynnwys ffeiliau `.zip` nythol ar y lefel uchaf) gan wrthod llwybrau croesi a dolenni symbolaidd.

Mae terfyn amser ar gysylltiadau sydd wedi stopio, mae lawrlwythiad yn stopio os yw'n mynd dros y maint a nodir yn y rhyddhad, ac mae dadsipio'n stopio ar 32 GiB. Newidiwch y terfynau hyn gyda `Client::with_limits`. Nid oes terfyn ar gyfanswm yr amser, oherwydd bod archifau'n fawr.

## Enghraifft

```sh
TRUD_API_KEY=... cargo run -p nhs-trud --example download_dmd -- downloads
```

Yn y fersiwn ddatblygu, mae `--parse` yn gwirio’r fersiwn a lawrlwythwyd gyda `nhs-dmd` ac yn dangos nifer y cofnodion. Cedwir yr archif a chaiff y ffeiliau dros dro eu dileu. Gosodwch `TRUD_API_KEY` yn yr amgylchedd ar gyfer y gorchymyn cyntaf. Mae’r ail orchymyn yn darllen cyfeiriadur o ffeiliau sydd eisoes wedi’u hechdynnu all-lein, heb allwedd a heb wirio’r archif.

```sh
cargo run --release -p nhs-trud --features pgp --example download_dmd -- --parse downloads
cargo run --release -p nhs-trud --example download_dmd -- --parse-only path/to/extracted
```

## Rhifau eitemau

| Cysonyn | Eitem | Enw |
|---|---|---|
| `DMD` | 24 | NHSBSA dm+d |
| `DMD_SUPPLEMENTARY` | 25 | NHSBSA dm+d atodol |
| `DMD_TEST_FILES` | 272 | Ffeiliau prawf NHSBSA dm+d |
| `DMD_XML_TRANSFORMATION_TOOL` | 239 | Offeryn trawsnewid XML dm+d |

O fersiwn 0.3.1 ymlaen, wrth echdynnu, ysgrifennir hyd at `Limits::max_extracted_bytes` o feitiau i gyd, gan gynnwys cynnwys ffeiliau ZIP nythol.

## Diogelwch

Mae'r allwedd API yn rhan o bob URL TRUD. Mae'r crate hwn yn ei chuddio yn allbwn `Debug` ac mewn negeseuon gwall.

## Gwirio llofnod PGP

Galluogwch y nodwedd Cargo ddewisol `pgp` i wirio archif sydd wedi'i lawrlwytho gyda llofnod PGP TRUD. Mae `verify_archive_signature_with_key` yn gwirio'r llofnod ar y ffeil swm gwirio gydag allwedd gyhoeddus rydych chi'n ei rhoi, yna'n cymharu'r archif â'r ffeil honno. Mae `verify_archive_signature` yn defnyddio'r allwedd y mae TRUD yn ei darparu, felly nid yw'n eich amddiffyn os yw ymateb TRUD ei hun wedi'i ffugio. Mae `verify_checksum_signature`, `verify_checksum_signature_with_key`, a `verify_pgp_signature` yn gwirio llofnod yn unig, nid yr archif. Fel arfer mae'r ffeil a lofnodwyd yn cynnwys hashiau MD5 neu SHA-1, sy'n wannach na SHA-256, felly mae hyn yn ychwanegu at y gwiriad yn `download` ac nid yw'n cymryd ei le.

Cyfieithiadau: [العربية](../../../ar-001/topics/nhs-عميل-trud/), [Cymraeg](../../../cy-001/topics/nhs-cleient-trud/), [English](../../../en-001/topics/nhs-trud/), [हिन्दी](../../../hi-001/topics/nhs-trud-डाउनलोड-क्लाइंट/), [中文](../../../zh-001/topics/nhs-trud-下载客户端/)
