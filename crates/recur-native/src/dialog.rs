//! The system's own window for choosing a file. It runs in a program of its own: on Windows it brings
//! many megabytes of the shell with it, and they leave again when that program ends.
use crate::Failure;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

/// What to ask for.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ask {
    /// Where to save, and not what to open.
    pub save: bool,
    /// Suggested name when saving.
    pub name: String,
    /// Kinds to show first, like `.txt`. People can still choose any file.
    pub types: Vec<&'static str>,
    /// The window that waits, as the system numbers it. 0 if there is none.
    pub owner: isize,
}

/// `.txt`, `.tar.gz`
pub fn is_type(t: &str) -> bool {
    t.len() <= 32 && t.strip_prefix('.').is_some_and(|t| t.split('.').all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '+'))))
}

/// Whether the system speaks Thai, for the words that Recur itself shows.
pub fn thai() -> bool {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetUserDefaultUILanguage() -> u16;
        }
        // SAFETY: takes nothing and only returns a number.
        return unsafe { GetUserDefaultUILanguage() } & 0x3ff == 0x1e;
    }
    #[cfg(not(windows))]
    ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty())).is_some_and(|v| v.starts_with("th"))
}

/// Name and pattern of each filter.
#[cfg(not(target_os = "macos"))]
fn filters(types: &[&str], between: &str) -> Vec<(String, String)> {
    let mut f = Vec::new();
    if !types.is_empty() {
        let p = types.iter().map(|t| format!("*{t}")).collect::<Vec<_>>().join(between);
        f.push((format!("{} ({p})", if thai() { "ไฟล์ที่ใช้ได้" } else { "Supported files" }), p));
    }
    f.push((if thai() { "ไฟล์ทั้งหมด" } else { "All files" }.into(), if cfg!(windows) { "*.*" } else { "*" }.into()));
    f
}

/// Starts the program that asks. `answer` understands what it writes.
pub(crate) fn start(ask: &Ask) -> Result<Child, Failure> {
    let none = |why: String| Failure::known("no_dialog").detail(why);
    let mut last = none("no program for it".into());
    for mut c in programs(ask) {
        // Our own helper goes away when this end of the pipe does, whatever happens to us.
        match c.stdin(if cfg!(windows) { Stdio::piped() } else { Stdio::null() }).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() {
            Ok(c) => return Ok(c),
            Err(e) => last = none(Failure::from(e).detail),
        }
    }
    Err(last)
}

#[cfg(windows)]
fn programs(ask: &Ask) -> Vec<Command> {
    let Ok(me) = std::env::current_exe() else { return Vec::new() };
    let mut c = Command::new(me);
    c.arg(FLAG).arg(if ask.save { "save" } else { "open" }).arg(ask.owner.to_string()).arg(&ask.name).arg(ask.types.join("|"));
    vec![c]
}

/// Builds `(script, argv)` for macOS `osascript`, passing dynamic values via `argv` to avoid injection.
#[cfg(any(target_os = "macos", test))]
fn macos_osascript(ask: &Ask) -> (&'static str, Vec<String>) {
    if ask.save {
        let clean: String = ask.name.chars().filter(|c| !c.is_control()).collect();
        if clean.is_empty() {
            (
                "try\nreturn POSIX path of (choose file name)\non error number -128\nreturn \"\"\nend try",
                Vec::new(),
            )
        } else {
            (
                "on run argv\ntry\nreturn POSIX path of (choose file name default name (item 1 of argv))\non error number -128\nreturn \"\"\nend try\nend run",
                vec![clean],
            )
        }
    } else {
        // macOS `choose file of type` accepts bare extensions without leading dots (e.g. "txt", "png").
        let exts: Vec<String> = ask
            .types
            .iter()
            .filter_map(|t| t.strip_prefix('.'))
            .filter(|t| !t.is_empty() && !t.contains('.'))
            .map(String::from)
            .collect();
        if exts.is_empty() {
            (
                "try\nreturn POSIX path of (choose file)\non error number -128\nreturn \"\"\nend try",
                Vec::new(),
            )
        } else {
            (
                "on run argv\ntry\nreturn POSIX path of (choose file of type argv)\non error number -128\nreturn \"\"\nend try\nend run",
                exts,
            )
        }
    }
}

#[cfg(target_os = "macos")]
fn programs(ask: &Ask) -> Vec<Command> {
    let (script, args) = macos_osascript(ask);
    let mut c = Command::new("osascript");
    c.arg("-e").arg(script);
    if !args.is_empty() {
        c.arg("--").args(&args);
    }
    vec![c]
}

#[cfg(all(unix, not(target_os = "macos")))]
fn programs(ask: &Ask) -> Vec<Command> {
    let mut z = Command::new("zenity");
    z.arg("--file-selection");
    if ask.save {
        z.args(["--save", "--confirm-overwrite"]).arg(format!("--filename={}", ask.name));
    }
    for (n, p) in filters(&ask.types, " ") {
        z.arg(format!("--file-filter={n} | {p}"));
    }
    let mut k = Command::new("kdialog");
    k.arg(if ask.save { "--getsavefilename" } else { "--getopenfilename" }).arg(format!("./{}", ask.name));
    k.arg(filters(&ask.types, " ").iter().map(|(n, p)| format!("{n} ({p})").replace(&format!(" ({p}) ({p})"), &format!(" ({p})"))).collect::<Vec<_>>().join("\n"));
    vec![z, k]
}

/// What the program wrote: a path, or nothing when nobody chose.
#[cfg(not(windows))]
pub(crate) fn answer(out: Vec<u8>, _ok: bool) -> Result<Option<PathBuf>, Failure> {
    use std::os::unix::ffi::OsStringExt;
    let mut out = out;
    if out.last() == Some(&b'\n') {
        out.pop();
    }
    Ok((!out.is_empty()).then(|| PathBuf::from(std::ffi::OsString::from_vec(out))))
}
#[cfg(windows)]
pub(crate) fn answer(out: Vec<u8>, ok: bool) -> Result<Option<PathBuf>, Failure> {
    use std::os::windows::ffi::OsStringExt;
    let bad = |w: String| Err(Failure::known("no_dialog").detail(w));
    match out.split_first() {
        Some((b'P', p)) if ok => {
            let p: Vec<u16> = p.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect();
            Ok(Some(std::ffi::OsString::from_wide(&p).into()))
        }
        Some((b'C', _)) if ok => Ok(None),
        Some((b'E', e)) => bad(String::from_utf8_lossy(e).into_owned()),
        _ => bad("the helper stopped".into()),
    }
}

/// First argument of the program when it is only there to ask for a file.
#[cfg(windows)]
const FLAG: &str = "--recur-choose-file";

/// Does the asking, if this program was started for that. Then it does not return.
pub fn serve() {
    #[cfg(windows)]
    {
        let mut a = std::env::args().skip(1);
        if a.next().as_deref() != Some(FLAG) {
            return;
        }
        let (kind, owner, name, types) = (a.next(), a.next(), a.next().unwrap_or_default(), a.next().unwrap_or_default());
        let types: Vec<&str> = types.split('|').filter(|t| is_type(t)).collect();
        let owner = owner.and_then(|o| o.parse().ok()).unwrap_or(0);
        std::thread::spawn(|| {
            let _ = std::io::Read::read(&mut std::io::stdin(), &mut [0]);
            std::process::exit(1);
        });
        let mut out = Vec::new();
        match shell::choose(kind.as_deref() == Some("save"), owner, &name, &types) {
            Ok(Some(p)) => {
                out.push(b'P');
                p.iter().for_each(|u| out.extend(u.to_le_bytes()));
            }
            Ok(None) => out.push(b'C'),
            Err(e) => out.extend(format!("E0x{e:08x}").bytes()),
        }
        use std::io::Write;
        let _ = std::io::stdout().write_all(&out).and_then(|_| std::io::stdout().flush());
        std::process::exit(0);
    }
}

/// The window that waited can be used again, also when the program that asked went away badly.
pub(crate) fn wake_owner(_owner: isize) {
    #[cfg(windows)]
    if _owner != 0 {
        #[link(name = "user32")]
        extern "system" {
            fn IsWindowEnabled(w: isize) -> i32;
            fn EnableWindow(w: isize, on: i32) -> i32;
            fn SetForegroundWindow(w: isize) -> i32;
        }
        // SAFETY: a number that is no longer a window only makes these do nothing.
        unsafe {
            if IsWindowEnabled(_owner) == 0 {
                EnableWindow(_owner, 1);
                SetForegroundWindow(_owner);
            }
        }
    }
}

#[cfg(windows)]
mod shell {
    //! `IFileOpenDialog` and `IFileSaveDialog`, called by hand: one window is not worth a library.
    use std::ffi::c_void;
    use std::ptr::null_mut;

    type Ptr = *mut c_void;
    #[repr(C)]
    struct Guid(u32, u16, u16, [u8; 8]);
    #[repr(C)]
    struct Filter(*const u16, *const u16);
    const OPEN: Guid = Guid(0xDC1C5A9C, 0xE88A, 0x4DDE, [0xA5, 0xA1, 0x60, 0xF8, 0x2A, 0x20, 0xAE, 0xF7]);
    const SAVE: Guid = Guid(0xC0B4E2F3, 0xBA21, 0x4773, [0x8D, 0xBA, 0x33, 0x5E, 0xC9, 0x46, 0xEB, 0x8B]);
    const FILE_DIALOG: Guid = Guid(0x42F85136, 0xDB7E, 0x439C, [0x85, 0xF1, 0xE4, 0x07, 0x5D, 0x13, 0x5F, 0xC8]);
    #[link(name = "ole32")]
    extern "system" {
        fn CoInitializeEx(reserved: Ptr, how: u32) -> i32;
        fn CoCreateInstance(class: *const Guid, outer: Ptr, context: u32, id: *const Guid, out: *mut Ptr) -> i32;
        fn CoTaskMemFree(p: Ptr);
    }
    #[link(name = "user32")]
    extern "system" {
        fn IsWindow(w: isize) -> i32;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleW(name: *const u16) -> Ptr;
        fn GetProcAddress(module: Ptr, name: *const u8) -> Ptr;
    }

    /// Places in the tables of functions, counted from the start of each.
    const RELEASE: usize = 2;
    const SHOW: usize = 3;
    const SET_FILE_TYPES: usize = 4;
    const SET_OPTIONS: usize = 9;
    const GET_OPTIONS: usize = 10;
    const SET_FILE_NAME: usize = 15;
    const GET_RESULT: usize = 20;
    const SET_DEFAULT_EXTENSION: usize = 22;
    const ITEM_GET_DISPLAY_NAME: usize = 5;

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain([0]).collect()
    }
    fn check(r: i32) -> Result<(), u32> {
        if r < 0 { Err(r as u32) } else { Ok(()) }
    }
    /// Calls function number `$n` of a COM object.
    macro_rules! call {
        ($o:expr, $n:expr $(, $a:expr => $t:ty)*) => {{
            let f: extern "system" fn(Ptr $(, $t)*) -> i32 = std::mem::transmute(*(*($o as *mut *mut Ptr)).add($n));
            f($o $(, $a)*)
        }};
    }
    /// Gives the object back at the end.
    struct Com(Ptr);
    impl Drop for Com {
        fn drop(&mut self) {
            // SAFETY: made from a pointer that a successful call returned.
            unsafe { call!(self.0, RELEASE) };
        }
    }

    pub fn choose(save: bool, owner: isize, name: &str, types: &[&str]) -> Result<Option<Vec<u16>>, u32> {
        const CANCELLED: u32 = 0x8007_04C7;
        let words: Vec<(Vec<u16>, Vec<u16>)> = super::filters(types, ";").iter().map(|(a, b)| (wide(a), wide(b))).collect();
        let list: Vec<Filter> = words.iter().map(|(a, b)| Filter(a.as_ptr(), b.as_ptr())).collect();
        // SAFETY: the calls below follow the declarations of shobjidl_core.h; every pointer lives until
        // the call has returned.
        unsafe {
            // Sharp on screens with another scale. Older systems do not have it.
            let sharp = GetProcAddress(GetModuleHandleW(wide("user32.dll").as_ptr()), b"SetProcessDpiAwarenessContext\0".as_ptr());
            if !sharp.is_null() {
                let f: extern "system" fn(isize) -> i32 = std::mem::transmute(sharp);
                f(-4);
            }
            check(CoInitializeEx(null_mut(), 2 | 4))?;
            let mut d: Ptr = null_mut();
            check(CoCreateInstance(if save { &SAVE } else { &OPEN }, null_mut(), 1, &FILE_DIALOG, &mut d))?;
            let d = Com(d);
            let mut o = 0u32;
            check(call!(d.0, GET_OPTIONS, &mut o => *mut u32))?;
            // Real files only, and do not change the current folder. When saving, ask before replacing.
            o |= 0x40 | 0x8 | 0x800 | if save { 0x2 } else { 0x1000 };
            check(call!(d.0, SET_OPTIONS, o => u32))?;
            check(call!(d.0, SET_FILE_TYPES, list.len() as u32 => u32, list.as_ptr() => *const Filter))?;
            if save {
                let n = wide(name);
                check(call!(d.0, SET_FILE_NAME, n.as_ptr() => *const u16))?;
                let end = name.rsplit_once('.').map(|n| n.1).or(types.first().map(|t| &t[1..])).unwrap_or("txt");
                let end = wide(end);
                check(call!(d.0, SET_DEFAULT_EXTENSION, end.as_ptr() => *const u16))?;
            }
            match call!(d.0, SHOW, if IsWindow(owner) != 0 { owner } else { 0 } => isize) as u32 {
                CANCELLED => return Ok(None),
                r => check(r as i32)?,
            }
            let mut item: Ptr = null_mut();
            check(call!(d.0, GET_RESULT, &mut item => *mut Ptr))?;
            let item = Com(item);
            let mut p: *mut u16 = null_mut();
            // SIGDN_FILESYSPATH
            check(call!(item.0, ITEM_GET_DISPLAY_NAME, 0x8005_8000 => u32, &mut p => *mut *mut u16))?;
            let n = (0..).take_while(|&i| *p.add(i) != 0).count();
            let path = std::slice::from_raw_parts(p, n).to_vec();
            CoTaskMemFree(p.cast());
            Ok(Some(path))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{macos_osascript, Ask};

    #[test]
    fn builds_safe_macos_osascript_arguments() {
        let (s, a) = macos_osascript(&Ask { save: false, name: String::new(), types: Vec::new(), owner: 0 });
        assert!(s.contains("choose file"));
        assert!(a.is_empty());

        let (s, a) = macos_osascript(&Ask { save: false, name: String::new(), types: vec![".txt", ".md", ".tar.gz"], owner: 0 });
        assert!(s.contains("of type argv"));
        assert_eq!(a, vec!["txt", "md"]);

        let (s, a) = macos_osascript(&Ask { save: true, name: "note\"1\n.txt".into(), types: vec![".txt"], owner: 0 });
        assert!(s.contains("default name (item 1 of argv)"));
        assert_eq!(a, vec!["note\"1.txt"]);

        let (s, a) = macos_osascript(&Ask { save: true, name: String::new(), types: Vec::new(), owner: 0 });
        assert!(s.contains("choose file name"));
        assert!(a.is_empty());
    }
}

