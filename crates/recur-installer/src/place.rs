//! Puts files in place and takes them away again. At every moment the app's file is either the old one
//! or the new one, whole, also when the power goes out.
use std::fs::{self, File};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

const NEW: &str = ".recur-new";
const OLD: &str = ".recur-old";

fn beside(p: &Path, end: &str) -> PathBuf {
    let mut n = p.as_os_str().to_owned();
    n.push(end);
    n.into()
}

/// Virus scanners open new programs for a moment, and then nobody can move them.
fn patiently<T>(mut f: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    let mut wait = 10;
    loop {
        match f() {
            Err(e) if cfg!(windows) && wait < 1500 && matches!(e.raw_os_error(), Some(5 | 32 | 33)) => {
                std::thread::sleep(Duration::from_millis(wait));
                wait *= 2;
            }
            r => return r,
        }
    }
}

fn gone(r: io::Result<()>) -> io::Result<()> {
    match r {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        r => r,
    }
}

/// Removes a file, and is content if there is none.
pub fn remove(p: &Path) -> io::Result<()> {
    patiently(|| gone(fs::remove_file(p)))
}

/// New files that are in place, with the old ones still kept. Dropping this puts the old ones back;
/// [`Swap::keep`] makes the change final.
pub struct Swap {
    /// Each file, and whether there was an old one.
    done: Vec<(PathBuf, bool)>,
    /// The folder, if it is new.
    made: Option<PathBuf>,
    kept: bool,
}

impl Swap {
    /// Writes all files first, so that a full disk is noticed before anything changes.
    pub fn start(folder: &Path, files: &[(&str, &[u8])]) -> io::Result<Swap> {
        let fresh = !folder.exists();
        fs::create_dir_all(folder)?;
        // Someone who can write here could otherwise send the files somewhere else. True for junctions too.
        if fs::symlink_metadata(folder)?.file_type().is_symlink() {
            return Err(io::Error::new(ErrorKind::Other, "the folder is a link"));
        }
        let mut s = Swap { done: Vec::new(), made: fresh.then(|| folder.to_path_buf()), kept: false };
        let write = || -> io::Result<()> {
            for (name, bytes) in files {
                let new = beside(&folder.join(name), NEW);
                remove(&new)?;
                let mut f = File::create_new(&new)?;
                f.write_all(bytes)?;
                f.sync_all()?;
            }
            Ok(())
        };
        let result = write().and_then(|()| files.iter().try_for_each(|(name, _)| s.swap(&folder.join(name))));
        if result.is_err() {
            for (name, _) in files {
                let _ = remove(&beside(&folder.join(name), NEW));
            }
        }
        result.map(|()| s)
    }

    fn swap(&mut self, file: &Path) -> io::Result<()> {
        let (new, old) = (beside(file, NEW), beside(file, OLD));
        let there = file.exists();
        if there {
            remove(&old)?;
            // A second name for the old file, so that it never leaves its place before the new one is
            // there. Some disks have no such names.
            if fs::hard_link(file, &old).is_err() {
                fs::copy(file, &old)?;
            }
        }
        // Fails while the program runs, and then nothing has changed.
        match patiently(|| fs::rename(&new, file)) {
            Ok(()) => {
                self.done.push((file.to_path_buf(), there));
                Ok(())
            }
            Err(e) => {
                let _ = remove(&old);
                Err(e)
            }
        }
    }

    pub fn keep(mut self) {
        self.kept = true;
        for (file, _) in &self.done {
            let _ = remove(&beside(file, OLD));
        }
    }
}

impl Drop for Swap {
    fn drop(&mut self) {
        if self.kept {
            return;
        }
        for (file, there) in self.done.iter().rev() {
            let _ = if *there { patiently(|| fs::rename(beside(file, OLD), file)) } else { remove(file) };
        }
        if let Some(f) = &self.made {
            let _ = fs::remove_dir(f);
        }
    }
}

/// Removes these files and what an interrupted update left of them. Never touches anything else.
pub fn take_away(folder: &Path, files: &[&str]) -> io::Result<()> {
    for f in files {
        let f = folder.join(f);
        remove(&f)?;
        for end in [NEW, OLD] {
            let _ = remove(&beside(&f, end));
        }
    }
    Ok(())
}

/// Whether some copy of the app has its data open. The app holds this lock as long as it may save.
pub fn data_in_use(base: &Path) -> bool {
    match fs::OpenOptions::new().write(true).open(base.join("lock")) {
        Ok(f) => matches!(f.try_lock(), Err(fs::TryLockError::WouldBlock)),
        Err(e) => matches!(e.raw_os_error(), Some(32 | 33)) && cfg!(windows),
    }
}

/// Removes setup programs that the app fetched to update itself. They are not somebody's data.
pub fn drop_update(base: &Path) {
    let p = base.join("update");
    let folder = |p: &Path| fs::symlink_metadata(p).is_ok_and(|m| m.is_dir());
    if folder(base) && folder(&p) {
        let _ = fs::remove_dir_all(&p);
        // Only if nothing else is in it.
        let _ = fs::remove_dir(base);
    }
}

/// Deletes what the app keeps: `files`, `logs` and `lock`, and the folder itself if nothing else is in
/// it. Links are removed, and never followed.
pub fn delete_data(base: &Path) -> io::Result<()> {
    match fs::symlink_metadata(base) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e),
        Ok(m) if m.file_type().is_symlink() || !m.is_dir() => return Err(io::Error::new(ErrorKind::Other, "the data folder is a link")),
        Ok(_) => {}
    }
    for part in ["files", "logs"] {
        let p = base.join(part);
        match fs::symlink_metadata(&p) {
            Ok(m) if m.file_type().is_symlink() => patiently(|| fs::remove_dir(&p).or_else(|_| fs::remove_file(&p)))?,
            Ok(m) if m.is_dir() => patiently(|| gone(fs::remove_dir_all(&p)))?,
            Ok(_) => remove(&p)?,
            Err(_) => {}
        }
    }
    remove(&base.join("lock"))?;
    drop_update(base);
    let _ = fs::remove_dir(base);
    Ok(())
}

/// A title as a file name that Windows accepts.
pub fn file_name(title: &str) -> String {
    let clean: String = title.chars().map(|c| if c.is_control() || r#"\/:*?"<>|"#.contains(c) { ' ' } else { c }).collect();
    let mut short = String::new();
    for w in clean.split_whitespace() {
        if short.encode_utf16().count() + w.encode_utf16().count() >= 100 {
            break;
        }
        if !short.is_empty() {
            short.push(' ');
        }
        short += w;
    }
    let short = short.trim_matches(['.', ' ']);
    let stem = short.split('.').next().unwrap_or("").trim_end().to_ascii_uppercase();
    let device = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL") || (stem.chars().count() == 4 && (stem.starts_with("COM") || stem.starts_with("LPT")) && stem.ends_with(|c: char| c.is_numeric()));
    if short.is_empty() || device { format!("App {short}").trim_end().to_string() } else { short.to_string() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("recur-place-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }
    fn names(d: &Path) -> Vec<String> {
        let mut n: Vec<String> = fs::read_dir(d).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().to_string()).collect();
        n.sort();
        n
    }

    #[test]
    fn puts_and_replaces() {
        let d = folder("put").join("a/b");
        Swap::start(&d, &[("app.exe", b"one"), ("un.exe", b"u")]).unwrap().keep();
        assert_eq!(names(&d), ["app.exe", "un.exe"]);
        Swap::start(&d, &[("app.exe", b"two"), ("un.exe", b"v")]).unwrap().keep();
        assert_eq!(names(&d), ["app.exe", "un.exe"]);
        assert_eq!(fs::read(d.join("app.exe")).unwrap(), b"two");
    }

    #[test]
    fn goes_back() {
        let d = folder("back").join("app");
        drop(Swap::start(&d, &[("app.exe", b"one")]).unwrap());
        assert!(!d.exists(), "a first install that fails leaves nothing");
        Swap::start(&d, &[("app.exe", b"one")]).unwrap().keep();
        drop(Swap::start(&d, &[("app.exe", b"two"), ("new.exe", b"n")]).unwrap());
        assert_eq!(names(&d), ["app.exe"]);
        assert_eq!(fs::read(d.join("app.exe")).unwrap(), b"one");
    }

    #[test]
    fn a_file_that_cannot_be_replaced_changes_nothing() {
        let d = folder("stuck");
        Swap::start(&d, &[("app.exe", b"one")]).unwrap().keep();
        // A folder stands where the second file should go.
        fs::create_dir_all(d.join("un.exe/x")).unwrap();
        assert!(Swap::start(&d, &[("app.exe", b"two"), ("un.exe", b"v")]).is_err());
        assert_eq!(names(&d), ["app.exe", "un.exe"]);
        assert_eq!(fs::read(d.join("app.exe")).unwrap(), b"one");
    }

    #[test]
    fn repairs_an_interrupted_update() {
        let d = folder("cut");
        fs::write(d.join("app.exe"), "one").unwrap();
        fs::write(d.join("app.exe.recur-new"), "half").unwrap();
        fs::write(d.join("app.exe.recur-old"), "older").unwrap();
        Swap::start(&d, &[("app.exe", b"two")]).unwrap().keep();
        assert_eq!(names(&d), ["app.exe"]);
    }

    #[test]
    fn takes_only_its_own() {
        let d = folder("own");
        for f in ["app.exe", "app.exe.recur-old", "un.exe", "mine.txt"] {
            fs::write(d.join(f), "x").unwrap();
        }
        take_away(&d, &["app.exe", "un.exe", "never-there.exe"]).unwrap();
        assert_eq!(names(&d), ["mine.txt"]);
    }

    #[test]
    fn deletes_data_and_nothing_else() {
        let d = folder("data").join("my-app");
        fs::create_dir_all(d.join("files/deep")).unwrap();
        fs::create_dir_all(d.join("logs")).unwrap();
        fs::write(d.join("files/deep/a.json"), "x").unwrap();
        fs::create_dir_all(d.join("update")).unwrap();
        fs::write(d.join("update/setup-1.exe"), "x").unwrap();
        fs::write(d.join("lock"), "").unwrap();
        fs::write(d.join("not-ours.txt"), "x").unwrap();
        delete_data(&d).unwrap();
        assert_eq!(names(&d), ["not-ours.txt"]);
        fs::remove_file(d.join("not-ours.txt")).unwrap();
        fs::write(d.join("lock"), "").unwrap();
        delete_data(&d).unwrap();
        assert!(!d.exists());
        delete_data(&d).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn follows_no_links() {
        let d = folder("links");
        let (app, other) = (d.join("app"), d.join("other"));
        fs::create_dir_all(&app).unwrap();
        fs::create_dir_all(&other).unwrap();
        fs::write(other.join("precious"), "x").unwrap();
        std::os::unix::fs::symlink(&other, app.join("files")).unwrap();
        std::os::unix::fs::symlink(&other, app.join("update")).unwrap();
        delete_data(&app).unwrap();
        assert_eq!(names(&other), ["precious"]);
        assert_eq!(names(&app), ["update"]);
        std::os::unix::fs::symlink(&other, d.join("app2")).unwrap();
        assert!(delete_data(&d.join("app2")).is_err());
        assert!(Swap::start(&d.join("app2"), &[("a.exe", b"x")]).is_err());
        assert_eq!(names(&other), ["precious"]);
    }

    #[test]
    fn sees_that_data_is_open() {
        let d = folder("open");
        assert!(!data_in_use(&d));
        let f = File::create(d.join("lock")).unwrap();
        assert!(!data_in_use(&d));
        f.lock().unwrap();
        assert!(data_in_use(&d));
    }

    #[test]
    fn titles_as_file_names() {
        assert_eq!(file_name("สิ่งที่ต้องทำ"), "สิ่งที่ต้องทำ");
        assert_eq!(file_name("A/B: \"C\"?"), "A B C");
        assert_eq!(file_name("..\\..\\evil"), "evil");
        assert_eq!(file_name("  notes.  "), "notes");
        assert_eq!(file_name("con"), "App con");
        assert_eq!(file_name("COM1.x"), "App COM1.x");
        assert_eq!(file_name("???"), "App");
        assert!(file_name(&"word ".repeat(100)).chars().count() <= 100);
    }
}
