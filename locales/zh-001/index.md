# nhs

面向 Rust 的英国国家医疗服务体系（NHS）crate。

`nhs` crate 是总括 crate。它将 nhs-ods 重新导出为 `nhs::ods`。

翻译： [العربية](../ar-001/), [Cymraeg](../cy-001/), [English](../en-001/), [हिन्दी](../hi-001/), [中文](../zh-001/)

## Crate

- [nhs-dmd](topics/nhs-药品与器械字典/)：NHS 药品与器械字典（dm+d）的 Rust 类型和解析器。
- [nhs-trud](topics/nhs-trud-下载客户端/)：NHS TRUD API 客户端：列出发布版本、下载发布版本并校验其 SHA-256 校验和。
- [nhs-ods](topics/nhs-机构数据服务/)：按 ODS 代码离线查询全科诊所、NHS 信托和地方卫生委员会。
- [nhs-epd](topics/nhs-英格兰处方数据集/)：英格兰处方数据集（EPD）的流式读取器，费用为精确的十进制数。

## 笔记

- [dm+d 研究笔记](topics/dmd-研究笔记/)：dm+d 是什么、如何分发，以及它的 XML 文件结构。

## 许可证

MIT OR Apache-2.0 OR GPL-2.0 OR GPL-3.0 OR BSD-3-Clause
