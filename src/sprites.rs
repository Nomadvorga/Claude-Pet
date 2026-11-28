//! Pixel pictures of the pet, built in code.
//!
//! In the small drawings below '.' is empty and every other letter is a
//! colour (see `colour`); 'X' takes the colour the caller asks for.

use crate::font;

pub const WIDTH: usize = 16;
pub const HEIGHT: usize = 10;
/// Empty space around the pet's box, so particles and small hops have room.
pub const PAD_X: usize = 4;
pub const PAD_TOP: usize = 16;
pub const CANVAS_W: usize = WIDTH + 2 * PAD_X;
pub const CANVAS_H: usize = HEIGHT + PAD_TOP;

/// How many particles a view can carry.
pub const MAX_PARTICLES: usize = 24;
/// Rows of the New Year hat; its last row sits on top of the head.
pub const HAT_ROWS: usize = 5;

pub const BODY: u8 = 1;
pub const EYE: u8 = 2;
pub const BLUE: u8 = 3;
pub const PINK: u8 = 4;
pub const YELLOW: u8 = 5;
pub const GREY: u8 = 6;
pub const RED: u8 = 7;
pub const HAT_RED: u8 = 8;
pub const WHITE: u8 = 9;
pub const GREEN: u8 = 10;
pub const BROWN: u8 = 11;
pub const DARK: u8 = 12;
pub const VIOLET: u8 = 13;
pub const TAN: u8 = 14;
pub const INDIGO: u8 = 15;

const fn colour(letter: u8) -> u8 {
    match letter {
        b'O' => BODY,
        b'K' => EYE,
        b'B' => BLUE,
        b'P' => PINK,
        b'Y' => YELLOW,
        b'G' => GREY,
        b'R' => RED,
        b'H' => HAT_RED,
        b'W' => WHITE,
        b'N' => GREEN,
        b'T' => BROWN,
        b'D' => DARK,
        b'V' => VIOLET,
        b'E' => TAN,
        b'I' => INDIGO,
        _ => 0,
    }
}

/// Red, green, blue, alpha of a colour index. Index 0 is never asked for.
pub fn rgba(index: u8) -> [u8; 4] {
    let [r, g, b] = match index {
        BODY => [0xD9, 0x77, 0x57],
        EYE => [0x1F, 0x1A, 0x17],
        BLUE => [0x7F, 0xB2, 0xFF],
        PINK => [0xFF, 0x6F, 0x91],
        YELLOW => [0xFF, 0xD2, 0x4A],
        GREY => [0xCB, 0xBF, 0xB4],
        RED => [0xFF, 0x5A, 0x4F],
        HAT_RED => [0xE0, 0x34, 0x3C],
        WHITE => [0xFF, 0xFF, 0xFF],
        GREEN => [0x5F, 0xB8, 0x5A],
        BROWN => [0x8A, 0x5A, 0x3C],
        DARK => [0x4A, 0x4A, 0x55],
        VIOLET => [0xB4, 0x8C, 0xFF],
        TAN => [0xE8, 0xB8, 0x78],
        INDIGO => [0x3F, 0x6F, 0xF0],
        _ => [0x1F, 0x1A, 0x17],
    };
    [r, g, b, 0xFF]
}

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

impl Default for Canvas {
    fn default() -> Canvas {
        Canvas::new()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Pose {
    #[default]
    Stand,
    WalkA,
    WalkB,
    Tap,
    Blink,
    LookUp,
    LookDown,
    Back,
    Squash,
    Crouch,
    Held,
    HeldA,
    HeldB,
    Surprised,
    Sit,
    Sleep,
    Stretch,
    Happy,
    Cheer,
    WaveA,
    WaveB,
    DanceL,
    DanceR,
    DanceLow,
    DizzyA,
    DizzyB,
    Lie,
    PlankUp,
    PlankDown,
    SitBack,
    SitDown,
    SitUp,
    SitHappy,
    SitTypeA,
    SitTypeB,
    Sad,
    SadSit,
    Hug,
    DragA,
    DragB,
    DangleA,
    DangleB,
    TiptoeA,
    TiptoeB,
    Duck,
    Bow,
    Nod,
    KickL,
    KickR,
    Reach,
    Wink,
    JackOpen,
    JackClosed,
    FanA,
    FanB,
}

impl Pose {
    pub const ALL: [Pose; 55] = [
        Pose::Stand,
        Pose::WalkA,
        Pose::WalkB,
        Pose::Tap,
        Pose::Blink,
        Pose::LookUp,
        Pose::LookDown,
        Pose::Back,
        Pose::Squash,
        Pose::Crouch,
        Pose::Held,
        Pose::HeldA,
        Pose::HeldB,
        Pose::Surprised,
        Pose::Sit,
        Pose::Sleep,
        Pose::Stretch,
        Pose::Happy,
        Pose::Cheer,
        Pose::WaveA,
        Pose::WaveB,
        Pose::DanceL,
        Pose::DanceR,
        Pose::DanceLow,
        Pose::DizzyA,
        Pose::DizzyB,
        Pose::Lie,
        Pose::PlankUp,
        Pose::PlankDown,
        Pose::SitBack,
        Pose::SitDown,
        Pose::SitUp,
        Pose::SitHappy,
        Pose::SitTypeA,
        Pose::SitTypeB,
        Pose::Sad,
        Pose::SadSit,
        Pose::Hug,
        Pose::DragA,
        Pose::DragB,
        Pose::DangleA,
        Pose::DangleB,
        Pose::TiptoeA,
        Pose::TiptoeB,
        Pose::Duck,
        Pose::Bow,
        Pose::Nod,
        Pose::KickL,
        Pose::KickR,
        Pose::Reach,
        Pose::Wink,
        Pose::JackOpen,
        Pose::JackClosed,
        Pose::FanA,
        Pose::FanB,
    ];
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Eyes {
    Open,
    Blink,
    Up,
    Down,
    None,
    Happy,
    Wide,
    DizzyA,
    DizzyB,
    Wink,
}

/// Row of each arm (left, right) below the top of the body.
#[derive(Clone, Copy)]
enum Arms {
    Down,
    Up,
    High,
    Low,
    LeftUp,
    RightUp,
    WaveA,
    WaveB,
    TypeA,
    TypeB,
}

impl Arms {
    const fn rows(self) -> (usize, usize) {
        match self {
            Arms::Down => (3, 3),
            Arms::Up => (1, 1),
            Arms::High => (0, 0),
            Arms::Low => (4, 4),
            Arms::LeftUp => (1, 4),
            Arms::RightUp => (4, 1),
            Arms::WaveA => (3, 1),
            Arms::WaveB => (3, 0),
            Arms::TypeA => (4, 3),
            Arms::TypeB => (3, 4),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Shape {
    /// The usual box on four legs, lowered by `drop` rows.
    Box,
    /// Lying flat on the belly.
    Flat,
    /// Flat but pushed up on straight arms.
    Plank,
}

#[derive(Clone, Copy)]
struct Spec {
    eyes: Eyes,
    arms: Arms,
    legs: [u8; 4],
    drop: usize,
    shape: Shape,
}

const LONG: [u8; 4] = [2, 2, 2, 2];
const SHORT: [u8; 4] = [1, 1, 1, 1];
const NONE: [u8; 4] = [0, 0, 0, 0];
const STEP_A: [u8; 4] = [1, 2, 1, 2];
const STEP_B: [u8; 4] = [2, 1, 2, 1];

const fn spec(eyes: Eyes, arms: Arms, legs: [u8; 4], drop: usize) -> Spec {
    Spec { eyes, arms, legs, drop, shape: Shape::Box }
}

const fn flat(eyes: Eyes, shape: Shape) -> Spec {
    Spec { eyes, arms: Arms::Down, legs: NONE, drop: 0, shape }
}

const fn spec_of(pose: Pose) -> Spec {
    use Arms as A;
    use Eyes as E;
    match pose {
        Pose::Stand => spec(E::Open, A::Down, LONG, 0),
        Pose::WalkA => spec(E::Open, A::Down, STEP_A, 0),
        Pose::WalkB => spec(E::Open, A::Down, STEP_B, 0),
        Pose::Tap => spec(E::Open, A::Down, [2, 2, 2, 1], 0),
        Pose::Blink => spec(E::Blink, A::Down, LONG, 0),
        Pose::LookUp => spec(E::Up, A::Down, LONG, 0),
        Pose::LookDown => spec(E::Down, A::Down, LONG, 0),
        Pose::Back => spec(E::None, A::Down, LONG, 0),
        Pose::Squash => spec(E::Open, A::Down, SHORT, 1),
        Pose::Crouch => spec(E::Open, A::Low, SHORT, 1),
        Pose::Held => spec(E::Open, A::Up, LONG, 0),
        Pose::HeldA => spec(E::Open, A::Up, [1, 2, 2, 1], 0),
        Pose::HeldB => spec(E::Open, A::Up, [2, 1, 1, 2], 0),
        Pose::Surprised => spec(E::Wide, A::Up, LONG, 0),
        Pose::Sit => spec(E::Open, A::Low, NONE, 2),
        Pose::Sleep => spec(E::Blink, A::Low, NONE, 2),
        Pose::Stretch => spec(E::Blink, A::High, LONG, 0),
        Pose::Happy => spec(E::Happy, A::Down, LONG, 0),
        Pose::Cheer => spec(E::Happy, A::High, LONG, 0),
        Pose::WaveA => spec(E::Happy, A::WaveA, LONG, 0),
        Pose::WaveB => spec(E::Happy, A::WaveB, LONG, 0),
        Pose::DanceL => spec(E::Happy, A::LeftUp, LONG, 0),
        Pose::DanceR => spec(E::Happy, A::RightUp, LONG, 0),
        Pose::DanceLow => spec(E::Happy, A::Low, SHORT, 1),
        Pose::DizzyA => spec(E::DizzyA, A::Down, LONG, 0),
        Pose::DizzyB => spec(E::DizzyB, A::Down, LONG, 0),
        Pose::Lie => flat(E::Blink, Shape::Flat),
        Pose::PlankUp => flat(E::Open, Shape::Plank),
        Pose::PlankDown => flat(E::Open, Shape::Flat),
        Pose::SitBack => spec(E::None, A::Low, NONE, 2),
        Pose::SitDown => spec(E::Down, A::Low, NONE, 2),
        Pose::SitUp => spec(E::Up, A::Low, NONE, 2),
        Pose::SitHappy => spec(E::Happy, A::Low, NONE, 2),
        Pose::SitTypeA => spec(E::Open, A::TypeA, NONE, 2),
        Pose::SitTypeB => spec(E::Open, A::TypeB, NONE, 2),
        Pose::Sad => spec(E::Down, A::Low, LONG, 0),
        Pose::SadSit => spec(E::Down, A::Low, NONE, 2),
        Pose::Hug => spec(E::Blink, A::Low, LONG, 0),
        Pose::DragA => spec(E::Down, A::Low, STEP_A, 0),
        Pose::DragB => spec(E::Down, A::Low, STEP_B, 0),
        Pose::DangleA => spec(E::Open, A::Low, STEP_B, 0),
        Pose::DangleB => spec(E::Open, A::Low, STEP_A, 0),
        Pose::TiptoeA => spec(E::Open, A::Up, STEP_A, 0),
        Pose::TiptoeB => spec(E::Open, A::Up, STEP_B, 0),
        Pose::Duck => spec(E::Blink, A::High, NONE, 2),
        Pose::Bow => spec(E::Down, A::Low, SHORT, 1),
        Pose::Nod => spec(E::Blink, A::Low, SHORT, 1),
        Pose::KickL => spec(E::Happy, A::RightUp, [0, 2, 2, 2], 0),
        Pose::KickR => spec(E::Happy, A::LeftUp, [2, 2, 2, 0], 0),
        Pose::Reach => spec(E::Up, A::High, LONG, 0),
        Pose::Wink => spec(E::Wink, A::WaveB, LONG, 0),
        Pose::JackOpen => spec(E::Happy, A::High, [2, 0, 0, 2], 0),
        Pose::JackClosed => spec(E::Happy, A::Down, [0, 2, 2, 0], 0),
        Pose::FanA => spec(E::Blink, A::WaveA, LONG, 0),
        Pose::FanB => spec(E::Blink, A::WaveB, LONG, 0),
    }
}

const BODY_LEFT: usize = 2;
const BODY_RIGHT: usize = 13;
const BODY_ROWS: usize = 7;
const FLAT_ROWS: usize = 5;
const PLANK_LIFT: usize = 2;
const LEG_COLUMNS: [usize; 4] = [3, 5, 10, 12];
const EYE_COLUMNS: [usize; 2] = [4, 11];

/// Row of the frame where the pet's body starts in this pose.
pub fn head_top(pose: Pose) -> usize {
    let spec = spec_of(pose);
    match spec.shape {
        Shape::Box => HEIGHT - 2 - BODY_ROWS + spec.drop,
        Shape::Flat => HEIGHT - FLAT_ROWS,
        Shape::Plank => HEIGHT - FLAT_ROWS - PLANK_LIFT,
    }
}

/// First and last column of the body in this pose.
fn body_sides(pose: Pose) -> (usize, usize) {
    match spec_of(pose).shape {
        Shape::Box => (BODY_LEFT, BODY_RIGHT),
        _ => (BODY_LEFT - 1, BODY_RIGHT + 1),
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Mouth {
    #[default]
    None,
    Small,
    Open,
}

pub type Frame = [[u8; WIDTH]; HEIGHT];

/// Frame for a pose. `facing` is -1 (left), 0 (front) or 1 (right) and
/// shifts the eyes and the mouth. The feet always touch the bottom row.
pub fn frame_for(pose: Pose, facing: i8, mouth: Mouth) -> Frame {
    let spec = spec_of(pose);
    let mut grid = [[0u8; WIDTH]; HEIGHT];
    let top = head_top(pose);
    let (left, right) = body_sides(pose);
    let rows = if spec.shape == Shape::Box { BODY_ROWS } else { FLAT_ROWS };

    for row in &mut grid[top..top + rows] {
        for cell in &mut row[left..=right] {
            *cell = BODY;
        }
    }

    match spec.shape {
        Shape::Box => {
            let (left_arm, right_arm) = spec.arms.rows();
            for (arm_row, columns) in [(left_arm, [0, 1]), (right_arm, [WIDTH - 2, WIDTH - 1])] {
                for row in [top + arm_row, top + arm_row + 1] {
                    for col in columns {
                        grid[row][col] = BODY;
                    }
                }
            }
            let body_bottom = top + BODY_ROWS;
            for (col, length) in LEG_COLUMNS.into_iter().zip(spec.legs) {
                for row in grid.iter_mut().skip(body_bottom).take(length as usize) {
                    row[col] = BODY;
                }
            }
        }
        Shape::Flat => {
            grid[HEIGHT - 1][0] = BODY;
            grid[HEIGHT - 1][WIDTH - 1] = BODY;
        }
        Shape::Plank => {
            for row in &mut grid[top + FLAT_ROWS..] {
                row[BODY_LEFT] = BODY;
                row[BODY_RIGHT] = BODY;
            }
        }
    }

    let shift = facing.clamp(-1, 1) as isize;
    let eye_left = (EYE_COLUMNS[0] as isize + shift) as usize;
    let eye_right = (EYE_COLUMNS[1] as isize + shift) as usize;
    let mut dot = |row: usize, col: usize| grid[row][col] = EYE;
    // A flat body is two rows lower than a box, so its face sits one row higher.
    let face = if spec.shape == Shape::Box { top } else { top - 1 };
    match spec.eyes {
        Eyes::None => {}
        Eyes::Happy => {
            for col in [eye_left, eye_right] {
                dot(face + 2, col);
                dot(face + 3, col - 1);
                dot(face + 3, col + 1);
            }
        }
        Eyes::DizzyA | Eyes::DizzyB => {
            let (high, low) =
                if spec.eyes == Eyes::DizzyA { (eye_left, eye_right) } else { (eye_right, eye_left) };
            dot(face + 1, high);
            dot(face + 2, high);
            dot(face + 3, low);
            dot(face + 4, low);
        }
        Eyes::Wink => {
            dot(face + 3, eye_left);
            dot(face + 2, eye_right);
            dot(face + 3, eye_right);
        }
        other => {
            let (first, last) = match other {
                Eyes::Blink => (3, 3),
                Eyes::Up => (1, 2),
                Eyes::Down => (3, 4),
                Eyes::Wide => (1, 3),
                _ => (2, 3),
            };
            for row in face + first..=face + last {
                dot(row, eye_left);
                dot(row, eye_right);
            }
        }
    }

    if spec.eyes != Eyes::None {
        let col = (7 + shift) as usize;
        let rows = match mouth {
            Mouth::None => 0..0,
            Mouth::Small => face + 5..face + 6,
            Mouth::Open => face + 4..face + 6,
        };
        for row in rows {
            grid[row][col] = EYE;
            grid[row][col + 1] = EYE;
        }
    }
    grid
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Glyph {
    #[default]
    None,
    NoteB,
    NoteP,
    NoteY,
    Zzz,
    Heart,
    SmallHeart,
    Star,
    Dust,
    Snow,
    Bang,
    Ask,
    Drop,
    Puff,
    Pop,
    /// A soap bubble.
    Soap,
    /// A camera flash.
    Flash,
    /// One pixel of the given colour: confetti, crumbs, sparks.
    Bit(u8),
}

const NOTE: &[&str] = &[".XX", ".X.", ".X.", "XX."];

fn glyph_art(glyph: Glyph) -> (&'static [&'static str], u8) {
    match glyph {
        Glyph::None => (&[], 0),
        Glyph::NoteB => (NOTE, BLUE),
        Glyph::NoteP => (NOTE, PINK),
        Glyph::NoteY => (NOTE, YELLOW),
        Glyph::Zzz => (&["BBBB", "..B.", ".B..", "BBBB"], 0),
        Glyph::Heart => (&[".P.P.", "PPPPP", "PPPPP", ".PPP.", "..P.."], 0),
        Glyph::SmallHeart => (&["P.P", "PPP", ".P."], 0),
        Glyph::Star => (&[".Y.", "YYY", ".Y."], 0),
        Glyph::Dust => (&["GG"], 0),
        Glyph::Snow => (&["W"], 0),
        Glyph::Bang => (&["RR", "RR", "RR", "..", "RR"], 0),
        Glyph::Ask => (&["BBB", "..B", ".B.", "...", ".B."], 0),
        Glyph::Drop => (&["B", "B"], 0),
        Glyph::Puff => (&[".GG.", "GGGG", ".GG."], 0),
        Glyph::Pop => (&["P.P.P", ".....", "P...P", ".....", "P.P.P"], 0),
        Glyph::Soap => (&[".BB.", "B.WB", "B..B", ".BB."], 0),
        Glyph::Flash => (&["W.W.W", ".WWW.", "WWWWW", ".WWW.", "W.W.W"], 0),
        Glyph::Bit(tint) => (&["X"], tint),
    }
}

/// A particle as drawn: its top-left corner in canvas cells.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Speck {
    pub glyph: Glyph,
    pub x: i8,
    pub y: i8,
}

/// Something the pet holds or wears for one action, drawn over him.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Item {
    #[default]
    None,
    Book,
    Phone,
    Laptop,
    Guitar,
    Gum,
    Cloud,
    Mug,
    Balloon,
    Yoyo,
    Rope,
    Barbell,
    Hoop,
    Umbrella,
    Wand,
    Camera,
    Rod,
    Board,
}

const BARBELL: &[&str] = &["DD................DD", "DDGGGGGGGGGGGGGGGGDD", "DD................DD"];
const CAMERA: &[&str] = &["..DDD...", "DDDDDDDD", "DDBBDDWD", "DDBBDDDD", "DDDDDDDD"];
const MUG: &[&str] = &["WWWW.", "WWWWW", "WWWW."];

/// Columns (from the left of the pet's box), rows (from the top of the head)
/// and drawing of an item.
fn item_art(item: Item, frame: u8) -> (i32, i32, &'static [&'static str]) {
    let odd = frame % 2 == 1;
    match item {
        Item::None => (0, 0, &[]),
        Item::Book if odd => (5, 3, &["WWTTWW", "WWTTGW", "WGTTWW", "TTTTTT"]),
        Item::Book => (5, 3, &["WWTTWW", "WGTTGW", "WWTTWW", "TTTTTT"]),
        Item::Phone if odd => (6, 3, &["DDDD", "DWWD", "DBBD", "DBBD", "DDDD"]),
        Item::Phone => (6, 3, &["DDDD", "DBBD", "DBBD", "DBBD", "DDDD"]),
        Item::Laptop => (3, 4, &[".GGGGGGGG.", ".GGGWWGGG.", "DDDDDDDDDD"]),
        Item::Guitar if odd => (2, 4, &["........TT.", ".EEE.TTTT..", "EEKEETT....", ".EEE......."]),
        Item::Guitar => (2, 4, &[".........TT", ".EEE..TTT..", "EEKEETT....", ".EEE......."]),
        Item::Gum => match frame {
            0 => (7, 5, &["PP"]),
            1 => (7, 4, &["PP", "PP"]),
            2 => (6, 3, &[".PP.", "PWPP", "PPPP", ".PP."]),
            _ => (5, 2, &[".PPPP.", "PWPPPP", "PWPPPP", "PPPPPP", "PPPPPP", ".PPPP."]),
        },
        Item::Cloud if odd => (3, -5, &["..GGGG....", ".GGGGGGG..", "GGGGGGGGG.", "..B..B..B."]),
        Item::Cloud => (3, -5, &["..GGGG....", ".GGGGGGG..", "GGGGGGGGG.", ".B..B..B.."]),
        // Frame 1 is the sip.
        Item::Mug if odd => (6, 3, MUG),
        Item::Mug => (6, 4, MUG),
        Item::Balloon => match frame {
            0 => (
                11,
                -9,
                &[
                    ".RRRR.", "RWRRRR", "RRRRRR", "RRRRRR", ".RRRR.", "..RR..", "...G..", "...G..",
                    "...G..", "...G..",
                ],
            ),
            1 => (
                10,
                -9,
                &[
                    ".RRRR..", "RWRRRR.", "RRRRRR.", "RRRRRR.", ".RRRR..", "..RR...", "...G...",
                    "....G..", "....G..", "....G..",
                ],
            ),
            // Let go, and on its way up.
            2 => (11, -13, &[".RRRR.", "RWRRRR", "RRRRRR", "RRRRRR", ".RRRR.", "..RR..", "...G..", "..G..."]),
            _ => (12, -17, &[".RRRR.", "RWRRRR", "RRRRRR", "RRRRRR", ".RRRR.", "..RR..", "..G...", "...G.."]),
        },
        // The frame is how far the string has run out.
        Item::Yoyo => match frame {
            0 => (15, 3, &["RR", "RR"]),
            1 => (15, 3, &["G.", "RR", "RR"]),
            2 => (15, 3, &["G.", "G.", "RR", "RR"]),
            3 => (15, 3, &["G.", "G.", "G.", "RR", "RR"]),
            _ => (15, 3, &["G.", "G.", "G.", "G.", "RR", "RR"]),
        },
        // Under the feet while he is in the air, else over the head.
        Item::Rope if odd => (
            -1,
            4,
            &[
                "G................G",
                "G................G",
                "G................G",
                "G................G",
                ".G..............G.",
                "..GGGGGGGGGGGGGG..",
            ],
        ),
        Item::Rope => (
            -1,
            -7,
            &[
                "....GGGGGGGGGG....",
                "..GG..........GG..",
                ".G..............G.",
                "G................G",
                "G................G",
                "G................G",
                "G................G",
                "G................G",
                "G................G",
                "G................G",
                "G................G",
            ],
        ),
        // On the floor, at the chest, over the head.
        Item::Barbell => match frame {
            0 => (-2, 3, BARBELL),
            1 => (-2, 0, BARBELL),
            _ => (-2, -2, BARBELL),
        },
        Item::Hoop if odd => (0, 4, &["..............VV", "..VVVVVVVVVVVV..", "VV.............."]),
        Item::Hoop => (0, 4, &["VV..............", "..VVVVVVVVVVVV..", "..............VV"]),
        Item::Umbrella => (
            0,
            -9,
            &[
                "....RRRRRRRR....",
                "..RRRRRRRRRRRR..",
                ".RRRRWRRRRWRRRR.",
                "RRRRRWRRRRWRRRRR",
                "..............D.",
                "..............D.",
                "..............D.",
                "..............D.",
                "..............D.",
                "..............D.",
            ],
        ),
        Item::Wand => (14, -3, &[".BB.", "B..B", ".BB.", ".G.."]),
        // At the eye, then lowered.
        Item::Camera if odd => (4, 4, CAMERA),
        Item::Camera => (4, 1, CAMERA),
        // Waiting, a bite, a fish on the line.
        Item::Rod => match frame {
            0 => (12, 0, &["......TG", ".....T.G", "....T..G", "...T...G", "..T....G", ".......G", ".......R"]),
            1 => (12, 0, &["......TG", ".....T.G", "....T..G", "...T...G", "..T....G", ".......G", "......BW"]),
            _ => (12, 0, &["......TG", ".....T.G", "....T.BK", "...T..BB", "..T...B."]),
        },
        Item::Board => (2, 9, &["TTTTTTTTTTTT", ".DD......DD."]),
    }
}

/// A short text or sign in a bubble above the pet's head.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Bubble {
    #[default]
    None,
    Hi,
    Zzz,
    Ask,
    Bang,
    Heart,
    Brr,
    Yum,
    Dots,
    Hic,
    Yay,
    Om,
    Battery,
    /// The time on the hour, 0 to 23.
    Hour(u8),
}

impl Bubble {
    /// The bubble's words; returns how many bytes of `text` are used.
    pub fn text(self, text: &mut [u8; 5]) -> usize {
        let words: &[u8] = match self {
            Bubble::Hi => b"hi!",
            Bubble::Zzz => b"zzz",
            Bubble::Ask => b"?",
            Bubble::Bang => b"!",
            Bubble::Brr => b"brr",
            Bubble::Yum => b"yum",
            Bubble::Dots => b"...",
            Bubble::Hic => b"hic",
            Bubble::Yay => b"yay",
            Bubble::Om => b"om",
            Bubble::Hour(hour) => {
                let hour = hour % 24;
                let digits = [b'0' + hour / 10, b'0' + hour % 10, b':', b'0', b'0'];
                let skip = usize::from(hour < 10);
                text[..5 - skip].copy_from_slice(&digits[skip..]);
                return 5 - skip;
            }
            Bubble::None | Bubble::Heart | Bubble::Battery => b"",
        };
        text[..words.len()].copy_from_slice(words);
        words.len()
    }

    /// A drawing shown instead of words.
    fn art(self) -> &'static [&'static str] {
        match self {
            Bubble::Heart => &[".P.P.", "PPPPP", "PPPPP", ".PPP.", "..P.."],
            Bubble::Battery => &["DDDDDDD.", "DR....DD", "DR....DD", "DR....DD", "DDDDDDD."],
            _ => &[],
        }
    }
}

const BUBBLE_ROWS: usize = font::ROWS + 4;

/// Everything needed to draw the pet at one moment. Cheap to copy and compare.
///
/// `dx` and `dy` shift the pet inside the canvas in sprite pixels. `tilt`
/// lays him on his side: 1 with the head to the right, -1 to the left.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct View {
    pub pose: Pose,
    pub facing: i8,
    pub dx: i8,
    pub dy: i8,
    pub flip: bool,
    pub tilt: i8,
    pub mouth: Mouth,
    pub item: Item,
    pub item_frame: u8,
    pub bubble: Bubble,
    pub hat: bool,
    pub headphones: bool,
    pub particles: [Speck; MAX_PARTICLES],
}

const HAT: [&str; HAT_ROWS] = [
    ".........HHH....",
    ".......HHHHHWW..",
    ".....HHHHHHHWW..",
    "....HHHHHHHH....",
    "...WWWWWWWWWW...",
];

fn stamp<const W: usize, const H: usize>(
    cells: &mut [[u8; W]; H],
    art: &[&str],
    left: i32,
    top: i32,
    tint: u8,
) {
    for (r, line) in art.iter().enumerate() {
        let y = top + r as i32;
        if y < 0 || y >= H as i32 {
            continue;
        }
        for (c, letter) in line.bytes().enumerate() {
            let x = left + c as i32;
            if letter != b'.' && x >= 0 && x < W as i32 {
                cells[y as usize][x as usize] = if letter == b'X' { tint } else { colour(letter) };
            }
        }
    }
}

/// The pet with everything he wears: the frame in the last `HEIGHT` rows and
/// room for the hat above it.
const TALL: usize = HEIGHT + HAT_ROWS + 1;

/// Headphones on a head whose top row is `head` and whose sides are the
/// columns `left` and `right`: a band arching over the head, and over each
/// side a rounded cup, its shell outside the head and its cushion on it.
fn wear_headphones(tall: &mut [[u8; WIDTH]; TALL], head: usize, left: usize, right: usize) {
    for cell in &mut tall[head - 2][left + 2..=right - 2] {
        *cell = INDIGO;
    }
    for col in [left, left + 1, right - 1, right] {
        tall[head - 1][col] = INDIGO;
    }
    for (row, cells) in tall[head..head + 4].iter_mut().enumerate() {
        cells[left] = BLUE;
        cells[right] = BLUE;
        if row == 1 || row == 2 {
            cells[left - 1] = INDIGO;
            cells[right + 1] = INDIGO;
        }
    }
}

/// Draw a view into a canvas (clearing it first).
pub fn compose(view: &View, canvas: &mut Canvas) {
    canvas.cells = [[0; CANVAS_W]; CANVAS_H];
    for speck in &view.particles {
        let (art, tint) = glyph_art(speck.glyph);
        stamp(&mut canvas.cells, art, speck.x as i32, speck.y as i32, tint);
    }

    let frame = frame_for(view.pose, view.facing, view.mouth);
    let head = head_top(view.pose);
    let base = TALL - HEIGHT;
    let mut tall = [[0u8; WIDTH]; TALL];
    tall[base..].copy_from_slice(&frame);
    let mut first = base;
    if view.headphones {
        let (left, right) = body_sides(view.pose);
        wear_headphones(&mut tall, base + head, left, right);
        first = first.min(base + head - 2);
    }
    if view.hat {
        first = base + head - HAT_ROWS;
        stamp(&mut tall, &HAT, 0, first as i32, 0);
    }
    let used = TALL - first;
    // Upside down the rows he fills are turned over in place.
    let cell = |row: usize, col: usize| {
        let row = if view.flip { used - 1 - row } else { row };
        tall[first + row][col]
    };

    let dx = view.dx as i32;
    let dy = view.dy as i32;
    let mut put = |x: i32, y: i32, value: u8| {
        if value != 0 && x >= 0 && y >= 0 && x < CANVAS_W as i32 && y < CANVAS_H as i32 {
            canvas.cells[y as usize][x as usize] = value;
        }
    };
    if view.tilt == 0 {
        let top = PAD_TOP as i32 + dy + first as i32 - base as i32;
        for row in 0..used {
            for col in 0..WIDTH {
                put(PAD_X as i32 + dx + col as i32, top + row as i32, cell(row, col));
            }
        }
    } else {
        // On his side he is as tall as he was wide; the feet keep to the
        // third column from the edge of the box they point at.
        let top = (CANVAS_H - WIDTH) as i32 + dy;
        let head_right = view.tilt > 0;
        let left = PAD_X as i32 + dx + if head_right { 3 } else { 13 - used as i32 };
        for row in 0..WIDTH {
            for col in 0..used {
                let value =
                    if head_right { cell(used - 1 - col, row) } else { cell(col, WIDTH - 1 - row) };
                put(left + col as i32, top + row as i32, value);
            }
        }
    }

    let head_row = PAD_TOP as i32 + dy + head as i32 - if view.hat { HAT_ROWS as i32 } else { 0 };
    if view.tilt == 0 && !view.flip {
        let (left, top, art) = item_art(view.item, view.item_frame);
        // Things held are placed from the bare head; the cloud clears the hat.
        let from = if view.item == Item::Cloud { head_row } else { PAD_TOP as i32 + dy + head as i32 };
        let top = from + top;
        stamp(&mut canvas.cells, art, PAD_X as i32 + dx + left, top, 0);
    }
    if view.bubble != Bubble::None {
        draw_bubble(canvas, view.bubble, head_row);
    }
}

/// A rounded bubble with a small tail, centred over the pet and ending one
/// row above `head_row` when there is room.
fn draw_bubble(canvas: &mut Canvas, bubble: Bubble, head_row: i32) {
    let mut text = [0u8; 5];
    let length = bubble.text(&mut text);
    let art = bubble.art();
    let content = if art.is_empty() { font::width(&text[..length]) } else { art[0].len() };
    // Short words still get a bubble wider than it is tall.
    let inner = content.max(7);
    let wide = (inner + 4).min(CANVAS_W);
    let left = (CANVAS_W - wide) / 2;
    let text_left = left + 2 + (inner - content) / 2;
    let top = (head_row - 2 - BUBBLE_ROWS as i32).clamp(0, (CANVAS_H - BUBBLE_ROWS - 1) as i32) as usize;

    for row in 0..BUBBLE_ROWS {
        for col in 0..wide {
            let on_row_edge = row == 0 || row == BUBBLE_ROWS - 1;
            let on_col_edge = col == 0 || col == wide - 1;
            if on_row_edge && on_col_edge {
                continue;
            }
            canvas.cells[top + row][left + col] = if on_row_edge || on_col_edge { DARK } else { WHITE };
        }
    }
    // The tail: a small bump in the bottom edge.
    for col in [CANVAS_W / 2 - 1, CANVAS_W / 2] {
        canvas.cells[top + BUBBLE_ROWS - 1][col] = WHITE;
        canvas.cells[top + BUBBLE_ROWS][col] = DARK;
    }

    if art.is_empty() {
        font::draw(&text[..length], |x, y| {
            if text_left + x < CANVAS_W {
                canvas.cells[top + 2 + y][text_left + x] = EYE;
            }
        });
    } else {
        stamp(&mut canvas.cells, art, text_left as i32, (top + 2) as i32, 0);
    }
}

/// Props are small things outside the pet's canvas (a ball, a gift box, a
/// cookie); the shell draws each in its own tiny window.
pub const PROP_SIZE: usize = 8;
pub const MAX_PROPS: usize = 4;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PropKind {
    Ball,
    Cookie,
    Gift,
    Flower,
    Butterfly,
    /// A shooting star.
    Star,
    Firework,
    /// A small bird that visits him.
    Bird,
    /// A cat that wanders in along the floor.
    Cat,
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

impl PropCanvas {
    pub const fn new() -> PropCanvas {
        PropCanvas { cells: [[0; PROP_SIZE]; PROP_SIZE] }
    }
}

impl Default for PropCanvas {
    fn default() -> PropCanvas {
        PropCanvas::new()
    }
}

/// How many frames a prop kind has; `compose_prop` wraps higher numbers.
pub fn prop_frames(kind: PropKind) -> u8 {
    match kind {
        PropKind::Ball => 4,
        PropKind::Cookie => 4,
        PropKind::Gift => 3,
        PropKind::Flower => 5,
        PropKind::Butterfly => 4,
        PropKind::Star => 2,
        PropKind::Firework => 16,
        PropKind::Bird => BIRD_POSES * 2 * BIRD_TINTS.len() as u8,
        PropKind::Cat => CAT_POSES * 2 * CAT_TINTS.len() as u8,
    }
}

/// A cat's frame is its pose (two steps, sitting, asleep, and two of going
/// out of sight past the edge of the screen), plus `CAT_POSES` when it
/// faces left, plus twice that for each colour.
pub const CAT_POSES: u8 = 6;
const CAT_TINTS: [u8; 3] = [GREY, TAN, DARK];

/// Does this frame of a prop face left? Such frames are drawn facing right
/// and turned round.
fn faces_left(prop: &Prop) -> bool {
    match prop.kind {
        PropKind::Bird => prop.frame / BIRD_POSES % 2 == 1,
        PropKind::Cat => prop.frame / CAT_POSES % 2 == 1,
        _ => false,
    }
}

/// A bird's frame is its pose (two wing beats, standing, pecking), plus
/// `BIRD_POSES` when it faces left, plus twice that for each colour.
pub const BIRD_POSES: u8 = 4;
const BIRD_TINTS: [u8; 3] = [BLUE, RED, YELLOW];

/// Stages of a firework; its frame is the stage plus four times the colour.
pub const FIREWORK_STAGES: u8 = 4;
const FIREWORK_TINTS: [u8; 4] = [RED, YELLOW, BLUE, VIOLET];

fn prop_art(kind: PropKind, frame: u8) -> (&'static [&'static str], u8) {
    match kind {
        PropKind::Ball => {
            let art: &[&str] = match frame {
                0 => &["..RRRR..", ".RWWRRR.", ".RWWRRR.", ".RRRRRR.", ".RRRRRR.", "..RRRR.."],
                1 => &["..RRRR..", ".RRRWWR.", ".RRRWWR.", ".RRRRRR.", ".RRRRRR.", "..RRRR.."],
                2 => &["..RRRR..", ".RRRRRR.", ".RRRRRR.", ".RRRWWR.", ".RRRWWR.", "..RRRR.."],
                _ => &["..RRRR..", ".RRRRRR.", ".RRRRRR.", ".RWWRRR.", ".RWWRRR.", "..RRRR.."],
            };
            (art, 0)
        }
        PropKind::Cookie => {
            let art: &[&str] = match frame {
                0 => &["..EEEE..", ".ETEEEE.", ".EEETEE.", "..EEEE.."],
                1 => &["..EEE...", ".ETEE...", ".EEETEE.", "..EEEE.."],
                2 => &["..E.....", ".ETE....", ".EEE....", "..EE...."],
                _ => &[".E..E...", "...E..E."],
            };
            (art, 0)
        }
        PropKind::Gift => {
            let art: &[&str] = match frame {
                0 => &["..Y..Y..", "...YY...", "VVVYYVVV", "VVVYYVVV", ".VVYYVV.", ".VVYYVV.", ".VVYYVV."],
                1 => &[".Y..Y...", "..YY....", "VVVYYVVV", "VVVYYVVV", ".VVYYVV.", ".VVYYVV.", ".VVYYVV."],
                _ => &["V......V", "VVKKKKVV", ".VVYYVV.", ".VVYYVV.", ".VVYYVV."],
            };
            (art, 0)
        }
        PropKind::Flower => {
            let art: &[&str] = match frame {
                0 => &["...NN...", "...N...."],
                1 => &["...P....", "...N....", "..NN....", "...N...."],
                2 => &["...P....", "..PYP...", "...P....", "...N....", "..NN....", "...N...."],
                3 => &["..PPP...", ".PPYPP..", "..PPP...", "...N....", "...NN...", "..NN....", "...N...."],
                _ => &["...NN...", "..N..N..", "..N..P..", "...N.P..", "...N...."],
            };
            (art, 0)
        }
        PropKind::Butterfly => {
            let art: &[&str] = if frame % 2 == 0 {
                &[".X...X..", ".XX.XX..", "..XKX...", ".XX.XX..", "........", "........"]
            } else {
                &["..X.X...", "..XKX...", "..X.X...", "........", "........"]
            };
            (art, if frame < 2 { VIOLET } else { BLUE })
        }
        PropKind::Star => {
            let art: &[&str] = if frame % 2 == 0 {
                &[".G......", "..W.....", "...W....", "....Y...", ".....YY.", ".....YY.", "........"]
            } else {
                &["..G.....", "...W....", "....W...", ".....YY.", ".....YY.", "........"]
            };
            (art, 0)
        }
        PropKind::Firework => {
            let art: &[&str] = match frame % FIREWORK_STAGES {
                0 => &["...W....", "...X....", "...X....", "........", "...G....", "........"],
                1 => &["...X....", "..XWX...", "...X....", "........", "........", "........"],
                2 => &["...X....", ".X...X..", "........", "X..W..X.", "........", ".X...X..", "...X....", "........"],
                _ => &["...X....", "X.....X.", "........", "........", "X.....X.", "........", "...X....", "...X...."],
            };
            (art, FIREWORK_TINTS[(frame / FIREWORK_STAGES) as usize % FIREWORK_TINTS.len()])
        }
        // Drawn facing right; `compose_prop` turns it round.
        PropKind::Bird => {
            let art: &[&str] = match frame % BIRD_POSES {
                0 => &["..X.....", "..XX.XX.", ".XXXXKXE", "XXXXWWX.", "...XW..."],
                1 => &[".....XX.", ".XXXXKXE", "XXXXWWX.", "..XXW...", "..X....."],
                2 => &["....XXX.", "....XKXE", ".X.XXXX.", "XXXXWWX.", ".XXXWW..", "...D.D.."],
                _ => &[".XX.....", "XXXXXX..", ".XXWWXX.", "..XWWKXE", "...D.D.."],
            };
            (art, BIRD_TINTS[(frame / (2 * BIRD_POSES)) as usize % BIRD_TINTS.len()])
        }
        PropKind::Cat => {
            let art: &[&str] = match frame % CAT_POSES {
                1 => &["X....X.X", "X....XXX", ".X...XKX", ".XXXXXXX", ".XXXXXX.", ".XX..X.X"],
                2 => &["....X.X.", "....XXX.", "....XKX.", "...XXXX.", "X.XXXXX.", ".XXXXXX."],
                3 => &["..XXXX..", ".XXXXXXX", "XXXXXXKX", ".XXXXXX."],
                _ => &["X....X.X", "X....XXX", ".X...XKX", ".XXXXXXX", ".XXXXXX.", ".X.X.XX."],
            };
            (art, CAT_TINTS[(frame / (2 * CAT_POSES)) as usize % CAT_TINTS.len()])
        }
    }
}

/// Draw a prop's current frame (clearing the canvas first). Drawings shorter
/// than the canvas rest on its bottom edge.
pub fn compose_prop(prop: &Prop, canvas: &mut PropCanvas) {
    canvas.cells = [[0; PROP_SIZE]; PROP_SIZE];
    let (art, tint) = prop_art(prop.kind, prop.frame % prop_frames(prop.kind));
    // A cat going out of sight is drawn part of the way past the edge.
    let past = match (prop.kind, prop.frame % CAT_POSES) {
        (PropKind::Cat, 4) => 3,
        (PropKind::Cat, 5) => 6,
        _ => 0,
    };
    stamp(&mut canvas.cells, art, past, (PROP_SIZE - art.len()) as i32, tint);
    if faces_left(prop) {
        for row in &mut canvas.cells {
            row.reverse();
        }
    }
}

#[cfg(test)]
pub(crate) fn letter(index: u8) -> char {
    b".OKBPYGRHWNTDVEI"[index as usize] as char
}

/// A canvas as text, to look at while working on the drawings.
#[cfg(test)]
pub(crate) fn canvas_text(canvas: &Canvas) -> String {
    let mut text = String::new();
    for row in &canvas.cells {
        text.extend(row.iter().map(|&cell| letter(cell)));
        text.push('\n');
    }
    text
}

#[cfg(test)]
pub(crate) fn view_text(view: &View) -> String {
    let mut canvas = Canvas::new();
    compose(view, &mut canvas);
    canvas_text(&canvas)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(text: &str, wanted: char) -> usize {
        text.chars().filter(|&ch| ch == wanted).count()
    }

    fn rows(view: &View) -> Vec<String> {
        view_text(view).lines().map(str::to_string).collect()
    }

    #[test]
    fn every_frame_has_eyes_unless_turned_away() {
        for pose in Pose::ALL {
            for facing in [-1, 0, 1] {
                let frame = frame_for(pose, facing, Mouth::None);
                let eyes = frame.iter().flatten().filter(|&&cell| cell == EYE).count();
                if matches!(pose, Pose::Back | Pose::SitBack) {
                    assert_eq!(eyes, 0, "{pose:?}");
                } else {
                    assert!(eyes >= 2, "{pose:?}");
                }
                let open = frame_for(pose, facing, Mouth::Open);
                assert!(open.iter().flatten().all(|&cell| cell <= EYE));
            }
        }
    }

    #[test]
    fn feet_touch_the_bottom_row_in_every_pose() {
        for pose in Pose::ALL {
            assert!(frame_for(pose, 0, Mouth::None)[HEIGHT - 1].contains(&BODY), "{pose:?}");
            assert!(head_top(pose) >= 1, "{pose:?}");
        }
    }

    #[test]
    fn canvas_keeps_the_pet_at_the_bottom_and_clips_what_sticks_out() {
        let plain = rows(&View::default());
        assert_eq!(plain.len(), CANVAS_H);
        assert!(plain.iter().all(|row| row.len() == CANVAS_W));
        assert!(plain[CANVAS_H - 1].contains('O'));
        assert!(plain[..PAD_TOP].iter().all(|row| row.chars().all(|ch| ch == '.')));

        let sunk = view_text(&View { dy: 5, ..View::default() });
        assert!(count(&sunk, 'O') < count(&plain.join(""), 'O'));
        let flipped = rows(&View { flip: true, ..View::default() });
        assert!(!flipped[CANVAS_H - 1].contains('O'));

        let mut with_note = View::default();
        with_note.particles[0] = Speck { glyph: Glyph::NoteB, x: 0, y: 0 };
        with_note.particles[1] = Speck { glyph: Glyph::Heart, x: 22, y: -2 };
        let drawn = rows(&with_note);
        assert!(drawn[0].contains('B') && drawn[0].contains('P'));
    }

    #[test]
    fn the_hat_sits_on_the_head_and_hangs_below_when_flipped() {
        let hat = rows(&View { hat: true, ..View::default() });
        let head = PAD_TOP + head_top(Pose::Stand);
        assert!(hat[head - 1].contains("WWWWWWWWWW"));
        assert!(hat[head - HAT_ROWS].contains('H'));
        assert!(hat[head].contains('O') && !hat[head].contains('W'));

        let sitting = rows(&View { hat: true, pose: Pose::Sit, ..View::default() });
        assert!(sitting[PAD_TOP + head_top(Pose::Sit) - 1].contains("WWWWWWWWWW"));

        let flipped = rows(&View { hat: true, flip: true, ..View::default() });
        let brim = flipped.iter().position(|row| row.contains("WWWWWWWWWW")).unwrap();
        let feet = flipped.iter().position(|row| row.contains('O')).unwrap();
        assert!(feet < brim);
    }

    #[test]
    fn headphones_show_with_and_without_the_hat() {
        let plain = view_text(&View { headphones: true, ..View::default() });
        // The band (8 across the top, 2 at each end) and two cup shells of 2.
        assert_eq!(count(&plain, 'I'), 16);
        assert_eq!(count(&plain, 'B'), 8);
        let band = plain.lines().position(|row| row.contains("IIIIIIII")).unwrap();
        let body = plain.lines().position(|row| row.contains('O')).unwrap();
        assert_eq!(body, band + 2);

        // Under the hat only the ends of the band show; the cups stay whole.
        let both = view_text(&View { headphones: true, hat: true, ..View::default() });
        assert_eq!(count(&both, 'B'), 8);
        assert!(count(&both, 'I') >= 4 && both.contains('H'));

        for pose in Pose::ALL {
            for (flip, tilt) in [(false, 0), (true, 0), (false, 1), (false, -1)] {
                let view = View { pose, flip, tilt, headphones: true, ..View::default() };
                assert!(count(&view_text(&view), 'B') >= 6, "{pose:?} {flip} {tilt}");
            }
        }
    }

    #[test]
    fn lying_on_a_side_keeps_every_pixel() {
        let upright = view_text(&View::default());
        for tilt in [-1, 1] {
            let side = view_text(&View { tilt, ..View::default() });
            assert_eq!(count(&side, 'O'), count(&upright, 'O'));
            assert_eq!(count(&side, 'K'), count(&upright, 'K'));
            let hat = view_text(&View { tilt, hat: true, ..View::default() });
            assert!(hat.contains('H'));
        }
        let left = rows(&View { tilt: 1, ..View::default() });
        let feet_column = PAD_X + 3;
        assert!(left.iter().any(|row| row.as_bytes()[feet_column] == b'O'));
        assert!(left.iter().all(|row| row[..feet_column].chars().all(|ch| ch == '.')));
    }

    #[test]
    fn bubbles_fit_the_canvas_and_show_their_words() {
        let all = [
            Bubble::Hi,
            Bubble::Zzz,
            Bubble::Ask,
            Bubble::Bang,
            Bubble::Heart,
            Bubble::Brr,
            Bubble::Yum,
            Bubble::Dots,
            Bubble::Hic,
            Bubble::Yay,
            Bubble::Om,
            Bubble::Battery,
            Bubble::Hour(7),
            Bubble::Hour(23),
        ];
        for bubble in all {
            for hat in [false, true] {
                for pose in [Pose::Stand, Pose::Sit, Pose::Lie] {
                    let text = view_text(&View { bubble, hat, pose, dy: -2, ..View::default() });
                    assert!(count(&text, 'W') > 20, "{bubble:?}");
                }
            }
        }
        let mut text = [0u8; 5];
        assert_eq!(Bubble::Hour(7).text(&mut text), 4);
        assert_eq!(&text[..4], b"7:00");
        assert_eq!(Bubble::Hour(23).text(&mut text), 5);
        assert_eq!(&text, b"23:00");
        let bare = view_text(&View::default());
        let hi = view_text(&View { bubble: Bubble::Hi, ..View::default() });
        assert_eq!(count(&hi, 'O'), count(&bare, 'O'));
    }

    #[test]
    fn items_and_mouths_are_drawn_over_the_pet() {
        let bare = view_text(&View::default());
        for (item, pose) in [
            (Item::Book, Pose::SitDown),
            (Item::Phone, Pose::LookDown),
            (Item::Laptop, Pose::SitTypeA),
            (Item::Guitar, Pose::Happy),
            (Item::Gum, Pose::Stand),
            (Item::Cloud, Pose::SitBack),
            (Item::Mug, Pose::Sit),
            (Item::Balloon, Pose::DanceR),
            (Item::Yoyo, Pose::DanceR),
            (Item::Rope, Pose::Happy),
            (Item::Barbell, Pose::Stretch),
            (Item::Hoop, Pose::DanceL),
            (Item::Umbrella, Pose::DanceR),
            (Item::Wand, Pose::DanceR),
            (Item::Camera, Pose::Held),
            (Item::Rod, Pose::Sit),
        ] {
            for item_frame in 0..4 {
                let with = View { item, item_frame, pose, ..View::default() };
                let without = View { pose, ..View::default() };
                assert_ne!(view_text(&with), view_text(&without), "{item:?}");
            }
        }
        // The board is under his feet, so he stands two rows up on it.
        let riding = View { item: Item::Board, pose: Pose::Held, dy: -2, ..View::default() };
        assert_eq!(count(&view_text(&riding), 'T'), 12);
        let open = view_text(&View { mouth: Mouth::Open, ..View::default() });
        assert_eq!(count(&open, 'K'), count(&bare, 'K') + 4);
    }

    #[test]
    fn every_prop_frame_draws_something() {
        let kinds = [
            PropKind::Ball,
            PropKind::Cookie,
            PropKind::Gift,
            PropKind::Flower,
            PropKind::Butterfly,
            PropKind::Star,
            PropKind::Firework,
            PropKind::Bird,
            PropKind::Cat,
        ];
        let mut canvas = PropCanvas::new();
        for kind in kinds {
            for frame in 0..=255 {
                compose_prop(&Prop { kind, frame, x: 0.0, y: 0.0 }, &mut canvas);
                assert!(canvas.cells.iter().flatten().any(|&cell| cell != 0), "{kind:?} {frame}");
            }
        }
    }

    #[test]
    fn every_colour_used_is_opaque_and_distinct() {
        for index in 1..=TAN {
            assert_eq!(rgba(index)[3], 0xFF);
            for other in index + 1..=TAN {
                assert_ne!(rgba(index), rgba(other));
            }
        }
    }

    /// Not a check: run with `cargo test sheet -- --ignored --nocapture` to
    /// look at the drawings.
    #[test]
    #[ignore]
    fn sheet() {
        for pose in Pose::ALL {
            println!("{pose:?}\n{}", view_text(&View { pose, ..View::default() }));
        }
        let extras = [
            View { hat: true, headphones: true, ..View::default() },
            View { headphones: true, mouth: Mouth::Open, pose: Pose::Cheer, ..View::default() },
            View { tilt: 1, hat: true, ..View::default() },
            View { tilt: -1, pose: Pose::WalkA, ..View::default() },
            View { flip: true, hat: true, ..View::default() },
            View { item: Item::Book, pose: Pose::SitDown, ..View::default() },
            View { item: Item::Phone, pose: Pose::LookDown, ..View::default() },
            View { item: Item::Laptop, pose: Pose::SitTypeA, ..View::default() },
            View { item: Item::Guitar, pose: Pose::Happy, ..View::default() },
            View { item: Item::Gum, item_frame: 2, ..View::default() },
            View { item: Item::Gum, item_frame: 3, ..View::default() },
            View { item: Item::Cloud, pose: Pose::SitBack, ..View::default() },
            View { item: Item::Cloud, pose: Pose::SitBack, hat: true, ..View::default() },
            View { bubble: Bubble::Hi, ..View::default() },
            View { bubble: Bubble::Hour(12), hat: true, ..View::default() },
            View { bubble: Bubble::Battery, pose: Pose::SadSit, ..View::default() },
            View { bubble: Bubble::Yum, mouth: Mouth::Small, pose: Pose::Happy, ..View::default() },
            View { bubble: Bubble::Heart, ..View::default() },
        ];
        for view in extras {
            println!("{}", view_text(&view));
        }
        let mut canvas = PropCanvas::new();
        for (kind, frames) in [
            (PropKind::Ball, 4),
            (PropKind::Cookie, 4),
            (PropKind::Gift, 3),
            (PropKind::Flower, 5),
            (PropKind::Butterfly, 4),
            (PropKind::Star, 2),
            (PropKind::Firework, 8),
            (PropKind::Bird, 8),
            (PropKind::Cat, 12),
        ] {
            for frame in 0..frames {
                compose_prop(&Prop { kind, frame, x: 0.0, y: 0.0 }, &mut canvas);
                println!("{kind:?} {frame}");
                for row in &canvas.cells {
                    println!("{}", row.iter().map(|&cell| letter(cell)).collect::<String>());
                }
            }
        }
    }
}
