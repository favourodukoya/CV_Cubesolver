"""Fake camera frames, so the vision code can be tested without a webcam."""

import cv2
import numpy as np

from cube_solver.colors import PALETTE
from cube_solver.cube import FACES

SCHEME = dict(zip(FACES, ["white", "red", "green", "yellow", "orange", "blue"]))


def render_face(face, angle=0.0, light=(1.0, 1.0, 1.0), noise=4.0, size=300, seed=0):
    """Draw nine stickers (face letters) on a black cube in front of a plain room."""
    rng = np.random.default_rng(seed)
    frame = np.full((480, 640, 3), (150, 142, 132), np.uint8)
    cv2.rectangle(frame, (0, 360), (640, 480), (88, 98, 112), -1)
    pitch = size / 3
    centre = np.array([320.0, 240.0])
    c, s = np.cos(np.radians(angle)), np.sin(np.radians(angle))
    rotation = np.array([[c, -s], [s, c]])

    def square(x, y, half, colour):
        corners = np.array([(-1, -1), (1, -1), (1, 1), (-1, 1)]) * half + (x, y)
        points = (corners @ rotation.T + centre).round().astype(np.int32)
        cv2.fillConvexPoly(frame, points, colour, cv2.LINE_AA)

    square(0, 0, size / 2 + 6, (22, 22, 22))
    for i, letter in enumerate(face):
        x, y = (i % 3 - 1) * pitch, (i // 3 - 1) * pitch
        square(x, y, pitch * 0.43, PALETTE[SCHEME[letter]][::-1])

    shading = np.linspace(1.05, 0.85, 640)[None, :, None]
    lit = frame * shading * np.array(light)[::-1]
    return np.clip(lit + rng.normal(0, noise, frame.shape), 0, 255).astype(np.uint8)
