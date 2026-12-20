"""Reads the webcam on its own thread so the window never freezes."""

import cv2
from PyQt6.QtCore import QThread, pyqtSignal

from ..vision import read_face

try:
    from PyQt6.QtMultimedia import QMediaDevices
except ImportError:  # some Linux builds of PyQt6 leave this part out
    QMediaDevices = None


def camera_names():
    """Names of the connected cameras, without switching any of them on.

    The list comes from Qt and the picture from OpenCV. On Windows both ask
    Media Foundation, so camera number 0 here is camera 0 for OpenCV too.
    Returns an empty list if Qt cannot tell us.
    """
    if QMediaDevices is None:
        return []
    return [device.description() for device in QMediaDevices.videoInputs()]


class CameraThread(QThread):
    frame_ready = pyqtSignal(object, object)  # BGR frame, FaceReading
    failed = pyqtSignal(str)

    def __init__(self, index=0, parent=None):
        super().__init__(parent)
        self._index = index

    def run(self):
        capture = cv2.VideoCapture(self._index)
        try:
            if not capture.isOpened():
                self.failed.emit(
                    f"Could not open camera {self._index}. Close other apps that use it, "
                    "or enter the colours by hand."
                )
                return
            while not self.isInterruptionRequested():
                ok, frame = capture.read()
                if not ok:
                    self.failed.emit("The camera stopped sending pictures.")
                    return
                self.frame_ready.emit(frame, read_face(frame))
        finally:
            capture.release()

    def stop(self):
        self.requestInterruption()
        self.wait()
