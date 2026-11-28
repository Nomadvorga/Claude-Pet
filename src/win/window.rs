//! The pet's windows, the mouse, and the loop that keeps it all going.

use std::cell::RefCell;
use std::ffi::c_void;
use std::mem::size_of;
use std::ptr::null_mut;
use std::slice;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, SelectObject, AC_SRC_ALPHA, AC_SRC_OVER,
    BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION, DIB_RGB_COLORS, HBITMAP, HDC, HGDIOBJ,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, GetWindowLongW, LoadCursorW,
    PostQuitMessage, RegisterClassExW, RegisterWindowMessageW, SetTimer, SetWindowPos, ShowWindow,
    UpdateLayeredWindow, GWL_EXSTYLE, HCURSOR, HMENU, HWND_TOPMOST, IDC_HAND, MSG, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOSIZE, SWP_NOZORDER, SW_HIDE, SW_SHOWNOACTIVATE, ULW_ALPHA, WINDOW_EX_STYLE, WM_CAPTURECHANGED,
    WM_DESTROY, WM_DISPLAYCHANGE, WM_DPICHANGED, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_RBUTTONUP,
    WM_SETTINGCHANGE, WM_TIMER, WNDCLASSEXW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_EX_TRANSPARENT, WS_POPUP,
};

use super::settings;
use super::system::{self, System};
use super::tray::{self, Command, MenuState, Tray, TRAY_MESSAGE};
use crate::brain::{Bounds, Brain, Ledge};
use crate::music::MusicWatcher;
use crate::shell::{self, Options, Rect, Settings, Size, MAX_LEDGES};
use crate::sprites::{
    self, Canvas, PropCanvas, PropKind, View, CANVAS_H, CANVAS_W, HEIGHT, MAX_PROPS, PAD_TOP, PAD_X, PROP_SIZE,
    WIDTH,
};

const PET_CLASS: PCWSTR = w!("clawdpet");
const PROP_CLASS: PCWSTR = w!("clawdpet-prop");

const TIMER: usize = 1;
// Windows fires timers on its own 15.6 ms clock and rounds a period up to
// whole steps of it: 15 gives 64 ticks a second where 16 would give 32, and
// 90 gives about 10 while staying under the 0.1 s the brain is fed at most.
const LIVELY_MS: u32 = 15;
const CALM_MS: u32 = 90;
const HIDDEN_MS: u32 = 500;
/// Seconds between looks at the windows and the screen around the pet.
const LOOK_EVERY: f64 = 0.5;
/// A press that moves less than this is a click, not a drag.
const CLICK_SLOP: i32 = 4;

// Not in the parts of the `windows` crate this program uses.
const WM_MOUSELEAVE: u32 = 0x02A3;
/// The bits of a mouse message's `wparam` that say a button is down.
const MK_BUTTONS: usize = 0x0001 | 0x0002 | 0x0010;

const NO_LEDGE: Ledge = Ledge { left: 0.0, right: 0.0, y: 0.0 };

/// A 32-bit picture Windows can show, and its pixels: rows from the top, each
/// pixel 0xAARRGGBB with the colour already multiplied by the alpha. The
/// pixels live as long as the bitmap.
pub(crate) fn dib(dc: Option<HDC>, width: i32, height: i32) -> Option<(HBITMAP, *mut u32)> {
    if width <= 0 || height <= 0 {
        return None;
    }
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            // Negative: the first row is the top one.
            biHeight: -height,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bits: *mut c_void = null_mut();
    let bitmap = unsafe { CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, None, 0) }.ok()?;
    if bits.is_null() {
        unsafe {
            let _ = DeleteObject(bitmap.into());
        }
        return None;
    }
    Some((bitmap, bits as *mut u32))
}

/// One see-through window and the picture it shows. Windows lets clicks fall
/// through the pixels that are fully transparent.
struct Layer {
    hwnd: HWND,
    dc: HDC,
    bitmap: HBITMAP,
    /// What the drawing context held before our bitmap; put back before the
    /// bitmap is deleted.
    spare: HGDIOBJ,
    bits: *mut u32,
    width: i32,
    height: i32,
    x: i32,
    y: i32,
    shown: bool,
}

impl Layer {
    fn new(class: PCWSTR, extra: WINDOW_EX_STYLE, instance: HINSTANCE) -> Option<Layer> {
        let style = WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | extra;
        unsafe {
            let hwnd = CreateWindowExW(
                style,
                class,
                w!("clawdpet"),
                WS_POPUP,
                0,
                0,
                1,
                1,
                None,
                None,
                Some(instance),
                None,
            )
            .ok()?;
            let dc = CreateCompatibleDC(None);
            if dc.is_invalid() {
                let _ = DestroyWindow(hwnd);
                return None;
            }
            Some(Layer {
                hwnd,
                dc,
                bitmap: HBITMAP::default(),
                spare: HGDIOBJ::default(),
                bits: null_mut(),
                width: 0,
                height: 0,
                x: 0,
                y: 0,
                shown: false,
            })
        }
    }

    /// Replace the picture with an empty one of this size.
    fn resize(&mut self, width: i32, height: i32) {
        self.free_picture();
        if let Some((bitmap, bits)) = dib(Some(self.dc), width, height) {
            self.spare = unsafe { SelectObject(self.dc, bitmap.into()) };
            self.bitmap = bitmap;
            self.bits = bits;
            self.width = width;
            self.height = height;
        }
    }

    fn free_picture(&mut self) {
        if !self.bits.is_null() {
            unsafe {
                SelectObject(self.dc, self.spare);
                let _ = DeleteObject(self.bitmap.into());
            }
            self.bits = null_mut();
            self.width = 0;
            self.height = 0;
        }
    }

    /// Empty if the picture could not be made.
    fn pixels(&mut self) -> &mut [u32] {
        if self.bits.is_null() {
            return &mut [];
        }
        unsafe { slice::from_raw_parts_mut(self.bits, self.width as usize * self.height as usize) }
    }

    /// Put the picture on the screen with its top-left corner at `x`, `y`.
    fn present(&mut self, x: i32, y: i32) {
        if self.bits.is_null() {
            return;
        }
        let position = POINT { x, y };
        let size = SIZE { cx: self.width, cy: self.height };
        let origin = POINT::default();
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        unsafe {
            let _ = UpdateLayeredWindow(
                self.hwnd,
                None,
                Some(&position),
                Some(&size),
                Some(self.dc),
                Some(&origin),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            );
        }
        self.x = x;
        self.y = y;
    }

    fn move_to(&mut self, x: i32, y: i32) {
        unsafe {
            let _ = SetWindowPos(self.hwnd, None, x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        }
        self.x = x;
        self.y = y;
    }

    fn show(&mut self, on: bool) {
        if on != self.shown {
            self.shown = on;
            unsafe {
                let _ = ShowWindow(self.hwnd, if on { SW_SHOWNOACTIVATE } else { SW_HIDE });
            }
        }
    }

    /// Something (a full-screen app closing, a shell restart) can take the
    /// always-on-top mark away; put it back.
    fn keep_on_top(&self) {
        unsafe {
            if GetWindowLongW(self.hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 == 0 {
                let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
                let _ = SetWindowPos(self.hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, flags);
            }
        }
    }
}

impl Drop for Layer {
    fn drop(&mut self) {
        self.free_picture();
        unsafe {
            let _ = DeleteDC(self.dc);
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

/// The window of one prop, and what it shows now.
struct PropWindow {
    layer: Layer,
    drawn: Option<(PropKind, u8)>,
}

/// A left button held down on the pet.
struct Press {
    at: POINT,
    /// From the corner of the pet's box to the mouse.
    dx: f32,
    dy: f32,
    dragging: bool,
}

/// What the window procedure does after the pet has seen a message.
enum Reply {
    /// Let Windows handle it as usual.
    Default,
    Done,
    /// Open the menu, which can only be done once the pet's state is let go.
    Menu,
}

struct App {
    hwnd: HWND,
    brain: Brain,
    watcher: MusicWatcher,
    system: System,
    tray: Tray,
    /// The message Windows sends when the taskbar has restarted.
    taskbar_created: u32,

    pet: Layer,
    canvas: Canvas,
    drawn: Option<View>,
    props: [Option<PropWindow>; MAX_PROPS],
    prop_canvas: PropCanvas,

    size: Size,
    /// From `--scale`; the Size menu clears it.
    forced_scale: Option<i32>,
    scale: i32,
    area: Rect,
    ledges: [Ledge; MAX_LEDGES],
    ledge_count: usize,

    clock: Instant,
    last_tick: f64,
    next_look: f64,
    timer_ms: u32,
    /// A full-screen app is in front and the pet stays out of its way.
    hidden: bool,
    party: bool,
    beats: Vec<f32>,

    press: Option<Press>,
    hover: Option<POINT>,
    watching_leave: bool,
    menu_open: bool,
    /// The app the open menu's "Always dance to" line is about.
    menu_app: String,
}

fn bounds(area: Rect) -> Bounds {
    Bounds { left: area.left as f32, right: area.right as f32, top: area.top as f32, floor: area.bottom as f32 }
}

fn seed() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |time| time.as_nanos() as u64)
}

impl App {
    fn new(options: Options) -> Option<App> {
        let instance: HINSTANCE = unsafe { GetModuleHandleW(None) }.ok()?.into();
        unsafe {
            let mut class = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(pet_proc),
                hInstance: instance,
                hCursor: LoadCursorW(None, IDC_HAND).unwrap_or_default(),
                lpszClassName: PET_CLASS,
                ..Default::default()
            };
            if RegisterClassExW(&class) == 0 {
                return None;
            }
            class.lpfnWndProc = Some(prop_proc);
            class.hCursor = HCURSOR::default();
            class.lpszClassName = PROP_CLASS;
            // If this fails the prop windows fail too, and props go unseen.
            RegisterClassExW(&class);
        }

        let saved = settings::load();
        let scale = options.scale.unwrap_or_else(|| shell::scale_for(saved.size, system::dpi()));
        let area = system::work_area();
        let pet = Layer::new(PET_CLASS, WINDOW_EX_STYLE(0), instance)?;
        let hwnd = pet.hwnd;

        let mut brain = Brain::new(bounds(area), scale as f32, seed());
        brain.set_hat(saved.hat);
        let mut watcher = MusicWatcher::system();
        watcher.set_mode(saved.mode);
        for app in &saved.always {
            watcher.set_always(app, true);
        }
        watcher.start();

        let mut app = App {
            hwnd,
            brain,
            watcher,
            system: System::new(),
            tray: Tray::new(hwnd, saved.hat),
            taskbar_created: unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) },
            pet,
            canvas: Canvas::new(),
            drawn: None,
            props: std::array::from_fn(|_| {
                let layer = Layer::new(PROP_CLASS, WS_EX_TRANSPARENT, instance)?;
                Some(PropWindow { layer, drawn: None })
            }),
            prop_canvas: PropCanvas { cells: [[0; PROP_SIZE]; PROP_SIZE] },
            size: saved.size,
            forced_scale: options.scale,
            scale,
            area,
            ledges: [NO_LEDGE; MAX_LEDGES],
            ledge_count: 0,
            clock: Instant::now(),
            last_tick: 0.0,
            next_look: 0.0,
            timer_ms: 0,
            hidden: false,
            party: options.party,
            beats: Vec::new(),
            press: None,
            hover: None,
            watching_leave: false,
            menu_open: false,
            menu_app: String::new(),
        };
        app.size_pictures();
        Some(app)
    }

    /// Make the pictures fit the current scale.
    fn size_pictures(&mut self) {
        let scale = self.scale;
        self.pet.resize(CANVAS_W as i32 * scale, CANVAS_H as i32 * scale);
        self.drawn = None;
        for prop in self.props.iter_mut().flatten() {
            prop.layer.resize(PROP_SIZE as i32 * scale, PROP_SIZE as i32 * scale);
            prop.drawn = None;
        }
    }

    fn wanted_scale(&self) -> i32 {
        self.forced_scale.unwrap_or_else(|| shell::scale_for(self.size, system::dpi()))
    }

    /// The brain measures everything in screen pixels, so a pet of another
    /// size is a new pet: it keeps its hat and starts over.
    fn rescale(&mut self, scale: i32) {
        self.drop_press();
        self.scale = scale;
        self.size_pictures();
        let hat = self.brain.hat();
        self.brain = Brain::new(bounds(self.area), scale as f32, seed());
        self.brain.set_hat(hat);
        // Which window tops are wide enough depends on the pet's size.
        self.ledge_count = 0;
        self.next_look = 0.0;
    }

    /// The screen changed: its size, its zoom, or where the taskbar is.
    fn screen_changed(&mut self) {
        let area = system::work_area();
        let scale = self.wanted_scale();
        if scale != self.scale {
            self.area = area;
            self.rescale(scale);
        } else if area != self.area {
            self.area = area;
            self.brain.set_bounds(bounds(area));
            self.next_look = 0.0;
        }
    }

    fn tick(&mut self) {
        let now = self.clock.elapsed().as_secs_f64();
        let dt = ((now - self.last_tick) as f32).clamp(0.0, 0.1);
        self.last_tick = now;
        if now >= self.next_look {
            self.next_look = now + LOOK_EVERY;
            self.look_around();
        }

        let senses = self.system.senses(now);
        self.beats.clear();
        let heard = self.watcher.poll(now, &mut self.beats);
        self.brain.set_music(self.party || heard.playing);
        if heard.playing {
            self.brain.set_energy(heard.energy);
            if heard.new_song {
                self.brain.new_song();
            }
        }
        for &strength in &self.beats {
            self.brain.beat(strength);
        }
        self.brain.tick(dt, &senses);

        self.show();
        self.retime();
    }

    /// The slow look at the world: is a full-screen app in front, and which
    /// window tops can be stood on.
    fn look_around(&mut self) {
        let busy = system::screen_is_busy();
        if busy != self.hidden {
            self.hidden = busy;
            if busy {
                self.drop_press();
                self.pet.show(false);
                for prop in self.props.iter_mut().flatten() {
                    prop.layer.show(false);
                }
            }
        }
        if self.hidden {
            return;
        }
        self.pet.keep_on_top();
        for prop in self.props.iter().flatten() {
            prop.layer.keep_on_top();
        }

        let mut fresh = [NO_LEDGE; MAX_LEDGES];
        let (width, height) = (WIDTH as i32 * self.scale, HEIGHT as i32 * self.scale);
        let count = self.system.ledges(self.area, width, height, &mut fresh);
        if fresh[..count] != self.ledges[..self.ledge_count] {
            self.ledges = fresh;
            self.ledge_count = count;
            self.brain.set_ledges(&self.ledges[..count]);
        }
    }

    /// Bring the windows in line with the brain, touching only what changed.
    fn show(&mut self) {
        if self.hidden {
            return;
        }
        let scale = self.scale;
        let (x, y) = self.brain.position();
        let x = x.round() as i32 - PAD_X as i32 * scale;
        let y = y.round() as i32 - PAD_TOP as i32 * scale;
        if self.drawn.as_ref() != Some(self.brain.view()) {
            sprites::compose(self.brain.view(), &mut self.canvas);
            shell::paint(&self.canvas.cells, scale as usize, self.pet.pixels());
            self.pet.present(x, y);
            self.drawn = Some(self.brain.view().clone());
        } else if (x, y) != (self.pet.x, self.pet.y) {
            self.pet.move_to(x, y);
        }
        self.pet.show(true);

        for (index, slot) in self.props.iter_mut().enumerate() {
            let Some(window) = slot else {
                continue;
            };
            let Some(prop) = self.brain.props().get(index).copied() else {
                window.layer.show(false);
                continue;
            };
            let (x, y) = (prop.x.round() as i32, prop.y.round() as i32);
            if window.drawn != Some((prop.kind, prop.frame)) {
                sprites::compose_prop(&prop, &mut self.prop_canvas);
                shell::paint(&self.prop_canvas.cells, scale as usize, window.layer.pixels());
                window.layer.present(x, y);
                window.drawn = Some((prop.kind, prop.frame));
            } else if (x, y) != (window.layer.x, window.layer.y) {
                window.layer.move_to(x, y);
            }
            window.layer.show(true);
        }
    }

    /// Tick fast only while there is something to see.
    fn retime(&mut self) {
        let wanted = if self.hidden {
            HIDDEN_MS
        } else if self.brain.lively() || self.press.is_some() {
            LIVELY_MS
        } else {
            CALM_MS
        };
        if wanted != self.timer_ms {
            self.timer_ms = wanted;
            // Setting a timer that exists only changes its period.
            unsafe {
                SetTimer(Some(self.hwnd), TIMER, wanted, None);
            }
        }
    }

    fn handle(&mut self, message: u32, wparam: WPARAM, lparam: LPARAM) -> Reply {
        match message {
            WM_TIMER if wparam.0 == TIMER => self.tick(),
            WM_LBUTTONDOWN => self.pressed(),
            WM_MOUSEMOVE => self.mouse_moved(wparam.0 & MK_BUTTONS != 0),
            WM_LBUTTONUP => self.lifted(),
            // Something else took the mouse away in the middle of a press.
            WM_CAPTURECHANGED => self.press_ended(),
            WM_MOUSELEAVE => {
                self.hover = None;
                self.watching_leave = false;
            }
            WM_RBUTTONUP => return Reply::Menu,
            WM_DISPLAYCHANGE | WM_SETTINGCHANGE | WM_DPICHANGED => {
                self.screen_changed();
                return Reply::Default;
            }
            TRAY_MESSAGE => match lparam.0 as u32 & 0xFFFF {
                WM_LBUTTONUP => {
                    self.brain.do_action("wave");
                    self.retime();
                }
                WM_RBUTTONUP => return Reply::Menu,
                _ => {}
            },
            _ if message == self.taskbar_created && message != 0 => {
                self.tray.add();
                return Reply::Default;
            }
            _ => return Reply::Default,
        }
        Reply::Done
    }

    fn pressed(&mut self) {
        let Some(at) = system::cursor() else {
            return;
        };
        let (x, y) = self.brain.position();
        self.press = Some(Press { at, dx: at.x as f32 - x, dy: at.y as f32 - y, dragging: false });
        self.hover = None;
        self.brain.grab();
        // Keeps the mouse ours while the button is down, even off the pet.
        unsafe {
            SetCapture(self.hwnd);
        }
        self.retime();
    }

    fn mouse_moved(&mut self, button_down: bool) {
        let Some(at) = system::cursor() else {
            return;
        };
        if let Some(press) = &mut self.press {
            if (at.x - press.at.x).abs() + (at.y - press.at.y).abs() > CLICK_SLOP {
                press.dragging = true;
            }
            if press.dragging {
                self.brain.drag_to(at.x as f32 - press.dx, at.y as f32 - press.dy);
            }
            return;
        }
        if button_down {
            self.hover = None;
            return;
        }
        if let Some(last) = self.hover {
            let distance = ((at.x - last.x) as f32).hypot((at.y - last.y) as f32);
            if distance > 0.0 {
                self.brain.stroke(distance);
                self.retime();
            }
        }
        self.hover = Some(at);
        if !self.watching_leave {
            let mut track = TRACKMOUSEEVENT {
                cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: self.hwnd,
                dwHoverTime: 0,
            };
            self.watching_leave = unsafe { TrackMouseEvent(&mut track) }.is_ok();
        }
    }

    fn lifted(&mut self) {
        let Some(press) = self.press.take() else {
            return;
        };
        unsafe {
            let _ = ReleaseCapture();
        }
        if press.dragging {
            self.brain.release();
        } else {
            self.brain.poke();
        }
        self.retime();
    }

    /// End a press ourselves: the pet is let go.
    fn drop_press(&mut self) {
        if self.press.is_some() {
            self.press_ended();
            unsafe {
                let _ = ReleaseCapture();
            }
        }
    }

    /// A press is over without its button-up.
    fn press_ended(&mut self) {
        if self.press.take().is_some() {
            self.brain.release();
            self.retime();
        }
    }

    fn build_menu(&mut self) -> Option<HMENU> {
        if self.menu_open {
            return None;
        }
        self.menu_app.clear();
        self.menu_app.push_str(self.watcher.app());
        let app = self.menu_app.to_lowercase();
        let menu = tray::build(&MenuState {
            status: &self.watcher.status(),
            app: &self.menu_app,
            always: self.watcher.always().contains(&app),
            hat: self.brain.hat(),
            mode: self.watcher.mode(),
            party: self.party,
            size: if self.forced_scale.is_some() { None } else { Some(self.size) },
            autostart: system::autostart(),
        })?;
        self.menu_open = true;
        Some(menu)
    }

    fn menu_closed(&mut self, command: Option<Command>) {
        self.menu_open = false;
        let Some(command) = command else {
            return;
        };
        match command {
            Command::Always => {
                let app = self.menu_app.to_lowercase();
                let on = !self.watcher.always().contains(&app);
                self.watcher.set_always(&app, on);
                self.save();
            }
            Command::Hat => {
                let on = !self.brain.hat();
                self.brain.set_hat(on);
                self.tray.set_hat(on);
                self.save();
            }
            Command::Mode(mode) => {
                self.watcher.set_mode(mode);
                self.save();
            }
            Command::Party => self.party = !self.party,
            Command::Do(index) => {
                if let Some((_, name)) = Brain::menu_actions().get(index) {
                    self.brain.do_action(name);
                }
            }
            Command::Size(size) => {
                self.size = size;
                self.forced_scale = None;
                self.save();
                let scale = self.wanted_scale();
                if scale != self.scale {
                    self.rescale(scale);
                }
            }
            Command::Autostart => system::set_autostart(!system::autostart()),
            Command::Report => system::open_report(&self.watcher.report()),
            Command::Quit => unsafe { PostQuitMessage(0) },
        }
        self.retime();
    }

    fn save(&self) {
        settings::save(&Settings {
            hat: self.brain.hat(),
            mode: self.watcher.mode(),
            always: self.watcher.always().to_vec(),
            size: self.size,
        });
    }
}

thread_local! {
    /// Everything the pet is, reached from the window procedure. Windows can
    /// call that procedure again while it is already running (many calls
    /// send messages of their own), so the state is only ever borrowed for
    /// the length of one message, and a message that arrives in the middle
    /// of another is left to Windows.
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

fn with_app<R>(run: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|cell| {
        let mut app = cell.try_borrow_mut().ok()?;
        app.as_mut().map(run)
    })
}

unsafe extern "system" fn pet_proc(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if message == WM_DESTROY {
        unsafe { PostQuitMessage(0) };
        return LRESULT(0);
    }
    match with_app(|app| app.handle(message, wparam, lparam)) {
        Some(Reply::Done) => LRESULT(0),
        Some(Reply::Menu) => {
            // The menu runs its own message loop, in which the pet goes on
            // ticking, so the state must not be borrowed while it is open.
            if let Some(Some(menu)) = with_app(App::build_menu) {
                let command = tray::track(hwnd, menu);
                with_app(|app| app.menu_closed(command));
            }
            LRESULT(0)
        }
        Some(Reply::Default) | None => unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
    }
}

/// Props never get the mouse and have nothing to say.
unsafe extern "system" fn prop_proc(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
}

/// Run the pet until the user quits.
pub fn run(options: Options) {
    unsafe {
        // Without this Windows would stretch the pet into a blur on screens
        // zoomed above 100%.
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    let Some(app) = App::new(options) else {
        return;
    };
    APP.with(|cell| cell.replace(Some(app)));
    // The first tick shows the pet and starts the timer.
    with_app(App::tick);

    unsafe {
        let mut message = MSG::default();
        // 0 is "quit", -1 an error; both end the loop.
        while GetMessageW(&mut message, None, 0, 0).0 > 0 {
            DispatchMessageW(&message);
        }
    }

    // Taken out before it is dropped: closing the windows sends messages.
    if let Some(mut app) = APP.with(|cell| cell.take()) {
        app.watcher.stop();
    }
}
