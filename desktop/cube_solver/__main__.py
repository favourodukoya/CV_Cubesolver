import argparse
import sys

from PyQt6.QtWidgets import QApplication

from .ui.main_window import MainWindow
from .ui.theme import STYLE


def main():
    parser = argparse.ArgumentParser(
        prog="cube_solver", description="Scan a Rubik's cube with a webcam and solve it."
    )
    parser.add_argument("--camera", type=int, default=0, help="camera number (default: 0)")
    args = parser.parse_args()

    app = QApplication(sys.argv[:1])
    app.setStyleSheet(STYLE)
    window = MainWindow(args.camera)
    window.show()
    window.start_scan()
    sys.exit(app.exec())


if __name__ == "__main__":
    main()
