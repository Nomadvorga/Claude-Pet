//! Finds beats in a stream of sound. STUB: replaced by the port of
//! `BeatTracker` from clawdpet/music.py.

pub struct BeatTracker {
    /// Smoothed loudness of the sound, 0..1.
    pub level: f32,
    /// How steady the rhythm of the last seconds is: about 0.1-0.2 for speech,
    /// 0.4-0.9 for music with a beat.
    pub rhythm: f32,
}

impl BeatTracker {
    pub fn new(_rate: u32) -> BeatTracker {
        BeatTracker { level: 0.0, rhythm: 0.0 }
    }

    /// Take mono samples in -1..1; push the strength of each beat found.
    pub fn feed(&mut self, _samples: &[f32], _beats: &mut Vec<f32>) {}
}
