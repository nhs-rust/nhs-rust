# nhs-trud

A small Rust client for the NHS **TRUD** (Technology Reference Update Distribution) API: given a subscriber's API key and an item number, list the item's releases, download a release, and verify its SHA-256 checksum.

TRUD distributes NHS terminologies such as the NHS Dictionary of Medicines and Devices (dm+d), SNOMED CT UK Edition, and NHS classifications. This crate is the companion to [`nhs-dmd`](../nhs-dmd/): fetch the weekly dm+d archive here, then parse it there.

Also available as `nhs::trud`, with the `trud` feature of the [`nhs`](https://crates.io/crates/nhs) crate.

## You need

- A TRUD account: https://isd.digital.nhs.uk/trud/
- A subscription to each item you want (accepting its licence)
- Your API key, shown on TRUD's "Your account" page

## Usage

```rust,no_run
use nhs_trud::{Client, items};

let client = Client::new(std::env::var("TRUD_API_KEY")?);

// List releases, newest first.
for release in client.releases(items::DMD)? {
    println!("{} {}", release.release_date, release.name);
}

// Download the latest release, verify its size and SHA-256, and unzip it.
let latest = client.latest_release(items::DMD)?;
let dir = client.download_and_unzip(&latest, "downloads")?;
println!("extracted to {}", dir.display());
# Ok::<(), Box<dyn std::error::Error>>(())
```

`download` writes a temporary `.part` file and renames it only after the size and SHA-256 match the release, so a failed download never leaves a file under the final name. If a verified file is already there, it is not downloaded again.

## Limits

Connections that stall time out, a download stops if it passes the size stated in the release, and extraction stops at a total size. There is no limit on total time, because archives are large. Change the limits with `Client::with_limits`:

```rust
use nhs_trud::{Client, Limits};
use std::time::Duration;

let mut limits = Limits::default();
limits.stall_timeout = Duration::from_secs(300);
limits.max_extracted_bytes = 100 * 1024 * 1024 * 1024; // the default is 32 GiB
let client = Client::new("key").with_limits(limits);
```

## Unzipping

From version 0.3.1, extraction writes at most `Limits::max_extracted_bytes` bytes in total, including the contents of nested ZIP files.

With the default `unzip` Cargo feature enabled, `download_and_unzip` (and `nhs_trud::unzip(archive, dir)`) extracts the archive and any top-level nested `.zip` sub-archives (such as dm+d's GTIN zip), rejecting path traversal entries and symlinks. Disable default features (`default-features = false`) if you only want to download and verify archives without `zip`.

## Example

```sh
TRUD_API_KEY=... cargo run -p nhs-trud --example download_dmd -- downloads
TRUD_API_KEY=... cargo run -p nhs-trud --features pgp --example download_dmd -- downloads
```

The example downloads, verifies SHA-256, and unzips the latest weekly dm+d release by default (and checks the archive with TRUD's PGP signature before unzipping it, when built with `--features pgp`).

In the development version, `--parse` checks the downloaded release with `nhs-dmd` and prints record counts. It keeps the archive and removes the temporary extraction. Set `TRUD_API_KEY` in the environment for the first command. The second command reads an extracted directory offline without a key or archive verification.

```sh
cargo run --release -p nhs-trud --features pgp --example download_dmd -- --parse downloads
cargo run --release -p nhs-trud --example download_dmd -- --parse-only path/to/extracted
```

## Item numbers

An item's number is in its TRUD releases page URL. Constants in `nhs_trud::items`:

| Constant | Item | Name |
|---|---|---|
| `DMD` | 24 | NHSBSA dm+d |
| `DMD_SUPPLEMENTARY` | 25 | NHSBSA dm+d supplementary |
| `DMD_TEST_FILES` | 272 | NHSBSA dm+d test files |
| `DMD_XML_TRANSFORMATION_TOOL` | 239 | dm+d XML transformation tool |

## API

The TRUD API has two endpoints ([docs](https://isd.digital.nhs.uk/trud/users/guest/filters/0/api)):

- Release list: `GET https://isd.digital.nhs.uk/trud/api/v1/keys/{key}/items/{item}/releases[?latest]`
- Release download: `GET` the `archiveFileUrl` from a release

The client accepts a release list only when both the HTTP status and `httpStatus` are in the 2xx range. The response must include a `releases` array. An empty array means there are no releases.

Errors from the list endpoint come back as JSON with an `httpStatus`: 400 for an invalid key, 404 for an unknown item or one you are not subscribed to. This crate returns them as `Error::Api`. Every download error is an HTTP 404.

TRUD asks automated downloads to run on weekdays between 8am and 6pm, or between midnight and 6am (UK time), to avoid planned maintenance.

## Security

The API key is part of every TRUD URL, including each release's download URLs. This crate redacts it in `Debug` output and error messages (`redact_url` does the same for your own logs).

## PGP signature verification

Enable the optional `pgp` Cargo feature to check an archive with TRUD's detached PGP signature, using pure-Rust OpenPGP (`pgp`). TRUD signs a checksum file, not the archive, so there are two steps: verify the signature on the checksum file, then compare the archive with that file. `verify_archive_signature_with_key` does both:

```toml
nhs-trud = { version = "0.4.1", features = ["pgp"] }
```

```rust,no_run
use nhs_trud::{Client, items};

let client = Client::new(std::env::var("TRUD_API_KEY")?);
let latest = client.latest_release(items::DMD)?;

let archive = client.download(&latest, "downloads")?;

// A TRUD public key that you obtained and checked separately.
let pinned_key = std::fs::read("trud-public-key.pgp")?;
client.verify_archive_signature_with_key(&latest, &archive, &pinned_key)?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

- `verify_archive_signature(release, archive)` uses the key at `publicKeyFileUrl` instead. That key comes from the same place as the signature, so it gives no protection if TRUD's response itself is forged.
- `verify_checksum_signature` and `verify_checksum_signature_with_key` check only the signature, and return the checksum file.
- `nhs_trud::verify_pgp_signature(data, signature, public_key)` checks a signature offline.

The checksum file normally holds MD5 or SHA-1 hashes, which are weaker than SHA-256. This check therefore adds to the SHA-256 check in `download`, and does not replace it.

Revoked keys, keys that may not sign, and expired signatures are rejected. So is a signature dated after its key expired. A signature dated before its key expired is still accepted, so that old releases can be checked; that date is set by the signer.

## Tests

The tests run offline: the documented sample responses are in `tests/fixtures/`, and downloads run against a loopback HTTP server.

## License

MIT OR Apache-2.0 OR GPL-2.0 OR GPL-3.0 OR BSD-3-Clause
