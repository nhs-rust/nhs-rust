# Specifications

Specs are the single source of truth for decisions that cut across crates, docs, and the website.

- [containerization-with-podman](containerization-with-podman/index.md): OCI container image for the `nhs` command (`Containerfile`), Podman-first engine selection (`bin/container-engine`), local build and smoke-test helpers (`bin/container`), and multi-architecture GHCR publishing.
- [data-readers](data-readers/index.md): how the ODS, EPD and dm+d readers treat damaged rows, empty fields, and open or closed organisations.
- [ORD to FHIR R4](data-readers/ord-to-fhir.md) describes the offline role history readers, version checks and comparison with the NHS sandbox.
- [locale](locale/index.md): status of the 11 translated locales, their topic slugs, and peer ids.
- [locales-for-global-sharing-with-svelte](locales-for-global-sharing-with-svelte/index.md): how locale content is laid out and rendered, and the full list of 46 candidate languages (`locales.tsv`).
- [monorepo-github-pages](monorepo-github-pages/index.md): publishing `nhs-rust.github.io/` from this monorepo with `git subtree`.
- [post-quantum-cryptography](post-quantum-cryptography/index.md): general guidance, and this project's [inventory](post-quantum-cryptography/inventory.md) of cryptographic uses and packages, which `bin/check-crypto` enforces.
- [security](security/index.md): untrusted input, network limits, verifying downloads, secrets, and dependencies.
- [tests/coverage](tests/coverage/index.md): the 99% line coverage target and how it is measured.
- [tests/reader-performance](tests/reader-performance/index.md) compares borrowed EPD rows and parallel dm+d parsing on synthetic data.
- [tests/optimizations](tests/optimizations/index.md): local CI tiers (`--smoke`, `--changed`, `--fast`, `--full`), crate dependency fan-out, nextest profiles, and 4-mirror pre-push deduplication.

Toolchain and build policy (see `AGENTS.md`):

- Rust N pinned in `rust-toolchain.toml`; MSRV N-2 in `Cargo.toml`; `make ci-minimum-supported-rust-version` checks N-2 and N-1.
- Dates with `jiff`; TLS with `aws-lc-rs`; benchmarks with `criterion`; coverage with `cargo-llvm-cov`.
- One integration test binary per crate: `tests/main.rs`.
