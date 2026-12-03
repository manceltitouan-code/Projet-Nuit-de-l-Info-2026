# Task Completion

Before considering a coding task done, run:
1. `cargo fmt --all -- --check` (and `dx fmt` if RSX was edited)
2. `cargo clippy --workspace --all-targets`
3. `cargo test --workspace`
4. `cargo check --workspace --features web/web` / `cargo check --workspace` (or `dx check` / `dx build --package web` if `dx` is available)
5. Verify no broken asset links or remote URLs remain.
