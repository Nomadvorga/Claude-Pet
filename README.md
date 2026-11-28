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

"Dance to" in the menu has three choices:

- **Music only** (the default). Only clear signs of music count: a music
  player, or a browser tab that shows it is a music site (its name beside the
  track in the tab title, or an album). Films, video players, YouTube, ok.ru
  and anything unclear are left alone. The first line of the menu says what
  the pet thinks is playing and why. For a player it doesn't know, tick
  "Always dance to ..." in the menu while it plays.
- **Anything with a steady beat.** Goes by the sound alone, whatever plays it:
  talking doesn't count, a song inside a video does.
- **Never.**

On Windows the beat comes from the sound output, which needs the
`PyAudioWPatch` package from `requirements.txt`; without it the pet dances at
its own tempo. Music without a clear beat gets gentle moves. On macOS the pet
notices the Music and Spotify apps and dances at its own tempo.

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
