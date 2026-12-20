"""The three custom-drawn pieces: camera preview, flat net, and turning 3D cube."""

import cv2
import numpy as np
from PyQt6.QtCore import QPointF, QRectF, Qt, QVariantAnimation, pyqtSignal
from PyQt6.QtGui import QColor, QImage, QPainter, QPen, QPolygonF
from PyQt6.QtWidgets import QSizePolicy, QWidget

from ..colors import PALETTE, nearest_name
from ..cube import FACES, NORMALS, SOLVED, STICKERS, apply_move, dot, quarter_turns
from . import theme

# Column and row of each face in the unfolded net.
_NET_LAYOUT = {"U": (1, 0), "L": (0, 1), "F": (1, 1), "R": (2, 1), "B": (3, 1), "D": (1, 2)}


def sticker_color(letter, names):
    return QColor(*PALETTE[names[letter]]) if letter in names else QColor(theme.EMPTY)


class CameraPreview(QWidget):
    """Shows the camera picture with the nine spots being read."""

    def __init__(self):
        super().__init__()
        self.setMinimumSize(560, 420)
        self._image = None
        self._reading = None
        self.message = "Starting the camera..."

    def show_frame(self, frame, reading):
        rgb = cv2.cvtColor(frame, cv2.COLOR_BGR2RGB)
        height, width = rgb.shape[:2]
        # copy() because QImage would otherwise point at memory numpy will free
        self._image = QImage(
            rgb.data, width, height, width * 3, QImage.Format.Format_RGB888
        ).copy()
        self._reading = reading
        self.update()

    def show_message(self, message):
        self._image, self.message = None, message
        self.update()

    def paintEvent(self, _):
        painter = QPainter(self)
        painter.setRenderHint(QPainter.RenderHint.Antialiasing)
        painter.setRenderHint(QPainter.RenderHint.SmoothPixmapTransform)
        painter.fillRect(self.rect(), QColor(theme.PANEL))
        if self._image is None:
            painter.setPen(QColor(theme.MUTED))
            area = self.rect().adjusted(40, 40, -40, -40)
            flags = Qt.AlignmentFlag.AlignCenter.value | Qt.TextFlag.TextWordWrap.value
            painter.drawText(area, flags, self.message)
            return

        scale = min(self.width() / self._image.width(), self.height() / self._image.height())
        painter.translate(
            (self.width() - self._image.width() * scale) / 2,
            (self.height() - self._image.height() * scale) / 2,
        )
        painter.scale(scale, scale)
        painter.drawImage(0, 0, self._image)

        reading = self._reading
        radius = reading.pitch * 0.2
        outline = QColor(theme.ACCENT) if reading.detected else QColor("white")
        style = Qt.PenStyle.SolidLine if reading.detected else Qt.PenStyle.DashLine
        for (x, y), color in zip(reading.centres, reading.colors):
            painter.setPen(QPen(QColor(20, 20, 20), 6))
            painter.setBrush(QColor(*PALETTE[nearest_name(color)]))
            painter.drawEllipse(QPointF(x, y), radius, radius)
            painter.setPen(QPen(outline, 3, style))
            painter.drawEllipse(QPointF(x, y), radius, radius)


class NetView(QWidget):
    """The cube unfolded flat. Emits the sticker number when one is clicked."""

    clicked = pyqtSignal(int)

    def __init__(self, letters=False):
        super().__init__()
        self._letters = letters
        self.state, self.names = "?" * 54, {}
        self.active_face = None
        self.doubtful = set()
        self.setMinimumSize(240, 180)
        self.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Expanding)

    def _cells(self):
        unit = min(self.width() / 12.8, self.height() / 9.6)
        left = (self.width() - unit * 12.6) / 2
        top = (self.height() - unit * 9.4) / 2
        for i in range(54):
            column, row = _NET_LAYOUT[FACES[i // 9]]
            x = left + unit * (column * 3.2 + i % 3)
            y = top + unit * (row * 3.2 + i % 9 // 3)
            yield i, QRectF(x, y, unit, unit)

    def paintEvent(self, _):
        painter = QPainter(self)
        painter.setRenderHint(QPainter.RenderHint.Antialiasing)
        painter.fillRect(self.rect(), QColor(theme.PANEL))
        for i, cell in self._cells():
            color = sticker_color(self.state[i], self.names)
            if FACES[i // 9] == self.active_face or i in self.doubtful:
                painter.setPen(QPen(QColor(theme.ACCENT), 2.5))
            else:
                painter.setPen(Qt.PenStyle.NoPen)
            painter.setBrush(color)
            painter.drawRoundedRect(cell.adjusted(1.5, 1.5, -1.5, -1.5), 4, 4)
            if self._letters and self.state[i] in self.names:
                painter.setPen(QColor("black" if color.lightness() > 110 else "white"))
                initial = self.names[self.state[i]][0].upper()
                painter.drawText(cell, Qt.AlignmentFlag.AlignCenter, initial)

    def mousePressEvent(self, event):
        for i, cell in self._cells():
            if cell.contains(event.position()):
                self.clicked.emit(i)
                return


class CubeView(QWidget):
    """A 3D cube that animates moves. Drag to look at it from another side."""

    _CAMERA = 9.0  # distance from the cube's middle

    def __init__(self):
        super().__init__()
        self.setMinimumSize(420, 420)
        self.state, self.names = SOLVED, {}
        self._yaw, self._pitch = -32.0, 26.0
        self._drag_from = None
        self._move, self._angle = None, 0.0
        self._animation = QVariantAnimation(self)
        self._animation.setDuration(450)
        self._animation.valueChanged.connect(self._on_tick)
        self._animation.finished.connect(self.finish)

    def set_cube(self, state, names):
        self._animation.stop()
        self._move = None
        self.state, self.names = state, names
        self.update()

    def animate(self, move):
        """Turn one layer, finishing any turn still in progress first."""
        self.finish()
        self._move, self._angle = move, 0.0
        self._animation.setStartValue(0.0)
        self._animation.setEndValue({1: -90.0, 2: -180.0, 3: 90.0}[quarter_turns(move)])
        self._animation.start()

    def finish(self):
        move, self._move = self._move, None
        self._animation.stop()
        if move:
            self.state = apply_move(self.state, move)
            self.update()

    def _on_tick(self, angle):
        self._angle = angle
        self.update()

    def mousePressEvent(self, event):
        self._drag_from = event.position()

    def mouseMoveEvent(self, event):
        delta = event.position() - self._drag_from
        self._drag_from = event.position()
        self._yaw += delta.x() * 0.5
        self._pitch = max(-85.0, min(85.0, self._pitch + delta.y() * 0.5))
        self.update()

    def _view_matrix(self):
        yaw, pitch = np.radians([self._yaw, self._pitch])
        cy, sy, cp, sp = np.cos(yaw), np.sin(yaw), np.cos(pitch), np.sin(pitch)
        turn = np.array([[cy, 0, sy], [0, 1, 0], [-sy, 0, cy]])
        tilt = np.array([[1, 0, 0], [0, cp, -sp], [0, sp, cp]])
        return tilt @ turn

    def _layer_matrix(self):
        """Rotation of the layer being turned (Rodrigues' formula)."""
        x, y, z = NORMALS[self._move[0]]
        k = np.array([[0, -z, y], [z, 0, -x], [-y, x, 0]])
        angle = np.radians(self._angle)
        return np.eye(3) + np.sin(angle) * k + (1 - np.cos(angle)) * (k @ k)

    def paintEvent(self, _):
        painter = QPainter(self)
        painter.setRenderHint(QPainter.RenderHint.Antialiasing)
        view = self._view_matrix()
        eye = np.array([0.0, 0.0, self._CAMERA])
        stickers = {sticker: self.state[i] for i, sticker in enumerate(STICKERS)}
        pieces = {position for position, _ in STICKERS}

        # Draw whichever part is further away first, then back to front inside it.
        groups = [(pieces, view)]
        if self._move:
            axis = NORMALS[self._move[0]]
            turning = {piece for piece in pieces if dot(piece, axis) == 1}
            groups = [(pieces - turning, view), (turning, view @ self._layer_matrix())]
            if (view @ axis) @ eye < 0.5:
                groups.reverse()

        for group, matrix in groups:
            for piece in sorted(group, key=lambda p: -np.linalg.norm(eye - matrix @ p)):
                for normal in NORMALS.values():
                    self._draw_side(painter, matrix, eye, piece, normal, stickers)

    def _draw_side(self, painter, matrix, eye, piece, normal, stickers):
        """Draw one side of one small piece: black plastic, then its sticker."""
        middle = np.array(piece) + np.array(normal) / 2
        if (matrix @ normal) @ (eye - matrix @ middle) <= 0:
            return  # facing away from us
        across = np.roll(normal, 1)
        up = np.cross(normal, across)
        square = np.array([across + up, up - across, -across - up, across - up]) / 2

        plastic = QColor("#0b0c0f")
        painter.setPen(QPen(plastic, 1))
        painter.setBrush(plastic)
        painter.drawPolygon(self._project((middle + square) @ matrix.T))
        letter = stickers.get((piece, normal))
        if letter:
            painter.setPen(Qt.PenStyle.NoPen)
            painter.setBrush(sticker_color(letter, self.names))
            painter.drawPolygon(self._project((middle + square * 0.86) @ matrix.T))

    def _project(self, points):
        """3D points to screen points, with perspective."""
        zoom = min(self.width(), self.height()) * 1.5
        polygon = QPolygonF()
        for x, y, z in points:
            scale = zoom / (self._CAMERA - z)
            polygon.append(QPointF(self.width() / 2 + x * scale, self.height() / 2 - y * scale))
        return polygon
