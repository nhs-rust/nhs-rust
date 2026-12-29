# nhs-epd

NHSBSA **英格兰处方数据集**（English Prescribing Dataset，EPD）的流式 Rust 读取器。该数据集记录英格兰 NHS 初级保健处方者开具、并在社区配药的每一个处方项目，按月份、诊所和药品规格汇总。

每个月的文件是一个约 1700 万行、7 GB 的 CSV。`Reader` 每次只保留一行，因此内存占用不会随文件大小增长；费用是精确的 `Decimal`。`Row` 和 `YearMonth` 均实现了 `serde::Serialize` 与 `serde::Deserialize`，且 `YearMonth::first_day`、`YearMonth::last_day` 和 `YearMonth::contains` 可在报告月份与 `Date`（`jiff::civil::Date`）之间转换。

- Crate: https://crates.io/crates/nhs-epd
- 文档: https://docs.rs/nhs-epd

## 数据集

- 带 SNOMED 代码的 EPD（2025 年 7 月起）：https://opendata.nhsbsa.net/dataset/english-prescribing-dataset-epd-with-snomed-code
- 已停用的 EPD（2014 年 1 月至 2025 年 6 月）：https://opendata.nhsbsa.net/dataset/english-prescribing-data-epd
- 许可：Open Government Licence v3.0。如果重复使用这些数据，必须注明 “NHSBSA Copyright 2021-2026”。

## 字段

每个 `Row` 包含报告月份、诊所代码、BNF 化学物质代码和药品规格代码、SNOMED CT 代码（一个 dm+d 产品，可用于 [nhs-dmd](../nhs-药品与器械字典/)）、处方项目数、数量、总数量、ADQ 用量、净成分成本（NIC）、实际成本，以及“处方者无法识别”标志。`practice_ods_code()` 返回可用于 [nhs-ods](../nhs-机构数据服务/) 的 ODS 代码。

列按标题名称查找，因此当前格式和已停用格式都可以读取。

以下情况会返回带有行号的错误：列数过少或过多的行、空的诊所代码或药品规格代码，以及既不是 `Y`、`N` 也不为空的 `UNIDENTIFIED` 值。

## 用法

```rust
use nhs_epd::{Decimal, Reader};

let mut nic = Decimal::ZERO;
for row in Reader::from_path("epd_snomed_202609.csv")? {
    let value = row?.nic;
    let scale = nic.scale().max(value.scale());
    nic = nic.checked_add(value).filter(|sum| sum.scale() >= scale)
        .ok_or("NIC total outside exact decimal range")?;
}
```

## 示例：按诊所汇总净成分成本

```sh
cargo run --release -p nhs-epd --example nic_by_practice -- epd_snomed_202609.csv > nic.csv
```

从 0.1.1 版起，读取器会拒绝重复出现的已知列和含下划线的小数。`nic_by_practice` 只接受每个文件中包含一个月的数据。

在含有 `BNF_CODE` 的文件中，`BNF_CHEMICAL_SUBSTANCE` 存放代码。在含有 `BNF_PRESENTATION_CODE` 的文件中，该列存放描述。开发版会拒绝这两个字段中任一字段的重复列，也会拒绝 `2e-+1` 这类指数格式错误的数值。

如果按输入中较多的小数位数（0–28 位）计算时费用总额的绝对值超过 96 位整数的范围，或计数超过 `u64` 上限，两份报表都会在写入 CSV 前停止。流式读取基准测试会校验 16,384 行合成数据的汇总值。

## 按诊所状态和产品汇总成本

```sh
cargo run --release -p nhs-epd --example cost_by_product -- epd.csv epraccur.csv dmd/ > costs.csv
```

请使用解压后的 dm+d 发布文件。报表按月份、所提供的 ODS 文件中的诊所状态（使用 `row.year_month.last_day()` 和 `Directory::lookup_on` 按该月截至日期查询）和产品（使用 `nhs_dmd::Index::resolve_concept` 覆盖 VMP、AMP 及历史 SNOMED CT 代码）汇总 NIC 和实际成本。未匹配的记录会保留并标为 `unknown`。如果缺少 SNOMED 代码，则使用 BNF 制剂代码。

翻译： [العربية](../../../ar-001/topics/nhs-مجموعة-بيانات-الوصفات-في-إنجلترا/), [Cymraeg](../../../cy-001/topics/nhs-set-ddata-rhagnodi-lloegr/), [English](../../../en-001/topics/nhs-epd/), [हिन्दी](../../../hi-001/topics/nhs-इंग्लैंड-प्रिस्क्रिप्शन-डेटासेट/), [中文](../../../zh-001/topics/nhs-英格兰处方数据集/)
