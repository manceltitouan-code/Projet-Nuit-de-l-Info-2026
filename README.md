# Projet-Nuit-de-l-Info-2026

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

## Memory check (challenge 1)

```bash
# Replace with the built server binary or container
docker stats --no-stream
ps -o rss,cmd -C <server-binary>
```
