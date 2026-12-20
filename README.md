# Cube Solver

Show a scrambled Rubik's cube to your webcam, one side at a time. The app reads the colours, works out a solution, and walks you through it on a 3D cube, one move at a time.

![The solving screen, partway through a turn](docs/images/solve.png)

The pictures on this page come from the real app, but the cube in front of the "camera" is a computer-drawn one.

## Getting started

You need Python 3.10 or newer and a webcam. In PowerShell, from the project folder:

```powershell
python -m venv venv
venv\Scripts\activate
pip install -r requirements.txt
python -m cube_solver
```

If the wrong camera opens, pick another one from the **Camera** list at the bottom of the scan screen. Sides you've already captured are kept. To start with a different camera, run `python -m cube_solver --camera 1`. No webcam? Click **Enter colours by hand**.

## Using it

### 1. Scan the six sides

![Scanning the third side](docs/images/scan.png)

Hold a side up to the camera. Solid yellow rings mean the app has found the cube. Dashed white rings mean it hasn't, so either move closer or line the stickers up with the rings. Press **Space** to capture.

The panel on the right tells you how to turn the cube for the next side. Follow it closely, because the way you hold each side matters. If you turn the cube the wrong way, or hold a side sideways, the app can often work that out and fix it. When it can't be sure, it asks you to check or scan again.

### 2. Check the colours

![The cube unfolded flat](docs/images/check.png)

This is your cube unfolded flat. If a sticker is wrong, pick the right colour and click the sticker. Any the app found hard to read are outlined in yellow.

### 3. Follow the moves

Hold the cube the way the panel says and don't change your grip. Press **Next move** (or the right arrow key) and copy what you see. The left arrow key goes back.

Each letter is a layer:

![The six basic moves](docs/images/moves.png)

| You see | You do |
|---|---|
| `R` | Turn that layer a quarter turn clockwise |
| `R'` | Turn it a quarter turn counter-clockwise |
| `R2` | Turn it halfway round |

"Clockwise" always means as if you were looking straight at that side. That is why `L` and `B` can feel backwards from the front.

## How it works

**Finding the cube** (`vision.py`). OpenCV looks for edges in the picture and keeps the outlines that are roughly square. The app then looks for a 3×3 grid among them. It needs to see at least six stickers, and it can work out where the missing ones are. It takes the middle colour value from the centre of each sticker, so a bit of glare or a logo does little harm.

**Naming the colours** (`colors.py`). This is the hard part, because orange under a warm lamp can look a lot like red. The trick is that centre stickers never move. Once all six sides are scanned, the app has one known sample of each colour, on your cube, in your light. It matches every other sticker to those samples, using each colour exactly nine times. There is nothing to train or calibrate.

**Checking the cube is real** (`cube.py`). Having nine of each colour isn't enough. A white-yellow edge doesn't exist, and a single twisted corner can't be solved. The app checks for these and tells you what's wrong.

**Solving** (`solver.py`). The [kociemba](https://github.com/muodov/kociemba) library finds a short solution, usually around 20 moves. The app plays the moves through on its own copy of the cube and only shows them if the cube ends up solved.

## What's in the folder

```
cube_solver/
  vision.py        finds the cube in a picture
  colors.py        decides which colour each sticker is
  cube.py          the cube, its moves, and the "is this possible?" checks
  solver.py        gets a solution and repairs scanning mistakes
  ui/              the window: camera, three screens, drawing
tests/             automatic checks, using computer-drawn cubes
scripts/           recreates the pictures on this page
```

## Running the tests

```powershell
pip install -r requirements-dev.txt
pytest
```

To recreate the pictures above, run `python -m scripts.make_readme_images`.

## Good to know

- The scanner has been tested on computer-drawn cubes in neutral, warm, cool and dim light. Real rooms are messier, so use even light and avoid strong glare.
- Cubes with black borders around the stickers are easiest to find. With a stickerless cube you may need to line it up with the dashed rings.
- It only solves 3×3 cubes.
