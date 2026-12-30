//! The network everywhere but on Windows.
use super::{failed, Got, Step, AGENT, CONNECT};
use crate::Failure;
use std::io::Read;
use std::sync::{Arc, Mutex};
use std::time::Instant;
use ureq::tls::{RootCerts, TlsConfig};
use ureq::{Agent, Error, Proxy};

/// Belongs to one thread and does one request at a time. Keeps connections for the next one.
pub struct Client {
    /// One goes through the proxy that the system names, the other is for this computer.
    agents: [Mutex<Option<Agent>>; 2],
}

// The other provider needs a C++ and CMake set-up to build. This one checks the same certificates.
#[allow(deprecated)]
fn agent(here: bool) -> Agent {
    let tls = TlsConfig::builder().root_certs(RootCerts::PlatformVerifier).unversioned_rustls_crypto_provider(Arc::new(rustls::crypto::ring::default_provider())).build();
    Agent::config_builder()
        .tls_config(tls)
        .proxy(if here { None } else { Proxy::try_from_env() })
        .max_redirects(0)
        .http_status_as_error(false)
        .timeout_connect(Some(CONNECT))
        .max_idle_connections(2)
        .user_agent(AGENT)
        .build()
        .new_agent()
}

impl Client {
    pub fn new() -> Client {
        Client { agents: Default::default() }
    }

    pub(super) fn send(&self, s: &Step) -> Result<Got, Failure> {
        let place = &self.agents[s.address.is_here() as usize];
        let a = place.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(|| agent(s.address.is_here())).clone();
        let closer = a.clone();
        s.stop.on_stop(Some(Box::new(move || closer.shutdown())));
        let r = self.ask(&a, s);
        if s.stop.is_on() {
            // It is of no use any more.
            *place.lock().unwrap_or_else(|e| e.into_inner()) = None;
        }
        r
    }

    fn ask(&self, a: &Agent, s: &Step) -> Result<Got, Failure> {
        let own = s.own_header();
        let mut b = ureq::http::Request::builder().method(s.method).uri(s.address.to_string()).header(own.0, own.1);
        for (n, v) in s.headers {
            b = b.header(n, v);
        }
        if let Some((kind, _)) = s.body {
            if !s.headers.iter().any(|h| h.0.eq_ignore_ascii_case("content-type")) {
                b = b.header("Content-Type", *kind);
            }
        }
        let none = |_| Failure::known("bad_address");
        let time = Some(s.left());
        let r = match s.body {
            Some((_, text)) => a.run(a.configure_request(b.body(text.as_str()).map_err(none)?).timeout_global(time).allow_non_standard_methods(true).build()),
            None => a.run(a.configure_request(b.body(()).map_err(none)?).timeout_global(time).allow_non_standard_methods(true).build()),
        };
        let r = r.map_err(why)?;
        let status = r.status().as_u16();
        let to = r.headers().get("location").and_then(|v| v.to_str().ok()).map(String::from);
        let packed = r.headers().get("content-encoding").map(|v| v.to_str().unwrap_or("?").to_string());
        let mut headers = Vec::new();
        let mut header_bytes = 0usize;
        for (name, val) in r.headers().iter() {
            if let Ok(v) = val.to_str() {
                let n = name.as_str().to_ascii_lowercase();
                header_bytes += n.len() + v.len();
                if header_bytes > super::HEADERS {
                    break;
                }
                headers.push(super::Header { name: n, value: v.to_string() });
            }
        }
        let mut body = Vec::new();
        if (200..300).contains(&status) {
            let size = r.headers().get("content-length").and_then(|v| v.to_str().ok()?.parse::<usize>().ok()).unwrap_or(0);
            if size > s.limit {
                return Err(failed("too_large", "answer"));
            }
            if let Some(sink) = s.sink {
                if packed.as_deref().is_some_and(|p| !p.eq_ignore_ascii_case("identity")) {
                    return Err(failed("bad_answer", "packed, though nobody asked for that"));
                }
                let (mut from, mut b, mut n) = (r.into_body().into_reader(), vec![0; 16 * 1024], 0);
                loop {
                    let k = from.read(&mut b).map_err(|e| why(e.into()))?;
                    if k == 0 {
                        break;
                    }
                    n += k;
                    if n > s.limit {
                        return Err(failed("too_large", "answer"));
                    }
                    (sink.borrow_mut())(&b[..k])?;
                }
                return Ok(Got { status, to, headers, body, packed: None });
            }
            body.reserve_exact(size);
            // One byte more than allowed tells that there is more.
            let mut from = r.into_body().into_reader().take(s.limit as u64 + 1);
            from.read_to_end(&mut body).map_err(|e| why(e.into()))?;
            if body.len() > s.limit {
                return Err(failed("too_large", "answer"));
            }
        } else if status >= 400 && s.sink.is_none() {
            let cap = s.limit.min(super::ERROR_BODY_LIMIT) as u64;
            let mut from = r.into_body().into_reader().take(cap);
            // Read beside this thread, because the time limit of the request cannot be made shorter any more.
            let (give, take) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let mut b = [0; 4096];
                while let Ok(n @ 1..) = from.read(&mut b) {
                    if give.send(b[..n].to_vec()).is_err() {
                        break;
                    }
                }
            });
            let end = Instant::now() + super::ERROR_BODY_TIME.min(s.left());
            while let Ok(b) = take.recv_timeout(end.saturating_duration_since(Instant::now())) {
                body.extend(b);
            }
        }
        Ok(Got { status, to, headers, body, packed })
    }
}

fn why(e: Error) -> Failure {
    use std::io::ErrorKind as K;
    match e {
        Error::Timeout(_) => Failure::known("timeout"),
        Error::HostNotFound => failed("no_connection", "host not found"),
        Error::ConnectionFailed => failed("no_connection", "connection failed"),
        Error::Rustls(e) => tls(&e),
        Error::Tls(_) => failed("certificate", "tls"),
        Error::Io(e) => {
            // Errors travel wrapped in others.
            if let Some(inner) = e.get_ref() {
                if let Some(t) = inner.downcast_ref::<rustls::Error>() {
                    return tls(t);
                }
                if let Some(Error::Timeout(_)) = inner.downcast_ref::<Error>() {
                    return Failure::known("timeout");
                }
            }
            match e.kind() {
                K::TimedOut | K::WouldBlock => Failure::known("timeout"),
                K::InvalidData => failed("bad_answer", "damaged"),
                k => failed("no_connection", format!("{k:?}")),
            }
        }
        Error::Protocol(_) | Error::Http(_) | Error::LargeResponseHeader(..) => failed("bad_answer", "protocol"),
        _ => failed("no_connection", "other"),
    }
}
fn tls(e: &rustls::Error) -> Failure {
    match e {
        rustls::Error::InvalidCertificate(c) => failed("certificate", format!("{c:?}").chars().take_while(|c| c.is_alphanumeric()).collect::<String>()),
        _ => failed("certificate", "tls"),
    }
}
