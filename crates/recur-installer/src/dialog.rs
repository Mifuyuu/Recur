//! Windows' own task dialogs. They bring the system's fonts, sizes, dark corners and screen reader
//! support along, so none of that has to be in the setup program.
use crate::win::wide;
use crate::words::Text;
use std::ffi::c_void;
use std::ptr::{null, null_mut};

#[repr(C, packed)]
struct Button(i32, *const u16);
#[repr(C, packed)]
struct Config {
    size: u32, parent: isize, module: isize, flags: u32, common: u32,
    title: *const u16, icon: isize, main: *const u16, content: *const u16,
    count: u32, buttons: *const Button, default: i32,
    radios: u32, radio: *const c_void, radio_default: i32,
    tick: *const u16, more: *const u16, more_open: *const u16, more_closed: *const u16,
    foot_icon: isize, foot: *const u16,
    callback: Option<extern "system" fn(isize, u32, usize, isize, isize) -> i32>, data: isize, width: u32,
}
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> isize;
    fn LoadLibraryW(name: *const u16) -> isize;
    fn GetProcAddress(module: isize, name: *const u8) -> *mut c_void;
}
#[link(name = "user32")]
extern "system" {
    fn LoadImageW(module: isize, name: usize, kind: u32, w: i32, h: i32, flags: u32) -> isize;
    fn GetSystemMetrics(what: i32) -> i32;
    fn SendMessageW(w: isize, m: u32, a: usize, b: isize) -> isize;
    fn MessageBoxW(w: isize, text: *const u16, title: *const u16, kind: u32) -> i32;
}

/// What a dialog shows. The last button is the one that Esc and the X stand for.
pub struct Ask<'a> {
    pub title: &'a str,
    pub text: &'a Text,
    pub buttons: &'a [String],
    pub tick: Option<&'a str>,
    /// Windows' warning sign in place of the app's picture, and Enter stands for the last button.
    pub warn: bool,
}

struct Wait<'a> {
    done: &'a mut dyn FnMut() -> bool,
    finished: bool,
    /// Whether the person may stop waiting.
    may_stop: bool,
}

extern "system" fn tick(w: isize, what: u32, _: usize, _: isize, data: isize) -> i32 {
    // SAFETY: `data` is the Wait that `show` keeps alive while the dialog is open.
    let wait = unsafe { &mut *(data as *mut Wait) };
    match what {
        // Created: start the moving bar. Then look again every time the timer says so.
        0 => unsafe {
            SendMessageW(w, 0x400 + 107, 1, 0);
        },
        4 if !wait.finished && (wait.done)() => {
            wait.finished = true;
            // Presses the only button there is.
            unsafe { SendMessageW(w, 0x400 + 102, 2, 0) };
        }
        // A button was pressed. 1 keeps the dialog open.
        2 if !wait.finished && !wait.may_stop => return 1,
        _ => {}
    }
    0
}

/// Returns which button was pressed, counted from 0, and whether the box is ticked.
pub fn show(a: &Ask) -> (usize, bool) {
    open(a, None).unwrap_or_else(|| {
        // Only if Windows has no task dialogs. Then there is nothing to choose.
        let text = wide(format!("{}\n\n{}", a.text.0, a.text.1));
        // SAFETY: both texts end in 0.
        unsafe { MessageBoxW(0, text.as_ptr(), wide(a.title).as_ptr(), 0x30) };
        (a.buttons.len() - 1, false)
    })
}

/// Shows that something is going on until `done` says so. False if the person gave up, which only
/// works with `may_stop`.
pub fn wait(title: &str, text: &Text, button: String, may_stop: bool, done: &mut dyn FnMut() -> bool) -> bool {
    let mut w = Wait { done, finished: false, may_stop };
    if open(&Ask { title, text, buttons: &[button], tick: None, warn: false }, Some(&mut w)).is_none() {
        while !(w.done)() {
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        return true;
    }
    w.finished
}

fn open(a: &Ask, wait: Option<&mut Wait>) -> Option<(usize, bool)> {
    let words: Vec<Vec<u16>> = a.buttons.iter().map(wide).collect();
    let last = words.len().wrapping_sub(1);
    // 2 is what Windows calls Cancel.
    let buttons: Vec<Button> = words.iter().enumerate().map(|(i, w)| Button(if i == last { 2 } else { 100 + i as i32 }, w.as_ptr())).collect();
    let waiting = wait.is_some();
    let (title, main, content, box_) = (wide(a.title), wide(&a.text.0), wide(&a.text.1), a.tick.map(wide));
    // SAFETY: every text lives until the dialog is closed, and the structure is laid out as in commctrl.h.
    unsafe {
        let me = GetModuleHandleW(null());
        let f = GetProcAddress(LoadLibraryW(wide("comctl32.dll").as_ptr()), b"TaskDialogIndirect\0".as_ptr());
        if f.is_null() {
            return None;
        }
        let f: extern "system" fn(*const Config, *mut i32, *mut i32, *mut i32) -> i32 = std::mem::transmute(f);
        let icon = if a.warn { 0 } else { LoadImageW(me, 1, 1, GetSystemMetrics(11), GetSystemMetrics(12), 0) };
        let c = Config {
            size: std::mem::size_of::<Config>() as u32,
            parent: 0,
            module: me,
            flags: 0x100_0000 | if icon != 0 { 2 } else { 0 } | if waiting { 0x400 | 0x800 } else { 0x8 },
            common: 0,
            title: title.as_ptr(),
            icon: if icon != 0 { icon } else { 0xffff },
            main: main.as_ptr(),
            content: if a.text.1.is_empty() { null() } else { content.as_ptr() },
            count: buttons.len() as u32,
            buttons: buttons.as_ptr(),
            default: if last == 0 || a.warn { 2 } else { 100 },
            radios: 0,
            radio: null(),
            radio_default: 0,
            tick: box_.as_ref().map_or(null(), |b| b.as_ptr()),
            more: null(),
            more_open: null(),
            more_closed: null(),
            foot_icon: 0,
            foot: null(),
            callback: if waiting { Some(tick) } else { None },
            data: wait.map_or(0, |w| w as *mut Wait as isize),
            width: 0,
        };
        let (mut pressed, mut ticked) = (0, 0);
        if f(&c, &mut pressed, null_mut(), &mut ticked) < 0 {
            return None;
        }
        Some((if pressed >= 100 { pressed as usize - 100 } else { last }, ticked != 0))
    }
}
