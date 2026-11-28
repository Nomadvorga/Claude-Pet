"""Pixel frames for the pet, built in code. '.' is empty, 'O' is body, 'K' is eye."""

WIDTH = 16
HEIGHT = 10

BODY_COLOR = "#D97757"
EYE_COLOR = "#1F1A17"

_BODY_LEFT, _BODY_RIGHT = 2, 13
_BODY_ROWS = 7
_LEG_COLUMNS = (3, 5, 10, 12)
_EYE_COLUMNS = (4, 11)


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

    arm_top = top + (1 if arms == "up" else 3)
    for row in (arm_top, arm_top + 1):
        for col in (0, 1, WIDTH - 2, WIDTH - 1):
            grid[row][col] = "O"

    eye_rows = (top + 3,) if eyes == "blink" else (top + 2, top + 3)
    for row in eye_rows:
        for col in _EYE_COLUMNS:
            grid[row][col + eye_shift] = "K"

    body_bottom = top + _BODY_ROWS
    for col, length in zip(_LEG_COLUMNS, legs):
        for row in range(body_bottom, min(body_bottom + length, HEIGHT)):
            grid[row][col] = "O"

    return ["".join(row) for row in grid]


def frame_for(pose, facing=0):
    """Frame for a named pose. `facing` is -1 (left), 0 (front) or 1 (right)."""
    if pose == "walk_a":
        return build_frame(eye_shift=facing, legs=(1, 2, 1, 2))
    if pose == "walk_b":
        return build_frame(eye_shift=facing, legs=(2, 1, 2, 1))
    if pose == "blink":
        return build_frame(eyes="blink", eye_shift=facing)
    if pose == "squash":
        return build_frame(eye_shift=facing, legs=(1, 1, 1, 1), drop=1)
    if pose == "held":
        return build_frame(eye_shift=facing, arms="up")
    return build_frame(eye_shift=facing)


POSES = ("stand", "walk_a", "walk_b", "blink", "squash", "held")
