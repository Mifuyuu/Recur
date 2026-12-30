//! Files outside the app's folder that somebody chose in the system's own window. The app never sees
//! where they are: it gets a number for each, and can only use the numbers it was given.
use crate::Failure;
use std::collections::BTreeMap;
#[cfg(unix)]
use std::fs::File;
use std::fs::{self, OpenOptions};
use std::hash::Hasher;
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};

/// Files remembered at once. The oldest are forgotten first.
const MOST: usize = 1000;
/// Maximum files chosen in a single `openFiles` call.
const MAX_BATCH: usize = 100;
/// Folders remembered at once.
const MOST_FOLDERS: usize = 100;
/// Maximum files listed from a single picked folder.
const MAX_FOLDER_FILES: usize = if cfg!(test) { 50 } else { 10_000 };
/// Maximum directory depth when listing a picked folder.
const MAX_FOLDER_DEPTH: usize = 8;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Coding {
    Utf8,
    /// With the three bytes in front that some programs on Windows want.
    Utf8Mark,
    Utf16Le,
    Utf16Be,
}

/// How the text of a file is written down, so that saving changes nothing else in it.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Shape {
    coding: Coding,
    /// Every line ends in \r\n. The app sees \n.
    crlf: bool,
}
const PLAIN: Shape = Shape { coding: Coding::Utf8, crlf: false };

struct Pick {
    path: PathBuf,
    /// Length and hash of what the app last read or wrote.
    seen: (usize, u64),
    shape: Shape,
}

struct FolderPick {
    path: PathBuf,
}

#[derive(Default)]
pub struct Picks {
    list: BTreeMap<u64, Pick>,
    last: u64,
    folders: BTreeMap<u64, FolderPick>,
    last_folder: u64,
}

fn mark(b: &[u8]) -> (usize, u64) {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    h.write(b);
    (b.len(), h.finish())
}

/// Text from bytes, or None if they are not text.
fn decode(b: &[u8]) -> Option<(String, Shape)> {
    let wide = |b: &[u8], unit: fn([u8; 2]) -> u16| {
        if b.len() % 2 != 0 {
            return None;
        }
        String::from_utf16(&b.chunks_exact(2).map(|c| unit([c[0], c[1]])).collect::<Vec<_>>()).ok()
    };
    let (t, coding) = match b {
        [0xef, 0xbb, 0xbf, b @ ..] => (String::from_utf8(b.to_vec()).ok()?, Coding::Utf8Mark),
        [0xff, 0xfe, b @ ..] => (wide(b, u16::from_le_bytes)?, Coding::Utf16Le),
        [0xfe, 0xff, b @ ..] => (wide(b, u16::from_be_bytes)?, Coding::Utf16Be),
        b => (String::from_utf8(b.to_vec()).ok()?, Coding::Utf8),
    };
    if t.contains('\0') {
        return None;
    }
    let lines = t.matches('\n').count();
    let crlf = lines > 0 && t.matches("\r\n").count() == lines && t.matches('\r').count() == lines;
    Some((if crlf { t.replace("\r\n", "\n") } else { t }, Shape { coding, crlf }))
}
fn encode(t: &str, s: Shape) -> Vec<u8> {
    let long;
    let t = if s.crlf {
        long = t.replace("\r\n", "\n").replace('\n', "\r\n");
        &long
    } else {
        t
    };
    let wide = |first: [u8; 2], unit: fn(u16) -> [u8; 2]| first.into_iter().chain(t.encode_utf16().flat_map(unit)).collect();
    match s.coding {
        Coding::Utf8 => t.into(),
        Coding::Utf8Mark => [&[0xef, 0xbb, 0xbf], t.as_bytes()].concat(),
        Coding::Utf16Le => wide([0xff, 0xfe], u16::to_le_bytes),
        Coding::Utf16Be => wide([0xfe, 0xff], u16::to_be_bytes),
    }
}

/// The real place of a file, through any links that the person who chose it went through.
fn real(p: &Path) -> std::io::Result<PathBuf> {
    fs::canonicalize(p)
}

/// The whole file, if it is an ordinary one of at most `limit` bytes. Links are not followed.
fn read(path: &Path, limit: usize) -> Result<Vec<u8>, Failure> {
    let m = fs::symlink_metadata(path)?;
    if m.file_type().is_symlink() {
        return Err(Failure::known("changed").detail("a link now"));
    }
    let mut o = OpenOptions::new();
    o.read(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::custom_flags(&mut o, libc::O_NOFOLLOW | libc::O_NONBLOCK);
    let f = if m.is_file() { o.open(path)? } else { return Err(Failure::known("not_file")) };
    let m = f.metadata()?;
    if !m.is_file() {
        return Err(Failure::known("not_file"));
    }
    if m.len() > limit as u64 {
        return Err(Failure::known("too_large"));
    }
    let mut b = Vec::with_capacity(m.len() as usize + 1);
    f.take(limit as u64 + 1).read_to_end(&mut b)?;
    if b.len() > limit { Err(Failure::known("too_large")) } else { Ok(b) }
}

fn clean_name(path: &Path, fallback: &str) -> String {
    match path.file_name() {
        Some(n) => n.to_string_lossy().chars().map(|c| if c.is_control() { '\u{fffd}' } else { c }).collect(),
        None => fallback.to_string(),
    }
}

fn walk_folder(dir: &Path, prefix: &str, depth: usize, out: &mut Vec<String>) -> Result<(), Failure> {
    if depth > MAX_FOLDER_DEPTH {
        return Ok(());
    }
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) if depth > 0 && matches!(e.kind(), ErrorKind::PermissionDenied | ErrorKind::NotFound) => return Ok(()),
        Err(e) => return Err(e.into()),
    };
    for entry in entries {
        let Ok(entry) = entry else { continue };
        let Ok(kind) = entry.file_type() else { continue };
        if kind.is_symlink() {
            continue;
        }
        let Some(name) = entry.file_name().to_str().map(String::from) else { continue };
        let rel = if prefix.is_empty() { name } else { format!("{prefix}/{name}") };
        if crate::name::check_there(&rel).is_err() {
            continue;
        }
        if kind.is_dir() {
            walk_folder(&entry.path(), &rel, depth + 1, out)?;
        } else if kind.is_file() {
            // A list that is cut short looks whole to the app.
            if out.len() == MAX_FOLDER_FILES {
                return Err(Failure::known("too_many").detail("files in the folder"));
            }
            out.push(rel);
        }
    }
    Ok(())
}

impl Picks {
    fn add(&mut self, p: Pick) -> (u64, String) {
        let name = clean_name(&p.path, "");
        if self.list.len() >= MOST {
            self.list.pop_first();
        }
        self.last += 1;
        self.list.insert(self.last, p);
        (self.last, name)
    }

    /// Reads a file that was chosen just now. Returns its number, its name without the folder, and the text.
    pub fn open(&mut self, path: &Path, limit: usize) -> Result<(u64, String, String), Failure> {
        let path = real(path)?;
        let b = read(&path, limit)?;
        let Some((text, shape)) = decode(&b) else { return Err(Failure::known("not_text")) };
        let (id, name) = self.add(Pick { path, seen: mark(&b), shape });
        Ok((id, name, text))
    }

    /// Reads several files chosen at once. Fails atomically if any file fails or total bytes exceed `total_limit`.
    pub fn open_many(&mut self, paths: &[PathBuf], limit: usize, total_limit: usize) -> Result<Vec<(u64, String, String)>, Failure> {
        if paths.len() > MAX_BATCH {
            return Err(Failure::known("too_many").detail("files at once"));
        }
        let mut loaded = Vec::with_capacity(paths.len());
        let mut total = 0usize;
        for raw in paths {
            let path = real(raw)?;
            let b = read(&path, limit)?;
            total = total.saturating_add(b.len());
            if total > total_limit {
                return Err(Failure::known("too_large"));
            }
            let Some((text, shape)) = decode(&b) else { return Err(Failure::known("not_text")) };
            loaded.push((Pick { path, seen: mark(&b), shape }, text));
        }
        Ok(loaded.into_iter().map(|(pick, text)| {
            let (id, name) = self.add(pick);
            (id, name, text)
        }).collect())
    }

    /// Registers a folder that was chosen just now. Returns its handle number and sanitized folder name.
    pub fn open_folder(&mut self, path: &Path) -> Result<(u64, String), Failure> {
        let path = real(path)?;
        if !fs::metadata(&path)?.is_dir() {
            return Err(Failure::known("not_folder"));
        }
        let name = clean_name(&path, "/");
        if self.folders.len() >= MOST_FOLDERS {
            self.folders.pop_first();
        }
        self.last_folder += 1;
        self.folders.insert(self.last_folder, FolderPick { path });
        Ok((self.last_folder, name))
    }

    /// Lists relative file paths inside a previously chosen folder (skips symlinks, bounded depth and count).
    pub fn list_folder(&self, id: u64) -> Result<Vec<String>, Failure> {
        let Some(fp) = self.folders.get(&id) else { return Err(Failure::known("no_folder")) };
        match real(&fp.path) {
            Ok(r) if r == fp.path => {}
            Ok(_) => return Err(Failure::known("changed").detail("folder moved")),
            Err(e) => return Err(e.into()),
        }
        let mut out = Vec::new();
        walk_folder(&fp.path, "", 0, &mut out)?;
        out.sort();
        Ok(out)
    }

    /// Reads one file inside a previously chosen folder and grants a `PickedFile` handle for it.
    pub fn open_in_folder(&mut self, folder_id: u64, rel: &str, limit: usize) -> Result<(u64, String, String), Failure> {
        let root = {
            let Some(fp) = self.folders.get(&folder_id) else { return Err(Failure::known("no_folder")) };
            match real(&fp.path) {
                Ok(r) if r == fp.path => fp.path.clone(),
                Ok(_) => return Err(Failure::known("changed").detail("folder moved")),
                Err(e) => return Err(e.into()),
            }
        };
        let parts = crate::name::check_there(rel)?;
        let mut cur = root.clone();
        for (i, part) in parts.iter().enumerate() {
            cur.push(part);
            let m = fs::symlink_metadata(&cur)?;
            if m.file_type().is_symlink() {
                return Err(Failure::known("bad_name").detail("symlink in folder"));
            }
            let last = i + 1 == parts.len();
            if !last && !m.is_dir() {
                return Err(Failure::known("not_found"));
            }
            if last && !m.is_file() {
                return Err(Failure::known("not_file"));
            }
        }
        let path = real(&cur)?;
        if !path.starts_with(&root) {
            return Err(Failure::known("bad_name").detail("escapes folder"));
        }
        let b = read(&path, limit)?;
        let Some((text, shape)) = decode(&b) else { return Err(Failure::known("not_text")) };
        let (id, name) = self.add(Pick { path, seen: mark(&b), shape });
        Ok((id, name, text))
    }

    /// Writes to a place that was chosen just now. The system has asked already whether to replace what
    /// was there.
    pub fn save_as(&mut self, path: &Path, text: &str) -> Result<(u64, String), Failure> {
        let path = match real(path) {
            Ok(p) => p,
            Err(e) if e.kind() == ErrorKind::NotFound => {
                let (Some(dir), Some(name)) = (path.parent(), path.file_name()) else { return Err(Failure::known("not_file")) };
                real(dir)?.join(name)
            }
            Err(e) => return Err(e.into()),
        };
        if fs::metadata(&path).is_ok_and(|m| !m.is_file()) {
            return Err(Failure::known("not_file"));
        }
        let b = encode(text, PLAIN);
        put(&path, &b)?;
        Ok(self.add(Pick { path, seen: mark(&b), shape: PLAIN }))
    }

    /// Saves to a file that was chosen before. Unless `overwrite`, it must still hold what the app knows.
    pub fn write(&mut self, id: u64, text: &str, overwrite: bool, limit: usize) -> Result<(), Failure> {
        let Some(p) = self.list.get_mut(&id) else { return Err(Failure::known("no_file")) };
        let changed = |d: &str| Failure::known("changed").detail(d);
        // Something else may stand at this place by now. Then it is not the file that was chosen.
        match real(&p.path) {
            Ok(r) if r != p.path => return Err(changed("leads somewhere else")),
            Err(e) if e.kind() != ErrorKind::NotFound => return Err(e.into()),
            _ => {}
        }
        match read(&p.path, limit.max(p.seen.0)) {
            Ok(b) if mark(&b) == p.seen || overwrite => {}
            Ok(_) => return Err(changed("")),
            Err(f) if overwrite && matches!(f.code, "not_found" | "too_large") => {}
            Err(f) if f.code == "too_large" => return Err(changed("larger")),
            Err(f) => return Err(f),
        }
        let b = encode(text, p.shape);
        put(&p.path, &b)?;
        p.seen = mark(&b);
        Ok(())
    }
}

/// Writes the whole file beside the old one and puts it in place in one step, so that there is always
/// one that is whole. The new one keeps who may read it.
fn put(path: &Path, b: &[u8]) -> Result<(), Failure> {
    let old = fs::metadata(path).ok();
    if old.as_ref().is_some_and(|m| m.permissions().readonly()) {
        return Err(Failure::known("read_only"));
    }
    #[cfg(unix)]
    let shared = old.as_ref().is_some_and(|m| std::os::unix::fs::MetadataExt::nlink(m) > 1);
    #[cfg(not(unix))]
    let shared = false;
    if !shared {
        match beside(path, b, old.as_ref()) {
            // The folder may not take new files although the file itself can be changed.
            Err(f) if old.is_some() && f.code == "no_access" => {}
            r => return r,
        }
    }
    let mut before = Vec::new();
    let mut f = OpenOptions::new().read(true).write(true).open(path)?;
    f.read_to_end(&mut before)?;
    let mut all = |b: &[u8]| -> std::io::Result<()> {
        use std::io::{Seek, SeekFrom};
        f.seek(SeekFrom::Start(0))?;
        f.write_all(b)?;
        f.set_len(b.len() as u64)?;
        f.sync_all()
    };
    if let Err(e) = all(b) {
        let _ = all(&before);
        return Err(e.into());
    }
    Ok(())
}

fn beside(path: &Path, b: &[u8], old: Option<&fs::Metadata>) -> Result<(), Failure> {
    let folder = path.parent().ok_or(Failure::known("not_file"))?;
    // Not a name that somebody could have put there before us.
    let mut n = 0;
    let (tmp, mut f) = loop {
        let salt = std::hash::BuildHasher::build_hasher(&std::collections::hash_map::RandomState::new()).finish();
        let tmp = folder.join(format!(".{salt:016x}{}tmp", crate::name::OWN));
        let mut o = OpenOptions::new();
        o.write(true).create_new(true);
        #[cfg(unix)]
        if old.is_some() {
            // Private until it has the rights of the old one.
            std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
        }
        match o.open(&tmp) {
            Ok(f) => break (tmp, f),
            Err(e) if e.kind() == ErrorKind::AlreadyExists && n < 5 => n += 1,
            Err(e) => return Err(e.into()),
        }
    };
    let r = (|| -> Result<(), Failure> {
        f.write_all(b)?;
        #[cfg(unix)]
        if let Some(m) = old {
            use std::os::unix::fs::MetadataExt;
            // Somebody else's file stays theirs where the system allows it.
            let _ = std::os::unix::fs::fchown(&f, None, Some(m.gid()));
            let _ = std::os::unix::fs::fchown(&f, Some(m.uid()), None);
            f.set_permissions(m.permissions())?;
        }
        f.sync_all()?;
        drop(f);
        swap(&tmp, path, old.is_some())?;
        #[cfg(unix)]
        let _ = File::open(folder).and_then(|d| d.sync_all());
        Ok(())
    })();
    if r.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    r
}

#[cfg(not(windows))]
fn swap(tmp: &Path, path: &Path, _old: bool) -> std::io::Result<()> {
    fs::rename(tmp, path)
}
/// `ReplaceFileW` keeps the rights, the date of birth and whatever else hangs on the old file.
#[cfg(windows)]
fn swap(tmp: &Path, path: &Path, old: bool) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    extern "system" {
        fn ReplaceFileW(old: *const u16, new: *const u16, backup: *const u16, flags: u32, a: *mut std::ffi::c_void, b: *mut std::ffi::c_void) -> i32;
    }
    let wide = |p: &Path| p.as_os_str().encode_wide().chain([0]).collect::<Vec<u16>>();
    let (a, b) = (wide(path), wide(tmp));
    crate::files::patiently(|| {
        if !old {
            return fs::rename(tmp, path);
        }
        // SAFETY: both names end in 0 and live until the call has returned.
        if unsafe { ReplaceFileW(a.as_ptr(), b.as_ptr(), std::ptr::null(), 2, std::ptr::null_mut(), std::ptr::null_mut()) } != 0 { Ok(()) } else { Err(std::io::Error::last_os_error()) }
    })
}

#[cfg(test)]
#[path = "picks_tests.rs"]
mod tests;
