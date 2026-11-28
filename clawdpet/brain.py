"""The pet's behaviour, with no GUI code, so it can be tested on its own."""

import random
from dataclasses import dataclass

WALK_SPEED = 70.0
GRAVITY = 2400.0
STEP_TIME = 0.16
BLINK_TIME = 0.12
LAND_TIME = 0.14


@dataclass
class Bounds:
    left: float
    right: float
    top: float
    floor: float


class Brain:
    def __init__(self, bounds, width, height, rng=None):
        self.bounds = bounds
        self.width = width
        self.height = height
        self.rng = rng or random.Random()
        self.x = self.rng.uniform(bounds.left, max(bounds.left, bounds.right - width))
        self.y = bounds.floor - height
        self.vy = 0.0
        self.facing = 0
        self.state = "idle"
        self.state_left = self.rng.uniform(1.0, 3.0)
        self.clock = 0.0
        self.next_blink = self.rng.uniform(1.5, 4.0)
        self.blink_left = 0.0
        self.land_left = 0.0

    @property
    def ground_y(self):
        return self.bounds.floor - self.height

    def tick(self, dt):
        self.clock += dt
        self.land_left = max(0.0, self.land_left - dt)

        if self.state == "held":
            return
        if self.state == "fall":
            self._fall(dt)
            return

        self.state_left -= dt
        if self.state == "walk":
            self._walk(dt)
        else:
            self._blink(dt)
        if self.state_left <= 0:
            self._choose_next()

    def grab(self):
        self.state = "held"
        self.vy = 0.0

    def drag_to(self, x, y):
        if self.state != "held":
            return
        self.x = min(max(x, self.bounds.left), self.bounds.right - self.width)
        self.y = min(max(y, self.bounds.top), self.ground_y)

    def release(self):
        if self.state == "held":
            self.state = "fall"
            self.vy = 0.0

    def pose(self):
        if self.state in ("held", "fall"):
            return "held"
        if self.land_left > 0:
            return "squash"
        if self.state == "walk":
            return "walk_a" if int(self.clock / STEP_TIME) % 2 == 0 else "walk_b"
        if self.blink_left > 0:
            return "blink"
        return "stand"

    def _fall(self, dt):
        self.vy += GRAVITY * dt
        self.y += self.vy * dt
        if self.y >= self.ground_y:
            self.y = self.ground_y
            self.vy = 0.0
            self.land_left = LAND_TIME
            self.state = "idle"
            self.facing = 0
            self.state_left = self.rng.uniform(0.8, 2.0)

    def _walk(self, dt):
        self.x += self.facing * WALK_SPEED * dt
        right_edge = self.bounds.right - self.width
        if self.x <= self.bounds.left:
            self.x = self.bounds.left
            self.facing = 1
        elif self.x >= right_edge:
            self.x = right_edge
            self.facing = -1

    def _blink(self, dt):
        if self.blink_left > 0:
            self.blink_left -= dt
            return
        self.next_blink -= dt
        if self.next_blink <= 0:
            self.blink_left = BLINK_TIME
            self.next_blink = self.rng.uniform(1.5, 4.5)

    def _choose_next(self):
        if self.state == "idle":
            self.state = "walk"
            self.facing = self.rng.choice((-1, 1))
            self.state_left = self.rng.uniform(2.0, 6.0)
        else:
            self.state = "idle"
            self.facing = self.rng.choice((self.facing, 0, 0))
            self.state_left = self.rng.uniform(1.5, 5.0)
            self.blink_left = 0.0
