//! The network on Windows: WinHTTP, which is part of the system. It brings the certificates, the proxy
//! settings and the encryption, and Windows Update keeps all of that current without a new version of
//! the app. The library is only loaded when an app asks for something.
use super::{failed, Got, Step, AGENT, CONNECT};
use crate::Failure;
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use std::sync::atomic::AtomicPtr;
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

type Handle = *mut c_void;
type Callback = unsafe extern "system" fn(Handle, usize, u32, *mut c_void, u32);

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryExW(name: *const u16, file: Handle, flags: u32) -> Handle;
    fn GetProcAddress(library: Handle, name: *const u8) -> *mut c_void;
    fn GetLastError() -> u32;
}
/// Look for the library in the system's own folder only.
const SYSTEM32: u32 = 0x800;

macro_rules! library {
    ($($field:ident $name:literal ($($t:ty),*) -> $r:ty;)*) => {
        struct Library { $($field: unsafe extern "system" fn($($t),*) -> $r,)* }
        impl Library {
            fn load() -> Option<Library> {
                // SAFETY: the names end in 0, and the types are those that Microsoft documents for them.
                unsafe {
                    let l = LoadLibraryExW(wide("winhttp.dll").as_ptr(), null_mut(), SYSTEM32);
                    if l.is_null() {
                        return None;
                    }
                    Some(Library { $($field: {
                        let p = GetProcAddress(l, concat!($name, "\0").as_ptr());
                        if p.is_null() {
                            return None;
                        }
                        std::mem::transmute::<*mut c_void, unsafe extern "system" fn($($t),*) -> $r>(p)
                    },)* })
                }
            }
        }
    };
}
library! {
    open "WinHttpOpen" (*const u16, u32, *const u16, *const u16, u32) -> Handle;
    connect "WinHttpConnect" (Handle, *const u16, u16, u32) -> Handle;
    request "WinHttpOpenRequest" (Handle, *const u16, *const u16, *const u16, *const u16, *const *const u16, u32) -> Handle;
    option "WinHttpSetOption" (Handle, u32, *const c_void, u32) -> i32;
    timeouts "WinHttpSetTimeouts" (Handle, i32, i32, i32, i32) -> i32;
    callback "WinHttpSetStatusCallback" (Handle, Option<Callback>, u32, usize) -> isize;
    send "WinHttpSendRequest" (Handle, *const u16, u32, *const c_void, u32, u32, usize) -> i32;
    receive "WinHttpReceiveResponse" (Handle, *mut c_void) -> i32;
    query "WinHttpQueryHeaders" (Handle, u32, *const u16, *mut c_void, *mut u32, *mut u32) -> i32;
    read "WinHttpReadData" (Handle, *mut c_void, u32, *mut u32) -> i32;
    close "WinHttpCloseHandle" (Handle) -> i32;
}
fn library() -> Result<&'static Library, Failure> {
    static L: OnceLock<Option<Library>> = OnceLock::new();
    L.get_or_init(Library::load).as_ref().ok_or(failed("no_connection", "no winhttp"))
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// What the system said last about a request.
#[derive(Clone, Copy, PartialEq)]
enum Said { Nothing, Sent, Headers, Read(u32), Error(u32) }
struct Talk {
    said: Mutex<(Said, bool)>,
    news: Condvar,
    /// The system writes here, so it has to live until the request is closed for good.
    buffer: Mutex<Box<[u8]>>,
    body: Vec<u8>,
}

/// Runs on threads of the system.
unsafe extern "system" fn hear(_: Handle, talk: usize, what: u32, info: *mut c_void, size: u32) {
    if talk == 0 {
        return;
    }
    // SAFETY: the number is an `Arc<Talk>` that `Open` gave away. It is taken back below, with the last
    // call there is for a handle.
    let t = &*(talk as *const Talk);
    let said = match what {
        0x0040_0000 => Said::Sent,
        0x0002_0000 => Said::Headers,
        0x0008_0000 => Said::Read(size),
        // WINHTTP_ASYNC_RESULT: which call it was, and the error.
        0x0020_0000 if !info.is_null() => Said::Error(*(info as *const usize).add(1) as u32),
        0x0000_0800 => {
            t.said.lock().unwrap_or_else(|e| e.into_inner()).1 = true;
            t.news.notify_all();
            drop(Arc::from_raw(talk as *const Talk));
            return;
        }
        _ => return,
    };
    t.said.lock().unwrap_or_else(|e| e.into_inner()).0 = said;
    t.news.notify_all();
}

/// A handle that is closed when it goes away.
struct Owned(&'static Library, Handle);
impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: opened by the same library, and closed only here.
        unsafe { (self.0.close)(self.1) };
    }
}
impl Owned {
    fn new(l: &'static Library, h: Handle) -> Result<Owned, Failure> {
        // SAFETY: only reads a number.
        if h.is_null() { Err(why(unsafe { GetLastError() })) } else { Ok(Owned(l, h)) }
    }
    fn set(&self, option: u32, value: u32) -> bool {
        // SAFETY: these options all take one 32-bit number.
        unsafe { (self.0.option)(self.1, option, &value as *const u32 as *const c_void, 4) != 0 }
    }
}

/// Belongs to one thread. The session keeps connections for the next request.
pub struct Client {
    session: AtomicPtr<c_void>,
}
impl Drop for Client {
    fn drop(&mut self) {
        let s = *self.session.get_mut();
        if let (false, Ok(l)) = (s.is_null(), library()) {
            drop(Owned(l, s));
        }
    }
}

const ASYNC: u32 = 0x1000_0000;
const SECURE: u32 = 0x0080_0000;
/// The path is escaped already.
const AS_IT_IS: u32 = 0x40;

fn why(code: u32) -> Failure {
    let name = match code {
        12002 => "timeout",
        // Names, connections, and connections that break off.
        12007 | 12029 | 12030 | 12180 | 12166 | 12167 | 12178 => "no_connection",
        // All of what can be wrong with a certificate, or with the encryption as such.
        12175 | 12037 | 12038 | 12044 | 12045 | 12055 | 12056 | 12057 | 12157 | 12169 | 12170 | 12179 => "certificate",
        // Headers without end, damaged packing, and answers that are not HTTP.
        12152 | 12150 | 12181 | 12182 | 12183 | 12184 | 11 | 13 => "bad_answer",
        12005 | 12006 => "bad_address",
        _ => "no_connection",
    };
    failed(name, format!("winhttp {code}"))
}

struct Open<'a, 's> {
    request: Owned,
    talk: Arc<Talk>,
    s: &'a Step<'a, 's>,
}
impl Drop for Open<'_, '_> {
    fn drop(&mut self) {
        // Nothing to hear any more; the handle closes right after this.
        self.s.stop.on_stop(None);
    }
}
impl Open<'_, '_> {
    /// Waits until the system has done what it was asked to, or the time is up, or nobody wants it any more.
    fn wait(&self, started: i32) -> Result<Said, Failure> {
        self.wait_until(started, self.s.until)
    }
    fn wait_until(&self, started: i32, until: Instant) -> Result<Said, Failure> {
        if started == 0 {
            // SAFETY: only reads a number.
            return Err(why(unsafe { GetLastError() }));
        }
        let mut g = self.talk.said.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            match std::mem::replace(&mut g.0, Said::Nothing) {
                Said::Nothing => {}
                Said::Error(e) => return Err(why(e)),
                said => return Ok(said),
            }
            if self.s.stop.is_on() {
                return Err(Failure::known("cancelled"));
            }
            let left = until.saturating_duration_since(Instant::now());
            if left == Duration::ZERO {
                return Err(Failure::known("timeout"));
            }
            g = self.talk.news.wait_timeout(g, left).unwrap_or_else(|e| e.into_inner()).0;
        }
    }
    fn header(&self, l: &Library, which: u32) -> Option<String> {
        let mut size = 0u32;
        // SAFETY: the first call only tells the size in bytes, the second fills a buffer of that size.
        unsafe {
            (l.query)(self.request.1, which, null(), null_mut(), &mut size, null_mut());
            if size == 0 || size > 1 << 16 {
                return None;
            }
            let mut b = vec![0u16; size as usize / 2 + 1];
            if (l.query)(self.request.1, which, null(), b.as_mut_ptr() as *mut c_void, &mut size, null_mut()) == 0 {
                return None;
            }
            b.truncate(size as usize / 2);
            String::from_utf16(&b).ok()
        }
    }
}

impl Client {
    pub fn new() -> Client {
        Client { session: AtomicPtr::new(null_mut()) }
    }

    fn session(&self, l: &'static Library) -> Result<Handle, Failure> {
        use std::sync::atomic::Ordering::Relaxed;
        let old = self.session.load(Relaxed);
        if !old.is_null() {
            return Ok(old);
        }
        let agent = wide(AGENT);
        // SAFETY: texts end in 0. 4 follows the proxy settings of the person; Windows before 8.1 only knows 0.
        let h = unsafe {
            let h = (l.open)(agent.as_ptr(), 4, null(), null(), ASYNC);
            if h.is_null() { (l.open)(agent.as_ptr(), 0, null(), null(), ASYNC) } else { h }
        };
        let o = Owned::new(l, h)?;
        // TLS 1.2 and 1.3; systems that do not know 1.3 take 1.2 alone.
        if !o.set(84, 0x800 | 0x2000) && !o.set(84, 0x800) {
            return Err(failed("certificate", "no TLS 1.2"));
        }
        std::mem::forget(o);
        self.session.store(h, Relaxed);
        Ok(h)
    }

    pub(super) fn send(&self, s: &Step) -> Result<Got, Failure> {
        let l = library()?;
        let session = self.session(l)?;
        let host = wide(&s.address.host);
        let (verb, path) = (wide(s.method), wide(&s.address.path));
        // SAFETY: handles are alive, and texts end in 0 and outlive the calls.
        let place = Owned::new(l, unsafe { (l.connect)(session, host.as_ptr(), s.address.port, 0) })?;
        let flags = AS_IT_IS | if s.address.secure { SECURE } else { 0 };
        let request = Owned::new(l, unsafe { (l.request)(place.1, verb.as_ptr(), path.as_ptr(), null(), null(), null(), flags) })?;
        let ms = |d: Duration| d.as_millis().clamp(1, i32::MAX as u128) as i32;
        let left = s.left();
        // SAFETY: only numbers.
        unsafe { (l.timeouts)(request.1, ms(left.min(CONNECT)), ms(left.min(CONNECT)), ms(left), ms(left)) };
        // Redirects are looked at here first. No cookies, and never the person's Windows password.
        if !request.set(88, 0) || !request.set(63, 1 | 2 | 4) || !request.set(77, 2) {
            return Err(failed("no_connection", "options"));
        }
        if s.address.is_here() {
            // WINHTTP_PROXY_INFO: no proxy between this computer and itself.
            let none: [usize; 3] = [1, 0, 0];
            // SAFETY: three fields of 8 bytes, the first of them a 32-bit number and padding.
            unsafe { (l.option)(request.1, 38, none.as_ptr() as *const c_void, 24) };
        }

        let body = s.body.map_or(Vec::new(), |b| b.1.as_bytes().to_vec());
        let talk = Arc::new(Talk { said: Mutex::new((Said::Nothing, false)), news: Condvar::new(), buffer: Mutex::new(vec![0; 16 * 1024].into()), body });
        let given = Arc::into_raw(talk.clone()) as usize;
        // SAFETY: `hear` has the type the system expects, and `given` stays alive until it hears that the
        // handle is closed, which always comes once the callback and this number are set.
        unsafe {
            let set = (l.option)(request.1, 45, &given as *const usize as *const c_void, 8) != 0;
            if !set || (l.callback)(request.1, Some(hear), 0xffff_ffff, 0) == -1 {
                drop(Arc::from_raw(given as *const Talk));
                return Err(failed("no_connection", "callback"));
            }
        }
        let o = Open { request, talk, s };
        let news = o.talk.clone();
        s.stop.on_stop(Some(Box::new(move || {
            // Taking the lock first makes sure that whoever waits is really waiting.
            drop(news.said.lock());
            news.news.notify_all();
        })));

        let own = s.own_header();
        let mut headers = format!("{}: {}\r\n", own.0, own.1);
        for (n, v) in s.headers {
            headers += &format!("{n}: {v}\r\n");
        }
        if let (Some((kind, _)), false) = (s.body, s.headers.iter().any(|h| h.0.eq_ignore_ascii_case("content-type"))) {
            headers += &format!("Content-Type: {kind}\r\n");
        }
        let headers: Vec<u16> = headers.encode_utf16().collect();
        let (n, data) = (o.talk.body.len() as u32, if o.talk.body.is_empty() { null() } else { o.talk.body.as_ptr() as *const c_void });
        // SAFETY: `body` belongs to `talk`, which lives until the handle is closed.
        o.wait(unsafe { (l.send)(o.request.1, headers.as_ptr(), headers.len() as u32, data, n, n, given) })?;
        o.wait(unsafe { (l.receive)(o.request.1, null_mut()) })?;

        let (mut status, mut four) = (0u32, 4u32);
        // SAFETY: asks for the status as a number, into 4 bytes.
        if unsafe { (l.query)(o.request.1, 19 | 0x2000_0000, null(), &mut status as *mut u32 as *mut c_void, &mut four, null_mut()) } == 0 {
            return Err(failed("bad_answer", "no status"));
        }
        let to = if (300..400).contains(&status) { o.header(l, 33) } else { None };
        let packed = o.header(l, 29);
        let mut resp_headers = Vec::new();
        if let Some(raw) = o.header(l, 22) {
            let mut total = 0usize;
            for line in raw.split("\r\n").skip(1) {
                if let Some((n, v)) = line.split_once(':') {
                    let n = n.trim().to_ascii_lowercase();
                    let v = v.trim().to_string();
                    total += n.len() + v.len();
                    if total > super::HEADERS {
                        break;
                    }
                    if !n.is_empty() {
                        resp_headers.push(super::Header { name: n, value: v });
                    }
                }
            }
        }
        let mut out = Vec::new();
        if (200..300).contains(&status) {
            let size = o.header(l, 5).and_then(|v| v.trim().parse::<u64>().ok());
            if size.is_some_and(|n| n > s.limit as u64) {
                return Err(failed("too_large", "answer"));
            }
            if s.sink.is_none() {
                out.reserve_exact(size.unwrap_or(0) as usize);
            } else if packed.as_deref().is_some_and(|p| !p.eq_ignore_ascii_case("identity")) {
                return Err(failed("bad_answer", "packed, though nobody asked for that"));
            }
            let mut n_all = 0;
            loop {
                let (p, n) = {
                    let mut b = o.talk.buffer.lock().unwrap_or_else(|e| e.into_inner());
                    (b.as_mut_ptr(), b.len() as u32)
                };
                // SAFETY: the buffer belongs to `talk` too, and nobody looks at it until the system says that
                // it is done.
                let Said::Read(got) = o.wait(unsafe { (l.read)(o.request.1, p as *mut c_void, n, null_mut()) })? else { return Err(failed("bad_answer", "order")) };
                if got == 0 {
                    break;
                }
                n_all += got as usize;
                if n_all > s.limit {
                    return Err(failed("too_large", "answer"));
                }
                let b = o.talk.buffer.lock().unwrap_or_else(|e| e.into_inner());
                match s.sink {
                    Some(sink) => (sink.borrow_mut())(&b[..got as usize])?,
                    None => out.extend_from_slice(&b[..got as usize]),
                }
            }
            // A connection that broke off must not look like a short answer.
            if size.is_some_and(|n| (n_all as u64) < n) {
                return Err(failed("no_connection", "cut off"));
            }
        } else if status >= 400 && s.sink.is_none() {
            let cap = s.limit.min(super::ERROR_BODY_LIMIT);
            let end = s.until.min(Instant::now() + super::ERROR_BODY_TIME);
            loop {
                let left = cap.saturating_sub(out.len());
                if left == 0 {
                    break;
                }
                let (p, n) = {
                    let mut b = o.talk.buffer.lock().unwrap_or_else(|e| e.into_inner());
                    (b.as_mut_ptr(), (b.len().min(left)) as u32)
                };
                // SAFETY: as above.
                let Ok(Said::Read(got)) = o.wait_until(unsafe { (l.read)(o.request.1, p as *mut c_void, n, null_mut()) }, end) else { break };
                if got == 0 {
                    break;
                }
                let b = o.talk.buffer.lock().unwrap_or_else(|e| e.into_inner());
                out.extend_from_slice(&b[..got as usize]);
            }
        }
        Ok(Got { status: status as u16, to, headers: resp_headers, body: out, packed: packed.filter(|_| s.sink.is_none()) })
    }
}
