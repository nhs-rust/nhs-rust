# nhs-cli

The `nhs` command: look up NHS organizations by ODS code, and generate fake NHS data, from the command line.

Also available as `nhs::cli`, with the `cli` feature of the `nhs` crate.

- Crate: https://crates.io/crates/nhs-cli
- Documentation: https://docs.rs/nhs-cli

## Install

```sh
brew install nhs-rust/tap/nhs   # Homebrew (macOS, Linux)
sudo apt install nhs            # apt (Debian, Ubuntu)
cargo install nhs-cli           # Cargo
podman run --rm ghcr.io/nhs-rust/nhs --help    # Podman (or docker)
```

On Debian and Ubuntu (`amd64` and `arm64`), add the signed `apt` repository (OpenPGP key `82BF111F447042D14B08AF68D2724C1A0E3153FD`) and install `nhs`:

```sh
sudo install -d -m 0755 /etc/apt/keyrings
curl -fsSL https://nhs-rust.github.io/apt/nhs.asc | sudo tee /etc/apt/keyrings/nhs.asc >/dev/null
echo "deb [arch=$(dpkg --print-architecture) signed-by=/etc/apt/keyrings/nhs.asc] https://nhs-rust.github.io/apt stable main" | sudo tee /etc/apt/sources.list.d/nhs.list >/dev/null
sudo apt update
sudo apt install nhs
```

To update it later, run `sudo apt update` and then `sudo apt upgrade nhs`.

Starting with `nhs-cli` 0.2.6, `cargo-dist` shell (`nhs-cli-installer.sh`) and PowerShell (`nhs-cli-installer.ps1`) installers are attached to each GitHub release.

The GHCR image is private and requires a login with package read access. From a checkout you can run `bin/container build` and use `nhs:latest` locally.

On Windows, download the ZIP file for your computer from the [latest release](https://github.com/nhs-rust/nhs-rust/releases/latest) (`x86_64` for most, `aarch64` for Arm), and run the `nhs.exe` inside it. The winget package is waiting for Microsoft's approval, and the Scoop bucket (`nhs-rust/scoop-bucket`) awaits initial publishing. After that, `winget install nhs` or `scoop install nhs-rust/nhs` (after `scoop bucket add nhs-rust https://github.com/nhs-rust/scoop-bucket`) will install it. `choco install nhs` works now, but Chocolatey moderates each release: on 31 December 2026 it offered 0.2.6, which has the older, shorter `nhs fake` kind names.

## Look up ODS codes: `nhs ods`

Starting with `nhs-cli` 0.2.5, `nhs ods` reads `ets.csv` (NHS trust sites) and `wlhbsite.csv` (Welsh local health board sites). Generate them with `nhs fake nhs-england-trust-sites`, `nhs fake nhs-wales-local-health-board-sites`, or `nhs fake all`.

Put any of the ODS exports `epraccur.csv`, `edispensary.csv`, `etr.csv`, `wlhb.csv`, `ets.csv`, `wlhbsite.csv`, `eccg.csv`, `eauth.csv`, and `epcn.csv` in a directory, keeping those names. Then give the command one or more codes. It checks them as of today, or of the date given with `--on`:

```sh
nhs ods --dir ods A81001 RJ1
nhs ods --dir ods --on 2020-03-31 A81001
```

Each code gets one line, with tabs between the columns: code, state, open date, close date, kind, and name.

```text
ZZ0008	closed	2011-04-01	2019-03-31	GP practice	EXAMPLE ASHFIELD SURGERY 8
```

The state is `open`, `closed`, or `unknown`. `closed` includes organizations that are dormant, proposed, or not open yet. The exit status is 1 if any code is unknown.

## Generate fake data: `nhs fake`

The data comes from [nhs-fake](../nhs-fake/). The kinds use long descriptive kebab-case names: `nhs-england-gp-practices` (the default), `nhs-england-and-wales-dispensaries`, `nhs-england-trusts`, `nhs-wales-local-health-boards`, `nhs-england-trust-sites`, `nhs-wales-local-health-board-sites`, `nhs-england-sub-icb-locations`, `nhs-england-regions`, `nhs-england-primary-care-networks`, `nhs-england-primary-care-network-memberships`, `nhs-england-prescribing-dataset`, `nhs-wales-prescribing-dataset`, `nhs-wales-prescribing-chemical-substances`, `nhs-wales-prescribing-addresses`, `nhs-wales-data-dictionary-organisations`, `nhs-wales-data-dictionary-specialties`, `nhs-wales-data-dictionary-administrative-categories`, `nhs-wales-data-dictionary-ethnic-groups`, `nhs-wales-data-dictionary-health-geographies`, `nhs-uk-dictionary-of-medicines-and-devices`, `nhs-numbers`, and `all`:

```sh
nhs fake nhs-england-gp-practices -n 100 -o epraccur.csv
nhs fake nhs-wales-local-health-boards -n 10 -o wlhb.csv
nhs fake nhs-england-prescribing-dataset -n 1000 -o epd.csv
nhs fake nhs-uk-dictionary-of-medicines-and-devices -n 50 -o fake-dmd
nhs fake nhs-numbers -n 20 --seed 7
nhs fake all -n 100 -o fake-data
nhs ods --dir fake-data ZH001 ZB001
```

`nhs fake nhs-uk-dictionary-of-medicines-and-devices` requires at least one medicine.

From version 0.2.1, `nhs fake all` includes at least six medicines and enough ODS records for `--practices`. The command checks the prescribing month before writing. With `--force`, it replaces each regular file only after writing its replacement successfully. The replaced file keeps its permissions. `--count` does not apply to the three fixed code lists (chemical substances, administrative categories, and ethnic groups), which are written whole.

Each run gives different data. The command prints the seed that it picked to standard error; to repeat that run exactly, use the same options and add `--seed` with that number. `nhs-uk-dictionary-of-medicines-and-devices` and `all` write several files, so they need a directory. Existing files are not overwritten without `--force`.

Translations: [العربية](../../../ar-001/topics/nhs-سطر-الأوامر/), [Cymraeg](../../../cy-001/topics/nhs-llinell-orchymyn/), [English](../../../en-001/topics/nhs-cli/), [हिन्दी](../../../hi-001/topics/nhs-कमांड-लाइन/), [中文](../../../zh-001/topics/nhs-命令行工具/)
