import os

import pytest

os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")

pytest.importorskip("PySide6")

from PySide6.QtCore import QPoint, Qt  # noqa: E402
from PySide6.QtGui import QColor  # noqa: E402
from PySide6.QtTest import QTest  # noqa: E402
from PySide6.QtWidgets import QApplication  # noqa: E402

from clawdpet import sprites  # noqa: E402
from clawdpet.app import PetWindow  # noqa: E402


@pytest.fixture(scope="module")
def app():
    return QApplication.instance() or QApplication([])


def test_window_draws_the_pet_on_a_transparent_background(app):
    window = PetWindow(scale=6)
    window.show()
    window.step()
    image = window.grab().toImage()

    assert (image.width(), image.height()) == (sprites.WIDTH * 6, sprites.HEIGHT * 6)
    assert image.pixelColor(0, 0).alpha() == 0
    assert image.pixelColor(image.width() // 2, image.height() // 2) == QColor(sprites.BODY_COLOR)
    assert window.y() + window.height() == window.brain.bounds.floor
    window.close()


def test_dragging_with_the_mouse_lifts_the_pet_and_releasing_drops_it(app):
    window = PetWindow(scale=6)
    window.show()
    window.timer.stop()
    centre = QPoint(window.width() // 2, window.height() // 2)

    QTest.mousePress(window, Qt.MouseButton.LeftButton, pos=centre)
    assert window.brain.state == "held"
    window.brain.drag_to(window.brain.x, window.brain.bounds.top + 50)
    window.step()
    assert window.y() == window.brain.bounds.top + 50

    QTest.mouseRelease(window, Qt.MouseButton.LeftButton, pos=centre)
    assert window.brain.state == "fall"
    for _ in range(200):
        window.brain.tick(1 / 60)
    assert window.brain.y == window.brain.ground_y
    window.close()
