//! Unpacks pictures from strangers in a program of its own. A file made to break the one who opens it
//! then breaks a helper with nothing in its hands: no window, no data of the app, a limit on memory and
//! time, and an end right after. The helper is the app's own program, started a second time.
//!
//! It gets the file as its input and gives back plain pixels, whose number was settled before.
use std::fs::File;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Condvar, Mutex};
use std::time::Duration;

const FLAG: &str = "--recur-unpack-picture";
/// Memory for one picture while it is being unpacked, on top of what the program itself needs.
pub const MEMORY: usize = 64 << 20;
const OWN_MEMORY: usize = 24 << 20;
/// Seconds.
const LONGEST: u64 = 10;

/// What to do with the file, as numbers: how it is stored, how it is turned, and the size to make.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Work {
    pub from: (u32, u32),
    pub turn: u8,
    pub to: (u32, u32),
}

/// The program to start instead of this one, for tests.
pub static HELPER: Mutex<Option<PathBuf>> = Mutex::new(None);

/// Has a file unpacked. Gives the pixels, and whether none of them lets anything through.
pub fn unpack(file: File, w: Work) -> Option<(Box<[u32]>, bool)> {
    let me = HELPER.lock().unwrap_or_else(|e| e.into_inner()).clone().or_else(|| {
        // Also there when the program was replaced by a newer one meanwhile.
        if cfg!(target_os = "linux") { Some("/proc/self/exe".into()) } else { std::env::current_exe().ok() }
    })?;
    let numbers = [w.from.0, w.from.1, w.turn as u32, w.to.0, w.to.1].map(|n| n.to_string());
    let mut child = Command::new(me).arg(FLAG).args(numbers).env_clear().envs(kept()).stdin(Stdio::from(file)).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let mut out = child.stdout.take()?;
    let mut px = vec![0u32; w.to.0 as usize * w.to.1 as usize].into_boxed_slice();
    let mut head = [0u8; 1];
    let (done, news) = (Mutex::new(false), Condvar::new());
    let ok = std::thread::scope(|s| {
        // The helper stops itself when its time is up. This is for one that cannot, or a disk that hangs.
        let watch = std::thread::Builder::new().name("watch".into()).stack_size(64 * 1024).spawn_scoped(s, || {
            let g = done.lock().unwrap_or_else(|e| e.into_inner());
            let (g, _) = news.wait_timeout_while(g, Duration::from_secs(LONGEST + 2), |d| !*d).unwrap_or_else(|e| e.into_inner());
            if !*g {
                let _ = child.kill();
            }
        });
        // SAFETY: any bytes are pixels, and the length is that of the same memory.
        let bytes = unsafe { std::slice::from_raw_parts_mut(px.as_mut_ptr() as *mut u8, px.len() * 4) };
        let ok = watch.is_ok() && out.read_exact(&mut head).and_then(|_| out.read_exact(bytes)).is_ok();
        *done.lock().unwrap_or_else(|e| e.into_inner()) = true;
        news.notify_all();
        ok
    });
    drop(out);
    let _ = child.kill();
    let _ = child.wait();
    (ok && head[0] < 2).then(|| (px, head[0] == 1))
}

/// Windows cannot start programs without some of these. Everything else in there is private.
fn kept() -> Vec<(String, std::ffi::OsString)> {
    ["SystemRoot", "SystemDrive", "windir", "PATH", "LD_LIBRARY_PATH"].iter().filter_map(|k| Some((k.to_string(), std::env::var_os(k)?))).collect()
}

/// Does the work, if this program was started for that. Then it does not return.
pub fn serve(unpack: fn(File, Work) -> Option<(Box<[u32]>, bool)>) {
    let mut a = std::env::args().skip(1);
    if a.next().as_deref() != Some(FLAG) {
        return;
    }
    let mut n = || a.next().and_then(|n| n.parse::<u32>().ok()).unwrap_or_else(|| std::process::exit(2));
    let w = Work { from: (n(), n()), turn: n() as u8, to: (n(), n()) };
    // Before the first byte of the file is read.
    give_up_rights();
    let Some((px, opaque)) = unpack(input(), w).filter(|p| p.0.len() == w.to.0 as usize * w.to.1 as usize) else { std::process::exit(3) };
    // SAFETY: the bytes of the same memory.
    let bytes = unsafe { std::slice::from_raw_parts(px.as_ptr() as *const u8, px.len() * 4) };
    let mut out = std::io::stdout().lock();
    let ok = out.write_all(&[opaque as u8]).and_then(|_| out.write_all(bytes)).and_then(|_| out.flush()).is_ok();
    std::process::exit(!ok as i32)
}

#[cfg(unix)]
fn input() -> File {
    use std::os::fd::FromRawFd;
    // SAFETY: nobody else in this program uses its input.
    unsafe { File::from_raw_fd(0) }
}
#[cfg(windows)]
fn input() -> File {
    use std::os::windows::io::{AsRawHandle, FromRawHandle};
    // SAFETY: as above.
    unsafe { File::from_raw_handle(std::io::stdin().as_raw_handle()) }
}

/// No new files, connections, programs or threads from here on, and little memory and time.
#[cfg(unix)]
fn give_up_rights() {
    let set = |what, n: u64| {
        let l = libc::rlimit { rlim_cur: n as libc::rlim_t, rlim_max: n as libc::rlim_t };
        // SAFETY: only reads `l`.
        unsafe { libc::setrlimit(what, &l) };
    };
    set(libc::RLIMIT_NOFILE, 3);
    set(libc::RLIMIT_FSIZE, 0);
    set(libc::RLIMIT_NPROC, 0);
    set(libc::RLIMIT_CORE, 0);
    set(libc::RLIMIT_DATA, (MEMORY + OWN_MEMORY) as u64);
    set(libc::RLIMIT_CPU, LONGEST);
    #[cfg(target_os = "linux")]
    // SAFETY: takes numbers only. Programs that give more rights no longer do.
    unsafe {
        libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0);
        libc::prctl(libc::PR_SET_DUMPABLE, 0, 0, 0, 0);
    }
}

/// What works is used; an older Windows may not know all of it.
#[cfg(windows)]
fn give_up_rights() {
    use std::ffi::c_void;
    use std::ptr::null_mut;
    type Ptr = *mut c_void;
    #[link(name = "kernel32")]
    extern "system" {
        fn CreateJobObjectW(security: Ptr, name: *const u16) -> Ptr;
        fn SetInformationJobObject(job: Ptr, what: i32, info: *const c_void, size: u32) -> i32;
        fn AssignProcessToJobObject(job: Ptr, process: Ptr) -> i32;
        fn GetCurrentProcess() -> Ptr;
        fn CloseHandle(h: Ptr) -> i32;
        fn GetModuleHandleA(name: *const u8) -> Ptr;
        fn GetProcAddress(module: Ptr, name: *const u8) -> Ptr;
    }
    #[link(name = "advapi32")]
    extern "system" {
        fn OpenProcessToken(process: Ptr, access: u32, token: *mut Ptr) -> i32;
        fn SetTokenInformation(token: Ptr, what: i32, info: *const c_void, size: u32) -> i32;
    }
    /// JOBOBJECT_EXTENDED_LIMIT_INFORMATION
    #[repr(C)]
    #[derive(Default)]
    struct Limits {
        process_time: i64, job_time: i64, flags: u32, least: usize, most: usize, processes: u32, affinity: usize, priority: u32, scheduling: u32,
        counters: [u64; 6], process_memory: usize, job_memory: usize, peak: [usize; 2],
    }
    #[repr(C)]
    struct Label { sid: *const Sid, attributes: u32 }
    #[repr(C)]
    struct Sid { revision: u8, count: u8, authority: [u8; 6], level: u32 }
    // Time for the process, one process, no box about a crash, and memory for the process.
    let l = Limits { process_time: LONGEST as i64 * 10_000_000, flags: 0x2 | 0x8 | 0x400 | 0x100, processes: 1, process_memory: MEMORY + OWN_MEMORY, ..Default::default() };
    // SAFETY: the structures are laid out as winnt.h has them, and live through the calls.
    unsafe {
        // First also without the clipboard, windows of others and switching off the computer. Windows refuses
        // that to a program whose parent has limits of its own; then only the rest.
        for windows in [0xffu32, 0] {
            let job = CreateJobObjectW(null_mut(), std::ptr::null());
            if job.is_null() {
                break;
            }
            SetInformationJobObject(job, 9, &l as *const Limits as *const c_void, size_of::<Limits>() as u32);
            if windows != 0 {
                SetInformationJobObject(job, 4, &windows as *const u32 as *const c_void, 4);
            }
            if AssignProcessToJobObject(job, GetCurrentProcess()) != 0 {
                break;
            }
        }
        let f = GetProcAddress(GetModuleHandleA(c"kernel32.dll".as_ptr().cast()), c"SetProcessMitigationPolicy".as_ptr().cast());
        if !f.is_null() {
            let f: extern "system" fn(i32, *const c_void, usize) -> i32 = std::mem::transmute(f);
            // Data never becomes code.
            let on = 1u32;
            f(2, &on as *const u32 as *const c_void, 4);
        }
        // The lowest trust that Windows knows: nothing of the person's can be changed from here.
        let mut token = null_mut();
        if OpenProcessToken(GetCurrentProcess(), 0x80 | 0x8, &mut token) != 0 {
            let sid = Sid { revision: 1, count: 1, authority: [0, 0, 0, 0, 0, 16], level: 0 };
            let label = Label { sid: &sid, attributes: 0x20 };
            SetTokenInformation(token, 25, &label as *const Label as *const c_void, (size_of::<Label>() + size_of::<Sid>()) as u32);
            CloseHandle(token);
        }
    }
}
