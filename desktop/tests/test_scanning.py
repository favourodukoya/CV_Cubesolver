"""From camera pixels to a cube state."""

import numpy as np
import pytest

from cube_solver.colors import classify
from cube_solver.vision import detect_face, read_face
from tests.synthetic import SCHEME, render_face
from tests.test_cube import scramble

LIGHTS = {
    "neutral": (1.0, 1.0, 1.0),
    "warm lamp": (1.0, 0.85, 0.62),
    "cool daylight": (0.8, 0.92, 1.0),
    "dim": (0.45, 0.45, 0.45),
}


@pytest.mark.parametrize("light", LIGHTS.values(), ids=LIGHTS.keys())
@pytest.mark.parametrize("seed", range(5))
def test_full_scan_reads_every_sticker(light, seed):
    state = scramble(seed)
    samples = []
    for i in range(6):
        angle = (-12, 0, 7, 15, -5, 3)[i]
        frame = render_face(state[i * 9 : i * 9 + 9], angle, light, seed=seed * 10 + i)
        reading = detect_face(frame)
        assert reading is not None, f"face {i} not found"
        samples.append(reading.colors)
    result = classify(np.concatenate(samples))
    assert result.state == state
    assert result.names == SCHEME


@pytest.mark.parametrize("size", [130, 200, 300, 400])
def test_finds_the_cube_near_and_far(size):
    reading = detect_face(render_face("URFDLBURF", size=size))
    assert reading is not None
    assert reading.pitch == pytest.approx(size / 3, rel=0.05)
    assert reading.centres[4] == pytest.approx((320, 240), abs=3)


def test_falls_back_to_the_guide_when_there_is_no_cube():
    empty = np.full((480, 640, 3), 128, np.uint8)
    assert detect_face(empty) is None
    reading = read_face(empty)
    assert not reading.detected
    assert reading.colors.shape == (9, 3)
