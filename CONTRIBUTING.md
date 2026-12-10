# Contributing

Thank you for helping. Issues and pull requests are welcome at https://github.com/nhs-rust/nhs-rust.

## Before you open a pull request

Run the same checks as CI:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
make ci-minimum-supported-rust-version
```

The toolchain is pinned in `rust-toolchain.toml`; the minimum supported Rust version is in `Cargo.toml` (`rust-version`).

## Guidelines

- Keep fixtures synthetic. Never commit real NHS data, API keys, or downloaded releases.
- Add integration tests as a module in the crate's `tests/main.rs`.
- When you change a crate's documentation, update the translated pages in `locales/` too (see `spec/locale/index.md`), or say in the pull request that they need updating.
- Write commit messages in the imperative mood, with a short subject line.

## Security

Report vulnerabilities privately through GitHub's private vulnerability reporting: https://github.com/nhs-rust/nhs-rust/security/advisories/new
