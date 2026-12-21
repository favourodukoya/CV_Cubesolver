# Web Milestone 1 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A static website where you enter a 3x3 cube's colours, check them, and follow an animated 3D solution, with solving done in the browser by our own Rust solver.

**Architecture:** A Rust crate (`solver/`) holds an N×N cube model and a two-phase 3x3 solver, compiled to WebAssembly and run in a Web Worker. A Vue 3 app (`web/`) talks to the worker through a small promise-based client and draws the cube with three.js. The Python desktop app moves to `desktop/` unchanged.

**Tech Stack:** Rust 1.99 + wasm-bindgen + wasm-pack; Vue 3, TypeScript, Vite, three.js, Vitest, pnpm; Python 3.12 (desktop, fixtures).

**Spec:** `docs/superpowers/specs/2026-12-20-web-version-design.md`

## Global Constraints

- Solving runs in the browser, in a Web Worker. No server code.
- No third-party scripts, fonts or trackers at runtime. Everything is served from our own origin.
- Sticker string format: faces in order U R F D L B, N×N stickers each, row by row as seen looking at that face; each character is the face letter whose centre colour it has. `?` means unknown. Same layout as the desktop app for N=3.
- Move notation: `R`, `R'`, `R2` (outer layer); `Rw` (outer two layers); `r` (second layer only). Clockwise is as seen looking at that face.
- 3x3 targets: about 20 to 22 moves; under 100 ms per solve once tables exist; tables ready under 3 s on first visit.
- Every solution is replayed and checked before it is shown.
- No `std::time` in Rust code that runs in WebAssembly (it panics on `wasm32-unknown-unknown`). Limit searches by node count.

## Review Focus

- Incomplete or impossible colours (`?` left, wrong counts, twisted corner): the app explains the problem in plain words and never hangs or crashes. Tests in Tasks 3 and 6.
- Pressing Solve before the solver's tables are ready: the button shows "Preparing solver..." and the page stays responsive. Test in Task 5.
- A hard scramble where the search hits its node limit: a valid, perhaps longer, solution still comes back. Test in Task 4.
- An already-solved cube: "No moves needed", not an empty or broken player. Tests in Tasks 4 and 6.
- A browser without WebGL: the solve screen falls back to the flat net and the move list still works. Test in Task 6.

---

### Task 1: Move the desktop app into `desktop/`

**Files:**
- Move: `cube_solver/`, `tests/`, `scripts/`, `pytest.ini`, `requirements.txt`, `requirements-dev.txt` to `desktop/`
- Modify: `desktop/scripts/make_readme_images.py` (OUTPUT becomes the repo's `docs/images`)
- Modify: `README.md` (run commands from `desktop/`)

- [ ] **Step 1:** `git mv` the files listed above into `desktop/`.
- [ ] **Step 2:** In `make_readme_images.py`, set `OUTPUT = Path(__file__).resolve().parents[2] / "docs" / "images"`.
- [ ] **Step 3:** Run `cd desktop; ..\venv\Scripts\python -m pytest -q` from the repo root. Expected: 55 passed.
- [ ] **Step 4:** Run `..\venv\Scripts\python -m scripts.make_readme_images` from `desktop/`. Expected: four PNGs rewritten in `docs/images/`.
- [ ] **Step 5:** Update README commands to `cd desktop` first. Commit.

### Task 2: Rust crate with the N×N cube model

**Files:**
- Create: `solver/Cargo.toml` (crate `cubesolver`, `crate-type = ["cdylib", "rlib"]`, deps `wasm-bindgen`, `serde`, `serde_json` dev-dep)
- Create: `solver/src/lib.rs`, `solver/src/cube.rs`, `solver/src/notation.rs`
- Create: `desktop/scripts/make_solver_fixtures.py` → writes `solver/tests/fixtures/scrambles3.json`
- Test: `solver/tests/cube.rs`

**Interfaces:**
- Produces: `cube::Cube { n: usize, stickers: Vec<u8> }`, `Cube::solved(n) -> Cube`, `Cube::parse(n, &str) -> Result<Cube, String>`, `Cube::to_string() -> String`, `Cube::apply(&mut self, &Move)`, `cube::layout(n) -> Vec<([i32; 3], [i32; 3])>` (doubled-coordinate position and normal per sticker).
- Produces: `notation::Move { face: Face, layers: (u8, u8), turns: u8 }`, `notation::parse_moves(&str, n) -> Result<Vec<Move>, String>`, `notation::format_moves(&[Move]) -> String`, `Move::inverse()`.

Geometry (doubled coordinates so N=4 stays integer): `k(i) = 2*i - (N-1)`. Sticker positions at row r, col c: U `(k(c), N, k(r))`, R `(N, -k(r), -k(c))`, F `(k(c), -k(r), N)`, D `(k(c), -N, -k(r))`, L `(-N, -k(r), k(c))`, B `(-k(c), -k(r), -N)`. A sticker is in layer L (1 = outermost) of face f when `v = dot(pos, normal_f)` satisfies `v == N` (L=1) or `(N - 1 - v) / 2 + 1 == L`. A clockwise quarter turn maps `v -> v × n + n·(n·v)` on positions and normals (same rule as `desktop/cube_solver/cube.py`).

- [ ] **Step 1: Fixture script.** `make_solver_fixtures.py` writes 200 entries `{"scramble": "R U2 F' ...", "state": "<54 chars>"}` using the desktop `apply_moves`, plus 100 `{"state", "problem"}` entries (valid scrambles and single swaps/twists/flips) with the desktop `find_problem` result (string or null). Fixed seed 2026.
- [ ] **Step 2: Failing tests** in `solver/tests/cube.rs`:
  - `four_quarter_turns_are_identity`: for n in 2..=5 and every face and every legal layer range, applying a move 4 times returns the start.
  - `matches_desktop_moves`: for each fixture, `Cube::solved(3)` with `parse_moves(scramble)` applied equals `state`.
  - `wide_is_outer_plus_inner`: on n=4, `Rw` equals `R` then `r`.
  - `inverse_undoes`: a 30-move random sequence followed by its inverse returns solved, n in 2..=5.
  - `parse_rejects_garbage`: `parse_moves("R X", 3)` is `Err` naming `X`; `Cube::parse(3, "UUU")` is `Err`.
- [ ] **Step 3:** Run `cargo test` in `solver/`. Expected: compile errors / failures.
- [ ] **Step 4:** Implement `cube.rs` and `notation.rs`. Precompute each move's sticker permutation once per (n, face, layers) and cache it.
- [ ] **Step 5:** Run `cargo test`. Expected: all pass. Commit.

### Task 3: 3x3 validity checks

**Files:**
- Create: `solver/src/three/mod.rs`, `solver/src/three/cubie.rs`
- Test: `solver/tests/validity.rs`

**Interfaces:**
- Produces: `three::cubie::CubieCube { cp: [u8; 8], co: [u8; 8], ep: [u8; 12], eo: [u8; 12] }` in Kociemba's standard piece order (corners URF UFL ULB UBR DFR DLF DBL DRB; edges UR UF UL UB DR DF DL DB FR FL BL BR), `CubieCube::from_facelets(&str) -> Result<CubieCube, Problem>`, `CubieCube::multiply`, and the 6 basic move cubes.
- Produces: `three::find_problem(&str) -> Option<String>`, with exactly the desktop wording: "Every colour must appear exactly 9 times.", "The centre stickers are not in the expected places.", "At least one corner has a colour combination that does not exist.", "At least one edge has a colour combination that does not exist.", "One corner is twisted in place.", "One edge is flipped in place.", "Two pieces are swapped." Unknown `?` stickers count as missing colours (first message).

- [ ] **Step 1: Failing tests:** `agrees_with_desktop` (every problem fixture gives the same `Option<String>`), `question_marks_are_reported`, `cubie_moves_match_facelet_moves` (for each fixture, `from_facelets(state)` equals the solved cubie cube multiplied by the scramble's move cubes).
- [ ] **Step 2:** Run, expect failures. **Step 3:** Implement. **Step 4:** Run, expect pass. **Step 5:** Commit.

### Task 4: Two-phase 3x3 solver

**Files:**
- Create: `solver/src/three/coord.rs` (coordinates and move tables), `solver/src/three/prune.rs` (pruning tables), `solver/src/three/search.rs`
- Test: `solver/tests/solve3.rs`; bench: `solver/examples/bench3.rs`

**Interfaces:**
- Produces: `three::Tables::new() -> Tables` (builds everything once), `three::solve(&Tables, &str, SolveOptions) -> Result<Vec<Move>, String>`, `SolveOptions { target_length: u8 /* 20 */, max_nodes: u64 /* 2_000_000 */ }`.

Coordinates: phase 1 twist (2187), flip (2048), UD-slice position (495); phase 2 corner permutation (40320), U/D edge permutation (40320), slice permutation (24). Pruning: phase 1 `max(twist×slice, flip×slice)`; phase 2 `max(cperm×sliceperm, eperm×sliceperm)`, 4-bit entries. Search: IDA* on phase 1 with increasing depth; for each phase-1 solution that does not end in a phase-2 move, run phase 2 with the depth budget `best_so_far - 1 - phase1_len`. Stop when a solution of `target_length` or less is found or `max_nodes` is spent. The first complete solution found is always kept, so a hard cube returns a longer answer, never an error.

- [ ] **Step 1: Failing tests:** `solves_all_fixtures` (replay gives solved), `average_length_at_most_22` over the 200 fixtures, `solved_cube_needs_no_moves`, `node_limit_still_returns_a_solution` (`max_nodes: 1_000` on 20 fixtures: every result replays to solved), `impossible_cube_is_an_error` (message equals `find_problem`).
- [ ] **Step 2:** Run, expect failures. **Step 3:** Implement. **Step 4:** Run `cargo test --release`, expect pass.
- [ ] **Step 5:** `cargo run --release --example bench3` prints table build time and mean/max solve time. Expected: tables under 1.5 s native, mean solve under 20 ms. If tables take over 1.5 s in the browser (Task 5), store them in IndexedDB as the spec says; otherwise building them on each visit is simpler and stays. Commit.

### Task 5: WebAssembly bindings and the worker client

**Files:**
- Modify: `solver/src/lib.rs` (wasm-bindgen exports)
- Create: `web/` Vite + Vue + TS project (pnpm), `web/src/solver/worker.ts`, `web/src/solver/client.ts`, `web/src/solver/types.ts`
- Test: `web/src/solver/client.test.ts` (Vitest, Node, loads the wasm with `initSync`)

**Interfaces:**
- Produces (wasm): `prepare()` builds the tables; `check(n: number, state: string): string | undefined`; `solve(n: number, state: string): string` returning JSON `{ "moves": string[], "states": string[] }` where `states[0]` is the input and `states[i+1]` is after move i, or throws `Error(message)`; `layout(n: number): Int32Array` (6 numbers per sticker: position xyz, normal xyz).
- Produces (TS): `class SolverClient { ready: Promise<void>; check(n, state): Promise<string | null>; solve(n, state): Promise<Solution>; layout(n): Promise<Int32Array> }`, `type Solution = { moves: string[]; states: string[] }`.

- [ ] **Step 1:** `rustup target add wasm32-unknown-unknown`; `wasm-pack build solver --target web --out-dir ../web/src/solver/pkg`.
- [ ] **Step 2: Failing tests** in `client.test.ts` (calling the wasm module directly): solves a fixture and the last state is solved; `check` returns the twisted-corner message; `solve` of a `?` state throws "Every colour must appear exactly 9 times."; `layout(3)` has 54×6 numbers.
- [ ] **Step 3:** Implement exports, worker (calls `prepare()` once on start, then answers `{id, kind, args}` messages) and client (one worker, promise per request id).
- [ ] **Step 4:** `pnpm vitest run`. Expected: pass.
- [ ] **Step 5:** Commit.

### Task 6: The web app screens

**Files:**
- Create: `web/src/App.vue`, `web/src/components/CubeNet.vue`, `web/src/components/ColorPalette.vue`, `web/src/components/Cube3D.vue`, `web/src/components/MovePlayer.vue`, `web/src/lib/moves.ts`, `web/src/lib/colors.ts`, `web/src/style.css`
- Test: `web/src/lib/moves.test.ts`, `web/src/components/*.test.ts` (Vitest + @vue/test-utils, jsdom)

**Interfaces:**
- Consumes: `SolverClient`, `Solution` (Task 5).
- Produces: `describeMove(move: string): string` (same wording as the desktop app: "Turn the right layer a quarter turn clockwise, as if looking straight at it." etc., plus wide/inner: "Turn the right two layers..." and "Turn the inner layer next to the right..."), `DEFAULT_NAMES` (U white, R red, F green, D yellow, L orange, B blue).

Screens: **Enter** (net of `?` with centres set, palette with counts `n/9`, Solve disabled until all counts are 9, "Reset" button) → **Solve** (3D cube, move chips, Back / Play / Next, arrow keys and Space, "Hold with white on top and green in front"). An impossible cube stays on Enter and shows the `check` message. While the worker is still preparing, Solve shows "Preparing solver..." and is disabled.

- [ ] **Step 1: Failing tests:** `describeMove` for `R`, `R'`, `R2`, `Rw`, `r'`; `CubeNet` emits the sticker index when clicked and refuses centres; Enter screen keeps Solve disabled with one `?`; solved input shows "No moves needed"; `Cube3D` with WebGL unavailable renders the fallback net (mock `getContext` returning null); Solve button shows "Preparing solver..." until `ready` resolves.
- [ ] **Step 2:** Run, expect failures. **Step 3:** Implement. Cube3D: one `WebGLRenderer`, cubie meshes positioned from `layout(n)`, turning layer grouped under a pivot, `requestAnimationFrame` only while animating or dragging.
- [ ] **Step 4:** `pnpm vitest run` and `pnpm build`. Expected: pass; `dist/` built.
- [ ] **Step 5:** Open `pnpm preview` in a browser, enter a scrambled cube, solve, step through all moves to solved. Screenshot to `docs/images/web-solve.png`. Commit.

### Task 7: Security headers, hosting and README

**Files:**
- Create: `web/public/_headers`
- Modify: `README.md`, `.gitignore` (`web/node_modules`, `web/dist`, `solver/target`, `web/src/solver/pkg`)

`_headers` for `/*`:
```
Content-Security-Policy: default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; worker-src 'self'; style-src 'self'; img-src 'self' data: blob:; media-src 'self' blob:; connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'
Permissions-Policy: camera=(self), microphone=(), geolocation=()
Strict-Transport-Security: max-age=63072000; includeSubDomains; preload
X-Content-Type-Options: nosniff
Referrer-Policy: no-referrer
Cross-Origin-Opener-Policy: same-origin
```

- [ ] **Step 1:** Add `_headers`; `pnpm build`; check `dist/_headers` exists and `dist/index.html` has no inline `<script>` or `<style>` (the CSP would block them).
- [ ] **Step 2:** Serve `dist/` with the headers applied (`pnpm preview` plus a Vite preview header config) and solve a cube in the browser with the console open. Expected: no CSP errors.
- [ ] **Step 3:** README: what the web version is, how to build (`wasm-pack build ...`, `pnpm install`, `pnpm build`), Cloudflare Pages settings (root `web`, build command, output `dist`), and the desktop app section. Commit.
