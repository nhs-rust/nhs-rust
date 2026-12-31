# nhs-cli

`nhs` 命令：在命令行中按 ODS 代码查询 NHS 机构，并生成虚构的 NHS 数据。

也可以通过 `nhs` crate 的 `cli` feature，以 `nhs::cli` 使用。

- Crate: https://crates.io/crates/nhs-cli
- 文档: https://docs.rs/nhs-cli

## 安装

```sh
brew install nhs-rust/tap/nhs   # Homebrew (macOS, Linux)
sudo apt install nhs            # apt (Debian, Ubuntu)
cargo install nhs-cli           # Cargo
podman run --rm ghcr.io/nhs-rust/nhs --help    # Podman (or docker)
```

在 Debian 和 Ubuntu（`amd64` 和 `arm64`）上，添加已签名的 `apt` 仓库（OpenPGP 密钥 `82BF111F447042D14B08AF68D2724C1A0E3153FD`）并安装 `nhs`：

```sh
sudo install -d -m 0755 /etc/apt/keyrings
curl -fsSL https://nhs-rust.github.io/apt/nhs.asc | sudo tee /etc/apt/keyrings/nhs.asc >/dev/null
echo "deb [arch=$(dpkg --print-architecture) signed-by=/etc/apt/keyrings/nhs.asc] https://nhs-rust.github.io/apt stable main" | sudo tee /etc/apt/sources.list.d/nhs.list >/dev/null
sudo apt update
sudo apt install nhs
```

之后可通过 `sudo apt update` 和 `sudo apt upgrade nhs` 更新。

自 `nhs-cli` 0.2.6 起，每个 GitHub 发布都会附带 `cargo-dist` 的 shell（`nhs-cli-installer.sh`）和 PowerShell（`nhs-cli-installer.ps1`）安装脚本。

GHCR 镜像为私有镜像，需使用有包读取权限的账号登录。也可以在本地仓库中运行 `bin/container build`，然后使用本地镜像 `nhs:latest`。

在 Windows 上，请从[最新版本](https://github.com/nhs-rust/nhs-rust/releases/latest)下载适合你电脑的 ZIP 文件（大多数电脑选 `x86_64`，Arm 选 `aarch64`），然后运行其中的 `nhs.exe`。winget 软件包正在等待 Microsoft 批准，Scoop 软件源（`nhs-rust/scoop-bucket`）也正等待首次发布。发布和批准后即可用 `winget install nhs` 或 `scoop install nhs-rust/nhs`（先运行 `scoop bucket add nhs-rust https://github.com/nhs-rust/scoop-bucket`）安装。`choco install nhs` 现在即可使用，但 Chocolatey 会审核每个版本：2026 年 12 月 31 日它提供的是 0.2.6，该版本使用旧的、较短的 `nhs fake` 类型名称。

## 查询 ODS 代码：`nhs ods`

从 `nhs-cli` 0.2.5 开始，`nhs ods` 可读取 `ets.csv`（NHS 信托下属站点）和 `wlhbsite.csv`（威尔士地方卫生委员会下属站点）。使用 `nhs fake nhs-england-trust-sites`、`nhs fake nhs-wales-local-health-board-sites` 或 `nhs fake all` 生成文件。

把 ODS 导出文件 `epraccur.csv`、`edispensary.csv`、`etr.csv`、`wlhb.csv`、`ets.csv`、`wlhbsite.csv`、`eccg.csv`、`eauth.csv`、`epcn.csv` 中的任意几个放入同一目录，并保留原文件名，然后向命令提供一个或多个代码。命令默认按今天的日期查询，也可以用 `--on` 指定日期：

```sh
nhs ods --dir ods A81001 RJ1
nhs ods --dir ods --on 2020-03-31 A81001
```

每个代码输出一行，各列以制表符分隔：代码、状态、开业日期、关闭日期、类型和名称。

```text
ZZ0008	closed	2011-04-01	2019-03-31	GP practice	EXAMPLE ASHFIELD SURGERY 8
```

状态为 `open`（开业）、`closed`（已关闭）或 `unknown`（未知）。`closed` 也包括休眠、拟议或尚未开业的机构。只要有一个代码未知，退出状态就是 1。

## 生成虚构数据：`nhs fake`

数据由 [nhs-fake](../nhs-虚构数据/) 生成。可选类型采用描述性的长短横线命名（kebab-case）：`nhs-england-gp-practices`（默认）、`nhs-england-and-wales-dispensaries`、`nhs-england-trusts`、`nhs-wales-local-health-boards`、`nhs-england-trust-sites`、`nhs-wales-local-health-board-sites`、`nhs-england-sub-icb-locations`、`nhs-england-regions`、`nhs-england-primary-care-networks`、`nhs-england-primary-care-network-memberships`、`nhs-england-prescribing-dataset`、`nhs-wales-prescribing-dataset`、`nhs-wales-prescribing-chemical-substances`、`nhs-wales-prescribing-addresses`、`nhs-wales-data-dictionary-organisations`、`nhs-wales-data-dictionary-specialties`、`nhs-wales-data-dictionary-administrative-categories`、`nhs-wales-data-dictionary-ethnic-groups`、`nhs-wales-data-dictionary-health-geographies`、`nhs-uk-dictionary-of-medicines-and-devices`、`nhs-numbers` 和 `all`：

```sh
nhs fake nhs-england-gp-practices -n 100 -o epraccur.csv
nhs fake nhs-wales-local-health-boards -n 10 -o wlhb.csv
nhs fake nhs-england-prescribing-dataset -n 1000 -o epd.csv
nhs fake nhs-uk-dictionary-of-medicines-and-devices -n 50 -o fake-dmd
nhs fake nhs-numbers -n 20 --seed 7
nhs fake all -n 100 -o fake-data
nhs ods --dir fake-data ZH001 ZB001
```

`nhs fake nhs-uk-dictionary-of-medicines-and-devices` 要求药品数量至少为 1。

从 0.2.1 版起，`nhs fake all` 会生成至少六种药品和足够覆盖 `--practices` 指定诊所数量的 ODS 记录。命令会在写入前检查处方月份。使用 `--force` 时，只有在新文件写入成功后，才会逐个替换原有的普通文件。被替换的文件保留原有权限。`--count` 不适用于三个固定的代码表（化学物质、行政类别和族裔群体），它们总是完整写出。

每次运行生成不同的数据。命令会把所选的种子输出到标准错误；要完全重现某次运行，请使用相同的选项，并加上 `--seed` 和该数字。`nhs-uk-dictionary-of-medicines-and-devices` 和 `all` 会写入多个文件，因此需要指定目录。不加 `--force` 时不会覆盖已有文件。

翻译： [العربية](../../../ar-001/topics/nhs-سطر-الأوامر/), [Cymraeg](../../../cy-001/topics/nhs-llinell-orchymyn/), [English](../../../en-001/topics/nhs-cli/), [हिन्दी](../../../hi-001/topics/nhs-कमांड-लाइन/), [中文](../../../zh-001/topics/nhs-命令行工具/)
