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

`download` writes `<name>.part` and renames it only after the size and SHA-256 match the release, so a failed download never leaves a file under the final name. If a verified file is already there, it is not downloaded again.

With the default `unzip` Cargo feature enabled, `download_and_unzip` (and `nhs_trud::unzip(archive, dir)`) extracts the archive and any top-level nested `.zip` sub-archives (such as dm+d's GTIN zip), rejecting path traversal entries and symlinks. Disable default features (`default-features = false`) if you only want to download and verify archives without `zip`.

## Example

```sh
TRUD_API_KEY=... cargo run -p nhs-trud --example download_dmd -- downloads
TRUD_API_KEY=... cargo run -p nhs-trud --features pgp --example download_dmd -- downloads
```

The example downloads, verifies SHA-256, and unzips the latest weekly dm+d release by default (and verifies the checksum file's PGP signature first when built with `--features pgp`).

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

Errors from the list endpoint come back as JSON with an `httpStatus`: 400 for an invalid key, 404 for an unknown item or one you are not subscribed to. This crate returns them as `Error::Api`. Every download error is an HTTP 404.

TRUD asks automated downloads to run on weekdays between 8am and 6pm, or between midnight and 6am (UK time), to avoid planned maintenance.

## Security

The API key is part of every TRUD URL, including each release's download URLs. This crate redacts it in `Debug` output and error messages (`redact_url` does the same for your own logs).

## PGP signature verification

Enable the optional `pgp` Cargo feature to verify the release's detached PGP signature over its checksum file using pure-Rust OpenPGP (`pgp`):

```toml
nhs-trud = { version = "0.0.5", features = ["pgp"] }
```

```rust,no_run
use nhs_trud::{Client, items};

let client = Client::new(std::env::var("TRUD_API_KEY")?);
let latest = client.latest_release(items::DMD)?;

// Fetch checksum, signature, and public key from the release URLs:
let checksum_xml = client.verify_checksum_signature(&latest)?;

// Or verify against an out-of-band pinned TRUD public key:
let pinned_key = std::fs::read("trud-public-key.pgp")?;
let checksum_xml = client.verify_checksum_signature_with_key(&latest, &pinned_key)?;
# let _ = checksum_xml;
# Ok::<(), Box<dyn std::error::Error>>(())
```

Pinning the TRUD public key out-of-band avoids trusting `publicKeyFileUrl` from the same HTTP response. `nhs_trud::verify_pgp_signature(data, signature, public_key)` is also available for offline verification.

## Tests

The tests run offline: the documented sample responses are in `tests/fixtures/`, and downloads run against a loopback HTTP server.

## License

MIT OR Apache-2.0 OR GPL-2.0 OR GPL-3.0 OR BSD-3-Clause
