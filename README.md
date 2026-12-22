# Cube Solver

Tell it what your scrambled Rubik's cube looks like and it works out a solution, then walks you through it one move at a time on a 3D cube. It solves 3x3 cubes in about 20 moves and 4x4 cubes in about 80.

It comes in two versions:

- **The website** (`web/` and `solver/`). You scan the cube with your webcam or click in the colours, then follow the moves. It runs entirely in your browser, so there's nothing to install, and your camera picture never leaves your device.
- **The desktop app** (`desktop/`). The original Python version. It scans and solves 3x3 cubes with your webcam.

![The website, partway through a solve](docs/images/web-solve.png)

## The website

### Using it

1. **Pick the size** (3x3 or 4x4) and **enter the colours.** For a 3x3, hold your cube with white on top and green facing you. For a 4x4, any grip works, as long as you keep it. Pick a colour on the right, then click every sticker on the unfolded cube that has it. The counters show when you've placed every sticker of a colour (9 on a 3x3, 16 on a 4x4). No cube nearby? Press **Try a random cube**.

   Or press **Scan with your camera**. Hold a side up anywhere in the picture and keep it still for a moment. The site finds the cube, reads it and moves on to the next side by itself. A small 3D cube next to the camera fills in with your colours and shows how to turn the cube for the next side. Don't worry about getting the order or the angle right: once all six sides are in, the site works out where each one goes. Tap any side you've captured to scan just that one again. Afterwards you land back here with every colour filled in, and any the scanner wasn't sure about outlined. If the colours can't make a real cube, the site says which side to scan again.
2. **Press Solve.** If the colours describe a cube that can't exist (say, a corner twisted in place), the site tells you what's wrong instead.
3. **Follow the moves.** The big tile shows the move and the sentence next to it says how. On a 3x3 the tile has the colour of the side you turn. Press **Next move** or the right arrow key, and the 3D cube turns that layer for you. Drag the cube to look around it. **Play** goes through the moves by itself, at 0.5x to 4x speed.

The site remembers where you are, so a refresh doesn't lose your scan or your place in the solution. That's kept in your browser only. **Start over** forgets it.

![Entering the colours](docs/images/web-enter.png)

### How it works

The solving code is written in Rust and compiled to WebAssembly, a format browsers run at close to native speed. It runs in a background worker, so the page never freezes while it thinks.

It uses Herbert Kociemba's two-phase method. A Rubik's cube has about 43 quintillion positions, far too many to search one by one. So the solver splits the job in two:

1. **Phase 1** finds moves that bring the cube into a simpler state, where it can be finished using only half turns of the side layers (plus any turn of the top and bottom).
2. **Phase 2** finishes it using only those moves.

For each step, the solver has tables that say "from here, you need at least this many moves". With them it can skip almost every dead end. It keeps looking for shorter solutions until it has one of 20 moves or fewer, or has checked 2 million positions.

Some numbers from this laptop:

- the solver and scanner are about 110 KB to download together (compressed)
- it builds its tables in about half a second when the page opens
- on fully scrambled cubes it averages 20.1 moves and about 15 ms per solve

**Short shuffles.** The two-phase method stops at its first answer of 20 moves or fewer, so a cube you'd only turned twice used to come back as a 9-move solution. Now, before either solver runs, the site checks whether the cube can be solved in 6 moves or fewer. It turns your cube up to 3 moves forward, and a solved cube up to 3 moves, and looks for a position both reach. Doing your 3 and then undoing the solved cube's 3 solves it. Searching from both ends keeps it small: on a 4x4, about 100,000 positions a side, against billions for a plain 6-move search. It always finds the shortest way, and it adds a few milliseconds on a 3x3 and about 50 ms on a 4x4.

Before showing a solution, the site plays it through on its own copy of your cube and checks the cube ends up solved.

### How the scanning works

![Scanning the third side in the browser](docs/images/web-scan.png)

(The cube in this picture is computer-drawn.)

Your browser hands small camera pictures to the same background worker that does the solving. OpenCV would be a download of several megabytes, so the scanner is written in Rust instead:

Phones often have several back cameras, and the ultra wide one is blurry up close. The site picks the main one by its name, and remembers it if you choose another.

1. **Finding the cube.** Every sticker is a patch of one flat colour with an edge around it. The scanner looks for square-ish patches like that and tries to fit them into a 3x3 or 4x4 grid, which can be anywhere in the picture and tilted. The grid allows for perspective: a side held below eye level leans back, so its far stickers look smaller and closer together. (Before this, a 4x4 leaning back even a little was never found, because its outer stickers drifted too far from a flat grid.) It needs to see two thirds of the stickers and works out where the others are. Once the same new side has been held still for four pictures in a row, it's captured. If no cube turns up for a few seconds, dashed rings appear so you can line it up by hand.
2. **Naming the colours.** The centres never move, so they show what each colour looks like on your cube, in your light. Every other sticker is matched to them, nine of each.
3. **Putting the sides together.** The front stays as you scanned it. The other five sides could be in any of 120 orders, each turned 4 ways, so there are 122,880 ways to build the cube. A quick look at the eight corners rules out almost all of them, and the few left get the full check. Of the ones that make a real cube, the site keeps the one closest to the order it asked for. This takes a fraction of a second. If none fits, it looks at the broken corners and points at the side with the sticker it was least sure of.

### How the 4x4 is solved

![A 4x4 halfway through pairing its edges](docs/images/web-solve-4x4.png)

A 4x4 has no fixed centres and its edges come in two halves, so the site solves it the way most people do by hand. It turns it into a big 3x3, then finishes it like one. The move panel names each stage as you go:

1. **Solving the centres.** Each side has four centre stickers that move around. The site gets white and yellow onto the top and bottom first, then orange and red onto the left and right, then sorts each pair of opposite sides. Each stage has a small table of "moves left from here", so every stage takes the fewest moves possible. Together they take about 19 moves.
2. **Pairing the edges.** Each edge is two pieces. A short trick joins two of them: turn an inner layer, move the new pair out of the way with up to three outer turns, turn the layer back. While the inner layer is turned, the sides around it have mixed-up centres, so the outer turns must leave each of those sides turned zero times in total (like `R U R'`). Then turning the layer back puts every centre home. The site tries every such trick, with or without one setup turn first, and keeps whichever pairs the most edges per move. This takes about 31 moves. It used to use two fixed 5- and 7-move tricks for every edge, which took about 78.
3. **Fixing parity.** Sometimes the cube now looks like a 3x3 with one edge flipped, or two edges swapped. A real 3x3 can't be like that, so it couldn't be finished. One of two standard 4x4 move sequences fixes it.
4. **Finishing like a 3x3.** The same 3x3 solver as above finishes the cube.

This recipe runs in full even when the cube is two turns from solved, which once turned a 2-move shuffle into 133 moves. So a cube that's only a few moves out takes the short way described above instead, and the move panel says "Undoing a short shuffle". Solvers exist that get a fully scrambled 4x4 down to about 50 moves, but they need lookup tables of several megabytes.

I also tried searching each stretch of a finished solution for a shorter way between its two ends. It saved under 1% (2 moves in 10 solves), so the extra moves come from the method, not from waste inside it.

On this laptop the 4x4 tables take about half a second to build, the first time you pick 4x4. A solve averages 79 moves (the longest of 100 random cubes was 103), down from 127 before the edge pairing changed. Within each stage, turns that cancel or repeat are merged: `R R` becomes `R2`, `R r` becomes `Rw`.

### Running it yourself

You need [Rust](https://rustup.rs), [wasm-pack](https://rustwasm.github.io/wasm-pack/), [Node.js](https://nodejs.org) and [pnpm](https://pnpm.io).

```powershell
rustup target add wasm32-unknown-unknown
cd web
pnpm install
pnpm wasm        # compiles the Rust solver into web/src/solver/pkg
pnpm dev         # opens the site at http://localhost:5173
```

Tests:

```powershell
cd solver; cargo test      # the cube model and solver
cd web; pnpm test          # the site, including the compiled solver
```

### Security

There's no server code and no database, so there's nothing on a server to break into. The site is plain files: `pnpm build` puts them in `web/dist`, ready to upload to any static host. The page itself is locked down by `web/public/_headers`, which gets copied into `dist`:

- **Content Security Policy:** the page can only load scripts, styles and fonts from its own address. It can't load anything from other sites, and it allows WebAssembly and nothing else that runs code.
- **No embedding:** other sites can't put the page inside a frame. This stops clickjacking.
- **Camera access:** only the page itself may ask for the camera, and it switches off when you leave the scan screen. Microphone and location are switched off.
- **HTTPS only,** plus the usual protective headers.

`pnpm preview` applies the same headers locally, so you can check nothing breaks before you upload. Before a release, also run `pnpm audit`. Right now it reports four moderate warnings, all in packages that only the test tools use (they come in through `@vue/test-utils`). None of them end up on the website.

## The desktop app

Show the cube to your webcam one side at a time. The app reads the colours, lets you fix any it got wrong, and solves it.

![The desktop app, partway through a solve](docs/images/solve.png)

You need Python 3.10 or newer and a webcam. In PowerShell, from the project folder:

```powershell
python -m venv venv
venv\Scripts\activate
pip install -r desktop/requirements.txt
cd desktop
python -m cube_solver
```

If the wrong camera opens, pick another from the **Camera** list at the bottom of the scan screen. Sides you've already captured are kept. No webcam? Click **Enter colours by hand**.

### 1. Scan the six sides

![Scanning the third side](docs/images/scan.png)

Hold a side up to the camera. Solid yellow rings mean the app has found the cube. Dashed white rings mean it hasn't, so either move closer or line the stickers up with the rings. Press **Space** to capture.

The panel on the right tells you how to turn the cube for the next side. If you turn the cube the wrong way, or hold a side sideways, the app can often work that out and fix it. When it can't be sure, it asks you to check or scan again.

### 2. Check the colours

![The cube unfolded flat](docs/images/check.png)

This is your cube unfolded flat. If a sticker is wrong, pick the right colour and click the sticker. Any the app found hard to read are outlined in yellow.

### 3. Follow the moves

Hold the cube the way the panel says and don't change your grip. Press **Next move** (or the right arrow key) and copy what you see.

### How the scanning works

**Finding the cube** (`vision.py`). OpenCV looks for edges in the picture and keeps the outlines that are roughly square. The app then looks for a 3×3 grid among them. It needs to see at least six stickers, and it can work out where the missing ones are.

**Naming the colours** (`colors.py`). Orange under a warm lamp can look a lot like red. The trick is that centre stickers never move. Once all six sides are scanned, the app has one sample of each colour, on your cube, in your light. It matches every other sticker to those samples, using each colour exactly nine times. There's nothing to train or calibrate.

The desktop app solves with the [kociemba](https://github.com/muodov/kociemba) Python library.

Tests: `pip install -r desktop/requirements-dev.txt`, then `pytest` from `desktop/`. To recreate the pictures, run `python -m scripts.make_readme_images` from `desktop/`.

## Reading the moves

Each letter is a layer:

![The six basic moves](docs/images/moves.png)

| You see | You do |
|---|---|
| `R` | Turn that layer a quarter turn clockwise |
| `R'` | Turn it a quarter turn counter-clockwise |
| `R2` | Turn it halfway round |

"Clockwise" always means as if you were looking straight at that side. That's why `L` and `B` can feel backwards from the front.

## What's in the folder

```
solver/        Rust: the cube model, the "is this possible?" checks and both solvers
  src/short.rs       the short way, for cubes only a few moves from solved
  src/tidy.rs        merges turns that cancel or repeat
  src/three/         the 3x3 two-phase solver
  src/four/          the 4x4: centres, edge pairing, parity
  src/scan/          finding the cube in a camera picture and naming its colours
web/           the website (Vue, TypeScript, three.js)
  public/_headers    security headers for the live site
  src/solver/        talks to the Rust solver in a background worker
  src/components/    the unfolded cube, colour picker, 3D cube and move player
desktop/       the Python webcam app
  cube_solver/       scanning, colours, solving and the window
  tests/             automatic checks, using computer-drawn cubes
  scripts/           recreates the pictures on this page and the solver's test data
docs/          pictures, and the design notes for the website
```

## What's next

- 2x2 solving
- shorter 4x4 solutions for fully scrambled cubes
- a coach that watches your cube and checks each move as you make it

## Good to know

- The website scans and solves 3x3 and 4x4 cubes. The desktop app only handles 3x3.
- Both scanners have been tested on computer-drawn cubes in several kinds of light. Real rooms are messier, so use even light and avoid strong glare.
- The website can also find stickerless cubes. In the desktop app, line a stickerless cube up with the dashed rings.
