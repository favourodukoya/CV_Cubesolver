"""The three screens: scan the cube, check the colours, follow the solution."""

import numpy as np
from PyQt6.QtCore import QTimer, pyqtSignal
from PyQt6.QtGui import QColor, QIcon, QPixmap
from PyQt6.QtWidgets import (
    QComboBox,
    QFrame,
    QGridLayout,
    QHBoxLayout,
    QLabel,
    QPushButton,
    QVBoxLayout,
    QWidget,
)

from ..colors import PALETTE, nearest_name
from ..cube import FACES, apply_move, invert
from .widgets import CameraPreview, CubeView, NetView

# The order we scan in, chosen so each step is one simple turn from the last.
SCAN_STEPS = [
    (
        "F",
        "Front",
        "Pick any side to be the front and show it to the camera. "
        "Remember which colour is on top.",
    ),
    (
        "R",
        "Right side",
        "Keep the top on top. Turn the whole cube a quarter turn clockwise, as seen from above.",
    ),
    ("B", "Back", "Same again: a quarter turn clockwise, top still on top."),
    ("L", "Left side", "One more quarter turn clockwise."),
    (
        "U",
        "Top",
        "One last quarter turn brings the front back. Now tip the cube so the top faces "
        "the camera and the front faces the floor.",
    ),
    (
        "D",
        "Bottom",
        "Tip it the other way: the bottom faces the camera and the front faces the ceiling.",
    ),
]
FACE_WORDS = {"U": "top", "R": "right", "F": "front", "D": "bottom", "L": "left", "B": "back"}


def describe(move):
    face = FACE_WORDS[move[0]]
    if move.endswith("2"):
        return f"Turn the {face} layer halfway round."
    direction = "counter-clockwise" if move.endswith("'") else "clockwise"
    return f"Turn the {face} layer a quarter turn {direction}, as if looking straight at it."


def make_label(text="", name=""):
    label = QLabel(text)
    label.setWordWrap(True)
    label.setObjectName(name)
    return label


def make_button(text, on_click, name=""):
    button = QPushButton(text)
    button.setObjectName(name)
    button.clicked.connect(lambda: on_click())  # drop Qt's "checked" argument
    return button


class Page(QWidget):
    """A big view on the left and a panel of text and buttons on the right."""

    def __init__(self, view):
        super().__init__()
        row = QHBoxLayout(self)
        row.setContentsMargins(16, 16, 16, 16)
        row.setSpacing(16)
        row.addWidget(view, 1)
        frame = QFrame()
        frame.setObjectName("panel")
        frame.setFixedWidth(340)
        row.addWidget(frame)
        self.panel = QVBoxLayout(frame)
        self.panel.setContentsMargins(20, 20, 20, 20)
        self.panel.setSpacing(10)


class ScanPage(Page):
    finished = pyqtSignal(object)  # 54 RGB samples in U R F D L B order
    by_hand = pyqtSignal()
    camera_chosen = pyqtSignal(int)

    def __init__(self):
        self.preview = CameraPreview()
        super().__init__(self.preview)
        self._reading = None
        self._samples = {}

        self.step = make_label(name="step")
        self.title = make_label(name="title")
        self.help = make_label()
        self.net = NetView()
        self.net.names = {name[0]: name for name in PALETTE}
        self.status = make_label(name="status")
        self.capture_button = make_button("Capture (Space)", self.capture, "primary")
        self.undo_button = make_button("Undo last side", self.undo)
        hand_button = make_button("Enter colours by hand", self.by_hand.emit)
        self.camera_picker = QComboBox()
        self.camera_picker.setToolTip("Which camera to use")
        self.camera_picker.activated.connect(self.camera_chosen.emit)  # only when you pick
        camera_row = QHBoxLayout()
        camera_row.addWidget(make_label("Camera", "muted"))
        camera_row.addWidget(self.camera_picker, 1)

        for widget in (self.step, self.title, self.help):
            self.panel.addWidget(widget)
        self.panel.addWidget(self.net, 1)
        for widget in (self.status, self.capture_button, self.undo_button, hand_button):
            self.panel.addWidget(widget)
        self.panel.addLayout(camera_row)
        self.reset()

    def set_cameras(self, names, current):
        """Fill the camera list. Without names, offer a few numbered cameras."""
        self.camera_picker.clear()
        for i in range(max(len(names) or 4, current + 1)):
            self.camera_picker.addItem(names[i] if i < len(names) else f"Camera {i + 1}")
        self.camera_picker.setCurrentIndex(current)

    def camera_starting(self):
        """Called when a camera is about to start, keeping any sides already captured."""
        self._reading = None
        self.preview.show_message("Starting the camera...")
        self.capture_button.setEnabled(False)
        if self._samples:
            self.status.setText(
                "Sides you already captured came from the other camera. If colours look "
                "wrong on the next screen, scan again."
            )

    def reset(self):
        self._samples = {}
        self._reading = None
        self._refresh()

    def on_frame(self, frame, reading):
        self._reading = reading
        self.preview.show_frame(frame, reading)
        self.capture_button.setEnabled(len(self._samples) < 6)

    def on_camera_failed(self, message):
        self._reading = None
        self.preview.show_message(message)
        self.capture_button.setEnabled(False)

    def capture(self):
        if self._reading is None or len(self._samples) == 6:
            return
        colors = self._reading.colors
        repeated = [
            FACE_WORDS[face]
            for face, other in self._samples.items()
            if np.linalg.norm(other[4] - colors[4]) < 15
        ]
        self._samples[SCAN_STEPS[len(self._samples)][0]] = colors
        self._refresh()
        if repeated:
            self.status.setText(
                f"That centre looks the same as the {repeated[0]} one. "
                "If you forgot to turn the cube, undo."
            )
        if len(self._samples) == 6:
            self.finished.emit(np.concatenate([self._samples[face] for face in FACES]))

    def undo(self):
        if self._samples:
            self._samples.popitem()
            self._refresh()

    def _refresh(self):
        done = len(self._samples)
        face, title, text = SCAN_STEPS[min(done, 5)]
        self.step.setText(f"Side {min(done + 1, 6)} of 6")
        self.title.setText(title)
        self.help.setText(text)
        self.status.setText("")
        self.undo_button.setEnabled(done > 0)
        self.capture_button.setEnabled(self._reading is not None and done < 6)
        # Rough colours only: the real decision needs all six sides.
        self.net.active_face = face if done < 6 else None
        self.net.state = "".join(
            "".join(nearest_name(color)[0] for color in self._samples[face])
            if face in self._samples
            else "?" * 9
            for face in FACES
        )
        self.net.update()


class CheckPage(Page):
    confirmed = pyqtSignal(str)
    rescan = pyqtSignal()

    def __init__(self):
        self.net = NetView(letters=True)
        super().__init__(self.net)
        self.net.clicked.connect(self.paint_sticker)
        self._brush = "U"
        self._brushes = {}

        self.help = make_label()
        self.status = make_label(name="status")
        self.solve_button = make_button(
            "Solve", lambda: self.confirmed.emit(self.net.state), "primary"
        )
        grid = QGridLayout()
        for i, face in enumerate(FACES):
            brush = make_button("", lambda face=face: self.pick_color(face))
            brush.setCheckable(True)
            self._brushes[face] = brush
            grid.addWidget(brush, i // 2, i % 2)

        self.panel.addWidget(make_label("Check the colours", "title"))
        self.panel.addWidget(self.help)
        self.panel.addLayout(grid)
        self.panel.addStretch(1)
        self.panel.addWidget(self.status)
        self.panel.addWidget(self.solve_button)
        self.panel.addWidget(make_button("Scan again", self.rescan.emit))

    def load(self, state, names, doubtful=(), note=""):
        self.net.state, self.net.names, self.net.doubtful = state, names, set(doubtful)
        if "?" in state:
            text = (
                f"Hold the cube with {names['U']} on top and {names['F']} in front. "
                "Pick a colour, then click the stickers that have it. "
                "The picture is the cube unfolded flat."
            )
        else:
            text = "Compare this with your cube. To fix a sticker, pick a colour and click it."
            if doubtful:
                text += " Outlined stickers were hard to read, so look at those first."
        self.help.setText(text)
        for face, brush in self._brushes.items():
            swatch = QPixmap(16, 16)
            swatch.fill(QColor(*PALETTE[names[face]]))
            brush.setIcon(QIcon(swatch))
        self.pick_color("U")
        self._refresh()
        if note:
            self.status.setText(note)

    def pick_color(self, face):
        self._brush = face
        for other, brush in self._brushes.items():
            brush.setChecked(other == face)

    def paint_sticker(self, i):
        if i % 9 == 4:
            self.status.setText("Centres never move, so they cannot be changed.")
            return
        self.net.state = self.net.state[:i] + self._brush + self.net.state[i + 1 :]
        self.net.doubtful.discard(i)
        self._refresh()

    def _refresh(self):
        counts = {face: self.net.state.count(face) for face in FACES}
        for face, brush in self._brushes.items():
            brush.setText(f"{self.net.names[face].title()}  {counts[face]}/9")
        ready = all(count == 9 for count in counts.values())
        self.solve_button.setEnabled(ready)
        self.status.setText("" if ready else "Each colour needs exactly 9 stickers.")
        self.net.update()


class SolvePage(Page):
    restart = pyqtSignal()

    def __init__(self):
        self.cube = CubeView()
        super().__init__(self.cube)
        self.moves = []
        self._states, self._chips = [], []
        self._at = 0
        self._names = {}
        self._player = QTimer(self)
        self._player.setInterval(1100)
        self._player.timeout.connect(self._play_step)

        self.step = make_label(name="step")
        self.title = make_label(name="title")
        self.help = make_label()
        self.hold = make_label(name="muted")
        self._grid = QGridLayout()
        self._grid.setSpacing(6)
        self.next_button = make_button("Next move", self.next, "primary")
        self.back_button = make_button("Back", self.back)
        self.play_button = make_button("Play", self.toggle_play)
        row = QHBoxLayout()
        row.addWidget(self.back_button)
        row.addWidget(self.play_button)

        for widget in (self.step, self.title, self.help, self.hold):
            self.panel.addWidget(widget)
        self.panel.addLayout(self._grid)
        self.panel.addStretch(1)
        self.panel.addWidget(self.next_button)
        self.panel.addLayout(row)
        self.panel.addWidget(make_button("Solve another cube", self.restart.emit))

    def load(self, solution, names):
        self.stop()
        self.moves, self._names = solution.moves, names
        self._states = [solution.state]
        for move in self.moves:
            self._states.append(apply_move(self._states[-1], move))
        hold = (
            f"Hold the cube with {names['U']} on top and {names['F']} facing you, and keep it "
            "that way. Drag the picture to look around it."
        )
        if solution.repaired:
            hold += " A side was scanned sideways and has been corrected, so check the picture."
        self.hold.setText(hold)
        for chip in self._chips:
            self._grid.removeWidget(chip)
            chip.deleteLater()
        self._chips = []
        for i, move in enumerate(self.moves):
            chip = make_button(move, lambda i=i: self.jump(i), "move")
            chip.setCheckable(True)
            self._chips.append(chip)
            self._grid.addWidget(chip, i // 6, i % 6)
        self.jump(0)

    def next(self):
        if self._at < len(self.moves):
            self.cube.set_cube(self._states[self._at], self._names)
            self.cube.animate(self.moves[self._at])
            self._at += 1
            self._refresh()

    def back(self):
        self.stop()
        if self._at > 0:
            self.cube.set_cube(self._states[self._at], self._names)
            self._at -= 1
            self.cube.animate(invert([self.moves[self._at]])[0])
            self._refresh()

    def jump(self, i):
        self.stop()
        self._at = i
        self.cube.set_cube(self._states[i], self._names)
        self._refresh()

    def toggle_play(self):
        if self._player.isActive():
            self.stop()
        else:
            self._player.start()
            self.play_button.setText("Pause")
            self._play_step()

    def stop(self):
        self._player.stop()
        self.play_button.setText("Play")

    def _play_step(self):
        self.next()
        if self._at == len(self.moves):
            self.stop()

    def _refresh(self):
        total = len(self.moves)
        done = self._at == total
        self.back_button.setEnabled(self._at > 0)
        self.next_button.setEnabled(not done)
        self.play_button.setEnabled(not done)
        if done:
            self.step.setText(f"{total} of {total} moves done" if total else "No moves needed")
            self.title.setText("Solved")
            self.help.setText("Every side should now be one colour.")
        else:
            move = self.moves[self._at]
            self.step.setText(f"Next: move {self._at + 1} of {total}")
            self.title.setText(move)
            self.help.setText(describe(move))
        for i, chip in enumerate(self._chips):
            chip.setChecked(i == self._at)
