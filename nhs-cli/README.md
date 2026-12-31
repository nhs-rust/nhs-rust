# nhs-cli

The `nhs` command: NHS data from the command line.

## Install

### macOS and Linux

With [Homebrew](https://brew.sh):

```sh
brew install nhs-rust/tap/nhs
```

To update it later, run `brew update` and then `brew upgrade nhs`.

Starting with `nhs-cli` 0.2.6, you can also use the `cargo-dist` shell installer:

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/nhs-rust/nhs-rust/releases/latest/download/nhs-cli-installer.sh | sh
```

### Windows

With [winget](https://learn.microsoft.com/windows/package-manager/winget/), which comes with Windows 11 and current versions of Windows 10:

```sh
winget install nhs
```

Then open a new terminal, so that it finds the `nhs` command. To update it later, run `winget upgrade nhs`. If winget finds more than one package, use the full name, `nhs-rust.nhs`.

With [Chocolatey](https://chocolatey.org/):

```powershell
choco install nhs
```

To update it later, run `choco upgrade nhs`.

With [Scoop](https://scoop.sh/):

```powershell
scoop bucket add nhs-rust https://github.com/nhs-rust/scoop-bucket
scoop install nhs-rust/nhs
```

To update it later, run `scoop update nhs`.

The winget package is [waiting for Microsoft's approval](https://github.com/microsoft/winget-pkgs/pull/515209), and the Scoop bucket (`nhs-rust/scoop-bucket`) awaits initial publishing. Chocolatey moderates each release, so it can lag: on 31 December 2026 it offered 0.2.6, which has the older, shorter `nhs fake` kind names, and 0.3.0 was still in moderation. For the latest release, download the ZIP file for your computer from the [latest release](https://github.com/nhs-rust/nhs-rust/releases/latest) (`x86_64` for most, `aarch64` for Arm), and run the `nhs.exe` inside it. Starting with `nhs-cli` 0.2.6, you can also use the `cargo-dist` PowerShell installer:

```powershell
powershell -ExecutionPolicy ByPass -c "irm https://github.com/nhs-rust/nhs-rust/releases/latest/download/nhs-cli-installer.ps1 | iex"
```

### With Cargo

```sh
cargo install nhs-cli
```

### With Podman or Docker

The GitHub Container Registry package is private. These commands require an account with package read access and a login via `podman login ghcr.io`. For a local build without package access, see below.

```sh
podman run --rm ghcr.io/nhs-rust/nhs fake nhs-england-gp-practices -n 10
podman run --rm --userns=keep-id -v "$PWD:/data" ghcr.io/nhs-rust/nhs ods ZZ0001
```

Replace `podman` with `docker` (omitting `--userns=keep-id`) if you use Docker. To build and smoke-test the image locally from a checkout:

```sh
bin/container build            # tags nhs:<version> and nhs:latest
bin/container test
podman run --rm nhs:latest fake nhs-england-gp-practices -n 10
```

### Debian and Ubuntu

Add the signed `apt` repository (for `amd64` and `arm64`, signed with OpenPGP key `82BF111F447042D14B08AF68D2724C1A0E3153FD`) and install `nhs`:

```sh
sudo install -d -m 0755 /etc/apt/keyrings
curl -fsSL https://nhs-rust.github.io/apt/nhs.asc | sudo tee /etc/apt/keyrings/nhs.asc >/dev/null
echo "deb [arch=$(dpkg --print-architecture) signed-by=/etc/apt/keyrings/nhs.asc] https://nhs-rust.github.io/apt stable main" | sudo tee /etc/apt/sources.list.d/nhs.list >/dev/null
sudo apt update
sudo apt install nhs
```

To update it later, run `sudo apt update` and then `sudo apt upgrade nhs`. To build a `.deb` package locally from a checkout instead, run `bin/build-deb amd64` (or `arm64`) with Podman or Docker.

## Use as a library

`nhs_cli::run()` runs the command with the current process's arguments. The `nhs` crate exposes it as `nhs::cli`, with the `cli` feature.

## nhs fake

Generate fake data with [nhs-fake](../nhs-fake/), for tests and demos.

```sh
nhs fake                                                             # 10 fake NHS England GP practices as epraccur.csv
nhs fake nhs-england-trusts -n 5                                     # 5 fake NHS trusts
nhs fake nhs-wales-local-health-boards -n 5                          # 5 fake NHS Wales local health boards
nhs fake nhs-england-prescribing-dataset -n 1000 -o epd.csv          # 1,000 prescribing rows
nhs fake nhs-numbers -n 20 --seed 7                                  # 20 fake NHS numbers, the same ones every time
nhs fake nhs-uk-dictionary-of-medicines-and-devices -n 50 -o fake-dmd # a dm+d release requires at least one medicine
nhs fake all -n 100 -o fake-data                                     # every kind, into a directory
```

From version 0.2.1, `nhs fake all` includes at least six medicines and enough ODS records for `--practices`. The command checks the prescribing month before writing. With `--force`, it replaces each regular file only after writing its replacement successfully, and the file keeps its permissions. `--count` does not apply to the three fixed code lists (chemical substances, administrative categories, and ethnic groups), which are written whole.

Kinds (long descriptive kebab-case):

- `nhs-england-gp-practices` (default; `epraccur.csv` layout)
- `nhs-england-and-wales-dispensaries` (`edispensary.csv` layout)
- `nhs-england-trusts` (`etr.csv` layout)
- `nhs-england-trust-sites` (`ets.csv` layout)
- `nhs-england-sub-icb-locations` (`eccg.csv` layout)
- `nhs-england-regions` (`eauth.csv` layout)
- `nhs-england-primary-care-networks` (`epcn.csv` layout)
- `nhs-england-primary-care-network-memberships` (`epcncorepartnerdetails.csv` layout)
- `nhs-wales-local-health-boards` (`wlhb.csv` layout)
- `nhs-wales-local-health-board-sites` (`wlhbsite.csv` layout)
- `nhs-england-prescribing-dataset` (`epd.csv` layout)
- `nhs-wales-prescribing-dataset` (NWSSP `GPData` CSV layout)
- `nhs-wales-prescribing-chemical-substances` (NWSSP `ChemSubstance` CSV layout)
- `nhs-wales-prescribing-addresses` (NWSSP `Address` CSV layout)
- `nhs-wales-data-dictionary-organisations` (NHS Wales Data Dictionary organisation reference code list CSV)
- `nhs-wales-data-dictionary-specialties` (NHS Wales Data Dictionary Main Specialty / Treatment Function reference code list CSV)
- `nhs-wales-data-dictionary-administrative-categories` (NHS Wales Data Dictionary Administrative Category reference code list CSV)
- `nhs-wales-data-dictionary-ethnic-groups` (NHS Wales Data Dictionary 2-character Ethnic Group reference code list CSV)
- `nhs-wales-data-dictionary-health-geographies` (NHS Wales Data Dictionary Primary Care Cluster / health geography reference code list CSV)
- `nhs-uk-dictionary-of-medicines-and-devices` (dm+d XML release directory)
- `nhs-numbers` (one NHS number per line)
- `all` (every kind above, into a directory; dm+d files go in `dmd` inside it)

`nhs-uk-dictionary-of-medicines-and-devices` and `all` write several files, so they need `--output DIR`. Existing files are not overwritten without `--force`. Run `nhs fake --help` for every option.

Each run gives different data. The command prints the seed that it picked to standard error, so the data on standard output stays clean:

```text
random seed; to repeat it: --seed 2207475143
```

To repeat that run exactly, use the same options and add that `--seed`. In tests, always give a seed. Before nhs-cli 0.2.0, a run without `--seed` always used seed 1.

## nhs ods

Look ODS codes up in the published CSV exports, with [nhs-ods](../nhs-ods/). This needs nhs-cli 0.1.1 or later.

Starting with `nhs-cli` 0.2.5, `nhs ods` reads `ets.csv` (NHS trust sites) and `wlhbsite.csv` (Welsh local health board sites). Generate them with `nhs fake nhs-england-trust-sites`, `nhs fake nhs-wales-local-health-board-sites`, or `nhs fake all`.

Download any of `epraccur.csv`, `edispensary.csv`, `etr.csv`, `wlhb.csv`, `ets.csv`, `wlhbsite.csv`, `eccg.csv`, `eauth.csv` and `epcn.csv` (0.2.0 or later) into a directory, keeping those names ([where to get them](../nhs-ods/README.md#supported-csv-exports)). To try the command without them, make fake ones with `nhs fake all -o fake-data --seed 1`, which the examples below use.

```sh
nhs ods --dir fake-data ZZ0001 ZT001         # open today?
nhs ods --dir fake-data ZH001 ZB001          # trust site and Welsh board site (0.2.5)
nhs ods --dir fake-data --on 2019-04-01 ZZ0008   # open on that date?
```

Each code gets a line, with tabs between the columns: code, state, open date, close date, kind, and name.

```text
ZZ0008	closed	2011-04-01	2019-03-31	GP practice	EXAMPLE ASHFIELD SURGERY 8
```

The state is `open`, `closed` or `unknown`. `closed` includes organisations that are dormant, proposed, or not open yet. The exit status is 1 if any code is unknown. Without `--dir`, the command reads the current directory; without `--on`, it uses today's date in UTC.

## License

MIT OR Apache-2.0 OR GPL-2.0 OR GPL-3.0 OR BSD-3-Clause
