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

只有当 HTTP 状态码和 `httpStatus` 都在 2xx 范围内时，客户端才会接受发布版本列表。响应必须包含 `releases` 数组。空数组表示没有可用的发布版本。

`download` 先写入临时的 `.part` 文件，只有在大小和 SHA-256 与发布信息一致后才重命名，因此下载失败不会在最终文件名下留下文件。如果已存在一个校验通过的文件，就不会重新下载。在默认启用的 `unzip` 功能下，`download_and_unzip` 和 `nhs_trud::unzip` 会解压压缩包（包括顶层嵌套的 `.zip` 文件），并拒绝路径穿越条目和符号链接。

连接停滞时会超时；下载内容超过发布信息所列大小时会停止；解压达到 32 GiB 时会停止。可以用 `Client::with_limits` 更改这些限制。由于压缩包很大，总时长没有限制。

## 示例

```sh
TRUD_API_KEY=... cargo run -p nhs-trud --example download_dmd -- downloads
```

在开发版中，`--parse` 使用 `nhs-dmd` 检查下载的版本并输出记录数。程序会保留压缩包并删除临时解压目录。运行第一条命令前，请设置环境变量 `TRUD_API_KEY`。第二条命令离线读取已解压的目录，无需密钥，也不会验证压缩包。

```sh
cargo run --release -p nhs-trud --features pgp --example download_dmd -- --parse downloads
cargo run --release -p nhs-trud --example download_dmd -- --parse-only path/to/extracted
```

## 条目编号

| 常量 | 条目 | 名称 |
|---|---|---|
| `DMD` | 24 | NHSBSA dm+d |
| `DMD_SUPPLEMENTARY` | 25 | NHSBSA dm+d 补充文件 |
| `DMD_TEST_FILES` | 272 | NHSBSA dm+d 测试文件 |
| `DMD_XML_TRANSFORMATION_TOOL` | 239 | dm+d XML 转换工具 |

从 0.3.1 版起，解压时写入的总字节数最多为 `Limits::max_extracted_bytes`，其中包括嵌套 ZIP 文件的内容。

## 安全

API 密钥是每个 TRUD URL 的一部分。本 crate 会在 `Debug` 输出和错误信息中隐去密钥。

## PGP 签名校验

启用可选的 `pgp` Cargo 功能，即可用 TRUD 的 PGP 签名校验已下载的压缩包。`verify_archive_signature_with_key` 使用你提供的公钥校验校验和文件的签名，再将压缩包与该文件比对。`verify_archive_signature` 使用 TRUD 提供的公钥，因此如果 TRUD 的响应本身是伪造的，它无法提供保护。`verify_checksum_signature`、`verify_checksum_signature_with_key` 和 `verify_pgp_signature` 只校验签名，不校验压缩包。被签名的文件通常包含 MD5 或 SHA-1 哈希值，它们弱于 SHA-256，因此这是对 `download` 中校验的补充，而不是替代。

翻译： [العربية](../../../ar-001/topics/nhs-عميل-trud/), [Cymraeg](../../../cy-001/topics/nhs-cleient-trud/), [English](../../../en-001/topics/nhs-trud/), [हिन्दी](../../../hi-001/topics/nhs-trud-डाउनलोड-क्लाइंट/), [中文](../../../zh-001/topics/nhs-trud-下载客户端/)
