import argparse
import sys

from PySide6.QtCore import QElapsedTimer, QPoint, Qt, QTimer
from PySide6.QtGui import QColor, QGuiApplication, QPainter, QPixmap
from PySide6.QtWidgets import QApplication, QMenu, QWidget

from . import sprites
from .brain import Bounds, Brain


def render_pixmap(pose, facing, scale):
    pixmap = QPixmap(sprites.WIDTH * scale, sprites.HEIGHT * scale)
    pixmap.fill(Qt.GlobalColor.transparent)
    colors = {"O": QColor(sprites.BODY_COLOR), "K": QColor(sprites.EYE_COLOR)}
    painter = QPainter(pixmap)
    for row, line in enumerate(sprites.frame_for(pose, facing)):
        for col, cell in enumerate(line):
            if cell in colors:
                painter.fillRect(col * scale, row * scale, scale, scale, colors[cell])
    painter.end()
    return pixmap


class PetWindow(QWidget):
    def __init__(self, scale):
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

        self.scale = scale
        self.resize(sprites.WIDTH * scale, sprites.HEIGHT * scale)
        self.pixmaps = {}
        self.shown = None
        self.drag_offset = QPoint()

        area = QGuiApplication.primaryScreen().availableGeometry()
        bounds = Bounds(area.left(), area.right() + 1, area.top(), area.bottom() + 1)
        self.brain = Brain(bounds, self.width(), self.height())

        self.elapsed = QElapsedTimer()
        self.elapsed.start()
        self.timer = QTimer(self)
        self.timer.timeout.connect(self.step)
        self.timer.start(16)
        self.step()

    def step(self):
        dt = min(self.elapsed.restart() / 1000.0, 0.1)
        self.brain.tick(dt)
        self.move(round(self.brain.x), round(self.brain.y))
        key = (self.brain.pose(), self.brain.facing)
        if key != self.shown:
            self.shown = key
            self.update()

    def paintEvent(self, event):
        if self.shown not in self.pixmaps:
            self.pixmaps[self.shown] = render_pixmap(*self.shown, self.scale)
        QPainter(self).drawPixmap(0, 0, self.pixmaps[self.shown])

    def mousePressEvent(self, event):
        if event.button() == Qt.MouseButton.LeftButton:
            self.drag_offset = event.globalPosition().toPoint() - self.pos()
            self.brain.grab()
            self.setCursor(Qt.CursorShape.ClosedHandCursor)

    def mouseMoveEvent(self, event):
        if event.buttons() & Qt.MouseButton.LeftButton:
            target = event.globalPosition().toPoint() - self.drag_offset
            self.brain.drag_to(target.x(), target.y())

    def mouseReleaseEvent(self, event):
        if event.button() == Qt.MouseButton.LeftButton:
            self.brain.release()
            self.setCursor(Qt.CursorShape.OpenHandCursor)

    def contextMenuEvent(self, event):
        menu = QMenu(self)
        menu.addAction("Quit", QApplication.quit)
        menu.exec(event.globalPos())


def main():
    parser = argparse.ArgumentParser(prog="clawdpet", description="A small desktop pet.")
    parser.add_argument("--scale", type=int, default=6, help="screen pixels per sprite pixel")
    parser.add_argument("--quit-after", type=float, default=0, help="exit after this many seconds")
    args = parser.parse_args()

    # Whole-number scaling keeps every sprite pixel the same size at 125% or 150% display zoom.
    QGuiApplication.setHighDpiScaleFactorRoundingPolicy(
        Qt.HighDpiScaleFactorRoundingPolicy.Round
    )
    app = QApplication(sys.argv[:1])
    app.setQuitOnLastWindowClosed(True)
    window = PetWindow(max(1, args.scale))
    window.show()
    if args.quit_after > 0:
        QTimer.singleShot(int(args.quit_after * 1000), app.quit)
    sys.exit(app.exec())
