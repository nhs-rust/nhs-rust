# nhs-fake

用于测试、演示和基准测试的虚构 NHS 数据：ODS 导出文件、dm+d 发布、英格兰处方数据集的数据行，以及 NHS 号码。所有内容均为虚构，不包含任何真实的机构、患者、药品或价格。例外是 NHS Wales 数据字典的行政类别（Administrative Category）和族裔群体（Ethnic Group）代码表，它们是官方公布的代码。

也可以通过 `nhs` crate 的 `fake` feature，以 `nhs::fake` 使用，或在命令行中使用 [`nhs fake`](../nhs-命令行工具/)。

- Crate: https://crates.io/crates/nhs-fake
- 文档: https://docs.rs/nhs-fake

## 用法

```rust
use nhs_fake::{DmdFile, Fake, OrganisationKind};

let fake = Fake::new(42);
fake.write_ods(OrganisationKind::GpPractice, 100, std::fs::File::create("epraccur.csv")?)?;
fake.write_epd(2026, 9, 100, 1_000, std::fs::File::create("epd.csv")?)?;
for file in DmdFile::ALL {
    fake.write_dmd(*file, 10, std::fs::File::create(file.file_name())?)?;
}
let numbers: Vec<String> = fake.nhs_numbers().take(10).collect();
```

相同的种子总是生成相同的数据，而且各部分可以相互关联。处方数据行中的诊所，都在用同一种子生成的诊所导出文件里；其中的药品是 dm+d 发布中的前六种，因此至少要生成六种药品才能关联两者。每八个机构中有一个已关闭。

`write_dmd` 需要 0.1.1 或更高版本，`write_network_memberships` 和 `write_trud_releases` 需要 0.2.0 或更高版本。`write_trud_releases` 按 TRUD API 的格式写出发布列表，便于用您自己的服务器测试使用 `nhs-trud` 的代码。

从 `nhs-fake` 0.3.1 开始，`Fake::write_ods` 支持 `OrganisationKind::NhsTrustSite` 和 `OrganisationKind::LocalHealthBoardSite`。使用相同的种子和行数生成 `etr.csv` 和 `ets.csv`，即可通过站点文件第 15 列中的代码关联运营该站点的信托。威尔士站点文件 `wlhbsite.csv` 的这一列留空。

从 0.2.1 版起，可使用 `Fake::validate_epd` 在创建文件前检查参数。每份 ODS 导出文件最多包含 99,999,999 家机构，生成处方数据时可选的诊所数量上限也相同。

## 如何识别虚构数据

| 字段 | 值 |
|---|---|
| 机构代码 | 以 `ZZ`、`ZT`、`ZW`、`ZH`、`ZB`、`ZS`、`ZR` 或 `ZP` 开头 |
| 机构名称 | 以 `EXAMPLE` 开头 |
| 邮政编码 | 以 `ZZ99` 开头 |
| 电话 | `01632 960000` 至 `960999`，由 Ofcom 保留供影视剧使用 |
| NHS 号码 | 以 `999` 开头，不会分配给患者；校验位有效 |
| BNF 和 SNOMED CT 代码 | 占位代码，不对应任何产品 |
| 条码（GTIN） | 以 `952` 开头，由 GS1 保留用于示例；校验位有效 |

翻译： [العربية](../../../ar-001/topics/nhs-بيانات-وهمية/), [Cymraeg](../../../cy-001/topics/nhs-data-ffug/), [English](../../../en-001/topics/nhs-fake/), [हिन्दी](../../../hi-001/topics/nhs-काल्पनिक-डेटा/), [中文](../../../zh-001/topics/nhs-虚构数据/)
