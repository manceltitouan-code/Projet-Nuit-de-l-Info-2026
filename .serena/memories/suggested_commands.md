# Suggested Commands

- Enter shell: `devenv shell`
- Serve web (WASM + SSR): `dx serve --package web` (default `http://127.0.0.1:8080`)
- Serve desktop: `dx serve --package desktop`
- Release build (web / desktop): `dx build --release --package web` / `dx build --release --package desktop`
- Offline build: `dx build --release --package web --offline` (or `--frozen`)
- Checks: `dx check`, `cargo clippy --workspace --all-targets`, `cargo test --workspace`
- Format: `dx fmt` and `cargo fmt --all`
- Terminal client check: `curl -sL --max-time 10 http://127.0.0.1:8080/`
- RAM check: `ps -o rss,cmd -C <server-binary>` or `docker stats --no-stream`
