"""Write test data for the Rust solver, using this app's cube code as the reference.

Run from desktop/:  python -m scripts.make_solver_fixtures
"""

import json
import random
from pathlib import Path

from cube_solver.cube import FACES, SOLVED, apply_moves, find_problem

OUTPUT = Path(__file__).resolve().parents[2] / "solver" / "tests" / "fixtures"
MOVES = [face + suffix for face in FACES for suffix in ("", "'", "2")]


def swap(state, i, j):
    s = list(state)
    s[i], s[j] = s[j], s[i]
    return "".join(s)


def main():
    rng = random.Random(2026)
    scrambles = []
    for _ in range(200):
        moves = rng.choices(MOVES, k=rng.randint(1, 30))
        scrambles.append({"scramble": " ".join(moves), "state": apply_moves(SOLVED, moves)})

    problems = []
    for entry in scrambles[:100]:
        state = entry["state"]
        if rng.random() < 0.7:
            i, j = rng.sample([k for k in range(54) if k % 9 != 4], 2)
            state = swap(state, i, j)
        problems.append({"state": state, "problem": find_problem(state)})

    # Problems a single swap never produces.
    state = scrambles[0]["state"]
    twisted = list(state)
    twisted[8], twisted[9], twisted[20] = state[9], state[20], state[8]  # the U-R-F corner
    for odd in ("".join(twisted), swap(state, 4, 13), "?" + state[1:], "U" * 54):
        problems.append({"state": odd, "problem": find_problem(odd)})

    OUTPUT.mkdir(parents=True, exist_ok=True)
    (OUTPUT / "scrambles3.json").write_text(json.dumps(scrambles, indent=1))
    (OUTPUT / "problems3.json").write_text(json.dumps(problems, indent=1))
    kinds = sorted({str(p["problem"]) for p in problems})
    print(f"{len(scrambles)} scrambles, {len(problems)} problem cases: {kinds}")


if __name__ == "__main__":
    main()
