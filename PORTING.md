# Rewriting clawdpet in Rust

clawdpet is a small pixel desktop pet (a Claude-mascot-like orange box with
legs). The working version is Python + Qt in `clawdpet/` with tests in
`tests/`. It is being rewritten in Rust as a Windows-only program. The Python
files are the reference for behaviour; read them, they are short.

## Goals set by the owner

- Windows only. One small `clawdpet.exe`, nothing to install.
- As little memory and processor use as possible. No GUI toolkit, no GPU, no
  runtime besides Windows itself. The only dependency is the `windows` crate
  (already in `Cargo.toml`). Do not add crates.
- Much more life: many more actions than the Python version has.
- Films and videos must never make the pet dance; only real music does.

## Layout and who owns what

| Files | Owner | What |
| --- | --- | --- |
| `src/sprites.rs`, `src/brain.rs` (may add `src/brain/*.rs`, `src/font.rs`) | brain agent | pictures and behaviour, pure logic |
| `src/beat.rs`, `src/judge.rs`, `src/music.rs`, `src/win/media.rs`, `src/win/audio.rs` | music agent | beat finder, music-or-video rules, watcher, Windows media list and sound capture |
| `src/main.rs`, `src/win/window.rs`, `src/win/tray.rs`, `src/win/system.rs`, `src/win/settings.rs`, `.github/workflows/`, `README.md` | shell agent | the window, tray, menu, settings, senses, main loop, build |
| `Cargo.toml`, `src/lib.rs`, `src/win/mod.rs`, this file | coordinator | edit only to add a `windows` feature or a `mod` line you need, nothing else |

Edit only your own files. The stub files in `src/` show the interface the
other parts are written against: every `pub` item in a stub is a promise.
You may add to your own interface; do not rename or remove what the stubs
promise, and list anything you added or had to change in your final report.

## How to check your work (this machine is a Mac)

```
export PATH="$HOME/.cargo/bin:$PATH"
cargo test                                        # pure logic, runs here
cargo check --target x86_64-pc-windows-msvc       # type-checks the Windows code
cargo check --target x86_64-pc-windows-msvc --release
```

Nothing Windows-specific can be run here: there is no Windows machine and no
display. So Windows code must be written carefully from knowledge of the
Win32 API, kept simple, and must at least pass `cargo check` for the Windows
target with no warnings. Everything that can be pure logic must be pure logic
with unit tests (`#[cfg(test)] mod tests` in the same file).

## Rules for the code

- No heap allocation on every tick or frame: fixed arrays, reuse buffers.
- No `unwrap()` on anything Windows returns; a failed call degrades (no beat,
  no tray icon) and never crashes or hangs the pet.
- No global keyboard or mouse hooks, and never read which keys are pressed.
- Threads only where needed (sound capture, media list); they must end when
  asked and never block the window.
- Comments only where the code can't speak for itself (a Windows quirk, a
  constraint). Plain words. No history of how the code got there.
- Commit your work on your own branch as you go. Do not push.

## Interface summary (details in the stub files)

- `sprites`: `WIDTH`, `HEIGHT`, `PAD_X`, `PAD_TOP`, `CANVAS_W`, `CANVAS_H`,
  `Canvas { cells }` (colour index per sprite pixel, 0 empty), `rgba(index)`,
  `View` (Clone + PartialEq), `compose(&View, &mut Canvas)`; props:
  `PROP_SIZE`, `MAX_PROPS`, `Prop { kind, frame, x, y }`, `PropCanvas`,
  `compose_prop(&Prop, &mut PropCanvas)`.
- `brain`: `Bounds`, `Ledge`, `Senses`, `Brain::new(bounds, scale, seed)`,
  `tick(dt, &Senses)`, `set_bounds`, `set_ledges`, `position()`, `view()`,
  `props()`, `lively()`, `grab/drag_to/release/poke/stroke`,
  `set_music/beat/new_song/set_energy`, `hat/set_hat`, `do_action(name)`,
  `Brain::menu_actions()`.
- `music`: `Mode`, `Heard`, `MusicWatcher::system()`, `start/stop`,
  `poll(now, &mut beats) -> Heard`, `status()`, `app()`, `mode/set_mode`,
  `always/set_always`, `report()`.

The shell's loop, for orientation: fill `Senses`, call `watcher.poll`, pass
`set_music` / `set_energy` / `new_song` / `beat` to the brain, `brain.tick`,
move the window to `brain.position()` minus the padding, and redraw only when
`brain.view()` differs from the last one drawn.
