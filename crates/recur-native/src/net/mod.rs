//! Requests to the places an app declares, and nowhere else. Answers are held in memory as a whole, so
//! they have a limit in size and in time, and a slow place never keeps the window waiting.
pub mod address;
#[cfg(not(windows))]
#[path = "client.rs"]
mod client;
#[cfg(windows)]
#[path = "winhttp.rs"]
mod client;

use crate::Failure;
use address::Address;
pub(crate) use client::Client;
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Requests under way at the same time, and with those that wait.
pub const RUNNING: usize = 4;
pub const WAITING: usize = 64;
/// Redirects followed for one request.
const HOPS: usize = 5;
/// How long making a connection may take. The whole request has the time that the app gave it.
const CONNECT: Duration = Duration::from_secs(10);
pub const USUAL_TIME: Duration = Duration::from_secs(30);
pub const LONGEST_TIME: Duration = Duration::from_secs(600);
const AGENT: &str = concat!("Recur/", env!("CARGO_PKG_VERSION"));
/// Most text in the headers of one request or response.
pub(super) const HEADERS: usize = 16 * 1024;
/// Most bytes kept from an HTTP error body (4xx/5xx).
pub(super) const ERROR_BODY_LIMIT: usize = 64 * 1024;
/// Longest wait for that body. The status is known by then, and a server that stalls may not hold it up.
pub(super) const ERROR_BODY_TIME: Duration = Duration::from_secs(2);

pub const METHODS: [&str; 5] = ["GET", "POST", "PUT", "PATCH", "DELETE"];

pub struct Request {
    pub method: &'static str,
    pub address: String,
    pub headers: Vec<(String, String)>,
    /// What it is (`application/json`), and the text itself.
    pub body: Option<(&'static str, String)>,
    pub time: Duration,
}

/// One response header, with its name in lowercase.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Header {
    pub name: String,
    pub value: String,
}

/// What came with an answer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reply {
    pub status: u16,
    /// Where it came from in the end, after redirects.
    pub address: String,
    /// Response headers sent by the server, with lowercase names.
    pub headers: Vec<Header>,
}

/// Headers that say how the connection works. An app that could set them could say one thing to a
/// server and another to those in between.
pub fn header_ok(name: &str) -> bool {
    const KEPT: [&str; 11] = ["host", "content-length", "transfer-encoding", "connection", "keep-alive", "upgrade", "te", "trailer", "expect", "accept-encoding", "content-encoding"];
    let n = name.to_ascii_lowercase();
    !n.is_empty() && n.len() <= 100 && n.bytes().all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b)) && !KEPT.contains(&n.as_str()) && !n.starts_with("proxy-")
}
fn value_ok(v: &str) -> bool {
    v.bytes().all(|b| b == b'\t' || (0x20..0x7f).contains(&b))
}

/// The switch that ends a request, from any thread.
#[derive(Default)]
pub(crate) struct Stop {
    on: AtomicBool,
    /// Wakes whoever is waiting for the network.
    wake: Mutex<Option<Box<dyn FnOnce() + Send>>>,
}
impl Stop {
    pub fn stop(&self) {
        self.on.store(true, SeqCst);
        let w = self.wake.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some(w) = w {
            w();
        }
    }
    pub fn is_on(&self) -> bool {
        self.on.load(SeqCst)
    }
    /// `f` runs once if the request is stopped from now on, or at once if it already was.
    fn on_stop(&self, f: Option<Box<dyn FnOnce() + Send>>) {
        *self.wake.lock().unwrap_or_else(|e| e.into_inner()) = f;
        if self.is_on() {
            self.stop();
        }
    }
}

/// One step of a request, for the system's side.
struct Step<'a, 's> {
    method: &'a str,
    address: &'a Address,
    headers: &'a [(String, String)],
    body: Option<&'a (&'static str, String)>,
    until: Instant,
    limit: usize,
    /// Takes the answer bit by bit instead of keeping it in memory.
    sink: Option<&'a RefCell<Sink<'s>>>,
    stop: &'a Stop,
}
pub(crate) type Sink<'a> = &'a mut dyn FnMut(&[u8]) -> Result<(), Failure>;
impl Step<'_, '_> {
    fn left(&self) -> Duration {
        self.until.saturating_duration_since(Instant::now())
    }
    /// What this side asks for besides the app's own headers. Files come as they are.
    fn own_header(&self) -> (&'static str, &'static str) {
        if self.sink.is_some() { ("Accept", FILES) } else { ("Accept-Encoding", "gzip") }
    }
}
struct Got {
    status: u16,
    /// `Location`
    to: Option<String>,
    /// Response headers (lowercase names).
    headers: Vec<Header>,
    /// Response bytes (2xx, or capped error body on 4xx/5xx). Still packed if it came like that.
    body: Vec<u8>,
    /// `Content-Encoding`
    packed: Option<String>,
}

/// Servers that have a picture in several kinds choose by this.
const FILES: &str = "image/webp,image/png,image/jpeg,*/*;q=0.5";

/// Unpacks an answer. The limit holds for what comes out, because little can become very much.
fn unpack(b: Vec<u8>, how: Option<&str>, limit: usize) -> Result<Vec<u8>, Failure> {
    use std::io::Read;
    match how.map(|h| h.trim().to_ascii_lowercase()).as_deref() {
        None | Some("" | "identity") => Ok(b),
        Some("gzip" | "x-gzip") => {
            let mut out = Vec::new();
            flate2::read::MultiGzDecoder::new(&b[..]).take(limit as u64 + 1).read_to_end(&mut out).map_err(|_| failed("bad_answer", "damaged gzip"))?;
            if out.len() > limit { Err(failed("too_large", "unpacked answer")) } else { Ok(out) }
        }
        Some(_) => Err(failed("bad_answer", "unknown packing")),
    }
}

/// The text of an error, as far as it came. Unlike an answer it is still of use when its end is missing.
fn error_text(mut b: Vec<u8>, how: Option<&str>, limit: usize) -> String {
    use std::io::Read;
    match how.map(|h| h.trim().to_ascii_lowercase()).as_deref() {
        None | Some("" | "identity") => {}
        Some("gzip" | "x-gzip") => {
            let mut out = Vec::new();
            // What was unpacked before a mistake stays in `out`.
            let _ = flate2::read::MultiGzDecoder::new(&b[..]).take(limit as u64).read_to_end(&mut out);
            b = out;
        }
        Some(_) => return String::new(),
    }
    if b.starts_with(b"\xef\xbb\xbf") {
        b.drain(..3);
    }
    // The cut can be in the middle of a letter.
    if let Some(e) = std::str::from_utf8(&b).err().filter(|e| e.error_len().is_none()) {
        b.truncate(e.valid_up_to());
    }
    String::from_utf8(b).unwrap_or_default()
}

/// Whether the app may talk to this place.
fn allowed(permissions: &[&str], a: &Address) -> bool {
    let o = a.origin();
    permissions.iter().any(|p| p.strip_prefix("network:") == Some(&o))
}

/// Looks at a request before it is put in the queue.
pub(crate) fn check(permissions: &[&str], r: &Request, limit: usize) -> Result<Address, Failure> {
    // Said first, so that an app without the right learns nothing more.
    if !permissions.iter().any(|p| p.starts_with("network:")) {
        return Err(Failure::known("denied").detail("needs network:<address>"));
    }
    let a = Address::parse(&r.address).ok_or(Failure::known("bad_address"))?;
    if !allowed(permissions, &a) {
        return Err(Failure::known("denied").detail("the address is not one the app declared"));
    }
    if !METHODS.contains(&r.method) || !r.headers.iter().all(|(n, v)| header_ok(n) && value_ok(v)) || r.headers.iter().map(|(n, v)| n.len() + v.len() + 4).sum::<usize>() > HEADERS {
        return Err(Failure::known("bad_header"));
    }
    if r.body.as_ref().is_some_and(|b| b.1.len() > limit) {
        return Err(Failure::known("too_large").detail("request"));
    }
    Ok(a)
}

fn failed(code: &'static str, detail: impl Into<String>) -> Failure {
    Failure::known(code).detail(detail)
}

/// Everything about a request but what is asked: who asks, for how long and how much.
pub(crate) struct Terms<'a> {
    pub client: &'a Client,
    pub permissions: &'a [&'a str],
    pub until: Instant,
    pub limit: usize,
    pub stop: &'a Stop,
    #[cfg(feature = "reroute")]
    pub routes: &'a [(String, String)],
}

/// Returns the text of the answer.
pub(crate) fn run(t: &Terms, a: Address, r: Request) -> Result<(String, Reply), Failure> {
    let (mut b, r) = go(t, a, r, None)?;
    if b.starts_with(b"\xef\xbb\xbf") {
        b.drain(..3);
    }
    Ok((String::from_utf8(b).map_err(|_| failed("bad_answer", "not UTF-8"))?, r))
}
/// Hands the answer on bit by bit, exactly as the server has it.
#[cfg(any(feature = "pictures", feature = "update"))]
pub(crate) fn save(t: &Terms, a: Address, sink: Sink) -> Result<Reply, Failure> {
    let r = Request { method: "GET", address: String::new(), headers: Vec::new(), body: None, time: Duration::ZERO };
    go(t, a, r, Some(&RefCell::new(sink))).map(|r| r.1)
}

/// Asks, and follows redirects to places that were declared too.
fn go(t: &Terms, mut a: Address, r: Request, sink: Option<&RefCell<Sink>>) -> Result<(Vec<u8>, Reply), Failure> {
    let Terms { client, permissions, until, limit, stop, .. } = *t;
    let Request { mut method, mut headers, mut body, .. } = r;
    for _ in 0..=HOPS {
        if stop.is_on() {
            return Err(Failure::known("cancelled"));
        }
        if until <= Instant::now() {
            return Err(Failure::known("timeout"));
        }
        #[cfg(feature = "reroute")]
        let real = t.routes.iter().find(|r| r.0 == a.origin()).and_then(|r| Address::parse(&(r.1.clone() + &a.path)));
        #[cfg(feature = "reroute")]
        let address = real.as_ref().unwrap_or(&a);
        #[cfg(not(feature = "reroute"))]
        let address = &a;
        let got = client.send(&Step { method, address, headers: &headers, body: body.as_ref(), until, limit, sink, stop });
        stop.on_stop(None);
        // However it ended, being told to stop is the reason that counts.
        if stop.is_on() {
            return Err(Failure::known("cancelled"));
        }
        let got = got?;
        match (got.status, got.to) {
            (301 | 302 | 303 | 307 | 308, Some(to)) => {
                let next = a.join(&to).ok_or(failed("bad_answer", "redirect to no address"))?;
                if !allowed(permissions, &next) {
                    return Err(failed("redirected", format!("status {}", got.status)));
                }
                // As browsers do it.
                if got.status == 303 || matches!(got.status, 301 | 302) && method == "POST" {
                    method = "GET";
                    body = None;
                }
                // Keys and the like were meant for the first place only.
                if next.origin() != a.origin() {
                    headers.clear();
                }
                a = next;
            }
            (200..=299, _) => {
                let reply = Reply { status: got.status, address: a.to_string(), headers: got.headers };
                return Ok((unpack(got.body, got.packed.as_deref(), limit)?, reply));
            }
            (s, _) => {
                let mut f = failed("http", format!("status {s}"));
                f.status = s;
                f.body = error_text(got.body, got.packed.as_deref(), limit.min(ERROR_BODY_LIMIT));
                return Err(f);
            }
        }
    }
    Err(failed("bad_answer", "too many redirects"))
}
