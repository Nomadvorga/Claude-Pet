import os

import pytest

os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")

pytest.importorskip("PySide6")

from PySide6.QtCore import QPoint, Qt  # noqa: E402
from PySide6.QtGui import QColor  # noqa: E402
from PySide6.QtTest import QTest  # noqa: E402
from PySide6.QtWidgets import QApplication  # noqa: E402

from clawdpet import sprites  # noqa: E402
from clawdpet.app import MENU_ACTIONS, PetWindow, opaque_region  # noqa: E402
from clawdpet.sprites import View  # noqa: E402


@pytest.fixture(scope="module")
def app():
    return QApplication.instance() or QApplication([])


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
