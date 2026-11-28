import random

import pytest

from clawdpet import sprites
from clawdpet.brain import ACT_TIMES, CALM_MOVES, CHOICES, DANCE_MOVES, WILD_MOVES, Bounds, Brain
from clawdpet.sprites import View

BOUNDS = Bounds(left=0, right=800, top=0, floor=600)
FRAME = 1 / 60


def make_brain(seed=1):
    return Brain(BOUNDS, width=96, height=60, rng=random.Random(seed))


def run(brain, seconds):
    for _ in range(round(seconds / FRAME)):
        brain.tick(FRAME)


def test_every_frame_has_the_same_size_and_eyes():
    for pose in sprites.POSES:
        for facing in (-1, 0, 1):
            frame = sprites.frame_for(pose, facing)
            assert len(frame) == sprites.HEIGHT
            assert all(len(row) == sprites.WIDTH for row in frame)
            eyes = sum(row.count("K") for row in frame)
            assert eyes == 0 if pose == "back" else eyes >= 2


def test_feet_touch_the_bottom_row_in_every_pose():
    for pose in sprites.POSES:
        assert "O" in sprites.frame_for(pose)[-1]


def test_canvas_keeps_the_pet_at_the_bottom_and_clips_what_sticks_out():
    plain = sprites.compose(View())
    assert len(plain) == sprites.CANVAS_H
    assert all(len(row) == sprites.CANVAS_W for row in plain)
    assert "O" in plain[-1]
    assert set("".join(plain[: sprites.PAD_TOP])) == {"."}

    sunk = sprites.compose(View(dy=5))
    assert sum(row.count("O") for row in sunk) < sum(row.count("O") for row in plain)
    flipped = sprites.compose(View(flip=True))
    assert "O" not in flipped[-1]
    with_note = sprites.compose(View(particles=(("note_b", 0, 0), ("heart", 22, -2))))
    assert "B" in with_note[0] and "P" in with_note[0]


def test_pet_stays_inside_the_screen_and_does_many_different_things():
    seen = set()
    for seed in range(8):
        brain = make_brain(seed)
        brain.cursor = (400, 300)
        for _ in range(60 * 240):
            brain.tick(FRAME)
            seen.add(brain.act or brain.state)
            assert BOUNDS.left <= brain.x <= BOUNDS.right - brain.width
            assert BOUNDS.top <= brain.y <= brain.ground_y
            sprites.compose(brain.view())
        if brain.state == "fall":
            run(brain, 2)
        assert brain.y == brain.ground_y
    assert seen >= {"idle", "walk", "fall", "wave", "sit", "sleep", "spin", "peek", "hum", "cheer"}


def test_every_action_can_be_started_and_ends():
    for name in sorted(set(ACT_TIMES) | set(CHOICES) | {"chase"}):
        brain = make_brain()
        brain.cursor = (700, 580)
        assert brain.do(name), name
        started = brain.act or brain.state
        assert started != "idle", name
        for _ in range(60 * 60):
            brain.tick(FRAME)
            sprites.compose(brain.view())
            if (brain.act or brain.state) != started:
                break
        assert (brain.act or brain.state) != started, name
    assert not make_brain().do("no such action")


def test_walking_moves_in_the_facing_direction():
    brain = make_brain()
    brain.state, brain.facing, brain.state_left, brain.x = "walk", 1, 10.0, 100.0
    brain.tick(0.5)
    assert brain.x > 100.0
    assert brain.pose() in ("walk_a", "walk_b")


def test_chasing_runs_to_the_mouse_and_cheers():
    brain = make_brain()
    brain.x = 50.0
    brain.cursor = (600, 580)
    brain.do("chase")
    run(brain, 4)
    assert brain.act == "cheer" or abs(brain.x + brain.width / 2 - 600) < 30
    assert abs(brain.x + brain.width / 2 - 600) < 30


def test_eyes_follow_a_nearby_mouse():
    brain = make_brain()
    brain.x = 300.0
    brain.state, brain.state_left = "idle", 100.0
    brain.cursor = (700, 570)
    assert brain.view().facing == 1
    brain.cursor = (100, 570)
    assert brain.view().facing == -1
    brain.cursor = (348, 300)
    assert brain.pose() == "look_up"


def test_jump_leaves_the_floor_and_comes_back():
    brain = make_brain()
    brain.do("flip")
    highest = brain.ground_y
    flipped = False
    for _ in range(120):
        brain.tick(FRAME)
        highest = min(highest, brain.y)
        flipped = flipped or brain.view().flip
    assert highest < brain.ground_y - 60
    assert flipped
    assert brain.y == brain.ground_y and brain.state != "fall"


def test_dragged_pet_follows_the_mouse_then_falls_back_to_the_floor():
    brain = make_brain()
    brain.grab()
    brain.drag_to(300, 100)
    run(brain, 1)
    assert (brain.x, brain.y) == (300, 100)
    assert brain.pose() == "held"

    brain.release()
    brain.tick(FRAME)
    assert brain.state == "fall" and brain.y > 100 and brain.x == 300
    run(brain, 0.8)
    assert brain.y == brain.ground_y
    assert brain.state == "idle"


def test_thrown_pet_flies_sideways_and_bounces():
    brain = make_brain()
    brain.grab()
    x = 100.0
    brain.drag_to(x, 300)
    for _ in range(10):
        x += 20
        brain.drag_to(x, 300)
        brain.tick(FRAME)
    brain.release()
    assert brain.air == "throw" and brain.vx > 300
    rose_again = False
    for _ in range(300):
        was_on_floor = brain.y == brain.ground_y
        brain.tick(FRAME)
        rose_again = rose_again or (was_on_floor and brain.state == "fall" and brain.vy < 0)
    assert rose_again
    assert brain.x > x
    assert brain.y == brain.ground_y and brain.state != "fall"


def test_shaking_makes_the_pet_dizzy():
    brain = make_brain()
    brain.grab()
    brain.drag_to(400, brain.ground_y)
    for i in range(40):
        brain.drag_to(400 + (60 if (i // 3) % 2 else -60), brain.ground_y)
        brain.tick(FRAME)
    run(brain, 0.5)
    brain.release()
    run(brain, 0.5)
    assert brain.act == "dizzy"
    assert brain.pose() in ("dizzy_a", "dizzy_b", "squash")


def test_drag_is_clamped_to_the_screen():
    brain = make_brain()
    brain.grab()
    brain.drag_to(-500, 5000)
    assert brain.x == BOUNDS.left
    assert brain.y == brain.ground_y
    brain.drag_to(5000, -500)
    assert brain.x == BOUNDS.right - brain.width
    assert brain.y == BOUNDS.top


def test_click_pets_or_startles_and_wakes_a_sleeping_pet():
    outcomes = set()
    for seed in range(20):
        brain = make_brain(seed)
        brain.grab()
        brain.poke()
        outcomes.add(brain.act)
    assert outcomes == {"love", "crouch"}

    brain = make_brain()
    brain.do("sleep")
    run(brain, 3)
    assert any(p.glyph == "zzz" for p in brain.particles)
    brain.grab()
    brain.poke()
    assert brain.act == "wake"


def test_rubbing_the_mouse_over_the_pet_makes_hearts():
    brain = make_brain()
    for _ in range(30):
        brain.stroke(12)
    assert brain.act == "love"
    run(brain, 1)
    assert any(p.glyph == "heart" for p in brain.particles)


def test_music_starts_a_dance_that_changes_on_the_reported_beats():
    brain = make_brain()
    brain.do("sleep")
    brain.set_music(True)
    assert brain.act == "wake"
    run(brain, 1)
    assert brain.act == "dance"

    moves, poses = set(), set()
    for beat in range(64):
        brain.beat(2.0 if beat % 8 == 0 else 1.0)
        assert brain.beat_age == 0.0
        for _ in range(24):
            brain.tick(FRAME)
            poses.add(brain.view())
        moves.add(brain.dance_move)
        assert BOUNDS.left <= brain.x <= BOUNDS.right - brain.width
    assert brain.beat_i == 64
    assert brain.beat_period == pytest.approx(0.4, abs=0.02)
    assert len(moves) >= 4 and moves <= set(DANCE_MOVES)
    assert len(poses) > 30

    brain.grab()
    brain.drag_to(200, 200)
    brain.release()
    run(brain, 2)
    assert brain.act == "dance"

    brain.set_music(False)
    assert brain.act == "cheer"
    run(brain, 3)
    assert brain.act != "dance"


def test_dance_keeps_its_own_time_when_no_beats_are_reported():
    brain = make_brain()
    brain.set_music(True)
    run(brain, 10)
    assert 17 <= brain.beat_i <= 21
    assert any(p.glyph.startswith("note") for p in brain.particles)


def dance_moves_at(period, energy=0.5, beats=80):
    brain = make_brain()
    brain.set_music(True)
    brain.energy = energy
    moves = set()
    for _ in range(beats):
        brain.beat(1.0)
        run(brain, period)
        if brain.beat_i > 12:
            moves.add(brain.dance_move)
    return moves


def test_dance_style_follows_the_tempo_and_loudness_of_the_music():
    assert dance_moves_at(0.75) <= set(CALM_MOVES)
    assert dance_moves_at(0.35) <= set(WILD_MOVES)
    assert dance_moves_at(0.5, energy=0.1) <= set(CALM_MOVES)
    assert dance_moves_at(0.5, energy=0.9) <= set(WILD_MOVES)
    usual = dance_moves_at(0.5, beats=200)
    assert usual - set(CALM_MOVES) and usual - set(WILD_MOVES)


def test_a_hard_beat_after_a_break_makes_the_pet_jump():
    brain = make_brain()
    brain.set_music(True)
    for _ in range(12):
        brain.beat(1.0)
        run(brain, 0.5)
    brain.beat(2.5)
    assert brain.act == "dance"  # no break before it, so just an accent

    run(brain, 2.0)
    brain.beat(2.5)
    assert brain.act == "crouch"
    run(brain, 0.3)
    assert brain.state == "fall" and brain.air == "flip"
    run(brain, 2.0)
    assert brain.act == "dance" and brain.y == brain.ground_y


def test_a_new_song_gets_a_fresh_move_and_a_burst_of_notes():
    brain = make_brain()
    brain.new_song()
    assert not brain.particles
    brain.set_music(True)
    run(brain, 0.1)
    before = brain.dance_move
    brain.new_song()
    assert brain.dance_move != before
    assert sum(p.glyph.startswith("note") for p in brain.particles) == 3


def test_held_pet_kicks_on_the_beat():
    brain = make_brain()
    brain.set_music(True)
    brain.grab()
    run(brain, 1.0)
    assert brain.pose() == "held"
    brain.beat(1.0)
    assert brain.pose() in ("held_a", "held_b")


def test_snow_falls_only_with_the_hat_on():
    brain = make_brain()
    run(brain, 5)
    assert not any(p.glyph == "snow" for p in brain.particles)
    brain.hat = True
    most = 0
    for _ in range(600):
        brain.tick(FRAME)
        most = max(most, sum(p.glyph == "snow" for p in brain.particles))
        sprites.compose(brain.view())
    assert 2 <= most <= 5
