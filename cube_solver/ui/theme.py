"""Colours and the Qt stylesheet."""

BACKGROUND = "#15171c"
PANEL = "#1e2128"
LINE = "#343944"
TEXT = "#eceef2"
MUTED = "#a2a9b6"
ACCENT = "#ffc83d"
WARNING = "#ff8a5c"
EMPTY = "#3a3f4b"

STYLE = f"""
QWidget {{ background: {BACKGROUND}; color: {TEXT}; font-family: 'Segoe UI', sans-serif; font-size: 14px; }}
QFrame#panel, QFrame#panel QLabel {{ background: {PANEL}; }}
QFrame#panel {{ border-radius: 10px; }}
QLabel#step {{ color: {ACCENT}; font-weight: 600; }}
QLabel#title {{ font-size: 24px; font-weight: 600; }}
QLabel#muted {{ color: {MUTED}; }}
QLabel#status {{ color: {WARNING}; }}
QPushButton {{ background: #2a2e38; border: 1px solid {LINE}; border-radius: 6px; padding: 9px 12px; }}
QPushButton:hover {{ background: #353a46; }}
QPushButton:focus {{ border-color: {ACCENT}; }}
QPushButton:disabled {{ color: #6c7280; background: #22252d; }}
QPushButton:checked {{ border: 2px solid {ACCENT}; }}
QPushButton#primary {{ background: {ACCENT}; color: #1b1605; font-weight: 600; border: none; padding: 12px; }}
QPushButton#primary:hover {{ background: #ffd766; }}
QPushButton#primary:disabled {{ background: #4a4230; color: #8d8468; }}
QPushButton#move {{ padding: 7px 0; font-weight: 600; }}
QComboBox {{ background: #2a2e38; border: 1px solid {LINE}; border-radius: 6px; padding: 7px 10px; }}
QComboBox QAbstractItemView {{ background: #2a2e38; selection-background-color: #3d4350; }}
"""
