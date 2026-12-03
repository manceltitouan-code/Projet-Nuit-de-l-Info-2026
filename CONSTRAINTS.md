# NDI 2026 – Museum of Humanity (2006–2046): Project Constraints

## 1. Context
- Event: Nuit de l'Info 2026 (20th edition). Three challenges are layered on one national subject.
- Deliverable: a museum of humanity's achievements, 2006–2046. It covers inventions, discoveries, innovations and human adventures (mad scientists, Concours Lépine inventors, passionate collectives, happy accidents).
- Format: guided tours, themed rooms, odd collections, permanent and temporary exhibitions.
- Audience: open to everyone and accessible to the widest audience. The museum should inspire people to build the future.
- Narrative: "memories of the future are fading, time is short". Use it as the framing device.
- Tone: creative, fun, convivial. The UI should be exceptional.
- 2006–2026 is the past and 2027–2046 is fiction/prospective. Make the distinction visible in the UI.

## 2. Stack (fixed)
- Rust only. Single Cargo workspace, single repo, with backend and frontend in it.
- Frontend: Dioxus (fullstack). Backend: Axum, using Dioxus's Axum integration and server functions.
- Targets: web (WASM + SSR) and native desktop (Dioxus desktop). Both come from the same codebase.
- Shared crate for domain types and serde DTOs (exhibits, rooms, eras, quiz, state).
- Content (exhibits, rooms, quiz, translations) lives in data files (RON/JSON), separate from rendering. The web, native and terminal views all read the same data.
- Reproducible build: Nix flake preferred.
- Open-source dependencies only.

## 3. Challenge 1 – Memory (≤ 300 MB)
- The whole app must use at most 300 MB of RAM while the site is being visited. This is a hard limit at all times, under load.
- The jury evaluates the techniques used to reduce memory, so document them in the README.
- Server:
  - No heavy DB. Use in-memory data or SQLite.
  - Bounded caches, no unbounded per-session state.
  - Release profile: `opt-level="z"` or `s`, `lto`, `codegen-units=1`, `panic="abort"`, `strip`.
  - Cap tokio worker threads.
- Client:
  - Lazy-load assets per room/era, and use route-based WASM splitting.
  - Compressed images (WebP/AVIF), no autoplay video.
  - Any WebGL/canvas effect must have a bounded memory footprint.
- Measure and report RAM (e.g. `docker stats`) in the README. Test under concurrent visitors.

## 4. Challenge 2 – Docker image (smallest possible)
- The image must contain the real project, not an empty image.
- Size is checked locally as on-disk size.
- No internet access during testing. The image must run fully offline:
  - No CDN, no remote fonts, no external APIs and no runtime downloads.
  - No `curl`/network dependency in the entrypoint.
  - All assets are bundled.
- Build:
  - Multi-stage build with a static binary (musl) in `scratch` or distroless.
  - Ship only the server binary and the built WASM/assets. No toolchain, no source.
  - Compress assets (brotli/gzip pre-compressed, minified WASM with `wasm-opt`).
  - Optimise images and drop unused fonts.
- Document the final image size and the techniques used.

## 5. Challenge 3 – "Channel Tunnel" mode (35 min, unstable connection)
- The app must keep working with the connection cut or heavily degraded for several minutes.
- Offline:
  - PWA with a Service Worker that precaches the shell, WASM, data and assets.
  - Local persistence (IndexedDB/localStorage) for state.
  - Queue writes and sync them when the connection returns.
  - Essential museum features (browse rooms, read exhibits) must work offline.
- A "Channel Tunnel" mode that is clearly visible and triggerable (button, or a timeline simulation) reacts to these events:
  - 🌊 Swell: slight screen shake. Honour `prefers-reduced-motion`.
  - 🌑 Tunnel: switch to dark mode.
  - 🇬🇧 British control: UI switches to English.
  - 🇫🇷 Back in France: UI returns to French.
  - 🎲 Family break: an offline activity such as a quiz, mini-game, treasure hunt or bilingual challenge. It should relate to the museum content and suit families.
- The app must be bilingual FR/EN, with all strings in i18n files.
- Show clear status messages for connection state and mode changes, so users understand them instantly.
- Evaluation criteria:
  - Originality and playfulness.
  - Quality of offline/degraded mode.
  - Value of the activity for families.
  - Message clarity.
  - Speed of user comprehension.
  - Integration with the main project.
- Deliverables: site URL, GitHub repo link, and a short README section on ergonomics, accessibility and degraded-mode handling.

## 6. Challenge 4 – Terminal version (curl)
- The same app and the same data serve a different client. This is not a second project.
- Official test command: `curl -sL --max-time 10 https://<site>`.
- Content negotiation in an Axum layer, placed before the Dioxus router:
  - Detect the client with the `User-Agent` header (curl) and `Accept`. Curl does not announce `text/html`.
  - Browsers always get the normal site.
  - Terminal clients get `Content-Type: text/plain; charset=utf-8`.
- Hosting needs a server-side function. Static hosting is not enough.
- Terminal rendering:
  - 80 columns max, UTF-8, ANSI colours allowed.
  - Each command answers in under 10 seconds. Endless animations are cut at 10 s.
  - No authentication on any screen.
  - No shocking content.
  - Test with real curl from another network (on Windows, `curl.exe`).
- Tiers:
  1. **Home (eliminatory)**: `GET /` returns plain text with no HTML tags. It shows the app name, its purpose in 3 lines, and the list of available commands.
  2. **Journey (6 pts)**: at least 3 screens reachable by path, with real content and clear navigation (e.g. `/rooms`, `/room/<id>`, `/timeline`, `/quiz`).
  3. **Interaction (6 pts)**: at least one action that changes state, e.g. `curl -d "answer=b" https://<site>/quiz/2`. The effect must be visible on both the terminal and the web (shared server state, e.g. visitor book, votes, quiz scores).
  4. **Flair (6 pts)**: colours, tables, ASCII art, animation.
  5. **Link to the subject (2 pts)**: the terminal version serves the museum's purpose.
- Tie-break: readability at 80 columns.
- The jury first reads a recorded copy where only colours are rendered, so the static screen must look good. Animations are watched live only for the top 10 teams.

## 7. Cross-cutting requirements
- The site stays online until Friday 11 December 2026.
- Accessibility: keyboard navigation, contrast, ARIA/semantic HTML, `prefers-reduced-motion`, `prefers-color-scheme`.
- Responsive design and fast first load.
- Performance and low memory take priority over visual effects. Visual effects must degrade gracefully.
- Every claim about the future (2027–2046) is labelled as fiction or prospective.

## 8. Deliverables
- Public GitHub repo with a README that covers:
  - Architecture and stack choices.
  - Memory techniques and measured RAM.
  - Docker size techniques and measured size.
  - Offline/degraded mode, ergonomics and accessibility.
  - Build and run instructions, including offline.
- Site URL.
- Challenge 4 submission on the platform before the end of the Night:
  - Root URL of the app.
  - Three curl commands to try, in the order the jury should run them.
  - Team name and a contact address for the prize.
- If the official command does not return text on the root, challenge 4 is not evaluated.
