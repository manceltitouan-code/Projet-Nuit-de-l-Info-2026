# ==============================================================================
# Stage 1: Builder (Rust + static musl + Dioxus CLI + wasm-opt)
# ==============================================================================
FROM rust:1.100-slim AS builder

ARG DX_VERSION=0.7.10

WORKDIR /build

# Install musl toolchain (static linking), binaryen (wasm-opt), brotli, and strip
RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        ca-certificates \
        curl \
        musl-tools \
        binaryen \
        binutils \
        brotli \
        pkg-config \
    && rm -rf /var/lib/apt/lists/*

# Add wasm32 + native musl targets (supports x86_64 and aarch64)
RUN set -eux; \
    case "$(uname -m)" in \
        x86_64) MUSL_TARGET="x86_64-unknown-linux-musl" ;; \
        aarch64) MUSL_TARGET="aarch64-unknown-linux-musl" ;; \
        *) echo "Unsupported arch: $(uname -m)" >&2; exit 1 ;; \
    esac; \
    echo "${MUSL_TARGET}" > /tmp/musl_target; \
    rustup target add wasm32-unknown-unknown "${MUSL_TARGET}"

# Install prebuilt dioxus-cli (dx) via cargo-binstall
RUN set -eux; \
    curl -fsSL https://raw.githubusercontent.com/cargo-bins/cargo-binstall/main/install-from-binstall-release.sh | bash; \
    cargo binstall --no-confirm "dioxus-cli@${DX_VERSION}"

# Copy workspace manifests and source
COPY Cargo.toml Cargo.lock ./
COPY packages ./packages

# Static musl linking for server + smallest size optimization (without touching Cargo.toml)
ENV CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER=musl-gcc \
    CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_RUSTFLAGS="-C target-feature=+crt-static" \
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=musl-gcc \
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_RUSTFLAGS="-C target-feature=+crt-static" \
    CARGO_PROFILE_SERVER_RELEASE_OPT_LEVEL=z

# Build fullstack web app (WASM client + static musl server)
RUN set -eux; \
    MUSL_TARGET="$(cat /tmp/musl_target)"; \
    dx build --release --package web --locked --debug-symbols=false --fullstack \
        @client --platform web \
        @server --platform server --target "${MUSL_TARGET}" --features server

# Stage strictly the minimum runtime files: stripped static server (no UPX so Linux
# keeps .text/.rodata demand-paged via read-only mmap instead of anonymous RSS) +
# pre-compressed .br assets (served directly by dioxus-server with 0 compression RAM)
RUN set -eux; \
    mkdir -p /dist; \
    cp /build/target/dx/web/release/web/server /dist/server; \
    cp -r /build/target/dx/web/release/web/public /dist/public; \
    find /dist/public -type f \( -name '*.wasm' -o -name '*.js' -o -name '*.css' -o -name '*.svg' \) \
        -exec brotli -f -q 11 -k {} +; \
    strip --strip-all --remove-section=.comment --remove-section=.note /dist/server; \
    chmod 0555 /dist/server; \
    chmod -R a+rX /dist/public; \
    ! ldd /dist/server 2>&1 | grep -q "=>"

# ==============================================================================
# Stage 2: Runtime (FROM scratch — zero OS overhead, minimal RSS)
# ==============================================================================
FROM scratch AS runtime

WORKDIR /app

COPY --from=builder /dist /app

# Bind all interfaces in container & minimize tracing allocations in production.
# Runtime uses Tokio current_thread + capped blocking pool (configured in web/src/main.rs).
ENV IP=0.0.0.0 \
    PORT=8080 \
    RUST_LOG=warn

EXPOSE 8080

# Non-root numeric UID:GID (no /etc/passwd needed in scratch)
USER 65532:65532

ENTRYPOINT ["/app/server"]
