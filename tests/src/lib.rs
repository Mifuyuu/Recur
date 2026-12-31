include!(concat!(env!("OUT_DIR"), "/apps.rs"));

use recur_runtime::{App, Session};
use std::path::{Path, PathBuf};

/// A folder for data that no other test uses, made anew every time.
pub fn folder() -> PathBuf {
    use std::sync::atomic::{AtomicU32, Ordering};
    static N: AtomicU32 = AtomicU32::new(0);
    let d = std::env::temp_dir().join(format!("recur-tests-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
    let _ = std::fs::remove_dir_all(&d);
    d
}

/// With the feature `live`: the same app, but run from its source.
#[cfg(feature = "live")]
pub fn as_run(app: &App) -> &'static App {
    use std::cell::RefCell;
    thread_local!(static BUILT: RefCell<Vec<(usize, recur_live::Build)>> = const { RefCell::new(Vec::new()) });
    recur_live::STACK.store(40_000_000, std::sync::atomic::Ordering::Relaxed);
    let at = app as *const App as usize;
    BUILT.with_borrow_mut(|b| {
        if !b.iter().any(|b| b.0 == at) {
            // Tests also open apps with other settings than their own.
            let dir = FOLDERS.iter().find(|f| std::ptr::fn_addr_eq(f.0.root, app.root)).expect("a known app").1;
            let mut made = recur_live::Builder::default().build(Path::new(dir)).unwrap_or_else(|f| panic!("{dir}: {}", f.diags[0].message));
            made.app = Box::leak(Box::new(App { root: made.app.root, sheet: made.app.sheet, fonts: made.app.fonts, images: made.app.images, drawings: made.app.drawings, ..*app }));
            b.push((at, made));
        }
        let b = &b.iter().find(|b| b.0 == at).unwrap().1;
        b.start();
        b.app
    })
}
#[cfg(not(feature = "live"))]
pub fn as_run(app: &App) -> &App {
    app
}

/// Opens an app for the first time on this computer.
pub fn open(app: &App) -> Session {
    open_in(app, &folder())
}
/// Opens an app whose requests for one place go to another, on this computer.
pub fn open_routed(app: &App, routes: &[(&str, &str)]) -> Session {
    // Later, the first request could already be on its way to the real place.
    let mut s = Session::prepared(as_run(app), (app.width, app.height), Some(folder()), |e| routes.iter().for_each(|r| e.reroute(r.0, r.1)));
    assert!(s.wait_native(10_000));
    s
}

/// A web server on this computer, for apps that ask one.
pub struct Server {
    pub at: String,
    seen: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}
pub struct Request {
    pub method: String,
    pub path: String,
    pub body: String,
    head: String,
}
impl Request {
    /// A header, by its name in small letters. Empty if there is none.
    pub fn header(&self, name: &str) -> &str {
        self.head.lines().skip(1).filter_map(|l| l.split_once(':')).find(|h| h.0.eq_ignore_ascii_case(name)).map_or("", |h| h.1.trim())
    }
}
/// Status, contents, how long to wait before, and further headers.
pub struct Answer(u16, Vec<u8>, std::time::Duration, String);
impl Answer {
    pub fn status(s: u16) -> Answer {
        Answer(s, Vec::new(), Default::default(), String::new())
    }
    pub fn error(s: u16, body: &str) -> Answer {
        Answer(s, body.as_bytes().to_vec(), Default::default(), String::new())
    }
    pub fn with_headers(body: &str, headers: &str) -> Answer {
        Answer(200, body.as_bytes().to_vec(), Default::default(), headers.to_string())
    }
    pub fn later(after: std::time::Duration) -> Answer {
        Answer(200, Vec::new(), after, String::new())
    }
}
impl Answer {
    pub fn moved(to: &str) -> Answer {
        Answer(302, Vec::new(), Default::default(), format!("Location: {to}\r\n"))
    }
}
impl From<Vec<u8>> for Answer {
    fn from(b: Vec<u8>) -> Answer {
        Answer(200, b, Default::default(), String::new())
    }
}
impl From<&str> for Answer {
    fn from(t: &str) -> Answer {
        t.to_string().into()
    }
}
impl From<String> for Answer {
    fn from(t: String) -> Answer {
        t.into_bytes().into()
    }
}
impl Server {
    pub fn new(f: impl Fn(&Request) -> Answer + Send + Sync + 'static) -> Server {
        use std::io::{BufRead, BufReader, Read, Write};
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let at = format!("http://{}", l.local_addr().unwrap());
        let (f, seen) = (std::sync::Arc::new(f), std::sync::Arc::<std::sync::atomic::AtomicUsize>::default());
        let count = seen.clone();
        std::thread::spawn(move || {
            for mut c in l.incoming().flatten() {
                let (f, count) = (f.clone(), count.clone());
                std::thread::spawn(move || {
                    let mut r = BufReader::new(c.try_clone().unwrap());
                    loop {
                        let mut head = String::new();
                        while !head.ends_with("\r\n\r\n") {
                            if r.read_line(&mut head).map_or(true, |n| n == 0) {
                                return;
                            }
                        }
                        let mut first = head.split(' ').map(String::from);
                        let mut q = Request { method: first.next().unwrap(), path: first.next().unwrap(), body: String::new(), head };
                        let mut body = vec![0; q.header("content-length").parse().unwrap_or(0)];
                        let _ = r.read_exact(&mut body);
                        q.body = String::from_utf8(body).unwrap();
                        count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        let Answer(status, body, after, more) = f(&q);
                        std::thread::sleep(after);
                        if write!(c, "HTTP/1.1 {status} X\r\nContent-Length: {}\r\n{more}\r\n", body.len()).and_then(|_| c.write_all(&body)).is_err() {
                            return;
                        }
                    }
                });
            }
        });
        Server { at, seen }
    }
    pub fn count(&self) -> usize {
        self.seen.load(std::sync::atomic::Ordering::SeqCst)
    }
}

/// Opens an app that may have been used before, and waits until it has read its files.
pub fn open_in(app: &App, data: &Path) -> Session {
    let mut s = Session::with_data(as_run(app), (app.width, app.height), Some(data.to_path_buf()));
    assert!(s.wait_native(10_000));
    s
}

/// Pictures are unpacked by a program of its own. The one with the tests is not made for that.
pub fn use_helper(program: &str) {
    *recur_native::apart::HELPER.lock().unwrap() = Some(program.into());
}
/// One of the pictures in `files`.
pub fn file(name: &str) -> Vec<u8> {
    std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("files").join(name)).unwrap()
}
