"""Turn a scanned cube into a list of moves."""

from dataclasses import dataclass
from itertools import product

import kociemba

from .cube import SOLVED, InvalidCubeError, apply_moves, find_problem, rotate_face


@dataclass(frozen=True)
class Solution:
    state: str  # the cube being solved, after any scan repair
    moves: list[str]
    repaired: bool  # True if a face had been scanned sideways


def repair_rotations(state):
    """Fix faces that were held sideways or upside down while scanning.

    Tries all 4^6 = 4096 ways to rotate the six faces and keeps the possible
    cubes that need the fewest rotated faces. If there is more than one, the
    scan does not hold enough information, so we ask instead of guessing.
    """
    problem = find_problem(state)
    if problem is None:
        return state

    faces = [state[i : i + 9] for i in range(0, 54, 9)]
    fewest, candidates = 7, set()
    for turns in product(range(4), repeat=6):
        rotated = sum(turn != 0 for turn in turns)
        if rotated > fewest:
            continue
        candidate = "".join(map(rotate_face, faces, turns))
        if find_problem(candidate) is None:
            if rotated < fewest:
                fewest, candidates = rotated, set()
            candidates.add(candidate)

    if not candidates:
        raise InvalidCubeError(problem)
    if len(candidates) > 1:
        raise InvalidCubeError(
            "Some faces look like they were scanned sideways, and more than one "
            "cube fits. Please rescan, following the holding instructions."
        )
    return candidates.pop()


def undo_wrong_turn(state):
    """Fix a scan where the cube was turned the opposite way between sides.

    That captures the left side when we asked for the right one, and vice versa.
    Returns the corrected state, or None if that does not explain the problem.
    """
    if find_problem(state) is None:
        return None
    up, right, front, down, left, back = (state[i : i + 9] for i in range(0, 54, 9))
    swapped = (up + left + front + down + right + back).translate(str.maketrans("RL", "LR"))
    return swapped if find_problem(swapped) is None else None


def solve(state):
    """Solve a cube, repairing sideways scans. Raises InvalidCubeError if impossible."""
    fixed = repair_rotations(state)
    # kociemba returns a pointless move sequence for a cube that is already solved.
    moves = [] if fixed == SOLVED else kociemba.solve(fixed).split()
    if apply_moves(fixed, moves) != SOLVED:
        raise RuntimeError("The solver returned moves that do not solve this cube.")
    return Solution(fixed, moves, repaired=fixed != state)
