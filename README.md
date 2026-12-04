# Projet-Nuit-de-l-Info-2026

## Accéder au site web
L'application est disponible à l'url `193.38.250.45`

## Prerequisites

```bash
devenv shell          # reproducible environment (Rust, wasm32 target, dx)
dx --version
dx doctor             # diagnose missing tools / system deps
```

Without devenv: `cargo binstall dioxus-cli` (or `cargo install dioxus-cli`) and `rustup target add wasm32-unknown-unknown`.

## Run in development (hot reload)

```bash
# Web (WASM client + Axum server, fullstack)
dx serve --package web

# Native desktop
dx serve --package desktop

# Explicit platform flag if needed
dx serve --package web --platform web
dx serve --package desktop --platform desktop
```

Default web URL: `http://127.0.0.1:8080`.

## Run without hot reload

```bash
dx run --package web
dx run --package desktop
```

## Build (release)

```bash
# Web: server binary + optimized WASM/assets
dx build --release --package web

# Desktop
dx build --release --package desktop
```

## Bundle (shippable artifacts)

```bash
dx bundle --release --package web       # web + server bundle
dx bundle --release --package desktop   # native installer/bundle
```

## Checks and tooling

```bash
dx check                 # check RSX / project issues
dx fmt                   # format RSX
cargo fmt --all
cargo clippy --workspace --all-targets
cargo test --workspace
```

## Offline

```bash
dx build --release --package web --offline   # no network access
dx build --release --package web --frozen    # --locked + --offline
```

## Terminal client (challenge 4)

```bash
curl -sL --max-time 10 http://127.0.0.1:8080/        # plain-text version
curl -sL -H "Accept: text/html" http://127.0.0.1:8080/   # normal site
```

## Docker (challenges 1 & 2)

Multi-stage build (`rust:1.100-slim` → `scratch`) shipping only the stripped static musl server binary (`~2.96 MB`) and optimized WASM/assets (`~864 KB`):

```bash
# Build the image
docker build -t museum-ndi2026:latest .

# Run the container (offline, read-only rootfs, non-root, port 8080)
docker run --rm -p 8080:8080 --read-only museum-ndi2026:latest

# Optional: override Tokio worker threads or port
docker run --rm -p 3000:3000 -e PORT=3000 -e TOKIO_WORKER_THREADS=2 --read-only museum-ndi2026:latest

# Inspect image size
docker images museum-ndi2026:latest
```

## Memory check (challenge 1)

```bash
# Replace with the built server binary or container
docker stats --no-stream
ps -o rss,cmd -C <server-binary>
```
