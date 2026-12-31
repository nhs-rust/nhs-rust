---
name: nhs-rust-maintainer-skill
description: Maintain the nhs-rust monorepo - toolchain and MSRV policy, checks, tests, benchmarks, coverage, translations in 11 locales, the GitHub Pages subtree, and the crates.io release order. Use when changing, releasing, or auditing the nhs-rust workspace itself.
---

# Maintaining nhs-rust

Read `AGENTS.md` first; this skill is the release and upkeep checklist.

## Policy

- Rust N pinned in `rust-toolchain.toml`; MSRV N-2 in workspace `Cargo.toml` (`rust-version`). When Rust N moves, bump both, update `Containerfile` (`ARG RUST_TOOLCHAIN`), `bin/make-ci-minimum-supported-rust-version`, and `.github/workflows/ci.yml`, and run `make ci-minimum-supported-rust-version`.
- Preferred crates: `jiff` (not chrono), `aws-lc-rs` (not ring), `croner` (not cron), `cargo-llvm-cov` (not tarpaulin), `criterion` for benches.
- Dependencies must be at least 2 days old (cargo `global-min-publish-age`).
- One integration test binary per crate (`tests/main.rs`, `autotests = false`).

## Checks before any commit

```sh
bin/ci-local --smoke                     # cheap-first smoke checks (default)
bin/ci-local --changed                   # scope checks to changed files
bin/ci-local --fast                      # full workspace clippy/tests/doctests/rustdoc
bin/ci-local --full                      # adds site build, MSRV (1.99/1.100), bench compile
bin/check-crypto                         # cryptography inventory
bin/test-ci-local                        # self-tests for ci-changes, ci-local, pre-push
bin/install-hooks                        # install .githooks/pre-push
make test-benchmarks
make test-coverage
make container-test
```

## Release

1. Bump versions in each changed crate's `Cargo.toml` and in the path-dependency `version` fields that point at it. In `CHANGELOG.md`, move the "Unreleased" entries under the new version and date.
2. Publish the changed crates in one command, so that cargo orders them and can verify them against each other despite the minimum publish age: `cargo publish -p <crate> -p <crate> ...` (try `--dry-run` first). The order is `nhs-core`, `nhs-ods`, `nhs-dmd`, `nhs-epd`, `nhs-wpd`, `nhs-trud`, `nhs-fake`, `nhs-cli`, `nhs`.

   For `nhs-cli`, pushing the tag `nhs-cli-vVERSION` runs `.github/workflows/release.yml`, which attaches macOS, Linux and Windows binaries plus `cargo-dist` (`dist-workspace.toml`, installed via SHA-256-verified `bin/install-cargo-dist`) shell and PowerShell installers (`nhs-cli-installer.sh`, `nhs-cli-installer.ps1`, `sha256.sum`, `dist-manifest.json`) to a GitHub release, and `.github/workflows/container.yml`, which builds, smoke-tests, attests, and publishes multi-architecture OCI images (`linux/amd64`, `linux/arm64`) to `ghcr.io/nhs-rust/nhs:VERSION` with Podman. Before tagging, check `cargo dist plan --tag=nhs-cli-vVERSION`. When it has finished, run `bin/brew-formula VERSION > nhs.rb`. Attach the bottles with `gh release create nhs-VERSION target/bottles/* -R nhs-rust/homebrew-tap`, and only then commit `nhs.rb` to that repository as `Formula/nhs.rb`, because the formula names them. Check that `brew install nhs-rust/tap/nhs` says `Pouring`, in the `homebrew/brew` container if you want to leave your own Homebrew alone. For Debian and Ubuntu, run `rm -f target/deb/*.deb && bin/build-deb && bin/apt-repo 82BF111F447042D14B08AF68D2724C1A0E3153FD ../apt`, then commit and push `nhs-rust/apt` (served at `https://nhs-rust.github.io/apt`). For winget, test the release with `gh workflow run winget.yml -f tag=nhs-cli-vVERSION` (once `winget.yml` is on `main`), run `bin/winget-manifests VERSION`, copy `target/winget/manifests/` into a fork of `microsoft/winget-pkgs`, and open a pull request there. For Chocolatey, validate the release with `gh workflow run choco.yml -f tag=nhs-cli-vVERSION`, and publish with `gh workflow run choco.yml -f tag=nhs-cli-vVERSION -f publish=true` (requires the `CHOCOLATEY_API_KEY` repository secret; or run `bin/choco-package VERSION` locally, then `choco pack` and `choco push` on Windows). For Scoop, validate the release with `gh workflow run scoop.yml -f tag=nhs-cli-vVERSION`, and publish to `nhs-rust/scoop-bucket` with `gh workflow run scoop.yml -f tag=nhs-cli-vVERSION -f publish=true` (requires the `SCOOP_BUCKET_TOKEN` repository secret; or run `bin/scoop-manifest VERSION` and commit `target/scoop/bucket/nhs.json` to `nhs-rust/scoop-bucket` as `bucket/nhs.json`).
3. Tag each release (`<crate>-v<version>`) and push tags.
4. If a publish login is missing or fails, stop and report; do not work around it.

## Docs and site

- Crate doc changes must reach all 11 locales (`spec/locale/index.md`).
- After pushing `origin`, run `make publish`. For an unchanged site subtree this dispatches the Pages workflow with `gh` so locale and crate updates are rebuilt.
- `pnpm --dir nhs-rust.github.io run gen:content` syncs `static/llms.{txt,json}` from the root and writes split per-locale content and search indexes (`static/search/index.json` and `static/search/<code>.json`).
- Keep `llms.txt`, `llms.json`, `skills/`, and `spec/index.md` in step with the crates.
- Pending work lives in `tasks.md`, in priority order.
