//! Answers two questions for the pet: is music playing, and did a beat just
//! land. STUB: replaced by the port of `MusicWatcher` from clawdpet/music.py.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// Music apps and music sites only.
    Music,
    /// Any sound with a steady beat, whatever plays it.
    Any,
    Off,
}

impl Mode {
    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Music => "music",
            Mode::Any => "any",
            Mode::Off => "off",
        }
    }

    pub fn parse(text: &str) -> Mode {
        match text {
            "any" => Mode::Any,
            "off" => Mode::Off,
            _ => Mode::Music,
        }
    }
}

/// The answer of one `poll`.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Heard {
    pub playing: bool,
    /// Loudness next to the usual loudness of this music: 0 quiet, 0.5 usual, 1 loud.
    pub energy: f32,
    /// The track changed since the last poll.
    pub new_song: bool,
}

pub struct MusicWatcher {
    mode: Mode,
    always: Vec<String>,
}

impl MusicWatcher {
    /// A watcher on the real system: Windows' list of playing media and the
    /// sound output. On other systems it hears nothing.
    pub fn system() -> MusicWatcher {
        MusicWatcher { mode: Mode::Music, always: Vec::new() }
    }

    /// Start and stop the background listening.
    pub fn start(&mut self) {}
    pub fn stop(&mut self) {}

    /// `now` is seconds on any steady clock. The strengths of the beats since
    /// the last call are pushed to `beats` (only while playing).
    pub fn poll(&mut self, _now: f64, _beats: &mut Vec<f32>) -> Heard {
        Heard { playing: false, energy: 0.5, new_song: false }
    }

    /// One line for the menu saying what is playing and why it does or doesn't count.
    pub fn status(&self) -> String {
        String::from("Music: nothing is playing")
    }

    /// The app whose sound decided the last answer ("" if nothing plays).
    pub fn app(&self) -> &str {
        ""
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }
    pub fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
    }

    /// Apps the user chose to always dance to (lower-case names).
    pub fn always(&self) -> &[String] {
        &self.always
    }
    pub fn set_always(&mut self, app: &str, on: bool) {
        let app = app.to_lowercase();
        self.always.retain(|a| *a != app);
        if on {
            self.always.push(app);
        }
    }

    /// A few lines saying everything the watcher sees right now, for the
    /// "Save music report" menu item.
    pub fn report(&self) -> String {
        self.status()
    }
}
