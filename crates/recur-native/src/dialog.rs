//! The system's own window for choosing a file or folder. It runs in a program of its own: on Windows
//! it brings many megabytes of the shell with it, and they leave again when that program ends.
use crate::Failure;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

/// Which kind of system dialog to show.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Open,
    OpenMany,
    Save,
    Folder,
}

/// What to ask for.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ask {
    /// Open one file, open several files, save a file, or choose a folder.
    pub mode: Mode,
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
        let err_io = if cfg!(target_os = "macos") { Stdio::piped() } else { Stdio::null() };
        match c.stdin(if cfg!(windows) { Stdio::piped() } else { Stdio::null() }).stdout(Stdio::piped()).stderr(err_io).spawn() {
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
    let kind = match ask.mode {
        Mode::Open => "open",
        Mode::OpenMany => "open-many",
        Mode::Save => "save",
        Mode::Folder => "folder",
    };
    c.arg(FLAG).arg(kind).arg(ask.owner.to_string()).arg(&ask.name).arg(ask.types.join("|"));
    vec![c]
}

#[cfg(target_os = "macos")]
fn programs(ask: &Ask) -> Vec<Command> {
    const SCRIPT: &str = r#"function run(argv) {
  var app = Application.currentApplication();
  app.includeStandardAdditions = true;
  var mode = argv[0];
  var name = argv[1] || "";
  var exts = argv.slice(2);
  if (mode === "save") {
    var opts = {};
    if (name.length > 0) opts.defaultName = name;
    return JSON.stringify([app.chooseFileName(opts).toString()]);
  }
  if (mode === "folder") {
    return JSON.stringify([app.chooseFolder().toString()]);
  }
  var opts = {};
  if (exts.length > 0) opts.ofType = exts;
  if (mode === "open-many") {
    opts.multipleSelectionsAllowed = true;
    var res = app.chooseFile(opts);
    return JSON.stringify(res.map(function(p) { return p.toString(); }));
  }
  return JSON.stringify([app.chooseFile(opts).toString()]);
}"#;
    let mut c = Command::new("osascript");
    let mode = match ask.mode {
        Mode::Open => "open",
        Mode::OpenMany => "open-many",
        Mode::Save => "save",
        Mode::Folder => "folder",
    };
    c.args(["-l", "JavaScript", "-e", SCRIPT, "--", mode, &ask.name]);
    if matches!(ask.mode, Mode::Open | Mode::OpenMany) && ask.types.iter().all(|t| t.matches('.').count() == 1) {
        for t in &ask.types {
            if let Some(ext) = t.strip_prefix('.') {
                c.arg(ext);
            }
        }
    }
    vec![c]
}

#[cfg(all(not(windows), not(target_os = "macos")))]
fn programs(ask: &Ask) -> Vec<Command> {
    let mut z = Command::new("zenity");
    z.arg("--file-selection");
    match ask.mode {
        Mode::Open => {
            for (n, p) in filters(&ask.types, " ") {
                z.arg(format!("--file-filter={n} | {p}"));
            }
        }
        Mode::OpenMany => {
            z.args(["--multiple", "--separator=\n"]);
            for (n, p) in filters(&ask.types, " ") {
                z.arg(format!("--file-filter={n} | {p}"));
            }
        }
        Mode::Save => {
            z.args(["--save", "--confirm-overwrite"]).arg(format!("--filename={}", ask.name));
            for (n, p) in filters(&ask.types, " ") {
                z.arg(format!("--file-filter={n} | {p}"));
            }
        }
        Mode::Folder => {
            z.arg("--directory");
        }
    }
    let mut k = Command::new("kdialog");
    let filter_str = || filters(&ask.types, " ").iter().map(|(n, p)| format!("{n} ({p})").replace(&format!(" ({p}) ({p})"), &format!(" ({p})"))).collect::<Vec<_>>().join("\n");
    match ask.mode {
        Mode::Open => {
            k.arg("--getopenfilename").arg("./").arg(filter_str());
        }
        Mode::OpenMany => {
            k.arg("--getopenfilename").arg("./").arg(filter_str()).args(["--multiple", "--separate-output"]);
        }
        Mode::Save => {
            k.arg("--getsavefilename").arg(format!("./{}", ask.name)).arg(filter_str());
        }
        Mode::Folder => {
            k.arg("--getexistingdirectory").arg("./");
        }
    }
    vec![z, k]
}

/// What the program wrote: chosen paths, or empty when nobody chose.
#[cfg(all(not(windows), not(target_os = "macos")))]
pub(crate) fn answer(out: Vec<u8>, _err: Vec<u8>, _ok: bool, mode: Mode) -> Result<Vec<PathBuf>, Failure> {
    use std::os::unix::ffi::OsStringExt;
    let mut out = out;
    if out.last() == Some(&b'\n') {
        out.pop();
    }
    if out.is_empty() {
        return Ok(Vec::new());
    }
    if mode == Mode::OpenMany {
        return Ok(out.split(|&b| b == b'\n').filter(|s| !s.is_empty()).map(|s| PathBuf::from(std::ffi::OsString::from_vec(s.to_vec()))).collect());
    }
    Ok(vec![PathBuf::from(std::ffi::OsString::from_vec(out))])
}

#[cfg(target_os = "macos")]
pub(crate) fn answer(out: Vec<u8>, err: Vec<u8>, ok: bool, _mode: Mode) -> Result<Vec<PathBuf>, Failure> {
    if !ok {
        let msg = String::from_utf8_lossy(&err);
        if msg.contains("-128") || msg.to_ascii_lowercase().contains("cancel") {
            return Ok(Vec::new());
        }
        return Err(Failure::known("no_dialog").detail(msg.trim().to_string()));
    }
    let text = String::from_utf8(out).map_err(|_| Failure::known("no_dialog").detail("bad utf-8"))?;
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }
    let paths: Vec<String> = crate::json::from_text(trimmed).map_err(|_| Failure::known("no_dialog").detail("bad dialog output"))?;
    Ok(paths.into_iter().filter(|s| !s.is_empty()).map(PathBuf::from).collect())
}

#[cfg(windows)]
pub(crate) fn answer(out: Vec<u8>, _err: Vec<u8>, ok: bool, _mode: Mode) -> Result<Vec<PathBuf>, Failure> {
    use std::os::windows::ffi::OsStringExt;
    let bad = |w: String| Err(Failure::known("no_dialog").detail(w));
    match out.split_first() {
        Some((b'P', p)) if ok => {
            let p: Vec<u16> = p.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect();
            Ok(vec![std::ffi::OsString::from_wide(&p).into()])
        }
        Some((b'M', mut rest)) if ok => {
            let mut paths = Vec::new();
            while rest.len() >= 4 {
                let n = u32::from_le_bytes([rest[0], rest[1], rest[2], rest[3]]) as usize;
                rest = &rest[4..];
                let bytes = n.checked_mul(2).unwrap_or(usize::MAX);
                if rest.len() < bytes {
                    return bad("short path list".into());
                }
                let p: Vec<u16> = rest[..bytes].chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect();
                rest = &rest[bytes..];
                paths.push(std::ffi::OsString::from_wide(&p).into());
            }
            Ok(paths)
        }
        Some((b'C', _)) if ok => Ok(Vec::new()),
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
        let mode = match kind.as_deref() {
            Some("save") => Mode::Save,
            Some("open-many") => Mode::OpenMany,
            Some("folder") => Mode::Folder,
            _ => Mode::Open,
        };
        let types: Vec<&str> = types.split('|').filter(|t| is_type(t)).collect();
        let owner = owner.and_then(|o| o.parse().ok()).unwrap_or(0);
        std::thread::spawn(|| {
            let _ = std::io::Read::read(&mut std::io::stdin(), &mut [0]);
            std::process::exit(1);
        });
        let mut out = Vec::new();
        match shell::choose(mode, owner, &name, &types) {
            Ok(paths) if paths.is_empty() => out.push(b'C'),
            Ok(paths) => {
                out.push(b'M');
                for p in paths {
                    out.extend((p.len() as u32).to_le_bytes());
                    p.iter().for_each(|u| out.extend(u.to_le_bytes()));
                }
            }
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
    use super::Mode;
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
    const FILE_OPEN_DIALOG: Guid = Guid(0xD57C7288, 0xD4AD, 0x4768, [0xBE, 0x02, 0x9D, 0x96, 0x95, 0x32, 0xD9, 0x60]);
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
    const GET_RESULTS: usize = 27;
    const ITEM_GET_DISPLAY_NAME: usize = 5;
    const ARRAY_GET_COUNT: usize = 7;
    const ARRAY_GET_ITEM_AT: usize = 8;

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

    unsafe fn item_path(item: Ptr) -> Result<Vec<u16>, u32> {
        let mut p: *mut u16 = null_mut();
        // SIGDN_FILESYSPATH
        check(call!(item, ITEM_GET_DISPLAY_NAME, 0x8005_8000 => u32, &mut p => *mut *mut u16))?;
        let n = (0..).take_while(|&i| *p.add(i) != 0).count();
        let path = std::slice::from_raw_parts(p, n).to_vec();
        CoTaskMemFree(p.cast());
        Ok(path)
    }

    pub fn choose(mode: Mode, owner: isize, name: &str, types: &[&str]) -> Result<Vec<Vec<u16>>, u32> {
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
            let (clsid, iid) = if mode == Mode::Save { (&SAVE, &FILE_DIALOG) } else { (&OPEN, &FILE_OPEN_DIALOG) };
            check(CoCreateInstance(clsid, null_mut(), 1, iid, &mut d))?;
            let d = Com(d);
            let mut o = 0u32;
            check(call!(d.0, GET_OPTIONS, &mut o => *mut u32))?;
            // Real files only, and do not change the current folder.
            o |= 0x40 | 0x8 | 0x800 | match mode {
                Mode::Save => 0x2,
                Mode::Open => 0x1000,
                Mode::OpenMany => 0x1000 | 0x200,
                Mode::Folder => 0x20,
            };
            check(call!(d.0, SET_OPTIONS, o => u32))?;
            if mode != Mode::Folder {
                check(call!(d.0, SET_FILE_TYPES, list.len() as u32 => u32, list.as_ptr() => *const Filter))?;
            }
            if mode == Mode::Save {
                let n = wide(name);
                check(call!(d.0, SET_FILE_NAME, n.as_ptr() => *const u16))?;
                let end = name.rsplit_once('.').map(|n| n.1).or(types.first().map(|t| &t[1..])).unwrap_or("txt");
                let end = wide(end);
                check(call!(d.0, SET_DEFAULT_EXTENSION, end.as_ptr() => *const u16))?;
            }
            match call!(d.0, SHOW, if IsWindow(owner) != 0 { owner } else { 0 } => isize) as u32 {
                CANCELLED => return Ok(Vec::new()),
                r => check(r as i32)?,
            }
            if mode == Mode::OpenMany {
                let mut arr: Ptr = null_mut();
                check(call!(d.0, GET_RESULTS, &mut arr => *mut Ptr))?;
                let arr = Com(arr);
                let mut count = 0u32;
                check(call!(arr.0, ARRAY_GET_COUNT, &mut count => *mut u32))?;
                let mut out = Vec::with_capacity(count as usize);
                for i in 0..count {
                    let mut item: Ptr = null_mut();
                    check(call!(arr.0, ARRAY_GET_ITEM_AT, i => u32, &mut item => *mut Ptr))?;
                    let item = Com(item);
                    out.push(item_path(item.0)?);
                }
                return Ok(out);
            }
            let mut item: Ptr = null_mut();
            check(call!(d.0, GET_RESULT, &mut item => *mut Ptr))?;
            let item = Com(item);
            Ok(vec![item_path(item.0)?])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(all(not(windows), not(target_os = "macos")))]
    #[test]
    fn parses_unix_dialog_outputs_for_single_many_and_folder() {
        assert_eq!(answer(b"".to_vec(), Vec::new(), false, Mode::Open).unwrap(), Vec::<PathBuf>::new());
        assert_eq!(
            answer(b"/tmp/one.txt\n".to_vec(), Vec::new(), true, Mode::Open).unwrap(),
            vec![PathBuf::from("/tmp/one.txt")]
        );
        assert_eq!(
            answer(b"/tmp/a.txt\n/tmp/b c.txt\n".to_vec(), Vec::new(), true, Mode::OpenMany).unwrap(),
            vec![PathBuf::from("/tmp/a.txt"), PathBuf::from("/tmp/b c.txt")]
        );
        assert_eq!(
            answer(b"/tmp/my folder\n".to_vec(), Vec::new(), true, Mode::Folder).unwrap(),
            vec![PathBuf::from("/tmp/my folder")]
        );
    }

    #[cfg(all(not(windows), not(target_os = "macos")))]
    #[test]
    fn builds_unix_dialog_commands_for_all_modes() {
        let many = programs(&Ask { mode: Mode::OpenMany, types: vec![".txt"], ..Default::default() });
        let z_args: Vec<String> = many[0].get_args().map(|a| a.to_string_lossy().into_owned()).collect();
        assert!(z_args.contains(&"--multiple".to_string()) && z_args.contains(&"--separator=\n".to_string()), "{z_args:?}");
        let k_args: Vec<String> = many[1].get_args().map(|a| a.to_string_lossy().into_owned()).collect();
        assert!(k_args.contains(&"--multiple".to_string()) && k_args.contains(&"--separate-output".to_string()), "{k_args:?}");

        let folder = programs(&Ask { mode: Mode::Folder, ..Default::default() });
        let fz: Vec<String> = folder[0].get_args().map(|a| a.to_string_lossy().into_owned()).collect();
        assert!(fz.contains(&"--directory".to_string()) && !fz.iter().any(|a| a.starts_with("--file-filter")), "{fz:?}");
        let fk: Vec<String> = folder[1].get_args().map(|a| a.to_string_lossy().into_owned()).collect();
        assert!(fk.contains(&"--getexistingdirectory".to_string()), "{fk:?}");
    }
}
