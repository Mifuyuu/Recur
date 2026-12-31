//! Runs commands beside the window's own thread. Files are handled one after another in the order
//! they were asked for; native commands of the app run a few at a time. Everything has a limit.
use crate::dialog::{self, Ask, Mode};
use crate::files::{self, Files, Info};
pub use crate::files::Parse;
use crate::picks::Picks;
#[cfg(feature = "network")]
use crate::net;
#[cfg(feature = "pictures")]
use crate::pictures::{self, Found, Shelf, Source};
#[cfg(feature = "update")]
use crate::{update::{self, Offer}, Update};
use crate::{log, name, Failure};
use std::any::Any;
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::marker::PhantomData;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::io::Read;
use std::path::PathBuf;
use std::process::Child;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime};

/// File commands and native commands that may be under way at once, waiting ones included.
pub const FILES_WAITING: usize = 256;
pub const WORK_WAITING: usize = 64;
/// Native commands that run at the same time.
pub const WORK_RUNNING: usize = 2;
/// Events of one task that the window has not taken yet. After that the task has to wait.
pub const EVENTS_WAITING: usize = 64;
/// Text waiting to be written, all files together.
const BYTES_WAITING: usize = 32 << 20;
/// Lines waiting for the log.
const LINES_WAITING: usize = 200;
/// Threads leave when there was nothing to do for this long.
const IDLE: Duration = Duration::from_secs(5);

/// What native commands take, give and send.
pub trait Plain: Send + 'static {
    /// Bytes it holds, roughly.
    fn weight(&self) -> usize;
}
macro_rules! plain { ($($t:ty: $n:expr),*) => { $(impl Plain for $t { fn weight(&self) -> usize { $n } })* } }
plain!(f64: 8, bool: 1, (): 0);
impl Plain for String {
    fn weight(&self) -> usize {
        self.len() + 24
    }
}
impl<T: Plain> Plain for Vec<T> {
    fn weight(&self) -> usize {
        self.iter().map(T::weight).sum::<usize>() + 24
    }
}
impl<T: Plain> Plain for Option<T> {
    fn weight(&self) -> usize {
        self.as_ref().map_or(1, T::weight)
    }
}

/// A value for the window, made on another thread.
pub struct Fresh<T>(T);
// SAFETY: `new` demands that nothing else shares any part of the value, so moving all of it at once
// to another thread cannot be noticed.
unsafe impl<T> Send for Fresh<T> {}
impl<T: 'static> Fresh<T> {
    /// # Safety
    /// The value must be newly made, with no other holder of any `Rc` inside it.
    pub unsafe fn new(v: T) -> Box<dyn Any + Send> {
        Box::new(Fresh(v))
    }
    pub fn open(b: Box<dyn Any + Send>) -> Option<T> {
        b.downcast::<Fresh<T>>().ok().map(|f| f.0)
    }
}

pub enum FileOp {
    Read { name: String, parse: Option<Parse> },
    Write { name: String, text: String, data: bool },
    Delete { name: String },
    List,
}

/// What the thread for files has to do.
enum Op {
    Own(FileOp),
    /// A file that was chosen just now.
    Open(PathBuf),
    /// Several files chosen at once.
    OpenMany(Vec<PathBuf>),
    /// A folder chosen just now.
    OpenFolder(PathBuf),
    /// Lists files inside a previously chosen folder.
    ListFolder(u64),
    /// Opens one file inside a previously chosen folder.
    OpenInFolder { folder: u64, name: String },
    SaveAs(PathBuf, String),
    /// One that was chosen before.
    Save { file: u64, text: String, overwrite: bool },
    /// A picture that was chosen just now.
    #[cfg(feature = "pictures")]
    OpenImage(PathBuf),
    /// Looks at a picture that somebody chose, or that is in the app's folder.
    #[cfg(feature = "pictures")]
    Look(String),
    /// Copies a picture into the app's folder.
    #[cfg(feature = "pictures")]
    Keep(u64, String),
    /// Opens a validated web URL in the user's browser.
    OpenUrl(String),
}
impl Op {
    fn writes(&self) -> bool {
        #[cfg(feature = "pictures")]
        if matches!(self, Op::OpenImage(_) | Op::Look(_)) {
            return false;
        }
        !matches!(
            self,
            Op::Own(FileOp::Read { .. } | FileOp::List)
                | Op::Open(_)
                | Op::OpenMany(_)
                | Op::OpenFolder(_)
                | Op::ListFolder(_)
                | Op::OpenInFolder { .. }
                | Op::OpenUrl(_)
        )
    }
    /// Bytes that wait to be written.
    fn size(&self) -> usize {
        match self { Op::Own(FileOp::Write { text, .. }) | Op::SaveAs(_, text) | Op::Save { text, .. } => text.len(), _ => 0 }
    }
}

/// Answers in place of the system's window, for tests. Empty means cancelled.
pub type Chooser = Box<dyn Fn(&Ask) -> Vec<PathBuf> + Send + Sync>;
/// Handles `openUrl` in place of the system browser, for tests.
pub type UrlOpener = Box<dyn Fn(&str) -> Result<(), Failure> + Send + Sync>;

pub enum Answer {
    /// A chosen file: its number, its name, and the text if it was opened.
    Chosen(u64, String, String),
    /// Several chosen files: `(id, name, text)` for each.
    ChosenMany(Vec<(u64, String, String)>),
    /// A chosen folder: its handle number and sanitized name.
    ChosenFolder(u64, String),
    Text(String, Info),
    Value(Box<dyn Any + Send>, Info),
    Names(Vec<String>),
    /// What a server sent, as text or read into a value.
    #[cfg(feature = "network")]
    Fetched(Result<Box<dyn Any + Send>, String>, net::Reply),
    /// A picture that can be shown now.
    #[cfg(feature = "pictures")]
    Picture(Found),
    /// A picture that somebody chose, and its name.
    #[cfg(feature = "pictures")]
    ChosenPicture(Found, String),
    /// The newest version, and whether it is newer than this one.
    #[cfg(feature = "update")]
    Offered(Offer, bool),
    Done,
}

/// What the window gets to hear about a task.
pub enum Note {
    Event(Box<dyn Any + Send>),
    /// Always the last one, and there is always one.
    End(Result<Answer, Failure>),
}

/// Which limit a task counts for.
#[derive(Clone, Copy, PartialEq)]
enum Kind { File, Work, #[cfg(feature = "network")] Net }

#[cfg(feature = "network")]
struct NetJob {
    id: u64,
    address: net::address::Address,
    want: Want,
    until: Instant,
    stop: Arc<net::Stop>,
}
/// What is done with an answer.
#[cfg(feature = "network")]
enum Want {
    Text(net::Request, Option<Parse>),
    /// With its address as the app wrote it.
    #[cfg(feature = "pictures")]
    Picture(String),
    /// Only look, or go on and install it.
    #[cfg(feature = "update")]
    Update(&'static Update, bool),
}

type Work = Box<dyn FnOnce(&Core) -> Result<Box<dyn Any + Send>, Failure> + Send>;

struct FileJob {
    /// More than one when a newer save took the place of one that had not started.
    ids: Vec<u64>,
    op: Op,
}

#[derive(Default)]
struct State {
    last: u64,
    files: VecDeque<FileJob>,
    bytes: usize,
    work: VecDeque<(u64, &'static str, Work)>,
    /// Tasks under way, with the switch that cancels them.
    tasks: HashMap<u64, (Arc<AtomicBool>, Kind)>,
    #[cfg(feature = "network")]
    net: VecDeque<NetJob>,
    /// Requests that run, with what ends them.
    #[cfg(feature = "network")]
    net_running: Vec<(u64, Arc<net::Stop>)>,
    #[cfg(feature = "network")]
    net_threads: usize,
    #[cfg(feature = "reroute")]
    routes: Vec<(String, String)>,
    running: Vec<(u64, &'static str)>,
    file_thread: bool,
    file_busy: bool,
    logging: bool,
    work_threads: usize,
    out: VecDeque<(u64, Note)>,
    /// Newest event of each task that only cares about the newest.
    latest: BTreeMap<u64, Box<dyn Any + Send>>,
    unread: HashMap<u64, usize>,
    lines: Vec<String>,
    lines_lost: usize,
    failed_writes: u64,
    /// The task that has the window for choosing a file open, and the program that shows it.
    choosing: Option<(u64, Option<Child>)>,
    #[cfg(feature = "update")]
    updating: bool,
    closing: bool,
}

impl State {
    /// Takes the system's window away. Its thread notices and ends the task.
    fn stop_choosing(&mut self) {
        if let Some((_, Some(c))) = &mut self.choosing {
            let _ = c.kill();
        }
    }
    /// Requests end at once; nobody waits for them.
    fn stop_network(&mut self) {
        #[cfg(feature = "network")]
        {
            self.net.clear();
            self.net_running.iter().for_each(|n| n.1.stop());
        }
    }
}

struct Shared {
    state: Mutex<State>,
    /// Something to do; something was taken; something ended.
    job: Condvar,
    room: Condvar,
    quiet: Condvar,
    files: Mutex<Option<Files>>,
    picks: Mutex<Picks>,
    #[cfg(feature = "pictures")]
    shelf: Mutex<Shelf>,
    /// Folder of the app, for setup programs on their way.
    #[cfg(feature = "update")]
    base: Option<PathBuf>,
    chooser: Mutex<Option<Chooser>>,
    url_opener: Mutex<Option<UrlOpener>>,
    logs: Option<PathBuf>,
    limit: usize,
    #[cfg(feature = "network")]
    net_limit: usize,
    #[cfg(feature = "network")]
    permissions: &'static [&'static str],
    woken: AtomicBool,
    wake: Mutex<Option<Box<dyn Fn() + Send>>>,
}
impl Shared {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
    fn wake(&self) {
        // One call is enough until the window has looked.
        if !self.woken.swap(true, SeqCst) {
            if let Some(w) = &*self.wake.lock().unwrap_or_else(|e| e.into_inner()) {
                w();
            }
        }
    }
    /// Makes sure that somebody does what is in the queue.
    fn file_thread(self: &Arc<Self>, s: &mut State) {
        if s.file_thread {
            self.job.notify_all();
            return;
        }
        let shared = self.clone();
        s.file_thread = std::thread::Builder::new().name("files".into()).stack_size(512 * 1024).spawn(move || file_loop(&shared)).is_ok();
        if !s.file_thread {
            for j in std::mem::take(&mut s.files) {
                for id in j.ids {
                    s.tasks.remove(&id);
                    self.end(s, id, Err(Failure::known("unavailable").detail("no thread")));
                }
            }
            s.bytes = 0;
            self.wake();
        }
    }
    /// Has the lines written that were added to the log.
    #[cfg(feature = "network")]
    fn log_soon(self: &Arc<Self>, s: &mut State) {
        if self.logs.is_some() && !s.lines.is_empty() {
            self.file_thread(s);
        }
    }
    fn end(&self, s: &mut State, id: u64, r: Result<Answer, Failure>) {
        s.out.push_back((id, Note::End(r)));
    }
}

pub struct Setup<'a> {
    pub id: &'a str,
    pub permissions: &'static [&'static str],
    /// Most bytes in one file, one input and one result.
    pub limit: usize,
    /// Most bytes in one answer from the network.
    pub net_limit: usize,
    /// Encrypt the app's own files.
    pub encrypt: bool,
    /// Instead of the system's folder for data, for tests.
    pub data: Option<PathBuf>,
}

pub struct Engine {
    shared: Arc<Shared>,
    permissions: &'static [&'static str],
}

impl Drop for Engine {
    /// Without `close`: nobody listens any more, so threads end as soon as saves are done.
    fn drop(&mut self) {
        let mut s = self.shared.lock();
        s.closing = true;
        s.work.clear();
        s.tasks.values().for_each(|t| t.0.store(true, SeqCst));
        s.stop_choosing();
        s.stop_network();
        drop(s);
        self.shared.job.notify_all();
        self.shared.room.notify_all();
    }
}

/// What was still going on when the app had to go.
#[derive(Debug, Default, PartialEq)]
pub struct Left {
    pub writes: usize,
    pub tasks: Vec<&'static str>,
}

impl Engine {
    pub fn new(s: Setup) -> Engine {
        let base = name::check_id(s.id).then(|| s.data.or_else(files::data_folder).map(|d| d.join(s.id))).flatten();
        let writes = s.permissions.contains(&"files:write");
        Engine {
            shared: Arc::new(Shared {
                state: Mutex::default(), job: Condvar::new(), room: Condvar::new(), quiet: Condvar::new(),
                logs: base.as_ref().map(|b| b.join("logs")),
                picks: Mutex::default(), chooser: Mutex::new(None), url_opener: Mutex::new(None),
                #[cfg(feature = "pictures")]
                shelf: Mutex::default(),
                #[cfg(feature = "update")]
                base: base.clone(),
                files: Mutex::new(base.map(|b| Files::new(b, s.limit, writes, s.encrypt))),
                limit: s.limit,
                #[cfg(feature = "network")]
                net_limit: s.net_limit,
                #[cfg(feature = "network")]
                permissions: s.permissions,
                woken: AtomicBool::new(false), wake: Mutex::new(None),
            }),
            permissions: s.permissions,
        }
    }

    /// Called, from any thread, when there is something for `poll`.
    pub fn set_wake(&self, f: impl Fn() + Send + 'static) {
        *self.shared.wake.lock().unwrap_or_else(|e| e.into_inner()) = Some(Box::new(f));
        if self.shared.woken.load(SeqCst) {
            self.shared.woken.store(false, SeqCst);
            self.shared.wake();
        }
    }

    /// Answers without doing anything. The answer still arrives through `poll`, like every other.
    fn refuse(&self, mut s: MutexGuard<State>, what: &str, f: Failure) -> u64 {
        s.last += 1;
        let id = s.last;
        let line = format!("refused {what}: {} {}", f.code, f.detail);
        self.shared.end(&mut s, id, Err(f));
        drop(s);
        self.log("warn", line.trim_end());
        self.shared.wake();
        id
    }
    fn allowed(&self, p: &str) -> bool {
        self.permissions.contains(&p)
    }
    /// Whether this app declared `p` in `permissions`.
    pub fn allows(&self, p: &str) -> bool {
        self.allowed(p)
    }

    pub fn file(&self, op: FileOp) -> u64 {
        let (what, name, right) = match &op {
            FileOp::Read { name, .. } => ("read", Some(name), "files:read"),
            FileOp::Write { name, .. } => ("write", Some(name), "files:write"),
            FileOp::Delete { name } => ("delete", Some(name), "files:write"),
            FileOp::List => ("list", None, "files:read"),
        };
        let mut s = self.shared.lock();
        if !self.allowed(right) {
            return self.refuse(s, what, Failure::known("denied").detail(format!("needs {right}")));
        }
        if let Some(Err(f)) = name.map(|n| name::check(n)) {
            return self.refuse(s, what, f);
        }
        if s.closing {
            return self.refuse(s, what, Failure::known("closing"));
        }
        if self.shared.files.try_lock().is_ok_and(|f| f.is_none()) {
            return self.refuse(s, what, Failure::known("unavailable"));
        }
        let size = if let FileOp::Write { text, .. } = &op { text.len() } else { 0 };
        if size > self.shared.limit {
            return self.refuse(s, what, Failure::known("too_large"));
        }
        // Only the newest version of a file matters while the older one has not been started.
        if let FileOp::Write { name, text, data } = &op {
            let same = |j: &&mut FileJob| matches!(&j.op, Op::Own(FileOp::Read { name: n, .. } | FileOp::Write { name: n, .. } | FileOp::Delete { name: n }) if n == name);
            if let Some(j) = s.files.iter_mut().rev().find(same) {
                if let Op::Own(FileOp::Write { text: t, data: d, .. }) = &mut j.op {
                    let was = t.len();
                    *t = text.clone();
                    *d = *data;
                    // Nobody waits for the disk this long without wanting to know.
                    let late = (j.ids.len() >= EVENTS_WAITING).then(|| j.ids.remove(0));
                    s.last += 1;
                    let id = s.last;
                    s.files.iter_mut().rev().find(same).unwrap().ids.push(id);
                    s.bytes = s.bytes + size - was;
                    s.tasks.insert(id, (Arc::default(), Kind::File));
                    if let Some(l) = late {
                        s.tasks.remove(&l);
                        self.shared.end(&mut s, l, Err(Failure::known("busy")));
                        drop(s);
                        self.shared.wake();
                    }
                    return id;
                }
            }
        }
        self.queue(s, what, Op::Own(op))
    }

    fn queue(&self, mut s: MutexGuard<State>, what: &str, op: Op) -> u64 {
        if s.tasks.values().filter(|t| t.1 == Kind::File).count() >= FILES_WAITING || s.bytes + op.size() > BYTES_WAITING {
            return self.refuse(s, what, Failure::known("busy"));
        }
        s.last += 1;
        let id = s.last;
        s.bytes += op.size();
        s.tasks.insert(id, (Arc::default(), Kind::File));
        s.files.push_back(FileJob { ids: vec![id], op });
        self.shared.file_thread(&mut s);
        id
    }

    /// Lets somebody choose a file in the system's own window, and then opens it, or saves `text` there.
    /// That one file is all the app gets.
    pub fn choose(&self, ask: Ask, text: String) -> u64 {
        self.choose_for(ask, text, false)
    }
    fn choose_for(&self, ask: Ask, text: String, image: bool) -> u64 {
        let mut s = self.shared.lock();
        let (what, right) = match ask.mode {
            Mode::Save => ("save as", "dialog:save"),
            Mode::Folder => ("open folder", "dialog:open"),
            Mode::OpenMany => ("open files", "dialog:open"),
            Mode::Open => ("open", "dialog:open"),
        };
        if !self.allowed(right) {
            return self.refuse(s, what, Failure::known("denied").detail(format!("needs {right}")));
        }
        if s.closing {
            return self.refuse(s, what, Failure::known("closing"));
        }
        if ask.mode == Mode::Save && !name::check(&ask.name).is_ok_and(|p| p.len() == 1) {
            return self.refuse(s, what, Failure::known("bad_name").detail("suggested name"));
        }
        if text.len() > self.shared.limit {
            return self.refuse(s, what, Failure::known("too_large"));
        }
        if s.choosing.is_some() {
            return self.refuse(s, what, Failure::known("dialog_open"));
        }
        s.last += 1;
        let id = s.last;
        s.tasks.insert(id, (Arc::default(), Kind::File));
        s.choosing = Some((id, None));
        let shared = self.shared.clone();
        if std::thread::Builder::new().name("choose".into()).stack_size(256 * 1024).spawn(move || choose_file(&shared, id, ask, text, image)).is_err() {
            s.choosing = None;
            s.tasks.remove(&id);
            self.shared.end(&mut s, id, Err(Failure::known("no_dialog").detail("no thread")));
            self.shared.wake();
        }
        id
    }

    /// Lists files inside a folder that was chosen before.
    pub fn list_folder(&self, folder: u64) -> u64 {
        let s = self.shared.lock();
        if !self.allowed("dialog:open") {
            return self.refuse(s, "list folder", Failure::known("denied").detail("needs dialog:open"));
        }
        if s.closing {
            return self.refuse(s, "list folder", Failure::known("closing"));
        }
        self.queue(s, "list folder", Op::ListFolder(folder))
    }

    /// Opens one text file inside a folder that was chosen before, granting a file handle for it.
    pub fn open_in_folder(&self, folder: u64, name: String) -> u64 {
        let s = self.shared.lock();
        if !self.allowed("dialog:open") {
            return self.refuse(s, "read folder file", Failure::known("denied").detail("needs dialog:open"));
        }
        if s.closing {
            return self.refuse(s, "read folder file", Failure::known("closing"));
        }
        if let Err(e) = name::check_there(&name) {
            return self.refuse(s, "read folder file", e);
        }
        self.queue(s, "read folder file", Op::OpenInFolder { folder, name })
    }

    /// Saves to a file that was chosen before. Unless `overwrite`, only if nobody else has changed it.
    pub fn save(&self, file: u64, text: String, overwrite: bool) -> u64 {
        let s = self.shared.lock();
        if !self.allowed("dialog:save") {
            return self.refuse(s, "save", Failure::known("denied").detail("needs dialog:save"));
        }
        if s.closing {
            return self.refuse(s, "save", Failure::known("closing"));
        }
        if text.len() > self.shared.limit {
            return self.refuse(s, "save", Failure::known("too_large"));
        }
        self.queue(s, "save", Op::Save { file, text, overwrite })
    }

    /// Answers in place of the system's window, for tests.
    pub fn set_chooser(&self, f: Chooser) {
        *self.shared.chooser.lock().unwrap_or_else(|e| e.into_inner()) = Some(f);
    }

    /// Handles `openUrl` in place of the system browser, for tests.
    pub fn set_url_opener(&self, f: UrlOpener) {
        *self.shared.url_opener.lock().unwrap_or_else(|e| e.into_inner()) = Some(f);
    }

    /// Opens a validated `https://` or local `http://` link in the user's browser if declared in `permissions`.
    pub fn open_url(&self, url: String) -> u64 {
        let s = self.shared.lock();
        if !self.permissions.iter().any(|p| p.starts_with("open:")) {
            return self.refuse(s, "openUrl", Failure::known("denied").detail("needs open:<address>"));
        }
        let Some((origin, normalized)) = crate::open::parse(&url) else {
            return self.refuse(s, "openUrl", Failure::known("bad_address"));
        };
        if !self.permissions.iter().any(|p| p.strip_prefix("open:") == Some(origin.as_str())) {
            return self.refuse(s, "openUrl", Failure::known("denied").detail("the address is not one the app declared"));
        }
        if s.closing {
            return self.refuse(s, "openUrl", Failure::known("closing"));
        }
        self.queue(s, "openUrl", Op::OpenUrl(normalized))
    }


    /// Asks a server. The answer is text, or what `parse` makes of it.
    #[cfg(feature = "network")]
    pub fn fetch(&self, mut request: net::Request, parse: Option<Parse>) -> u64 {
        let s = self.shared.lock();
        let address = match net::check(self.permissions, &request, self.shared.net_limit) {
            Ok(a) => a,
            Err(f) => return self.refuse(s, "request", f),
        };
        request.time = request.time.min(net::LONGEST_TIME);
        let time = request.time;
        self.go_and_ask(s, address, Want::Text(request, parse), time)
    }

    #[cfg(feature = "network")]
    fn go_and_ask(&self, mut s: MutexGuard<State>, address: net::address::Address, want: Want, time: Duration) -> u64 {
        if s.closing {
            return self.refuse(s, "request", Failure::known("closing"));
        }
        if s.tasks.values().filter(|t| t.1 == Kind::Net).count() >= net::WAITING {
            return self.refuse(s, "request", Failure::known("busy"));
        }
        s.last += 1;
        let id = s.last;
        s.tasks.insert(id, (Arc::default(), Kind::Net));
        // Waiting in the queue counts too: it is the person who waits.
        let until = Instant::now() + time;
        #[cfg(feature = "update")]
        {
            s.updating |= matches!(want, Want::Update(_, true));
        }
        s.net.push_back(NetJob { id, address, want, until, stop: Arc::default() });
        if s.net_threads < net::RUNNING && s.net_threads < s.net_running.len() + s.net.len() {
            let shared = self.shared.clone();
            if std::thread::Builder::new().name("network".into()).stack_size(512 * 1024).spawn(move || net_loop(&shared)).is_ok() {
                s.net_threads += 1;
            } else if s.net_threads == 0 {
                s.net.pop_back();
                s.tasks.remove(&id);
                self.shared.end(&mut s, id, Err(Failure::known("no_connection").detail("no thread")));
                self.shared.wake();
            }
        }
        self.shared.job.notify_all();
        id
    }

    /// Gets a picture ready to be shown: from the web, chosen before (`picked:3`), or from the app's own
    /// folder (`app:photos/1.jpg`).
    #[cfg(feature = "pictures")]
    pub fn picture(&self, src: &str) -> u64 {
        let s = self.shared.lock();
        let own = src.strip_prefix(pictures::OWN);
        if own.is_none() && !src.starts_with(pictures::PICKED) {
            #[cfg(feature = "network")]
            {
                let r = net::Request { method: "GET", address: src.into(), headers: Vec::new(), body: None, time: net::USUAL_TIME };
                let came = self.shared.shelf.lock().unwrap_or_else(|e| e.into_inner()).find_web(src);
                if let Some(f) = came {
                    let mut s = s;
                    s.last += 1;
                    let id = s.last;
                    self.shared.end(&mut s, id, f.map(Answer::Picture));
                    drop(s);
                    self.shared.wake();
                    return id;
                }
                return match net::check(self.permissions, &r, 0) {
                    Ok(a) => self.go_and_ask(s, a, Want::Picture(src.into()), net::USUAL_TIME),
                    Err(f) => self.refuse(s, "picture", f),
                };
            }
            #[cfg(not(feature = "network"))]
            return self.refuse(s, "picture", Failure::known("denied").detail("needs network:<address>"));
        }
        if let Some(n) = own {
            if !self.allowed("files:read") {
                return self.refuse(s, "picture", Failure::known("denied").detail("needs files:read"));
            }
            if let Err(f) = name::check(n) {
                return self.refuse(s, "picture", f);
            }
        }
        if s.closing {
            return self.refuse(s, "picture", Failure::known("closing"));
        }
        self.queue(s, "picture", Op::Look(src.into()))
    }
    /// Lets somebody choose a picture in the system's own window.
    #[cfg(feature = "pictures")]
    pub fn choose_picture(&self, owner: isize) -> u64 {
        self.choose_for(Ask { mode: Mode::Open, name: String::new(), types: pictures::TYPES.to_vec(), owner }, String::new(), true)
    }
    /// Copies a picture that can be shown into the app's folder, where it stays.
    #[cfg(feature = "pictures")]
    pub fn keep_picture(&self, id: u64, name: String) -> u64 {
        let s = self.shared.lock();
        if !self.allowed("files:write") {
            return self.refuse(s, "keep", Failure::known("denied").detail("needs files:write"));
        }
        if let Err(f) = name::check(&name) {
            return self.refuse(s, "keep", f);
        }
        if s.closing {
            return self.refuse(s, "keep", Failure::known("closing"));
        }
        self.queue(s, "keep", Op::Keep(id, name))
    }
    /// Opens pictures by their numbers, from any thread.
    #[cfg(feature = "pictures")]
    pub fn opener(&self) -> Opener {
        Opener(self.shared.clone())
    }

    /// Asks for the newest version. With `install`, gets it and starts its setup program, which closes the
    /// app. Tells how far it is on the way, from 0 to 1.
    #[cfg(feature = "update")]
    pub fn update(&self, u: &'static Update, install: bool) -> u64 {
        let s = self.shared.lock();
        let what = if install { "update" } else { "looking for an update" };
        let r = net::Request { method: "GET", address: u.address.into(), headers: Vec::new(), body: None, time: net::USUAL_TIME };
        let a = match net::check(u.places, &r, 0) {
            Ok(a) => a,
            Err(f) => return self.refuse(s, what, f),
        };
        if install {
            if !update::is_installed(u.id) {
                return self.refuse(s, what, Failure::known("not_installed"));
            }
            if s.updating {
                return self.refuse(s, what, Failure::known("busy"));
            }
        }
        // A setup program is large, and people may have a slow line.
        self.go_and_ask(s, a, Want::Update(u, install), if install { Duration::from_secs(3600) } else { net::USUAL_TIME })
    }
    /// Requests for the first address go to the second one, which has to be on this computer. The app's
    /// permissions and everything else stay as they are.
    #[cfg(feature = "reroute")]
    pub fn reroute(&self, from: &str, to: &str) {
        assert!(net::address::Address::parse(to).is_some_and(|a| a.is_here()));
        let mut s = self.shared.lock();
        s.routes.retain(|r| r.0 != from);
        s.routes.push((from.into(), to.into()));
    }

    /// Starts a native command. `name` is what the permission calls it.
    pub fn work<I: Plain, E: Plain, O: Plain>(
        &self, name: &'static str, input: I, run: fn(I, &Job<E>) -> Result<O, Failure>, event: fn(E) -> Box<dyn Any + Send>, output: fn(O) -> Box<dyn Any + Send>,
    ) -> u64 {
        let mut s = self.shared.lock();
        if !self.permissions.iter().any(|p| p.strip_prefix("command:") == Some(name)) {
            return self.refuse(s, name, Failure::known("denied").detail(format!("needs command:{name}")));
        }
        if s.closing {
            return self.refuse(s, name, Failure::known("closing"));
        }
        let limit = self.shared.limit;
        if input.weight() > limit {
            return self.refuse(s, name, Failure::known("too_large").detail("input"));
        }
        if s.tasks.values().filter(|t| t.1 == Kind::Work).count() >= WORK_WAITING {
            return self.refuse(s, name, Failure::known("busy"));
        }
        s.last += 1;
        let id = s.last;
        s.tasks.insert(id, (Arc::default(), Kind::Work));
        let go = move |core: &Core| {
            let out = run(input, &Job { core, make: event, _e: PhantomData })?;
            if out.weight() > limit { Err(Failure::known("too_large").detail("result")) } else { Ok(output(out)) }
        };
        s.work.push_back((id, name, Box::new(go)));
        // A thread that is waiting takes it; otherwise start one, up to the limit.
        if s.work_threads < WORK_RUNNING && s.work_threads < s.running.len() + s.work.len() {
            let shared = self.shared.clone();
            if std::thread::Builder::new().name("work".into()).spawn(move || work_loop(&shared)).is_ok() {
                s.work_threads += 1;
            } else if s.work_threads == 0 {
                s.work.pop_back();
                s.tasks.remove(&id);
                self.shared.end(&mut s, id, Err(Failure::known("unavailable").detail("no thread")));
                self.shared.wake();
            }
        }
        self.shared.job.notify_all();
        id
    }

    /// The task ends with `cancelled`: at once if it had not started, otherwise when it notices.
    pub fn cancel(&self, id: u64) {
        let mut s = self.shared.lock();
        let Some((flag, _)) = s.tasks.get(&id) else { return };
        flag.store(true, SeqCst);
        if s.choosing.as_ref().is_some_and(|c| c.0 == id) {
            s.stop_choosing();
        }
        let mut gone = false;
        if let Some(i) = s.work.iter().position(|w| w.0 == id) {
            s.work.remove(i);
            gone = true;
        }
        if let Some(i) = s.files.iter().position(|j| j.ids.contains(&id)) {
            s.files[i].ids.retain(|x| *x != id);
            if s.files[i].ids.is_empty() {
                s.bytes -= s.files.remove(i).unwrap().op.size();
            }
            gone = true;
        }
        #[cfg(feature = "network")]
        if s.tasks.get(&id).is_some_and(|t| t.1 == Kind::Net) {
            s.net.retain(|n| n.id != id);
            // The app has its answer now. The connection is closed right after, by its own thread.
            if let Some(n) = s.net_running.iter().find(|n| n.0 == id) {
                n.1.stop();
            }
            gone = true;
        }
        if gone {
            s.tasks.remove(&id);
            self.shared.end(&mut s, id, Err(Failure::known("cancelled")));
        }
        drop(s);
        self.shared.room.notify_all();
        if gone {
            self.shared.wake();
        }
    }

    /// Takes up to `most` notes for the window. The second value says whether there are more.
    pub fn poll(&self, most: usize) -> (Vec<(u64, Note)>, bool) {
        self.shared.woken.store(false, SeqCst);
        let mut s = self.shared.lock();
        let mut out: Vec<(u64, Note)> = std::mem::take(&mut s.latest).into_iter().map(|(id, e)| (id, Note::Event(e))).collect();
        while out.len() < most {
            let Some(n) = s.out.pop_front() else { break };
            if let (Note::Event(_), Some(u)) = (&n.1, s.unread.get_mut(&n.0)) {
                *u -= 1;
            }
            if let Note::End(_) = n.1 {
                s.unread.remove(&n.0);
            }
            out.push(n);
        }
        let more = !s.out.is_empty();
        drop(s);
        self.shared.room.notify_all();
        (out, more)
    }

    /// Whether anything is under way or waiting for `poll`.
    pub fn is_quiet(&self) -> bool {
        let s = self.shared.lock();
        s.tasks.is_empty() && s.out.is_empty() && s.latest.is_empty()
    }
    /// File commands that have not been answered yet, and how many saves have failed so far.
    pub fn saving(&self) -> (bool, u64) {
        let s = self.shared.lock();
        (!s.files.is_empty() || s.file_busy, s.failed_writes)
    }

    /// Adds a line to the app's log, if it has one. The caller leaves out what is private.
    pub fn log(&self, level: &str, line: &str) {
        if self.shared.logs.is_none() {
            return;
        }
        let mut s = self.shared.lock();
        add_line(&mut s, level, line);
        if !s.closing {
            self.shared.file_thread(&mut s);
        }
    }

    /// Lets saves finish, asks native commands to stop, and waits for both, but not for ever.
    pub fn close(&self, for_files: Duration, for_work: Duration) -> Left {
        let start = Instant::now();
        let mut s = self.shared.lock();
        s.closing = true;
        // What has not begun will not begin, except saving and deleting.
        s.work.clear();
        s.files.retain(|j| j.op.writes());
        s.stop_choosing();
        s.stop_network();
        s.tasks.values().for_each(|t| t.0.store(true, SeqCst));
        s.out.clear();
        s.latest.clear();
        self.shared.job.notify_all();
        self.shared.room.notify_all();
        loop {
            let files = !s.files.is_empty() || s.file_busy || s.logging;
            let t = start.elapsed();
            let wait = [(files, for_files), (!s.running.is_empty(), for_work)].iter().filter(|w| w.0 && w.1 > t).map(|w| w.1 - t).min();
            let Some(wait) = wait else { break };
            s = self.shared.quiet.wait_timeout(s, wait).unwrap_or_else(|e| e.into_inner()).0;
        }
        let left = Left { writes: s.files.len() + s.file_busy as usize, tasks: s.running.iter().map(|r| r.1).collect() };
        for t in &left.tasks {
            add_line(&mut s, "warn", &format!("{t} did not stop when the app closed"));
        }
        if left.writes > 0 {
            add_line(&mut s, "error", "a save did not finish before the app closed; the version before it is still there");
        }
        // The thread for files is gone or stuck by now, so write the last lines here.
        let lines = take_lines(&mut s);
        drop(s);
        // Give the folder free for the next window now, not when the last thread has gone.
        if let Ok(mut f) = self.shared.files.try_lock() {
            *f = None;
        }
        if let (Some(l), false) = (&self.shared.logs, lines.is_empty()) {
            log::append(l, &lines);
        }
        left
    }
}

fn add_line(s: &mut State, level: &str, line: &str) {
    if s.lines.len() >= LINES_WAITING {
        s.lines_lost += 1;
        return;
    }
    let now = SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    // One entry stays one line, whatever is in it.
    let mut line: String = line.chars().map(|c| if c.is_control() { ' ' } else { c }).take(500).collect();
    line.insert_str(0, &format!("{} {level} ", log::stamp(now)));
    s.lines.push(line);
}
fn take_lines(s: &mut State) -> Vec<String> {
    let mut l = std::mem::take(&mut s.lines);
    if std::mem::take(&mut s.lines_lost) > 0 {
        l.push("... more lines were left out".into());
    }
    l
}

fn file_loop(shared: &Shared) {
    let mut s = shared.lock();
    loop {
        if let Some(j) = s.files.pop_front() {
            s.file_busy = true;
            let write = j.op.writes();
            s.bytes -= j.op.size();
            drop(s);
            let (r, notes) = match j.op {
                Op::Own(op) => {
                    let mut f = shared.files.lock().unwrap_or_else(|e| e.into_inner());
                    match f.as_mut() {
                        Some(f) => (do_file(f, op), std::mem::take(&mut f.notes)),
                        None => (Err(Failure::known("unavailable")), Vec::new()),
                    }
                }
                #[cfg(feature = "pictures")]
                op @ (Op::OpenImage(_) | Op::Look(_) | Op::Keep(..)) => (do_picture(shared, op), Vec::new()),
                Op::OpenUrl(url) => {
                    let r = {
                        let hook = shared.url_opener.lock().unwrap_or_else(|e| e.into_inner());
                        match hook.as_ref() {
                            Some(f) => f(&url),
                            None => crate::open::launch(&url),
                        }
                    };
                    (r.map(|_| Answer::Done), Vec::new())
                }
                op => {
                    let mut p = shared.picks.lock().unwrap_or_else(|e| e.into_inner());
                    let r = match op {
                        Op::Open(path) => p.open(&path, shared.limit).map(|(id, n, t)| Answer::Chosen(id, n, t)),
                        Op::OpenMany(paths) => p.open_many(&paths, shared.limit, BYTES_WAITING).map(Answer::ChosenMany),
                        Op::OpenFolder(path) => p.open_folder(&path).map(|(id, n)| Answer::ChosenFolder(id, n)),
                        Op::ListFolder(folder) => p.list_folder(folder).map(Answer::Names),
                        Op::OpenInFolder { folder, name } => p.open_in_folder(folder, &name, shared.limit).map(|(id, n, t)| Answer::Chosen(id, n, t)),
                        Op::SaveAs(path, text) => p.save_as(&path, &text).map(|(id, n)| Answer::Chosen(id, n, String::new())),
                        Op::Save { file, text, overwrite } => p.write(file, &text, overwrite, shared.limit).map(|_| Answer::Done),
                        _ => unreachable!(),
                    };
                    (r, Vec::new())
                }
            };
            s = shared.lock();
            s.file_busy = false;
            notes.iter().for_each(|n| add_line(&mut s, "warn", n));
            if let Err(f) = &r {
                s.failed_writes += write as u64;
                // Looking for a file that is not there is how an app starts for the first time.
                if f.code != "not_found" {
                    let line = format!("{} failed: {} {}", if write { "save" } else { "read" }, f.code, f.detail);
                    add_line(&mut s, "error", line.trim_end());
                }
            }
            let mut r = Some(r);
            for (i, id) in j.ids.iter().enumerate() {
                s.tasks.remove(id);
                // Only saves have several, and their answers can be repeated.
                let one = if i + 1 == j.ids.len() { r.take().unwrap() } else { r.as_ref().unwrap().as_ref().map(|_| Answer::Done).map_err(|e| e.clone()) };
                if !s.closing {
                    shared.end(&mut s, *id, one);
                }
            }
            shared.quiet.notify_all();
            shared.wake();
        } else if !s.lines.is_empty() {
            let lines = take_lines(&mut s);
            s.logging = true;
            drop(s);
            if let Some(l) = &shared.logs {
                log::append(l, &lines);
            }
            s = shared.lock();
            s.logging = false;
            shared.quiet.notify_all();
        } else if s.closing {
            break;
        } else {
            let (g, t) = shared.job.wait_timeout(s, IDLE).unwrap_or_else(|e| e.into_inner());
            s = g;
            if t.timed_out() && s.files.is_empty() && s.lines.is_empty() {
                break;
            }
        }
    }
    s.file_thread = false;
    shared.quiet.notify_all();
}

/// Shows the system's window, waits for the choice, and leaves the rest to the thread for files.
fn choose_file(shared: &Arc<Shared>, id: u64, ask: Ask, text: String, image: bool) {
    let test = shared.chooser.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|f| f(&ask));
    let chosen = match test {
        Some(r) => Ok(r),
        None => ask_system(shared, &ask),
    };
    let mut s = shared.lock();
    s.choosing = None;
    let stopped = s.closing || s.tasks.get(&id).is_none_or(|t| t.0.load(SeqCst));
    let paths = match chosen {
        _ if stopped => Err(Failure::known("cancelled")),
        Ok(ps) if ps.is_empty() => Err(Failure::known("cancelled")),
        Ok(ps) if ps.iter().all(|p| p.is_absolute()) => Ok(ps),
        Ok(_) => Err(Failure::known(if ask.mode == Mode::Folder { "not_folder" } else { "not_file" }).detail("no whole path")),
        Err(f) => Err(f),
    };
    match paths {
        Ok(mut ps) => {
            let op = match (ask.mode, image) {
                (Mode::Save, _) => Op::SaveAs(ps.remove(0), text),
                (Mode::OpenMany, _) => Op::OpenMany(ps),
                (Mode::Folder, _) => Op::OpenFolder(ps.remove(0)),
                #[cfg(feature = "pictures")]
                (Mode::Open, true) => Op::OpenImage(ps.remove(0)),
                (Mode::Open, _) => Op::Open(ps.remove(0)),
            };
            s.bytes += op.size();
            s.files.push_back(FileJob { ids: vec![id], op });
            shared.file_thread(&mut s);
        }
        Err(f) => {
            if f.code != "cancelled" {
                add_line(&mut s, "error", &format!("choosing a file failed: {} {}", f.code, f.detail));
            }
            s.tasks.remove(&id);
            if !s.closing {
                shared.end(&mut s, id, Err(f));
                shared.wake();
            }
        }
    }
}

fn ask_system(shared: &Shared, ask: &Ask) -> Result<Vec<PathBuf>, Failure> {
    let mut child = dialog::start(ask)?;
    let mut out = child.stdout.take().expect("asked for");
    let mut err_pipe = child.stderr.take();
    {
        let mut s = shared.lock();
        // The app may have closed since.
        let cancelled = s.choosing.as_ref().and_then(|c| s.tasks.get(&c.0)).is_some_and(|t| t.0.load(SeqCst));
        if s.closing || cancelled {
            let _ = child.kill();
        }
        if let Some(c) = &mut s.choosing {
            c.1 = Some(child);
        }
    }
    let mut b = Vec::new();
    // Paths are never longer than this, whatever the program writes.
    let read = out.by_ref().take(1 << 20).read_to_end(&mut b);
    drop(out);
    let mut err_b = Vec::new();
    if let Some(mut e) = err_pipe.take() {
        let _ = e.by_ref().take(4096).read_to_end(&mut err_b);
    }
    let child = shared.lock().choosing.as_mut().and_then(|c| c.1.take());
    let ok = child.and_then(|mut c| c.wait().ok()).is_some_and(|s| s.success());
    dialog::wake_owner(ask.owner);
    read?;
    dialog::answer(b, err_b, ok, ask.mode)
}

#[cfg(feature = "pictures")]
fn do_picture(shared: &Shared, op: Op) -> Result<Answer, Failure> {
    let shelf = || shared.shelf.lock().unwrap_or_else(|e| e.into_inner());
    match op {
        Op::OpenImage(path) => shelf().add_picked(&path).map(|(f, n)| Answer::ChosenPicture(f, n)),
        Op::Look(src) => match src.strip_prefix(pictures::OWN) {
            Some(n) => shelf().add_own(n, shared.open_own(n)?),
            None => shelf().find_picked(&src),
        }
        .map(Answer::Picture),
        Op::Keep(id, name) => {
            let mut from = shared.open_picture(id)?;
            // It may have become something else since it was looked at.
            pictures::look(&mut from)?;
            std::io::Seek::seek(&mut from, std::io::SeekFrom::Start(0))?;
            let mut f = shared.files.lock().unwrap_or_else(|e| e.into_inner());
            f.as_mut().ok_or(Failure::known("unavailable"))?.copy_in(&name, from, pictures::LARGEST)?;
            Ok(Answer::Done)
        }
        _ => unreachable!(),
    }
}

/// See [`Engine::opener`].
#[cfg(feature = "pictures")]
#[derive(Clone)]
pub struct Opener(Arc<Shared>);
#[cfg(feature = "pictures")]
impl Opener {
    pub fn open(&self, id: u64) -> Result<std::fs::File, Failure> {
        self.0.open_picture(id)
    }
    /// The app shows it no more.
    pub fn forget(&self, id: u64) {
        self.0.shelf.lock().unwrap_or_else(|e| e.into_inner()).forget(id);
    }
    pub fn log(&self, line: &str) {
        let mut s = self.0.lock();
        add_line(&mut s, "error", line);
        if self.0.logs.is_some() && !s.closing {
            self.0.file_thread(&mut s);
        }
    }
}
#[cfg(feature = "pictures")]
impl Shared {
    fn open_picture(&self, id: u64) -> Result<std::fs::File, Failure> {
        let place = self.shelf.lock().unwrap_or_else(|e| e.into_inner()).open(id)?;
        match place {
            Source::File(f) => Ok(f),
            Source::Own(n) => self.open_own(&n),
        }
    }
    fn open_own(&self, name: &str) -> Result<std::fs::File, Failure> {
        let f = self.files.lock().unwrap_or_else(|e| e.into_inner());
        let f = f.as_ref().ok_or(Failure::known("unavailable"))?.open(name)?;
        pictures::check_size(&f)?;
        Ok(f)
    }
}

fn do_file(f: &mut Files, op: FileOp) -> Result<Answer, Failure> {
    match op {
        FileOp::Read { name, parse: None } => f.read(&name, Ok).map(|(t, i)| Answer::Text(t, i)),
        FileOp::Read { name, parse: Some(p) } => f.read(&name, |t| p.run(&t)).map(|(v, i)| Answer::Value(v, i)),
        FileOp::Write { name, text, data } => f.write(&name, &text, data).map(|_| Answer::Done),
        FileOp::Delete { name } => f.delete(&name).map(|_| Answer::Done),
        FileOp::List => f.list().map(Answer::Names),
    }
}

fn work_loop(shared: &Arc<Shared>) {
    let mut s = shared.lock();
    loop {
        if let Some((id, name, go)) = s.work.pop_front() {
            let flag = s.tasks.get(&id).map(|t| t.0.clone()).unwrap_or_default();
            s.running.push((id, name));
            drop(s);
            let core = Core { id, cancelled: flag.clone(), shared: shared.clone() };
            // Only apps built to survive a panic get here with one; others stop as a whole.
            let r = catch_unwind(AssertUnwindSafe(|| go(&core))).unwrap_or_else(|_| Err(Failure::known("crashed")));
            let r = if flag.load(SeqCst) { Err(Failure::known("cancelled")) } else { r };
            s = shared.lock();
            s.running.retain(|r| r.0 != id);
            s.tasks.remove(&id);
            if let Err(f) = &r {
                if f.code != "cancelled" {
                    let line = format!("{name} failed: {} {}", f.code, f.detail);
                    add_line(&mut s, "error", line.trim_end());
                }
            }
            if !s.closing {
                // Its newest event still comes first.
                if let Some(e) = s.latest.remove(&id) {
                    s.out.push_back((id, Note::Event(e)));
                    *s.unread.entry(id).or_default() += 1;
                }
                shared.end(&mut s, id, r.map(|v| Answer::Value(v, Info::default())));
                shared.wake();
            }
            shared.quiet.notify_all();
        } else if s.closing {
            break;
        } else {
            let (g, t) = shared.job.wait_timeout(s, IDLE).unwrap_or_else(|e| e.into_inner());
            s = g;
            if t.timed_out() && s.work.is_empty() {
                break;
            }
        }
    }
    s.work_threads -= 1;
    shared.quiet.notify_all();
}

#[cfg(feature = "network")]
fn net_loop(shared: &Arc<Shared>) {
    // Connections stay open for the next request until this thread leaves.
    let client = net::Client::new();
    let mut s = shared.lock();
    loop {
        if let Some(NetJob { id, address, want, until, stop }) = s.net.pop_front() {
            s.net_running.push((id, stop.clone()));
            #[cfg(feature = "reroute")]
            let routes = s.routes.clone();
            drop(s);
            let origin = address.origin();
            let terms = net::Terms { client: &client, permissions: shared.permissions, until, limit: shared.net_limit, stop: &stop, #[cfg(feature = "reroute")] routes: &routes };
            let r = match want {
                Want::Text(request, parse) => net::run(&terms, address, request).and_then(|(text, reply)| match parse {
                    None => Ok(Answer::Fetched(Err(text), reply)),
                    Some(p) => match p.run(&text) {
                        Ok(v) => Ok(Answer::Fetched(Ok(v), reply)),
                        Err(crate::Bad::Syntax) => Err(Failure::known("bad_answer").detail("not JSON")),
                        Err(crate::Bad::Shape(at)) => Err(Failure { message: "The data does not match what this version of the app expects".into(), ..Failure::known("mismatch").detail(at) }),
                    },
                }),
                #[cfg(feature = "pictures")]
                Want::Picture(src) => get_picture(shared, &terms, address, &src),
                #[cfg(feature = "update")]
                Want::Update(u, install) => {
                    let terms = net::Terms { permissions: u.places, ..terms };
                    let r = get_update(shared, id, &terms, address, u, install);
                    if install {
                        shared.lock().updating = false;
                    }
                    r
                }
            };
            s = shared.lock();
            s.net_running.retain(|n| n.0 != id);
            // Not there any more if it was cancelled, which has been answered.
            if s.tasks.remove(&id).is_some() && !s.closing {
                if let Err(f) = &r {
                    // The place is one that the app's source names. The rest of the address may be private.
                    let line = format!("request to {origin} failed: {} {}", f.code, f.detail);
                    add_line(&mut s, "error", line.trim_end());
                    shared.log_soon(&mut s);
                }
                #[cfg(feature = "update")]
                if let Some(e) = s.latest.remove(&id) {
                    s.out.push_back((id, Note::Event(e)));
                }
                shared.end(&mut s, id, r);
                shared.wake();
            }
        } else if s.closing {
            break;
        } else {
            let (g, t) = shared.job.wait_timeout(s, IDLE).unwrap_or_else(|e| e.into_inner());
            s = g;
            if t.timed_out() && s.net.is_empty() {
                break;
            }
        }
    }
    s.net_threads -= 1;
}

/// Straight from the line to the disk, so that its size does not matter for the memory.
#[cfg(all(feature = "network", feature = "pictures"))]
fn get_picture(shared: &Shared, t: &net::Terms, a: net::address::Address, src: &str) -> Result<Answer, Failure> {
    let mut to = pictures::Spool::new()?;
    net::save(&net::Terms { limit: pictures::LARGEST as usize, ..*t }, a, &mut |b| Ok(to.write(b)?))?;
    shared.shelf.lock().unwrap_or_else(|e| e.into_inner()).add_web(src, to).map(Answer::Picture)
}

#[cfg(feature = "update")]
fn get_update(shared: &Shared, id: u64, t: &net::Terms, a: net::address::Address, u: &'static Update, install: bool) -> Result<Answer, Failure> {
    let place = shared.base.as_ref().map(|b| update::Place::new(b));
    if let (Some(p), false) = (&place, install) {
        p.clear();
    }
    let mut text = Vec::new();
    // Not kept by those in between: they could hold on to an old one for days.
    net::save(&net::Terms { limit: update::TEXT, ..*t }, a.clone(), &mut |b| Ok(text.extend_from_slice(b)))?;
    let offer = update::read(u, &text)?;
    let newer = update::is_newer(u, &offer);
    if !install {
        return Ok(Answer::Offered(offer, newer));
    }
    if !newer {
        return Err(Failure::known("no_update"));
    }
    let mut to = place.ok_or(Failure::known("unavailable"))?.start(&offer)?;
    let mut told = -1.0;
    let from = a.join(&offer.file).ok_or(Failure::known("bad_update").detail("file name"))?;
    net::save(&net::Terms { limit: offer.size as usize, ..*t }, from, &mut |b| {
        to.take(b)?;
        let part = (to.got as f64 / offer.size as f64 * 100.0).floor() / 100.0;
        if part != told {
            told = part;
            // SAFETY: a number, shared with nobody.
            shared.lock().latest.insert(id, unsafe { Fresh::new(part) });
            shared.wake();
        }
        Ok(())
    })
    // The size is one that the maker signed, so more than that is not a matter of limits.
    .map_err(|f| if f.code == "too_large" { Failure::known("bad_update").detail("longer than announced") } else { f })?;
    let (path, held) = to.check(&offer)?;
    if t.stop.is_on() {
        return Err(Failure::known("cancelled"));
    }
    let mut setup = update::launch(&path, held)?;
    // It closes the app. If it ends while the app is still here, it could not do its work.
    loop {
        match setup.try_wait() {
            Ok(Some(s)) => return Err(Failure::known("install_failed").detail(format!("setup ended with {}", s.code().unwrap_or(-1)))),
            Ok(None) if !t.stop.is_on() => std::thread::sleep(Duration::from_millis(100)),
            Ok(None) => return Err(Failure::known("cancelled")),
            Err(e) => return Err(e.into()),
        }
    }
}

/// The part of a job that does not depend on its kind of event.
pub struct Core {
    id: u64,
    cancelled: Arc<AtomicBool>,
    shared: Arc<Shared>,
}

/// What a native command can do besides computing: notice that it should stop, and tell the window.
pub struct Job<'a, E> {
    core: &'a Core,
    make: fn(E) -> Box<dyn Any + Send>,
    _e: PhantomData<E>,
}
impl<E: Plain> Job<'_, E> {
    pub fn cancelled(&self) -> bool {
        self.core.cancelled.load(SeqCst)
    }
    /// For `job.check()?` inside a loop.
    pub fn check(&self) -> Result<(), Failure> {
        if self.cancelled() { Err(Failure::known("cancelled")) } else { Ok(()) }
    }
    fn fits(&self, e: &E) -> Result<(), Failure> {
        self.check()?;
        if e.weight() > self.core.shared.limit { Err(Failure::known("too_large").detail("event")) } else { Ok(()) }
    }
    /// Every event arrives, in order. Waits while the window is behind.
    pub fn send(&self, e: E) -> Result<(), Failure> {
        self.fits(&e)?;
        let (id, shared) = (self.core.id, &self.core.shared);
        let mut s = shared.lock();
        while s.unread.get(&id).is_some_and(|n| *n >= EVENTS_WAITING) {
            self.check()?;
            s = shared.room.wait(s).unwrap_or_else(|e| e.into_inner());
        }
        self.check()?;
        *s.unread.entry(id).or_default() += 1;
        s.out.push_back((id, Note::Event((self.make)(e))));
        drop(s);
        shared.wake();
        Ok(())
    }
    /// Only the newest event matters, as with progress. Never waits.
    pub fn latest(&self, e: E) -> Result<(), Failure> {
        self.fits(&e)?;
        let v = (self.make)(e);
        self.core.shared.lock().latest.insert(self.core.id, v);
        self.core.shared.wake();
        Ok(())
    }
}
