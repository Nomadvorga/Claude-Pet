# clawdpet

A small pixel pet that lives on the Windows desktop. It is one small `.exe`
with nothing to install, and it uses next to no memory or processor time.

- On its own it walks about, stands on the tops of your windows, naps (more
  often at night) and does many other small things.
- Its eyes follow the mouse, and sometimes it runs over to it.
- Click it to pet or startle it, rub the mouse over it, drag it around, throw
  it or shake it.
- It notices the computer around it: the time of day, a busy processor, a low
  battery, whether you are typing or away. It only knows that keys are being
  pressed, never which ones.
- When music plays it dances, and its moves land on the beat of what you
  hear. Films and YouTube videos don't set it off. Slow or quiet music gets
  gentle moves, fast or loud music wild ones.
- It hides while a full-screen app or game is in front.

## Get it

- From GitHub: open the **Actions** tab of the repository, open the latest
  successful "build" run and download `clawdpet-windows` at the bottom of the
  page. Unzip it and double-click `clawdpet.exe`.
- Or build it yourself: install [Rust](https://rustup.rs), then in this folder
  run `cargo build --release`. The program is `target\release\clawdpet.exe`.

`clawdpet.exe --scale 8` sets the size by hand (screen pixels per pet pixel)
and `--party` starts it dancing. Only one pet runs at a time. Settings are
kept in `%APPDATA%\clawdpet\settings.ini`.

## Menu

Right-click the pet or its icon beside the clock. (A left-click on the icon
makes the pet wave.)

- The first line says what the pet thinks is playing and why.
- **Always dance to ...** appears while something plays: tick it for a player
  the pet doesn't know.
- **New Year hat**.
- **Dance to**: see Music below.
- **Party mode**: dance right now, music or not.
- **Do**: ask for an action.
- **Size**: Small, Medium or Large.
- **Start with Windows**.
- **Save music report**: see below.
- **Quit**.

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

The beat comes from the sound the computer is playing. Music without a clear
beat gets gentle moves.

If the pet dances to something it shouldn't, or stands still while music
plays, choose **Save music report** while it is happening. It writes down
everything the pet sees at that moment and opens the file in Notepad; send
that text along with the complaint.

## Tests

`cargo test` runs the tests of everything that is not tied to Windows, on any
system.

## The old Python version

The earlier Python version is still in `clawdpet/` for now, with its
`run.bat`, `requirements.txt` and `tests/`.
