"""Recreate the README screenshots from simulated camera frames.

Run from the project folder:  python -m scripts.make_readme_images
"""

from pathlib import Path

from PyQt6.QtCore import QRect, Qt
from PyQt6.QtGui import QColor, QFont, QImage, QPainter
from PyQt6.QtTest import QTest
from PyQt6.QtWidgets import QApplication

from cube_solver.cube import FACES, SOLVED, apply_moves
from cube_solver.ui.main_window import DEFAULT_NAMES, MainWindow
from cube_solver.ui.theme import BACKGROUND, STYLE
from cube_solver.ui.widgets import CubeView
from cube_solver.vision import read_face
from tests.synthetic import render_face

OUTPUT = Path(__file__).resolve().parents[2] / "docs" / "images"
SCRAMBLE = "R U2 F' L D B2 R' U F2 D' L2 B".split()


def draw_moves():
    """One picture showing each of the six clockwise moves partway through."""
    size = 420
    sheet = QImage(size * 3, (size + 40) * 2, QImage.Format.Format_RGB32)
    sheet.fill(QColor(BACKGROUND))
    painter = QPainter(sheet)
    painter.setPen(QColor("white"))
    painter.setFont(QFont("Segoe UI", 20))
    for i, (move, name) in enumerate(
        {"R": "right", "U": "up", "F": "front", "L": "left", "D": "down", "B": "back"}.items()
    ):
        cube = CubeView()
        cube.resize(size, size)
        cube.set_cube(SOLVED, DEFAULT_NAMES)
        cube.animate(move)
        cube._animation.pause()
        cube._angle = -35.0
        x, y = i % 3 * size, i // 3 * (size + 40)
        painter.drawPixmap(x, y + 40, cube.grab())
        painter.drawText(QRect(x, y, size, 50), Qt.AlignmentFlag.AlignCenter, f"{move}  ({name})")
    painter.end()
    sheet.save(str(OUTPUT / "moves.png"))


def main():
    app = QApplication([])
    app.setStyleSheet(STYLE)
    window = MainWindow()
    window.setAttribute(Qt.WidgetAttribute.WA_DontShowOnScreen)
    window.show()
    # A made-up camera list, so the pictures never show the real devices on this PC.
    window.scan_page.set_cameras(["Webcam"], 0)

    def save(name):
        app.processEvents()
        window.grab().save(str(OUTPUT / f"{name}.png"))

    state = apply_moves(SOLVED, SCRAMBLE)
    for step, face in enumerate("FRBLUD"):
        start = FACES.index(face) * 9
        frame = render_face(state[start : start + 9], angle=(4, -9, 6, 3, -4, 8)[step])
        window.scan_page.on_frame(frame, read_face(frame))
        if step == 2:
            save("scan")
        window.scan_page.capture()
    save("check")

    window.check_page.solve_button.click()
    window.solver.wait()
    app.processEvents()
    for _ in range(4):
        window.solve_page.next()
    QTest.qWait(200)  # stop halfway through a turn
    save("solve")
    window.close()
    draw_moves()


if __name__ == "__main__":
    main()
