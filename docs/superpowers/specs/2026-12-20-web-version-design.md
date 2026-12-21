# Web version and 4x4 support: design

## Why

The desktop app works for 3x3, but only people who install Python can use it. A public website reaches anyone with a browser. Next we want 4x4 (then 2x2). Later, a camera "coach" that checks each move as you go, which is what would set this project apart.

## Goals

- A public website that scans (later), checks and solves 3x3 and 4x4 cubes, with a modern UI and an animated 3D cube.
- Solving runs in the visitor's browser. No server does any work.
- Locked down: strict security headers, no third-party scripts, no app server to attack.
- Light: fast first load, nothing heavy downloaded until it's needed.

## Non-goals (for now)

- Accounts, saved solves, share links (anything that needs a backend).
- Live tracking of every turn, and hand tracking.
- 5x5 and bigger.

## Anti-goals

- A slow or janky page. A long solve must never freeze the UI.
- Sending camera images anywhere. Video never leaves the device.
- Two separate apps drifting apart: one solver core, one UI.

## Approaches considered

| | Solving on a server (axum) | Solving in the browser (Rust to WebAssembly) |
|---|---|---|
| Server load | grows with visitors; needs queues, timeouts, rate limits | none |
| Attack surface | an API that takes input and burns CPU | static files only |
| Privacy | cube data, maybe images, sent to us | everything stays on the device |
| Cost | a VPS sized for peak load | free static hosting |

Chosen: solving in the browser. A cache of solutions was also considered and dropped. With 4.3 × 10^19 positions (3x3) and 7.4 × 10^45 (4x4), repeated scrambles are vanishingly rare. The solver's own lookup tables, kept by the browser, give the speed a cache would.

For 4x4 we picked plan A: our own reduction solver (centres, then edges, then finish as a 3x3, with parity fixes). Plan B, an existing all-sizes solver with shorter solutions, may come later.

## Decisions

- **Repo layout:** one repo.
  - `solver/`: Rust crate, the cube model and solvers, built to WebAssembly with wasm-pack.
  - `web/`: Vue 3, TypeScript, Vite, three.js, pnpm.
  - `desktop/`: the existing Python app, moved here unchanged and still working.
- **3x3 solver:** our own two-phase (Kociemba) solver in Rust, not a dependency. We understand and test it, it builds to WebAssembly, and the web version carries no GPL code. Its lookup tables are built in the worker on first use and stored in the browser (IndexedDB) for later visits.
- **Threads:** the solver runs in a Web Worker, so the page stays responsive.
- **3D:** three.js used directly inside one Vue component. It redraws only while something moves.
- **Loading:** the camera and scanning code load only when the scan screen opens.
- **Hosting:** Cloudflare Pages. Its network absorbs DDoS traffic, and HTTPS (needed for the camera) is automatic.
- **Security:** a `_headers` file with a strict Content Security Policy (own origin only, plus `wasm-unsafe-eval` for WebAssembly), `Permissions-Policy: camera=(self)`, `frame-ancestors 'none'`, HSTS, `nosniff` and a strict referrer policy. Lockfiles committed, with `pnpm audit` and `cargo audit` before releases.
- **Cube model:** works for any size N. Stickers are U R F D L B faces, N×N each, read left to right and top to bottom as seen looking at that face (the same layout as the desktop app for N=3). Moves use standard notation: `R`, `R'`, `R2` for outer layers, `Rw` for the outer two layers, and `r` for the inner slice next to `R`.

## Build order

Each step ends with something working that can be committed.

1. Restructure the repo. The Python app moves to `desktop/` and its tests still pass.
2. Rust crate: N×N cube model, moves, 3x3 validity checks, two-phase 3x3 solver, tested against the Python version.
3. Web app: enter colours by hand, check them, solve, and follow the moves in 3D. Security headers. Builds as a static site.
4. 4x4 reduction solver, wired into the web app.
5. Camera scanning on the web (sticker finder in Rust), 3x3 then 4x4.
6. Later: 2x2, the move-checking coach, Tauri desktop app.

## Targets

- 3x3: about 20 to 22 moves; a solve under 100 ms once the tables are ready; tables ready in under 3 s on first visit on a mid-range laptop.
- 4x4: every solution verified by replaying it; about 150 moves or fewer; under 2 s.
- First page load (without the camera code) under about 300 KB compressed, excluding the solver's WebAssembly.

## Left to the builder

- Internals of the 4x4 stages: centre-solving search, edge-pairing method, parity algorithms.
- Exact Vue component structure and styling, keeping the dark look of the desktop app.

## Open (owner's call)

- Licence for the repo. The desktop app depends on `kociemba` (GPL), so the whole repo is safest under GPL-3.0 unless the desktop app changes.
