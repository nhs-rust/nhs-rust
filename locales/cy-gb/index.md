# nhs

Crates Rust ar gyfer data’r Gwasanaeth Iechyd Gwladol (GIG) yn Lloegr.

Chwiliwch am bractis meddyg teulu yn ôl ei god ODS, dewch o hyd i feddyginiaeth yn y geiriadur dm+d neu darllenwch ddata rhagnodi misol. Defnyddiwch y cleient TRUD i lawrlwytho ffeiliau cyfeirio.

Cyfieithiadau: [العربية](../ar-001/), [Cymraeg](../cy-001/), [English](../en-001/), [हिन्दी](../hi-001/), [中文](../zh-001/)

## Pedwar gwasanaeth iechyd y DU

Nid oes un GIG unigol yn y Deyrnas Unedig. Mae iechyd wedi'i ddatganoli, felly mae pob un o bedair gwlad y DU yn rhedeg ei gwasanaeth iechyd cyhoeddus ei hun, gyda'i chyrff, ei rheolau, a'i data ei hun:

- **NHS England** (Lloegr): prif ffocws y crates hyn — allforion ODS, Set Ddata Rhagnodi Lloegr (EPD), dm+d a TRUD.
- **NHS Wales** (*GIG Cymru*, Cymru): cefnogir drwy allforion ODS ar gyfer byrddau iechyd lleol Cymru a'u safleoedd (`wlhb.csv`, `wlhbsite.csv`), allforion practisau meddygon teulu, fferyllfeydd/gweinyddu ac ymddiriedolaethau a rennir rhwng Lloegr a Chymru (`epraccur.csv`, `edispensary.csv`, `etr.csv`, `ets.csv`), echdyniad misol data rhagnodi meddygon teulu NWSSP (`nhs-wpd`), a geiriadur dm+d y DU gyfan.
- **NHS Scotland** (Yr Alban): cefnogir drwy `nhs-ods` 0.3.1+ ar gyfer cofnodion byrddau iechyd (`RO190`) a phractisau meddygon teulu (`RO227`) yn yr Alban o XML ORD (`ord`) neu JSON FHIR R4 (`fhir`) wedi'u cadw, a geiriadur dm+d y DU gyfan.
- **Health and Social Care in Northern Ireland** (HSC / HSCNI, Gogledd Iwerddon): enw gwasanaeth iechyd cyhoeddus Gogledd Iwerddon yw *Health and Social Care in Northern Ireland* yn hytrach na "NHS Northern Ireland". Cynrychiolir y pedwar gwasanaeth yn benodol yn `nhs_core::HealthService` (`nhs::HealthService`), ac mae Gogledd Iwerddon hefyd yn defnyddio geiriadur dm+d y DU gyfan.

Y sefydliadau y tu ôl i ddata NHS England:

- **Yr Adran Iechyd a Gofal Cymdeithasol (DHSC)**: adran y llywodraeth sy'n gyfrifol am y GIG yn Lloegr. Ym mis Mawrth 2025 cyhoeddodd y llywodraeth y byddai NHS England yn cael ei uno â'r DHSC, gyda'r bwriad o gwblhau hynny yn 2027.
- **NHS England**: yn rhedeg y GIG yn Lloegr o ddydd i ddydd, ac yn gosod ei safonau data.
- **NHS England Digital** (NHS Digital gynt): yn cyhoeddi'r Gwasanaeth Data Sefydliadau (ODS) ac yn rhedeg TRUD, y gwasanaeth sy'n dosbarthu terminolegau'r GIG.
- **Awdurdod Gwasanaethau Busnes y GIG (NHSBSA)**: yn talu fferyllfeydd am y presgripsiynau y maent yn eu gweinyddu, yn cynnal y Geiriadur Meddyginiaethau a Dyfeisiau (dm+d), ac yn cyhoeddi data rhagnodi fel Set Ddata Rhagnodi Lloegr.

Y sefydliadau sy'n darparu gofal:

- **Practisau meddygon teulu**: ymarfer cyffredinol, y man cyswllt cyntaf i'r rhan fwyaf o gleifion. Mae practisau'n ymuno â'i gilydd mewn rhwydweithiau gofal sylfaenol (PCNs).
- **Ymddiriedolaethau'r GIG**: yn rhedeg ysbytai, gwasanaethau iechyd meddwl, gwasanaethau cymunedol, a gwasanaethau ambiwlans.
- **Byrddau gofal integredig (ICBs)**: yn cynllunio gwasanaethau iechyd ar gyfer poblogaeth eu hardal, ac yn talu amdanynt.

Sut mae presgripsiwn yn troi'n ddata: mae meddyg teulu neu ragnodwr arall yn ysgrifennu presgripsiwn, mae fferyllfa gymunedol yn ei weinyddu, ac mae NHSBSA yn talu'r fferyllfa. Yna mae NHSBSA yn cyhoeddi'r eitemau a weinyddwyd bob mis, fesul practis a chynnyrch, fel Set Ddata Rhagnodi Lloegr. Mae pob rhes yn enwi'r practis yn ôl ei god ODS a'r cynnyrch yn ôl ei god dm+d, a dyna sut mae'r crates isod yn cyd-fynd â'i gilydd.

## Crates

Haen denau yw'r crate `nhs` sy'n ail-allforio'r cratiau eraill, pob un y tu ôl i nodwedd (feature): `ods` (ymlaen yn ddiofyn), `dmd`, `epd`, `wpd`, `trud`, `pgp`, `fake`, `cli`, neu `full` ar gyfer pob un. Mae `nhs-core` yn cynnwys y mathau y maent yn eu rhannu, megis codau ODS, rhifau GIG a `HealthService` (pedwar gwasanaeth iechyd cyhoeddus y DU), ac mae bob amser wedi'i gynnwys.

### [nhs-ods](topics/nhs-gwasanaeth-data-sefydliadau/): pa sefydliad yw hwn?

Mae gan bob sefydliad yn y GIG **god ODS**: er enghraifft, mae gan bractis meddyg teulu god fel `A81001`, ac mae gan ymddiriedolaeth GIG god fel `RJ1`. Mae setiau data eraill y GIG yn enwi sefydliadau drwy'r codau hyn yn unig, felly i droi cod yn enw, math, a statws agored neu ar gau, mae angen ODS arnoch.

Mae `nhs-ods` yn llwytho allforion CSV ODS (`epraccur.csv` ar gyfer practisau meddygon teulu, `etr.csv` ar gyfer ymddiriedolaethau'r GIG, `eccg.csv` ar gyfer lleoliadau Sub-ICB, `eauth.csv` ar gyfer rhanbarthau NHS England, `epcn.csv` ar gyfer rhwydweithiau gofal sylfaenol a `wlhb.csv` ar gyfer byrddau iechyd lleol Cymru) i `Directory`, yna mae `lookup` yn dweud wrthych a yw cod yn agored, ar gau, neu'n anhysbys (mae `lookup_on` yn gwirio ar ddyddiad penodol, ac mae `by_kind`, `by_health_service` a `open_on` yn hidlo'r cyfeiriadur). Mae'n gweithio all-lein. Lawrlwythwch yr allforion o NHS England Digital.

Mae `nhs-ods` 0.3.1 neu ddiweddarach hefyd yn darllen safleoedd ymddiriedolaethau’r GIG (`ets.csv`) a safleoedd byrddau iechyd lleol Cymru (`wlhbsite.csv`). Yn `nhs-ods`, mae’r nodwedd ddewisol `ord` yn darllen XML ORD wedi’i gadw ac mae’r nodwedd ddewisol `fhir` yn darllen JSON FHIR R4 wedi’i gadw (gan gynnwys hanes rolau CodeSystem) ar gyfer byrddau iechyd a phractisau meddygon teulu yn yr Alban a byrddau gofal integredig (ICB). Mae angen `nhs-cli` 0.2.5 neu ddiweddarach i gynhyrchu safleoedd a chwilio amdanynt.

### [nhs-dmd](topics/nhs-geiriadur-meddyginiaethau-a-dyfeisiau/): pa feddyginiaeth yw hon?

**Geiriadur Meddyginiaethau a Dyfeisiau (dm+d)** yw rhestr safonol y GIG o feddyginiaethau a dyfeisiau meddygol, gyda chod ar gyfer pob un. Mae'n cwmpasu'r DU gyfan, ac mae NHSBSA yn ei gynnal gyda NHS England. Mae'n disgrifio pob cynnyrch ar bum lefel, o'r sylwedd (er enghraifft, "paracetamol") i frand penodol mewn pecyn penodol, ac mae pob cod yn ddynodwr SNOMED CT.

Mae `nhs-dmd` yn dosrannu rhyddhad wythnosol dm+d (y ffeiliau XML wedi'u dadsipio) yn fathau Rust gyda'r tablau chwilio ar gyfer ei feysydd codedig, ac mae `release.index()` yn adeiladu mynegai ar gyfer codau SNOMED CT (gan gynnwys codau hanesyddol), codau bar GTIN, a chodau BNF atodol. Yr amser disgwyliedig i ddod o hyd i allwedd yw O(1). Yr amser disgwyliedig i brosesu k cofnod GTIN neu BNF cyfatebol yw O(k).

### [nhs-trud](topics/nhs-cleient-trud/): cael y ffeiliau cyfeirio

**TRUD** (Technology Reference Update Distribution) yw'r ffordd y mae NHS England Digital yn dosbarthu terminolegau fel dm+d ac Argraffiad DU SNOMED CT. Mae angen cyfrif TRUD arnoch, tanysgrifiad i bob eitem (gan dderbyn ei thrwydded), ac allwedd API.

Mae `nhs-trud` yn rhestru rhyddhadau eitem, yn lawrlwytho un, yn gwirio ei faint a'i swm gwirio SHA-256 cyn cadw'r ffeil, yn gallu gwirio llofnod PGP y ffeil swm gwirio (drwy'r nodwedd ddewisol `pgp`), a gall ddadsipio'r archif (`download_and_unzip`, drwy'r nodwedd ddiofyn `unzip`). Mae'n gydymaith i `nhs-dmd`: lawrlwythwch a dadsipiwch archif dm+d gyda `nhs-trud`, yna dosrannwch hi gyda `nhs-dmd`.

### [nhs-epd](topics/nhs-set-ddata-rhagnodi-lloegr/): beth a ragnodwyd, ble, ac am ba gost?

Mae **Set Ddata Rhagnodi Lloegr (EPD)** yn rhestru pob eitem bresgripsiwn a ysgrifennwyd ym maes gofal sylfaenol yn Lloegr ac a weinyddwyd yn y gymuned, fesul mis, practis, a chynnyrch: nifer yr eitemau, y swm, a'r gost. Mae NHSBSA yn ei chyhoeddi bob mis o dan y Drwydded Llywodraeth Agored. Mae pob ffeil fisol tua 17 miliwn o resi a 7 GB.

Mae `nhs-epd` yn ffrydio ffeil un rhes ar y tro, felly mae'r defnydd o'r cof yn aros yn wastad, ac mae'n darllen costau fel degolion union. Mae gan bob rhes gefnogaeth Serde a dulliau `YearMonth::first_day` / `last_day` i gael ffiniau `Date`, ac mae'n rhoi cod ODS y practis (`nhs-ods`) ac, o fis Gorffennaf 2025, god dm+d y cynnyrch (`nhs-dmd`). Ar gyfer NHS Wales, mae `nhs-wpd` (nodwedd `wpd`) yn ffrydio Echdyniad Misol Data Rhagnodi Meddygon Teulu NWSSP (`GPDataFile`, `ChemSubstance` ac `Address`) gyda degolion union a chymorth codau ODS.

### [nhs-cli](topics/nhs-llinell-orchymyn/) a [nhs-fake](topics/nhs-data-ffug/): data ar gyfer profi

Ni ddylai profion ac arddangosiadau fod angen data go iawn y GIG. Mae `nhs-fake` yn creu allforion ODS, rhyddhadau dm+d, rhesi rhagnodi a rhifau GIG ffug, ac mae’r un hedyn yn rhoi’r un data bob tro. Mae `nhs-cli` yn ei gynnig fel y gorchymyn `nhs fake`. Mae ei orchymyn `nhs ods` yn chwilio am godau ODS yn yr allforion CSV:

```sh
brew install nhs-rust/tap/nhs   # Homebrew (macOS, Linux)
sudo apt install nhs            # apt (Debian, Ubuntu)
winget install nhs              # winget (Windows), once Microsoft approves the package
choco install nhs               # Chocolatey (Windows), once published to the Chocolatey Community Repository
scoop install nhs-rust/nhs      # Scoop (Windows), once the nhs-rust/scoop-bucket repository is published
cargo install nhs-cli           # Cargo
podman run --rm ghcr.io/nhs-rust/nhs fake nhs-england-gp-practices -n 10   # Podman (or docker)
nhs fake nhs-england-gp-practices -n 100 -o epraccur.csv
nhs ods ZZ0001
```

Ar Debian ac Ubuntu, ychwanegwch yr ystorfa `apt` wedi'i llofnodi yn `https://nhs-rust.github.io/apt` yn gyntaf (mae'r gorchmynion gosod ar y [dudalen nhs-cli](topics/nhs-llinell-orchymyn/)).

Mae delwedd GHCR yn breifat. Mewngofnodwch gyda chaniatâd i ddarllen y pecyn. O gopi o'r ystorfa gallwch redeg `bin/container build` a defnyddio `nhs:latest` yn lleol.

## Data

Cod yn unig sydd yn y crates hyn. Lawrlwythwch y data gan ei gyhoeddwyr:

- Allforion ODS: NHS England Digital, o dan y Drwydded Llywodraeth Agored v3.0
- dm+d: NHS TRUD, o dan ei thrwydded
- EPD: Porth Data Agored NHSBSA, o dan y Drwydded Llywodraeth Agored v3.0

## Nodiadau

- [Nodiadau ymchwil dm+d](topics/nodiadau-ymchwil-dmd/): beth yw dm+d, sut y caiff ei ddosbarthu, a strwythur ei ffeiliau XML.

## Trwydded

MIT OR Apache-2.0 OR GPL-2.0 OR GPL-3.0 OR BSD-3-Clause
