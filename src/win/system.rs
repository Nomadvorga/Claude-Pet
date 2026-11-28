//! What the pet senses of the computer around it, and a few errands the menu
//! runs: start with Windows, open the music report.

use std::ffi::c_void;
use std::fs;
use std::mem::size_of;
use std::os::windows::ffi::OsStrExt;
use std::process::Command;

use windows::core::{w, BOOL, PCWSTR};
use windows::Win32::Foundation::{
    GetLastError, ERROR_ALREADY_EXISTS, ERROR_SUCCESS, FILETIME, HWND, LPARAM, POINT, RECT,
};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS};
use windows::Win32::Graphics::Gdi::{MonitorFromPoint, MONITOR_DEFAULTTOPRIMARY};
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::Registry::{
    RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ,
};
use windows::Win32::System::SystemInformation::{GetLocalTime, GetTickCount};
use windows::Win32::System::Threading::{CreateMutexW, GetCurrentProcessId, GetSystemTimes};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows::Win32::UI::Shell::{
    SHQueryUserNotificationState, QUNS_BUSY, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetCursorPos, GetSystemMetrics, GetWindowLongW, GetWindowRect, GetWindowTextLengthW,
    GetWindowThreadProcessId, IsIconic, IsWindowVisible, IsZoomed, SystemParametersInfoW, GWL_EXSTYLE,
    SM_CXSCREEN, SM_CYSCREEN, SPI_GETWORKAREA, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT,
};

use crate::brain::{Ledge, Senses};
use crate::shell::{cpu_load, window_ledges, CpuTimes, Pane, Rect, Typing, MAX_LEDGES};

/// True if another clawdpet already runs for this user.
pub fn already_running() -> bool {
    // The handle is never closed: holding it until the process ends is what
    // keeps the name taken.
    unsafe {
        match CreateMutexW(None, false, w!("clawdpet-one-instance")) {
            Ok(_) => GetLastError() == ERROR_ALREADY_EXISTS,
            Err(_) => false,
        }
    }
}

pub fn cursor() -> Option<POINT> {
    let mut point = POINT::default();
    unsafe { GetCursorPos(&mut point).ok().map(|_| point) }
}

/// The primary screen without the taskbar.
pub fn work_area() -> Rect {
    let mut rect = RECT::default();
    let found = unsafe {
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(&mut rect as *mut RECT as *mut c_void),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    if found.is_ok() && rect.right > rect.left && rect.bottom > rect.top {
        return Rect { left: rect.left, top: rect.top, right: rect.right, bottom: rect.bottom };
    }
    let (width, height) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
    Rect { left: 0, top: 0, right: width.max(640), bottom: height.max(480) }
}

/// Dots per inch of the primary screen: 96 at 100% zoom.
pub fn dpi() -> u32 {
    let (mut x, mut y) = (0u32, 0u32);
    unsafe {
        let monitor = MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY);
        match GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut x, &mut y) {
            Ok(()) if x > 0 => x,
            _ => 96,
        }
    }
}

/// A full-screen app, game or presentation is in front: no time for a pet.
pub fn screen_is_busy() -> bool {
    match unsafe { SHQueryUserNotificationState() } {
        Ok(state) => {
            state == QUNS_BUSY || state == QUNS_RUNNING_D3D_FULL_SCREEN || state == QUNS_PRESENTATION_MODE
        }
        Err(_) => false,
    }
}

const RUN_KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const RUN_NAME: PCWSTR = w!("clawdpet");

/// True if Windows starts the pet when the user signs in.
pub fn autostart() -> bool {
    unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_NAME, RRF_RT_REG_SZ, None, None, None) == ERROR_SUCCESS }
}

pub fn set_autostart(on: bool) {
    unsafe {
        if !on {
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_NAME);
            return;
        }
        let Ok(exe) = std::env::current_exe() else {
            return;
        };
        // Quoted, so a path with spaces stays one piece.
        let quote = u16::from(b'"');
        let mut command: Vec<u16> = vec![quote];
        command.extend(exe.as_os_str().encode_wide());
        command.extend([quote, 0]);
        let bytes = (command.len() * size_of::<u16>()) as u32;
        let _ = RegSetKeyValueW(
            HKEY_CURRENT_USER,
            RUN_KEY,
            RUN_NAME,
            REG_SZ.0,
            Some(command.as_ptr() as *const c_void),
            bytes,
        );
    }
}

/// Write the text to a file in the temp folder and show it in Notepad.
pub fn open_report(text: &str) {
    let path = std::env::temp_dir().join("clawdpet-music-report.txt");
    // The mark at the start tells Notepad the file is UTF-8, so track titles
    // in any alphabet read right.
    let mut bytes = Vec::with_capacity(text.len() + 3);
    bytes.extend_from_slice(b"\xEF\xBB\xBF");
    bytes.extend_from_slice(text.replace("\r\n", "\n").replace('\n', "\r\n").as_bytes());
    if fs::write(&path, bytes).is_ok() {
        let _ = Command::new("notepad.exe").arg(&path).spawn();
    }
}

fn ticks(time: FILETIME) -> u64 {
    u64::from(time.dwHighDateTime) << 32 | u64::from(time.dwLowDateTime)
}

fn cpu_times() -> Option<CpuTimes> {
    let (mut idle, mut kernel, mut user) = (FILETIME::default(), FILETIME::default(), FILETIME::default());
    unsafe { GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)).ok()? };
    Some(CpuTimes { idle: ticks(idle), kernel: ticks(kernel), user: ticks(user) })
}

/// The slow senses are read now and then and remembered in between.
pub struct System {
    typing: Typing,
    senses: Senses,
    cpu: Option<CpuTimes>,
    next_second: f64,
    next_battery: f64,
    process: u32,
}

impl System {
    pub fn new() -> System {
        System {
            typing: Typing::new(),
            senses: Senses::default(),
            cpu: None,
            next_second: 0.0,
            next_battery: 0.0,
            process: unsafe { GetCurrentProcessId() },
        }
    }

    /// `now` is seconds on a steady clock.
    pub fn senses(&mut self, now: f64) -> Senses {
        let at = cursor();
        self.senses.cursor = at.map(|point| (point.x as f32, point.y as f32));

        // Only when the last input happened, never what it was.
        let mut input = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        if unsafe { GetLastInputInfo(&mut input) }.as_bool() {
            let idle = unsafe { GetTickCount() }.wrapping_sub(input.dwTime);
            self.senses.idle_seconds = idle as f32 / 1000.0;
            let at = at.map_or((0, 0), |point| (point.x, point.y));
            self.senses.typing = self.typing.update(now, input.dwTime, at);
        } else {
            self.senses.idle_seconds = 0.0;
            self.senses.typing = false;
        }

        if now >= self.next_second {
            self.next_second = now + 1.0;
            let times = cpu_times();
            if let (Some(before), Some(after)) = (self.cpu, times) {
                if let Some(load) = cpu_load(before, after) {
                    self.senses.cpu_load = load;
                }
            }
            self.cpu = times;

            let time = unsafe { GetLocalTime() };
            self.senses.hour = time.wHour as u8;
            self.senses.minute = time.wMinute as u8;
            self.senses.month = time.wMonth as u8;
            self.senses.day = time.wDay as u8;
        }

        if now >= self.next_battery {
            self.next_battery = now + 30.0;
            let mut power = SYSTEM_POWER_STATUS::default();
            if unsafe { GetSystemPowerStatus(&mut power) }.is_ok() {
                // 255 in either field means Windows doesn't know.
                let critical = power.BatteryFlag != 255 && power.BatteryFlag & 4 != 0;
                self.senses.on_battery = power.ACLineStatus == 0;
                self.senses.battery_low = self.senses.on_battery && (power.BatteryLifePercent <= 20 || critical);
            }
        }
        self.senses
    }

    /// The window tops the pet could stand on right now. Returns how many
    /// were written to `out`.
    pub fn ledges(&self, area: Rect, min_width: i32, headroom: i32, out: &mut [Ledge; MAX_LEDGES]) -> usize {
        let mut panes = Panes { list: [Pane::default(); MAX_PANES], count: 0, process: self.process };
        // An error here only means the list was cut short, by us or by Windows.
        let _ = unsafe { EnumWindows(Some(add_pane), LPARAM(&mut panes as *mut Panes as isize)) };
        window_ledges(&panes.list[..panes.count], area, min_width, headroom, out)
    }
}

impl Default for System {
    fn default() -> System {
        System::new()
    }
}

/// Windows further back than this many are almost always fully covered.
const MAX_PANES: usize = 48;

struct Panes {
    list: [Pane; MAX_PANES],
    count: usize,
    process: u32,
}

/// Called by Windows for every top-level window, front to back.
unsafe extern "system" fn add_pane(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let panes = unsafe { &mut *(lparam.0 as *mut Panes) };
    if panes.count < MAX_PANES {
        if let Some(pane) = unsafe { ordinary_window(hwnd, panes.process) } {
            panes.list[panes.count] = pane;
            panes.count += 1;
        }
    }
    BOOL::from(panes.count < MAX_PANES)
}

/// A window the user sees as a window: shown, with a title, not ours.
unsafe fn ordinary_window(hwnd: HWND, own_process: u32) -> Option<Pane> {
    unsafe {
        if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
            return None;
        }
        // Tool windows, and the see-through overlays some programs stretch
        // over the whole screen.
        let not_ordinary = WS_EX_TOOLWINDOW.0 | WS_EX_TRANSPARENT.0 | WS_EX_NOACTIVATE.0;
        if GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & not_ordinary != 0 {
            return None;
        }
        if GetWindowTextLengthW(hwnd) == 0 {
            return None;
        }
        let mut process = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut process));
        if process == own_process {
            return None;
        }
        // Windows on other virtual desktops and suspended store apps count as
        // visible but are "cloaked": nothing of them is on the screen.
        let mut cloaked = 0u32;
        let asked = DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            &mut cloaked as *mut u32 as *mut c_void,
            size_of::<u32>() as u32,
        );
        if asked.is_ok() && cloaked != 0 {
            return None;
        }
        // The plain window rectangle includes an invisible border for
        // resizing; this one is what is drawn.
        let mut rect = RECT::default();
        let drawn = DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            &mut rect as *mut RECT as *mut c_void,
            size_of::<RECT>() as u32,
        );
        if drawn.is_err() && GetWindowRect(hwnd, &mut rect).is_err() {
            return None;
        }
        Some(Pane {
            rect: Rect { left: rect.left, top: rect.top, right: rect.right, bottom: rect.bottom },
            standable: !IsZoomed(hwnd).as_bool(),
        })
    }
}
