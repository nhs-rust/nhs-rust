# Build a minimal static non-root OCI image for the `nhs` command (nhs-cli).
# See spec/containerization-with-podman/index.md.

ARG RUST_BASE_IMAGE=docker.io/library/rust:slim-bookworm
ARG RUST_TOOLCHAIN=1.101.0

FROM ${RUST_BASE_IMAGE} AS builder

ARG RUST_TOOLCHAIN
ENV RUSTUP_TOOLCHAIN=${RUST_TOOLCHAIN}

WORKDIR /src

# Ensure the pinned Rust toolchain and static musl target are installed in a cached
# layer (official rust images on Docker Hub can lag behind new rustup releases).
RUN set -eu; \
    case "$(uname -m)" in \
      x86_64) triple=x86_64-unknown-linux-musl ;; \
      aarch64|arm64) triple=aarch64-unknown-linux-musl ;; \
      *) echo "unsupported architecture: $(uname -m)" >&2; exit 1 ;; \
    esac; \
    rustup toolchain install "$RUST_TOOLCHAIN" --profile minimal --no-self-update --target "$triple"; \
    rustc --version | grep -Fq "rustc $RUST_TOOLCHAIN "; \
    printf '%s\n' "$triple" > /tmp/rust-target

COPY . .

RUN set -eu; \
    triple=$(cat /tmp/rust-target); \
    cargo build --locked --release --package nhs-cli --target "$triple"; \
    bin="target/$triple/release/nhs"; \
    strip "$bin"; \
    "$bin" --version; \
    install -d -m 0755 /rootfs/usr/local/bin /rootfs/etc /rootfs/usr/share/doc/nhs; \
    install -d -m 1777 /rootfs/tmp /rootfs/data; \
    chown 65532:65532 /rootfs/data; \
    install -m 0755 "$bin" /rootfs/usr/local/bin/nhs; \
    install -m 0644 LICENSE.md /rootfs/usr/share/doc/nhs/LICENSE.md; \
    install -m 0644 nhs-cli/README.md /rootfs/usr/share/doc/nhs/README.md; \
    install -m 0644 Cargo.lock /rootfs/usr/share/doc/nhs/Cargo.lock; \
    printf 'nonroot:x:65532:65532:nonroot:/data:/sbin/nologin\n' > /rootfs/etc/passwd; \
    printf 'nonroot:x:65532:\n' > /rootfs/etc/group

FROM scratch

ARG VERSION=0.2.6
ARG REVISION=unknown

LABEL org.opencontainers.image.title="nhs" \
      org.opencontainers.image.description="Command-line interface for NHS England data (nhs fake, nhs ods)" \
      org.opencontainers.image.url="https://nhs-rust.github.io/" \
      org.opencontainers.image.source="https://github.com/nhs-rust/nhs-rust" \
      org.opencontainers.image.documentation="https://docs.rs/nhs-cli" \
      org.opencontainers.image.licenses="MIT OR Apache-2.0 OR GPL-2.0 OR GPL-3.0 OR BSD-3-Clause" \
      org.opencontainers.image.version="${VERSION}" \
      org.opencontainers.image.revision="${REVISION}"

COPY --from=builder /rootfs/ /

ENV HOME=/data \
    TMPDIR=/tmp \
    PATH=/usr/local/bin

WORKDIR /data
USER 65532:65532
ENTRYPOINT ["/usr/local/bin/nhs"]
