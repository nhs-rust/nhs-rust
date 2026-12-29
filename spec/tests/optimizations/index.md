# Testing and Local CI Optimizations

This specification defines the local verification tiers, change classification and crate dependency fan-out, clean-room compiler wrapper sanitization, `cargo-nextest` profiles, and 4-mirror `pre-push` stamp deduplication for `nhs-rust`.

Related documents: [Specification index](../../index.md), [AGENTS.md](../../../AGENTS.md), [CI workflow](../../../.github/workflows/ci.yml), and [Makefile](../../../Makefile).

---

## 1. Non-Weakening Safety Invariants

Every local optimization preserves the repository's correctness and safety guarantees:

1. **Overflow checking remains enabled in release builds.** Root [`Cargo.toml`](../../../Cargo.toml) sets `[profile.release] overflow-checks = true`, and dev/test profiles retain default overflow checking.
2. **Zero retries and strict warnings.** [`.config/nextest.toml`](../../../.config/nextest.toml) sets `retries = 0` across `[profile.default]`, `[profile.ci]`, and `[profile.smoke]`. Every `cargo clippy` invocation keeps `-D warnings`, and `rustdoc` keeps `RUSTDOCFLAGS="-D warnings"`.
3. **No silent skips.** Gates omitted by `--smoke` or `--changed` are named explicitly in the terminal summary. Missing external prerequisites (`pnpm`, `node_modules`, or either Rust toolchain, `1.99` and `1.100`, in `--full`) report `SKIP` and exit `2` unless `CI_ALLOW_SKIP=1`.
4. **Full parity remains in `--fast`, `--full`, and hosted CI.** Any check deferred from `--smoke` or `--changed` continues to run in `--fast`, `--full`, and [`.github/workflows/ci.yml`](../../../.github/workflows/ci.yml).

---

## 2. Execution Tiers and Local Commands

| Tier | Command / Hook | Scope | Stop behaviour |
|---|---|---|---|
| Pre-push hook | [`.githooks/pre-push`](../../../.githooks/pre-push) | `--smoke` (`CI_PRE_PUSH_MODE=smoke\|changed\|fast\|full\|off`) for pushed diff + `docs`, deduplicated across mirror pushes | Fail-fast in `--smoke` |
| Changed slice | `bin/ci-local --changed [BASE]` / `make test-changed` | Classifies uncommitted working tree + untracked files (or `BASE`) via `bin/ci-changes`; zero Cargo calls on docs/site/clean trees | Fail-fast (`--keep-going` overrides) |
| Smoke (default) | `bin/ci-local --smoke` / `make smoke` | Cheap-first: `docs-check`, `scripts-syntax`, `bin/test-ci-local`, `cargo fmt --all -- --check`, `bin/check-crypto`, single-pass default-feature `cargo clippy -- -D warnings`, and `cargo nextest run --profile smoke --lib` (`cargo test --lib` fallback) | Fail-fast (`--keep-going` overrides) |
| Fast | `bin/ci-local --fast` / `make ci-fast` | Full workspace `clippy --all-targets --all-features`, `nhs-trud --no-default-features` test + check, each `nhs` feature on its own (`nhs-features`), `rustdoc --all-features`, all unit + integration tests (`--profile ci --all-features`), and doctests | Keep-going (`--fail-fast` overrides) |
| Full | `bin/ci-local --full` | Adds `nhs-rust.github.io` `gen:content` + `build`, MSRV check (`1.99` and `1.100`), and `cargo bench --no-run` | Keep-going (`--fail-fast` overrides) |
| Hosted CI | [`.github/workflows/ci.yml`](../../../.github/workflows/ci.yml) | Clean `ubuntu-latest` run: fmt, `bin/check-crypto`, clippy (`--all-targets --all-features`), tests (`--all-features`), `nhs-trud --no-default-features`, rustdoc, and MSRV (`1.99`, `1.100`) | Independent CI jobs |

The docs check reads each Markdown file once for link and dependency
version checks. It skips generated directories inside the checkout even
when a parent directory of the checkout is itself named `build` or `target`.

### Controls and Overrides

- `--list`: prints selected mode, fail-fast setting, nextest status, package scope, and gate names without executing them.
- `--keep-going` / `--fail-fast`: overrides the mode's default stop behaviour.
- `CARGO_NEXTEST=0`: forces fallback to `cargo test` even when `cargo-nextest` is installed.
- `CI_KEEP_CACHE=1`: preserves `kache` compiler wrapper/shims; otherwise `bin/ci-local` strips `kache/shims` from `PATH`, unsets `RUSTC_WRAPPER`, `CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER`, `CARGO_BUILD_RUSTC_WRAPPER`, and `CC_KNOWN_WRAPPER_CUSTOM`, and unsets `CC`/`CXX`/`HOST_CC`/`HOST_CXX` only when their existing value references `kache` (avoiding unnecessary `cc-rs` environment invalidation).

---

## 3. Nextest Profiles

[`.config/nextest.toml`](../../../.config/nextest.toml) defines three profiles:

- `[profile.default]`: `fail-fast = false`, `retries = 0`, `slow-timeout = { period = "60s" }`
- `[profile.ci]`: `retries = 0`, `fail-fast = false`, `slow-timeout = { period = "60s" }`
- `[profile.smoke]`: `fail-fast = true`, `retries = 0`, `status-level = "fail"`, `final-status-level = "slow"`

Some crates have only integration tests and doctests. `bin/ci-local --smoke` passes `--no-tests=pass` to `cargo nextest run --profile smoke --lib` so an empty selection of library tests succeeds. Use `--fast` to exercise integrations such as the TRUD client against the server in `nhs-fake`.

---

## 4. Change Classification and Crate Dependency Fan-Out

Classify both paths of a rename. A move from a crate to a documentation
directory still needs Rust checks for the deleted source file. This applies
to the working tree, staged files, commit ranges and pre-push checks.

[`bin/ci-changes`](../../../bin/ci-changes) classifies changed paths (`--stdin`, `--base REF`, or working tree + untracked; `--format=env|human`) into `rust`, `crates`, `docs`, `site`, `scripts`, and `ci` using the workspace dependency graph in [`Cargo.toml`](../../../Cargo.toml) and `nhs-*/Cargo.toml`:

| Changed path pattern | `rust` | `crates` | Other flags | Reason |
|---|---|---|---|---|
| `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `.config/*` | `true` | `all` | — | Workspace-wide build/test configuration |
| `locales/*` | `false` | — | `docs=true`, `site=true` | Translated markdown checked by docs and rendered into site |
| `nhs-rust.github.io/*` | `false` | — | `site=true` | Static SvelteKit site subtree |
| `bin/*`, `.githooks/*`, `Makefile`, `Containerfile`, `.containerignore`, `.dockerignore`, `dist-workspace.toml` | `false` | — | `scripts=true` | Local CI/container scripts, hooks, and Make targets |
| `.github/*` | `true` | `all` | `ci=true`, `scripts=true` | CI workflow changes require full verification |
| `README.md`, `AGENTS.md`, `tasks.md`, `llms.txt`, `llms.json`, `spec/*`, `skills/*`, `nhs-*/README.md`, `*.md` | `false` | — | `docs=true` | Documentation-only changes skip Cargo completely |
| `src/*`, `tests/*` (`nhs`) | `true` | `-p nhs` | — | `nhs` has no workspace dependents |
| `nhs-core/*` | `true` | `-p nhs -p nhs-cli -p nhs-core -p nhs-fake -p nhs-ods -p nhs-epd` | — | `nhs-ods`, `nhs-epd`, and `nhs-fake` depend on `nhs-core` |
| `nhs-ods/*` | `true` | `-p nhs -p nhs-cli -p nhs-fake -p nhs-ods -p nhs-epd` | — | `nhs`, `nhs-cli`, and `nhs-fake` depend on `nhs-ods`; `nhs-epd` dev-depends on it |
| `nhs-dmd/*` | `true` | `-p nhs -p nhs-cli -p nhs-fake -p nhs-dmd -p nhs-epd -p nhs-trud` | — | `nhs` depends on `nhs-dmd`; `nhs-epd`, `nhs-trud`, `nhs-fake`, and `nhs-cli` dev-depend on it (`nhs-trud/tests/api.rs` also reads `../nhs-dmd/tests/fixtures/release`) |
| `nhs-epd/*` | `true` | `-p nhs -p nhs-cli -p nhs-fake -p nhs-epd` | — | `nhs` depends on `nhs-epd`; `nhs-fake` and `nhs-cli` dev-depend on it |
| `nhs-fake/*` | `true` | `-p nhs -p nhs-cli -p nhs-fake` | — | `nhs` and `nhs-cli` depend on `nhs-fake` |
| `nhs-cli/*` | `true` | `-p nhs -p nhs-cli` | — | `nhs` depends on `nhs-cli` |
| `nhs-trud/*` | `true` | `-p nhs -p nhs-fake -p nhs-trud` | — | `nhs` depends on `nhs-trud` and `nhs-fake` tests its release lists with the TRUD client |
| Any unclassified path | `true` | `all` | `docs=true`, `site=true`, `scripts=true`, `ci=true` | Conservative catch-all |

When all eight crates are selected, `crates` collapses to `all`.

---

## 5. Multi-Mirror `pre-push` Stamp Deduplication

Pushing `main` across `origin`'s configured `pushurl` mirrors (GitHub, GitLab, and Codefloe) invokes [`.githooks/pre-push`](../../../.githooks/pre-push) once per destination URL. Installed via `bin/install-hooks` (`make install-hooks`), the hook:

1. Diffs `remote_sha..local_sha` (or `merge-base` with `origin/main` for new branches) and classifies changed files via `bin/ci-changes --stdin`, always including `docs` when commits are pushed.
2. Groups updates by target commit. Each tip runs in a clean checkout of that commit, using a temporary detached worktree when HEAD differs or local edits are present. Classifier failures stop verification.
   For the `pages` remote, the pushed tree must exactly match the committed `nhs-rust.github.io/` subtree. The parent commit supplies the documentation and site checks.
3. Stores up to 32 verified commits with runner options, categories and crates in `$(git rev-parse --git-dir)/ci-local-pre-push.stamp`.
4. Skips consecutive mirror pushes with an identical fingerprint when all required categories and crates are already stamped, or executes **only** the missing delta when an older mirror lags behind.
5. Removes the stamp immediately if any gate fails, and respects `CI_PRE_PUSH_NO_CACHE=1`, `CI_PRE_PUSH_DRY_RUN=1`, and `CI_PRE_PUSH_MODE=off`.

---

## 6. Checks Deferred from `--smoke` and `--changed`

The following checks are intentionally excluded from `--smoke` (and from `--changed` in `--smoke` mode) and remain enforced by `--fast`, `--full`, and hosted CI:

- **Integration test binaries (`tests/main.rs`)**: every integration and property test, in all eight crates — deferred to `--fast`, `--full`, and CI.
- **Non-default features and all targets**: `--all-features` (including `nhs-trud`'s `pgp` feature) and `--all-targets` (examples, benches, test harnesses) — deferred to `--fast`, `--full`, and CI.
- **`nhs-trud` without default features**: `cargo test -p nhs-trud --lib --tests --no-default-features` and `cargo check -p nhs-trud --all-targets --no-default-features` — deferred to `--fast`, `--full`, and CI.
- **Doctests** — deferred to `--fast`, `--full`, and CI.
- **Documentation build (`rustdoc`)**: `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features` — deferred to `--fast`, `--full`, and CI.
- **Static site build and MSRV / benchmarks**: `nhs-rust.github.io` `gen:content` + `build`, Rust `1.99` / `1.100` MSRV checks, and `cargo bench --no-run` — deferred to `--full` and CI (`msrv` job).

---

## 7. Measured Baseline vs. Optimized Timings

Measured on macOS (`aarch64-apple-darwin`) with `/usr/bin/time -p`:

| Command | Mode / Condition | Real (s) | User (s) | Sys (s) | Scope / Notes |
|---|---|---:|---:|---:|---|
| `cargo test --workspace --all-features` | Baseline, initial (`--all-features` compile) | 8.33 | 18.64 | 3.20 | 1 lib test + 67 integration tests + 9 doctests |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | Baseline, initial | 2.04 | 2.42 | 0.80 | Full workspace clippy |
| `cargo test --workspace --all-features` | Baseline, warm (clean-room, no `kache`) | 2.34 | 1.89 | 0.68 | Warm re-run of full test + doctest suite |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | Baseline, warm (clean-room, no `kache`) | 0.37 | 0.13 | 0.09 | Warm re-run of full clippy |
| `bin/ci-local --smoke` | Pass 1 (clean-room, no `kache`) | 7.48 | 3.24 | 2.92 | Includes `docs-check`, `scripts-syntax`, `bin/test-ci-local` (3.85s), `rust-fmt`, `rust-clippy` (1.39s), `rust-test-smoke` (0.59s) |
| `bin/ci-local --smoke` | Warm, with `cargo-nextest` | 5.51 | 2.26 | 2.59 | `rust-fmt` 0.11s, `rust-clippy` 0.28s, `rust-test-smoke` 0.46s, `test-ci-local` 3.71s |
| `CARGO_NEXTEST=0 bin/ci-local --smoke` | Warm, `cargo test --lib` fallback | 5.30 | 2.08 | 2.49 | `rust-fmt` 0.10s, `rust-clippy` 0.30s, `rust-test-smoke` 0.28s, `test-ci-local` 3.68s |
| `bin/ci-local --fast` | Warm (clean-room, no `kache`) | 14.72 | 11.63 | 5.66 | Full clippy, `nhs-trud --no-default-features`, `rustdoc`, 68 nextest tests + 9 doctests, `test-ci-local` |
| `bin/ci-local --changed` | Dirty scripts + Cargo config + specs | 5.59 | 2.27 | 2.59 | Scoped automatically via `bin/ci-changes` |
| `bin/ci-local --changed` | Clean tree (after commit) | 0.06 | 0.02 | 0.02 | Zero Cargo invocations; exits immediately |

Self-tests in [`bin/test-ci-local`](../../../bin/test-ci-local) verify `bin/ci-changes` fan-out, `bin/ci-local --list`, docs-only zero-Cargo skips, and 4-mirror `.githooks/pre-push` stamp deduplication and delta execution.
