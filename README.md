# clawdpet

A small pixel pet that lives along the bottom of the screen.

- On its own it walks, runs, moonwalks, jumps, does flips and spins, waves,
  looks around, sits, falls asleep (more often at night), stretches, peeks out
  of the floor, taps its foot and hums a tune.
- Its eyes follow the mouse, and sometimes it runs over to it.
- Click it to pet or startle it, rub the mouse over it for hearts, drag it
  around, throw it (it bounces) or shake it until it gets dizzy.
- Right-click for a menu of actions, "Party mode" (dance to a beat) and Quit.

## Run

Windows (PowerShell), in this folder:

```
py -m venv .venv
.venv\Scripts\pip install -r requirements.txt
.venv\Scripts\pythonw -m clawdpet
```

macOS:

```
python3 -m venv .venv
.venv/bin/pip install -r requirements.txt
.venv/bin/python -m clawdpet
```

`--scale 8` makes the pet bigger (default 6). `--party` starts it dancing.
If clicks near the pet behave oddly, try `--no-mask`.

## Tests

```
pip install pytest
python -m pytest tests
```
