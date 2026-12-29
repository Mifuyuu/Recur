//! What only Windows knows: special folders, the registry, shortcuts and other programs. Called by
//! hand, as in `recur-native`, so that the setup program stays small.
use std::ffi::{c_void, OsString};
use std::io;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};

type Ptr = *mut c_void;
#[repr(C)]
pub struct Guid(u32, u16, u16, [u8; 8]);
pub const LOCAL_APP_DATA: Guid = Guid(0xF1B32785, 0x6FBA, 0x4FCF, [0x9D, 0x55, 0x7B, 0x8E, 0x7F, 0x15, 0x70, 0x91]);
/// The person's own part of the Start menu.
pub const PROGRAMS: Guid = Guid(0xA77F5D77, 0x2E2B, 0x44C3, [0xA6, 0xA2, 0xAB, 0xA6, 0x01, 0x05, 0x4A, 0x51]);
const SHELL_LINK: Guid = Guid(0x00021401, 0, 0, [0xC0, 0, 0, 0, 0, 0, 0, 0x46]);
const ISHELL_LINK: Guid = Guid(0x000214F9, 0, 0, [0xC0, 0, 0, 0, 0, 0, 0, 0x46]);
const IPERSIST_FILE: Guid = Guid(0x0000010B, 0, 0, [0xC0, 0, 0, 0, 0, 0, 0, 0x46]);

#[repr(C)]
struct Entry {
    size: u32, usage: u32, pid: u32, heap: usize, module: u32, threads: u32, parent: u32, base: i32, flags: u32, name: [u16; 260],
}

#[link(name = "shell32")]
extern "system" {
    fn SHGetKnownFolderPath(id: *const Guid, flags: u32, token: Ptr, path: *mut *mut u16) -> i32;
    fn SHChangeNotify(what: i32, flags: u32, a: *const c_void, b: *const c_void);
}
#[link(name = "ole32")]
extern "system" {
    fn CoInitializeEx(reserved: Ptr, how: u32) -> i32;
    fn CoCreateInstance(class: *const Guid, outer: Ptr, context: u32, id: *const Guid, out: *mut Ptr) -> i32;
    fn CoTaskMemFree(p: Ptr);
}
#[link(name = "advapi32")]
extern "system" {
    fn RegCreateKeyExW(key: isize, path: *const u16, _0: u32, class: *const u16, options: u32, access: u32, security: Ptr, out: *mut isize, what: *mut u32) -> i32;
    fn RegSetValueExW(key: isize, name: *const u16, _0: u32, kind: u32, data: *const u8, size: u32) -> i32;
    fn RegGetValueW(key: isize, path: *const u16, name: *const u16, flags: u32, kind: *mut u32, data: Ptr, size: *mut u32) -> i32;
    fn RegDeleteTreeW(key: isize, path: *const u16) -> i32;
    fn RegCloseKey(key: isize) -> i32;
}
#[link(name = "user32")]
extern "system" {
    fn EnumWindows(f: extern "system" fn(isize, isize) -> i32, data: isize) -> i32;
    fn GetWindowThreadProcessId(w: isize, pid: *mut u32) -> u32;
    fn IsWindowVisible(w: isize) -> i32;
    fn PostMessageW(w: isize, m: u32, a: usize, b: isize) -> i32;
}
#[link(name = "kernel32")]
extern "system" {
    fn CreateToolhelp32Snapshot(what: u32, pid: u32) -> isize;
    fn Process32FirstW(h: isize, e: *mut Entry) -> i32;
    fn Process32NextW(h: isize, e: *mut Entry) -> i32;
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> isize;
    fn QueryFullProcessImageNameW(h: isize, flags: u32, name: *mut u16, len: *mut u32) -> i32;
    fn CloseHandle(h: isize) -> i32;
    fn CreateMutexW(security: Ptr, own: i32, name: *const u16) -> isize;
    fn GetLastError() -> u32;
    fn GetLocalTime(t: *mut [u16; 8]);
    fn GetUserDefaultUILanguage() -> u16;
    fn GetModuleHandleW(name: *const u16) -> isize;
    fn GetProcAddress(module: isize, name: *const u8) -> Ptr;
}

pub fn wide(s: impl AsRef<std::ffi::OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain([0]).collect()
}

/// Setup programs lie in the Downloads folder, where anyone's DLL can lie too. From here on only
/// Windows' own folder is searched.
pub fn only_system_libraries() {
    // SAFETY: looks a function up and calls it as it is declared. It has been there since Windows 8.
    unsafe {
        let f = GetProcAddress(GetModuleHandleW(wide("kernel32.dll").as_ptr()), b"SetDefaultDllDirectories\0".as_ptr());
        if !f.is_null() {
            let f: extern "system" fn(u32) -> i32 = std::mem::transmute(f);
            f(0x800);
        }
    }
}

pub fn thai() -> bool {
    // SAFETY: takes nothing and only returns a number.
    unsafe { GetUserDefaultUILanguage() & 0x3ff == 0x1e }
}

pub fn folder(id: &Guid) -> io::Result<PathBuf> {
    let mut p: *mut u16 = null_mut();
    // SAFETY: the call fills `p` with text that ends in 0 and that we give back, also when it fails.
    unsafe {
        let r = SHGetKnownFolderPath(id, 0, null_mut(), &mut p);
        let path = (r == 0 && !p.is_null()).then(|| {
            let n = (0..).take_while(|&i| *p.add(i) != 0).count();
            PathBuf::from(OsString::from_wide(std::slice::from_raw_parts(p, n)))
        });
        CoTaskMemFree(p.cast());
        path.filter(|p| p.is_absolute()).ok_or_else(|| io::Error::other(format!("no such folder, 0x{r:08x}")))
    }
}

/// `20261225`, as the list of installed apps wants it.
pub fn today() -> String {
    let mut t = [0u16; 8];
    // SAFETY: fills a structure of eight 16-bit numbers.
    unsafe { GetLocalTime(&mut t) };
    format!("{:04}{:02}{:02}", t[0], t[1], t[3])
}

/// Whether this is the only setup or uninstall of this app. Holds until the program ends.
pub fn alone(id: &str) -> bool {
    // SAFETY: the name ends in 0. The handle is left open on purpose.
    unsafe { !(CreateMutexW(null_mut(), 1, wide(format!("Local\\recur-setup-{id}")).as_ptr()) != 0 && GetLastError() == 183) }
}

/// The app's entry in the list of installed apps.
pub struct Registry {
    path: Vec<u16>,
}

const ME: isize = 0x8000_0001u32 as i32 as isize;

fn win(r: i32) -> io::Result<()> {
    if r == 0 { Ok(()) } else { Err(io::Error::from_raw_os_error(r)) }
}

impl Registry {
    pub fn of(id: &str) -> Registry {
        Registry { path: wide(format!("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\{id}")) }
    }
    pub fn exists(&self) -> bool {
        self.open(0x20019, false).is_ok_and(|k| k != 0)
    }
    /// The key, closed again: this only finds out whether it is there. With `make`, creates it.
    fn open(&self, access: u32, make: bool) -> io::Result<isize> {
        #[link(name = "advapi32")]
        extern "system" {
            fn RegOpenKeyExW(key: isize, path: *const u16, options: u32, access: u32, out: *mut isize) -> i32;
        }
        let mut k = 0;
        // SAFETY: the path ends in 0 and `k` takes the handle.
        unsafe {
            if make {
                win(RegCreateKeyExW(ME, self.path.as_ptr(), 0, null(), 0, access, null_mut(), &mut k, null_mut()))?;
            } else {
                win(RegOpenKeyExW(ME, self.path.as_ptr(), 0, access, &mut k))?;
                RegCloseKey(k);
            }
        }
        Ok(k)
    }
    pub fn text(&self, name: &str) -> Option<String> {
        let (mut buf, name) = (vec![0u16; 2048], wide(name));
        let mut size = (buf.len() * 2) as u32;
        // SAFETY: the size is that of the buffer, in bytes. The call makes sure that the text ends.
        let r = unsafe { RegGetValueW(ME, self.path.as_ptr(), name.as_ptr(), 2, null_mut(), buf.as_mut_ptr().cast(), &mut size) };
        (r == 0).then(|| String::from_utf16_lossy(&buf[..(size as usize / 2).saturating_sub(1)]))
    }
    pub fn write(&self, texts: &[(&str, &str)], numbers: &[(&str, u32)]) -> io::Result<()> {
        let k = self.open(0x20006, true)?;
        // SAFETY: every buffer lives until the call returns, with its size in bytes.
        let r = unsafe {
            let r = numbers
                .iter()
                .try_for_each(|(n, v)| win(RegSetValueExW(k, wide(n).as_ptr(), 0, 4, v.to_le_bytes().as_ptr(), 4)))
                .and_then(|()| {
                    texts.iter().try_for_each(|(n, v)| {
                        let v = wide(v);
                        win(RegSetValueExW(k, wide(n).as_ptr(), 0, 1, v.as_ptr().cast(), (v.len() * 2) as u32))
                    })
                });
            RegCloseKey(k);
            r
        };
        r
    }
    pub fn delete(&self) -> io::Result<()> {
        // SAFETY: the path ends in 0 and names the app's own entry, never the whole list.
        match unsafe { RegDeleteTreeW(ME, self.path.as_ptr()) } {
            2 => Ok(()),
            r => win(r),
        }
    }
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
        unsafe { call!(self.0, 2) };
    }
}
fn com(r: i32) -> io::Result<()> {
    if r < 0 { Err(io::Error::from_raw_os_error(r)) } else { Ok(()) }
}

/// Writes a shortcut to `target`, whose picture is the first one in that program.
pub fn shortcut(link: &Path, target: &Path) -> io::Result<()> {
    const SET_WORKING_DIRECTORY: usize = 9;
    const SET_ICON_LOCATION: usize = 17;
    const SET_PATH: usize = 20;
    const SAVE: usize = 6;
    let (to, at, link) = (wide(target), wide(target.parent().unwrap_or(target)), wide(link));
    // SAFETY: the calls follow the declarations of shobjidl_core.h; every pointer lives until the call
    // has returned.
    unsafe {
        CoInitializeEx(null_mut(), 2 | 4);
        let mut p: Ptr = null_mut();
        com(CoCreateInstance(&SHELL_LINK, null_mut(), 1, &ISHELL_LINK, &mut p))?;
        let l = Com(p);
        com(call!(l.0, SET_PATH, to.as_ptr() => *const u16))?;
        com(call!(l.0, SET_WORKING_DIRECTORY, at.as_ptr() => *const u16))?;
        com(call!(l.0, SET_ICON_LOCATION, to.as_ptr() => *const u16, 0 => i32))?;
        let mut p: Ptr = null_mut();
        com(call!(l.0, 0, &IPERSIST_FILE => *const Guid, &mut p => *mut Ptr))?;
        let f = Com(p);
        com(call!(f.0, SAVE, link.as_ptr() => *const u16, 1 => i32))
    }
}

/// Lets the Start menu know at once that a shortcut came or went.
pub fn tell_shell(link: &Path, there: bool) {
    let p = wide(link);
    // SAFETY: a path that ends in 0, as the flag says.
    unsafe { SHChangeNotify(if there { 2 } else { 4 }, 5 | 0x1000, p.as_ptr().cast(), null()) };
}

/// Every running program that was started from this file.
pub fn running(exe: &Path) -> Vec<u32> {
    let want = exe.to_string_lossy().to_lowercase();
    let name = exe.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
    let mut found = Vec::new();
    // SAFETY: the structure has the size that it says it has, and the handles are closed.
    unsafe {
        let all = CreateToolhelp32Snapshot(2, 0);
        let mut e: Entry = std::mem::zeroed();
        e.size = std::mem::size_of::<Entry>() as u32;
        let mut more = Process32FirstW(all, &mut e) != 0;
        while more {
            let n = e.name.iter().position(|c| *c == 0).unwrap_or(260);
            if String::from_utf16_lossy(&e.name[..n]).to_lowercase() == name {
                let h = OpenProcess(0x1000, 0, e.pid);
                if h != 0 {
                    let mut buf = vec![0u16; 32768];
                    let mut len = buf.len() as u32;
                    if QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len) != 0 && String::from_utf16_lossy(&buf[..len as usize]).to_lowercase() == want {
                        found.push(e.pid);
                    }
                    CloseHandle(h);
                }
            }
            more = Process32NextW(all, &mut e) != 0;
        }
        CloseHandle(all);
    }
    found
}

/// The windows of these programs that can be seen.
pub fn windows(pids: &[u32]) -> Vec<isize> {
    extern "system" fn each(w: isize, data: isize) -> i32 {
        // SAFETY: `data` is the list below, which outlives EnumWindows.
        unsafe { (*(data as *mut Vec<isize>)).push(w) };
        1
    }
    let mut all: Vec<isize> = Vec::new();
    // SAFETY: plain calls; a window that went away meanwhile only makes them do nothing.
    unsafe {
        EnumWindows(each, &mut all as *mut _ as isize);
        all.retain(|&w| {
            let mut pid = 0;
            GetWindowThreadProcessId(w, &mut pid);
            pids.contains(&pid) && IsWindowVisible(w) != 0
        });
    }
    all
}

/// Does what the X of each window does, so the app can finish saving. Asks every window only once:
/// a second time would tell the app that losing unsaved work is fine.
pub fn ask_to_close(pids: &[u32], asked: &mut Vec<isize>) {
    for w in windows(pids) {
        if !asked.contains(&w) {
            asked.push(w);
            // SAFETY: as above.
            unsafe { PostMessageW(w, 0x10, 0, 0) };
        }
    }
}
