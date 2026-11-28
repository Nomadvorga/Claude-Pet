import argparse
import sys

from PySide6.QtCore import QElapsedTimer, QPoint, QRect, Qt, QTime, QTimer
from PySide6.QtGui import QColor, QCursor, QGuiApplication, QPainter, QPixmap, QRegion
from PySide6.QtWidgets import QApplication, QMenu, QWidget

from . import sprites
from .brain import Bounds, Brain


MENU_ACTIONS = (
    ("Dance", "hum"),
    ("Jump", "jump"),
    ("Flip", "flip"),
    ("Spin", "spin"),
    ("Wave", "wave"),
    ("Run", "run"),
    ("Moonwalk", "moonwalk"),
    ("Peek", "peek"),
    ("Stretch", "stretch"),
    ("Sit", "sit"),
    ("Sleep", "sleep"),
)
CLICK_SLOP = 4


def render_pixmap(view, scale):
    grid = sprites.compose(view)
    pixmap = QPixmap(sprites.CANVAS_W * scale, sprites.CANVAS_H * scale)
    pixmap.fill(Qt.GlobalColor.transparent)
    painter = QPainter(pixmap)
    for row, line in enumerate(grid):
        for col, cell in enumerate(line):
            if cell != ".":
                painter.fillRect(col * scale, row * scale, scale, scale, QColor(sprites.COLORS[cell]))
    painter.end()
    return pixmap


def opaque_region(view, scale):
    """The drawn pixels of a view, so clicks on the empty space around the pet pass through."""
    region = QRegion()
    for row, line in enumerate(sprites.compose(view)):
        col = 0
        while col < len(line):
            if line[col] == ".":
                col += 1
                continue
            start = col
            while col < len(line) and line[col] != ".":
                col += 1
            region += QRect(start * scale, row * scale, (col - start) * scale, scale)
    return region


class PetWindow(QWidget):
    def __init__(self, scale, mask=True):
        super().__init__()
        self.setWindowFlags(
            Qt.WindowType.FramelessWindowHint
            | Qt.WindowType.WindowStaysOnTopHint
            | Qt.WindowType.Tool
            | Qt.WindowType.NoDropShadowWindowHint
        )
        self.setAttribute(Qt.WidgetAttribute.WA_TranslucentBackground)
        self.setAttribute(Qt.WidgetAttribute.WA_ShowWithoutActivating)
        # Without this, macOS hides tool windows whenever another app is active.
        self.setAttribute(Qt.WidgetAttribute.WA_MacAlwaysShowToolWindow)
        self.setCursor(Qt.CursorShape.OpenHandCursor)
        self.setMouseTracking(True)

        self.scale = scale
        self.use_mask = mask
        self.resize(sprites.CANVAS_W * scale, sprites.CANVAS_H * scale)
        self.drawn = {}
        self.shown = None
        self.drag_offset = QPoint()
        self.press_pos = None
        self.dragging = False
        self.hover_x = None

        area = QGuiApplication.primaryScreen().availableGeometry()
        bounds = Bounds(area.left(), area.right() + 1, area.top(), area.bottom() + 1)
        self.brain = Brain(bounds, sprites.WIDTH * scale, sprites.HEIGHT * scale)

        self.elapsed = QElapsedTimer()
        self.elapsed.start()
        self.timer = QTimer(self)
        self.timer.timeout.connect(self.step)
        self.timer.start(16)
        self.step()

    def step(self):
        dt = min(self.elapsed.restart() / 1000.0, 0.1)
        cursor = QCursor.pos()
        self.brain.cursor = (cursor.x(), cursor.y())
        hour = QTime.currentTime().hour()
        self.brain.night = hour >= 23 or hour < 7
        self.brain.tick(dt)
        self.move(
            round(self.brain.x) - sprites.PAD_X * self.scale,
            round(self.brain.y) - sprites.PAD_TOP * self.scale,
        )
        view = self.brain.view()
        if view != self.shown:
            self.shown = view
            if len(self.drawn) > 600:
                self.drawn.clear()
            if view not in self.drawn:
                self.drawn[view] = (render_pixmap(view, self.scale), opaque_region(view, self.scale))
            if self.use_mask:
                self.setMask(self.drawn[view][1])
            self.update()

    def paintEvent(self, event):
        QPainter(self).drawPixmap(0, 0, self.drawn[self.shown][0])

    def mousePressEvent(self, event):
        if event.button() == Qt.MouseButton.LeftButton:
            self.press_pos = event.globalPosition().toPoint()
            self.drag_offset = self.press_pos - QPoint(round(self.brain.x), round(self.brain.y))
            self.dragging = False
            self.brain.grab()
            self.setCursor(Qt.CursorShape.ClosedHandCursor)

    def mouseMoveEvent(self, event):
        pos = event.globalPosition().toPoint()
        if event.buttons() & Qt.MouseButton.LeftButton and self.press_pos is not None:
            if (pos - self.press_pos).manhattanLength() > CLICK_SLOP:
                self.dragging = True
            if self.dragging:
                target = pos - self.drag_offset
                self.brain.drag_to(target.x(), target.y())
        elif not event.buttons():
            if self.hover_x is not None:
                self.brain.stroke(pos.x() - self.hover_x)
            self.hover_x = pos.x()

    def leaveEvent(self, event):
        self.hover_x = None

    def mouseReleaseEvent(self, event):
        if event.button() == Qt.MouseButton.LeftButton:
            if self.dragging:
                self.brain.release()
            else:
                self.brain.poke()
            self.press_pos = None
            self.dragging = False
            self.setCursor(Qt.CursorShape.OpenHandCursor)

    def contextMenuEvent(self, event):
        menu = QMenu(self)
        for label, name in MENU_ACTIONS:
            menu.addAction(label, lambda name=name: self.brain.do(name))
        menu.addSeparator()
        party = menu.addAction("Party mode")
        party.setCheckable(True)
        party.setChecked(self.brain.music)
        party.toggled.connect(self.brain.set_music)
        menu.addSeparator()
        menu.addAction("Quit", QApplication.quit)
        menu.exec(event.globalPos())


def main():
    parser = argparse.ArgumentParser(prog="clawdpet", description="A small desktop pet.")
    parser.add_argument("--scale", type=int, default=6, help="screen pixels per sprite pixel")
    parser.add_argument("--party", action="store_true", help="start dancing straight away")
    parser.add_argument("--no-mask", action="store_true", help="keep the whole window clickable")
    parser.add_argument("--quit-after", type=float, default=0, help="exit after this many seconds")
    args = parser.parse_args()

    # Whole-number scaling keeps every sprite pixel the same size at 125% or 150% display zoom.
    QGuiApplication.setHighDpiScaleFactorRoundingPolicy(
        Qt.HighDpiScaleFactorRoundingPolicy.Round
    )
    app = QApplication(sys.argv[:1])
    app.setQuitOnLastWindowClosed(True)
    window = PetWindow(max(1, args.scale), mask=not args.no_mask)
    window.brain.set_music(args.party)
    window.show()
    if args.quit_after > 0:
        QTimer.singleShot(int(args.quit_after * 1000), app.quit)
    sys.exit(app.exec())
