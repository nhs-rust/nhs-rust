# nhs-trud

NHS **TRUD**（Technology Reference Update Distribution，技术参考更新分发）API 的小型 Rust 客户端。给定订阅者的 API 密钥和条目编号，它可以列出该条目的发布版本、下载某个发布版本，并校验其 SHA-256 校验和。

TRUD 分发 NHS 术语，例如 dm+d、SNOMED CT 英国版和 NHS 分类。本 crate 是 [nhs-dmd](../nhs-药品与器械字典/) 的配套工具：在这里获取每周的 dm+d 压缩包，再交给 nhs-dmd 解析。

- Crate: https://crates.io/crates/nhs-trud
- 文档: https://docs.rs/nhs-trud

## 前提条件

- 一个 TRUD 账户：https://isd.digital.nhs.uk/trud/
- 订阅所需的每个条目（并接受其许可）
- 你的 API 密钥，显示在 TRUD 的“Your account”页面上

## 用法

```rust
use nhs_trud::{Client, items};

let client = Client::new(std::env::var("TRUD_API_KEY")?);
let latest = client.latest_release(items::DMD)?;
let dir = client.download_and_unzip(&latest, "downloads")?;
```

`download` 先写入 `<name>.part`，只有在大小和 SHA-256 与发布信息一致后才重命名，因此下载失败不会在最终文件名下留下文件。如果已存在一个校验通过的文件，就不会重新下载。在默认启用的 `unzip` 功能下，`download_and_unzip` 和 `nhs_trud::unzip` 会解压压缩包（包括顶层嵌套的 `.zip` 文件），并拒绝路径穿越条目和符号链接。

## 示例

```sh
TRUD_API_KEY=... cargo run -p nhs-trud --example download_dmd -- downloads
```

## 条目编号

| 常量 | 条目 | 名称 |
|---|---|---|
| `DMD` | 24 | NHSBSA dm+d |
| `DMD_SUPPLEMENTARY` | 25 | NHSBSA dm+d 补充文件 |
| `DMD_TEST_FILES` | 272 | NHSBSA dm+d 测试文件 |
| `DMD_XML_TRANSFORMATION_TOOL` | 239 | dm+d XML 转换工具 |

## 安全

API 密钥是每个 TRUD URL 的一部分。本 crate 会在 `Debug` 输出和错误信息中隐去密钥。

## PGP 签名校验

启用可选的 `pgp` Cargo 功能即可校验发布版本校验和文件的分离式 PGP 签名（`verify_checksum_signature`、`verify_checksum_signature_with_key` 与 `verify_pgp_signature`）。在带外固定 TRUD 公钥可以避免信任来自同一 HTTP 响应的 `publicKeyFileUrl`。

翻译： [العربية](../../../ar-001/topics/nhs-عميل-trud/), [Cymraeg](../../../cy-001/topics/nhs-cleient-trud/), [English](../../../en-001/topics/nhs-trud/), [हिन्दी](../../../hi-001/topics/nhs-trud-डाउनलोड-क्लाइंट/), [中文](../../../zh-001/topics/nhs-trud-下载客户端/)
