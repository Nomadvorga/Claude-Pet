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
MUSIC_SITES = (
    "youtube music", "spotify", "яндекс музыка", "яндекс.музыка", "yandex music",
    "soundcloud", "deezer", "apple music", "bandcamp", "tidal", "vk музыка", "vk music",
    "last.fm", "звук",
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


def _is_music(session, window_titles):
    app = session.app.lower()
    if session.kind == "video":
        return False
    if any(name in app for name in MUSIC_APPS) or ("yandex" in app and "music" in app):
        return True
    if any(name in app for name in VIDEO_APPS):
        return False
    if any(name in app for name in BROWSERS):
        # Browsers call everything music, so go by the page: music sites fill in
        # the album, and their name shows in the tab title. YouTube does neither.
        titles = " ".join(window_titles).lower()
        return bool(session.album.strip()) or any(site in titles for site in MUSIC_SITES)
    return session.kind == "music" or bool(session.album.strip())


def classify(sessions, window_titles=()):
    """Return (is music playing, short text saying what is playing)."""
    playing = [s for s in sessions if s.playing]
    for session in playing:
        if _is_music(session, window_titles):
            name = " - ".join(part for part in (session.artist, session.title) if part)
            return True, name or session.app
    if playing:
        return False, "not music: " + (playing[0].title or playing[0].app)
    return False, "nothing is playing"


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
                self.sessions, self.titles = parse_report(line)
                self.error = ""
            except ValueError as error:
                self.error = str(error)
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
            # Let the bar drop back after a loud passage, so quiet parts still count.
            self.typical_rise *= 0.9995
        return beats


class LoopbackAudio:
    """Listens to what the computer itself is playing (Windows) and finds the beats."""

    def __init__(self):
        self.available = False
        self.error = "not started"
        self.last_sound = -1e9
        self.last_data = -1e9
        self.level = 0.0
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

    `mode` is "music" (music apps only), "any" (any sound, films too) or "off".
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
        is_music, self.what = classify(self.sessions.sessions, self.sessions.titles)
        heard = self.audio.available and now - self.audio.last_sound < QUIET_AFTER
        if self.mode == "off":
            self.playing = False
        elif self.mode == "any" and self.audio.available:
            self.playing = heard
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
            return "Sound: playing" if self.playing else "Sound: quiet"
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
        print(f"{watcher.status} | beats this second: {beats}", flush=True)
        for session in watcher.sessions.sessions:
            print("   ", session)
    watcher.stop()


if __name__ == "__main__":
    main()
