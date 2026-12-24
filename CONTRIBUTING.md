# Contributing

Thank you for helping. Issues and pull requests are welcome at https://github.com/nhs-rust/nhs-rust. Everyone who takes part follows the [code of conduct](CODE_OF_CONDUCT.md).

## Before you open a pull request

Run the same checks as CI:

```sh
bin/ci-local --fast                      # formatting, Clippy, tests, and docs, with every feature
make ci-minimum-supported-rust-version   # Rust N-2 and N-1
make test-coverage                       # must stay at 99% of lines or more
```

The toolchain is pinned in `rust-toolchain.toml`; the minimum supported Rust version is in `Cargo.toml` (`rust-version`).

## Guidelines

- Keep fixtures synthetic. Never commit real NHS data, API keys, or downloaded releases.
- Add integration tests as a module in the crate's `tests/main.rs`.
- When you change a crate's documentation, update the translated pages in `locales/` too (see `spec/locale/index.md`), or say in the pull request that they need updating.
- Write commit messages in the imperative mood, with a short subject line.

## Security

Report vulnerabilities privately through GitHub's private vulnerability reporting: https://github.com/nhs-rust/nhs-rust/security/advisories/new
