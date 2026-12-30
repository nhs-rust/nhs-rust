# nhs

面向英格兰国家医疗服务体系（NHS）数据的 Rust crate。

你可以用 ODS 代码查询全科诊所，在 dm+d 字典中查找药品，或读取每月的处方数据。TRUD 客户端可用于下载参考文件。

翻译： [العربية](../ar-001/), [Cymraeg](../cy-001/), [English](../en-001/), [हिन्दी](../hi-001/), [中文](../zh-001/)

## 英国的四大医疗卫生服务体系

英国并没有单一的 NHS。医疗卫生事务已下放，因此英国四个组成国各自运营自己的公共医疗服务体系，各有其机构、规则和数据：

- **NHS England**（英格兰）：这些 crate 的主要对象，涵盖 ODS 导出文件、英格兰处方数据集（EPD）、dm+d 和 TRUD。
- **NHS Wales**（威尔士，威尔士语 *GIG Cymru*）：支持威尔士地方卫生委员会及下属站点的 ODS 导出文件（`wlhb.csv`、`wlhbsite.csv`）、英格兰与威尔士共用的全科诊所、药房/配药机构和信托导出文件（`epraccur.csv`、`edispensary.csv`、`etr.csv`、`ets.csv`）、NWSSP 威尔士月度全科处方数据集（`nhs-wpd`），以及全英国通用的 dm+d 字典。
- **NHS Scotland**（苏格兰）：`nhs-ods` 0.3.1 及更高版本支持从已保存的 ORD XML（`ord`）或 FHIR R4 JSON（`fhir`）读取苏格兰卫生委员会（`RO190`）和全科诊所（`RO227`）记录，也支持全英国通用的 dm+d 字典。
- **北爱尔兰卫生与社会保障服务（Health and Social Care in Northern Ireland，简称 HSC / HSCNI）**：北爱尔兰的公共医疗服务体系名称为 *Health and Social Care in Northern Ireland*，而非“NHS Northern Ireland”。`nhs_core::HealthService`（同时重新导出为 `nhs::HealthService`）显式区分这四大体系；北爱尔兰也使用全英国通用的 dm+d 字典。

英格兰 NHS 数据背后的机构：

- **卫生和社会保障部（DHSC）**：负责英格兰 NHS 的政府部门。2025 年 3 月，政府宣布 NHS England 将并入 DHSC，计划于 2027 年完成。
- **NHS England**：负责英格兰 NHS 的日常运营，并制定其数据标准。
- **NHS England Digital**（原 NHS Digital）：发布机构数据服务（ODS），并运营分发 NHS 术语的服务 TRUD。
- **NHS 商业服务管理局（NHSBSA）**：向药房支付其配发处方的费用，维护药品与器械字典（dm+d），并发布英格兰处方数据集等处方数据。

提供医疗服务的机构：

- **全科诊所**：全科医疗，是大多数患者的首个接触点。诊所组成初级保健网络（PCN）。
- **NHS 信托**：运营医院、精神卫生服务、社区服务和救护车服务。
- **综合护理委员会（ICB）**：为本地区人口规划医疗服务并为其付费。

处方如何成为数据：全科医生或其他处方者开具处方，社区药房配药，NHSBSA 向药房付款。随后，NHSBSA 按诊所和药品发布每个月已配发的项目，即英格兰处方数据集。每一行用 ODS 代码标识诊所、用 dm+d 代码标识药品，下面这些 crate 正是由此衔接在一起的。

## Crate

`nhs` crate 是一个轻量封装，通过 feature 开关重新导出其他 crate：`ods`（默认启用）、`dmd`、`epd`、`wpd`、`trud`、`pgp`、`fake`、`cli`，或用 `full` 全部启用。`nhs-core` 存放它们共用的类型，例如 ODS 代码、NHS 号码和 `HealthService`（英国四大公共医疗服务体系），并且始终包含在内。

### [nhs-ods](topics/nhs-机构数据服务/)：这是哪个机构？

每个 NHS 机构都有一个 **ODS 代码**：例如，全科诊所的代码形如 `A81001`，NHS 信托的代码形如 `RJ1`。其他 NHS 数据集只用这些代码来指代机构，因此要把代码转换为名称、类型以及开业或关闭状态，就需要 ODS。

`nhs-ods` 将 ODS 的 CSV 导出文件（全科诊所的 `epraccur.csv`、NHS 信托的 `etr.csv`、Sub-ICB 机构的 `eccg.csv`、NHS England 区域的 `eauth.csv`、初级保健网络的 `epcn.csv`、威尔士地方卫生委员会的 `wlhb.csv`）加载到 `Directory` 中，然后 `lookup` 会告诉你某个代码是开业、已关闭还是未知（`lookup_on` 按指定日期查询，`by_kind`、`by_health_service` 和 `open_on` 可按类别、医疗服务体系或日期筛选）。它可以离线工作。导出文件可从 NHS England Digital 下载。

`nhs-ods` 0.3.1 及更高版本还可读取 NHS 信托下属站点（`ets.csv`）和威尔士地方卫生委员会下属站点（`wlhbsite.csv`）。`nhs-ods` 的可选功能 `ord` 和 `fhir` 可分别从已保存的 ORD XML 与 FHIR R4 JSON（含 CodeSystem 角色历史）读取苏格兰卫生委员会、苏格兰全科诊所和综合护理委员会（ICB）的数据。生成和查询站点需要 `nhs-cli` 0.2.5 或更高版本。

### [nhs-dmd](topics/nhs-药品与器械字典/)：这是什么药品？

**药品与器械字典（dm+d）** 是 NHS 的标准药品和医疗器械清单，每一项都有一个代码。它覆盖全英国，由 NHSBSA 与 NHS England 共同维护。它从五个层级描述每个产品，从物质（例如“对乙酰氨基酚”）一直到特定包装中的特定品牌，每个代码都是 SNOMED CT 标识符。

`nhs-dmd` 将每周的 dm+d 发布（解压后的 XML 文件）解析为 Rust 类型并附带编码字段的查找表，还通过 `release.index()` 提供按 SNOMED CT 代码（含历史代码）、GTIN 条码或补充 BNF 代码的快速索引查找。查找键的预期时间为 O(1)，处理 k 条匹配的 GTIN 或 BNF 记录的预期时间为 O(k)。

### [nhs-trud](topics/nhs-trud-下载客户端/)：获取参考文件

**TRUD**（Technology Reference Update Distribution，技术参考更新分发）是 NHS England Digital 分发 dm+d、SNOMED CT 英国版等术语的服务。你需要一个 TRUD 账户、对每个条目的订阅（并接受其许可）以及一个 API 密钥。

`nhs-trud` 列出某个条目的发布版本、下载其中一个、在保留文件之前校验其大小和 SHA-256 校验和，并可通过可选的 `pgp` 功能校验校验和文件的 PGP 签名，以及自动解压压缩包（通过默认启用的 `unzip` 功能提供 `download_and_unzip`）。它是 `nhs-dmd` 的配套工具：用 `nhs-trud` 获取并解压 dm+d 压缩包，再用 `nhs-dmd` 解析。

### [nhs-epd](topics/nhs-英格兰处方数据集/)：开了什么药、在哪里开、花费多少？

**英格兰处方数据集（EPD）** 列出英格兰初级保健开具并在社区配发的每一个处方项目，按月份、诊所和药品汇总：项目数、数量和费用。NHSBSA 每月依据开放政府许可（Open Government Licence）发布该数据集。每个月的文件约 1700 万行、7 GB。

`nhs-epd` 每次流式读取一行，因此内存占用保持平稳；费用读取为精确的十进制数。每一行均支持 Serde 序列化，可通过 `YearMonth::first_day` / `last_day` 转换为 `Date` 日期边界，并给出诊所的 ODS 代码（用 `nhs-ods` 查询）以及自 2025 年 7 月起提供的药品 dm+d 代码（用 `nhs-dmd` 查询）。对于 NHS Wales，`nhs-wpd`（`wpd` feature）以精确十进制流式读取 NWSSP 月度全科处方数据（`GPDataFile`、`ChemSubstance` 和 `Address`），并提供 ODS 代码辅助方法。

### [nhs-cli](topics/nhs-命令行工具/) 和 [nhs-fake](topics/nhs-虚构数据/)：测试用数据

测试和演示不应依赖真实的 NHS 数据。`nhs-fake` 生成虚构的 ODS 导出文件、dm+d 发布、处方数据行和 NHS 号码，相同的种子每次生成相同的结果。`nhs-cli` 以 `nhs fake` 命令提供此功能，它的 `nhs ods` 命令则可在 CSV 导出文件中查询 ODS 代码：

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

在 Debian 和 Ubuntu 上，请先添加位于 `https://nhs-rust.github.io/apt` 的已签名 `apt` 仓库（设置命令见 [nhs-cli 页面](topics/nhs-命令行工具/)）。

GHCR 镜像为私有镜像，需使用有包读取权限的账号登录。也可以在本地仓库中运行 `bin/container build`，然后使用本地镜像 `nhs:latest`。

## 数据

这些 crate 只包含代码。请从发布方下载数据：

- ODS 导出文件：NHS England Digital，遵循开放政府许可 v3.0
- dm+d：NHS TRUD，遵循其许可
- EPD：NHSBSA 开放数据门户，遵循开放政府许可 v3.0

## 笔记

- [dm+d 研究笔记](topics/dmd-研究笔记/)：dm+d 是什么、如何分发，以及它的 XML 文件结构。

## 许可证

MIT OR Apache-2.0 OR GPL-2.0 OR GPL-3.0 OR BSD-3-Clause
