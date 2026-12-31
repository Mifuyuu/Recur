//! The network against servers on this computer: what is allowed, what is refused, and what happens
//! when a server is slow, wrong or hostile. Runs on Linux and on Windows (there with WinHTTP).
#![cfg(feature = "network")]
use recur_native::net::Request;
use recur_native::*;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

type Seen = Arc<Mutex<Vec<String>>>;

/// A server. `f` gets each request as text, and the connection to answer on.
fn server(f: impl Fn(&str, &mut dyn Wire) + Send + Sync + 'static) -> (String, Seen) {
    serve(None, f)
}
trait Wire: Read + Write {}
impl<T: Read + Write> Wire for T {}

fn serve(tls: Option<Arc<rustls::ServerConfig>>, f: impl Fn(&str, &mut dyn Wire) + Send + Sync + 'static) -> (String, Seen) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    let seen = Seen::default();
    let (f, s, t) = (Arc::new(f), seen.clone(), tls.clone());
    std::thread::spawn(move || {
        for c in l.incoming().flatten() {
            let (f, s, t) = (f.clone(), s.clone(), t.clone());
            std::thread::spawn(move || {
                let _ = c.set_read_timeout(Some(Duration::from_secs(20)));
                match t {
                    Some(t) => talk(&mut rustls::StreamOwned::new(rustls::ServerConnection::new(t).unwrap(), c), &*f, &s),
                    None => talk(&mut { c }, &*f, &s),
                }
            });
        }
    });
    (if tls.is_some() { format!("https://localhost:{port}") } else { format!("http://127.0.0.1:{port}") }, seen)
}
fn talk(c: &mut dyn Wire, f: &dyn Fn(&str, &mut dyn Wire), seen: &Seen) {
    loop {
        let (mut b, mut one) = (Vec::new(), [0u8; 1]);
        while !b.ends_with(b"\r\n\r\n") {
            match c.read(&mut one) { Ok(1) => b.push(one[0]), _ => return }
        }
        let mut t = String::from_utf8_lossy(&b).to_string();
        let n = t.to_ascii_lowercase().lines().find_map(|l| l.strip_prefix("content-length:").map(|n| n.trim().parse::<usize>().unwrap())).unwrap_or(0);
        let mut body = vec![0; n];
        if c.read_exact(&mut body).is_err() {
            return;
        }
        t += &String::from_utf8_lossy(&body);
        seen.lock().unwrap().push(t.clone());
        f(&t, c);
        let _ = c.flush();
        if t.starts_with("GET /close") {
            return;
        }
    }
}
fn ok(c: &mut dyn Wire, body: &[u8]) {
    answer(c, "200 OK", "", body)
}
fn answer(c: &mut dyn Wire, status: &str, headers: &str, body: &[u8]) {
    let _ = c.write_all(format!("HTTP/1.1 {status}\r\n{headers}Content-Length: {}\r\n\r\n", body.len()).as_bytes());
    let _ = c.write_all(body);
}

/// `RECUR_WINE=1` when this runs in Wine, whose WinHTTP differs in two places.
fn wine() -> bool {
    std::env::var_os("RECUR_WINE").is_some()
}
fn engine(origins: &[&str]) -> Engine {
    let list: Vec<&'static str> = origins.iter().map(|o| &*format!("network:{o}").leak()).collect();
    Engine::new(Setup { id: "", permissions: list.leak(), limit: 1 << 20, net_limit: 100_000, encrypt: false, data: None })
}
fn get(to: impl Into<String>) -> Request {
    Request { method: "GET", address: to.into(), headers: Vec::new(), body: None, time: Duration::from_secs(20) }
}
fn finish(e: &Engine, id: u64) -> Result<(String, net::Reply), Failure> {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(30) {
        for (i, n) in e.poll(16).0 {
            if let (true, Note::End(r)) = (i == id, n) {
                return r.map(|a| match a { Answer::Fetched(Err(t), r) => (t, r), _ => panic!("not text") });
            }
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    panic!("no answer");
}
#[track_caller]
fn code(e: &Engine, r: Request) -> &'static str {
    let id = e.fetch(r, None);
    finish(e, id).err().map_or("ok", |f| f.code)
}

#[test]
fn asks_and_answers() {
    let (at, seen) = server(|t, c| match t.split(' ').nth(1).unwrap() {
        "/empty" => answer(c, "204 No Content", "", b""),
        "/parts" => {
            let _ = c.write_all(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n4\r\none \r\n3\r\ntwo\r\n0\r\n\r\n");
        }
        "/mark" => ok(c, b"\xef\xbb\xbfx"),
        _ => ok(c, "สวัสดี".as_bytes()),
    });
    let e = engine(&[&at]);
    let id = e.fetch(get(format!("{at}/ก?q=1 2")), None);
    let (text, reply) = finish(&e, id).unwrap();
    assert_eq!((text.as_str(), reply.status, reply.address), ("สวัสดี", 200, format!("{at}/%E0%B8%81?q=1%202")));
    let first = seen.lock().unwrap()[0].to_ascii_lowercase();
    assert!(first.starts_with("get /%e0%b8%81?q=1%202 http/1.1\r\n") && first.contains("accept-encoding: gzip\r\n") && first.contains("user-agent: recur/"), "{first}");
    assert!(!first.contains("cookie") && !first.contains("referer") && !first.contains("authorization"), "{first}");
    for (p, want) in [("/empty", ""), ("/parts", "one two"), ("/mark", "x")] {
        let id = e.fetch(get(format!("{at}{p}")), None);
        assert_eq!(finish(&e, id).unwrap().0, want, "{p}");
    }
    for method in ["POST", "PUT", "PATCH", "DELETE"] {
        let r = Request { method, headers: vec![("X-Key".into(), "a b".into())], body: Some(("application/json", "{\"ก\":1}".into())), ..get(format!("{at}/send")) };
        let id = e.fetch(r, None);
        finish(&e, id).unwrap();
        let t = seen.lock().unwrap().last().unwrap().clone();
        let head = t.to_ascii_lowercase();
        assert!(t.starts_with(&format!("{method} /send ")) && t.ends_with("\r\n\r\n{\"ก\":1}") && head.contains("content-type: application/json\r\n") && head.contains("x-key: a b\r\n") && head.contains("content-length: 9\r\n"), "{t}");
    }
    // A kind that the app names itself is sent once, and is the app's.
    let r = Request { method: "POST", headers: vec![("Content-Type".into(), "text/csv".into())], body: Some(("text/plain; charset=utf-8", "a,b".into())), ..get(&at) };
    let id = e.fetch(r, None);
    finish(&e, id).unwrap();
    let t = seen.lock().unwrap().last().unwrap().to_ascii_lowercase();
    assert!(t.matches("content-type").count() == 1 && t.contains("content-type: text/csv\r\n"), "{t}");
}

#[test]
fn only_declared_places_are_asked() {
    let (one, a) = server(|_, c| ok(c, b"one"));
    let (two, b) = server(|_, c| ok(c, b"two"));
    let e = engine(&[&one]);
    assert_eq!(code(&e, get(&one)), "ok");
    let port = one.rsplit(':').next().unwrap().to_string();
    for to in [two.clone(), format!("http://localhost:{port}"), format!("https://127.0.0.1:{port}"), "https://example.com".into(), format!("http://127.0.0.1.example.com:{port}"), "http://127.0.0.1:1".into()] {
        assert_eq!(code(&e, get(&to)), "denied", "{to}");
    }
    for to in [format!("http://127.0.0.1:{port}@example.com"), format!("http://x@127.0.0.1:{port}"), "file:///etc/passwd".into(), "".into(), format!("{one}.example.com"), format!("{one}\\@example.com"), format!("{one}/\r\nX: y")] {
        assert_eq!(code(&e, get(&to)), "bad_address", "{to}");
    }
    let none = engine(&[]);
    assert_eq!(code(&none, get(&one)), "denied");
    assert_eq!(code(&none, get("")), "denied");
    assert_eq!(a.lock().unwrap().len(), 1);
    assert!(b.lock().unwrap().is_empty());
}

#[test]
fn headers_cannot_break_out() {
    let (at, seen) = server(|_, c| ok(c, b""));
    let e = engine(&[&at]);
    for (n, v) in [("X", "a\r\nY: b"), ("X\r\nY", "b"), ("Host", "evil.example"), ("content-length", "0"), ("Transfer-Encoding", "chunked"), ("Proxy-Authorization", "x"), ("", "x"), ("a b", "x"), ("X", "ก"), ("X", "a\0")] {
        assert_eq!(code(&e, Request { headers: vec![(n.into(), v.into())], ..get(&at) }), "bad_header", "{n:?} {v:?}");
    }
    assert_eq!(code(&e, Request { headers: vec![("X".into(), "x".repeat(20_000))], ..get(&at) }), "bad_header");
    assert_eq!(code(&e, Request { method: "TRACE", ..get(&at) }), "bad_header");
    assert_eq!(code(&e, Request { method: "POST", body: Some(("text/plain", "x".repeat(100_001))), ..get(&at) }), "too_large");
    assert!(seen.lock().unwrap().is_empty());
}

#[test]
fn redirects_only_lead_to_declared_places() {
    let (away, never) = server(|_, c| ok(c, b"away"));
    let (other, second) = server(|_, c| ok(c, b"other"));
    let (a, o) = (away.clone(), other.clone());
    let (at, seen) = server(move |t, c| {
        let p = t.split(' ').nth(1).unwrap().to_string();
        let to = |c: &mut dyn Wire, s: &str, l: &str| answer(c, s, &format!("Location: {l}\r\n"), b"moved");
        match p.as_str() {
            "/near" => to(c, "302 Found", "done?x"),
            "/away" => to(c, "302 Found", &a),
            "/other" => to(c, "307 Temporary Redirect", &o),
            "/file" => to(c, "302 Found", "file:///etc/passwd"),
            "/trick" => to(c, "302 Found", &format!("{}@{}", o, a.trim_start_matches("http://"))),
            "/loop" => to(c, "302 Found", "/loop"),
            "/see" => to(c, "303 See Other", "/done"),
            "/keep" => to(c, "308 Permanent Redirect", "/done"),
            "/nowhere" => answer(c, "302 Found", "", b""),
            _ => ok(c, b"done"),
        }
    });
    let e = engine(&[&at, &other]);
    let id = e.fetch(get(format!("{at}/near")), None);
    let (t, r) = finish(&e, id).unwrap();
    assert_eq!((t.as_str(), r.address), ("done", format!("{at}/done?x")));
    assert_eq!(code(&e, get(format!("{at}/away"))), "redirected");
    assert_eq!(code(&e, get(format!("{at}/file"))), "bad_answer");
    assert_eq!(code(&e, get(format!("{at}/trick"))), "bad_answer");
    assert_eq!(code(&e, get(format!("{at}/loop"))), "bad_answer");
    assert_eq!(code(&e, get(format!("{at}/nowhere"))), "http");
    assert!(never.lock().unwrap().is_empty(), "nothing went to a place that was not declared");
    // The key was for the first place. The text goes along, as 307 demands, because the second is declared too.
    let post = |p: &str| Request { method: "POST", headers: vec![("Authorization".into(), "secret".into())], body: Some(("text/plain", "words".into())), ..get(format!("{at}{p}")) };
    assert_eq!(code(&e, post("/other")), "ok");
    let t = second.lock().unwrap()[0].clone();
    assert!(t.starts_with("POST / ") && t.ends_with("words") && !t.contains("secret"), "{t}");
    assert_eq!(code(&e, post("/see")), "ok");
    let t = seen.lock().unwrap().last().unwrap().clone();
    assert!(t.starts_with("GET /done ") && !t.contains("words") && t.contains("secret"), "{t}");
    assert_eq!(code(&e, post("/keep")), "ok");
    assert!(seen.lock().unwrap().last().unwrap().starts_with("POST /done "));
}

#[test]
fn answers_have_a_limit() {
    let zeros = |n: usize| {
        let mut z = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
        z.write_all(&vec![b' '; n]).unwrap();
        z.finish().unwrap()
    };
    let (small, bomb) = (zeros(100_000), zeros(50_000_000));
    assert!(bomb.len() < 100_000);
    let (at, _) = server(move |t, c| match t.split(' ').nth(1).unwrap() {
        "/fits" => ok(c, &vec![b'x'; 100_000]),
        "/says" => ok(c, &vec![b'x'; 100_001]),
        "/lies" => {
            let _ = c.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 999999999999\r\n\r\nx");
        }
        "/endless" => {
            let _ = c.write_all(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n");
            while c.write_all(b"400\r\n").and_then(|_| c.write_all(&[b'x'; 1024])).and_then(|_| c.write_all(b"\r\n")).is_ok() {}
        }
        "/headers" => {
            let _ = c.write_all(b"HTTP/1.1 200 OK\r\n");
            while c.write_all(format!("X: {}\r\n", "y".repeat(1000)).as_bytes()).is_ok() {}
        }
        "/packed" => answer(c, "200 OK", "Content-Encoding: gzip\r\n", &small),
        "/bomb" => answer(c, "200 OK", "Content-Encoding: gzip\r\n", &bomb),
        "/broken" => answer(c, "200 OK", "Content-Encoding: gzip\r\n", b"not packed"),
        _ => answer(c, "200 OK", "Content-Encoding: br\r\n", b"x"),
    });
    let e = engine(&[&at]);
    for (p, want) in [("/fits", "ok"), ("/says", "too_large"), ("/lies", "too_large"), ("/endless", "too_large"), ("/packed", "ok"), ("/bomb", "too_large"), ("/broken", "bad_answer"), ("/unknown", "bad_answer")] {
        assert_eq!(code(&e, get(format!("{at}{p}"))), want, "{p}");
    }
    let r = code(&e, Request { time: Duration::from_secs(3), ..get(format!("{at}/headers")) });
    assert_eq!(r, if wine() { "timeout" } else { "bad_answer" });
}

#[test]
fn what_goes_wrong_has_a_name() {
    let (at, _) = server(|t, c| match t.split(' ').nth(1).unwrap() {
        "/404" => answer(c, "404 Not Found", "", b"secret page"),
        "/500" => answer(c, "500 Oops", "", b""),
        "/latin" => ok(c, b"caf\xe9"),
        "/close/early" => {}
        "/close/half" => {
            let _ = c.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 10\r\n\r\nhalf");
        }
        _ => {
            let _ = c.write_all(b"hello, this is not HTTP\r\n\r\n");
        }
    });
    // The name has to be looked up here, not by a proxy.
    std::env::remove_var("HTTPS_PROXY");
    std::env::remove_var("https_proxy");
    let free = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
    let e = engine(&[&at, &format!("http://{free}"), "https://no-such-host.invalid"]);
    for (p, status) in [("/404", 404), ("/500", 500)] {
        let id = e.fetch(get(format!("{at}{p}")), None);
        let f = finish(&e, id).unwrap_err();
        assert_eq!((f.code, f.status, f.message.contains("secret")), ("http", status, false));
    }
    assert_eq!(code(&e, get(format!("{at}/latin"))), "bad_answer");
    let early = code(&e, get(format!("{at}/close/early")));
    assert!(early == "no_connection" || early == "bad_answer", "{early}");
    let half = code(&e, get(format!("{at}/close/half")));
    assert!(half == "no_connection" || half == "bad_answer", "{half}");
    let odd = code(&e, get(format!("{at}/odd")));
    assert!(odd == "no_connection" || odd == "bad_answer", "{odd}");
    assert_eq!(code(&e, get(format!("http://{free}"))), "no_connection");
    assert_eq!(code(&e, get("https://no-such-host.invalid")), "no_connection");
}

#[test]
fn the_text_of_an_error_is_kept_as_far_as_it_came() {
    // Three bytes a letter, so that 64 KB end in the middle of one.
    let long = "ก".repeat(30_000);
    let mut z = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
    z.write_all(long.as_bytes()).unwrap();
    let packed = z.finish().unwrap();
    let (at, _) = server(move |t, c| match t.split(' ').nth(1).unwrap() {
        "/long" => answer(c, "422 No", "", long.as_bytes()),
        "/packed" => answer(c, "422 No", "Content-Encoding: gzip\r\n", &packed),
        "/latin" => answer(c, "422 No", "", b"caf\xe9 is closed"),
        "/close/stall" => {
            let _ = c.write_all(b"HTTP/1.1 500 No\r\nContent-Length: 1000\r\n\r\npart").and_then(|_| c.flush());
            std::thread::sleep(Duration::from_secs(8));
        }
        _ => ok(c, b"fine"),
    });
    let e = engine(&[&at]);
    let error = |p: &str| finish(&e, e.fetch(get(format!("{at}{p}")), None)).unwrap_err();
    for p in ["/long", "/packed"] {
        assert!(error(p).body == "ก".repeat((64 << 10) / 3), "{p}");
    }
    assert_eq!(error("/latin").body, "");
    // A server that stalls does not hold up the news that it failed, and the next request works.
    let start = Instant::now();
    let f = error("/close/stall");
    // Windows hands over nothing until it has a whole piece.
    assert!((f.code, f.status) == ("http", 500) && "part".starts_with(&f.body), "{f:?}");
    assert!(cfg!(windows) || f.body == "part");
    assert!(start.elapsed() < Duration::from_secs(6), "{:?}", start.elapsed());
    assert!(finish(&e, e.fetch(get(format!("{at}/fine")), None)).is_ok());
}

#[test]
fn values_are_read_beside_the_window() {
    let (at, _) = server(|t, c| ok(c, if t.contains("/bad") { b"{\"a\":" } else { b"[1, 2.5]" }));
    let e = engine(&[&at]);
    fn parse(t: &str, shape: usize) -> Result<Box<dyn std::any::Any + Send>, Bad> {
        assert_eq!(shape, 7);
        json::from_text::<f64>(t).map(|v| Box::new(v) as _).or_else(|e| if e == Bad::Syntax { Err(e) } else { json::check(t).map(|_| Box::new(t.to_string()) as _) })
    }
    let id = e.fetch(get(&at), Some(Parse(parse, 7)));
    let start = Instant::now();
    let got = loop {
        if let Some((_, Note::End(Ok(Answer::Fetched(Ok(v), _))))) = e.poll(4).0.pop() {
            break *v.downcast::<String>().unwrap();
        }
        assert!(start.elapsed().as_secs() < 10);
    };
    assert_eq!((got.as_str(), id), ("[1, 2.5]", 1));
    let id = e.fetch(get(format!("{at}/bad")), Some(Parse(parse, 7)));
    assert_eq!(finish(&e, id).unwrap_err().code, "bad_answer");
}

/// A server that takes a request and never says anything.
fn silent() -> (String, Arc<Mutex<Vec<TcpStream>>>) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let at = format!("http://{}", l.local_addr().unwrap());
    let held = Arc::new(Mutex::new(Vec::new()));
    let h = held.clone();
    std::thread::spawn(move || l.incoming().flatten().for_each(|c| h.lock().unwrap().push(c)));
    (at, held)
}

#[test]
fn slow_servers_run_out_of_time() {
    let (quiet, _held) = silent();
    let (drip, _) = server(|_, c| {
        let _ = c.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 1000\r\n\r\n");
        for _ in 0..200 {
            if c.write_all(b"x").and_then(|_| c.flush()).is_err() {
                return;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    });
    let e = engine(&[&quiet, &drip]);
    // Letters that arrive one by one do not buy more time.
    for at in [&quiet, &drip] {
        let start = Instant::now();
        assert_eq!(code(&e, Request { time: Duration::from_millis(700), ..get(at) }), "timeout", "{at}");
        let t = start.elapsed().as_millis();
        assert!((650..2500).contains(&t), "{t}");
    }
}

#[test]
fn cancelling_answers_at_once_and_closes_the_connection() {
    let (quiet, held) = silent();
    let (at, _) = server(|_, c| ok(c, b"fast"));
    let e = engine(&[&quiet, &at]);
    let ids: Vec<u64> = (0..10).map(|_| e.fetch(get(&quiet), None)).collect();
    let start = Instant::now();
    while held.lock().unwrap().len() < net::RUNNING {
        assert!(start.elapsed().as_secs() < 10);
        std::thread::sleep(Duration::from_millis(5));
    }
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(held.lock().unwrap().len(), net::RUNNING, "no more than this at the same time");
    // Those that have not begun, and those that have.
    for id in ids.iter().rev() {
        let start = Instant::now();
        e.cancel(*id);
        assert_eq!(finish(&e, *id).unwrap_err().code, "cancelled");
        assert!(start.elapsed().as_millis() < 100, "{:?}", start.elapsed());
        e.cancel(*id);
    }
    assert!(e.is_quiet());
    // Wine only lets go of a connection when the time is up.
    if wine() {
        return;
    }
    let mut c = held.lock().unwrap().remove(0);
    c.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    let mut rest = Vec::new();
    let end = c.read_to_end(&mut rest);
    assert!(end.is_ok() || end.unwrap_err().kind() == std::io::ErrorKind::ConnectionReset, "the server sees that nobody waits any more");
    // And there is room again.
    let start = Instant::now();
    assert_eq!(code(&e, get(&at)), "ok");
    assert!(start.elapsed().as_millis() < 1000, "{:?}", start.elapsed());
}

#[test]
fn the_queue_has_an_end_and_closing_does_not_wait() {
    let (quiet, _held) = silent();
    let e = engine(&[&quiet]);
    for _ in 0..net::WAITING {
        e.fetch(get(&quiet), None);
    }
    assert_eq!(code(&e, get(&quiet)), "busy");
    std::thread::sleep(Duration::from_millis(50));
    let start = Instant::now();
    assert_eq!(e.close(Duration::from_secs(5), Duration::from_secs(5)), Left::default());
    assert!(start.elapsed().as_millis() < 300, "{:?}", start.elapsed());
    assert_eq!(code(&e, get(&quiet)), "closing");
}

// ---- encryption ----

struct Authority(rcgen::Issuer<'static, rcgen::KeyPair>, rcgen::Certificate);
fn authority(name: &str) -> Authority {
    let mut p = rcgen::CertificateParams::new(Vec::new()).unwrap();
    p.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Unconstrained);
    p.distinguished_name.push(rcgen::DnType::CommonName, name);
    let k = rcgen::KeyPair::generate().unwrap();
    let c = p.self_signed(&k).unwrap();
    Authority(rcgen::Issuer::new(p, k), c)
}
#[allow(deprecated)]
fn encrypted(ca: &Authority, host: &str, old: bool) -> Arc<rustls::ServerConfig> {
    let mut p = rcgen::CertificateParams::new(vec![host.to_string()]).unwrap();
    p.extended_key_usages.push(rcgen::ExtendedKeyUsagePurpose::ServerAuth);
    let year = if old { 2020 } else { 2026 };
    (p.not_before, p.not_after) = (rcgen::date_time_ymd(year, 1, 1), rcgen::date_time_ymd(if old { 2021 } else { 2027 }, 3, 1));
    let k = rcgen::KeyPair::generate().unwrap();
    let c = p.signed_by(&k, &ca.0).unwrap();
    let key = rustls::pki_types::PrivateKeyDer::Pkcs8(k.serialize_der().into());
    let b = rustls::ServerConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider())).with_safe_default_protocol_versions().unwrap();
    Arc::new(b.with_no_client_auth().with_single_cert(vec![c.der().clone()], key).unwrap())
}

/// On Linux the list of trusted certificates can be swapped for one process. On Windows that would
/// change the person's own list, so there only refusals are tested, unless `RECUR_TEST_CA` names a
/// folder with `ca.pem` and `ca.key` that this (thrown away) system trusts already.
fn trusted() -> Option<Authority> {
    if let Ok(d) = std::env::var("RECUR_TEST_CA") {
        let read = |n: &str| std::fs::read_to_string(std::path::Path::new(&d).join(n)).unwrap();
        let k = rcgen::KeyPair::from_pem(&read("ca.key")).unwrap();
        let mut p = rcgen::CertificateParams::new(Vec::new()).unwrap();
        p.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Unconstrained);
        p.distinguished_name.push(rcgen::DnType::CommonName, "Recur Test CA");
        let c = p.self_signed(&k).unwrap();
        return Some(Authority(rcgen::Issuer::new(p, k), c));
    }
    if cfg!(any(windows, target_os = "macos")) {
        return None;
    }
    let ca = authority("Recur test");
    let f = std::env::temp_dir().join(format!("recur-net-ca-{}.pem", std::process::id()));
    std::fs::write(&f, ca.1.pem()).unwrap();
    std::env::set_var("SSL_CERT_FILE", &f);
    std::env::remove_var("SSL_CERT_DIR");
    Some(ca)
}

#[test]
fn servers_have_to_prove_who_they_are() {
    let good = trusted();
    let ca = good.unwrap_or_else(|| authority("nobody knows this one"));
    let strange = authority("somebody else");
    let hello = |t: Arc<rustls::ServerConfig>| serve(Some(t), |_, c| ok(c, b"hello"));
    let (right, _) = hello(encrypted(&ca, "localhost", false));
    let bad = [("other name", hello(encrypted(&ca, "example.com", false))), ("old", hello(encrypted(&ca, "localhost", true))), ("unknown", hello(encrypted(&strange, "localhost", false)))];
    let (plain, _) = server(|_, c| ok(c, b"hello"));
    let plain = plain.replace("http://127.0.0.1", "https://localhost");
    let mut all: Vec<&str> = bad.iter().map(|b| b.1 .0.as_str()).collect();
    all.extend([right.as_str(), &plain]);
    let e = engine(&all);
    let want = if cfg!(any(windows, target_os = "macos")) && std::env::var_os("RECUR_TEST_CA").is_none() { "certificate" } else { "ok" };
    assert_eq!(code(&e, get(&right)), want);
    for (what, (at, seen)) in &bad {
        let r = Request { headers: vec![("Authorization".into(), "secret".into())], ..get(at) };
        assert_eq!(code(&e, r), "certificate", "{what}");
        assert!(seen.lock().unwrap().is_empty(), "{what}: nothing was sent");
    }
    // This one waits for a request that never makes sense to it.
    assert_ne!(code(&e, Request { time: Duration::from_secs(2), ..get(&plain) }), "ok");
}
