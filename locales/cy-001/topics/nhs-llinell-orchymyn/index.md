# nhs-cli

Y gorchymyn `nhs`: chwiliwch am sefydliadau'r GIG yn ôl cod ODS, a chreu data GIG ffug, o'r llinell orchymyn.

Ar gael hefyd fel `nhs::cli`, gyda nodwedd `cli` y crate `nhs`.

- Crate: https://crates.io/crates/nhs-cli
- Dogfennaeth: https://docs.rs/nhs-cli

## Gosod

```sh
brew install nhs-rust/tap/nhs   # Homebrew (macOS, Linux)
sudo apt install nhs            # apt (Debian, Ubuntu)
cargo install nhs-cli           # Cargo
podman run --rm ghcr.io/nhs-rust/nhs --help    # Podman (or docker)
```

Ar Debian ac Ubuntu (`amd64` ac `arm64`), ychwanegwch yr ystorfa `apt` wedi'i llofnodi (allwedd OpenPGP `82BF111F447042D14B08AF68D2724C1A0E3153FD`) a gosodwch `nhs`:

```sh
sudo install -d -m 0755 /etc/apt/keyrings
curl -fsSL https://nhs-rust.github.io/apt/nhs.asc | sudo tee /etc/apt/keyrings/nhs.asc >/dev/null
echo "deb [arch=$(dpkg --print-architecture) signed-by=/etc/apt/keyrings/nhs.asc] https://nhs-rust.github.io/apt stable main" | sudo tee /etc/apt/sources.list.d/nhs.list >/dev/null
sudo apt update
sudo apt install nhs
```

I'w ddiweddaru wedyn, rhedwch `sudo apt update` ac yna `sudo apt upgrade nhs`.

Gan ddechrau gyda `nhs-cli` 0.2.6, mae gosodwyr shell (`nhs-cli-installer.sh`) a PowerShell (`nhs-cli-installer.ps1`) wedi'u hadeiladu â `cargo-dist` hefyd ynghlwm wrth bob rhyddhad GitHub.

Mae delwedd GHCR yn breifat. Mewngofnodwch gyda chaniatâd i ddarllen y pecyn. O gopi o'r ystorfa gallwch redeg `bin/container build` a defnyddio `nhs:latest` yn lleol.

Ar Windows, lawrlwythwch y ffeil ZIP ar gyfer eich cyfrifiadur o'r [rhyddhad diweddaraf](https://github.com/nhs-rust/nhs-rust/releases/latest) (`x86_64` i'r rhan fwyaf, `aarch64` ar gyfer Arm), a rhedwch y ffeil `nhs.exe` sydd ynddi. Mae'r pecyn winget yn aros am gymeradwyaeth Microsoft, ac mae bwced Scoop (`nhs-rust/scoop-bucket`) yn aros i gael ei chyhoeddi gyntaf. Ar ôl hynny, bydd `winget install nhs`, neu `scoop install nhs-rust/nhs` (ar ôl `scoop bucket add nhs-rust https://github.com/nhs-rust/scoop-bucket`) yn ei osod. Mae `choco install nhs` yn gweithio eisoes, ond mae Chocolatey yn cymedroli pob rhyddhad: ar 31 Rhagfyr 2026 roedd yn cynnig 0.2.6, sydd â'r enwau mathau `nhs fake` hŷn a byrrach.

## Chwilio am godau ODS: `nhs ods`

O fersiwn 0.2.5 o `nhs-cli` ymlaen, mae `nhs ods` yn darllen `ets.csv` (safleoedd ymddiriedolaethau’r GIG) a `wlhbsite.csv` (safleoedd byrddau iechyd lleol Cymru). Defnyddiwch `nhs fake nhs-england-trust-sites`, `nhs fake nhs-wales-local-health-board-sites` neu `nhs fake all` i’w cynhyrchu.

Rhowch unrhyw rai o'r allforion ODS `epraccur.csv`, `edispensary.csv`, `etr.csv`, `wlhb.csv`, `ets.csv`, `wlhbsite.csv`, `eccg.csv`, `eauth.csv` ac `epcn.csv` mewn cyfeiriadur, gan gadw'r enwau hynny. Yna rhowch un cod neu fwy i'r gorchymyn. Mae'n eu gwirio ar gyfer heddiw, neu ar gyfer y dyddiad a roddir gyda `--on`:

```sh
nhs ods --dir ods A81001 RJ1
nhs ods --dir ods --on 2020-03-31 A81001
```

Mae pob cod yn cael un llinell, gyda thabiau rhwng y colofnau: cod, statws, dyddiad agor, dyddiad cau, math ac enw.

```text
ZZ0008	closed	2011-04-01	2019-03-31	GP practice	EXAMPLE ASHFIELD SURGERY 8
```

Y statws yw `open` (agored), `closed` (ar gau) neu `unknown` (anhysbys). Mae `closed` yn cynnwys sefydliadau sy'n segur, yn arfaethedig neu heb agor eto. Y statws gadael yw 1 os oes unrhyw god yn anhysbys.

## Creu data ffug: `nhs fake`

Daw'r data o [nhs-fake](../nhs-data-ffug/). Mae'r mathau'n defnyddio enwau disgrifiadol hir mewn kebab-case: `nhs-england-gp-practices` (y rhagosodiad), `nhs-england-and-wales-dispensaries`, `nhs-england-trusts`, `nhs-wales-local-health-boards`, `nhs-england-trust-sites`, `nhs-wales-local-health-board-sites`, `nhs-england-sub-icb-locations`, `nhs-england-regions`, `nhs-england-primary-care-networks`, `nhs-england-primary-care-network-memberships`, `nhs-england-prescribing-dataset`, `nhs-wales-prescribing-dataset`, `nhs-wales-prescribing-chemical-substances`, `nhs-wales-prescribing-addresses`, `nhs-wales-data-dictionary-organisations`, `nhs-wales-data-dictionary-specialties`, `nhs-wales-data-dictionary-administrative-categories`, `nhs-wales-data-dictionary-ethnic-groups`, `nhs-wales-data-dictionary-health-geographies`, `nhs-uk-dictionary-of-medicines-and-devices`, `nhs-numbers` ac `all`:

```sh
nhs fake nhs-england-gp-practices -n 100 -o epraccur.csv
nhs fake nhs-wales-local-health-boards -n 10 -o wlhb.csv
nhs fake nhs-england-prescribing-dataset -n 1000 -o epd.csv
nhs fake nhs-uk-dictionary-of-medicines-and-devices -n 50 -o fake-dmd
nhs fake nhs-numbers -n 20 --seed 7
nhs fake all -n 100 -o fake-data
nhs ods --dir fake-data ZH001 ZB001
```

Mae angen o leiaf un feddyginiaeth ar `nhs fake nhs-uk-dictionary-of-medicines-and-devices`.

O fersiwn 0.2.1 ymlaen, mae `nhs fake all` yn cynnwys o leiaf chwe meddyginiaeth a digon o gofnodion ODS ar gyfer `--practices`. Mae’r gorchymyn yn gwirio’r mis rhagnodi cyn ysgrifennu. Gyda `--force`, dim ond ar ôl ysgrifennu’r ffeil newydd yn llwyddiannus y bydd yn disodli pob ffeil reolaidd. Mae'r ffeil a ddisodlir yn cadw ei chaniatadau. Nid yw `--count` yn berthnasol i'r tair rhestr godau sefydlog (sylweddau cemegol, categorïau gweinyddol, a grwpiau ethnig), sy'n cael eu hysgrifennu'n gyfan.

Mae pob rhediad yn rhoi data gwahanol. Mae'r gorchymyn yn argraffu'r hedyn a ddewisodd i'r gwall safonol (stderr); i ailadrodd y rhediad hwnnw'n union, defnyddiwch yr un opsiynau ac ychwanegwch `--seed` gyda'r rhif hwnnw. Mae `nhs-uk-dictionary-of-medicines-and-devices` ac `all` yn ysgrifennu sawl ffeil, felly mae angen cyfeiriadur arnynt. Ni chaiff ffeiliau sy'n bodoli eisoes eu disodli heb `--force`.

Cyfieithiadau: [العربية](../../../ar-001/topics/nhs-سطر-الأوامر/), [Cymraeg](../../../cy-001/topics/nhs-llinell-orchymyn/), [English](../../../en-001/topics/nhs-cli/), [हिन्दी](../../../hi-001/topics/nhs-कमांड-लाइन/), [中文](../../../zh-001/topics/nhs-命令行工具/)
