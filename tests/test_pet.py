import random

from clawdpet import sprites
from clawdpet.brain import Bounds, Brain

BOUNDS = Bounds(left=0, right=800, top=0, floor=600)


def make_brain(seed=1):
    return Brain(BOUNDS, width=96, height=60, rng=random.Random(seed))


def test_every_frame_has_the_same_size_and_two_eyes():
    for pose in sprites.POSES:
        for facing in (-1, 0, 1):
            frame = sprites.frame_for(pose, facing)
            assert len(frame) == sprites.HEIGHT
            assert all(len(row) == sprites.WIDTH for row in frame)
            eye_columns = {col for row in frame for col, cell in enumerate(row) if cell == "K"}
            assert len(eye_columns) == 2


def test_feet_touch_the_bottom_row_in_every_pose():
    for pose in sprites.POSES:
        assert "O" in sprites.frame_for(pose)[-1]


def test_pet_stays_on_the_floor_and_inside_the_screen():
    for seed in range(5):
        brain = make_brain(seed)
        states = set()
        for _ in range(60 * 120):
            brain.tick(1 / 60)
            states.add(brain.state)
            assert BOUNDS.left <= brain.x <= BOUNDS.right - brain.width
            assert brain.y == brain.ground_y
        assert states == {"idle", "walk"}


def test_walking_moves_in_the_facing_direction():
    brain = make_brain()
    brain.state, brain.facing, brain.state_left, brain.x = "walk", 1, 10.0, 100.0
    brain.tick(0.5)
    assert brain.x > 100.0
    assert brain.pose() in ("walk_a", "walk_b")


def test_dragged_pet_follows_the_mouse_then_falls_back_to_the_floor():
    brain = make_brain()
    brain.grab()
    brain.drag_to(300, 100)
    brain.tick(1.0)
    assert (brain.x, brain.y) == (300, 100)
    assert brain.pose() == "held"

    brain.release()
    brain.tick(1 / 60)
    assert brain.state == "fall" and brain.y > 100
    for _ in range(120):
        brain.tick(1 / 60)
    assert brain.y == brain.ground_y
    assert brain.state != "fall"


def test_drag_is_clamped_to_the_screen():
    brain = make_brain()
    brain.grab()
    brain.drag_to(-500, 5000)
    assert brain.x == BOUNDS.left
    assert brain.y == brain.ground_y
    brain.drag_to(5000, -500)
    assert brain.x == BOUNDS.right - brain.width
    assert brain.y == BOUNDS.top
