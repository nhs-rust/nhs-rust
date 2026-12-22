# nhs-ods

NHS **机构数据服务**（Organisation Data Service，ODS）的离线查询工具。加载已发布的 CSV 导出文件，然后按 ODS 代码查询机构，获取其名称、类型以及开业和关闭日期。

也可以通过 `nhs::ods` 使用。

- Crate: https://crates.io/crates/nhs-ods
- 文档: https://docs.rs/nhs-ods

## 支持的导出文件

全部采用 ODS 标准的 27 列 CSV 格式，没有标题行，日期格式为 `YYYYMMDD`。

| 导出 | 文件 | 读取函数 |
|---|---|---|
| 全科诊所（GP practices） | `epraccur.csv` | `read_gp_practices` |
| NHS 信托（NHS trusts） | `etr.csv` | `read_nhs_trusts` |
| 威尔士地方卫生委员会 | `wlhb.csv` | `read_local_health_boards` |
| Sub-ICB 机构（Sub-ICB locations） | `eccg.csv` | `read_sub_icb_locations` |
| NHS England 区域 | `eauth.csv` | `read_nhs_england_regions` |

## 用法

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

`lookup` 会去除代码两端的空白并转为大写。如果机构有关闭日期，或（对全科诊所而言）状态代码为 `C` 或 `INACTIVE`，则视为已关闭。`lookup_on(code, date)` 按包含开业与关闭日期当天的方式判断指定日期的状态。不是有效 ODS 代码的字符串返回 `Unknown`。ODS 导出文件由 NHS England Digital 依据开放政府许可（Open Government Licence）v3.0 发布。

## 测试

测试数据是虚构的。第一个验收测试加载一个全科诊所导出文件，查询一家仍在运营的诊所和一家已关闭的诊所，并将两者与未知代码区分开。

翻译： [العربية](../../../ar-001/topics/nhs-خدمة-بيانات-المؤسسات/), [Cymraeg](../../../cy-001/topics/nhs-gwasanaeth-data-sefydliadau/), [English](../../../en-001/topics/nhs-ods/), [हिन्दी](../../../hi-001/topics/nhs-संगठन-डेटा-सेवा/), [中文](../../../zh-001/topics/nhs-机构数据服务/)
