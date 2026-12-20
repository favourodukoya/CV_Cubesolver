"""Walk through the whole window with fake camera frames."""

import os

import pytest

os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")

from PyQt6.QtWidgets import QApplication

from cube_solver.cube import FACES, SOLVED, rotate_face
from cube_solver.ui.camera import CameraThread
from cube_solver.ui.main_window import DEFAULT_NAMES, MainWindow
from cube_solver.vision import read_face
from tests.synthetic import render_face
from tests.test_cube import scramble


@pytest.fixture(scope="module")
def app():
    return QApplication.instance() or QApplication([])


@pytest.fixture
def window(app):
    window = MainWindow()
    yield window
    window.close()


def scan(window, state, order="FRBLUD"):
    for face in order:
        start = FACES.index(face) * 9
        frame = render_face(state[start : start + 9])
        window.scan_page.on_frame(frame, read_face(frame))
        window.scan_page.capture()


def press_solve(window):
    window.check_page.solve_button.click()
    assert window.solver.wait(10000)
    QApplication.processEvents()


@pytest.mark.parametrize("order", ["FRBLUD", "FLBRUD"], ids=["as told", "turned the wrong way"])
def test_scan_check_solve(window, order):
    state = scramble(5)
    scan(window, state, order)
    assert window.pages.currentWidget() is window.check_page
    assert window.check_page.net.state == state
    assert window.check_page.net.names["R"] == "red"
    press_solve(window)

    page = window.solve_page
    assert window.pages.currentWidget() is page
    page.next()
    page.back()
    page.cube.finish()
    assert page.cube.state == state
    for _ in page.moves:
        page.next()
    page.cube.finish()
    assert page.cube.state == SOLVED
    assert page.title.text() == "Solved"


def test_impossible_cube_is_reported(window):
    state = scramble(5)
    scan(window, state)
    page = window.check_page
    other = next(i for i in range(54) if i % 9 != 4 and state[i] != state[0])
    page.pick_color(state[other])
    page.paint_sticker(0)
    assert not page.solve_button.isEnabled()
    page.pick_color(state[0])
    page.paint_sticker(other)
    press_solve(window)
    assert window.pages.currentWidget() is page
    assert "cannot exist" in page.status.text()


def test_entering_by_hand(window):
    window.scan_page.by_hand.emit()
    page = window.check_page
    assert not page.solve_button.isEnabled()
    for i, letter in enumerate(SOLVED):
        page.pick_color(letter)
        page.paint_sticker(i)
    press_solve(window)
    assert window.solve_page.step.text() == "No moves needed"


def test_undo_goes_back_one_side(window):
    scan(window, SOLVED, "FR")
    window.scan_page.undo()
    assert window.scan_page.title.text() == "Right side"


def test_missing_camera_is_explained(window):
    messages = []
    camera = CameraThread(index=99)
    camera.failed.connect(messages.append)
    camera.run()
    window.scan_page.on_camera_failed(messages[0])
    assert "Could not open camera 99" in window.scan_page.preview.message
    assert not window.scan_page.capture_button.isEnabled()


def test_sideways_scan_is_mentioned(window):
    state = scramble(1)
    window._show_check(rotate_face(state[:9], 1) + state[9:], DEFAULT_NAMES)
    press_solve(window)
    assert window.solve_page.cube.state == state
    assert "sideways" in window.solve_page.hold.text()


class FakeCamera:
    """Stands in for the webcam so tests never switch a real one on."""

    started = []

    def __init__(self, index, parent):
        self.index = index
        self.frame_ready = self.failed = self

    def connect(self, *slot):
        pass

    disconnect = connect

    def start(self):
        FakeCamera.started.append(self.index)

    def stop(self):
        pass


def test_switching_camera_keeps_captured_sides(window, monkeypatch):
    monkeypatch.setattr("cube_solver.ui.main_window.CameraThread", FakeCamera)
    FakeCamera.started.clear()
    window.start_scan()
    scan(window, SOLVED, "FR")

    window.scan_page.set_cameras(["Built-in", "USB camera"], 0)
    window.scan_page.camera_picker.activated.emit(1)

    assert FakeCamera.started == [0, 1]
    assert window.scan_page.title.text() == "Back"  # still on side 3
    assert not window.scan_page.capture_button.isEnabled()  # until the new camera sends a frame
    assert "other camera" in window.scan_page.status.text()


def test_camera_list_without_names(window):
    window.scan_page.set_cameras([], 5)
    picker = window.scan_page.camera_picker
    assert picker.count() == 6
    assert picker.currentText() == "Camera 6"
