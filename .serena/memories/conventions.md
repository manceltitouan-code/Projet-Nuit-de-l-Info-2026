# Conventions

- Dioxus 0.7 only: no `cx`, `Scope`, or `use_state`. Use `#[component]`, `use_signal`, `use_memo`, `use_context_provider`/`use_context`, `use_server_future`, `asset!("/assets/...")`, `document::Stylesheet`.
- `clippy.toml` forbids holding `GenerationalRef`, `GenerationalRefMut`, or `dioxus_signals::WriteLock` across `.await` points.
- Component props must be owned (`String`, `Vec<T>`, `&'static str`, `Copy` IDs, or `ReadOnlySignal<T>`) and implement `PartialEq + Clone`.
- Keep memory & binary size minimal: prefer static data (`&'static` / compile-time embedded or compact data files), pure lightweight SVG vectors over raster images, no unnecessary allocations or heavy crates.
- Keep events/exhibits/rooms modular and data-driven so new rooms/exhibits can be added by appending data without modifying UI components.
