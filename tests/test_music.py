import json

import pytest

np = pytest.importorskip("numpy")

from clawdpet.music import (  # noqa: E402
    BeatTracker,
    MediaSession,
    MusicWatcher,
    classify,
    parse_report,
)

RATE = 44100


def drum_track(bpm, seconds=12, loud_every=0):
    """A kick drum on every beat with a quiet hi-hat between, over a held chord."""
    rng = np.random.default_rng(0)
    count = int(seconds * RATE)
    t = np.arange(count) / RATE
    out = 0.08 * np.sin(2 * np.pi * 220 * t) + 0.01 * rng.standard_normal(count)
    k = np.arange(int(0.25 * RATE)) / RATE
    kick = np.sin(2 * np.pi * (55 + 60 * np.exp(-k * 30)) * k) * np.exp(-k * 14)
    h = np.arange(int(0.04 * RATE)) / RATE
    hat = rng.standard_normal(len(h)) * np.exp(-h * 90)
    beat = 60 / bpm
    for i in range(int((seconds - 0.3) / beat)):
        start = int(i * beat * RATE)
        out[start : start + len(kick)] += (0.9 if loud_every and i % loud_every == 0 else 0.5) * kick
        off = int((i + 0.5) * beat * RATE)
        out[off : off + len(hat)] += 0.08 * hat
    return out.astype(np.float32)


def find_beats(samples):
    tracker = BeatTracker(RATE)
    found = []
    for start in range(0, len(samples), 441):
        for strength in tracker.feed(samples[start : start + 441]):
            found.append((tracker.time, strength))
    return found


@pytest.mark.parametrize("bpm", [100, 120, 128, 150, 174])
def test_beats_are_found_at_the_tempo_of_the_music(bpm):
    times = [time for time, _ in find_beats(drum_track(bpm))]
    gaps = np.diff(times)
    assert float(np.median(gaps)) == pytest.approx(60 / bpm, abs=0.02)
    assert len(times) == pytest.approx(12 * bpm / 60, rel=0.15)


def test_louder_beats_are_reported_as_stronger():
    beats = find_beats(drum_track(120, loud_every=4))
    strengths = [strength for _, strength in beats[8:]]
    assert max(strengths) >= 1.5
    assert sorted(strengths)[len(strengths) // 2] < 1.2


def steadiness(samples):
    tracker = BeatTracker(RATE)
    tracker.feed(samples)
    return tracker.rhythm


def test_music_has_a_steady_beat_and_talking_does_not():
    assert steadiness(drum_track(120)) > 0.5
    assert steadiness(drum_track(96)) > 0.5

    # Talking, roughly: bursts of sound of uneven length with uneven gaps.
    rng = np.random.default_rng(3)
    talk = np.zeros(RATE * 12, np.float32)
    at = 0
    while at < len(talk) - RATE:
        length = int(rng.uniform(0.08, 0.35) * RATE)
        talk[at : at + length] = 0.2 * rng.standard_normal(length) * np.hanning(length)
        at += length + int(rng.uniform(0.02, 0.5) * RATE)
    assert steadiness(talk) < 0.25
    assert steadiness(0.1 * rng.standard_normal(RATE * 12).astype(np.float32)) < 0.25


def test_silence_has_no_beats():
    tracker = BeatTracker(RATE)
    assert tracker.feed(np.zeros(RATE * 3, np.float32)) == []
    assert tracker.level == 0.0


@pytest.mark.parametrize(
    "session, titles, expected",
    [
        (MediaSession("Spotify.exe", title="Song", artist="Band"), [], True),
        (MediaSession("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"), [], True),
        (MediaSession("ru.yandex.desktop.music"), [], True),
        (MediaSession("Microsoft.ZuneMusic_8wekyb3d8bbwe!Microsoft.ZuneMusic", kind="music"), [], True),
        (MediaSession("Microsoft.ZuneMusic_8wekyb3d8bbwe!Microsoft.ZuneMusic", kind="video"), [], False),
        (MediaSession("vlc.exe", kind="music"), [], False),
        (MediaSession("Microsoft.ZuneVideo_8wekyb3d8bbwe!Microsoft.ZuneVideo"), [], False),
        # A YouTube video: the browser calls it music, but there is no album.
        (MediaSession("chrome.exe", kind="music", title="Funny cats", artist="Some Channel"), ["Funny cats - YouTube - Google Chrome"], False),
        (MediaSession("MSEdge", kind="music", title="Film"), ["Кинопоиск - Microsoft Edge"], False),
        (MediaSession("chrome.exe", kind="music", title="Song", artist="Band", album="LP"), ["New tab - Google Chrome"], True),
        (MediaSession("chrome.exe", kind="music", title="Song"), ["Song - YouTube Music - Google Chrome"], True),
        (MediaSession("firefox.exe", title="Трек"), ["Трек — Яндекс Музыка — Mozilla Firefox"], True),
        (MediaSession("chrome.exe", kind="music", title="Song", artist="Band", album="LP"), ["Song • Band - Google Chrome"], True),
        (MediaSession("chrome.exe", kind="music", title="Song", artist="music.yandex.ru"), [], True),
        # A film on ok.ru: the tab title is only the film's name, even with a music tab open elsewhere.
        (MediaSession("chrome.exe", kind="music", title="Дивергент", artist="Uploader"), ["Дивергент - Google Chrome", "Яндекс Музыка - Google Chrome"], False),
        (MediaSession("chrome.exe", kind="music", title="Дивергент", artist="ok.ru", album="OK"), [], False),
        # The same film in a browser this program has never heard of.
        (MediaSession("SomeNewBrowser", kind="music", title="Дивергент"), ["Дивергент - Some New Browser"], False),
        (MediaSession("chrome.exe", kind="music", title="Top Spotify hits"), ["Top Spotify hits - YouTube - Google Chrome"], False),
        (MediaSession("chrome.exe", kind="music", title="Clip", album="LP"), ["Clip - YouTube - Google Chrome"], False),
        (MediaSession("Spotify.exe", playing=False), [], False),
        (MediaSession("SomePlayer.exe", kind="music", title="Song", album="LP"), [], True),
        (MediaSession("SomePlayer.exe", kind="music", title="Song"), [], False),
        (MediaSession("SomePlayer.exe", kind=""), [], False),
    ],
)
def test_music_is_told_apart_from_films_and_youtube(session, titles, expected):
    assert classify([session], titles)[0] is expected


def test_a_paused_video_does_not_hide_playing_music():
    sessions = [
        MediaSession("chrome.exe", playing=True, kind="music", title="Funny cats"),
        MediaSession("Spotify.exe", playing=True, title="Song", artist="Band"),
    ]
    assert classify(sessions) == (True, "Band - Song")
    assert classify([sessions[0]]) == (False, "not music (no sign that it is music): Funny cats")
    assert classify([]) == (False, "nothing is playing")


def test_a_track_stays_music_when_its_tab_goes_out_of_sight_but_the_next_one_must_show_it_again():
    memory = {}
    track = MediaSession("chrome.exe", kind="music", title="Song")
    assert classify([track], ["Song | SoundCloud - Google Chrome"], memory=memory)[0]
    assert classify([track], ["Inbox - Google Chrome"], memory=memory)[0]
    film = MediaSession("chrome.exe", kind="music", title="Дивергент")
    assert not classify([film], ["Inbox - Google Chrome"], memory=memory)[0]
    assert not classify([track], ["Song - Some Video Site - Google Chrome"], memory=memory)[0]
    assert not classify([track], ["Inbox - Google Chrome"], memory=memory)[0]


def test_the_user_can_choose_to_always_dance_to_an_app():
    session = MediaSession("SomePlayer.exe", title="Song")
    assert not classify([session])[0]
    assert classify([session], always={"someplayer.exe"})[0]


def test_the_windows_helper_report_is_read():
    line = json.dumps(
        {
            "sessions": [
                {"app": "Spotify.exe", "status": "Playing", "kind": "Music", "title": "\u041f\u0435\u0441\u043d\u044f", "artist": "A", "album": "B"},
                {"app": "chrome.exe", "status": "Paused", "kind": "", "title": None},
            ],
            "titles": "One window - Google Chrome",
        }
    )
    sessions, titles = parse_report(line)
    assert sessions[0] == MediaSession("Spotify.exe", True, "music", "Песня", "A", "B")
    assert sessions[1] == MediaSession("chrome.exe", False, "", "", "", "")
    assert titles == ["One window - Google Chrome"]
    assert parse_report('{"sessions": [], "titles": []}') == ([], [])
    with pytest.raises(ValueError, match="no access"):
        parse_report('{"error": "no access"}')


class FakeSessions:
    available = True
    error = ""

    def __init__(self):
        self.sessions = []
        self.titles = []


class FakeAudio:
    def __init__(self, available=True):
        self.available = available
        self.last_sound = -1e9
        self.rhythm = 0.5
        self.level = 0.0
        self.beats = []
        self.restarts = 0

    def take_beats(self):
        beats, self.beats = self.beats, []
        return beats

    def restart(self):
        self.restarts += 1


def make_watcher(mode="music", audio=True):
    now = [100.0]
    watcher = MusicWatcher(FakeSessions(), FakeAudio(audio), mode, clock=lambda: now[0])
    watcher._reopened = now[0]
    return watcher, now


def test_watcher_dances_to_music_but_not_to_a_film():
    watcher, now = make_watcher()
    watcher.audio.last_sound = now[0]
    watcher.audio.beats = [1.0, 2.0]
    watcher.sessions.sessions = [MediaSession("chrome.exe", kind="music", title="Film")]
    assert watcher.poll() == (False, [])
    assert watcher.status == "Music: not music (no sign that it is music): Film"
    assert watcher.app == "chrome.exe"

    watcher.audio.beats = [1.0, 2.0]
    watcher.sessions.sessions = [MediaSession("Spotify.exe", title="Song", artist="Band")]
    assert watcher.poll() == (True, [1.0, 2.0])
    assert watcher.status == "Music: Band - Song (following the beat)"

    now[0] += 3.0  # the song went quiet
    assert watcher.poll() == (False, [])


def test_watcher_modes():
    watcher, now = make_watcher("any")
    watcher.audio.last_sound = now[0]
    watcher.sessions.sessions = [MediaSession("vlc.exe", kind="video")]
    assert watcher.poll()[0] is True
    assert watcher.status == "Sound: has a beat"
    watcher.audio.rhythm = 0.1  # people talking: sound, but no steady beat
    assert watcher.poll()[0] is False
    assert watcher.status == "Sound: no steady beat"
    watcher.audio.rhythm = 0.25  # not enough to start dancing...
    assert watcher.poll()[0] is False
    watcher.audio.rhythm = 0.4
    assert watcher.poll()[0] is True
    watcher.audio.rhythm = 0.25  # ...but enough to keep going
    assert watcher.poll()[0] is True
    watcher.mode = "off"
    assert watcher.poll()[0] is False
    assert watcher.status == "Music: off"

    # Without a way to hear the sound, the list of playing apps decides alone.
    watcher, now = make_watcher("music", audio=False)
    watcher.sessions.sessions = [MediaSession("Spotify.exe")]
    assert watcher.poll() == (True, [])
    assert watcher.status.endswith("(own tempo)")


def test_watcher_reopens_the_sound_output_when_music_plays_but_nothing_is_heard():
    watcher, now = make_watcher()
    watcher.sessions.sessions = [MediaSession("Spotify.exe")]
    watcher.poll()
    assert watcher.audio.restarts == 0
    now[0] += 7.0
    watcher.poll()
    watcher.poll()
    assert watcher.audio.restarts == 1


def test_watcher_reports_how_loud_the_music_is_next_to_its_usual_level():
    watcher, now = make_watcher()
    watcher.sessions.sessions = [MediaSession("Spotify.exe")]
    watcher.audio.level = 0.1
    for _ in range(100):
        now[0] += 0.1
        watcher.audio.last_sound = now[0]
        watcher.poll()
    assert watcher.energy == pytest.approx(0.5, abs=0.02)

    watcher.audio.level = 0.2
    now[0] += 0.1
    watcher.audio.last_sound = now[0]
    watcher.poll()
    assert watcher.energy > 0.9

    watcher.audio.level = 0.03
    now[0] += 0.1
    watcher.poll()
    assert watcher.energy < 0.1

    watcher.audio.level = 0.2
    watcher.audio.rhythm = 0.1  # loud but without a clear beat: gentle moves
    now[0] += 0.1
    watcher.audio.last_sound = now[0]
    assert watcher.poll()[0] is True
    assert watcher.energy == 0.2

    watcher.sessions.sessions = []
    watcher.poll()
    assert watcher.energy == 0.5


def test_watcher_remembers_the_apps_chosen_to_always_dance_to():
    watcher, now = make_watcher()
    watcher.audio.last_sound = now[0]
    watcher.sessions.sessions = [MediaSession("SomePlayer.exe", title="Song")]
    assert watcher.poll()[0] is False
    watcher.always.add(watcher.app.lower())
    assert watcher.poll()[0] is True
