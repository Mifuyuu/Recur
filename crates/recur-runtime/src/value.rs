//! Values used by compiled UI code. They mirror the small part of JavaScript that Recur supports.
use std::ops::Deref;
use std::rc::Rc;

/// Immutable text. Literals from the source stay in the executable and are never copied.
#[derive(Clone)]
pub enum Str {
    Static(&'static str),
    Shared(Rc<str>),
}

impl Str {
    pub const EMPTY: Str = Str::Static("");
}
impl Default for Str {
    fn default() -> Str {
        Str::EMPTY
    }
}
impl Deref for Str {
    type Target = str;
    fn deref(&self) -> &str {
        match self {
            Str::Static(s) => s,
            Str::Shared(s) => s,
        }
    }
}
impl PartialEq for Str {
    fn eq(&self, other: &Str) -> bool {
        **self == **other
    }
}
impl From<String> for Str {
    fn from(s: String) -> Str {
        Str::Shared(s.into())
    }
}
impl From<&'static str> for Str {
    fn from(s: &'static str) -> Str {
        Str::Static(s)
    }
}
impl recur_native::Json for Str {
    fn write(&self, w: &mut recur_native::json::Writer) {
        w.text(self);
    }
    fn read(r: &mut recur_native::json::Reader) -> Result<Str, recur_native::Bad> {
        r.string().map(Str::from)
    }
}
impl std::fmt::Debug for Str {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        (**self).fmt(f)
    }
}
impl std::fmt::Display for Str {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self)
    }
}

/// Immutable list. Cloning only bumps a counter, so handlers can capture lists cheaply.
pub type List<T> = Rc<Vec<T>>;

/// Number to text with the same result as JavaScript's `String(n)`.
pub fn num(n: f64) -> String {
    if n.is_nan() {
        return "NaN".into();
    }
    if n.is_infinite() {
        return if n > 0.0 { "Infinity" } else { "-Infinity" }.into();
    }
    if n == 0.0 {
        return "0".into();
    }
    let a = n.abs();
    if (1e-6..1e21).contains(&a) {
        return format!("{n}");
    }
    let s = format!("{n:e}");
    match s.split_once('e') {
        Some((m, e)) if !e.starts_with('-') => format!("{m}e+{e}"),
        _ => s,
    }
}

/// `n.toFixed(d)`. JavaScript rounds the exact binary value half away from zero, Rust half to even;
/// they only differ on exact ties, which are handled here.
pub fn to_fixed(n: f64, digits: f64) -> Str {
    let d = digits.clamp(0.0, 20.0) as usize;
    if !n.is_finite() || n.abs() >= 1e21 {
        return num(n).into();
    }
    // Long enough to show the exact binary value around the digit that decides.
    let long = format!("{:.*}", d + 40, n.abs());
    let (kept, rest) = long.split_at(long.len() - 40);
    let s = if rest.starts_with('5') && rest[1..].bytes().all(|b| b == b'0') {
        // Exactly half way: raise the last kept digit.
        let mut digits: Vec<u8> = kept.trim_end_matches('.').bytes().collect();
        let mut i = digits.len();
        loop {
            if i == 0 {
                digits.insert(0, b'1');
                break;
            }
            i -= 1;
            match digits[i] {
                b'.' => {}
                b'9' => digits[i] = b'0',
                _ => {
                    digits[i] += 1;
                    break;
                }
            }
        }
        format!("{}{}", if n < 0.0 { "-" } else { "" }, String::from_utf8(digits).unwrap())
    } else {
        format!("{n:.d$}")
    };
    // JavaScript keeps the sign of small negatives ("-0.00") but not of -0 itself.
    if n == 0.0 { s.trim_start_matches('-').to_string().into() } else { s.into() }
}

/// `Math.round`: halves go towards positive infinity.
pub fn round(n: f64) -> f64 {
    let f = n.floor();
    if n - f >= 0.5 { f + 1.0 } else { f }
}

/// `text.length`: JavaScript counts UTF-16 units.
pub fn str_len(s: &str) -> f64 {
    s.encode_utf16().count() as f64
}

pub fn min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() { f64::NAN } else { a.min(b) }
}
pub fn max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() { f64::NAN } else { a.max(b) }
}

/// `Number(text)`
pub fn to_number(s: &str) -> f64 {
    let t = s.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    if t.is_empty() {
        return 0.0;
    }
    for (start, base) in [("0x", 16), ("0X", 16), ("0b", 2), ("0B", 2), ("0o", 8), ("0O", 8)] {
        if let Some(d) = t.strip_prefix(start) {
            let all = d.chars().map(|c| c.to_digit(base)).try_fold(0.0, |a, d| Some(a * base as f64 + d? as f64));
            return all.filter(|_| !d.is_empty()).unwrap_or(f64::NAN);
        }
    }
    match t {
        "Infinity" | "+Infinity" => f64::INFINITY,
        "-Infinity" => f64::NEG_INFINITY,
        // Rust also reads words like "inf" and "nan", which JavaScript does not.
        _ if t.bytes().any(|b| b.is_ascii_alphabetic() && b != b'e' && b != b'E') => f64::NAN,
        _ => t.parse().unwrap_or(f64::NAN),
    }
}

/// `encodeURIComponent(text)`
pub fn encode_part(s: &str) -> Str {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) { out.push(b as char) } else { out += &format!("%{b:02X}") }
    }
    out.into()
}

/// `Date.now()`
pub fn date_now() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as f64)
}

/// `Array.from({ length: n })`. A size that JavaScript would reject stops the app with a clear message.
pub fn array_len(n: f64) -> usize {
    if n.is_nan() || n <= 0.0 {
        return 0;
    }
    assert!(n < 4294967296.0, "Array.from: length {n} is too large");
    n as usize
}

/// `arr.slice(a, b)` index rules.
pub fn slice_range(len: usize, a: Option<f64>, b: Option<f64>) -> std::ops::Range<usize> {
    let fix = |v: f64| {
        let v = if v.is_nan() { 0.0 } else { v.trunc() };
        if v < 0.0 { (len as f64 + v).max(0.0) as usize } else { v.min(len as f64) as usize }
    };
    let s = a.map_or(0, fix);
    let e = b.map_or(len, fix);
    s..e.max(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbers_print_like_javascript() {
        for (n, s) in [
            (5.0, "5"), (-0.0, "0"), (0.1 + 0.2, "0.30000000000000004"), (1e21, "1e+21"), (1.5e300, "1.5e+300"),
            (1e-7, "1e-7"), (0.000001, "0.000001"), (123456789012345680000.0, "123456789012345680000"), (f64::NAN, "NaN"),
        ] {
            assert_eq!(num(n), s);
        }
        assert_eq!(&*encode_part("กข a&b=c/d'(1)!"), "%E0%B8%81%E0%B8%82%20a%26b%3Dc%2Fd'(1)!");
        assert_eq!(&*to_fixed(2.5, 0.0), "3");
        assert_eq!(&*to_fixed(1.005, 2.0), "1.00");
        assert_eq!(&*to_fixed(1.45, 1.0), "1.4");
        assert_eq!(&*to_fixed(99.5, 0.0), "100");
        assert_eq!(&*to_fixed(0.125, 2.0), "0.13");
        assert_eq!(&*to_fixed(-0.001, 2.0), "-0.00");
        assert_eq!(&*to_fixed(-1.5, 0.0), "-2");
        assert_eq!(round(-2.5), -2.0);
        assert_eq!(round(2.5), 3.0);
        assert_eq!(str_len("😀a"), 3.0);
        assert_eq!(slice_range(5, Some(-2.0), None), 3..5);
        assert_eq!(slice_range(5, Some(1.0), Some(9.0)), 1..5);
    }
}
