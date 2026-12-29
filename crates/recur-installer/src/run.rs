//! The setup program and the uninstaller themselves: ask, close the app, do the work, say what happened.
use crate::dialog::{self, Ask};
use crate::place::{self, Swap};
use crate::win::{self, Registry};
use crate::words::{Text, Trouble, Words};
use crate::{code, version, Packed, Product, UNINSTALLER};
use std::cmp::Ordering;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::mpsc::RecvTimeoutError;
use std::time::{Duration, Instant};

/// How long the app gets to finish saving. It gives itself 5 seconds.
const CLOSING: Duration = Duration::from_secs(12);
/// Work that is done sooner than this shows no window.
const QUICK: Duration = Duration::from_millis(500);

#[derive(Default)]
struct Options {
    silent: bool,
    close_app: bool,
    allow_older: bool,
    delete_data: bool,
    /// The app itself fetched this program and started it: the person has said yes in the app.
    from_app: bool,
    log: Option<PathBuf>,
}

fn options(setup: bool) -> Option<Options> {
    let mut o = Options::default();
    let mut args = std::env::args_os().skip(1);
    while let Some(a) = args.next() {
        match a.to_str() {
            Some("--silent" | "/S") => o.silent = true,
            Some("--close-app") => o.close_app = true,
            Some("--allow-older") if setup => o.allow_older = true,
            Some("--from-app") if setup => o.from_app = true,
            Some("--delete-data") if !setup => o.delete_data = true,
            Some("--log") => o.log = Some(args.next()?.into()),
            _ => return None,
        }
    }
    Some(o)
}

/// Why the program ends without having done its work.
struct Stop {
    code: i32,
    /// What to show. None if the person knows, because they said so.
    trouble: Option<Trouble>,
    detail: String,
}
impl Stop {
    fn quiet(code: i32, detail: &str) -> Stop {
        Stop { code, trouble: None, detail: detail.into() }
    }
    fn trouble(code: i32, t: Trouble) -> Stop {
        Stop { code, trouble: Some(t), detail: format!("{t:?}") }
    }
    /// What was going on, for whoever has to find out why.
    fn at(what: &'static str) -> impl Fn(std::io::Error) -> Stop {
        move |e| Stop { code: code::FAILED, trouble: Some(Trouble::from(&e)), detail: format!("{what}: {e}") }
    }
}

struct Job<'a> {
    p: &'a Product,
    o: Options,
    w: Words,
    title: String,
    /// Where the app goes, and where it keeps its data. Never read from the registry, where others can write.
    folder: PathBuf,
    data: PathBuf,
    programs: PathBuf,
    entry: Registry,
    /// What to open at the end.
    after: Option<PathBuf>,
    log: String,
}

fn job(p: &Product, setup: bool) -> Result<Job<'_>, i32> {
    win::only_system_libraries();
    let Some(o) = options(setup) else { return Err(code::BAD_OPTION) };
    let w = Words { thai: win::thai() };
    let title = if setup { w.title(p) } else { w.uninstall_title(p) };
    let (local, programs) = match (win::folder(&win::LOCAL_APP_DATA), win::folder(&win::PROGRAMS)) {
        (Ok(l), Ok(p)) => (l, p),
        _ => return Err(code::FAILED),
    };
    // A program cannot remove a folder that it stands in.
    let _ = std::env::set_current_dir(std::env::temp_dir());
    clean_temp();
    Ok(Job { p, o, w, title, folder: local.join("Programs").join(p.id), data: local.join(p.id), programs, entry: Registry::of(p.id), after: None, log: String::new() })
}

const LEFT_OVER: &str = "recur-uninstall-";

/// Uninstallers that ended here some time ago. One that still runs cannot be removed, which is fine.
fn clean_temp() {
    for e in std::fs::read_dir(std::env::temp_dir()).into_iter().flatten().flatten() {
        let n = e.file_name().to_string_lossy().to_string();
        if n.starts_with(LEFT_OVER) && n.ends_with(".exe") {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

impl Job<'_> {
    fn note(&mut self, s: impl std::fmt::Display) {
        let _ = writeln!(self.log, "{s}");
    }
    fn ask(&self, text: &Text, buttons: &[String], warn: bool) -> usize {
        dialog::show(&Ask { title: &self.title, text, buttons, tick: None, warn }).0
    }

    fn finish(mut self, r: Result<(), Stop>, changed: bool) -> i32 {
        let code = match r {
            Ok(()) => code::DONE,
            Err(s) => {
                self.note(format!("stopped, code {}: {}", s.code, s.detail));
                if let (Some(t), false) = (s.trouble, self.o.silent) {
                    let (big, mut small) = self.w.trouble(&t);
                    for more in [(!changed).then(|| self.w.unchanged()), (t == Trouble::Other).then_some(s.detail)].into_iter().flatten() {
                        if !small.is_empty() {
                            small.push_str("\n\n");
                        }
                        small += &more;
                    }
                    self.ask(&(big, small), &[self.w.close()], true);
                }
                s.code
            }
        };
        if let Some(exe) = self.after.take() {
            if let Err(e) = std::process::Command::new(&exe).current_dir(&self.folder).spawn() {
                // Installed all the same. Windows itself says it when it blocks a program.
                self.note(format!("could not open the app: {e}"));
            }
        }
        if let Some(l) = &self.o.log {
            let _ = std::fs::write(l, format!("{}code {code}\n", self.log));
        }
        code
    }

    /// Closes the app the way its X does, after asking. Never stops it by force.
    fn close_app(&mut self, exe: &Path) -> Result<(), Stop> {
        if win::running(exe).is_empty() {
            return Ok(());
        }
        self.note("the app is open");
        let still = || Stop::quiet(code::APP_OPEN, "the app is still open");
        if self.o.silent && !self.o.close_app && !self.o.from_app {
            return Err(still());
        }
        if !self.o.silent && !self.o.from_app && self.ask(&self.w.app_open(self.p), &[self.w.close_app(), self.w.cancel()], false) != 0 {
            return Err(Stop::quiet(code::CANCELLED, "cancelled while the app was open"));
        }
        let mut asked = Vec::new();
        loop {
            let until = Instant::now() + CLOSING;
            let mut open = true;
            let mut look = || {
                let pids = win::running(exe);
                win::ask_to_close(&pids, &mut asked);
                open = !pids.is_empty();
                !open || Instant::now() > until
            };
            if self.o.silent {
                while !look() {
                    std::thread::sleep(Duration::from_millis(100));
                }
            } else if !look() && !dialog::wait(&self.title, &self.w.closing(self.p), self.w.cancel(), true, &mut look) {
                return Err(Stop::quiet(code::CANCELLED, "cancelled while waiting for the app"));
            }
            if !open {
                self.note("the app closed");
                return Ok(());
            }
            if self.o.silent {
                return Err(still());
            }
            if self.ask(&self.w.still_open(self.p), &[self.w.retry(), self.w.cancel()], true) != 0 {
                return Err(Stop::quiet(code::CANCELLED, "the app did not close"));
            }
        }
    }

    /// Does the work on the side, and shows that it goes on if it takes long.
    fn busy<T: Send>(&self, f: impl FnOnce() -> T + Send) -> T {
        std::thread::scope(|s| {
            let (tx, rx) = std::sync::mpsc::channel();
            s.spawn(move || tx.send(f()));
            let mut got = match rx.recv_timeout(QUICK) {
                Err(RecvTimeoutError::Timeout) => None,
                r => return r.unwrap(),
            };
            if !self.o.silent {
                dialog::wait(&self.title, &self.w.working(), self.w.please_wait(), false, &mut || {
                    got = got.take().or_else(|| rx.try_recv().ok());
                    got.is_some()
                });
            }
            got.unwrap_or_else(|| rx.recv().unwrap())
        })
    }

    /// The shortcut that this app made, if it did. The path comes from the registry, so check that it can only
    /// be a shortcut in the Start menu.
    fn own_link(&self) -> Option<PathBuf> {
        let l = PathBuf::from(self.entry.text("RecurShortcut")?);
        (l.parent() == Some(&self.programs) && l.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk"))).then_some(l)
    }
}

/// Runs as the setup program. Returns the code to end with.
pub fn setup(p: &Product, app: &Packed, uninstaller: &Packed) -> i32 {
    let mut j = match job(p, true) {
        Ok(j) => j,
        Err(c) => return c,
    };
    let r = j.setup(app, uninstaller);
    j.finish(r, false)
}

impl Job<'_> {
    fn setup(&mut self, app: &Packed, uninstaller: &Packed) -> Result<(), Stop> {
        let p = self.p;
        self.note(format!("setup of {} {}", p.id, p.version));
        if !win::alone(p.id) {
            return Err(Stop::trouble(code::BUSY, Trouble::Busy));
        }
        let there = self.entry.exists();
        if there && self.entry.text("RecurId").as_deref() != Some(p.id) {
            return Err(Stop::trouble(code::FAILED, Trouble::Taken));
        }
        let old = there.then(|| self.entry.text("DisplayVersion").unwrap_or_default());
        self.note(format!("installed now: {old:?}"));
        let order = old.as_deref().map(|o| version::compare(p.version, o));
        if order == Some(Ordering::Less) && self.o.silent && !self.o.allow_older {
            return Err(Stop::quiet(code::NEWER_THERE, "a newer version is installed"));
        }
        // An app only ever goes forward by itself. It is still open, and tells the person.
        if self.o.from_app && order != Some(Ordering::Greater) {
            return Err(Stop::quiet(code::NEWER_THERE, "this is not newer than what is installed"));
        }
        if !self.o.silent && !self.o.from_app {
            let (text, go) = match (order, &old) {
                (Some(Ordering::Greater), Some(o)) => (self.w.ask_update(p, o), self.w.update()),
                (Some(Ordering::Less), Some(o)) => (self.w.ask_older(p, o), self.w.older()),
                (Some(_), _) => (self.w.ask_again(p), self.w.again()),
                _ => (self.w.ask_install(p, app.size + uninstaller.size, &self.folder.display().to_string()), self.w.install()),
            };
            if self.ask(&text, &[go, self.w.cancel()], order == Some(Ordering::Less)) != 0 {
                return Err(Stop::quiet(code::CANCELLED, "cancelled"));
            }
        }

        let old_exe = self.entry.text("RecurExe").filter(|e| there && !e.contains(['/', '\\', ':']) && e.ends_with(".exe"));
        let exe = self.folder.join(p.exe);
        if let Some(o) = &old_exe {
            self.close_app(&self.folder.join(o))?;
        }
        self.close_app(&exe)?;

        let done = self.busy(|| self.put(app, uninstaller, old_exe.as_deref()));
        if self.o.from_app {
            // The app closed for this, so one of the two versions opens again.
            self.after = Some(match (&done, &old_exe) {
                (Err(_), Some(o)) => self.folder.join(o),
                _ => exe.clone(),
            });
        }
        let link = done?;
        self.note(format!("installed in {}, shortcut {}", self.folder.display(), link.display()));
        if !self.o.silent && !self.o.from_app && self.ask(&self.w.installed(p, order == Some(Ordering::Greater)), &[self.w.open_app(), self.w.close()], false) == 0 {
            self.after = Some(exe);
        }
        Ok(())
    }

    /// The change itself. Whatever goes wrong before its end, the old version is put back.
    fn put(&self, app: &Packed, uninstaller: &Packed, old_exe: Option<&str>) -> Result<PathBuf, Stop> {
        let p = self.p;
        let (Some(a), Some(u)) = (app.unpack(), uninstaller.unpack()) else { return Err(Stop::trouble(code::FAILED, Trouble::Damaged)) };
        let swap = Swap::start(&self.folder, &[(p.exe, &a), (UNINSTALLER, &u)]).map_err(Stop::at("files"))?;

        let before = self.own_link();
        let mut link = self.programs.join(format!("{}.lnk", place::file_name(p.name)));
        // Another program may have a shortcut of that name.
        if link.exists() && before.as_deref().is_none_or(|b| !same(b, &link)) {
            link = self.programs.join(format!("{} ({}).lnk", place::file_name(p.name), p.id));
        }
        let new_link = !link.exists();
        let exe = self.folder.join(p.exe);
        let written = std::fs::create_dir_all(&self.programs).and_then(|()| win::shortcut(&link, &exe)).map_err(Stop::at("shortcut")).and_then(|()| {
            let q = |f: &Path| format!("\"{}\"", f.display());
            let un = q(&self.folder.join(UNINSTALLER));
            self.entry
                .write(
                    &[
                        ("RecurId", p.id),
                        ("RecurExe", p.exe),
                        ("RecurShortcut", &link.to_string_lossy()),
                        ("DisplayName", p.name),
                        ("DisplayIcon", &format!("{},0", exe.display())),
                        ("Publisher", p.publisher),
                        ("InstallLocation", &self.folder.to_string_lossy()),
                        ("InstallDate", &win::today()),
                        ("UninstallString", &un),
                        ("QuietUninstallString", &format!("{un} --silent")),
                        // Last, so that a half-written entry still shows the version that is really there.
                        ("DisplayVersion", p.version),
                    ],
                    &[("EstimatedSize", ((a.len() + u.len()) / 1024) as u32), ("NoModify", 1), ("NoRepair", 1)],
                )
                .map_err(Stop::at("registry"))
        });
        if let Err(e) = written {
            if new_link {
                let _ = place::remove(&link);
            }
            if before.is_none() {
                let _ = self.entry.delete();
            }
            return Err(e);
        }
        swap.keep();
        win::tell_shell(&link, true);
        // The app got another name since the last version.
        if let Some(b) = before.filter(|b| !same(b, &link)) {
            let _ = place::remove(&b);
            win::tell_shell(&b, false);
        }
        if let Some(o) = old_exe.filter(|o| !o.eq_ignore_ascii_case(p.exe) && !o.eq_ignore_ascii_case(UNINSTALLER)) {
            let _ = place::take_away(&self.folder, &[o]);
        }
        Ok(link)
    }
}

/// Windows does not tell capital letters apart in file names.
fn same(a: &Path, b: &Path) -> bool {
    a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase()
}

/// Runs as the uninstaller. Returns the code to end with.
pub fn uninstall(p: &Product) -> i32 {
    let mut j = match job(p, false) {
        Ok(j) => j,
        Err(c) => return c,
    };
    let mut changed = false;
    let r = j.uninstall(&mut changed);
    j.finish(r, changed)
}

impl Job<'_> {
    fn uninstall(&mut self, changed: &mut bool) -> Result<(), Stop> {
        let p = self.p;
        self.note(format!("uninstall of {} {}", p.id, p.version));
        if !win::alone(p.id) {
            return Err(Stop::trouble(code::BUSY, Trouble::Busy));
        }
        if !self.o.silent {
            let tick = self.w.also_data();
            let text = self.w.ask_uninstall(p);
            let (b, ticked) = dialog::show(&Ask { title: &self.title, text: &text, buttons: &[self.w.uninstall(), self.w.cancel()], tick: self.data.exists().then_some(&tick), warn: false });
            if b != 0 {
                return Err(Stop::quiet(code::CANCELLED, "cancelled"));
            }
            self.o.delete_data = ticked;
        }
        let exe = self.folder.join(p.exe);
        self.close_app(&exe)?;
        // A copy that was started from somewhere else, and would lose its data under its feet.
        if self.o.delete_data && place::data_in_use(&self.data) {
            return Err(Stop::trouble(code::APP_OPEN, Trouble::DataOpen));
        }

        place::take_away(&self.folder, &[p.exe]).map_err(Stop::at("program"))?;
        *changed = true;
        place::drop_update(&self.data);
        if self.o.delete_data {
            place::delete_data(&self.data).map_err(Stop::at("data"))?;
            self.note("data deleted");
        }
        if let Some(l) = self.own_link() {
            place::remove(&l).map_err(Stop::at("shortcut"))?;
            win::tell_shell(&l, false);
        }
        self.leave();
        // Last: as long as the entry is there, people can try again from the list of installed apps.
        self.entry.delete().map_err(Stop::at("registry"))?;
        self.note("uninstalled");
        if !self.o.silent {
            let left = self.data.exists().then(|| self.data.display().to_string());
            self.ask(&self.w.uninstalled(p, left.as_deref()), &[self.w.close()], false);
        }
        Ok(())
    }

    /// A program cannot delete itself while it runs, but it can move. It goes to the folder for
    /// temporary files, where Windows, or the next setup, clears it away.
    fn leave(&mut self) {
        let me = self.folder.join(UNINSTALLER);
        let name = format!("{LEFT_OVER}{}.exe", std::process::id());
        let temp = self.data.parent().map(|l| l.join("Temp"));
        let moved = [Some(std::env::temp_dir()), temp].into_iter().flatten().any(|t| std::fs::rename(&me, t.join(&name)).is_ok());
        let _ = place::take_away(&self.folder, if moved { &[UNINSTALLER] } else { &[] });
        match std::fs::remove_dir(&self.folder) {
            Ok(()) => self.note("folder removed"),
            Err(e) => self.note(format!("the folder stays, moved {moved}: {e}")),
        }
    }
}
