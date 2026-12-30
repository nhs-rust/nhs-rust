# Containerization with Podman

This specification defines the OCI container image for the `nhs` command (`nhs-cli`), Podman-first container tooling with Docker fallback, local build and smoke-test helpers, and multi-architecture publishing to GitHub Container Registry (GHCR).

Related documents: [Specification index](../index.md), [Security](../security/index.md), [AGENTS.md](../../AGENTS.md), [nhs-cli README](../../nhs-cli/README.md), and [CI optimizations](../tests/optimizations/index.md).

---

## 1. Purpose and Scope

- Ship a minimal, non-root, statically linked OCI image for the `nhs` command (`nhs fake`, `nhs ods`) supporting `linux/amd64` and `linux/arm64`.
- Standardise repository container scripts (`bin/build-deb`, `bin/apt-repo`, and `bin/container`) on Podman first, falling back to Docker when Podman is unavailable.
- Provide reproducible local build and smoke-test commands (`bin/container`, `make container-build`, `make container-test`).
- Publish signed-provenance multi-architecture images to `ghcr.io/nhs-rust/nhs` on `nhs-cli-v*` releases via GitHub Actions using only GitHub's own commit-pinned actions.

---

## 2. Engine Resolution

[`bin/container-engine`](../../bin/container-engine) selects the container CLI used by all repository scripts:

1. If `CONTAINER_ENGINE` is set and non-empty, verify that executable exists on `PATH` (otherwise print an error to `stderr` and exit `1`) and print it.
2. Otherwise prefer `podman`, then fall back to `docker`.
3. If neither is found on `PATH`, print `container-engine: neither podman nor docker found on PATH` to `stderr` and exit `1`.

Conventions for container invocations:

- Always use fully qualified registry image names (for example `docker.io/library/rust:slim-bookworm` and `docker.io/library/debian:stable-slim`) so Podman succeeds even when `unqualified-search-registries` is empty.
- Mount source checkouts read-only (`:ro`). Never pass SELinux relabelling suffixes (`:z` or `:Z`) on repository checkouts.
- When running rootless Podman against a writable host bind mount in `bin/container test`, pass `--userns=keep-id --user "$(id -u):$(id -g)"` so files written to `/data` are owned by the host user.

---

## 3. Image Architecture

The root [`Containerfile`](../../Containerfile), [`.containerignore`](../../.containerignore) and [`.dockerignore`](../../.dockerignore) define the image:

- **Build context (`.containerignore` for Podman and an identical `.dockerignore` for Docker)**: anchored top-level exclusions keep the context under 1 MB (workspace manifests, `LICENSE.md`, and Rust crate sources/READMEs only) and exclude `/downloads/` and `/target/` so real NHS data or local build outputs never enter the image.
- **No `# syntax=` directive**: omitted so Podman/Buildah parses `Containerfile` natively and Docker BuildKit does not fetch an external frontend image.
- **Builder stage**:
  - Base image: `docker.io/library/rust:slim-bookworm` (configurable via `ARG RUST_BASE_IMAGE`) with `ARG RUST_TOOLCHAIN=1.101.0`, kept in sync with `rust-toolchain.toml` (enforced by `bin/test-ci-local`). The build arg is named `RUST_TOOLCHAIN` rather than `RUST_VERSION` because `docker.io/library/rust` defines `ENV RUST_VERSION`, which shadows an `ARG` of the same name.
  - Sets `ENV RUSTUP_TOOLCHAIN=${RUST_TOOLCHAIN}`, runs `rustup toolchain install "$RUST_TOOLCHAIN" --profile minimal --no-self-update --target "$triple"`, and asserts `rustc --version` matches `"rustc $RUST_TOOLCHAIN "` in a cached layer before `COPY . .` so builds match `rust-toolchain.toml` even when official Docker Hub `rust` tags lag behind a new Rust release, without downloading `clippy`, `llvm-tools`, or `rustfmt`.
  - Runs `cargo build --locked --release --package nhs-cli --target "$triple"`, preserving `[profile.release] overflow-checks = true` from the workspace `Cargo.toml`.
  - Strips the binary, verifies `"$bin" --version`, and stages `/rootfs`.
- **Runtime stage (`FROM scratch`)**:
  - Contains no shell, package manager, or OS libraries.
  - `/usr/local/bin/nhs` (static musl binary, mode `0755`).
  - `/usr/share/doc/nhs/LICENSE.md` and `/usr/share/doc/nhs/README.md` (mode `0644`).
  - `/usr/share/doc/nhs/Cargo.lock` (mode `0644`) for package scanners. This is the workspace lockfile. It includes development and optional dependencies that the command does not build. The smoke test compares it with the checkout used for the build.
  - `/etc/passwd` and `/etc/group` defining `nonroot` (`65532:65532`).
  - `/data` (`1777`, owned by `65532:65532`, `WORKDIR /data`, `ENV HOME=/data`).
  - `/tmp` (`1777`, `ENV TMPDIR=/tmp`).
  - `ENV PATH=/usr/local/bin`, `USER 65532:65532`, `ENTRYPOINT ["/usr/local/bin/nhs"]`.
  - Standard OCI annotations (`org.opencontainers.image.title`, `description`, `url`, `source`, `documentation`, `licenses`, `version`, and `revision`).
- **Crate packaging**: root `Cargo.toml` lists `.containerignore`, `.dockerignore` and `Containerfile` in `exclude` so they are omitted from `crates.io` tarballs.

---

## 4. Local Commands

| Command | Action |
|---|---|
| `bin/container build [IMAGE]` / `make container-build` | Build `Containerfile` with `RUST_TOOLCHAIN`, `VERSION`, and `REVISION` build args; tags `IMAGE` when given, otherwise `nhs:<version>` and `nhs:latest`. Respects `CONTAINER_ENGINE` and optional `CONTAINER_PLATFORM`. |
| `bin/container test [IMAGE]` / `make container-test` | Run five smoke checks against `IMAGE` (default `nhs:<version>`): read-only `--version`, read-only no-arg help, deterministic `fake nhs-numbers --seed 7`, non-root write inside `/data`, and bind-mounted `fake all` + read-only `ods` lookup for a practice, an NHS trust site and a Welsh local health board site. |
| `bin/build-deb [ARCH...]` | Build static `.deb` packages using `bin/container-engine` (Podman first, Docker fallback) and `docker.io/library/rust:slim-bookworm`, installing `$RUSTUP_TOOLCHAIN` with `--profile minimal`. |
| `bin/apt-repo KEY_ID [OUTPUT_DIR]` | Build a signed apt repository using `bin/container-engine` (Podman first, Docker fallback) and `docker.io/library/debian:stable-slim`. |

### Rebuilding the apt repository

`bin/apt-repo` stages the `nhs_VERSION_ARCH.deb` files from `target/deb` in
a temporary directory under the destination. Only this staged repository
is mounted in the container. The script checks that each package appears
in its architecture index and that decompressing each `Packages.gz` gives
the corresponding `Packages` file. It requires a nonempty `Release`, both
signature outputs and the exported public key.

The script then replaces `pool`, `dists`, `nhs.asc` and `.nojekyll`, preserving
the Git checkout and other files. If a rename fails, the script attempts
to restore the previous entries. If restoration fails, it leaves the
backups in the directory printed on stderr. The renames are separate, so
publish the checkout only after the script finishes successfully.

---

## 5. Multi-Architecture GHCR Publishing

Anonymous access was denied on 2026-12-29. After a visibility change, run
`bin/check-container-access 0.2.4` to check that release and `latest`.
Omitting the version checks the tag from `nhs-cli/Cargo.toml` and `latest`.

The script requests an anonymous pull token and reads the two tags independently.
For each index it requires one Linux image for amd64 and one for arm64. It
downloads each manifest, configuration and layer by digest using the
[OCI Distribution API](https://github.com/opencontainers/distribution-spec/blob/main/spec.md#pulling-blobs).
It checks each download against the size and SHA-256 in its parent descriptor
and compares the configuration's OS and architecture with the index. Metadata
is limited to 1 MiB per response and layers to 64 MiB each. Redirected blob
requests omit the registry token.

The script prints the image and index digests without installing or running
the images. An older release can legitimately differ from `latest`. Check
the GitHub attestations for the reported digests separately to verify build
provenance.

[`.github/workflows/container.yml`](../../.github/workflows/container.yml) publishes `ghcr.io/nhs-rust/nhs` on `nhs-cli-v*` tags and manual `workflow_dispatch`:

- Uses only GitHub's own actions (`actions/checkout` and `actions/attest-build-provenance`), each pinned to a full commit SHA with its version in a comment per [spec/security/index.md](../security/index.md).
- Runs `podman` directly on native `ubuntu-latest` (`amd64`) and `ubuntu-24.04-arm` (`arm64`) runners — no emulation and no third-party container actions.
- Verifies `$TAG` matches `nhs-cli-v<version>` from `nhs-cli/Cargo.toml`.
- Refuses to overwrite an already-published `ghcr.io/nhs-rust/nhs:<version>` tag: both the `build` and `manifest` jobs check `podman manifest inspect "$image:$version"` and proceed only on a confirmed missing manifest. An existing tag or an inconclusive inspection stops the job. `bin/test-ci-local` exercises all three outcomes.
- Builds and smoke-tests each architecture image with `CONTAINER_ENGINE=podman bin/container build` and `CONTAINER_ENGINE=podman bin/container test`, pushes `$image:<version>-<arch>`, and attests build provenance with `actions/attest-build-provenance`.
- In the `manifest` job, assembles a multi-architecture manifest list from `amd64` and `arm64`, pushes it to `:$version`, and also updates `:latest` only when `$version` is the highest `nhs-cli-v*` git tag.

---

## 6. Verification

- `bin/ci-changes` classifies `Containerfile`, `.containerignore` and `.dockerignore` under `scripts=true, rust=false`, and `.github/workflows/container.yml` under `ci=true, rust=true, crates=all, scripts=true`.
- `bin/test-ci-local` verifies:
  - `Containerfile` `ARG RUST_TOOLCHAIN` matches `rust-toolchain.toml`, and `Cargo.toml` excludes `Containerfile`, `.containerignore` and `.dockerignore`.
  - `bin/container-engine` precedence (`CONTAINER_ENGINE`, then `podman`, then `docker`, else exit `1`).
  - Anonymous access to both image architectures using a simulated registry, including missing manifests, inconsistent platforms and damaged layers.
  - `bin/container build` and `bin/build-deb amd64` invocations against a fake `podman` shim.
  - A failed apt rebuild leaves the previous checkout intact after indexing, signing, key export or installation errors. The tests use temporary packages and stand-ins for Podman and GPG.
  - Both `build` and `manifest` jobs in `.github/workflows/container.yml` refuse an already-published version tag without building or pushing.
