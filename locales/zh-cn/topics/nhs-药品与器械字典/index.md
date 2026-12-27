# nhs-dmd

NHS **药品与器械字典（dm+d）** 的 Rust 类型和解析器。

dm+d 是 NHS 标准（SCCI0052），是英国 NHS 范围内所用药品和医疗器械的描述与代码字典。它由 NHS 商业服务管理局（NHSBSA）与 NHS England 合作维护，每周以 XML 格式在 [NHS TRUD](https://isd.digital.nhs.uk/trud/) 上发布。

本 crate 遵循 *Technical specification of data files for Release 2 of the dictionary of medicines and devices (dm+d)*（第 2.0 版发布，第 5.0 版，2026 年 7 月）。

- Crate：https://crates.io/crates/nhs-dmd
- 文档：https://docs.rs/nhs-dmd

## 模型

| 概念 | 缩写 | Rust 类型 | 键 | 上级 |
|---|---|---|---|---|
| 虚拟治疗成分 | VTM | `vtm::Vtm` | `VTMID` | |
| 虚拟药品 | VMP | `vmp::Vmp` | `VPID` | VTM（可选） |
| 实际药品 | AMP | `amp::Amp` | `APID` | VMP |
| 虚拟药品包装 | VMPP | `vmpp::Vmpp` | `VPPID` | VMP |
| 实际药品包装 | AMPP | `ampp::Ampp` | `APPID` | AMP 和 VMPP |

每个键都是一个 SNOMED CT 标识符。

文件：VTM、VMP、AMP、VMPP、AMPP、成分、查找表和 GTIN。补充文件：BNF/ATC、历史代码、VTM 成分和商品系列（Trade Family）。

## 用法

```rust
let release = nhs_dmd::Release::from_dir("path/to/unzipped/release")?;
for vmp in &release.vmp.vmps.items {
    println!("{} {}", vmp.id, vmp.name);
}
```

`Release::from_dir` 通过根元素而不是文件名来识别每个 XML 文件。调用 `release.index()` 可构建 `Index`，用于按类型化标识符、无类型 SNOMED CT `u64`（包括 `V*IDPREV` 和补充 `HISTORY` 中的历史代码）、GTIN 条码（`ampps_by_gtin` 和 `ampps_by_gtin_on`）或补充 BNF 代码（`bnf_for_vmp` 和 `vmps_by_bnf`）进行 查找。也可以使用 `nhs_dmd::from_str` 或 `nhs_dmd::from_reader` 解析单个文件。历史代码会沿替换链一直追踪到当前代码；GTIN 无论是否带前导零都能匹配。 查找键的预期时间为 O(1)，处理 k 条匹配的 GTIN 或 BNF 记录的预期时间为 O(k)。

核心文件要求包含 `VTM`, `ING`, `VMPS/VMP`, `AMPS/AMP`, `VMPPS/VMPP`, `AMPPS/AMPP`, `UNIT_OF_MEASURE`, `SUPPLIER`。GTIN 文件要求包含 `AMPPS/AMPP`。补充 BNF 文件可以同时省略 `VMPS` 和 `AMPS`。空白的可选 XML 元素会解析为 `None`。JSON 会保留空字符串和空白字符。

## 数据许可

本 crate 不包含任何 dm+d 数据。请根据 TRUD 的许可条款从 NHS TRUD 下载 dm+d。测试用数据均为合成数据。

## 研究笔记

参见 [dm+d 研究笔记](../dmd-研究笔记/)。

翻译： [العربية](../../../ar-001/topics/nhs-قاموس-الأدوية-والأجهزة/), [Cymraeg](../../../cy-001/topics/nhs-geiriadur-meddyginiaethau-a-dyfeisiau/), [English](../../../en-001/topics/nhs-dmd/), [हिन्दी](../../../hi-001/topics/nhs-औषधि-और-उपकरण-शब्दकोश/), [中文](../../../zh-001/topics/nhs-药品与器械字典/)
