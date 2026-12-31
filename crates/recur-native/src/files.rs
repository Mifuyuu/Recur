//! An app's own files. Every change is written beside the old file and put in place in one step, and
//! the version before is kept, so that a crash, a full disk or a damaged file never costs everything.
use crate::json::{self, Bad};
use crate::name::{self, OWN};
use crate::{seal, Failure};
use std::any::Any;
use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Reads text into the value the app asked for. The number says which shape is wanted, for programs
/// that only learn that while they run.
#[derive(Clone, Copy)]
pub struct Parse(pub fn(&str, usize) -> Result<Box<dyn Any + Send>, Bad>, pub usize);
impl Parse {
    pub fn run(&self, text: &str) -> Result<Box<dyn Any + Send>, Bad> {
        (self.0)(text, self.1)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Info {
    /// The file was damaged or gone, and this is the version before it.
    pub recovered: bool,
    /// Another window of the same app is open, so this one cannot save.
    pub read_only: bool,
}

/// Most names that `list` gives.
const NAMES: usize = 1000;

pub struct Files {
    /// `<data>/<app id>`. Holds `files/`, `logs/` and the lock.
    base: PathBuf,
    /// Most bytes in one file.
    limit: usize,
    writes: bool,
    /// Encrypt what is saved. Reading understands both kinds, whatever this says.
    encrypt: bool,
    lock: Lock,
    /// What happened that the log should know about.
    pub(crate) notes: Vec<String>,
}

enum Lock {
    NotTried,
    /// Held as long as the program runs.
    #[allow(dead_code)]
    Held(Option<File>),
    /// Stays like this until the app is opened again: what it loaded may be old by now.
    Lost,
}

/// Closing the file is not enough: a program started at that very moment holds a copy of it for an
/// instant, and with it the lock.
impl Drop for Lock {
    fn drop(&mut self) {
        if let Lock::Held(Some(f)) = self {
            let _ = f.unlock();
        }
    }
}

/// The folder where this system keeps the data of programs, for this person only.
pub fn data_folder() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStringExt;
        #[repr(C)]
        struct Guid(u32, u16, u16, [u8; 8]);
        const LOCAL_APP_DATA: Guid = Guid(0xF1B32785, 0x6FBA, 0x4FCF, [0x9D, 0x55, 0x7B, 0x8E, 0x7F, 0x15, 0x70, 0x91]);
        #[link(name = "shell32")]
        extern "system" {
            fn SHGetKnownFolderPath(id: *const Guid, flags: u32, token: *mut std::ffi::c_void, path: *mut *mut u16) -> i32;
        }
        #[link(name = "ole32")]
        extern "system" {
            fn CoTaskMemFree(p: *mut std::ffi::c_void);
        }
        let mut p: *mut u16 = std::ptr::null_mut();
        // SAFETY: the call fills `p` with text that ends in 0 and that we give back, also when it fails.
        unsafe {
            let ok = SHGetKnownFolderPath(&LOCAL_APP_DATA, 0, std::ptr::null_mut(), &mut p) == 0 && !p.is_null();
            let path = ok.then(|| {
                let n = (0..).take_while(|&i| *p.add(i) != 0).count();
                PathBuf::from(std::ffi::OsString::from_wide(std::slice::from_raw_parts(p, n)))
            });
            CoTaskMemFree(p.cast());
            path.filter(|p| p.is_absolute())
        }
    }
    #[cfg(target_os = "macos")]
    {
        std::env::var_os("HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .map(|h| h.join("Library/Application Support"))
    }
    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        let absolute = |v: &str| std::env::var_os(v).map(PathBuf::from).filter(|p| p.is_absolute());
        absolute("XDG_DATA_HOME").or_else(|| absolute("HOME").map(|h| h.join(".local/share")))
    }
}

fn beside(path: &Path, what: &str) -> PathBuf {
    let mut n = path.as_os_str().to_owned();
    n.push(OWN);
    n.push(what);
    n.into()
}
fn tmp(p: &Path) -> PathBuf {
    beside(p, "tmp")
}
fn old(p: &Path) -> PathBuf {
    beside(p, "old")
}
fn damaged(p: &Path) -> PathBuf {
    beside(p, "damaged")
}

fn make_folder(p: &Path) -> std::io::Result<()> {
    #[allow(unused_mut)]
    let mut b = fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut b, 0o700);
    match b.create(p) {
        Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(()),
        r => r,
    }
}

/// On Windows, virus scanners and search open new files for a moment, and then nobody can move them.
pub(crate) fn patiently(mut f: impl FnMut() -> std::io::Result<()>) -> std::io::Result<()> {
    let mut wait = 5;
    loop {
        match f() {
            Err(e) if cfg!(windows) && wait < 700 && matches!(e.raw_os_error(), Some(5 | 32 | 33)) => {
                std::thread::sleep(Duration::from_millis(wait));
                wait *= 2;
            }
            r => return r,
        }
    }
}

enum Slurp {
    /// The text, and whether the file is encrypted.
    Text(String, bool),
    Gone,
    Damaged,
}

impl Files {
    pub fn new(base: PathBuf, limit: usize, writes: bool, encrypt: bool) -> Files {
        Files { base, limit, writes, encrypt, lock: Lock::NotTried, notes: Vec::new() }
    }
    fn root(&self) -> PathBuf {
        self.base.join("files")
    }

    /// Whether this window may write. Only the first one of an app may; two would undo each other's work.
    fn may_write(&mut self) -> Result<bool, Failure> {
        if let Lock::NotTried = self.lock {
            fs::create_dir_all(self.base.parent().unwrap_or(&self.base)).map_err(unavailable)?;
            make_folder(&self.base).map_err(unavailable)?;
            make_folder(&self.root()).map_err(unavailable)?;
            let f = OpenOptions::new().create(true).truncate(false).write(true).open(self.base.join("lock")).map_err(unavailable)?;
            self.lock = match f.try_lock() {
                Ok(()) => Lock::Held(Some(f)),
                Err(fs::TryLockError::WouldBlock) => {
                    self.notes.push("another window of this app is open; this one can only read".into());
                    Lock::Lost
                }
                // Some network folders have no locks. Working without one beats not working.
                Err(fs::TryLockError::Error(e)) => {
                    self.notes.push(format!("no lock here: {}", Failure::from(e).detail));
                    Lock::Held(None)
                }
            };
        }
        Ok(matches!(self.lock, Lock::Held(_)))
    }

    /// The real place of a name. Refuses to pass through links, whoever put them there.
    fn place(&self, name: &str, create: bool) -> Result<PathBuf, Failure> {
        let parts = name::check(name)?;
        let mut p = self.root();
        for (i, part) in parts.iter().enumerate() {
            p.push(part);
            let last = i + 1 == parts.len();
            match fs::symlink_metadata(&p) {
                // Also true for junctions on Windows.
                Ok(m) if m.file_type().is_symlink() => return Err(Failure::known("bad_name").detail("link")),
                Ok(m) if !last && !m.is_dir() => return Err(Failure::known("bad_name").detail("a file where a folder should be")),
                Ok(m) if last && !m.is_file() => return Err(Failure::known("bad_name").detail("not a file")),
                Ok(_) => {}
                Err(e) if e.kind() == ErrorKind::NotFound => {
                    if !last && create {
                        make_folder(&p)?;
                    }
                }
                Err(e) => return Err(e.into()),
            }
        }
        Ok(p)
    }

    fn slurp(&self, path: &Path) -> Result<Slurp, Failure> {
        let mut o = OpenOptions::new();
        o.read(true);
        // A link put there since we looked is still not followed, and a pipe does not make us wait.
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::custom_flags(&mut o, libc::O_NOFOLLOW | libc::O_NONBLOCK);
        let f = match o.open(path) {
            Ok(f) => f,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Slurp::Gone),
            Err(e) => return Err(e.into()),
        };
        let m = f.metadata()?;
        if !m.is_file() {
            return Err(Failure::known("bad_name").detail("not a file"));
        }
        let most = (self.limit + seal::EXTRA) as u64;
        if m.len() > most {
            return Err(Failure::known("too_large"));
        }
        let mut b = Vec::with_capacity(m.len() as usize + 1);
        // It may grow while we read.
        f.take(most + 1).read_to_end(&mut b)?;
        let sealed = seal::is_sealed(&b);
        if sealed {
            let Some(text) = seal::open(&b) else { return Ok(Slurp::Damaged) };
            b = text;
        }
        if b.len() > self.limit {
            return Err(Failure::known("too_large"));
        }
        // After a power cut, some disks give back a file of the right length with nothing but zeros.
        if !b.is_empty() && b.iter().all(|&b| b == 0) {
            return Ok(Slurp::Damaged);
        }
        Ok(String::from_utf8(b).map_or(Slurp::Damaged, |t| Slurp::Text(t, sealed)))
    }

    /// Reads a file, or the version before it if the file is damaged.
    pub fn read<T>(&mut self, name: &str, parse: impl Fn(String) -> Result<T, Bad>) -> Result<(T, Info), Failure> {
        // Also creates the folder and takes the lock, so that the app learns early whether it can save.
        let writes = self.writes && self.may_write()?;
        let mut info = Info { recovered: false, read_only: self.writes && !writes };
        let main = self.place(name, false)?;
        let read = |path: &Path| -> Result<Option<Result<T, ()>>, Failure> {
            Ok(match self.slurp(path)? {
                Slurp::Gone => None,
                Slurp::Damaged => Some(Err(())),
                Slurp::Text(t, _) => match parse(t) {
                    Ok(v) => Some(Ok(v)),
                    Err(Bad::Syntax) => Some(Err(())),
                    Err(Bad::Shape(s)) => return Err(Failure::known("mismatch").detail(s)),
                },
            })
        };
        let first = read(&main)?;
        if let Some(Ok(v)) = first {
            return Ok((v, info));
        }
        // Gone can also mean: stopped between the two steps of putting a new version in place.
        let before = read(&old(&main))?;
        match before {
            Some(Ok(v)) => {
                info.recovered = true;
                self.notes.push(format!("a file was {}; the version before it was used", if first.is_none() { "missing" } else { "damaged" }));
                if writes {
                    if let Err(e) = self.restore(&main, first.is_some()) {
                        self.notes.push(format!("could not put the version before in place: {} {}", e.code, e.detail));
                    }
                }
                Ok((v, info))
            }
            None if first.is_none() => Err(Failure::known("not_found")),
            _ => Err(Failure::known("damaged").detail("so is the version before it, or there is none")),
        }
    }

    /// Puts the version before in place of a damaged file, which stays beside it for whoever may
    /// want to repair it.
    fn restore(&self, main: &Path, keep: bool) -> Result<(), Failure> {
        if keep {
            patiently(|| fs::rename(main, damaged(main)))?;
        }
        let mut text = Vec::new();
        File::open(old(main))?.read_to_end(&mut text)?;
        self.write_new(&tmp(main), &text)?;
        patiently(|| fs::rename(tmp(main), main))?;
        settle(main);
        Ok(())
    }

    /// Opens a file as it is, for pictures.
    #[cfg(feature = "pictures")]
    pub fn open(&self, name: &str) -> Result<File, Failure> {
        let mut o = OpenOptions::new();
        o.read(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::custom_flags(&mut o, libc::O_NOFOLLOW | libc::O_NONBLOCK);
        Ok(o.open(self.place(name, false)?)?)
    }
    /// Copies a whole file in, a little at a time. There is no version before of these: what was under
    /// that name is replaced in one step.
    #[cfg(feature = "pictures")]
    pub fn copy_in(&mut self, name: &str, from: File, limit: u64) -> Result<(), Failure> {
        if !self.may_write()? {
            return Err(Failure::known("in_use"));
        }
        let main = self.place(name, true)?;
        let to = tmp(&main);
        let _ = fs::remove_file(&to);
        let mut o = OpenOptions::new();
        o.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
        let mut f = o.open(&to)?;
        let r = std::io::copy(&mut from.take(limit + 1), &mut f).and_then(|n| f.sync_all().map(|_| n));
        drop(f);
        let r = match r {
            Ok(n) if n > limit => Err(Failure::known("too_large")),
            Ok(_) => patiently(|| fs::rename(&to, &main)).map_err(Failure::from),
            Err(e) => Err(e.into()),
        };
        if r.is_err() {
            let _ = fs::remove_file(&to);
        }
        // What it replaces may have had one.
        let _ = fs::remove_file(old(&main));
        settle(&main);
        r
    }

    /// A finished file on the disk itself, not only in the system's memory.
    fn write_new(&self, path: &Path, bytes: &[u8]) -> Result<(), Failure> {
        match fs::remove_file(path) {
            Err(e) if e.kind() != ErrorKind::NotFound => return Err(e.into()),
            _ => {}
        }
        let mut o = OpenOptions::new();
        // `create_new` never opens something that is already there, a link included.
        o.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
        let mut f = o.open(path)?;
        let r = f.write_all(bytes).and_then(|_| f.sync_all());
        drop(f);
        if r.is_err() {
            // Give the space back.
            let _ = fs::remove_file(path);
        }
        Ok(r?)
    }

    /// Saves a file. Until the last step the old one is untouched. `data` files are JSON, which lets
    /// us tell whether the file now there is worth keeping as the version before.
    pub fn write(&mut self, name: &str, text: &str, data: bool) -> Result<(), Failure> {
        if text.len() > self.limit {
            return Err(Failure::known("too_large"));
        }
        name::check(name)?;
        if !self.may_write()? {
            return Err(Failure::known("in_use"));
        }
        let main = self.place(name, true)?;
        let sealed = if self.encrypt { Some(seal::seal(text)?) } else { None };
        self.write_new(&tmp(&main), sealed.as_deref().unwrap_or(text.as_bytes()))?;
        let r = self.swap(&main, data);
        if r.is_err() {
            let _ = fs::remove_file(tmp(&main));
        }
        r
    }

    fn swap(&mut self, main: &Path, data: bool) -> Result<(), Failure> {
        let now = self.slurp(main);
        let good = match &now {
            Ok(Slurp::Gone) => None,
            Ok(Slurp::Damaged) => Some(false),
            Ok(Slurp::Text(t, _)) => Some(!data || json::check(t).is_ok()),
            // Cannot tell, so treat it as worth keeping.
            Err(_) => Some(true),
        };
        let aside = match good {
            None => None,
            Some(true) => match now {
                // From before the app encrypted its files. It must not stay readable beside the new one.
                Ok(Slurp::Text(t, false)) if self.encrypt => {
                    self.write_new(&old(main), &seal::seal(&t)?)?;
                    None
                }
                _ => Some(old(main)),
            },
            Some(false) => {
                self.notes.push("a damaged file was set aside while saving".into());
                Some(damaged(main))
            }
        };
        // Best is a second name for the old file: then there is a whole file under the app's name at
        // every moment. Where the disk cannot do that, the old file moves away for a moment.
        let mut moved = false;
        if let Some(a) = &aside {
            let second = beside(main, "link");
            let _ = fs::remove_file(&second);
            if fs::hard_link(main, &second).and_then(|_| patiently(|| fs::rename(&second, a))).is_err() {
                let _ = fs::remove_file(&second);
                patiently(|| fs::rename(main, a))?;
                moved = true;
            }
        }
        if let Err(e) = patiently(|| fs::rename(tmp(main), main)) {
            if let (Some(a), true) = (&aside, moved) {
                let _ = patiently(|| fs::rename(a, main));
            }
            return Err(e.into());
        }
        settle(main);
        Ok(())
    }

    pub fn delete(&mut self, name: &str) -> Result<(), Failure> {
        name::check(name)?;
        if !self.may_write()? {
            return Err(Failure::known("in_use"));
        }
        let main = self.place(name, false)?;
        // The copies go first: a file that is gone must not come back from one.
        let mut found = false;
        for p in [tmp(&main), beside(&main, "link"), damaged(&main), old(&main), main.clone()] {
            match patiently(|| fs::remove_file(&p)) {
                Ok(()) => found |= p == main || p == old(&main),
                Err(e) if e.kind() == ErrorKind::NotFound => {}
                Err(e) => return Err(e.into()),
            }
        }
        settle(&main);
        if found { Ok(()) } else { Err(Failure::known("not_found")) }
    }

    /// Names of all files, in order, with `/` between folders.
    pub fn list(&mut self) -> Result<Vec<String>, Failure> {
        fn go(dir: &Path, prefix: &str, depth: usize, out: &mut Vec<String>) -> Result<(), Failure> {
            let entries = match fs::read_dir(dir) {
                Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
                r => r?,
            };
            for e in entries {
                let e = e?;
                let Ok(n) = e.file_name().into_string() else { continue };
                let kind = e.file_type()?;
                // A file that only has its version before can still be read, so it counts.
                let n = n.strip_suffix(&format!("{OWN}old")).unwrap_or(&n).to_string();
                let full = format!("{prefix}{n}");
                // Left out: links, and names that `read` would refuse.
                if name::check(&full).is_err() {
                    continue;
                }
                if kind.is_dir() && depth > 0 {
                    go(&e.path(), &format!("{full}/"), depth - 1, out)?;
                } else if kind.is_file() {
                    out.push(full);
                }
                if out.len() > NAMES * 2 {
                    return Err(Failure::known("too_large").detail("too many files"));
                }
            }
            Ok(())
        }
        let mut out = Vec::new();
        go(&self.root(), "", 8, &mut out)?;
        out.sort();
        out.dedup();
        if out.len() > NAMES { Err(Failure::known("too_large").detail("too many files")) } else { Ok(out) }
    }
}

fn unavailable(e: std::io::Error) -> Failure {
    let f = Failure::from(e);
    if f.code == "disk_full" { f } else { Failure::known("unavailable").detail(f.detail) }
}

/// Makes a rename last through a power cut. Windows has no such call for folders.
fn settle(_file: &Path) {
    #[cfg(unix)]
    if let Some(Ok(d)) = _file.parent().map(File::open) {
        let _ = d.sync_all();
    }
}
