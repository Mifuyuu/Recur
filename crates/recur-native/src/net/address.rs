//! Web addresses. They are taken apart here, once, and the system only ever gets the parts, so that
//! what was checked and what is contacted cannot differ.

/// Longest address, after everything that needs it is written as %XX.
const LONGEST: usize = 8192;

#[derive(Clone, Debug, PartialEq)]
pub struct Address {
    pub secure: bool,
    /// Small letters. IPv6 addresses keep their brackets.
    pub host: String,
    pub port: u16,
    /// Path and query, as they are sent. Starts with `/`.
    pub path: String,
}

/// This computer itself, the only place that may be asked without encryption.
fn is_here(host: &str) -> bool {
    matches!(host, "localhost" | "127.0.0.1" | "[::1]")
}

fn host_ok(h: &str) -> bool {
    if let Some(v6) = h.strip_prefix('[').and_then(|h| h.strip_suffix(']')) {
        return v6.parse::<std::net::Ipv6Addr>().is_ok();
    }
    h.len() <= 253 && h.split('.').all(|l| (1..=63).contains(&l.len()) && !l.starts_with('-') && !l.ends_with('-') && l.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_'))
}

/// Writes what cannot stand in an address as %XX. What is already written like that stays.
fn escaped(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_graphic() && !matches!(b, b'"' | b'<' | b'>' | b'`' | b'{' | b'}' | b'|' | b'^' | b'\\') { out.push(b as char) } else { out += &format!("%{b:02X}") }
    }
    out
}

/// `a/../b` and `./b` mean `b`.
fn tidy(path: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    let parts: Vec<&str> = path[1..].split('/').collect();
    for (i, p) in parts.iter().enumerate() {
        match *p {
            "." | ".." => {
                if *p == ".." {
                    out.pop();
                }
                if i + 1 == parts.len() {
                    out.push("");
                }
            }
            p => out.push(p),
        }
    }
    format!("/{}", out.join("/"))
}

impl Address {
    pub fn parse(text: &str) -> Option<Address> {
        // Programs disagree about what these mean, which is how checks get fooled.
        if text.len() > LONGEST || text.chars().any(|c| c.is_control() || c == '\\') || text.starts_with(char::is_whitespace) {
            return None;
        }
        let (scheme, rest) = text.split_once("://")?;
        let secure = match scheme.to_ascii_lowercase().as_str() { "https" => true, "http" => false, _ => return None };
        let rest = rest.split('#').next().unwrap();
        let end = rest.find(['/', '?']).unwrap_or(rest.len());
        let (place, path) = rest.split_at(end);
        // A name and password in front of the host (`https://bank.example@evil.example`) are never needed.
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
        let path = match path.chars().next() { None => "/".into(), Some('/') => path.to_string(), _ => format!("/{path}") };
        let (p, q) = path.split_once('?').map_or((path.as_str(), None), |(p, q)| (p, Some(q)));
        let path = escaped(&tidy(p)) + &q.map_or(String::new(), |q| format!("?{}", escaped(q)));
        (path.len() <= LONGEST).then_some(Address { secure, host, port, path })
    }

    /// `https://api.example.com`, with the port only if it is not the usual one. This is what apps declare.
    pub fn origin(&self) -> String {
        let usual = if self.secure { 443 } else { 80 };
        let port = if self.port == usual { String::new() } else { format!(":{}", self.port) };
        format!("http{}://{}{port}", if self.secure { "s" } else { "" }, self.host)
    }
    pub fn is_here(&self) -> bool {
        is_here(&self.host)
    }
    /// Where a redirect from here leads.
    pub fn join(&self, to: &str) -> Option<Address> {
        let to = to.trim();
        let (path, query) = self.path.split_once('?').map_or((self.path.as_str(), None), |(p, q)| (p, Some(q)));
        let scheme = to.split_once(':').filter(|(s, _)| s.starts_with(|c: char| c.is_ascii_alphabetic()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.')));
        let whole = if scheme.is_some() {
            to.to_string()
        } else if let Some(rest) = to.strip_prefix("//") {
            format!("http{}://{rest}", if self.secure { "s" } else { "" })
        } else if to.starts_with('/') {
            self.origin() + to
        } else if to.starts_with('?') {
            self.origin() + path + to
        } else if to.is_empty() || to.starts_with('#') {
            self.origin() + path + &query.map_or(String::new(), |q| format!("?{q}"))
        } else {
            self.origin() + &path[..=path.rfind('/')?] + to
        };
        Address::parse(&whole)
    }
}
impl std::fmt::Display for Address {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{}", self.origin(), self.path)
    }
}

/// Whether an app can declare this place, the part after `network:`. Written in full and in its plain
/// form, encrypted unless it is this computer.
pub fn can_declare(origin: &str) -> bool {
    Address::parse(origin).is_some_and(|a| a.origin() == origin && (a.secure || a.is_here()))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn show(s: &str) -> String {
        Address::parse(s).map_or("-".into(), |a| a.to_string())
    }
    #[test]
    fn addresses_have_one_form() {
        for (a, b) in [
            ("https://API.Example.com", "https://api.example.com/"), ("https://a.b:443/x", "https://a.b/x"), ("http://localhost:80?q=1", "http://localhost/?q=1"),
            ("https://a.b/ก ข?q=ค&z=%20#frag", "https://a.b/%E0%B8%81%20%E0%B8%82?q=%E0%B8%84&z=%20"), ("https://a.b/x/../y/./z/..", "https://a.b/y/"), ("https://a.b/../../x", "https://a.b/x"),
            ("https://[::1]:8443/x", "https://[::1]:8443/x"), ("https://a.b/x?y=/../z", "https://a.b/x?y=/../z"),
        ] {
            assert_eq!(show(a), b, "{a}");
        }
    }
    #[test]
    fn tricky_addresses_are_not_addresses() {
        for a in [
            "", "https://", "https:///x", "ftp://a.b", "file:///etc/passwd", "javascript:alert(1)", "//a.b", "a.b", "https://good.example@evil.example/", "https://good.example:x@evil.example", "https://good.example\\@evil.example",
            "https://a.b:0", "https://a.b:99999", "https://a.b:", "https://a.b:+80", "https://a b", "https://a..b", "https://a.b.", "https://-a.b", "https://ก.ไทย", "https://a.b/\r\nHost: evil", " https://a.b", "https://[::1", "https://[x]", "https://a%2eb",
        ] {
            assert_eq!(show(a), "-", "{a:?}");
        }
        assert_eq!(show(&format!("https://a.b/{}", "x".repeat(9000))), "-");
        assert_eq!(show(&format!("https://a.b/{}", "ก".repeat(2000))), "-", "too long once it is escaped");
    }
    #[test]
    fn redirects_lead_where_browsers_go() {
        let a = Address::parse("https://a.b/one/two?q=1").unwrap();
        for (to, want) in [
            ("three", "https://a.b/one/three"), ("/x", "https://a.b/x"), ("../x?y", "https://a.b/x?y"), ("?z=2", "https://a.b/one/two?z=2"), ("//c.d/x", "https://c.d/x"), ("http://c.d", "http://c.d/"), ("", "https://a.b/one/two?q=1"),
            ("HTTPS://C.D/x", "https://c.d/x"), ("x:y", "-"), ("file:///x", "-"), ("a/b:c", "https://a.b/one/a/b:c"),
        ] {
            assert_eq!(a.join(to).map_or("-".into(), |a| a.to_string()), want, "{to}");
        }
    }
    #[test]
    fn what_can_be_declared() {
        for ok in ["https://api.example.com", "https://a.b:8443", "http://localhost:3000", "http://127.0.0.1", "http://[::1]:5"] {
            assert!(can_declare(ok), "{ok}");
        }
        for no in ["http://example.com", "https://a.b/", "https://a.b/x", "https://A.b", "https://*.b", "*", "https://a.b:443", "http://localhost.evil.example", "https://a.b?x", "http://127.0.0.1.nip.io", "http://192.168.1.4"] {
            assert!(!can_declare(no), "{no}");
        }
    }
}
