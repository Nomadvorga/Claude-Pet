import argparse
import sys

from PySide6.QtCore import QElapsedTimer, QPoint, QRect, QSettings, Qt, QTime, QTimer
from PySide6.QtGui import (
    QActionGroup,
    QColor,
    QCursor,
    QGuiApplication,
    QIcon,
    QPainter,
    QPixmap,
    QRegion,
)
from PySide6.QtWidgets import QApplication, QMenu, QSystemTrayIcon, QWidget

from . import sprites
from .brain import Bounds, Brain
from .music import MusicWatcher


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
DANCE_TO = (
    ("Music only (not films or YouTube)", "music"),
    ("Anything with a steady beat", "any"),
    ("Never", "off"),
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


def tray_icon(hat):
    """The pet's face as a square icon."""
    side = sprites.WIDTH * 4
    canvas = render_pixmap(sprites.View(hat=hat), 4)
    return QIcon(canvas.copy(sprites.PAD_X * 4, canvas.height() - side, side, side))


class PetWindow(QWidget):
    def __init__(self, scale, mask=True, settings=None, watcher=None):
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

        self.settings = settings if settings is not None else QSettings("clawdpet", "clawdpet")
        self.brain.hat = self.settings.value("hat", False, type=bool)
        self.party = False
        self.song = None
        self.watcher = watcher
        if watcher is not None:
            watcher.mode = self.settings.value("dance_to", watcher.mode, type=str)
            saved = self.settings.value("always_dance_to") or []
            watcher.always.update([saved] if isinstance(saved, str) else saved)
        self.menu = self.build_menu()
        self.tray = None
        if QSystemTrayIcon.isSystemTrayAvailable():
            self.tray = QSystemTrayIcon(tray_icon(self.brain.hat), self)
            self.tray.setToolTip("clawdpet")
            self.tray.setContextMenu(self.menu)
            self.tray.show()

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
        playing, beats = self.watcher.poll() if self.watcher is not None else (False, ())
        self.brain.set_music(self.party or playing)
        if playing:
            self.brain.energy = self.watcher.energy
            if self.song not in (None, self.watcher.what):
                self.brain.new_song()
            self.song = self.watcher.what
        for strength in beats:
            self.brain.beat(strength)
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

    def build_menu(self):
        """The menu shown by a right-click on the pet and by the tray icon."""
        menu = QMenu(self)
        self.status_line = menu.addAction("")
        self.status_line.setEnabled(False)
        self.status_line.setVisible(self.watcher is not None)

        # For a player the pet doesn't know: the user can say it plays music.
        self.always_action = menu.addAction("")
        self.always_action.setCheckable(True)
        self.always_action.setVisible(False)
        self.always_action.triggered.connect(self.set_always)

        self.hat_action = menu.addAction("New Year hat")
        self.hat_action.setCheckable(True)
        self.hat_action.setChecked(self.brain.hat)
        self.hat_action.toggled.connect(self.set_hat)

        if self.watcher is not None:
            dance_to = menu.addMenu("Dance to")
            group = QActionGroup(dance_to)
            for label, mode in DANCE_TO:
                action = dance_to.addAction(label)
                action.setCheckable(True)
                action.setChecked(mode == self.watcher.mode)
                action.triggered.connect(lambda checked=False, mode=mode: self.set_dance_to(mode))
                group.addAction(action)

        self.party_action = menu.addAction("Party mode")
        self.party_action.setCheckable(True)
        self.party_action.toggled.connect(self.set_party)

        actions = menu.addMenu("Do")
        for label, name in MENU_ACTIONS:
            actions.addAction(label, lambda name=name: self.brain.do(name))
        menu.addSeparator()
        menu.addAction("Quit", QApplication.quit)
        menu.aboutToShow.connect(self.refresh_menu)
        return menu

    def refresh_menu(self):
        if self.watcher is None:
            return
        self.status_line.setText(self.watcher.status)
        app = self.watcher.app
        self.always_app = app.lower()
        self.always_action.setVisible(bool(app) and self.watcher.mode == "music")
        self.always_action.setText(f"Always dance to {app[:40]}")
        self.always_action.setChecked(self.always_app in self.watcher.always)

    def set_always(self, on):
        if on:
            self.watcher.always.add(self.always_app)
        else:
            self.watcher.always.discard(self.always_app)
        self.settings.setValue("always_dance_to", sorted(self.watcher.always))

    def set_hat(self, on):
        self.brain.hat = bool(on)
        self.settings.setValue("hat", self.brain.hat)
        if self.tray is not None:
            self.tray.setIcon(tray_icon(self.brain.hat))

    def set_dance_to(self, mode):
        self.watcher.mode = mode
        self.settings.setValue("dance_to", mode)

    def set_party(self, on):
        self.party = bool(on)

    def contextMenuEvent(self, event):
        self.menu.exec(event.globalPos())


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
    watcher = MusicWatcher()
    window = PetWindow(max(1, args.scale), mask=not args.no_mask, watcher=watcher)
    window.party_action.setChecked(args.party)
    watcher.start()
    app.aboutToQuit.connect(watcher.stop)
    window.show()
    if args.quit_after > 0:
        QTimer.singleShot(int(args.quit_after * 1000), app.quit)
    sys.exit(app.exec())
