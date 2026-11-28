# clawdpet

A small pixel pet that walks along the bottom of the screen. Drag it with the
mouse and it falls back down; right-click it to quit.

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

`--scale 8` makes the pet bigger (default 6).

## Tests

```
pip install pytest
python -m pytest tests
```
