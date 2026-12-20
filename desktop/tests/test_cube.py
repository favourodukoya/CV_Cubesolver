import random

import kociemba
import pytest

from cube_solver.cube import (
    FACES, SOLVED, InvalidCubeError, apply_move, apply_moves, find_problem, invert, rotate_face,
)
from cube_solver.solver import repair_rotations, solve, undo_wrong_turn

MOVES = [face + suffix for face in FACES for suffix in ("", "'", "2")]


def scramble(seed, length=25):
    return apply_moves(SOLVED, random.Random(seed).choices(MOVES, k=length))


def swap(state, i, j):
    s = list(state)
    s[i], s[j] = s[j], s[i]
    return "".join(s)


@pytest.mark.parametrize("face", FACES)
def test_four_quarter_turns_do_nothing(face):
    assert apply_moves(SOLVED, [face]) != SOLVED
    assert apply_moves(scramble(1), [face] * 4) == scramble(1)


def test_moves_agree_with_kociemba():
    """The independent solver library must undo our scrambles with our moves."""
    for seed in range(40):
        state = scramble(seed)
        assert apply_moves(state, kociemba.solve(state).split()) == SOLVED


def test_invert_undoes_a_sequence():
    moves = ["R", "U2", "F'", "L", "D'"]
    assert apply_moves(SOLVED, moves + invert(moves)) == SOLVED


def test_scrambles_are_possible():
    assert all(find_problem(scramble(seed)) is None for seed in range(200))


@pytest.mark.parametrize(
    "state, words",
    [
        ("X" * 54, "9 times"),
        (swap(SOLVED, 4, 13), "centre"),
        (swap(SOLVED, 7, 19), "flipped"),
        (swap(swap(SOLVED, 8, 20), 20, 9), "twisted"),
        (swap(SOLVED, 19, 10), "swapped"),
        (swap(SOLVED, 8, 18), "corner"),
        (swap(SOLVED, 7, 21), "edge"),
    ],
)
def test_impossible_cubes_are_explained(state, words):
    assert words in find_problem(state)


def test_solves_random_cubes():
    for seed in range(40):
        solution = solve(scramble(seed))
        assert apply_moves(solution.state, solution.moves) == SOLVED
        assert not solution.repaired


def test_solved_cube_needs_no_moves():
    assert solve(SOLVED).moves == []


def test_one_sideways_face_is_never_solved_wrongly():
    """Repair finds the true cube, or asks for a rescan. It must not guess."""
    fixed = 0
    for seed in range(12):
        state = scramble(seed)
        face = seed % 6
        faces = [state[i : i + 9] for i in range(0, 54, 9)]
        faces[face] = rotate_face(faces[face], 1 + seed % 3)
        try:
            assert repair_rotations("".join(faces)) == state
            fixed += 1
        except InvalidCubeError as error:
            assert "more than one" in str(error)
    assert fixed >= 9


def test_impossible_cube_raises():
    with pytest.raises(InvalidCubeError):
        solve(swap(SOLVED, 7, 19))


def test_turning_the_cube_the_wrong_way_is_fixed():
    state = scramble(3)
    u, r, f, d, l, b = (state[i : i + 9] for i in range(0, 54, 9))
    scanned = (u + l + f + d + r + b).translate(str.maketrans("RL", "LR"))
    assert undo_wrong_turn(scanned) == state
    assert undo_wrong_turn(state) is None
