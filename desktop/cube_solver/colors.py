"""Decide which of the six colours each sticker is.

There is no trained model. The six centre stickers never move, so they are a
perfect sample of each colour on *this* cube under *this* light. Every other
sticker is matched to the centres, with the rule that each colour is used
exactly nine times.
"""

from dataclasses import dataclass

import cv2
import numpy as np
from scipy.optimize import linear_sum_assignment

from .cube import FACES

# Typical sticker colours (RGB), used for drawing and for naming centres.
PALETTE = {
    "white": (242, 242, 238),
    "yellow": (250, 210, 40),
    "red": (200, 35, 45),
    "orange": (250, 125, 30),
    "green": (30, 155, 85),
    "blue": (35, 90, 200),
}

# Brightness changes with shadows far more than hue does, so it counts for less.
_LAB_WEIGHTS = np.array([0.4, 1.0, 1.0])
_CENTRES = np.arange(6) * 9 + 4
_OTHERS = np.setdiff1d(np.arange(54), _CENTRES)


@dataclass(frozen=True)
class Classification:
    state: str  # 54 face letters, see cube.py
    names: dict[str, str]  # face letter -> colour name
    confidence: np.ndarray  # 0 (coin flip) to 1 (certain), per sticker


def _to_lab(rgb):
    """Convert to Lab, where distance roughly matches how different colours look."""
    pixels = np.asarray(rgb, dtype=np.float32).reshape(-1, 1, 3) / 255
    return cv2.cvtColor(pixels, cv2.COLOR_RGB2LAB).reshape(-1, 3) * _LAB_WEIGHTS


def _distances(a, b):
    return np.linalg.norm(a[:, None] - b[None], axis=2)


def name_centres(centres_rgb):
    """Give each of the six centres a different colour name."""
    cost = _distances(_to_lab(centres_rgb), _to_lab(list(PALETTE.values())))
    _, chosen = linear_sum_assignment(cost)
    names = list(PALETTE)
    return {face: names[i] for face, i in zip(FACES, chosen)}


def nearest_name(rgb):
    """Quick guess for the live preview only."""
    cost = _distances(_to_lab([rgb]), _to_lab(list(PALETTE.values())))
    return list(PALETTE)[int(cost.argmin())]


def classify(samples_rgb):
    """Classify 54 sampled colours, given in U R F D L B order."""
    lab = _to_lab(samples_rgb)
    references = lab[_CENTRES]
    labels = np.zeros(54, dtype=int)
    labels[_CENTRES] = np.arange(6)

    # Match stickers to colours, then refine each colour from its nine stickers.
    for _ in range(5):
        cost = np.repeat(_distances(lab[_OTHERS], references), 8, axis=1)
        _, slots = linear_sum_assignment(cost**2)
        previous = labels.copy()
        labels[_OTHERS] = slots // 8
        references = np.array([np.median(lab[labels == i], axis=0) for i in range(6)])
        if np.array_equal(labels, previous):
            break

    distances = _distances(lab, references)
    rows = np.arange(54)
    own = distances[rows, labels]
    distances[rows, labels] = np.inf
    runner_up = distances.min(axis=1)
    confidence = np.clip((runner_up - own) / (runner_up + own + 1e-6), 0, 1)

    return Classification(
        state="".join(FACES[i] for i in labels),
        names=name_centres(np.asarray(samples_rgb)[_CENTRES]),
        confidence=confidence,
    )
