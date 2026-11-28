"""Hears whether music is playing and where its beats fall.

Two background sources feed one MusicWatcher:
- the system's list of playing media says which app is playing what, which is
  how music is told apart from films and YouTube;
- the sound card's own output (Windows only) gives the beats.

Run `python -m clawdpet.music` to see what both of them report.
"""

import base64
import json
import os
import subprocess
import sys
import threading
import time
from collections import deque
from dataclasses import dataclass

try:
    import numpy as np
except ImportError:  # the pet still runs, it just keeps its own tempo
    np = None

MODES = ("music", "any", "off")
# Sound counts as still playing for this long after the last loud moment.
QUIET_AFTER = 1.5

MUSIC_APPS = (
    "spotify", "itunes", "applemusic", "apple music", "aimp", "foobar", "winamp",
    "musicbee", "deezer", "tidal", "amazonmusic", "amazon music", "zunemusic",
    "vkmusic", "vk music", "soundcloud", "youtube music", "ytmusic", "cider",
    "qobuz", "mediamonkey", "clementine", "strawberry", "audacious",
)  # fmt: skip
VIDEO_APPS = (
    "vlc", "mpc-hc", "mpc-be", "mpv", "potplayer", "zunevideo", "netflix", "kinopoisk",
    "kmplayer", "plex", "kodi", "primevideo", "disney", "twitch", "youtube",
)  # fmt: skip
BROWSERS = (
    "chrome", "msedge", "edge", "firefox", "308046b0af4a39cb", "opera", "brave",
    "vivaldi", "browser", "chromium", "safari", "arc", "zen", "librewolf",
)  # fmt: skip
# Names that music sites put in the title of their tab, and their addresses.
MUSIC_SITES = (
    "youtube music", "music.youtube", "spotify", "яндекс музыка", "яндекс.музыка",
    "yandex music", "music.yandex", "soundcloud", "deezer", "apple music", "music.apple",
    "bandcamp", "tidal", "vk музыка", "vk music", "music.vk", "last.fm", "zvuk.com",
)  # fmt: skip
VIDEO_SITES = (
    "youtube", "ok.ru", "одноклассники", "vk видео", "vk video", "vkvideo", "rutube",
    "twitch", "netflix", "кинопоиск", "kinopoisk", "ivi.ru", "okko", "vimeo",
    "dailymotion", "tiktok", "дзен", "dzen.ru", "bilibili", "prime video", "disney+",
    "crunchyroll", "rezka", "lordfilm",
)  # fmt: skip


@dataclass
class MediaSession:
    """One thing the system says is playing. `kind` is "music", "video" or ""."""

    app: str
    playing: bool = True
    kind: str = ""
    title: str = ""
    artist: str = ""
    album: str = ""


def judge(session, window_titles=(), always=(), memory=None):
    """Decide if one playing thing is music. Returns (True or False, the reason).

    Only clear signs of music count. A browser calls everything it plays music,
    so for browsers and unknown apps the page has to show it: a music site's
    name next to the track in the tab title, or an album, which music sites
    fill in and video sites don't. Anything unclear is treated as not music.
    """
    app = session.app.lower()
    if app in always:
        return True, "you chose to always dance to this app"
    if session.kind == "video":
        return False, "the app says it is a video"
    if any(name in app for name in MUSIC_APPS) or ("yandex" in app and "music" in app):
        return True, "a music app"
    if any(name in app for name in VIDEO_APPS):
        return False, "a video player"

    title = session.title.strip().lower()
    key = (app, title)
    # The window showing this very track or video; what is left of its title
    # after the track's own name is the site and the browser.
    tabs = [t.lower() for t in window_titles if len(title) >= 3 and title in t.lower()]
    around = " ".join(tab.replace(title, " ") for tab in tabs)
    artist = session.artist.strip().lower()
    if "." in artist and " " not in artist:
        around += " " + artist  # a bare address, which browsers show when the page names no artist

    if any(site in around for site in MUSIC_SITES):
        verdict = True, "a music site"
    elif any(site in around for site in VIDEO_SITES):
        verdict = False, "a video site"
    elif session.album.strip():
        verdict = True, "it has an album, as music does"
    elif tabs:
        verdict = False, "its page is not a music site"
    elif memory is not None and memory.get(key):
        return True, "the same track as before"
    else:
        return False, "no sign that it is music"
    if memory is not None:
        if len(memory) > 50:
            memory.clear()
        memory[key] = verdict[0]
    return verdict


def classify(sessions, window_titles=(), always=(), memory=None):
    """Return (is music playing, short text saying what is playing)."""
    playing = [s for s in sessions if s.playing]
    first_reason = ""
    for session in playing:
        is_music, reason = judge(session, window_titles, always, memory)
        if is_music:
            name = " - ".join(part for part in (session.artist, session.title) if part)
            return True, name or session.app
        first_reason = first_reason or reason
    if playing:
        return False, f"not music ({first_reason}): {playing[0].title or playing[0].app}"
    return False, "nothing is playing"


def visible_window_titles():
    """Titles of all open windows (Windows only), to find the tab a track plays in."""
    if sys.platform != "win32":
        return []
    import ctypes
    from ctypes import wintypes

    user32 = ctypes.windll.user32
    titles = []

    @ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    def each_window(window, _):
        if user32.IsWindowVisible(window):
            length = user32.GetWindowTextLengthW(window)
            if length:
                text = ctypes.create_unicode_buffer(length + 1)
                user32.GetWindowTextW(window, text, length + 1)
                titles.append(text.value)
        return True

    user32.EnumWindows(each_window, 0)
    return titles


def parse_report(line):
    """Read one line printed by the Windows helper into (sessions, window titles)."""
    data = json.loads(line)
    if data.get("error"):
        raise ValueError(data["error"])
    sessions = [
        MediaSession(
            app=item.get("app") or "",
            playing=(item.get("status") or "").lower() == "playing",
            kind=(item.get("kind") or "").lower(),
            title=item.get("title") or "",
            artist=item.get("artist") or "",
            album=item.get("album") or "",
        )
        for item in data.get("sessions") or []
    ]
    titles = data.get("titles") or []
    return sessions, [titles] if isinstance(titles, str) else list(titles)


# Windows PowerShell 5.1 ships with Windows 10 and 11 and can ask the system
# which apps are playing media, so no extra Python package is needed for it.
_WINDOWS_HELPER = r"""
$ErrorActionPreference = 'SilentlyContinue'
Add-Type -AssemblyName System.Runtime.WindowsRuntime
$asTask = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object {
  $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and
  $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1' })[0]
function Await($op, $type) {
  $task = $asTask.MakeGenericMethod($type).Invoke($null, @($op))
  $task.Wait(3000) | Out-Null
  $task.Result
}
$null = [Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager, Windows.Media.Control, ContentType = WindowsRuntime]
$managerType = [Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager]
$propsType = [Windows.Media.Control.GlobalSystemMediaTransportControlsSessionMediaProperties]
$manager = Await ($managerType::RequestAsync()) $managerType
if (-not $manager) {
  [Console]::Out.WriteLine('{"error": "Windows did not give the list of playing media"}')
  exit
}
while ($true) {
  if (-not (Get-Process -Id PARENT_PID)) { exit }
  $list = @()
  foreach ($s in $manager.GetSessions()) {
    $info = $s.GetPlaybackInfo()
    $props = Await ($s.TryGetMediaPropertiesAsync()) $propsType
    $list += @{ app = "$($s.SourceAppUserModelId)"; status = "$($info.PlaybackStatus)";
      kind = "$($info.PlaybackType)"; title = "$($props.Title)"; artist = "$($props.Artist)";
      album = "$($props.AlbumTitle)" }
  }
  $titles = @(Get-Process chrome, msedge, firefox, opera, brave, vivaldi, browser, zen, arc |
    Where-Object { $_.MainWindowTitle } | ForEach-Object { $_.MainWindowTitle })
  $line = @{ sessions = $list; titles = $titles } | ConvertTo-Json -Compress -Depth 4
  $line = [regex]::Replace($line, '[^\x00-\x7F]', { param($m) '\u{0:x4}' -f [int][char]$m.Value })
  [Console]::Out.WriteLine($line)
  [Console]::Out.Flush()
  Start-Sleep -Milliseconds 1000
}
"""


class SessionSource:
    """Keeps the latest list of what the system says is playing."""

    def __init__(self):
        self.available = sys.platform in ("win32", "darwin")
        self.sessions = []
        self.titles = []
        self.error = "" if self.available else "not supported on this system"
        self._process = None
        self._stop = threading.Event()

    def start(self):
        if self.available:
            target = self._run_windows if sys.platform == "win32" else self._run_mac
            threading.Thread(target=target, name="clawdpet-sessions", daemon=True).start()

    def stop(self):
        self._stop.set()
        if self._process is not None:
            self._process.terminate()

    def _run_windows(self):
        script = _WINDOWS_HELPER.replace("PARENT_PID", str(os.getpid()))
        encoded = base64.b64encode(script.encode("utf-16-le")).decode("ascii")
        try:
            self._process = subprocess.Popen(
                ["powershell.exe", "-NoProfile", "-NonInteractive", "-EncodedCommand", encoded],
                stdin=subprocess.DEVNULL,
                stdout=subprocess.PIPE,
                stderr=subprocess.DEVNULL,
                text=True,
                encoding="ascii",
                errors="replace",
                creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0),
            )
        except OSError as error:
            self.available = False
            self.error = f"could not start PowerShell: {error}"
            return
        for line in self._process.stdout:
            try:
                sessions, titles = parse_report(line)
            except ValueError as error:
                self.error = str(error)
                continue
            try:
                titles = titles + visible_window_titles()
            except Exception:  # the browser titles from the helper still do
                pass
            self.sessions, self.titles = sessions, titles
            self.error = ""
        if not self._stop.is_set():
            self.available = False
            self.error = self.error or "the media helper stopped"

    def _run_mac(self):
        while not self._stop.wait(2.0):
            self.sessions = [s for s in map(_ask_mac_player, ("Music", "Spotify")) if s]


def _ask_mac_player(app):
    script = (
        f'tell application "{app}" to (player state as string) & tab & '
        "(name of current track) & tab & (artist of current track)"
    )
    try:
        if subprocess.run(["pgrep", "-x", app], capture_output=True, timeout=5).returncode:
            return None
        out = subprocess.run(["osascript", "-e", script], capture_output=True, text=True, timeout=5)
    except (OSError, subprocess.SubprocessError):
        return None
    state, _, rest = out.stdout.strip().partition("\t")
    title, _, artist = rest.partition("\t")
    return MediaSession(app, state == "playing", "music", title, artist)


class BeatTracker:
    """Finds beats in a stream of sound: the moments it suddenly gets fuller."""

    FRAME = 1024
    HOP = 512
    MIN_GAP = 0.27
    SILENCE = 0.002

    def __init__(self, rate):
        self.rate = rate
        self.window = np.hanning(self.FRAME).astype(np.float32)
        frequencies = np.fft.rfftfreq(self.FRAME, 1.0 / rate)
        # Loudness is followed in three bands; drums and bass carry the beat,
        # so the low band counts for most and the hissy top for least.
        edges = (0, 200, 2000, 8000)
        self.bands = [(frequencies >= lo) & (frequencies < hi) for lo, hi in zip(edges, edges[1:])]
        self.weights = np.array((2.0, 1.0, 0.5))
        self.buffer = np.zeros(0, np.float32)
        self.spectrum = None
        self.history = deque(maxlen=int(1.5 * rate / self.HOP))
        self.recent = (0.0, 0.0)
        self.time = 0.0
        self.last_beat = -1.0
        self.typical_rise = 0.0
        self.punches = deque(maxlen=8)
        # How steady the rhythm of the last seconds is: near 0 for speech and
        # noise, clearly higher for music with a beat.
        self.rhythm = 0.0
        self.rises = deque(maxlen=int(6.0 * rate / self.HOP))
        self._frames = 0
        self.level = 0.0

    def feed(self, samples):
        """Take mono samples in -1..1 and return the strength of each beat found in them.

        A strength near 1 is an ordinary beat for this music; well above 1 is an accent.
        """
        beats = []
        self.buffer = np.concatenate((self.buffer, np.asarray(samples, np.float32)))
        while len(self.buffer) >= self.FRAME:
            frame = self.buffer[: self.FRAME]
            self.buffer = self.buffer[self.HOP :]
            self.time += self.HOP / self.rate
            loudness = float(np.sqrt(np.mean(frame * frame)))
            self.level += (loudness - self.level) * 0.2
            # The window fades out the newest sound, so loudness is measured there directly.
            newest = frame[self.HOP :]
            punch = float(np.sqrt(np.mean(newest * newest)))
            power = np.abs(np.fft.rfft(frame * self.window)) ** 2
            spectrum = np.log1p(np.array([power[band].sum() for band in self.bands]))
            if self.spectrum is None:
                self.spectrum = spectrum
                continue
            rise = float(np.sum(np.maximum(spectrum - self.spectrum, 0.0) * self.weights))
            self.spectrum = spectrum

            before, peak = self.recent
            self.recent = (peak, rise)
            if len(self.history) >= 20:
                threshold = float(np.mean(self.history) + 2.5 * np.std(self.history)) + 0.5
                # Quieter ticks between the beats (hi-hats) are left out.
                threshold = max(threshold, 0.6 * self.typical_rise)
                is_peak = peak > threshold and peak >= before and peak > rise
                if is_peak and self.time - self.last_beat >= self.MIN_GAP and loudness > self.SILENCE:
                    self.last_beat = self.time
                    if not self.typical_rise:
                        self.typical_rise = peak
                    self.typical_rise += (peak - self.typical_rise) * 0.15
                    self.punches.append(punch)
                    beats.append(min(3.0, punch / max(float(np.median(self.punches)), 1e-6)))
            self.history.append(peak)
            self.rises.append(rise)
            self._frames += 1
            if self._frames % 32 == 0:
                self.rhythm = self._steadiness()
            # Let the bar drop back after a loud passage, so quiet parts still count.
            self.typical_rise *= 0.9995
        return beats


    def _steadiness(self):
        """How strongly the loudness pattern repeats at some beat between 60 and 200 a minute."""
        count = len(self.rises)
        per_second = self.rate / self.HOP
        if count < 3 * per_second:
            return 0.0
        rises = np.asarray(self.rises)
        rises = rises - rises.mean()
        power = float(np.dot(rises, rises))
        if power <= 1e-9:
            return 0.0
        best = 0.0
        for lag in range(int(0.3 * per_second), int(1.0 * per_second) + 1):
            match = float(np.dot(rises[lag:], rises[:-lag])) / power * count / (count - lag)
            best = max(best, match)
        return best


class LoopbackAudio:
    """Listens to what the computer itself is playing (Windows) and finds the beats."""

    def __init__(self):
        self.available = False
        self.error = "not started"
        self.last_sound = -1e9
        self.last_data = -1e9
        self.level = 0.0
        self.rhythm = 0.0
        self._beats = deque(maxlen=64)
        self._audio = None
        self._stream = None
        self._tracker = None
        self._channels = 1

    def start(self):
        if sys.platform != "win32":
            self.error = "listening to the sound output works on Windows only"
            return
        if np is None:
            self.error = "numpy is not installed"
            return
        try:
            import pyaudiowpatch as pyaudio
        except ImportError:
            self.error = "PyAudioWPatch is not installed"
            return
        try:
            self._audio = pyaudio.PyAudio()
            device = self._find_output(pyaudio)
            self._channels = int(device["maxInputChannels"]) or 2
            rate = int(device["defaultSampleRate"])
            self._tracker = BeatTracker(rate)
            self._stream = self._audio.open(
                format=pyaudio.paInt16,
                channels=self._channels,
                rate=rate,
                frames_per_buffer=1024,
                input=True,
                input_device_index=device["index"],
                stream_callback=self._on_audio,
            )
        except Exception as error:  # any sound card trouble just means no beats
            self.error = f"could not open the sound output: {error}"
            self.stop()
            return
        self.available = True
        self.error = ""
        self.last_data = time.monotonic()

    def _find_output(self, pyaudio):
        wasapi = self._audio.get_host_api_info_by_type(pyaudio.paWASAPI)
        speakers = self._audio.get_device_info_by_index(wasapi["defaultOutputDevice"])
        if speakers.get("isLoopbackDevice"):
            return speakers
        for loopback in self._audio.get_loopback_device_info_generator():
            if speakers["name"] in loopback["name"]:
                return loopback
        raise LookupError("no loopback device for the default speakers")

    def _on_audio(self, data, frame_count, time_info, status):
        samples = np.frombuffer(data, np.int16).astype(np.float32) / 32768.0
        if self._channels > 1:
            samples = samples[: len(samples) // self._channels * self._channels]
            samples = samples.reshape(-1, self._channels).mean(axis=1)
        now = time.monotonic()
        self.last_data = now
        self._beats.extend(self._tracker.feed(samples))
        self.level = self._tracker.level
        self.rhythm = self._tracker.rhythm
        if self.level > 0.004:
            self.last_sound = now
        return None, 0  # 0 is paContinue

    def stop(self):
        self.available = False
        for closer in (
            lambda: self._stream.stop_stream(),
            lambda: self._stream.close(),
            lambda: self._audio.terminate(),
        ):
            try:
                closer()
            except Exception:
                pass
        self._stream = self._audio = None

    def restart(self):
        """Open the sound output again, for when the speakers were switched."""
        self.stop()
        self.start()

    def take_beats(self):
        beats = []
        while self._beats:
            beats.append(self._beats.popleft())
        return beats


class MusicWatcher:
    """Answers two questions for the pet: is music playing, and did a beat just land.

    `mode` is "music" (music apps and sites only), "any" (any sound with a
    steady beat, whatever plays it) or "off".
    """

    def __init__(self, sessions=None, audio=None, mode="music", clock=time.monotonic):
        self.sessions = sessions or SessionSource()
        self.audio = audio or LoopbackAudio()
        self.mode = mode if mode in MODES else "music"
        self.clock = clock
        self.playing = False
        self.what = "nothing is playing"
        # Loudness next to the usual loudness of this music: 0 quiet, 0.5 usual, 1 loud.
        self.energy = 0.5
        # True while the sound has a steady beat, as music does and speech doesn't.
        self.steady = False
        # Apps the user chose to always dance to, by their lower-case name.
        self.always = set()
        # The app whose sound decided the last answer, to offer that choice for.
        self.app = ""
        self._memory = {}
        self._usual_level = 0.0
        self._polled = None
        self._reopened = -1e9

    def start(self):
        self._reopened = self.clock()
        self.sessions.start()
        self.audio.start()

    def stop(self):
        self.sessions.stop()
        self.audio.stop()

    def poll(self):
        """Return (is music playing, strengths of the beats since the last call)."""
        now = self.clock()
        sessions = self.sessions.sessions
        is_music, self.what = classify(sessions, self.sessions.titles, self.always, self._memory)
        self.app = next((s.app for s in sessions if s.playing), "")
        heard = self.audio.available and now - self.audio.last_sound < QUIET_AFTER
        rhythm = getattr(self.audio, "rhythm", 0.0)
        self.steady = heard and rhythm >= (0.22 if self.steady else 0.3)
        if self.mode == "off":
            self.playing = False
        elif self.mode == "any" and self.audio.available:
            self.playing = self.steady
        else:
            self.playing = is_music and (heard or not self.audio.available)

        # Music is on but nothing reaches us: the speakers were probably switched.
        silent_for = now - max(self.audio.last_sound, self._reopened)
        if is_music and self.audio.available and silent_for > 6.0:
            self._reopened = now
            self.audio.restart()

        level = getattr(self.audio, "level", 0.0)
        if self.playing and level > 0:
            # The usual level follows the music slowly, over about ten seconds.
            step = min(1.0, (now - self._polled) / 10.0) if self._polled is not None else 1.0
            self._usual_level += (level - self._usual_level) * (step if self._usual_level else 1.0)
            self.energy = min(1.0, max(0.0, level / self._usual_level - 0.5))
            if not self.steady:
                self.energy = min(self.energy, 0.2)  # no clear beat: dance gently
        else:
            self.energy = 0.5
        self._polled = now

        beats = self.audio.take_beats()
        return self.playing, beats if self.playing else []

    @property
    def status(self):
        if self.mode == "off":
            return "Music: off"
        if self.mode == "music" and not self.sessions.available:
            return f"Music: can't tell what is playing ({self.sessions.error})"
        if self.mode == "any" and self.audio.available:
            return "Sound: has a beat" if self.playing else "Sound: no steady beat"
        beat = "following the beat" if self.audio.available else "own tempo"
        return f"Music: {self.what}" + (f" ({beat})" if self.playing else "")


def main():
    watcher = MusicWatcher()
    watcher.start()
    print("Listening for 20 seconds. Play some music, then a video, and watch the lines.")
    time.sleep(1.5)
    print("sound output:", "ok" if watcher.audio.available else watcher.audio.error)
    print("media list:", "ok" if watcher.sessions.available else watcher.sessions.error)
    for _ in range(20):
        beats = 0
        for _ in range(20):
            beats += len(watcher.poll()[1])
            time.sleep(0.05)
        rhythm = getattr(watcher.audio, "rhythm", 0.0)
        print(f"{watcher.status} | beats this second: {beats} | steady beat: {rhythm:.2f}", flush=True)
        for session in watcher.sessions.sessions:
            print("   ", session, "->", judge(session, watcher.sessions.titles))
        for title in watcher.sessions.titles:
            print("    window:", title)
    watcher.stop()


if __name__ == "__main__":
    main()
