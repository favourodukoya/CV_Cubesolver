"""Find one face of the cube in a camera frame and read its nine colours."""

from dataclasses import dataclass

import cv2
import numpy as np

_MIN_MATCHES = 6  # stickers we must really see before filling in the rest
_GRID = np.array([(col, row) for row in range(3) for col in range(3)], dtype=float)


@dataclass(frozen=True)
class FaceReading:
    centres: np.ndarray  # 9 x 2 pixel positions, left to right, top to bottom
    pitch: float  # pixels between neighbouring stickers
    colors: np.ndarray  # 9 x 3 RGB
    detected: bool  # False when read from the fixed on-screen guide


def _find_squares(frame):
    """Return (centre, side, x-axis, y-axis) for every square-looking outline."""
    grey = cv2.GaussianBlur(cv2.cvtColor(frame, cv2.COLOR_BGR2GRAY), (5, 5), 0)
    edges = cv2.dilate(cv2.Canny(grey, 25, 60), np.ones((3, 3), np.uint8))
    contours, _ = cv2.findContours(edges, cv2.RETR_LIST, cv2.CHAIN_APPROX_SIMPLE)

    smallest = (min(frame.shape[:2]) * 0.04) ** 2
    largest = (min(frame.shape[:2]) * 0.33) ** 2
    squares = []
    for contour in contours:
        area = cv2.contourArea(contour)
        if not smallest < area < largest:
            continue
        centre, (width, height), angle = cv2.minAreaRect(contour)
        if min(width, height) < 0.7 * max(width, height):
            continue
        if area < 0.75 * width * height:  # not filling its box: not a square
            continue
        # A square looks the same every 90 degrees, so use the angle nearest upright.
        angle = np.radians((angle + 45) % 90 - 45)
        x_axis = np.array([np.cos(angle), np.sin(angle)])
        y_axis = np.array([-np.sin(angle), np.cos(angle)])
        squares.append((np.array(centre), np.sqrt(area), x_axis, y_axis))
    return squares


def _fit_grid(squares):
    """Find the 3x3 grid that explains the most squares. Returns 9 centres or None."""
    best, best_score = None, (0, 0.0)
    for origin, side, x_axis, y_axis in squares:
        similar = np.array([s[0] for s in squares if 0.7 < s[1] / side < 1.4])
        offsets = (similar - origin) @ np.array([x_axis, y_axis]).T
        gaps = np.linalg.norm(offsets, axis=1)
        gaps = gaps[(gaps > 0.9 * side) & (gaps < 1.6 * side)]
        if not len(gaps):
            continue

        steps = offsets / gaps.min()
        cells = np.round(steps)
        fits = (np.abs(steps - cells) < 0.25).all(axis=1) & (np.abs(cells) <= 2).all(axis=1)
        seen = {tuple(cell): point for cell, point in zip(cells[fits], similar[fits])}

        for left in (-2, -1, 0):
            for top in (-2, -1, 0):
                window = {
                    (x - left, y - top): point
                    for (x, y), point in seen.items()
                    if 0 <= x - left <= 2 and 0 <= y - top <= 2
                }
                if len(window) < _MIN_MATCHES:
                    continue
                columns, rows = zip(*window)
                if len(set(columns)) < 3 or len(set(rows)) < 3:
                    continue  # could be shifted by one: not safe to guess

                # Least-squares fit, which also fills in any sticker we missed.
                known = np.column_stack([np.array(list(window)), np.ones(len(window))])
                points = np.array(list(window.values()))
                transform, *_ = np.linalg.lstsq(known, points, rcond=None)
                error = np.abs(known @ transform - points).max()
                score = (len(window), -error)
                if error < 0.2 * side and score > best_score:
                    best_score = score
                    best = np.column_stack([_GRID, np.ones(9)]) @ transform
    return best


def _read_colors(frame, centres, pitch):
    """Median colour near the middle of each sticker (ignores glare and logos)."""
    radius = max(2, int(pitch * 0.22))
    height, width = frame.shape[:2]
    colors = []
    for x, y in centres.astype(int):
        if not (radius <= x < width - radius and radius <= y < height - radius):
            return None
        patch = frame[y - radius : y + radius + 1, x - radius : x + radius + 1]
        colors.append(np.median(patch.reshape(-1, 3), axis=0)[::-1])
    return np.array(colors)


def detect_face(frame):
    """Locate a cube face anywhere in a BGR frame, or return None."""
    centres = _fit_grid(_find_squares(frame))
    if centres is None:
        return None
    pitch = float(np.linalg.norm(centres[5] - centres[3]) / 2)
    colors = _read_colors(frame, centres, pitch)
    if colors is None:
        return None
    return FaceReading(centres, pitch, colors, detected=True)


def read_guide(frame):
    """Read the fixed guide grid in the middle of the frame."""
    height, width = frame.shape[:2]
    pitch = min(height, width) * 0.19
    centres = (_GRID - 1) * pitch + (width / 2, height / 2)
    return FaceReading(centres, pitch, _read_colors(frame, centres, pitch), detected=False)


def read_face(frame):
    """Detect the face, falling back to the on-screen guide."""
    return detect_face(frame) or read_guide(frame)
