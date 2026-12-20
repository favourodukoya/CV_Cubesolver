"""The window that ties the three screens, the camera and the solver together."""

import numpy as np
from PyQt6.QtCore import Qt, QThread, pyqtSignal
from PyQt6.QtGui import QKeySequence, QShortcut
from PyQt6.QtWidgets import QStackedWidget, QVBoxLayout, QWidget

from ..colors import classify
from ..cube import FACES, InvalidCubeError
from ..solver import solve, undo_wrong_turn
from .camera import CameraThread, QMediaDevices, camera_names
from .pages import CheckPage, ScanPage, SolvePage

DEFAULT_NAMES = dict(zip(FACES, ["white", "red", "green", "yellow", "orange", "blue"]))
DOUBTFUL_BELOW = 0.25


class SolverThread(QThread):
    solved = pyqtSignal(object)
    failed = pyqtSignal(str)

    def __init__(self, state, parent):
        super().__init__(parent)
        self._state = state

    def run(self):
        try:
            self.solved.emit(solve(self._state))
        except InvalidCubeError as error:
            self.failed.emit(f"This cube cannot exist. {error} Check the colours again.")


class MainWindow(QWidget):
    def __init__(self, camera_index=0):
        super().__init__()
        self.setWindowTitle("Cube Solver")
        self.resize(1080, 680)
        self._camera_index = camera_index
        self._camera = None
        self.solver = None
        self._names = DEFAULT_NAMES

        self.scan_page, self.check_page, self.solve_page = ScanPage(), CheckPage(), SolvePage()
        self.pages = QStackedWidget()
        for page in (self.scan_page, self.check_page, self.solve_page):
            self.pages.addWidget(page)
        layout = QVBoxLayout(self)
        layout.setContentsMargins(0, 0, 0, 0)
        layout.addWidget(self.pages)

        self.scan_page.finished.connect(self._on_scanned)
        self.scan_page.by_hand.connect(self._enter_by_hand)
        self.check_page.confirmed.connect(self._start_solving)
        self.check_page.rescan.connect(self.start_scan)
        self.solve_page.restart.connect(self.start_scan)
        self.scan_page.camera_chosen.connect(self._switch_camera)

        self._refresh_cameras()
        if QMediaDevices is not None:
            # Keep the list up to date when a camera is plugged in or removed.
            self._devices = QMediaDevices(self)
            self._devices.videoInputsChanged.connect(self._refresh_cameras)

        QShortcut(QKeySequence(Qt.Key.Key_Space), self.scan_page, self.scan_page.capture)
        QShortcut(QKeySequence(Qt.Key.Key_Right), self.solve_page, self.solve_page.next)
        QShortcut(QKeySequence(Qt.Key.Key_Left), self.solve_page, self.solve_page.back)

    # --- Scanning ---

    def start_scan(self):
        self._stop_camera()
        self.solve_page.stop()
        self.scan_page.reset()
        self.pages.setCurrentWidget(self.scan_page)
        self._start_camera()

    def _start_camera(self):
        self._stop_camera()
        self.scan_page.camera_starting()
        self._camera = CameraThread(self._camera_index, self)
        self._camera.frame_ready.connect(self.scan_page.on_frame)
        self._camera.failed.connect(self.scan_page.on_camera_failed)
        self._camera.start()

    def _stop_camera(self):
        if self._camera:
            self._camera.frame_ready.disconnect()
            self._camera.failed.disconnect()
            self._camera.stop()
            self._camera = None

    def _refresh_cameras(self):
        self.scan_page.set_cameras(camera_names(), self._camera_index)

    def _switch_camera(self, index):
        if index != self._camera_index:
            self._camera_index = index
            self._start_camera()

    def _on_scanned(self, samples):
        self._stop_camera()
        result = classify(samples)
        state, names, note = result.state, result.names, ""
        doubtful = np.flatnonzero(result.confidence < DOUBTFUL_BELOW).tolist()

        corrected = undo_wrong_turn(state)
        if corrected:
            # The right side (stickers 9-17) and left side (36-44) trade places.
            moved = {1: 27, 4: -27}
            doubtful = [i + moved.get(i // 9, 0) for i in doubtful]
            names = {**names, "R": names["L"], "L": names["R"]}
            state = corrected
            note = "The cube was turned the other way while scanning. That has been corrected."
        self._show_check(state, names, doubtful, note)

    def _enter_by_hand(self):
        self._stop_camera()
        blank = "".join("????" + face + "????" for face in FACES)
        self._show_check(blank, DEFAULT_NAMES)

    def _show_check(self, state, names, doubtful=(), note=""):
        self._names = names
        self.check_page.load(state, names, doubtful, note)
        self.pages.setCurrentWidget(self.check_page)

    # --- Solving ---

    def _start_solving(self, state):
        self.check_page.setEnabled(False)
        self.check_page.status.setText("Solving...")
        self.solver = SolverThread(state, self)
        self.solver.solved.connect(self._on_solved)
        self.solver.failed.connect(self._on_failed)
        self.solver.start()

    def _on_solved(self, solution):
        self.check_page.setEnabled(True)
        self.solve_page.load(solution, self._names)
        self.pages.setCurrentWidget(self.solve_page)

    def _on_failed(self, message):
        self.check_page.setEnabled(True)
        self.check_page.status.setText(message)

    def closeEvent(self, event):
        self._stop_camera()
        if self.solver:
            self.solver.wait()
        event.accept()
