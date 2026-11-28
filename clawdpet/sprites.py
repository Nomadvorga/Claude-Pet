"""Pixel frames for the pet, built in code.

'.' is empty, 'O' is body, 'K' is eye; the other letters colour the small
particles (notes, hearts, Zs) drawn in the empty space around the pet.
"""

from dataclasses import dataclass
from functools import lru_cache

WIDTH = 16
HEIGHT = 10
# Empty space around the pet's box, so particles and small hops have room.
PAD_X = 4
PAD_TOP = 16
CANVAS_W = WIDTH + 2 * PAD_X
CANVAS_H = HEIGHT + PAD_TOP

BODY_COLOR = "#D97757"
EYE_COLOR = "#1F1A17"
COLORS = {
    "O": BODY_COLOR,
    "K": EYE_COLOR,
    "B": "#7FB2FF",
    "P": "#FF6F91",
    "Y": "#FFD24A",
    "G": "#CBBFB4",
    "R": "#FF5A4F",
    "H": "#E0343C",
    "W": "#FFFFFF",
}

_BODY_LEFT, _BODY_RIGHT = 2, 13
_BODY_ROWS = 7
_LEG_COLUMNS = (3, 5, 10, 12)
_EYE_COLUMNS = (4, 11)
# Row of each arm (left, right) below the top of the body.
_ARMS = {
    "down": (3, 3),
    "up": (1, 1),
    "high": (0, 0),
    "low": (4, 4),
    "left_up": (1, 4),
    "right_up": (4, 1),
    "wave_a": (3, 1),
    "wave_b": (3, 0),
}


def _eye_cells(eyes, top, shift):
    left, right = (col + shift for col in _EYE_COLUMNS)
    if eyes == "none":
        return []
    if eyes == "happy":
        return [(top + 2, col) for col in (left, right)] + [
            (top + 3, col + side) for col in (left, right) for side in (-1, 1)
        ]
    if eyes in ("dizzy_a", "dizzy_b"):
        high, low = (left, right) if eyes == "dizzy_a" else (right, left)
        return [(top + 1, high), (top + 2, high), (top + 3, low), (top + 4, low)]
    rows = {
        "blink": (top + 3,),
        "up": (top + 1, top + 2),
        "down": (top + 3, top + 4),
        "wide": (top + 1, top + 2, top + 3),
    }.get(eyes, (top + 2, top + 3))
    return [(row, col) for row in rows for col in (left, right)]


def build_frame(eyes="open", eye_shift=0, arms="down", legs=(2, 2, 2, 2), drop=0):
    """Return the frame as HEIGHT strings of WIDTH characters.

    The feet always touch the bottom row; `drop` lowers the body by that many
    rows, so the legs given must be at most 2 - drop long.
    """
    grid = [["."] * WIDTH for _ in range(HEIGHT)]
    top = HEIGHT - 2 - _BODY_ROWS + drop

    for row in range(top, top + _BODY_ROWS):
        for col in range(_BODY_LEFT, _BODY_RIGHT + 1):
            grid[row][col] = "O"

    for arm_row, columns in zip(_ARMS[arms], ((0, 1), (WIDTH - 2, WIDTH - 1))):
        for row in (top + arm_row, top + arm_row + 1):
            for col in columns:
                grid[row][col] = "O"

    for row, col in _eye_cells(eyes, top, eye_shift):
        grid[row][col] = "K"

    body_bottom = top + _BODY_ROWS
    for col, length in zip(_LEG_COLUMNS, legs):
        for row in range(body_bottom, min(body_bottom + length, HEIGHT)):
            grid[row][col] = "O"

    return ["".join(row) for row in grid]


_SHORT = (1, 1, 1, 1)
_NONE = (0, 0, 0, 0)
_POSES = {
    "stand": {},
    "walk_a": dict(legs=(1, 2, 1, 2)),
    "walk_b": dict(legs=(2, 1, 2, 1)),
    "tap": dict(legs=(2, 2, 2, 1)),
    "blink": dict(eyes="blink"),
    "look_up": dict(eyes="up"),
    "look_down": dict(eyes="down"),
    "back": dict(eyes="none"),
    "squash": dict(legs=_SHORT, drop=1),
    "crouch": dict(legs=_SHORT, drop=1, arms="low"),
    "held": dict(arms="up"),
    "held_a": dict(arms="up", legs=(1, 2, 2, 1)),
    "held_b": dict(arms="up", legs=(2, 1, 1, 2)),
    "surprised": dict(eyes="wide", arms="up"),
    "sit": dict(legs=_NONE, drop=2, arms="low"),
    "sleep": dict(eyes="blink", legs=_NONE, drop=2, arms="low"),
    "stretch": dict(eyes="blink", arms="high"),
    "happy": dict(eyes="happy"),
    "cheer": dict(eyes="happy", arms="high"),
    "wave_a": dict(eyes="happy", arms="wave_a"),
    "wave_b": dict(eyes="happy", arms="wave_b"),
    "dance_l": dict(eyes="happy", arms="left_up"),
    "dance_r": dict(eyes="happy", arms="right_up"),
    "dance_low": dict(eyes="happy", legs=_SHORT, drop=1, arms="low"),
    "dizzy_a": dict(eyes="dizzy_a"),
    "dizzy_b": dict(eyes="dizzy_b"),
}
POSES = tuple(_POSES)


@lru_cache(maxsize=None)
def frame_for(pose, facing=0):
    """Frame for a named pose. `facing` is -1 (left), 0 (front) or 1 (right)."""
    return tuple(build_frame(eye_shift=facing, **_POSES[pose]))


def _note(colour):
    return tuple(row.replace("X", colour) for row in (".XX", ".X.", ".X.", "XX."))


GLYPHS = {
    "note_b": _note("B"),
    "note_p": _note("P"),
    "note_y": _note("Y"),
    "zzz": ("BBBB", "..B.", ".B..", "BBBB"),
    "heart": (".P.P.", "PPPPP", "PPPPP", ".PPP.", "..P.."),
    "star": (".Y.", "YYY", ".Y."),
    "dust": ("GG",),
    "snow": ("W",),
    "bang": ("RR", "RR", "RR", "..", "RR"),
    "ask": ("BBB", "..B", ".B.", "...", ".B."),
}


# New Year hat, in the pet's own columns; its last row sits on top of the head.
HAT = (
    ".........HHH....",
    ".......HHHHHWW..",
    ".....HHHHHHHWW..",
    "....HHHHHHHH....",
    "...WWWWWWWWWW...",
)


def head_top(pose):
    """Row of the frame where the pet's body starts in this pose."""
    return HEIGHT - 2 - _BODY_ROWS + _POSES[pose].get("drop", 0)


@dataclass(frozen=True)
class View:
    """Everything needed to draw the pet at one moment.

    `dx` and `dy` shift the pet inside the canvas in sprite pixels; `particles`
    holds (glyph name, column, row) in canvas coordinates.
    """

    pose: str = "stand"
    facing: int = 0
    dx: int = 0
    dy: int = 0
    flip: bool = False
    particles: tuple = ()
    hat: bool = False


@lru_cache(maxsize=2048)
def compose(view):
    """Return the whole canvas for a view as CANVAS_H strings of CANVAS_W characters."""
    grid = [["."] * CANVAS_W for _ in range(CANVAS_H)]

    def stamp(rows, left, top):
        for r, line in enumerate(rows):
            y = top + r
            if not 0 <= y < CANVAS_H:
                continue
            for c, cell in enumerate(line):
                x = left + c
                if cell != "." and 0 <= x < CANVAS_W:
                    grid[y][x] = cell

    for glyph, col, row in view.particles:
        stamp(GLYPHS[glyph], col, row)
    sprite = list(frame_for(view.pose, view.facing))
    top = PAD_TOP + view.dy
    if view.hat:
        sprite = list(HAT) + sprite[head_top(view.pose) :]
        top += HEIGHT - len(sprite)
    if view.flip:
        # Upside down the hat hangs below the box, so the pet is drawn that much higher.
        sprite.reverse()
        top = PAD_TOP + view.dy + min(0, HEIGHT - len(sprite))
    stamp(sprite, PAD_X + view.dx, top)
    return tuple("".join(row) for row in grid)
