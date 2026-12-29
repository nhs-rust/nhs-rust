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

The client accepts a release list only when both the HTTP status and `httpStatus` are in the 2xx range. The response must include a `releases` array. An empty array means there are no releases.

`download` writes a temporary `.part` file and renames it only after the size and SHA-256 match the release, so a failed download never leaves a file under the final name. If a verified file is already there, it is not downloaded again. With the default `unzip` feature enabled, `download_and_unzip` and `nhs_trud::unzip` extract the archive (including top-level nested `.zip` files) while rejecting path traversal and symlinks.

Stalled connections time out, a download stops if it passes the size stated in the release, and extraction stops at 32 GiB. Change these limits with `Client::with_limits`. There is no limit on total time, because archives are large.

## Example

```sh
TRUD_API_KEY=... cargo run -p nhs-trud --example download_dmd -- downloads
```

In the development version, `--parse` checks the downloaded release with `nhs-dmd` and prints record counts. It keeps the archive and removes the temporary extraction. Set `TRUD_API_KEY` in the environment for the first command. The second command reads an extracted directory offline without a key or archive verification.

```sh
cargo run --release -p nhs-trud --features pgp --example download_dmd -- --parse downloads
cargo run --release -p nhs-trud --example download_dmd -- --parse-only path/to/extracted
```

## Item numbers

| Constant | Item | Name |
|---|---|---|
| `DMD` | 24 | NHSBSA dm+d |
| `DMD_SUPPLEMENTARY` | 25 | NHSBSA dm+d supplementary |
| `DMD_TEST_FILES` | 272 | NHSBSA dm+d test files |
| `DMD_XML_TRANSFORMATION_TOOL` | 239 | dm+d XML transformation tool |

From version 0.3.1, extraction writes at most `Limits::max_extracted_bytes` bytes in total, including the contents of nested ZIP files.

## Security

The API key is part of every TRUD URL. This crate redacts it in `Debug` output and error messages.

## PGP signature verification

Enable the optional `pgp` Cargo feature to check a downloaded archive with TRUD's PGP signature. `verify_archive_signature_with_key` checks the signature on the checksum file with a public key that you supply, then compares the archive with that file. `verify_archive_signature` uses the key that TRUD serves, so it gives no protection if the TRUD response itself is forged. `verify_checksum_signature`, `verify_checksum_signature_with_key`, and `verify_pgp_signature` check only a signature, not the archive. The signed file normally holds MD5 or SHA-1 hashes, which are weaker than SHA-256, so this adds to the check in `download` and does not replace it.

Translations: [العربية](../../../ar-001/topics/nhs-عميل-trud/), [Cymraeg](../../../cy-001/topics/nhs-cleient-trud/), [English](../../../en-001/topics/nhs-trud/), [हिन्दी](../../../hi-001/topics/nhs-trud-डाउनलोड-क्लाइंट/), [中文](../../../zh-001/topics/nhs-trud-下载客户端/)
