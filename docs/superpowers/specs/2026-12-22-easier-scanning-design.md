# Easier scanning and a site that fits every screen

## Why

The site is about to be shown to people who have never used it. The ways they are
most likely to fail are all scanning mistakes: a side scanned in the wrong order,
a side held at another angle, the wrong phone camera, or a refresh that loses
everything. The layout and motion should also hold up on a phone, a laptop and a
big monitor.

## Goals

- Scanning works whatever order the sides are captured in, and however each side is turned.
- If the six sides can't make a real cube, the site says which side to scan again, and only that side is rescanned.
- While scanning, a small 3D cube fills in with the real colours and shows how to turn to the next side.
- Phones open the main back camera, not the ultra wide. The camera can always be changed, and the choice is remembered.
- A refresh keeps the scanned sides, the colours, the solution and the current move.
- The layout uses the space well from small phones to large monitors.
- Screens and moves are animated, and the solution can be played at 0.5x, 1x, 2x or 4x.

## Not now

- Checking the person's moves with the camera while they solve (the move checker).
- Shorter solutions and the 2x2.

## Approaches

1. **Arrange the sides after scanning (chosen).** Once all six sides are in, Rust tries
   every order and rotation (with the first side kept as the front, 120 orders x 1,024
   rotations) and keeps the arrangement that makes a real cube with the fewest changes.
   A quick corner test rules out almost every candidate before the full check.
   This removes order and rotation mistakes completely, and costs a fraction of a second.
2. **Enforce the order live.** Work out which side is in view while scanning and refuse
   the wrong one. On a 4x4 the centres move, so a side can't be recognised on its own,
   and it still can't catch a side held at another angle.
3. **Only fix known mistakes** (what exists now: sideways sides and turning the wrong way).
   It misses every other order mistake.

## Decisions

- New Rust module `scan/arrange.rs` replaces `scan/repair.rs`. One new website call,
  `read_cube(colours)`, classifies, arranges and returns the cube, the colour names,
  stickers to double-check, what was corrected, and, if nothing fits, the problem and
  the side to rescan.
- Equal arrangements are broken by the fewest changes from the order the person was
  asked for. A tie between different cubes counts as "can't tell" and asks for a rescan.
- Saved progress lives in `localStorage` on the device only, with a version number so
  an older save is ignored rather than breaking the page. "Start over" clears it.
- Camera choice: prefer back cameras whose name doesn't say ultra, wide, tele, depth or
  macro, and among Android's "camera2 N" names the lowest number. A camera picked by hand
  wins and is remembered.
- The scan screen uses the existing 3D cube component with a new option to paint exact
  colours and to turn the whole cube to face a given side.
- Motion respects "reduce motion".
