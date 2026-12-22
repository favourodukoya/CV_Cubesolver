# Web Camera Scanning Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Scan a 3x3 with the webcam on the website, one side at a time, and land on the colour-entry screen with every sticker filled in and the doubtful ones outlined.

**Architecture:** Camera frames are drawn small (320 px wide) onto a canvas, and their pixels go to the solver worker. A new Rust module `solver/src/scan/` finds the cube, reads its colours, names them, and repairs sideways scans and a wrong turn direction. The scanning logic is the same as the desktop app's, but the cube finder is rewritten without OpenCV. The site gets a scan screen.

**Tech Stack:** Rust (existing crate), Vue/TypeScript, `getUserMedia`.

**Spec:** `docs/superpowers/specs/2026-12-20-web-version-design.md` (build order step 5)

## Global Constraints

- Video never leaves the device. Frames go only to our own worker.
- No OpenCV or other new runtime dependency. The scanner adds only a little to the WebAssembly download.
- Scan order and wording as in the desktop app: front, right, back, left (a quarter turn clockwise seen from above each time), then top (front facing the floor), then bottom (front facing the ceiling).
- The preview is shown unmirrored, as the camera sees it, so the rings sit on the stickers they read.
- Colour names come from the scan (whichever colour is in the middle of each side). Hand entry and 4x4 keep white top, green front.

## Review Focus

- No camera, or permission refused: a plain message and a way back to entering colours by hand. Test in Task 5.
- No cube in view: the dashed guide rings read the middle of the picture instead, and capturing still works. Test in Task 1.
- The same side captured twice: a warning that suggests undo. Test in Task 5.
- Leaving the scan screen: the camera light goes off (every track stopped). Test in Task 5.
- A side held sideways, or the cube turned the wrong way: fixed when the answer is certain, and said so. When it isn't certain, the person is asked to check. Test in Task 3.

---

### Task 1: Finding the cube in a frame

**Files:** Create `solver/src/scan/mod.rs`, `solver/src/scan/find.rs`; test helper `solver/tests/common/draw.rs` (draws a face like the desktop tests' `render_face`); test `solver/tests/scan_find.rs`.

**Interfaces:** `scan::FaceReading { centres: Vec<[f32; 2]>, pitch: f32, colours: Vec<[u8; 3]>, detected: bool }`; `scan::find::read_face(rgba: &[u8], width: usize, height: usize, n: usize) -> FaceReading` (tries `detect_face`, falls back to `read_guide`).

How it works: threshold the brightest channel with Otsu's method, so the dark plastic separates from the stickers. Group bright pixels into patches (4-connected), and keep patches that are square-sized and evenly filled (equal spread in every direction, and spread matching their area). Then fit the n×n grid: take the axes from the nearest similar neighbour and reuse the desktop's window search (at least ⅔ of stickers seen, spanning every row and column, least-squares fit, error under 0.2 of a sticker). Each colour is the per-channel median of a patch 0.22 of a sticker wide.

- [ ] Failing tests: a face tilted -12°, 0°, 7° and 15° is found, with the middle sticker within 3 px of the picture centre; sticker sizes 130, 200, 300 and 400 px (on 640×480) give a pitch within 5%; a plain grey frame is not detected but still gives 9 colours from the guide; colours read back within 30 of the drawn ones.
- [ ] Implement, test.

### Task 2: Naming the colours

**Files:** Create `solver/src/scan/colours.rs`, `solver/src/scan/assign.rs` (Hungarian method); test `solver/tests/scan_colours.rs`.

**Interfaces:** `classify(samples: &[[u8; 3]; 54]) -> Classification { state: String, names: [&'static str; 6], confidence: [f32; 54] }`; `assign::best_assignment(cost: &[Vec<f64>]) -> Vec<usize>`.

Same method as `desktop/cube_solver/colors.py`: Lab with brightness weighted 0.4, centres as references, each colour used exactly 9 times, five rounds of refining the references from their nine stickers (median), confidence = (runner-up − own) / (runner-up + own), centre names matched to the palette one-to-one.

- [ ] Failing tests: Hungarian matches brute force on 50 random 6×6 matrices; five scrambles × four lights (neutral, warm lamp, cool daylight, dim) drawn, found and classified give exactly the scrambled state and the standard names.
- [ ] Implement, test.

### Task 3: Fixing scanning mistakes

**Files:** Create `solver/src/scan/repair.rs`; test `solver/tests/scan_repair.rs`.

**Interfaces:** `repair(state: &str) -> Result<Repaired, String>`, `Repaired { state: String, fixed: Option<&'static str> }`, with fixed messages "A side was scanned sideways and has been corrected." and "The cube was turned the other way while scanning. That has been corrected."

Ports `repair_rotations` (fewest rotated sides among the 4096 options; more than one answer is an error asking for a rescan) and `undo_wrong_turn` from `desktop/cube_solver/solver.py`. A cube that is already possible comes back unchanged.

- [ ] Failing tests: one side rotated on 12 scrambles is fixed or reports "more than one"; the wrong-turn scan is fixed; a valid cube is unchanged.
- [ ] Implement, test.

### Task 4: WebAssembly and worker

**Files:** Modify `solver/src/lib.rs`, `web/src/solver/{client,worker}.ts`; test `web/src/solver/wasm.test.ts`.

**Interfaces:** wasm `read_face(n, rgba: &[u8], width, height) -> String` (JSON `{centres, pitch, colours, detected}`), `classify(samples: &[u8]) -> String` (JSON `{state, names, doubtful}`, doubtful = confidence < 0.25), `repair(state) -> String` (JSON `{state, fixed}` or throws). Client: `readFace(n, pixels: ImageData)` (transfers the buffer), `classify(samples)`, `repair(state)`.

- [ ] Failing tests: `read_face` on a blank frame reports `detected: false` and 9 colours; `classify` of a solved cube's samples gives the solved state; `repair` of a cube with the top scanned sideways fixes it.
- [ ] Implement, test.

### Task 5: Scan screen

**Files:** Create `web/src/components/ScanView.vue`, `web/src/lib/camera.ts`; modify `web/src/App.vue`, `web/src/components/CubeNet.vue` (`doubtful` outline); tests `web/src/components/ScanView.test.ts`, `web/src/App.test.ts`.

**Interfaces:** `camera.ts`: `openCamera(deviceId?) -> Promise<MediaStream>`, `listCameras() -> Promise<{id, label}[]>`, `stopCamera(stream)`. ScanView emits `done(samples: number[][])` and `cancel`.

Screen: the video with rings over the nine spots (solid when the cube is found, dashed for the guide); the step ("Side 2 of 6"), side name and instruction; a small net filling in; Capture (Space), Undo last side, Enter colours by hand, and a camera picker. Frames are read about 8 times a second while the screen is open. After the sixth side: classify, then repair, then show the colour screen with that state, the scanned names, doubtful stickers outlined, and any repair note.

- [ ] Failing tests: refused permission shows "Camera access was blocked" with a button back to hand entry; capturing six sides calls classify with 54 colours and shows the colour screen; a repeated centre warns; leaving stops every track; the colour screen outlines doubtful stickers.
- [ ] Implement; `pnpm test`, `pnpm build`.
- [ ] Browser check with a fake camera (a canvas stream that draws a scrambled cube's sides): scan all six, check the colours match, solve to the end. Screenshot for the README; README section.
