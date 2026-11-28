//! The pet's behaviour, with no Windows code. STUB: the interface the shell
//! relies on; the real port replaces the bodies.

use crate::sprites::{Prop, View};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Bounds {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub floor: f32,
}

/// Something the pet can stand on besides the floor: the top edge of a
/// window, in screen pixels.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Ledge {
    pub left: f32,
    pub right: f32,
    pub y: f32,
}

/// What the shell tells the brain about the outside world on every tick.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Senses {
    /// Mouse position in screen pixels.
    pub cursor: Option<(f32, f32)>,
    /// Seconds since the user last touched the mouse or keyboard.
    pub idle_seconds: f32,
    /// The keyboard is in use right now (only that fact, never which keys).
    pub typing: bool,
    /// How busy the processor is, 0..1.
    pub cpu_load: f32,
    pub on_battery: bool,
    pub battery_low: bool,
    /// Local time and date.
    pub hour: u8,
    pub minute: u8,
    pub month: u8,
    pub day: u8,
}

pub struct Brain {
    view: View,
    x: f32,
    y: f32,
}

impl Brain {
    /// `scale` is screen pixels per sprite pixel; the pet's box is
    /// `sprites::WIDTH * scale` by `sprites::HEIGHT * scale`.
    pub fn new(bounds: Bounds, scale: f32, _seed: u64) -> Brain {
        Brain { view: View::default(), x: bounds.left, y: bounds.floor - 10.0 * scale }
    }

    /// The labels and names for the "Do" menu: (label, name for `do_action`).
    pub fn menu_actions() -> &'static [(&'static str, &'static str)] {
        &[("Jump", "jump")]
    }

    pub fn tick(&mut self, _dt: f32, _senses: &Senses) {}

    /// The screen changed size or the taskbar moved.
    pub fn set_bounds(&mut self, _bounds: Bounds) {}

    /// The current window tops to stand on; called whenever they change.
    pub fn set_ledges(&mut self, _ledges: &[Ledge]) {}

    /// Screen pixels of the top-left corner of the pet's box.
    pub fn position(&self) -> (f32, f32) {
        (self.x, self.y)
    }

    pub fn view(&self) -> &View {
        &self.view
    }

    /// Up to `sprites::MAX_PROPS` things lying around the screen.
    pub fn props(&self) -> &[Prop] {
        &[]
    }

    /// True while something is moving and the shell should tick at full
    /// speed; false when a slow tick (about 10 a second) loses nothing.
    pub fn lively(&self) -> bool {
        true
    }

    pub fn grab(&mut self) {}
    pub fn drag_to(&mut self, _x: f32, _y: f32) {}
    pub fn release(&mut self) {}
    /// A click without dragging.
    pub fn poke(&mut self) {}
    /// The mouse moved this many pixels over the pet without pressing.
    pub fn stroke(&mut self, _distance: f32) {}

    pub fn set_music(&mut self, _playing: bool) {}
    pub fn beat(&mut self, _strength: f32) {}
    pub fn new_song(&mut self) {}
    /// Loudness of the music next to its usual level: 0 quiet, 0.5 usual, 1 loud.
    pub fn set_energy(&mut self, _energy: f32) {}

    pub fn hat(&self) -> bool {
        self.view.hat
    }
    pub fn set_hat(&mut self, on: bool) {
        self.view.hat = on;
    }

    /// Start an action by name. False if the pet can't right now.
    pub fn do_action(&mut self, _name: &str) -> bool {
        false
    }
}
