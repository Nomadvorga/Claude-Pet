"""The pet's behaviour, with no GUI code, so it can be tested on its own."""

import math
import random
from dataclasses import dataclass

from . import sprites
from .sprites import PAD_TOP, PAD_X, View

WALK_SPEED = 70.0
RUN_SPEED = 240.0
MOONWALK_SPEED = 45.0
GRAVITY = 2400.0
JUMP_SPEED = 640.0
THROW_LIMIT = 2600.0
STEP_TIME = 0.16
RUN_STEP_TIME = 0.08
BLINK_TIME = 0.12
LAND_TIME = 0.14
DEFAULT_BEAT = 0.5
PEEK_TIME = 3.2
PEEK_DEPTH = 5

DANCE_MOVES = ("bounce", "sway", "hands", "hop", "step", "spin", "wave", "bang")
CALM_MOVES = ("sway", "wave", "bounce", "step")
WILD_MOVES = ("hop", "spin", "bang", "hands", "bounce")
SNOW_EVERY = 0.9

# How long each action lasts, in seconds (shortest, longest).
ACT_TIMES = {
    "wave": (1.4, 2.4),
    "look": (2.2, 2.2),
    "sit": (3.0, 7.0),
    "sleep": (15.0, 45.0),
    "wake": (0.5, 0.5),
    "stretch": (1.4, 1.4),
    "spin": (0.72, 0.72),
    "crouch": (0.14, 0.14),
    "peek": (PEEK_TIME, PEEK_TIME),
    "love": (1.6, 1.6),
    "dizzy": (1.8, 2.6),
    "think": (1.8, 2.6),
    "cheer": (1.0, 1.0),
    "tap": (1.5, 2.5),
    "hum": (4.0, 8.0),
    "dance": (math.inf, math.inf),
}

# What the pet may decide to do on its own, with how likely each choice is.
CHOICES = {
    "walk": 30,
    "run": 6,
    "moonwalk": 2,
    "jump": 8,
    "flip": 4,
    "wave": 5,
    "look": 7,
    "sit": 5,
    "sleep": 2,
    "stretch": 5,
    "spin": 4,
    "peek": 3,
    "think": 4,
    "tap": 4,
    "hum": 4,
}


@dataclass
class Bounds:
    left: float
    right: float
    top: float
    floor: float


@dataclass
class Particle:
    glyph: str
    x: float
    y: float
    vx: float = 0.0
    vy: float = 0.0
    life: float = 1.0


class Brain:
    def __init__(self, bounds, width, height, rng=None):
        self.bounds = bounds
        self.width = width
        self.height = height
        self.unit = width / sprites.WIDTH
        self.rng = rng or random.Random()
        self.x = self.rng.uniform(bounds.left, max(bounds.left, bounds.right - width))
        self.y = bounds.floor - height
        self.vx = 0.0
        self.vy = 0.0
        self.facing = 0
        self.state = "idle"
        self.state_left = self.rng.uniform(1.0, 3.0)
        self.act = None
        self.act_t = 0.0
        self.clock = 0.0
        self.next_blink = self.rng.uniform(1.5, 4.0)
        self.blink_left = 0.0
        self.land_left = 0.0
        self.particles = []

        # Set from outside: the mouse position in screen pixels, and whether it is night.
        self.cursor = None
        self.night = False
        self.hat = False
        # How loud the music is next to its usual level: 0 quiet, 0.5 usual, 1 loud.
        self.energy = 0.5

        self.running = False
        self.moon = False
        self.target_x = None
        self.pending = "jump"

        self.air = "drop"
        self.air_t = 0.0
        self.air_time = 0.0
        self.bounces = 0
        self.dizzy_pending = False

        self.was_asleep = False
        self.hold_x = self.x
        self.hold_y = self.y
        self.hold_vx = 0.0
        self.hold_vy = 0.0
        self.shakes = 0
        self.shake_dir = 0
        self.stroked = 0.0

        self.music = False
        self.beat_period = DEFAULT_BEAT
        self.beat_age = 0.0
        self.beat_i = 0
        self.last_beat = -10.0
        self.accent = False
        self.dance_move = "bounce"
        self.dance_dir = 1

    @property
    def ground_y(self):
        return self.bounds.floor - self.height

    @property
    def dancing(self):
        return self.state == "act" and self.act in ("dance", "hum")

    # ---- time ----

    def tick(self, dt):
        self.clock += dt
        before = (self.x, self.y)
        self.land_left = max(0.0, self.land_left - dt)
        self.stroked = max(0.0, self.stroked - dt * self.width)
        self._tick_beat(dt)
        if self.hat and int(self.clock / SNOW_EVERY) != int((self.clock - dt) / SNOW_EVERY):
            self._snow()

        if self.state == "held":
            self._held(dt)
        elif self.state == "fall":
            self._fall(dt)
        else:
            self._blink(dt)
            self.state_left -= dt
            if self.state == "walk":
                self._walk(dt)
            elif self.state == "act":
                self._act(dt)
            if self.state_left <= 0 and self.state != "fall":
                self._finish()

        self._tick_particles(dt, self.x - before[0], self.y - before[1])

    # ---- what the outside world does to the pet ----

    def grab(self):
        self.was_asleep = self.state == "act" and self.act == "sleep"
        self.state = "held"
        self.act = None
        self.vx = self.vy = 0.0
        self.hold_x, self.hold_y = self.x, self.y
        self.hold_vx = self.hold_vy = 0.0
        self.shakes = 0
        self.shake_dir = 0

    def drag_to(self, x, y):
        if self.state != "held":
            return
        self.x = min(max(x, self.bounds.left), self.bounds.right - self.width)
        self.y = min(max(y, self.bounds.top), self.ground_y)

    def release(self):
        """Let go: the pet drops, or flies off if the mouse was moving."""
        if self.state != "held":
            return
        vx = max(-THROW_LIMIT, min(THROW_LIMIT, self.hold_vx))
        vy = max(-THROW_LIMIT, min(THROW_LIMIT, self.hold_vy))
        speed = math.hypot(vx, vy)
        thrown = speed > 300
        self.state = "fall"
        self.air = "throw" if thrown else "drop"
        self.vx, self.vy = (vx, vy) if thrown else (0.0, 0.0)
        self.air_t = 0.0
        self.bounces = 0
        self.dizzy_pending = self.shakes >= 5 or speed > 1800

    def poke(self):
        """A click without dragging."""
        if self.state != "held":
            return
        if self.y < self.ground_y - 1:
            self.release()
            return
        self.y = self.ground_y
        if self.was_asleep:
            self._begin("wake")
        elif self.rng.random() < 0.6:
            self._begin("love")
        else:
            self._spawn("bang", PAD_X + 7, PAD_TOP - 6, life=0.6)
            self.pending = "jump"
            self._begin("crouch")

    def stroke(self, distance):
        """The mouse rubbed over the pet without pressing; enough of it is petting."""
        if self.state not in ("idle", "walk", "act") or self.act in ("love", "crouch"):
            return
        self.stroked += abs(distance)
        if self.stroked > 2.5 * self.width:
            self.stroked = 0.0
            self._begin("love")

    def set_music(self, playing):
        playing = bool(playing)
        if playing == self.music:
            return
        self.music = playing
        if self.state not in ("idle", "walk", "act") or self.act == "crouch":
            return
        if playing:
            self._begin("wake" if self.act == "sleep" else "dance")
        elif self.act == "dance":
            self._begin("cheer")

    def beat(self, strength=1.0):
        """Report a beat heard in the music; the pet's moves land on these."""
        interval = self.clock - self.last_beat
        self.last_beat = self.clock
        if 0.24 <= interval <= 1.5:
            self.beat_period += (interval - self.beat_period) * 0.3
        self._on_beat(strength)
        # A hard hit after a break in the music is a drop: jump for it.
        settled = self.dancing and self.beat_i > 8
        if settled and strength >= 2.0 and 2.5 * self.beat_period < interval < 12.0:
            self._spawn("star", PAD_X + 2, PAD_TOP - 3, vx=-6, life=0.5)
            self._spawn("star", PAD_X + 11, PAD_TOP - 3, vx=6, life=0.5)
            self.pending = "flip"
            self._begin("crouch")

    def new_song(self):
        """The music changed to another song: start it with a fresh move and a burst of notes."""
        if not self.dancing:
            return
        self._pick_move()
        self.accent = True
        self.beat_age = 0.0
        for glyph, x in (("note_b", -2), ("note_p", 5), ("note_y", 12)):
            self._spawn(glyph, PAD_X + x, PAD_TOP - 5, vx=(x - 5) * 0.6, vy=-8, life=1.2)

    def do(self, name):
        """Start an action by name. Returns False if the pet can't right now."""
        if self.state in ("held", "fall"):
            return False
        self.running = self.moon = False
        self.target_x = None
        if name == "dance":
            name = "hum"
        if name in ("walk", "run", "moonwalk", "chase"):
            self.state = "walk"
            self.act = None
            self.facing = self.rng.choice((-1, 1))
            self.state_left = self.rng.uniform(2.0, 6.0)
            if name == "run":
                self.running = True
                self.state_left = self.rng.uniform(1.0, 2.5)
            elif name == "moonwalk":
                self.moon = True
                self.state_left = self.rng.uniform(2.0, 4.0)
            elif name == "chase" and self.cursor is not None:
                right_edge = self.bounds.right - self.width
                target = self.cursor[0] - self.width / 2
                self.target_x = min(max(target, self.bounds.left), right_edge)
                self.facing = 1 if self.target_x >= self.x else -1
                self.running = True
                self.state_left = 8.0
        elif name in ("jump", "flip"):
            self.pending = name
            self._begin("crouch")
        elif name in ACT_TIMES:
            self._begin(name)
        else:
            return False
        return True

    # ---- what to draw ----

    def pose(self):
        return self._look()[0]

    def view(self):
        pose, dx, dy, eye = self._look()
        flip = False
        if self.state == "fall" and self.air == "flip":
            flip = 0.25 * self.air_time < self.air_t < 0.75 * self.air_time
        particles = tuple((p.glyph, round(p.x), round(p.y)) for p in self.particles)
        facing = self._eye_dir() if eye is None else eye
        return View(pose, facing, dx, dy, flip, particles, self.hat)

    def _look(self):
        """Pose, shift in sprite pixels (dx, dy) and eye direction (None: decide from the mouse)."""
        if self.state == "held":
            if self.music and self.beat_age < 0.18:
                return ("held_b" if self.beat_i % 2 else "held_a"), 0, 0, 0
            if self.shakes >= 5:
                return self._flick(0.12, "dizzy_a", "dizzy_b"), 0, 0, 0
            if abs(self.hold_vx) + abs(self.hold_vy) > 150:
                return self._flick(0.12, "held_a", "held_b"), 0, 0, 0
            return "held", 0, 0, 0
        if self.state == "fall":
            fast = self.air == "throw" and math.hypot(self.vx, self.vy) > 900
            return ("surprised" if fast else "held"), 0, 0, 0
        if self.land_left > 0:
            return "squash", 0, 0, None
        if self.state == "walk":
            step = RUN_STEP_TIME if self.running else STEP_TIME
            return self._flick(step, "walk_a", "walk_b"), 0, 0, None
        if self.state == "act":
            return self._act_look()
        if self.blink_left > 0:
            return "blink", 0, 0, None
        if self._cursor_is_overhead():
            return "look_up", 0, 0, 0
        return "stand", 0, 0, None

    def _act_look(self):
        t = self.act_t
        act = self.act
        if act in ("dance", "hum"):
            return self._dance_look()
        if act == "wave":
            return self._flick(0.14, "wave_a", "wave_b"), 0, 0, None
        if act == "look":
            return "stand", 0, 0, (-1, -1, 1, 1, 0)[min(4, int(t / 0.45))]
        if act == "sit":
            return ("sleep" if self.blink_left > 0 else "sit"), 0, 0, None
        if act == "sleep":
            return "sleep", 0, 0, 0
        if act == "wake":
            return "surprised", 0, (-1 if t < 0.15 else 0), 0
        if act == "stretch":
            if t < 0.3:
                return "crouch", 0, 0, 0
            return ("stretch" if t < 1.1 else "stand"), 0, 0, 0
        if act == "spin":
            return self._turned(int(t / 0.09))
        if act == "crouch":
            return "crouch", 0, 0, None
        if act == "peek":
            if t < 0.5:
                return "stand", 0, int(t / 0.5 * PEEK_DEPTH), 0
            if t > PEEK_TIME - 0.3:
                return "stand", 0, max(0, int((PEEK_TIME - t) / 0.3 * PEEK_DEPTH)), 0
            return "stand", 0, PEEK_DEPTH, (-1, 1, 0)[int((t - 0.5) / 0.8) % 3]
        if act == "love":
            up = int(t / 0.15) % 2
            return ("cheer" if up else "happy"), 0, -up, 0
        if act == "cheer":
            return "cheer", 0, -(int(t / 0.12) % 2), 0
        if act == "dizzy":
            return self._flick(0.18, "dizzy_a", "dizzy_b"), (-1, 0, 1, 0)[int(t / 0.2) % 4], 0, 0
        if act == "think":
            return "look_up", 0, 0, self.facing
        if act == "tap":
            return self._flick(0.18, "tap", "stand"), 0, 0, None
        return "stand", 0, 0, None

    def _dance_look(self):
        beat = self.beat_i
        phase = min(1.0, self.beat_age / self.beat_period)
        odd = beat % 2
        hop = -1 if self.accent and phase < 0.3 else 0
        move = self.dance_move
        if move == "bounce":
            if phase < 0.3:
                return "dance_low", 0, 0, 0
            return ("dance_l" if odd else "dance_r"), 0, hop, 0
        if move == "sway":
            lean = (1 if odd else -1) if phase < 0.6 else 0
            return ("dance_r" if odd else "dance_l"), lean, hop, lean
        if move == "hands":
            return ("happy" if odd else "cheer"), 0, (-1 if phase < 0.35 else 0), 0
        if move == "hop":
            height = round(3 * math.sin(math.pi * phase))
            return ("held" if height else "squash"), 0, -height, 0
        if move == "step":
            return ("walk_a" if odd else "walk_b"), 0, hop, self.dance_dir
        if move == "spin":
            return self._turned(beat * 2 + (phase >= 0.5), hop)
        if move == "wave":
            return ("wave_a" if phase < 0.5 else "wave_b"), 0, hop, (1 if odd else -1)
        return ("crouch" if phase < 0.25 else "look_up"), 0, hop, 0

    def _turned(self, step, dy=0):
        """One quarter of a turn on the spot: front, right, back, left."""
        pose, eye = (("stand", 0), ("stand", 1), ("back", 0), ("stand", -1))[step % 4]
        return pose, 0, dy, eye

    def _flick(self, period, first, second):
        return first if int(self.clock / period) % 2 == 0 else second

    def _eye_dir(self):
        if self.state == "walk":
            return -self.facing if self.moon else self.facing
        if self.cursor is not None:
            dx = self.cursor[0] - (self.x + self.width / 2)
            dy = self.cursor[1] - (self.y + self.height / 2)
            if math.hypot(dx, dy) < self.width * 8:
                if abs(dx) < self.width * 0.6:
                    return 0
                return 1 if dx > 0 else -1
        return self.facing

    def _cursor_is_overhead(self):
        if self.cursor is None:
            return False
        dx = self.cursor[0] - (self.x + self.width / 2)
        dy = self.cursor[1] - (self.y + self.height / 2)
        return abs(dx) < self.width * 1.5 and -self.width * 8 < dy < -self.height * 1.5

    # ---- states ----

    def _held(self, dt):
        if dt <= 0:
            return
        vx = (self.x - self.hold_x) / dt
        vy = (self.y - self.hold_y) / dt
        self.hold_x, self.hold_y = self.x, self.y
        self.hold_vx += (vx - self.hold_vx) * 0.35
        self.hold_vy += (vy - self.hold_vy) * 0.35
        direction = 1 if vx > 400 else -1 if vx < -400 else 0
        if direction and direction != self.shake_dir:
            if self.shake_dir:
                self.shakes += 1
            self.shake_dir = direction

    def _fall(self, dt):
        self.air_t += dt
        self.vy += GRAVITY * dt
        self.x += self.vx * dt
        self.y += self.vy * dt
        right_edge = self.bounds.right - self.width
        if self.x < self.bounds.left:
            self.x = self.bounds.left
            self.vx = abs(self.vx) * 0.5
        elif self.x > right_edge:
            self.x = right_edge
            self.vx = -abs(self.vx) * 0.5
        if self.y < self.bounds.top:
            self.y = self.bounds.top
            self.vy = abs(self.vy) * 0.3
        if self.y < self.ground_y:
            return

        impact = self.vy
        self.y = self.ground_y
        if impact > 500:
            self._dust()
        if self.air == "throw" and impact > 700 and self.bounces < 2:
            self.bounces += 1
            self.vy = -impact * 0.4
            self.vx *= 0.7
            return
        self.vx = self.vy = 0.0
        self.land_left = LAND_TIME
        self.facing = 0
        if self.dizzy_pending:
            self.dizzy_pending = False
            self._begin("dizzy")
        else:
            self._idle(0.4, 1.5)

    def _walk(self, dt):
        speed = RUN_SPEED if self.running else MOONWALK_SPEED if self.moon else WALK_SPEED
        self.x += self.facing * speed * dt
        right_edge = self.bounds.right - self.width
        if self.x <= self.bounds.left:
            self.x = self.bounds.left
            self.facing = 1
        elif self.x >= right_edge:
            self.x = right_edge
            self.facing = -1
        if self.running and self._every(0.22, dt):
            behind = PAD_X - 2 if self.facing > 0 else PAD_X + sprites.WIDTH
            self._spawn("dust", behind, PAD_TOP + sprites.HEIGHT - 1, vy=-2, life=0.3)
        if self.target_x is not None and (self.target_x - self.x) * self.facing <= 0:
            self._begin("cheer")

    def _act(self, dt):
        self.act_t += dt
        if self.act == "sleep" and self._every(1.3, dt):
            self._spawn("zzz", PAD_X + 13, PAD_TOP, vx=1.5, vy=-3.5, life=2.2)
        elif self.act == "love" and self._every(0.3, dt):
            self._spawn("heart", PAD_X + self.rng.uniform(0, 11), PAD_TOP - 6, vy=-6, life=1.0)
        elif self.act == "dizzy" and self._every(0.35, dt):
            side = self.rng.choice((-1, 1))
            self._spawn("star", PAD_X + self.rng.uniform(2, 11), PAD_TOP - 3, vx=6 * side, life=0.5)

    def _every(self, period, dt):
        """True on the tick where this walk or action passes another `period` seconds."""
        t = self.act_t if self.state == "act" else self.clock
        return int(t / period) != int((t - dt) / period)

    def _blink(self, dt):
        if self.blink_left > 0:
            self.blink_left -= dt
            return
        self.next_blink -= dt
        if self.next_blink <= 0:
            self.blink_left = BLINK_TIME
            self.next_blink = self.rng.uniform(1.5, 4.5)

    def _begin(self, act):
        self.state = "act"
        self.act = act
        self.act_t = 0.0
        self.state_left = self.rng.uniform(*ACT_TIMES[act])
        self.running = self.moon = False
        self.target_x = None
        if act == "think":
            self._spawn("ask", PAD_X + 6, PAD_TOP - 6, life=min(1.6, self.state_left))
        elif act == "wake":
            self._spawn("bang", PAD_X + 7, PAD_TOP - 6, life=0.5)
        elif act in ("dance", "hum"):
            self._pick_move()
            self.beat_i = 0
            self.beat_age = 0.0
            self.accent = False
            if act == "hum":
                self.beat_period = self.rng.uniform(0.42, 0.6)
            elif self.clock - self.last_beat > 3.0:
                self.beat_period = DEFAULT_BEAT

    def _idle(self, shortest, longest):
        if self.music:
            self._begin("dance")
            return
        self.state = "idle"
        self.act = None
        self.state_left = self.rng.uniform(shortest, longest)
        self.running = self.moon = False
        self.target_x = None

    def _finish(self):
        if self.state == "idle":
            self._choose_next()
        elif self.state == "walk":
            self.facing = self.rng.choice((self.facing, 0, 0))
            self._idle(1.0, 4.0)
        elif self.act == "crouch":
            self._launch()
        elif self.act == "sleep":
            self._begin("stretch")
        elif self.act == "sit" and self.rng.random() < (0.7 if self.night else 0.25):
            self._begin("sleep")
        else:
            self._idle(0.5, 2.5)

    def _choose_next(self):
        weights = dict(CHOICES)
        if self.night:
            weights["sleep"] = 14
            weights["sit"] = 10
        if self.cursor is not None:
            weights["chase"] = 7
            if abs(self.cursor[0] - self.x) < self.width * 4:
                weights["wave"] += 6
        names = list(weights)
        self.do(self.rng.choices(names, [weights[name] for name in names])[0])

    def _launch(self):
        flip = self.pending == "flip"
        self.state = "fall"
        self.act = None
        self.air = self.pending
        self.air_t = 0.0
        self.bounces = 0
        self.vy = -JUMP_SPEED * (1.15 if flip else self.rng.uniform(0.75, 1.0))
        self.vx = self.facing * self.rng.uniform(40.0, 180.0)
        self.air_time = 2 * -self.vy / GRAVITY

    # ---- music ----

    def _tick_beat(self, dt):
        self.beat_age += dt
        # With no beats reported from outside, keep time alone.
        quiet = self.clock - self.last_beat > 2 * self.beat_period
        if self.dancing and quiet and self.beat_age >= self.beat_period:
            self._on_beat(1.0)

    def _on_beat(self, strength):
        self.beat_age = 0.0
        self.beat_i += 1
        self.accent = strength >= 1.5
        if not self.dancing:
            return
        if self.beat_i % 4 == 0:
            self._pick_move()
        if self.beat_i % 2 == 0:
            glyph = self.rng.choice(("note_b", "note_p", "note_y"))
            x = PAD_X + self.rng.uniform(-3, 14)
            self._spawn(glyph, x, PAD_TOP - 5, vx=self.rng.uniform(-2, 2), vy=-7, life=1.2)
        if strength >= 2.0:
            self._spawn("star", PAD_X + self.rng.uniform(-2, 13), PAD_TOP - 3, vy=-4, life=0.4)
        if self.dance_move == "step":
            right_edge = self.bounds.right - self.width
            x = self.x + self.dance_dir * self.unit * 2
            if not self.bounds.left <= x <= right_edge:
                self.dance_dir = -self.dance_dir
            self.x = min(max(x, self.bounds.left), right_edge)

    def _pick_move(self):
        """Choose the next dance move to suit the music: gentle when slow or quiet, wild when fast or loud."""
        moves = DANCE_MOVES
        if self.act == "dance":
            if self.beat_period > 0.63 or self.energy < 0.3:
                moves = CALM_MOVES
            elif self.beat_period < 0.43 or self.energy > 0.75:
                moves = WILD_MOVES
        self.dance_move = self.rng.choice([m for m in moves if m != self.dance_move])
        self.dance_dir = self.rng.choice((-1, 1))

    # ---- particles ----

    def _snow(self):
        if sum(p.glyph == "snow" for p in self.particles) < 5:
            x = self.rng.uniform(0, sprites.CANVAS_W - 1)
            drift = self.rng.uniform(-1.5, 1.5)
            self.particles.append(Particle("snow", x, 0, drift, self.rng.uniform(6, 9), 3.6))

    def _spawn(self, glyph, x, y, vx=0.0, vy=0.0, life=1.0):
        if self.hat and glyph != "dust":
            y -= len(sprites.HAT) - 1  # start above the hat, not behind it
        if len(self.particles) < 14:
            self.particles.append(Particle(glyph, x, y, vx, vy, life))

    def _dust(self):
        feet = PAD_TOP + sprites.HEIGHT - 1
        self._spawn("dust", PAD_X - 2, feet, vx=-8, life=0.3)
        self._spawn("dust", PAD_X + sprites.WIDTH, feet, vx=8, life=0.3)

    def _tick_particles(self, dt, moved_x, moved_y):
        # Particles stay where they were on the screen while the pet moves away.
        shift_x = moved_x / self.unit
        shift_y = moved_y / self.unit
        for particle in self.particles:
            particle.life -= dt
            particle.x += particle.vx * dt - shift_x
            particle.y += particle.vy * dt - shift_y
        self.particles = [p for p in self.particles if p.life > 0]
