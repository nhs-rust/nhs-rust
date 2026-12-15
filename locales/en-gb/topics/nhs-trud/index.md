# nhs-trud

A small Rust client for the NHS **TRUD** (Technology Reference Update Distribution) API. Given a subscriber's API key and an item number, it lists the item's releases, downloads a release, and verifies its SHA-256 checksum.

TRUD distributes NHS terminologies such as dm+d, SNOMED CT UK Edition, and NHS classifications. This crate is the companion to [nhs-dmd](../nhs-dmd/): fetch the weekly dm+d archive here, then parse it there.

- Crate: https://crates.io/crates/nhs-trud
- Documentation: https://docs.rs/nhs-trud

## You need

- A TRUD account: https://isd.digital.nhs.uk/trud/
- A subscription to each item you want (accepting its licence)
- Your API key, shown on TRUD's "Your account" page

## Usage

```rust
use nhs_trud::{Client, items};

let client = Client::new(std::env::var("TRUD_API_KEY")?);
let latest = client.latest_release(items::DMD)?;
let dir = client.download_and_unzip(&latest, "downloads")?;
```

`download` writes `<name>.part` and renames it only after the size and SHA-256 match the release, so a failed download never leaves a file under the final name. If a verified file is already there, it is not downloaded again. With the default `unzip` feature enabled, `download_and_unzip` and `nhs_trud::unzip` extract the archive (including top-level nested `.zip` files) while rejecting path traversal and symlinks.

## Example

```sh
TRUD_API_KEY=... cargo run -p nhs-trud --example download_dmd -- downloads
```

## Item numbers

| Constant | Item | Name |
|---|---|---|
| `DMD` | 24 | NHSBSA dm+d |
| `DMD_SUPPLEMENTARY` | 25 | NHSBSA dm+d supplementary |
| `DMD_TEST_FILES` | 272 | NHSBSA dm+d test files |
| `DMD_XML_TRANSFORMATION_TOOL` | 239 | dm+d XML transformation tool |

## Security

The API key is part of every TRUD URL. This crate redacts it in `Debug` output and error messages.

## PGP signature verification

Enable the optional `pgp` Cargo feature to verify the release's detached PGP signature over its checksum file (`verify_checksum_signature`, `verify_checksum_signature_with_key`, and `verify_pgp_signature`). Pinning the TRUD public key out-of-band avoids trusting `publicKeyFileUrl` from the same HTTP response.

Translations: [العربية](../../../ar-001/topics/nhs-عميل-trud/), [Cymraeg](../../../cy-001/topics/nhs-cleient-trud/), [English](../../../en-001/topics/nhs-trud/), [हिन्दी](../../../hi-001/topics/nhs-trud-डाउनलोड-क्लाइंट/), [中文](../../../zh-001/topics/nhs-trud-下载客户端/)
