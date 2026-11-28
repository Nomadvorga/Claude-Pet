# clawdpet

A small pixel pet that lives along the bottom of the screen.

- On its own it walks, runs, moonwalks, jumps, does flips and spins, waves,
  looks around, sits, falls asleep (more often at night), stretches, peeks out
  of the floor, taps its foot and hums a tune.
- Its eyes follow the mouse, and sometimes it runs over to it.
- Click it to pet or startle it, rub the mouse over it for hearts, drag it
  around, throw it (it bounces) or shake it until it gets dizzy.
- When music plays it dances, and on Windows its moves land on the beat of
  what you hear. Films and YouTube videos don't set it off. Slow or quiet
  music gets gentle moves, fast or loud music wild ones; a new song starts
  with a burst of notes, and a hard hit after a break makes it flip.
- The tray icon (and a right-click on the pet) has the menu: New Year hat,
  (with a little snow), what to dance to, "Party mode" (dance right now), a list of actions and Quit.

## Music

"Dance to" in the menu has three choices: music only (the default), any sound,
or never. The first line of the menu says what the pet thinks is playing.

- Windows: the pet asks the system which app is playing. Music players count;
  video players and browser tabs that are not a music site don't. The beat
  comes from the sound output, which needs the `PyAudioWPatch` package from
  `requirements.txt`; without it the pet dances at its own tempo.
- macOS: it notices the Music and Spotify apps and dances at its own tempo.

If it doesn't react, run `python -m clawdpet.music` while music plays: it
prints what it sees for 20 seconds.

## Run

Windows: double-click `run.bat`. The first run sets everything up. Or by hand
(PowerShell), in this folder:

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
