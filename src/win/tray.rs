//! The icon beside the clock, and the menu it shares with a right-click on
//! the pet.

use std::mem::size_of;
use std::slice;

use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::{CreateBitmap, DeleteObject};
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CheckMenuRadioItem, CreateIconIndirect, CreatePopupMenu, DestroyIcon, DestroyMenu,
    GetCursorPos, GetForegroundWindow, GetSystemMetrics, PostMessageW, SetForegroundWindow, TrackPopupMenu,
    HICON, HMENU, ICONINFO, MENU_ITEM_FLAGS, MF_BYCOMMAND, MF_CHECKED, MF_GRAYED, MF_POPUP, MF_SEPARATOR,
    MF_STRING, SM_CXSMICON, TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON, WM_APP, WM_NULL,
};

use super::window::dib;
use crate::brain::Brain;
use crate::music::Mode;
use crate::shell::{icon_mask, mask_stride, menu_text, paint_icon, Size};
use crate::sprites::{self, Canvas, View};

/// The message the tray icon sends to the pet's window; `lparam` holds the
/// mouse message that happened on the icon.
pub const TRAY_MESSAGE: u32 = WM_APP + 1;

const MAX_ICON: usize = 64;

pub struct Tray {
    hwnd: HWND,
    icon: Option<HICON>,
}

impl Tray {
    pub fn new(hwnd: HWND, hat: bool) -> Tray {
        let tray = Tray { hwnd, icon: make_icon(hat) };
        tray.add();
        tray
    }

    fn data(&self) -> NOTIFYICONDATAW {
        let mut data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.hwnd,
            uID: 1,
            uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
            uCallbackMessage: TRAY_MESSAGE,
            hIcon: self.icon.unwrap_or_default(),
            ..Default::default()
        };
        for (slot, unit) in data.szTip.iter_mut().zip("clawdpet".encode_utf16()) {
            *slot = unit;
        }
        data
    }

    /// Put the icon beside the clock. Also called when the taskbar restarts,
    /// which forgets every icon.
    pub fn add(&self) {
        if self.icon.is_some() {
            unsafe {
                let _ = Shell_NotifyIconW(NIM_ADD, &self.data());
            }
        }
    }

    pub fn set_hat(&mut self, hat: bool) {
        let Some(icon) = make_icon(hat) else {
            return;
        };
        let old = self.icon.replace(icon);
        unsafe {
            match old {
                Some(old) => {
                    let _ = Shell_NotifyIconW(NIM_MODIFY, &self.data());
                    let _ = DestroyIcon(old);
                }
                None => self.add(),
            }
        }
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        if let Some(icon) = self.icon {
            unsafe {
                let _ = Shell_NotifyIconW(NIM_DELETE, &self.data());
                let _ = DestroyIcon(icon);
            }
        }
    }
}

/// The pet's own picture as an icon of the size the taskbar uses.
fn make_icon(hat: bool) -> Option<HICON> {
    let size = unsafe { GetSystemMetrics(SM_CXSMICON) }.clamp(16, MAX_ICON as i32);
    let side = size as usize;
    let mut canvas = Canvas::new();
    sprites::compose(&View { hat, ..View::default() }, &mut canvas);

    let (colour, bits) = dib(None, size, size)?;
    let mut mask = [0u8; MAX_ICON * MAX_ICON / 8];
    unsafe {
        let pixels = slice::from_raw_parts_mut(bits, side * side);
        paint_icon(&canvas, side, pixels);
        icon_mask(pixels, side, &mut mask[..mask_stride(side) * side]);

        let mask = CreateBitmap(size, size, 1, 1, Some(mask.as_ptr().cast()));
        let info = ICONINFO { fIcon: true.into(), xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: colour };
        // The icon keeps its own copy of both pictures.
        let icon = if mask.is_invalid() { None } else { CreateIconIndirect(&info).ok() };
        let _ = DeleteObject(colour.into());
        let _ = DeleteObject(mask.into());
        icon
    }
}

const DANCE_TO: [(&str, Mode); 3] = [
    ("Music only (not films or YouTube)", Mode::Music),
    ("Anything with a steady beat", Mode::Any),
    ("Never", Mode::Off),
];

const ID_ALWAYS: u32 = 1;
const ID_HAT: u32 = 2;
const ID_PARTY: u32 = 3;
const ID_AUTOSTART: u32 = 4;
const ID_REPORT: u32 = 5;
const ID_QUIT: u32 = 6;
const ID_MODE: u32 = 10;
const ID_SIZE: u32 = 20;
const ID_DO: u32 = 100;

/// What the user picked from the menu.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Command {
    Always,
    Hat,
    Mode(Mode),
    Party,
    /// An index into `Brain::menu_actions()`.
    Do(usize),
    Size(Size),
    Autostart,
    Report,
    Quit,
}

impl Command {
    fn from_id(id: u32) -> Option<Command> {
        let nth = |first: u32| (id - first) as usize;
        Some(match id {
            ID_ALWAYS => Command::Always,
            ID_HAT => Command::Hat,
            ID_PARTY => Command::Party,
            ID_AUTOSTART => Command::Autostart,
            ID_REPORT => Command::Report,
            ID_QUIT => Command::Quit,
            ID_MODE..ID_SIZE => Command::Mode(DANCE_TO.get(nth(ID_MODE))?.1),
            ID_SIZE..ID_DO => Command::Size(*Size::ALL.get(nth(ID_SIZE))?),
            ID_DO.. => Command::Do(nth(ID_DO)),
            _ => return None,
        })
    }
}

/// What the menu shows as ticked, and its first lines.
pub struct MenuState<'a> {
    /// What the music watcher thinks is playing, and why.
    pub status: &'a str,
    /// The app playing now, for "Always dance to"; empty when nothing plays.
    pub app: &'a str,
    pub always: bool,
    pub hat: bool,
    pub mode: Mode,
    pub party: bool,
    /// None when the size was set on the command line.
    pub size: Option<Size>,
    pub autostart: bool,
}

fn checked(on: bool) -> MENU_ITEM_FLAGS {
    if on {
        MF_CHECKED
    } else {
        MF_STRING
    }
}

unsafe fn add(menu: HMENU, flags: MENU_ITEM_FLAGS, id: usize, text: &str) -> bool {
    let text: Vec<u16> = text.encode_utf16().chain([0]).collect();
    unsafe { AppendMenuW(menu, MF_STRING | flags, id, PCWSTR(text.as_ptr())).is_ok() }
}

unsafe fn separator(menu: HMENU) {
    unsafe {
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
    }
}

unsafe fn submenu(menu: HMENU, text: &str) -> Option<HMENU> {
    unsafe {
        let sub = CreatePopupMenu().ok()?;
        if add(menu, MF_POPUP, sub.0 as usize, text) {
            Some(sub)
        } else {
            let _ = DestroyMenu(sub);
            None
        }
    }
}

/// Build the menu afresh; `track` shows it and throws it away.
pub fn build(state: &MenuState) -> Option<HMENU> {
    unsafe {
        let menu = CreatePopupMenu().ok()?;
        if !state.status.is_empty() {
            add(menu, MF_GRAYED, 0, &menu_text(state.status, 90));
        }
        // For a player the pet doesn't know: the user can say it plays music.
        if !state.app.is_empty() && state.mode == Mode::Music {
            let text = format!("Always dance to {}", menu_text(state.app, 40));
            add(menu, checked(state.always), ID_ALWAYS as usize, &text);
        }
        separator(menu);
        add(menu, checked(state.hat), ID_HAT as usize, "New Year hat");
        if let Some(sub) = submenu(menu, "Dance to") {
            let mut current = ID_MODE;
            for (id, (label, mode)) in (ID_MODE..).zip(DANCE_TO) {
                add(sub, MF_STRING, id as usize, label);
                if mode == state.mode {
                    current = id;
                }
            }
            let last = ID_MODE + DANCE_TO.len() as u32 - 1;
            let _ = CheckMenuRadioItem(sub, ID_MODE, last, current, MF_BYCOMMAND.0);
        }
        add(menu, checked(state.party), ID_PARTY as usize, "Party mode");
        if let Some(sub) = submenu(menu, "Do") {
            let mut actions = (ID_DO..).zip(Brain::menu_actions());
            for &(title, count) in Brain::menu_groups() {
                let group = submenu(sub, title).unwrap_or(sub);
                for (id, (label, _)) in actions.by_ref().take(count) {
                    add(group, MF_STRING, id as usize, label);
                }
            }
            for (id, (label, _)) in actions {
                add(sub, MF_STRING, id as usize, label);
            }
        }
        if let Some(sub) = submenu(menu, "Size") {
            for (id, size) in (ID_SIZE..).zip(Size::ALL) {
                add(sub, MF_STRING, id as usize, size.label());
                if state.size == Some(size) {
                    let last = ID_SIZE + Size::ALL.len() as u32 - 1;
                    let _ = CheckMenuRadioItem(sub, ID_SIZE, last, id, MF_BYCOMMAND.0);
                }
            }
        }
        add(menu, checked(state.autostart), ID_AUTOSTART as usize, "Start with Windows");
        add(menu, MF_STRING, ID_REPORT as usize, "Save music report");
        separator(menu);
        add(menu, MF_STRING, ID_QUIT as usize, "Quit");
        Some(menu)
    }
}

/// Show the menu at the mouse, wait for the user and destroy the menu.
/// Windows keeps the pet's messages flowing while this waits, so the caller
/// must not hold on to the pet's state.
pub fn track(hwnd: HWND, menu: HMENU) -> Option<Command> {
    unsafe {
        let mut at = POINT::default();
        let _ = GetCursorPos(&mut at);
        let before = GetForegroundWindow();
        // A menu whose window is not in front never closes on a click elsewhere.
        let _ = SetForegroundWindow(hwnd);
        let flags = TPM_RIGHTBUTTON | TPM_RETURNCMD | TPM_NONOTIFY;
        let chosen = TrackPopupMenu(menu, flags, at.x, at.y, None, hwnd, None);
        let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(menu);
        // Hand the keyboard back to the window the user was working in.
        if GetForegroundWindow() == hwnd && !before.is_invalid() && before != hwnd {
            let _ = SetForegroundWindow(before);
        }
        Command::from_id(chosen.0 as u32)
    }
}
