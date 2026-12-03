# Project Core

Nuit de l'Info 2026: "Le Musée des Réussites de l'Humanité (2006–2046)".

## Workspace Map
- `packages/api`: shared domain types, data, and fullstack server functions (`dioxus` `fullstack` / `server`).
- `packages/ui`: shared Dioxus UI components, styles, and vector assets used by both web and desktop.
- `packages/web`: web target (WASM + Axum SSR, `Dioxus.toml` sets `wasm_opt.level = "z"`).
- `packages/desktop`: native desktop target (Dioxus desktop webview).

## Project Invariants
- Hard constraints in `CONSTRAINTS.md`: <= 300 MB RAM, minimal Docker image (offline-only, no remote CDN/fonts/APIs), Channel Tunnel offline/bilingual mode, and `curl` plain-text terminal rendering from the same app/data.
- 2006–2026 = past; 2027–2046 = fiction/prospective (must be visibly distinguished).
- Content (rooms, exhibits, tours, i18n) separated from rendering so web, desktop, and terminal share one source of truth.

## References
- Toolchain, Dioxus 0.7.1, profiles, Nix/devenv: `mem:tech_stack`
- Dev, build, bundle, curl, and RAM check commands: `mem:suggested_commands`
- Code style, Dioxus 0.7 API rules, clippy invariants: `mem:conventions`
- Verification checklist before completing tasks: `mem:task_completion`
