# Tech Stack

- Language: Rust (edition 2021, stable toolchain + `wasm32-unknown-unknown` target).
- Framework: Dioxus `0.7.1` fullstack (web WASM+SSR, desktop webview, Axum server functions).
- Environment: `devenv.nix` (Nix) providing `dioxus-cli` (`dx`), `wasm-bindgen-cli`, `binaryen` (`wasm-opt`), `webkitgtk_4_1`, `gtk3`, `libsoup_3`.
- Profiles in root `Cargo.toml`:
  - `dev`: fast incremental, `debug = "line-tables-only"`, `opt-level = 2` for deps.
  - `release`: `opt-level = "z"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = "symbols"`.
  - `wasm-release`: inherits `release` with `strip = "none"` (required for `wasm-bindgen`).
  - `server-release` / `desktop-release`: `opt-level = "s"`, `strip = "symbols"`.
- Zero remote runtime assets: all CSS, SVGs, fonts, and data must be bundled locally.
