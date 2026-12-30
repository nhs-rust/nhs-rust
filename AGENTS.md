# AGENTS.md

Guidance for AI coding agents (and people) working in this repository.

## What this is

A Cargo workspace of Rust crates for NHS England data. See `README.md` for the domain.

| Crate | Path | What it does |
|---|---|---|
| `nhs` | `src/` | Thin wrapper; re-exports the other crates behind feature flags (`ods` is the default). |
| `nhs-core` | `nhs-core/` | Shared types and rules: `OdsCode`, `NhsNumber`, `HealthService`, `Date`. Logic used by more than one crate goes here. |
| `nhs-cli` | `nhs-cli/` | The `nhs` command line (`nhs fake`, `nhs ods`). |
| `nhs-fake` | `nhs-fake/` | Deterministic fake ODS exports, dm+d releases, EPD rows, and NHS numbers. |
| `nhs-ods` | `nhs-ods/` | ODS CSV readers (`epraccur`, `etr`, `ets`, `wlhb`, `wlhbsite`, `eccg`, `eauth`, `epcn`, `epcncorepartnerdetails`), optional ORD XML (`ord`) and FHIR R4 JSON (`fhir`) role histories, and offline `Directory` lookups (`lookup`, `lookup_on`, `open_on`, `by_kind`). |
| `nhs-dmd` | `nhs-dmd/` | dm+d weekly XML release parser (`Release::from_dir`) and zero-copy `Index` (`Release::index`). |
| `nhs-trud` | `nhs-trud/` | TRUD API client: list, download, verify SHA-256, optional PGP verification, and unzip archives. |
| `nhs-epd` | `nhs-epd/` | Streaming English Prescribing Dataset CSV reader with exact decimals, `Date` month bounds, and Serde support. |
| `nhs-wpd` | `nhs-wpd/` | Streaming NWSSP NHS Wales Monthly GP Prescribing Data Extract reader (`GPDataFile`, `ChemSubstance`, `Address`) with exact decimals. |

Dependency order (for publishing): `nhs-core`, `nhs-ods`, `nhs-dmd`, `nhs-epd`, `nhs-wpd`, `nhs-trud`, `nhs-fake`, `nhs-cli`, then `nhs`.

## Toolchain

- Rust N is pinned in `rust-toolchain.toml` (1.101.0, with clippy, llvm-tools, rustfmt).
- MSRV is N-2: `rust-version = "1.99"` in the workspace `Cargo.toml`. Do not use language or library features newer than 1.99.
- Edition 2024, resolver 3.
- Cargo here enforces a 2-day minimum publish age (`global-min-publish-age`). Do not bump a dependency to a version younger than that; use the version cargo suggests.

## Commands

```sh
bin/ci-local --smoke                     # default cheap-first smoke checks (nextest --lib)
bin/ci-local --changed                   # scope checks to changed files (skips Cargo on docs/site-only)
bin/ci-local --fast                      # full workspace clippy/tests/doctests/rustdoc + nhs-trud --no-default-features
bin/ci-local --full                      # adds site build, MSRV (1.99/1.100), and bench compile
bin/check-crypto                         # every cryptographic package is in the inventory, and ring is not built
bin/test-ci-local                        # self-tests for ci-changes, ci-local, and 4-mirror pre-push hook
bin/brew-formula VERSION                 # print the Homebrew formula for a release built by release.yml, and write its bottles to target/bottles
bin/winget-manifests VERSION             # write the winget manifests for that release to target/winget
bin/choco-package VERSION                # write the Chocolatey package files for that release to target/choco
bin/scoop-manifest VERSION               # write the Scoop manifest for that release to target/scoop/bucket/nhs.json
bin/build-deb                            # build target/deb/nhs_*.deb (amd64, arm64; Podman or Docker)
bin/container build [IMAGE]              # build the OCI container image (Containerfile; Podman or Docker)
bin/container test [IMAGE]               # smoke-test the OCI container image (non-root, read-only, bind mount)
bin/apt-repo KEY_ID                      # sign those into an apt repository in target/apt
bin/install-cargo-dist DIR               # install SHA-256-verified cargo-dist 0.33.1 into DIR
cargo dist plan --tag=nhs-cli-vVERSION   # check cargo-dist release plan and installers
bin/install-hooks                        # install .githooks/pre-push (4-mirror stamp deduplication)
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
make ci-minimum-supported-rust-version   # cargo +1.99 and +1.100 check
make test-benchmarks                     # criterion, benches/*.rs
make test-coverage                       # cargo-llvm-cov, HTML in target/llvm-cov/html/ (CI needs 99% of lines)
make publish                             # push nhs-rust.github.io/ to the pages repo
```

## Conventions

- Dates and times use `jiff` (`jiff::civil::Date`, `jiff::Timestamp`), not `chrono`.
- Money and quantities use `rust_decimal`, never floats.
- TLS for `nhs-trud` comes from `ureq`'s rustls with `aws-lc-rs` (no `ring`). A new cryptographic dependency needs a row in `spec/post-quantum-cryptography/inventory.md`.
- Errors use `thiserror`; each crate has one `Error` enum.
- Integration tests are one binary per crate: `tests/main.rs` declares each module (`autotests = false`). Add a new test file as `tests/<name>.rs` and a `mod <name>;` line in `tests/main.rs`.
- Fixtures in `tests/fixtures/` are synthetic; each folder has a README saying where its layout came from.
- Never commit real NHS data, TRUD API keys, or downloaded releases. `nhs-trud` redacts API keys from URLs in `Debug` and errors; keep it that way.

## Documentation

- `README.md` at the root and in each crate; crate READMEs are what crates.io shows.
- `locales/<code>/`: translated docs for 11 locales. When crate docs change, update all 11 (see `spec/locale/index.md`). The other 35 languages in `spec/locales-for-global-sharing-with-svelte/locales.tsv` are deferred.
- `nhs-rust.github.io/`: SvelteKit site with the Lily Design System, a git subtree; see `spec/monorepo-github-pages/index.md`.
- `spec/`: specifications, the single source of truth for cross-cutting decisions. `spec/index.md` lists them.
- `CHANGELOG.md`: changes that users notice. Add each one under "Unreleased" in the same commit.
- `plan.md`: the order of work, and when each step is done. `tasks.md`: pending work, in priority order.
- `docs/audits/`: dated audits. They name an unfixed vulnerability only by its ID; see `spec/security/index.md`. Once their open findings are in `tasks.md`, delete them; git keeps the text.
- `llms.txt`, `llms.json`: machine-readable project summary. `skills/`: agent skills for users and maintainers.
