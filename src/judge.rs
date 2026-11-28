//! Tells music apart from films and videos. STUB: replaced by the port of
//! `judge` and `classify` from clawdpet/music.py.

/// One thing the system says is playing. `kind` is "music", "video" or "".
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct MediaSession {
    pub app: String,
    pub playing: bool,
    pub kind: String,
    pub title: String,
    pub artist: String,
    pub album: String,
}
