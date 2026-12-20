"""The cube itself: sticker layout, moves, and "could this cube exist?" checks.

A cube is a 54-character string, nine stickers per face, faces in the order
U R F D L B. Each character names the face whose centre has that colour, so a
solved cube is "UUUUUUUUURRRRRRRRR...". This is the format kociemba expects.

Every sticker also has a 3D position and a direction it faces (x = right,
y = up, z = towards you). Moves and pieces are worked out from that geometry
instead of from hand-typed tables.
"""

from collections import Counter
from functools import lru_cache

FACES = "URFDLB"
SOLVED = "".join(face * 9 for face in FACES)

NORMALS = {
    "U": (0, 1, 0),
    "R": (1, 0, 0),
    "F": (0, 0, 1),
    "D": (0, -1, 0),
    "L": (-1, 0, 0),
    "B": (0, 0, -1),
}

# Where the sticker at (row, col) sits when you look straight at each face.
_POSITIONS = {
    "U": lambda r, c: (c - 1, 1, r - 1),
    "R": lambda r, c: (1, 1 - r, 1 - c),
    "F": lambda r, c: (c - 1, 1 - r, 1),
    "D": lambda r, c: (c - 1, -1, 1 - r),
    "L": lambda r, c: (-1, 1 - r, c - 1),
    "B": lambda r, c: (1 - c, 1 - r, -1),
}

# STICKERS[i] = (position of the piece, direction the sticker faces)
STICKERS = [
    (_POSITIONS[face](row, col), NORMALS[face])
    for face in FACES
    for row in range(3)
    for col in range(3)
]


class InvalidCubeError(ValueError):
    """The stickers describe a cube that cannot exist."""


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def cross(a, b):
    return (
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    )


# --- Moves -------------------------------------------------------------------


def _turn_clockwise(vector, axis):
    """Rotate a vector 90 degrees clockwise, as seen looking at the face `axis`."""
    along = dot(vector, axis)
    turned = cross(vector, axis)
    return tuple(turned[i] + axis[i] * along for i in range(3))


def _quarter_turn(face):
    """For each sticker slot, the slot its new sticker comes from."""
    axis = NORMALS[face]
    index = {sticker: i for i, sticker in enumerate(STICKERS)}
    source = list(range(54))
    for i, (position, normal) in enumerate(STICKERS):
        if dot(position, axis) == 1:
            target = (_turn_clockwise(position, axis), _turn_clockwise(normal, axis))
            source[index[target]] = i
    return source


_QUARTER_TURNS = {face: _quarter_turn(face) for face in FACES}


def quarter_turns(move):
    """Clockwise quarter turns in a move: R -> 1, R2 -> 2, R' -> 3."""
    return {"": 1, "2": 2, "'": 3}[move[1:]]


def apply_move(state, move):
    source = _QUARTER_TURNS[move[0]]
    for _ in range(quarter_turns(move)):
        state = "".join(state[i] for i in source)
    return state


def apply_moves(state, moves):
    for move in moves:
        state = apply_move(state, move)
    return state


def invert(moves):
    """The moves that undo `moves`."""
    swap = {"": "'", "'": "", "2": "2"}
    return [move[0] + swap[move[1:]] for move in reversed(moves)]


# --- Is this a real cube? ----------------------------------------------------


def _find_pieces():
    """Group sticker slots into 8 corners and 12 edges.

    Slots start with the U/D sticker (or F/B if the piece has none) and corners
    run in one consistent direction, so twists and flips can be counted.
    """
    slots = {}
    for i, (position, _) in enumerate(STICKERS):
        slots.setdefault(position, []).append(i)

    def priority(i):
        return "UDFBRL".index(FACES[i // 9])

    corners, edges = [], []
    for group in slots.values():
        group.sort(key=priority)
        if len(group) == 3:
            a, b, c = (STICKERS[i][1] for i in group)
            if dot(cross(a, b), c) < 0:
                group[1], group[2] = group[2], group[1]
            corners.append(tuple(group))
        elif len(group) == 2:
            edges.append(tuple(group))
    return corners, edges


_CORNERS, _EDGES = _find_pieces()


def _orientations(slots):
    """Map each way a piece can look to (which piece it is, how far it is turned)."""
    looks = {}
    for piece, group in enumerate(slots):
        colours = [FACES[i // 9] for i in group]
        for turn in range(len(colours)):
            looks[tuple(colours[-turn:] + colours[:-turn])] = (piece, turn)
    return looks


_CORNER_LOOKS = _orientations(_CORNERS)
_EDGE_LOOKS = _orientations(_EDGES)


def _read_pieces(state, slots, looks):
    """Return (piece order, total turn), or None if a piece is fake or repeated."""
    order, total_turn = [], 0
    for group in slots:
        found = looks.get(tuple(state[i] for i in group))
        if found is None or found[0] in order:
            return None
        order.append(found[0])
        total_turn += found[1]
    return order, total_turn


def _is_odd(order):
    swaps = sum(a > b for i, a in enumerate(order) for b in order[i + 1 :])
    return swaps % 2 == 1


def find_problem(state):
    """Explain in plain words why a cube is impossible, or return None if it is fine."""
    counts = Counter(state)
    if len(state) != 54 or any(counts[face] != 9 for face in FACES):
        return "Every colour must appear exactly 9 times."
    if any(state[i * 9 + 4] != face for i, face in enumerate(FACES)):
        return "The centre stickers are not in the expected places."

    corners = _read_pieces(state, _CORNERS, _CORNER_LOOKS)
    if corners is None:
        return "At least one corner has a colour combination that does not exist."
    edges = _read_pieces(state, _EDGES, _EDGE_LOOKS)
    if edges is None:
        return "At least one edge has a colour combination that does not exist."

    if corners[1] % 3 != 0:
        return "One corner is twisted in place."
    if edges[1] % 2 != 0:
        return "One edge is flipped in place."
    if _is_odd(corners[0]) != _is_odd(edges[0]):
        return "Two pieces are swapped."
    return None


# --- Rotating one scanned face -----------------------------------------------


@lru_cache(maxsize=None)
def rotate_face(face, turns):
    """Rotate a nine-sticker string clockwise by `turns` quarter turns."""
    for _ in range(turns % 4):
        face = "".join(face[i] for i in (6, 3, 0, 7, 4, 1, 8, 5, 2))
    return face
