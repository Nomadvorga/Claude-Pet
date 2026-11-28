//! Pixel pictures of the pet, built in code. STUB: the interface the other
//! modules rely on; the real port replaces the bodies.

pub const WIDTH: usize = 16;
pub const HEIGHT: usize = 10;
/// Empty space around the pet's box, so particles and small hops have room.
pub const PAD_X: usize = 4;
pub const PAD_TOP: usize = 16;
pub const CANVAS_W: usize = WIDTH + 2 * PAD_X;
pub const CANVAS_H: usize = HEIGHT + PAD_TOP;

/// One finished picture: a colour index for every sprite pixel, 0 = empty.
#[derive(Clone, PartialEq, Eq)]
pub struct Canvas {
    pub cells: [[u8; CANVAS_W]; CANVAS_H],
}

impl Canvas {
    pub const fn new() -> Canvas {
        Canvas { cells: [[0; CANVAS_W]; CANVAS_H] }
    }
}

/// Red, green, blue, alpha of a colour index. Index 0 is never asked for.
pub fn rgba(index: u8) -> [u8; 4] {
    match index {
        1 => [0xD9, 0x77, 0x57, 0xFF],
        _ => [0x1F, 0x1A, 0x17, 0xFF],
    }
}

/// Everything needed to draw the pet at one moment. Cheap to copy and compare.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct View {
    pub hat: bool,
}

/// Draw a view into a canvas (clearing it first).
pub fn compose(_view: &View, canvas: &mut Canvas) {
    *canvas = Canvas::new();
}

/// Props are small things outside the pet's canvas (a ball, a gift box, a
/// cookie); the shell draws each in its own tiny window.
pub const PROP_SIZE: usize = 8;
pub const MAX_PROPS: usize = 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PropKind {
    Ball,
}

/// A prop on the screen: `x`, `y` are the screen pixels of its top-left corner.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Prop {
    pub kind: PropKind,
    pub frame: u8,
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, PartialEq, Eq)]
pub struct PropCanvas {
    pub cells: [[u8; PROP_SIZE]; PROP_SIZE],
}

/// Draw a prop's current frame (clearing the canvas first).
pub fn compose_prop(_prop: &Prop, canvas: &mut PropCanvas) {
    canvas.cells = [[0; PROP_SIZE]; PROP_SIZE];
}
