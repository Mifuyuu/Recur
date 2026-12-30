//! Opening web links in the user's browser, restricted to declared origins and `https:` (or local `http:`).
use crate::Failure;

/// Longest URL accepted.
const LONGEST: usize = 8192;

fn is_here(host: &str) -> bool {
    matches!(host, "localhost" | "127.0.0.1" | "[::1]")
}

fn host_ok(h: &str) -> bool {
    if let Some(v6) = h.strip_prefix('[').and_then(|h| h.strip_suffix(']')) {
        return v6.parse::<std::net::Ipv6Addr>().is_ok();
    }
    !h.is_empty()
        && h.len() <= 253
        && h.split('.').all(|l| {
            (1..=63).contains(&l.len())
                && !l.starts_with('-')
                && !l.ends_with('-')
                && l.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
        })
}

fn escaped(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_graphic() && !matches!(b, b'"' | b'<' | b'>' | b'`' | b'{' | b'}' | b'|' | b'^' | b'\\') {
            out.push(b as char);
        } else {
            out += &format!("%{b:02X}");
        }
    }
    out
}

/// Parses an `https://` or local `http://` URL, returning `(origin, normalized_url)`.
/// Rejects `file:`, `javascript:`, `data:`, userinfo (`@`), backslashes, and control characters.
pub fn parse(text: &str) -> Option<(String, String)> {
    if text.len() > LONGEST || text.chars().any(|c| c.is_control() || c == '\\') || text.starts_with(char::is_whitespace) || text.ends_with(char::is_whitespace) {
        return None;
    }
    let (scheme, rest) = text.split_once("://")?;
    let secure = match scheme.to_ascii_lowercase().as_str() {
        "https" => true,
        "http" => false,
        _ => return None,
    };
    let (before_frag, frag) = rest.split_once('#').map_or((rest, None), |(a, b)| (a, Some(b)));
    let end = before_frag.find(['/', '?']).unwrap_or(before_frag.len());
    let (place, tail) = before_frag.split_at(end);
    if place.contains('@') {
        return None;
    }
    let split = place.rfind(':').filter(|&i| !place[i..].contains(']'));
    let (host, port) = match split {
        Some(i) => {
            let p = &place[i + 1..];
            if p.is_empty() || p.len() > 5 || !p.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            (&place[..i], p.parse::<u16>().ok().filter(|p| *p > 0)?)
        }
        None => (place, if secure { 443 } else { 80 }),
    };
    let host = host.to_ascii_lowercase();
    if !host_ok(&host) {
        return None;
    }
    if !secure && !is_here(&host) {
        return None;
    }
    let usual = if secure { 443 } else { 80 };
    let port_str = if port == usual { String::new() } else { format!(":{port}") };
    let origin = format!("http{}://{host}{port_str}", if secure { "s" } else { "" });
    let mut url = origin.clone();
    if !tail.is_empty() {
        if let Some((p, q)) = tail.split_once('?') {
            if !p.is_empty() {
                url += &escaped(p);
            }
            url.push('?');
            url += &escaped(q);
        } else {
            url += &escaped(tail);
        }
    }
    if let Some(f) = frag {
        url.push('#');
        url += &escaped(f);
    }
    (url.len() <= LONGEST).then_some((origin, url))
}

/// Whether `text` is a valid origin for `open:<origin>` in `recur.json`.
pub fn can_declare(text: &str) -> bool {
    if text.ends_with('/') || text.contains(['?', '#']) {
        return false;
    }
    parse(text).is_some_and(|(origin, _)| origin == text.to_ascii_lowercase())
}

/// Opens a validated `https://` or local `http://` URL in the user's default browser.
pub fn launch(url: &str) -> Result<(), Failure> {
    #[cfg(target_os = "windows")]
    {
        use std::ffi::c_void;
        use std::ptr::{null, null_mut};
        #[link(name = "shell32")]
        extern "system" {
            fn ShellExecuteW(hwnd: *mut c_void, op: *const u16, file: *const u16, params: *const u16, dir: *const u16, show: i32) -> isize;
        }
        let op: Vec<u16> = "open\0".encode_utf16().collect();
        let file: Vec<u16> = url.encode_utf16().chain([0]).collect();
        // SAFETY: both strings are NUL-terminated UTF-16 and outlive the call; SW_SHOWNORMAL = 1.
        let r = unsafe { ShellExecuteW(null_mut(), op.as_ptr(), file.as_ptr(), null(), null(), 1) };
        if r <= 32 {
            return Err(Failure::known("open_failed").detail(format!("shell32 {r}")));
        }
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        use std::process::{Command, Stdio};
        Command::new("open")
            .arg(url)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| Failure::known("open_failed").detail(format!("{:?}", e.kind())))?;
        Ok(())
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        use std::process::{Command, Stdio};
        Command::new("xdg-open")
            .arg(url)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| Failure::known("open_failed").detail(format!("{:?}", e.kind())))?;
        Ok(())
    }
}
