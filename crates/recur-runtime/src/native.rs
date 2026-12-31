//! Native commands as compiled UI code sees them: ask, go on, and get the answer later in a callback.
use crate::store::{ClipboardOp, Store};
use crate::value::{num, List, Str};
use crate::App;
#[cfg(feature = "network")]
use recur_native::net::Request;
use recur_native::{json, Answer, Ask, Engine, FileOp, Fresh, Mode, Note, Parse, Setup};
use std::any::Any;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};

pub use recur_native::json::{Reader, Writer};
#[cfg(feature = "network")]
pub use recur_native::net::{Header, Reply};
pub use recur_native::{Bad, Failure, Info as FileInfo, Job, Json, Plain};

/// # Safety
/// The value must be newly made, with no other holder of any `Rc` inside it.
pub unsafe fn fresh<T: 'static>(v: T) -> Box<dyn Any + Send> {
    Fresh::new(v)
}

/// How long answers and events may keep the window from other things.
const TIME: Duration = Duration::from_millis(6);

pub type Fail = Box<dyn FnOnce(&mut Store, Failure)>;
pub type Done<T> = Box<dyn FnOnce(&mut Store, T)>;

/// What `startTask` and the file functions return.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct JobRef(pub u64);
impl JobRef {
    pub const NONE: JobRef = JobRef(0);
}

/// What `checkUpdate` found.
#[cfg(feature = "update")]
#[derive(Clone, Debug, PartialEq)]
pub struct Offered {
    /// Whether it is newer than the version that runs.
    pub available: bool,
    pub version: Str,
    pub notes: Str,
    /// Bytes to get.
    pub size: f64,
}

/// A file that somebody chose. The app knows its name, but not where it is.
#[derive(Clone, PartialEq, Debug)]
pub struct PickedFile {
    id: u64,
    pub name: Str,
}
impl PickedFile {
    /// Before anything was chosen. Saving to it fails.
    pub const NONE: PickedFile = PickedFile { id: 0, name: Str::EMPTY };
    pub fn number(&self) -> f64 {
        self.id as f64
    }
}

/// A folder that somebody chose. The app knows its name, but not where it is.
#[derive(Clone, PartialEq, Debug)]
pub struct PickedFolder {
    id: u64,
    pub name: Str,
}
impl PickedFolder {
    /// Before anything was chosen. Reading or listing from it fails.
    pub const NONE: PickedFolder = PickedFolder { id: 0, name: Str::EMPTY };
    pub fn number(&self) -> f64 {
        self.id as f64
    }
}

/// One file opened by `openFiles`: its handle and its text.
#[derive(Clone, PartialEq, Debug)]
pub struct Opened {
    pub file: PickedFile,
    pub text: Str,
}

struct Waiting {
    done: Option<Done<Answer>>,
    fail: Option<Fail>,
    event: Option<Rc<dyn Fn(&mut Store, Box<dyn Any + Send>)>>,
    cancelled: bool,
    what: &'static str,
}

pub struct Natives {
    pub engine: Engine,
    waiting: HashMap<u64, Waiting>,
    #[cfg(feature = "update")]
    update: Option<&'static crate::Update>,
    /// The window, as the system numbers it.
    pub(crate) owner: isize,
}
impl Natives {
    pub fn new(app: &App, data: Option<PathBuf>) -> Natives {
        Natives { engine: Engine::new(Setup { id: app.id, permissions: app.permissions, limit: app.file_limit, net_limit: app.network_limit, encrypt: app.encrypt_files, data }), waiting: HashMap::new(), #[cfg(feature = "update")] update: app.update, owner: 0 }
    }
}

fn parse<T: Json + 'static>(t: &str, _: usize) -> Result<Box<dyn Any + Send>, Bad> {
    // SAFETY: just read from text, so nothing else can hold a part of it.
    json::from_text::<T>(t).map(|v| unsafe { Fresh::new(v) })
}

/// The settings of `fetchJson` and `fetchText`.
#[cfg(feature = "network")]
pub struct Fetch {
    pub method: &'static str,
    pub headers: Vec<(&'static str, Str)>,
    /// `json` or `text`, already as text.
    pub body: Option<(&'static str, String)>,
    /// Milliseconds.
    pub timeout: Option<f64>,
}
#[cfg(feature = "network")]
impl Fetch {
    pub const JSON: &'static str = "application/json";
    pub const TEXT: &'static str = "text/plain; charset=utf-8";
    pub(crate) fn to(self, address: Str) -> Request {
        // A time that makes no sense is no reason to wait for ever.
        let time = self.timeout.filter(|t| t.is_finite() && *t > 0.0).map_or(recur_native::net::USUAL_TIME, |t| Duration::from_secs_f64((t / 1e3).min(600.0)));
        Request { method: self.method, address: address.to_string(), headers: self.headers.into_iter().map(|(n, v)| (n.to_string(), v.to_string())).collect(), body: self.body, time }
    }
}
/// `json: value` of a request. What is nested too deep is sent as nothing, which servers refuse.
#[cfg(feature = "network")]
pub fn body<T: Json>(v: &T) -> String {
    json::to_text(v).unwrap_or_default()
}
/// `JSON.stringify(value)`
pub fn to_json<T: Json>(v: &T) -> Str {
    json::to_text(v).unwrap_or_default().into()
}
/// `parseJson<T>(text)` — returns `None` when the text is not valid JSON or does not match `T`.
pub fn try_parse_json<T: Json>(text: &str) -> Option<T> {
    json::from_text::<T>(text).ok()
}

/// One piece of a `console.log`. Text that is written in the app's source can go to the log file;
/// anything else may be what somebody typed.
pub enum LogPart {
    Source(&'static str),
    Text(Str),
    Num(f64),
    Bool(bool),
}

fn hidden(t: &str) -> String {
    format!("[{} characters hidden]", t.chars().count())
}

impl Store {
    pub(crate) fn natives(&mut self) -> &mut Natives {
        self.native.as_mut().expect("a session has these")
    }

    pub(crate) fn expect(&mut self, what: &'static str, id: u64, done: Option<Done<Answer>>, fail: Option<Fail>) -> JobRef {
        self.natives().waiting.insert(id, Waiting { done, fail, event: None, cancelled: false, what });
        JobRef(id)
    }

    pub fn read_text(&mut self, name: Str, done: Option<Box<dyn FnOnce(&mut Store, Str, FileInfo)>>, fail: Option<Fail>) -> JobRef {
        let id = self.natives().engine.file(FileOp::Read { name: name.to_string(), parse: None });
        let done = done.map(|d| Box::new(move |st: &mut Store, a: Answer| if let Answer::Text(t, i) = a { d(st, t.into(), i) }) as Done<Answer>);
        self.expect("readText", id, done, fail)
    }

    pub fn load_data<T: Json + 'static>(&mut self, name: Str, done: Option<Box<dyn FnOnce(&mut Store, T, FileInfo)>>, fail: Option<Fail>) -> JobRef {
        let id = self.natives().engine.file(FileOp::Read { name: name.to_string(), parse: Some(Parse(parse::<T>, 0)) });
        let done = done.map(|d| {
            Box::new(move |st: &mut Store, a: Answer| {
                if let Answer::Value(v, i) = a {
                    d(st, Fresh::<T>::open(v).expect("the type that was asked for"), i)
                }
            }) as Done<Answer>
        });
        self.expect("loadData", id, done, fail)
    }

    pub fn write_text(&mut self, name: Str, text: Str, done: Option<Done<()>>, fail: Option<Fail>) -> JobRef {
        self.write("writeText", name, text.to_string(), false, done, fail)
    }

    pub fn save_data<T: Json>(&mut self, name: Str, value: T, done: Option<Done<()>>, fail: Option<Fail>) -> JobRef {
        match json::to_text(&value) {
            Ok(t) => self.write("saveData", name, t, true, done, fail),
            Err(e) => {
                self.natives().engine.log("error", "saveData: the data is nested too deep to be read back");
                // Later, like every other answer: callers may count on that.
                self.timer_once(Box::new(move |st| if let Some(f) = fail { f(st, e) }));
                JobRef::NONE
            }
        }
    }
    pub(crate) fn timer_once(&mut self, f: Box<dyn FnOnce(&mut Store)>) {
        let f = std::cell::Cell::new(Some(f));
        self.timer(Rc::new(move |st| if let Some(f) = f.take() { f(st) }), 0.0, false);
    }

    fn write(&mut self, what: &'static str, name: Str, text: String, data: bool, done: Option<Done<()>>, fail: Option<Fail>) -> JobRef {
        let id = self.natives().engine.file(FileOp::Write { name: name.to_string(), text, data });
        self.expect(what, id, simple(done), fail)
    }

    /// `openFile({ types, ... })`
    pub fn open_file(&mut self, types: &[&'static str], done: Option<Box<dyn FnOnce(&mut Store, PickedFile, Str)>>, fail: Option<Fail>) -> JobRef {
        let n = self.natives();
        let id = n.engine.choose(Ask { mode: Mode::Open, name: String::new(), types: types.to_vec(), owner: n.owner }, String::new());
        let done = done.map(|d| Box::new(move |st: &mut Store, a: Answer| if let Answer::Chosen(id, name, t) = a { d(st, PickedFile { id, name: name.into() }, t.into()) }) as Done<Answer>);
        self.expect("openFile", id, done, fail)
    }
    /// `openFiles({ types, ... })`
    pub fn open_files(&mut self, types: &[&'static str], done: Option<Done<Vec<Opened>>>, fail: Option<Fail>) -> JobRef {
        let n = self.natives();
        let id = n.engine.choose(Ask { mode: Mode::OpenMany, name: String::new(), types: types.to_vec(), owner: n.owner }, String::new());
        let done = done.map(|d| {
            Box::new(move |st: &mut Store, a: Answer| {
                if let Answer::ChosenMany(items) = a {
                    let list = items.into_iter().map(|(id, name, t)| Opened { file: PickedFile { id, name: name.into() }, text: t.into() }).collect();
                    d(st, list);
                }
            }) as Done<Answer>
        });
        self.expect("openFiles", id, done, fail)
    }
    /// `saveFileAs(name, text, { types, ... })`
    pub fn save_file_as(&mut self, name: Str, text: Str, types: &[&'static str], done: Option<Done<PickedFile>>, fail: Option<Fail>) -> JobRef {
        let n = self.natives();
        let id = n.engine.choose(Ask { mode: Mode::Save, name: name.to_string(), types: types.to_vec(), owner: n.owner }, text.to_string());
        let done = done.map(|d| Box::new(move |st: &mut Store, a: Answer| if let Answer::Chosen(id, name, _) = a { d(st, PickedFile { id, name: name.into() }) }) as Done<Answer>);
        self.expect("saveFileAs", id, done, fail)
    }
    /// `saveFile(file, text, { overwrite, ... })`
    pub fn save_file(&mut self, file: PickedFile, text: Str, overwrite: bool, done: Option<Done<()>>, fail: Option<Fail>) -> JobRef {
        let id = self.natives().engine.save(file.id, text.to_string(), overwrite);
        self.expect("saveFile", id, simple(done), fail)
    }
    /// `openFolder({ ... })`
    pub fn open_folder(&mut self, done: Option<Done<PickedFolder>>, fail: Option<Fail>) -> JobRef {
        let n = self.natives();
        let id = n.engine.choose(Ask { mode: Mode::Folder, name: String::new(), types: Vec::new(), owner: n.owner }, String::new());
        let done = done.map(|d| Box::new(move |st: &mut Store, a: Answer| if let Answer::ChosenFolder(id, name) = a { d(st, PickedFolder { id, name: name.into() }) }) as Done<Answer>);
        self.expect("openFolder", id, done, fail)
    }
    /// `listFolder(folder, { ... })`
    pub fn list_folder(&mut self, folder: PickedFolder, done: Option<Done<List<Str>>>, fail: Option<Fail>) -> JobRef {
        let id = self.natives().engine.list_folder(folder.id);
        let done = done.map(|d| Box::new(move |st: &mut Store, a: Answer| if let Answer::Names(v) = a { d(st, Rc::new(v.into_iter().map(Str::from).collect())) }) as Done<Answer>);
        self.expect("listFolder", id, done, fail)
    }
    /// `readFolderFile(folder, name, { ... })`
    pub fn read_folder_file(&mut self, folder: PickedFolder, name: Str, done: Option<Box<dyn FnOnce(&mut Store, PickedFile, Str)>>, fail: Option<Fail>) -> JobRef {
        let id = self.natives().engine.open_in_folder(folder.id, name.to_string());
        let done = done.map(|d| Box::new(move |st: &mut Store, a: Answer| if let Answer::Chosen(id, name, t) = a { d(st, PickedFile { id, name: name.into() }, t.into()) }) as Done<Answer>);
        self.expect("readFolderFile", id, done, fail)
    }

    /// `fetchText(address, { ... })`
    #[cfg(feature = "network")]
    pub fn fetch_text(&mut self, address: Str, send: Fetch, done: Option<Box<dyn FnOnce(&mut Store, Str, Reply)>>, fail: Option<Fail>) -> JobRef {
        let id = self.natives().engine.fetch(send.to(address), None);
        let done = done.map(|d| Box::new(move |st: &mut Store, a: Answer| if let Answer::Fetched(Err(t), r) = a { d(st, t.into(), r) }) as Done<Answer>);
        self.expect("fetchText", id, done, fail)
    }
    /// `fetchJson<T>(address, { ... })`
    #[cfg(feature = "network")]
    pub fn fetch_json<T: Json + 'static>(&mut self, address: Str, send: Fetch, done: Option<Box<dyn FnOnce(&mut Store, T, Reply)>>, fail: Option<Fail>) -> JobRef {
        let id = self.natives().engine.fetch(send.to(address), Some(Parse(parse::<T>, 0)));
        let done = done.map(|d| Box::new(move |st: &mut Store, a: Answer| if let Answer::Fetched(Ok(v), r) = a { d(st, Fresh::<T>::open(v).expect("the type that was asked for"), r) }) as Done<Answer>);
        self.expect("fetchJson", id, done, fail)
    }

    /// `checkUpdate({ ... })`
    #[cfg(feature = "update")]
    pub fn check_update(&mut self, done: Option<Done<Offered>>, fail: Option<Fail>) -> JobRef {
        let Some(u) = self.natives().update else { return self.no_update(fail) };
        let id = self.natives().engine.update(u, false);
        let done = done.map(|d| Box::new(move |st: &mut Store, a: Answer| if let Answer::Offered(o, newer) = a { d(st, Offered { available: newer, version: o.version.into(), notes: o.notes.into(), size: o.size as f64 }) }) as Done<Answer>);
        self.expect("checkUpdate", id, done, fail)
    }
    /// `installUpdate({ ... })`: gets the newest version and hands over to its setup program.
    #[cfg(feature = "update")]
    pub fn install_update(&mut self, progress: Option<Rc<dyn Fn(&mut Store, f64)>>, fail: Option<Fail>) -> JobRef {
        let Some(u) = self.natives().update else { return self.no_update(fail) };
        let id = self.natives().engine.update(u, true);
        let r = self.expect("installUpdate", id, None, fail);
        self.natives().waiting.get_mut(&id).unwrap().event =
            progress.map(|p| Rc::new(move |st: &mut Store, v: Box<dyn Any + Send>| p(st, Fresh::<f64>::open(v).expect("a number"))) as Rc<dyn Fn(&mut Store, Box<dyn Any + Send>)>);
        r
    }
    #[cfg(feature = "update")]
    fn no_update(&mut self, fail: Option<Fail>) -> JobRef {
        self.timer_once(Box::new(move |st| if let Some(f) = fail { f(st, Failure::known("denied").detail("no update in recur.json")) }));
        JobRef::NONE
    }

    pub fn delete_file(&mut self, name: Str, done: Option<Done<()>>, fail: Option<Fail>) -> JobRef {
        let id = self.natives().engine.file(FileOp::Delete { name: name.to_string() });
        #[cfg(feature = "pictures")]
        let done: Option<Done<()>> = Some(Box::new(move |st, _| {
            st.file_changed(&name);
            if let Some(d) = done {
                d(st, ())
            }
        }));
        self.expect("deleteFile", id, simple(done), fail)
    }

    pub fn list_files(&mut self, done: Option<Done<List<Str>>>, fail: Option<Fail>) -> JobRef {
        let id = self.natives().engine.file(FileOp::List);
        let done = done.map(|d| Box::new(move |st: &mut Store, a: Answer| if let Answer::Names(n) = a { d(st, Rc::new(n.into_iter().map(Str::from).collect())) }) as Done<Answer>);
        self.expect("listFiles", id, done, fail)
    }

    /// `readClipboard({ onDone, onError })`
    pub fn read_clipboard(&mut self, done: Option<Done<Str>>, fail: Option<Fail>) -> JobRef {
        let id = self.clipboard_id();
        self.clipboard_ops.push_back(ClipboardOp::Read { id, done, fail });
        JobRef(id)
    }

    /// `writeClipboard(text, { onDone, onError })`
    pub fn write_clipboard(&mut self, text: Str, done: Option<Done<()>>, fail: Option<Fail>) -> JobRef {
        let id = self.clipboard_id();
        self.clipboard_ops.push_back(ClipboardOp::Write { id, text, done, fail });
        JobRef(id)
    }
    /// From the top down, away from the numbers that the engine gives.
    fn clipboard_id(&mut self) -> u64 {
        self.clipboard_count += 1;
        u64::MAX - self.clipboard_count
    }

    /// `openUrl(url, { onDone, onError })`
    pub fn open_url(&mut self, url: Str, done: Option<Done<()>>, fail: Option<Fail>) -> JobRef {
        let id = self.natives().engine.open_url(url.to_string());
        self.expect("openUrl", id, simple(done), fail)
    }

    /// `N*` are the plain types of the native side, `U*` those of the window. The conversions run
    /// beside the window's thread.
    #[allow(clippy::too_many_arguments)]
    pub fn start_task<I: Plain, NE: Plain, NO: Plain, UE: 'static, UO: 'static>(
        &mut self, name: &'static str, input: I, run: fn(I, &Job<NE>) -> Result<NO, Failure>, event_in: fn(NE) -> Box<dyn Any + Send>, output_in: fn(NO) -> Box<dyn Any + Send>,
        event: Option<Rc<dyn Fn(&mut Store, UE)>>, done: Option<Done<UO>>, fail: Option<Fail>,
    ) -> JobRef {
        let id = self.natives().engine.work(name, input, run, event_in, output_in);
        let done = done.map(|d| Box::new(move |st: &mut Store, a: Answer| if let Answer::Value(v, _) = a { d(st, Fresh::<UO>::open(v).expect("the command's type")) }) as Done<Answer>);
        let r = self.expect(name, id, done, fail);
        self.natives().waiting.get_mut(&id).unwrap().event =
            event.map(|e| Rc::new(move |st: &mut Store, v: Box<dyn Any + Send>| e(st, Fresh::<UE>::open(v).expect("the command's type"))) as Rc<dyn Fn(&mut Store, Box<dyn Any + Send>)>);
        r
    }

    /// `task.cancel()`. From now on no event and no `onDone`; `onError` with `cancelled` tells when it
    /// has really stopped.
    pub fn cancel(&mut self, j: JobRef) {
        if let Some(i) = self.clipboard_ops.iter().position(|o| matches!(o, ClipboardOp::Read { id, .. } | ClipboardOp::Write { id, .. } if *id == j.0)) {
            if let Some(ClipboardOp::Read { fail: Some(f), .. } | ClipboardOp::Write { fail: Some(f), .. }) = self.clipboard_ops.remove(i) {
                self.timer_once(Box::new(move |st| f(st, Failure::new("cancelled", "Cancelled"))));
            }
            return;
        }
        let n = self.natives();
        if let Some(w) = n.waiting.get_mut(&j.0) {
            w.cancelled = true;
            w.event = None;
            n.engine.cancel(j.0);
        }
    }

    /// Runs callbacks for what has arrived. Returns whether some is left for the next time.
    pub(crate) fn run_answers(&mut self) -> bool {
        let start = Instant::now();
        loop {
            // Few at a time: one callback can take as long as it likes.
            let (notes, more) = self.natives().engine.poll(8);
            if notes.is_empty() {
                return more;
            }
            for (id, n) in notes {
                match n {
                    Note::Event(v) => {
                        if let Some(e) = self.natives().waiting.get(&id).and_then(|w| w.event.clone()) {
                            e(self, v);
                        }
                    }
                    Note::End(r) => {
                        let Some(w) = self.natives().waiting.remove(&id) else { continue };
                        let r = if w.cancelled { Err(r.err().filter(|f| f.code == "cancelled").unwrap_or(Failure::new("cancelled", "Cancelled"))) } else { r };
                        match (r, w.done, w.fail) {
                            (Ok(a), Some(d), _) => d(self, a),
                            (Ok(_), None, _) => {}
                            (Err(f), _, Some(g)) => g(self, f),
                            // Cancelling is not a mistake that somebody forgot.
                            (Err(f), _, None) if f.code != "cancelled" => eprintln!("recur: {} failed and has no onError: {f}", w.what),
                            _ => {}
                        }
                    }
                }
            }
            if !more || start.elapsed() > TIME {
                return more;
            }
        }
    }

    /// `console.log`: everything to the terminal, and to the log file without what may be private.
    pub fn console(&mut self, level: &'static str, parts: &[LogPart]) {
        let (mut all, mut safe) = (String::new(), String::new());
        for p in parts {
            let (a, s) = match p {
                LogPart::Source(t) => (t.to_string(), t.to_string()),
                LogPart::Text(Str::Static(t)) => (t.to_string(), t.to_string()),
                LogPart::Text(t) => (t.to_string(), hidden(t)),
                // Long numbers can be phone, card or identity numbers.
                LogPart::Num(n) if n.abs() >= 1e6 => (num(*n), hidden(&num(*n))),
                LogPart::Num(n) => (num(*n), num(*n)),
                LogPart::Bool(b) => (b.to_string(), b.to_string()),
            };
            all += &a;
            safe += &s;
        }
        // Writing to a closed terminal must not end the app, which `println!` would.
        use std::io::Write;
        let _ = if level == "info" { writeln!(std::io::stdout(), "{all}") } else { writeln!(std::io::stderr(), "{all}") };
        self.natives().engine.log(level, &safe);
    }
}

fn simple(done: Option<Done<()>>) -> Option<Done<Answer>> {
    done.map(|d| Box::new(move |st: &mut Store, _: Answer| d(st, ())) as Done<Answer>)
}

