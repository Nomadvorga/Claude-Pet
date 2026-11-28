//! The parts of the Windows shell that are plain arithmetic and text. They
//! live outside `win` so that their tests run on any machine.

use crate::brain::Ledge;
use crate::music::Mode;
use crate::sprites::{self, Canvas, CANVAS_H, PAD_X, WIDTH};

// ---- Command line ---------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Options {
    /// Start dancing straight away.
    pub party: bool,
    /// Screen pixels per sprite pixel, instead of the Size from the menu.
    pub scale: Option<i32>,
}

pub const MAX_SCALE: i32 = 40;

/// Reads `--party`, `--scale N` and `--scale=N`; anything else is ignored.
pub fn parse_args<I: IntoIterator<Item = String>>(args: I) -> Options {
    let mut options = Options::default();
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        if arg == "--party" {
            options.party = true;
        } else if arg == "--scale" {
            if let Some(value) = args.next() {
                options.scale = parse_scale(&value);
            }
        } else if let Some(value) = arg.strip_prefix("--scale=") {
            options.scale = parse_scale(value);
        }
    }
    options
}

fn parse_scale(text: &str) -> Option<i32> {
    text.trim().parse::<i32>().ok().map(|scale| scale.clamp(1, MAX_SCALE))
}

// ---- Size -----------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Size {
    Small,
    #[default]
    Medium,
    Large,
}

impl Size {
    pub const ALL: [Size; 3] = [Size::Small, Size::Medium, Size::Large];

    pub fn label(self) -> &'static str {
        match self {
            Size::Small => "Small",
            Size::Medium => "Medium",
            Size::Large => "Large",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Size::Small => "small",
            Size::Medium => "medium",
            Size::Large => "large",
        }
    }

    pub fn parse(text: &str) -> Size {
        match text {
            "small" => Size::Small,
            "large" => Size::Large,
            _ => Size::Medium,
        }
    }

    /// Screen pixels per sprite pixel at 100% display zoom.
    fn base(self) -> i32 {
        match self {
            Size::Small => 4,
            Size::Medium => 6,
            Size::Large => 8,
        }
    }
}

/// Whole screen pixels per sprite pixel for a size on a screen of this DPI
/// (96 is 100% zoom).
pub fn scale_for(size: Size, dpi: u32) -> i32 {
    let dpi = dpi.clamp(48, 960) as i32;
    ((size.base() * dpi + 48) / 96).clamp(1, MAX_SCALE)
}

// ---- Settings file --------------------------------------------------------

#[derive(Clone, PartialEq, Debug)]
pub struct Settings {
    pub hat: bool,
    pub mode: Mode,
    /// Apps the user chose to always dance to.
    pub always: Vec<String>,
    pub size: Size,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings { hat: false, mode: Mode::Music, always: Vec::new(), size: Size::Medium }
    }
}

/// Reads the settings file. Unknown lines are skipped and missing ones keep
/// their defaults, so a damaged file never stops the pet.
pub fn parse_settings(text: &str) -> Settings {
    let mut settings = Settings::default();
    for line in text.lines() {
        let line = line.trim().trim_start_matches('\u{feff}');
        if line.is_empty() || line.starts_with([';', '#', '[']) {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "hat" => settings.hat = matches!(value, "on" | "true" | "yes" | "1"),
            "dance_to" => settings.mode = Mode::parse(value),
            "size" => settings.size = Size::parse(value),
            "always_dance_to" => {
                if !value.is_empty() && !settings.always.iter().any(|app| app == value) {
                    settings.always.push(value.to_string());
                }
            }
            _ => {}
        }
    }
    settings
}

/// The settings file for these settings: one `always_dance_to` line per app.
pub fn settings_text(settings: &Settings) -> String {
    let mut text = String::from("[clawdpet]\r\n");
    let mut line = |key: &str, value: &str| {
        text.push_str(key);
        text.push_str(" = ");
        text.push_str(value);
        text.push_str("\r\n");
    };
    line("hat", if settings.hat { "on" } else { "off" });
    line("dance_to", settings.mode.as_str());
    line("size", settings.size.as_str());
    for app in &settings.always {
        let app = app.trim();
        if !app.is_empty() && !app.contains(['\r', '\n']) {
            line("always_dance_to", app);
        }
    }
    text
}

// ---- Menu text ------------------------------------------------------------

/// Text from outside (a track title, an app name) made safe for a menu item:
/// cut to `limit` characters, with `&` doubled so Windows doesn't read it as
/// an underlined shortcut and tabs removed so it doesn't split into columns.
pub fn menu_text(text: &str, limit: usize) -> String {
    let mut out = String::new();
    let mut chars = text.chars();
    for ch in chars.by_ref().take(limit) {
        match ch {
            '&' => out.push_str("&&"),
            ch if ch.is_control() => out.push(' '),
            ch => out.push(ch),
        }
    }
    if chars.next().is_some() {
        out.push_str("...");
    }
    out
}

// ---- Pictures -------------------------------------------------------------

/// A colour as Windows wants it in a layered window: 0xAARRGGBB with the
/// colour already multiplied by the alpha.
pub fn pixel(rgba: [u8; 4]) -> u32 {
    let [r, g, b, a] = rgba.map(u32::from);
    let part = |value: u32| (value * a + 127) / 255;
    a << 24 | part(r) << 16 | part(g) << 8 | part(b)
}

/// Draw sprite cells into a picture `W * scale` wide and `H * scale` high,
/// rows from the top. Does nothing if `pixels` is too short.
pub fn paint<const W: usize, const H: usize>(cells: &[[u8; W]; H], scale: usize, pixels: &mut [u32]) {
    let stride = W * scale;
    if scale == 0 || pixels.len() < stride * H * scale {
        return;
    }
    for (row, line) in cells.iter().enumerate() {
        let start = row * scale * stride;
        for (col, &cell) in line.iter().enumerate() {
            let colour = if cell == 0 { 0 } else { pixel(sprites::rgba(cell)) };
            pixels[start + col * scale..start + (col + 1) * scale].fill(colour);
        }
        for copy in 1..scale {
            pixels.copy_within(start..start + stride, start + copy * stride);
        }
    }
}

/// The pet as a square icon of `size` by `size` pixels: the bottom square of
/// the canvas, as wide as the pet, so the hat fits in.
pub fn paint_icon(canvas: &Canvas, size: usize, pixels: &mut [u32]) {
    if size == 0 || pixels.len() < size * size {
        return;
    }
    let side = WIDTH.min(CANVAS_H);
    let top = CANVAS_H - side;
    for y in 0..size {
        for x in 0..size {
            let cell = canvas.cells[top + y * side / size][PAD_X + x * side / size];
            pixels[y * size + x] = if cell == 0 { 0 } else { pixel(sprites::rgba(cell)) };
        }
    }
}

/// Bytes in one row of an icon's one-bit mask (rows are padded to 16 bits).
pub fn mask_stride(size: usize) -> usize {
    size.div_ceil(16) * 2
}

/// The one-bit mask Windows wants beside an icon's picture: a set bit for
/// every see-through pixel, leftmost pixel in the highest bit.
pub fn icon_mask(pixels: &[u32], size: usize, mask: &mut [u8]) {
    let stride = mask_stride(size);
    if pixels.len() < size * size || mask.len() < stride * size {
        return;
    }
    mask[..stride * size].fill(0);
    for y in 0..size {
        for x in 0..size {
            if pixels[y * size + x] >> 24 == 0 {
                mask[y * stride + x / 8] |= 0x80 >> (x % 8);
            }
        }
    }
}

// ---- Senses ---------------------------------------------------------------

/// Processor time counters as Windows reports them. `kernel` includes `idle`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct CpuTimes {
    pub idle: u64,
    pub kernel: u64,
    pub user: u64,
}

/// How busy the processor was between two readings, 0..1. None when no time
/// has passed.
pub fn cpu_load(before: CpuTimes, after: CpuTimes) -> Option<f32> {
    let idle = after.idle.wrapping_sub(before.idle);
    let total = after.kernel.wrapping_sub(before.kernel) + after.user.wrapping_sub(before.user);
    if total == 0 {
        return None;
    }
    Some((1.0 - idle as f32 / total as f32).clamp(0.0, 1.0))
}

/// Guesses that the keyboard is in use without looking at it: input keeps
/// arriving while the mouse stays where it is. (A click or the wheel on a
/// still mouse looks the same; this is a hint, not a fact.)
pub struct Typing {
    input: Option<u32>,
    cursor: (i32, i32),
    until: f64,
}

impl Typing {
    pub const HOLD: f64 = 1.0;

    pub const fn new() -> Typing {
        Typing { input: None, cursor: (0, 0), until: 0.0 }
    }

    /// `input` is any number that changes when the user does something (the
    /// time of the last input); `cursor` is where the mouse is now.
    pub fn update(&mut self, now: f64, input: u32, cursor: (i32, i32)) -> bool {
        let moved = cursor != self.cursor;
        let fresh = self.input.is_some_and(|last| last != input);
        self.cursor = cursor;
        self.input = Some(input);
        if moved {
            self.until = 0.0;
        } else if fresh {
            self.until = now + Typing::HOLD;
        }
        now < self.until
    }
}

// ---- Ledges ---------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

/// A window on the screen, as far as standing on it goes.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Pane {
    pub rect: Rect,
    /// False for windows that only hide what is behind them (maximised ones).
    pub standable: bool,
}

pub const MAX_LEDGES: usize = 32;
/// The most pieces one window top is cut into; further pieces are dropped.
const MAX_PIECES: usize = 8;

/// The visible parts of the top edges of `panes` (listed front to back) that
/// the pet can stand on: not covered by a window in front, inside `area`, at
/// least `min_width` wide and with `headroom` pixels of `area` above them.
/// Returns how many were written to `out`.
pub fn window_ledges(
    panes: &[Pane],
    area: Rect,
    min_width: i32,
    headroom: i32,
    out: &mut [Ledge; MAX_LEDGES],
) -> usize {
    let min_width = min_width.max(1);
    let mut count = 0;
    for (index, pane) in panes.iter().enumerate() {
        let y = pane.rect.top;
        if !pane.standable || y - headroom < area.top || y >= area.bottom {
            continue;
        }
        let mut pieces = [(0, 0); MAX_PIECES];
        pieces[0] = (pane.rect.left.max(area.left), pane.rect.right.min(area.right));
        let mut len = usize::from(pieces[0].1 - pieces[0].0 >= min_width);
        for front in &panes[..index] {
            if len == 0 {
                break;
            }
            // A window in front with its top at the same height hides this
            // stretch too: its own edge is the one to stand on there.
            if front.rect.top <= y && y < front.rect.bottom {
                len = cut(&mut pieces, len, front.rect.left, front.rect.right, min_width);
            }
        }
        for &(left, right) in &pieces[..len] {
            if count == MAX_LEDGES {
                return count;
            }
            out[count] = Ledge { left: left as f32, right: right as f32, y: y as f32 };
            count += 1;
        }
    }
    count
}

/// Remove `left..right` from the first `len` pieces, dropping what is left
/// narrower than `min_width`. Returns the new number of pieces.
fn cut(pieces: &mut [(i32, i32); MAX_PIECES], len: usize, left: i32, right: i32, min_width: i32) -> usize {
    let old = *pieces;
    let mut kept = 0;
    let mut keep = |a: i32, b: i32| {
        if b - a >= min_width && kept < MAX_PIECES {
            pieces[kept] = (a, b);
            kept += 1;
        }
    };
    for &(a, b) in &old[..len] {
        if right <= a || left >= b {
            keep(a, b);
        } else {
            keep(a, left);
            keep(right, b);
        }
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sprites::{CANVAS_W, PAD_TOP};

    fn args(list: &[&str]) -> Options {
        parse_args(list.iter().map(|arg| arg.to_string()))
    }

    #[test]
    fn command_line() {
        assert_eq!(args(&[]), Options { party: false, scale: None });
        assert_eq!(args(&["--party"]), Options { party: true, scale: None });
        assert_eq!(args(&["--scale", "8", "--party"]), Options { party: true, scale: Some(8) });
        assert_eq!(args(&["--scale=3"]).scale, Some(3));
        assert_eq!(args(&["--scale", "0"]).scale, Some(1));
        assert_eq!(args(&["--scale", "999"]).scale, Some(MAX_SCALE));
        assert_eq!(args(&["--scale", "big"]).scale, None);
        assert_eq!(args(&["--scale"]).scale, None);
        assert_eq!(args(&["--what", "x"]), Options::default());
    }

    #[test]
    fn scale_follows_display_zoom() {
        assert_eq!(scale_for(Size::Medium, 96), 6);
        assert_eq!(scale_for(Size::Medium, 120), 8);
        assert_eq!(scale_for(Size::Medium, 144), 9);
        assert_eq!(scale_for(Size::Medium, 192), 12);
        assert_eq!(scale_for(Size::Small, 96), 4);
        assert_eq!(scale_for(Size::Large, 96), 8);
        assert_eq!(scale_for(Size::Small, 0), 2);
        assert!(scale_for(Size::Small, 96) < scale_for(Size::Medium, 96));
    }

    #[test]
    fn settings_survive_a_round_trip() {
        let settings = Settings {
            hat: true,
            mode: Mode::Any,
            always: vec!["foobar2000.exe".to_string(), "my player, v2 = best".to_string()],
            size: Size::Large,
        };
        assert_eq!(parse_settings(&settings_text(&settings)), settings);
        assert_eq!(parse_settings(&settings_text(&Settings::default())), Settings::default());
    }

    #[test]
    fn settings_from_an_empty_or_damaged_file_are_the_defaults() {
        assert_eq!(parse_settings(""), Settings::default());
        assert_eq!(parse_settings("\0\0garbage\n===\nhat\n[x\n"), Settings::default());
        assert_eq!(parse_settings("dance_to = polka\nsize = huge\nhat = maybe"), Settings::default());
    }

    #[test]
    fn settings_are_read_leniently() {
        let text = "\u{feff}; a comment\n[clawdpet]\n  hat=on  \r\nDANCE = x\ndance_to =off\nsize= small\n\
                    always_dance_to = a.exe\nalways_dance_to = a.exe\nalways_dance_to =\nalways_dance_to = b\n";
        let settings = parse_settings(text);
        assert!(settings.hat);
        assert_eq!(settings.mode, Mode::Off);
        assert_eq!(settings.size, Size::Small);
        assert_eq!(settings.always, ["a.exe", "b"]);
    }

    #[test]
    fn settings_text_skips_names_that_would_break_the_file() {
        let settings = Settings { always: vec!["a\nhat = on".to_string(), "  ".to_string()], ..Settings::default() };
        assert_eq!(parse_settings(&settings_text(&settings)), Settings::default());
    }

    #[test]
    fn menu_text_is_safe() {
        assert_eq!(menu_text("Simon & Garfunkel", 40), "Simon && Garfunkel");
        assert_eq!(menu_text("a\tb\nc", 40), "a b c");
        assert_eq!(menu_text("abcdef", 3), "abc...");
        assert_eq!(menu_text("abc", 3), "abc");
        assert_eq!(menu_text("Дивергент", 4), "Диве...");
        assert_eq!(menu_text("", 5), "");
    }

    #[test]
    fn pixels_are_premultiplied() {
        assert_eq!(pixel([0xD9, 0x77, 0x57, 0xFF]), 0xFFD9_7757);
        assert_eq!(pixel([255, 255, 255, 0]), 0);
        assert_eq!(pixel([255, 100, 0, 128]), 0x8080_3200);
    }

    #[test]
    fn paint_scales_every_cell() {
        let cells = [[1u8, 0], [0, 2]];
        let one = pixel(sprites::rgba(1));
        let two = pixel(sprites::rgba(2));
        let mut pixels = [7u32; 4 * 4];
        paint(&cells, 2, &mut pixels);
        #[rustfmt::skip]
        assert_eq!(pixels, [
            one, one, 0, 0,
            one, one, 0, 0,
            0, 0, two, two,
            0, 0, two, two,
        ]);
        assert_ne!(one, 0);
    }

    #[test]
    fn paint_leaves_a_short_buffer_alone() {
        let cells = [[1u8; 2]; 2];
        let mut pixels = [7u32; 15];
        paint(&cells, 2, &mut pixels);
        paint(&cells, 0, &mut pixels);
        assert_eq!(pixels, [7u32; 15]);
    }

    #[test]
    fn paint_fills_a_whole_canvas() {
        let mut canvas = Canvas::new();
        canvas.cells[CANVAS_H - 1][CANVAS_W - 1] = 1;
        let scale = 3;
        let mut pixels = vec![7u32; CANVAS_W * scale * CANVAS_H * scale];
        paint(&canvas.cells, scale, &mut pixels);
        assert_eq!(pixels.iter().filter(|&&p| p != 0).count(), scale * scale);
        assert_ne!(pixels[pixels.len() - 1], 0);
    }

    #[test]
    fn icon_shows_the_pet_and_the_space_above_it() {
        let mut canvas = Canvas::new();
        // The top-left and bottom-right corners of the square the icon shows.
        canvas.cells[CANVAS_H - WIDTH][PAD_X] = 1;
        canvas.cells[CANVAS_H - 1][PAD_X + WIDTH - 1] = 1;
        // Outside it.
        canvas.cells[CANVAS_H - 1][PAD_X - 1] = 1;
        if PAD_TOP + sprites::HEIGHT > WIDTH {
            canvas.cells[CANVAS_H - WIDTH - 1][PAD_X] = 1;
        }
        for size in [16usize, 20, 24, 32, 64] {
            let mut pixels = vec![7u32; size * size];
            paint_icon(&canvas, size, &mut pixels);
            let block = size.div_ceil(WIDTH);
            assert_ne!(pixels[0], 0);
            assert_ne!(pixels[size * size - 1], 0);
            let drawn = pixels.iter().filter(|&&p| p != 0).count();
            assert!(drawn >= 2 && drawn <= 2 * block * block, "size {size}: {drawn}");
        }
    }

    #[test]
    fn icon_mask_marks_the_empty_pixels() {
        let size = 20;
        let mut pixels = vec![0u32; size * size];
        pixels[0] = 0xFF00_0000;
        pixels[size + 9] = 0xFF12_3456;
        assert_eq!(mask_stride(16), 2);
        assert_eq!(mask_stride(size), 4);
        assert_eq!(mask_stride(33), 6);
        let mut mask = vec![0x55u8; mask_stride(size) * size];
        icon_mask(&pixels, size, &mut mask);
        assert_eq!(mask[..4], [0x7F, 0xFF, 0xF0, 0x00]);
        assert_eq!(mask[4..8], [0xFF, 0xBF, 0xF0, 0x00]);
        assert_eq!(mask[8..12], [0xFF, 0xFF, 0xF0, 0x00]);
    }

    #[test]
    fn processor_load() {
        let before = CpuTimes { idle: 100, kernel: 150, user: 50 };
        let quarter = CpuTimes { idle: 175, kernel: 230, user: 70 };
        assert_eq!(cpu_load(before, quarter), Some(0.25));
        assert_eq!(cpu_load(before, before), None);
        let all_idle = CpuTimes { idle: 200, kernel: 250, user: 50 };
        assert_eq!(cpu_load(before, all_idle), Some(0.0));
        let all_busy = CpuTimes { idle: 100, kernel: 200, user: 100 };
        assert_eq!(cpu_load(before, all_busy), Some(1.0));
        // Counters that make no sense still give a load in range.
        let odd = CpuTimes { idle: 900, kernel: 160, user: 50 };
        assert_eq!(cpu_load(before, odd), Some(0.0));
    }

    #[test]
    fn typing_is_input_without_mouse_movement() {
        let mut typing = Typing::new();
        // The first reading says nothing, whatever it holds.
        assert!(!typing.update(0.0, 500, (10, 10)));
        assert!(!typing.update(0.1, 500, (10, 10)));
        // New input, mouse still: typing, for about a second.
        assert!(typing.update(0.2, 600, (10, 10)));
        assert!(typing.update(1.1, 600, (10, 10)));
        assert!(!typing.update(1.3, 600, (10, 10)));
        // New input because the mouse moved: not typing.
        assert!(!typing.update(2.0, 700, (11, 10)));
        assert!(!typing.update(2.1, 800, (15, 12)));
        // Moving the mouse ends it at once.
        assert!(typing.update(3.0, 900, (15, 12)));
        assert!(!typing.update(3.1, 950, (20, 12)));
        assert!(!typing.update(3.2, 950, (20, 12)));
    }

    const AREA: Rect = Rect { left: 0, top: 0, right: 1000, bottom: 800 };

    fn pane(left: i32, top: i32, right: i32, bottom: i32) -> Pane {
        Pane { rect: Rect { left, top, right, bottom }, standable: true }
    }

    fn ledges(panes: &[Pane]) -> Vec<(i32, i32, i32)> {
        let mut out = [Ledge { left: 0.0, right: 0.0, y: 0.0 }; MAX_LEDGES];
        let count = window_ledges(panes, AREA, 100, 60, &mut out);
        out[..count].iter().map(|l| (l.left as i32, l.right as i32, l.y as i32)).collect()
    }

    #[test]
    fn a_lone_window_gives_its_whole_top() {
        assert_eq!(ledges(&[pane(200, 300, 700, 600)]), [(200, 700, 300)]);
        assert_eq!(ledges(&[]), []);
    }

    #[test]
    fn a_window_in_front_cuts_the_edge_behind_it() {
        // Covers the middle: two pieces.
        assert_eq!(
            ledges(&[pane(400, 200, 500, 500), pane(200, 300, 700, 600)]),
            [(400, 500, 200), (200, 400, 300), (500, 700, 300)]
        );
        // Covers the left end.
        assert_eq!(ledges(&[pane(100, 250, 400, 500), pane(200, 300, 700, 600)])[1..], [(400, 700, 300)]);
        // Covers all of it.
        assert_eq!(ledges(&[pane(100, 250, 800, 500), pane(200, 300, 700, 600)]), [(100, 800, 250)]);
        // The back window does not cut the front one.
        assert_eq!(ledges(&[pane(200, 300, 700, 600), pane(100, 250, 800, 500)])[0], (200, 700, 300));
    }

    #[test]
    fn a_window_in_front_that_misses_the_edge_changes_nothing() {
        // Above it, below it, beside it.
        for front in [pane(300, 100, 600, 300), pane(300, 301, 600, 700), pane(700, 200, 900, 500)] {
            assert_eq!(ledges(&[front, pane(200, 300, 700, 600)])[1..], [(200, 700, 300)]);
        }
    }

    #[test]
    fn tops_at_the_same_height_are_not_listed_twice() {
        assert_eq!(
            ledges(&[pane(0, 300, 500, 800), pane(300, 300, 1000, 800)]),
            [(0, 500, 300), (500, 1000, 300)]
        );
    }

    #[test]
    fn pieces_narrower_than_the_pet_are_dropped() {
        assert_eq!(ledges(&[pane(200, 300, 299, 600)]), []);
        assert_eq!(ledges(&[pane(200, 300, 300, 600)]), [(200, 300, 300)]);
        // 99 pixels stay on the left, 300 on the right.
        assert_eq!(ledges(&[pane(299, 100, 400, 500), pane(200, 300, 700, 600)])[1..], [(400, 700, 300)]);
    }

    #[test]
    fn ledges_stay_inside_the_work_area() {
        // Hangs over both sides.
        assert_eq!(ledges(&[pane(-300, 300, 1300, 600)]), [(0, 1000, 300)]);
        // On another screen.
        assert_eq!(ledges(&[pane(1100, 300, 1900, 600)]), []);
        // Too little of it on this screen.
        assert_eq!(ledges(&[pane(950, 300, 1900, 600)]), []);
        // No room to stand above it; below the floor.
        assert_eq!(ledges(&[pane(200, 59, 700, 600)]), []);
        assert_eq!(ledges(&[pane(200, 60, 700, 600)]), [(200, 700, 60)]);
        assert_eq!(ledges(&[pane(200, 800, 700, 900)]), []);
    }

    #[test]
    fn a_maximised_window_hides_but_is_not_stood_on() {
        let maximised = Pane { rect: AREA, standable: false };
        assert_eq!(ledges(&[maximised, pane(200, 300, 700, 600)]), []);
        assert_eq!(ledges(&[pane(200, 300, 700, 600), maximised]), [(200, 700, 300)]);
    }

    #[test]
    fn too_many_pieces_or_ledges_are_dropped_not_overrun() {
        // Twelve thin windows in front cut one edge into thirteen pieces.
        let mut panes: Vec<Pane> = (0..12).map(|i| pane(i * 80 + 70, 500, i * 80 + 80, 700)).collect();
        panes.push(pane(0, 600, 1000, 800));
        let mut out = [Ledge { left: 0.0, right: 0.0, y: 0.0 }; MAX_LEDGES];
        assert_eq!(window_ledges(&panes, AREA, 10, 60, &mut out), 12 + MAX_PIECES);
        // More windows than there is room for.
        let many: Vec<Pane> = (0..50).map(|i| pane(0, 100 + i * 10, 500, 790)).collect();
        assert_eq!(window_ledges(&many, AREA, 100, 60, &mut out), 1);
        let stairs: Vec<Pane> = (0..50).map(|i| pane(i * 5, 600 - i * 10, 900, 790)).collect();
        assert_eq!(window_ledges(&stairs, AREA, 100, 60, &mut out), MAX_LEDGES);
    }
}
