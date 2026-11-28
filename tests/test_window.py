import os

import pytest

os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")

pytest.importorskip("PySide6")

from PySide6.QtCore import QPoint, QSettings, Qt  # noqa: E402
from PySide6.QtGui import QColor  # noqa: E402
from PySide6.QtTest import QTest  # noqa: E402
from PySide6.QtWidgets import QApplication  # noqa: E402

from clawdpet import sprites  # noqa: E402
from clawdpet.app import MENU_ACTIONS, PetWindow, opaque_region  # noqa: E402
from clawdpet.sprites import View  # noqa: E402


@pytest.fixture(scope="module")
def app(tmp_path_factory):
    # Keep the tests away from the real saved settings.
    QSettings.setDefaultFormat(QSettings.Format.IniFormat)
    QSettings.setPath(
        QSettings.Format.IniFormat,
        QSettings.Scope.UserScope,
        str(tmp_path_factory.mktemp("settings")),
    )
    return QApplication.instance() or QApplication([])


class FakeWatcher:
    mode = "music"
    status = "Music: Band - Song"
    what = "Band - Song"
    energy = 0.5

    def __init__(self):
        self.playing = False
        self.beats = []
        self.always = set()
        self.app = ""

    def poll(self):
        beats, self.beats = self.beats, []
        return self.playing, beats


def test_window_draws_the_pet_on_a_transparent_background(app):
    window = PetWindow(scale=6)
    window.show()
    window.step()
    image = window.grab().toImage()

    assert (image.width(), image.height()) == (sprites.CANVAS_W * 6, sprites.CANVAS_H * 6)
    assert image.pixelColor(0, 0).alpha() == 0
    body = image.pixelColor(image.width() // 2, image.height() - sprites.HEIGHT * 3)
    assert body == QColor(sprites.BODY_COLOR)
    assert window.x() + sprites.PAD_X * 6 == round(window.brain.x)
    assert window.y() + window.height() == window.brain.bounds.floor
    window.close()


def test_dragging_with_the_mouse_lifts_the_pet_and_releasing_drops_it(app):
    window = PetWindow(scale=6)
    window.show()
    window.timer.stop()
    centre = QPoint(window.width() // 2, window.height() - sprites.HEIGHT * 3)

    QTest.mousePress(window, Qt.MouseButton.LeftButton, pos=centre)
    assert window.brain.state == "held"
    window.brain.drag_to(window.brain.x, window.brain.bounds.top + 50)
    window.step()
    assert window.y() + sprites.PAD_TOP * 6 == window.brain.bounds.top + 50

    QTest.mouseRelease(window, Qt.MouseButton.LeftButton, pos=centre)
    assert window.brain.state == "fall"
    for _ in range(200):
        window.brain.tick(1 / 60)
    assert window.brain.y == window.brain.ground_y
    window.close()


def test_only_the_drawn_pixels_take_clicks(app):
    region = opaque_region(View(particles=(("heart", 0, 0),)), 6)
    assert region.contains(QPoint(sprites.CANVAS_W * 3, sprites.CANVAS_H * 6 - 20))
    assert region.contains(QPoint(15, 10))
    assert not region.contains(QPoint(sprites.CANVAS_W * 3, 5))
    assert region.boundingRect().bottom() == sprites.CANVAS_H * 6 - 1


def test_a_click_without_dragging_is_a_poke_and_the_menu_actions_exist(app):
    window = PetWindow(scale=6)
    window.show()
    window.timer.stop()
    window.brain.do("sit")
    centre = QPoint(window.width() // 2, window.height() - 20)
    QTest.mouseClick(window, Qt.MouseButton.LeftButton, pos=centre)
    assert window.brain.act in ("love", "crouch")
    for _label, name in MENU_ACTIONS:
        fresh = PetWindow(scale=2)
        fresh.timer.stop()
        assert fresh.brain.do(name), name
        fresh.close()
    window.close()


def test_the_hat_can_be_switched_on_and_is_remembered(app, tmp_path):
    settings = QSettings(str(tmp_path / "pet.ini"), QSettings.Format.IniFormat)
    window = PetWindow(scale=6, settings=settings)
    window.timer.stop()
    assert not window.brain.hat
    window.brain.do("sit")
    window.hat_action.trigger()
    window.step()
    assert window.brain.view().hat
    image = window.grab().toImage()
    colours = {image.pixelColor(x, y).name().upper() for x in range(0, image.width(), 6) for y in range(0, image.height(), 6)}
    assert sprites.COLORS["H"] in colours and sprites.COLORS["W"] in colours
    window.close()

    settings.sync()
    again = PetWindow(scale=6, settings=QSettings(str(tmp_path / "pet.ini"), QSettings.Format.IniFormat))
    again.timer.stop()
    assert again.brain.hat and again.hat_action.isChecked()
    again.hat_action.trigger()
    assert not again.brain.hat
    again.close()


def test_the_hat_fits_on_every_pose(app):
    for pose in sprites.POSES:
        for flip in (False, True):
            grid = sprites.compose(View(pose, hat=True, flip=flip, dy=-3))
            hat = sum(row.count("H") + row.count("W") for row in grid)
            assert hat == sum(row.count("H") + row.count("W") for row in sprites.HAT), (pose, flip)
            body = sum(row.count("O") + row.count("K") for row in grid)
            assert body == sum(row.count("O") + row.count("K") for row in sprites.frame_for(pose))


def test_music_from_the_watcher_makes_the_pet_dance_on_its_beats(app, tmp_path):
    settings = QSettings(str(tmp_path / "pet.ini"), QSettings.Format.IniFormat)
    watcher = FakeWatcher()
    window = PetWindow(scale=6, settings=settings, watcher=watcher)
    window.timer.stop()
    window.brain.do("sit")
    window.step()
    assert window.brain.act == "sit"

    watcher.playing = True
    watcher.beats = [1.0, 1.0]
    window.step()
    assert window.brain.act == "dance" and window.brain.beat_i == 2

    window.brain.particles.clear()
    watcher.what = "Band - Next Song"
    watcher.energy = 0.9
    window.step()
    assert window.brain.energy == 0.9
    assert sum(p.glyph.startswith("note") for p in window.brain.particles) == 3

    watcher.playing = False
    window.step()
    assert window.brain.act != "dance"

    window.party_action.trigger()
    window.step()
    assert window.brain.act == "dance"

    window.refresh_menu()
    labels = [action.text() for action in window.menu.actions()]
    assert labels[0] == "Music: Band - Song"
    assert {"New Year hat", "Dance to", "Party mode", "Do", "Quit"} <= set(labels)
    assert not window.always_action.isVisible() or not watcher.app
    watcher.app = "SomePlayer.exe"
    window.refresh_menu()
    assert window.always_action.text() == "Always dance to SomePlayer.exe"
    assert not window.always_action.isChecked()
    window.always_action.trigger()
    assert watcher.always == {"someplayer.exe"}
    settings.sync()
    again = FakeWatcher()
    other = PetWindow(scale=6, settings=QSettings(str(tmp_path / "pet.ini"), QSettings.Format.IniFormat), watcher=again)
    other.timer.stop()
    assert again.always == {"someplayer.exe"}
    other.close()
    window.refresh_menu()
    assert window.always_action.isChecked()
    window.always_action.trigger()
    assert watcher.always == set()

    window.set_dance_to("any")
    assert watcher.mode == "any" and settings.value("dance_to") == "any"
    window.close()
