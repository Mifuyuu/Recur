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

/// A value that was checked to be there, or that the source says is there with `!`.
#[track_caller]
pub fn known<T>(v: Option<T>) -> T {
    v.expect("a value that has to be there is null or undefined")
}

/// `list[i]`
pub fn item_at<T: Clone>(a: &[T], i: f64) -> Option<T> {
    if i >= 0.0 && i.fract() == 0.0 { a.get(i as usize).cloned() } else { None }
}
/// `list.at(i)`
pub fn item_from<T: Clone>(a: &[T], i: f64) -> Option<T> {
    let i = if i.is_nan() { 0.0 } else { i.trunc() };
    item_at(a, if i < 0.0 { a.len() as f64 + i } else { i })
}
pub fn reversed<T: Clone>(a: &[T]) -> List<T> {
    Rc::new(a.iter().rev().cloned().collect())
}

/// `list.toSorted(f)`. What Rust has may stop the app when `f` contradicts itself; JavaScript never does.
pub fn sorted<T: Clone>(a: &[T], mut f: impl FnMut(T, T) -> f64) -> List<T> {
    let r: Result<_, std::convert::Infallible> = try_sorted(a, |x, y| Ok(f(x, y)));
    match r { Ok(v) => Rc::new(v), Err(e) => match e {} }
}
pub fn try_sorted<T: Clone, E>(a: &[T], mut f: impl FnMut(T, T) -> Result<f64, E>) -> Result<Vec<T>, E> {
    let (mut from, mut to) = (a.to_vec(), Vec::with_capacity(a.len()));
    let mut size = 1;
    while size < from.len() {
        for part in from.chunks(size * 2) {
            let (mut l, mut r) = part.split_at(size.min(part.len()));
            while let (Some(x), Some(y)) = (l.first(), r.first()) {
                let side = if f(x.clone(), y.clone())? > 0.0 { &mut r } else { &mut l };
                to.push(side[0].clone());
                *side = &side[1..];
            }
            to.extend_from_slice(l);
            to.extend_from_slice(r);
        }
        std::mem::swap(&mut from, &mut to);
        to.clear();
        size *= 2;
    }
    Ok(from)
}

/// Below 0 when `a` comes before `b`, the way `<` compares text: by UTF-16 units.
pub fn text_order(a: &str, b: &str) -> f64 {
    a.encode_utf16().cmp(b.encode_utf16()) as i8 as f64
}

fn units(s: &str, r: std::ops::Range<usize>) -> Str {
    // One byte for each unit, which most text is.
    if s.is_ascii() {
        return s[r].to_string().into();
    }
    String::from_utf16_lossy(&s.encode_utf16().skip(r.start).take(r.len()).collect::<Vec<_>>()).into()
}
/// `text.slice(a, b)`
pub fn text_slice(s: &str, a: Option<f64>, b: Option<f64>) -> Str {
    units(s, slice_range(str_len(s) as usize, a, b))
}
/// `text.substring(a, b)`: counts from the start only, in either order.
pub fn substring(s: &str, a: Option<f64>, b: Option<f64>) -> Str {
    let n = str_len(s);
    // `max` first, which turns NaN into 0.
    let fix = |v: f64| v.max(0.0).min(n) as usize;
    let (a, b) = (a.map_or(0, fix), b.map_or(n as usize, fix));
    units(s, a.min(b)..a.max(b))
}
pub fn char_at(s: &str, i: f64) -> Str {
    let i = if i.is_nan() { 0.0 } else { i.trunc() };
    if i < 0.0 || i >= str_len(s) { Str::EMPTY } else { units(s, i as usize..i as usize + 1) }
}
/// What `for (const c of text)` goes through.
pub fn chars(s: &str) -> List<Str> {
    Rc::new(s.chars().map(|c| c.to_string().into()).collect())
}
fn place(s: &str, at: Option<usize>) -> f64 {
    at.map_or(-1.0, |i| str_len(&s[..i]))
}
pub fn text_index(s: &str, v: &str) -> f64 {
    place(s, s.find(v))
}
pub fn text_last_index(s: &str, v: &str) -> f64 {
    place(s, s.rfind(v))
}
pub fn split(s: &str, by: &str) -> List<Str> {
    if by.is_empty() {
        return chars(s);
    }
    Rc::new(s.split(by).map(|p| p.to_string().into()).collect())
}
/// `text.replace(what, with)` and `replaceAll`, where `$&` and the like in `with` have their meaning.
pub fn replace(s: &str, what: &str, with: &str, all: bool) -> Str {
    let mut out = String::with_capacity(s.len());
    let mut done = 0;
    for (at, _) in s.match_indices(what).take(if all { usize::MAX } else { 1 }) {
        out.push_str(&s[done..at]);
        done = at + what.len();
        let mut rest = with;
        while let Some(i) = rest.find('$') {
            out.push_str(&rest[..i]);
            let put = match rest.as_bytes().get(i + 1) { Some(b'$') => "$", Some(b'&') => what, Some(b'`') => &s[..at], Some(b'\'') => &s[done..], _ => { out.push('$'); rest = &rest[i + 1..]; continue } };
            out.push_str(put);
            rest = &rest[i + 2..];
        }
        out.push_str(rest);
    }
    out.push_str(&s[done..]);
    out.into()
}
/// `text.repeat(n)`. A number that JavaScript would reject stops the app with a clear message.
pub fn repeat(s: &str, n: f64) -> Str {
    let n = if n.is_nan() { 0.0 } else { n.trunc() };
    assert!(n >= 0.0 && n * (s.len() as f64) < 536870888.0, "repeat: count {n} is out of range");
    s.repeat(n as usize).into()
}
/// `padStart` and `padEnd`
pub fn pad(s: &str, n: f64, with: &str, start: bool) -> Str {
    let more = n.trunc() - str_len(s);
    if !(more > 0.0) || with.is_empty() {
        return s.to_string().into();
    }
    assert!(more < 536870888.0, "padStart: length {n} is too large");
    let fill = String::from_utf16_lossy(&with.encode_utf16().collect::<Vec<_>>().into_iter().cycle().take(more as usize).collect::<Vec<_>>());
    if start { fill + s } else { format!("{s}{fill}") }.into()
}

/// `parseFloat(text)`: the number that it starts with.
pub fn parse_float(s: &str) -> f64 {
    let t = s.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    let b = t.as_bytes();
    let sign = matches!(b.first(), Some(b'+' | b'-')) as usize;
    if t[sign..].starts_with("Infinity") {
        return if b[0] == b'-' { f64::NEG_INFINITY } else { f64::INFINITY };
    }
    let digits = |from: usize| from + b[from.min(b.len())..].iter().take_while(|c| c.is_ascii_digit()).count();
    let whole = digits(sign);
    let mut end = whole;
    if b.get(whole) == Some(&b'.') {
        end = digits(whole + 1);
        if end == whole + 1 && whole == sign {
            return f64::NAN;
        }
    }
    if matches!(b.get(end), Some(b'e' | b'E')) {
        let from = end + 1 + matches!(b.get(end + 1), Some(b'+' | b'-')) as usize;
        if digits(from) > from {
            end = digits(from);
        }
    }
    t[..end].parse().unwrap_or(f64::NAN)
}
/// `parseInt(text, base)`, where the base is NaN if there is none.
pub fn parse_int(s: &str, base: f64) -> f64 {
    let t = s.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    let (sign, t) = match t.as_bytes().first() { Some(b'-') => (-1.0, &t[1..]), Some(b'+') => (1.0, &t[1..]), _ => (1.0, t) };
    let mut base = if base.is_nan() { 0 } else { base as i32 };
    let mut t = t;
    if let (0 | 16, Some(r)) = (base, t.strip_prefix("0x").or(t.strip_prefix("0X"))) {
        (base, t) = (16, r);
    }
    if base == 0 {
        base = 10;
    }
    if !(2..=36).contains(&base) {
        return f64::NAN;
    }
    let end = t.find(|c: char| c.to_digit(base as u32).is_none()).unwrap_or(t.len());
    if end == 0 {
        return f64::NAN;
    }
    // Rust rounds long decimals the way JavaScript does; adding digits up would not.
    sign * if base == 10 { t[..end].parse().unwrap_or(f64::NAN) } else { t[..end].chars().fold(0.0, |a, c| a * base as f64 + c.to_digit(base as u32).unwrap() as f64) }
}
pub fn is_whole(n: f64) -> bool {
    n.is_finite() && n.fract() == 0.0
}
pub fn sign(n: f64) -> f64 {
    if n > 0.0 { 1.0 } else if n < 0.0 { -1.0 } else { n }
}
/// `Math.random()`. Like in a browser, not for secrets.
pub fn random() -> f64 {
    use std::hash::{BuildHasher, Hasher};
    thread_local!(static STATE: std::cell::Cell<u64> = std::cell::Cell::new(std::hash::RandomState::new().build_hasher().finish()));
    // splitmix64
    let s = STATE.get().wrapping_add(0x9e3779b97f4a7c15);
    STATE.set(s);
    let z = (s ^ (s >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    let z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
}

impl Eq for Str {}
impl std::hash::Hash for Str {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        (**self).hash(state);
    }
}

/// SameValueZero key for `Set` and `Map` (`NaN === NaN`, `-0 === 0`).
#[derive(Clone, PartialEq, Eq, Hash)]
pub enum Key {
    Num(u64),
    Str(Str),
    Bool(bool),
}
impl Key {
    pub fn num(n: f64) -> Key {
        if n == 0.0 {
            Key::Num(0.0f64.to_bits())
        } else if n.is_nan() {
            Key::Num(f64::NAN.to_bits())
        } else {
            Key::Num(n.to_bits())
        }
    }
}

pub trait MapKey: Clone {
    fn map_key(&self) -> Key;
}
impl MapKey for f64 {
    fn map_key(&self) -> Key {
        Key::num(*self)
    }
}
impl MapKey for Str {
    fn map_key(&self) -> Key {
        Key::Str(self.clone())
    }
}
impl MapKey for bool {
    fn map_key(&self) -> Key {
        Key::Bool(*self)
    }
}

/// What a `Set` or `Map` holds, in the order it came. Each has a number that is never used again, so a loop
/// that is under way finds its place whatever is added or taken away.
type Entries<T> = Vec<(u64, Option<T>)>;
/// The number of the entry that follows, or -1.
fn after<T>(entries: &Entries<T>, n: f64) -> f64 {
    let start = entries.partition_point(|e| e.0 as f64 <= n);
    entries[start..].iter().find(|e| e.1.is_some()).map_or(-1.0, |e| e.0 as f64)
}
/// The entry that `after` just gave.
fn entry<T>(entries: &Entries<T>, n: f64) -> &T {
    entries[entries.partition_point(|e| (e.0 as f64) < n)].1.as_ref().unwrap()
}

struct SetInner<K> {
    entries: Entries<K>,
    next: u64,
    index: std::collections::HashMap<Key, usize>,
    live: usize,
}
impl<K: MapKey> SetInner<K> {
    fn compact(&mut self) {
        if self.entries.len() > 32 && self.live * 2 < self.entries.len() {
            let mut next = Vec::with_capacity(self.live);
            self.index.clear();
            for (n, item) in self.entries.drain(..) {
                let Some(item) = item else { continue };
                self.index.insert(item.map_key(), next.len());
                next.push((n, Some(item)));
            }
            self.entries = next;
        }
    }
}

/// Insertion-ordered JavaScript `Set<T>`.
pub struct JsSet<K>(Rc<std::cell::RefCell<SetInner<K>>>);
impl<K> Clone for JsSet<K> {
    fn clone(&self) -> Self {
        JsSet(self.0.clone())
    }
}
impl<K: MapKey> JsSet<K> {
    pub fn new() -> Self {
        JsSet(Rc::new(std::cell::RefCell::new(SetInner { entries: Vec::new(), next: 0, index: Default::default(), live: 0 })))
    }
    pub fn from_list(items: &[K]) -> Self {
        let s = Self::new();
        for item in items {
            s.add(item.clone());
        }
        s
    }
    pub fn from_set(other: &Self) -> Self {
        let s = Self::new();
        for item in other.0.borrow().entries.iter().filter_map(|e| e.1.as_ref()) {
            s.add(item.clone());
        }
        s
    }
    pub fn size(&self) -> f64 {
        self.0.borrow().live as f64
    }
    pub fn has(&self, k: &K) -> bool {
        self.0.borrow().index.contains_key(&k.map_key())
    }
    pub fn add(&self, k: K) -> Self {
        let mut inner = self.0.borrow_mut();
        let key = k.map_key();
        if !inner.index.contains_key(&key) {
            let idx = inner.entries.len();
            let n = inner.next;
            inner.next += 1;
            inner.entries.push((n, Some(k)));
            inner.index.insert(key, idx);
            inner.live += 1;
        }
        self.clone()
    }
    pub fn delete(&self, k: &K) -> bool {
        let mut inner = self.0.borrow_mut();
        let Some(idx) = inner.index.remove(&k.map_key()) else { return false };
        inner.entries[idx].1 = None;
        inner.live -= 1;
        inner.compact();
        true
    }
    pub fn clear(&self) {
        let mut inner = self.0.borrow_mut();
        inner.entries.clear();
        inner.index.clear();
        inner.live = 0;
    }
    /// For loops: the number of the entry after another, or -1. The first one comes after -1.
    pub fn after(&self, n: f64) -> f64 {
        after(&self.0.borrow().entries, n)
    }
    pub fn key_at(&self, n: f64) -> K {
        entry(&self.0.borrow().entries, n).clone()
    }
    pub fn to_list(&self) -> List<K> {
        let inner = self.0.borrow();
        let mut out = Vec::with_capacity(inner.live);
        for item in inner.entries.iter().filter_map(|e| e.1.as_ref()) {
            out.push(item.clone());
        }
        Rc::new(out)
    }
}
impl<K: 'static> JsSet<K> {
    pub fn dep(&self) -> crate::Dep {
        crate::Dep::held(self.0.clone())
    }
}

struct MapInner<K, V> {
    entries: Entries<(K, V)>,
    next: u64,
    index: std::collections::HashMap<Key, usize>,
    live: usize,
}
impl<K: MapKey, V> MapInner<K, V> {
    fn compact(&mut self) {
        if self.entries.len() > 32 && self.live * 2 < self.entries.len() {
            let mut next = Vec::with_capacity(self.live);
            self.index.clear();
            for (n, item) in self.entries.drain(..) {
                let Some((k, v)) = item else { continue };
                self.index.insert(k.map_key(), next.len());
                next.push((n, Some((k, v))));
            }
            self.entries = next;
        }
    }
}

/// Insertion-ordered JavaScript `Map<K, V>`.
pub struct JsMap<K, V>(Rc<std::cell::RefCell<MapInner<K, V>>>);
impl<K, V> Clone for JsMap<K, V> {
    fn clone(&self) -> Self {
        JsMap(self.0.clone())
    }
}
impl<K: MapKey, V: Clone> JsMap<K, V> {
    pub fn new() -> Self {
        JsMap(Rc::new(std::cell::RefCell::new(MapInner { entries: Vec::new(), next: 0, index: Default::default(), live: 0 })))
    }
    pub fn from_map(other: &Self) -> Self {
        let m = Self::new();
        for (k, v) in other.0.borrow().entries.iter().filter_map(|e| e.1.as_ref()) {
            m.set(k.clone(), v.clone());
        }
        m
    }
    pub fn size(&self) -> f64 {
        self.0.borrow().live as f64
    }
    pub fn has(&self, k: &K) -> bool {
        self.0.borrow().index.contains_key(&k.map_key())
    }
    pub fn get(&self, k: &K) -> Option<V> {
        let inner = self.0.borrow();
        let &idx = inner.index.get(&k.map_key())?;
        inner.entries[idx].1.as_ref().map(|(_, v)| v.clone())
    }
    pub fn set(&self, k: K, v: V) -> Self {
        let mut inner = self.0.borrow_mut();
        let key = k.map_key();
        if let Some(&idx) = inner.index.get(&key) {
            if let Some(slot) = &mut inner.entries[idx].1 {
                slot.1 = v;
            }
        } else {
            let idx = inner.entries.len();
            let n = inner.next;
            inner.next += 1;
            inner.entries.push((n, Some((k, v))));
            inner.index.insert(key, idx);
            inner.live += 1;
        }
        self.clone()
    }
    pub fn delete(&self, k: &K) -> bool {
        let mut inner = self.0.borrow_mut();
        let Some(idx) = inner.index.remove(&k.map_key()) else { return false };
        inner.entries[idx].1 = None;
        inner.live -= 1;
        inner.compact();
        true
    }
    pub fn clear(&self) {
        let mut inner = self.0.borrow_mut();
        inner.entries.clear();
        inner.index.clear();
        inner.live = 0;
    }
    pub fn after(&self, n: f64) -> f64 {
        after(&self.0.borrow().entries, n)
    }
    pub fn key_at(&self, n: f64) -> K {
        entry(&self.0.borrow().entries, n).0.clone()
    }
    pub fn value_at(&self, n: f64) -> V {
        entry(&self.0.borrow().entries, n).1.clone()
    }
    pub fn keys_list(&self) -> List<K> {
        let inner = self.0.borrow();
        let mut out = Vec::with_capacity(inner.live);
        for (k, _) in inner.entries.iter().filter_map(|e| e.1.as_ref()) {
            out.push(k.clone());
        }
        Rc::new(out)
    }
    pub fn values_list(&self) -> List<V> {
        let inner = self.0.borrow();
        let mut out = Vec::with_capacity(inner.live);
        for (_, v) in inner.entries.iter().filter_map(|e| e.1.as_ref()) {
            out.push(v.clone());
        }
        Rc::new(out)
    }
    /// The same in the order in which JavaScript lists the keys of an object: whole numbers first, from small to large.
    pub fn as_record(&self) -> Self {
        let place = |e: &(K, V)| match e.0.map_key() {
            Key::Str(s) => s.parse::<u32>().ok().filter(|n| *n < u32::MAX && n.to_string() == *s).map_or((1, 0), |n| (0, n)),
            _ => (1, 0),
        };
        let mut all = self.entries_list();
        if all.is_sorted_by_key(place) {
            return self.clone();
        }
        all.sort_by_cached_key(place);
        let m = Self::new();
        for (k, v) in all {
            m.set(k, v);
        }
        m
    }
    pub fn entries_list(&self) -> Vec<(K, V)> {
        let inner = self.0.borrow();
        let mut out = Vec::with_capacity(inner.live);
        for (k, v) in inner.entries.iter().filter_map(|e| e.1.as_ref()) {
            out.push((k.clone(), v.clone()));
        }
        out
    }
}
impl<K: 'static, V: 'static> JsMap<K, V> {
    pub fn dep(&self) -> crate::Dep {
        crate::Dep::held(self.0.clone())
    }
}
impl<V: recur_native::Json + Clone> recur_native::Json for JsMap<Str, V> {
    fn write(&self, w: &mut recur_native::json::Writer) {
        let mut first = true;
        w.open('{');
        if !w.too_deep() {
            for (k, v) in self.0.borrow().entries.iter().filter_map(|e| e.1.as_ref()) {
                w.field(&mut first, k, v);
            }
        }
        w.close('}');
    }
    fn read(r: &mut recur_native::json::Reader) -> Result<Self, recur_native::Bad> {
        let m = Self::new();
        r.object(|r, name| {
            let k = Str::from(name.to_string());
            let v = V::read(r)?;
            m.set(k, v);
            Ok(true)
        })?;
        Ok(m.as_record())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_record_lists_whole_numbers_first() {
        let m = JsMap::new();
        for k in ["z", "4294967295", "4294967294", "01", "-1", "10", "+3", "0", "9"] {
            m.set(Str::from(k), 1.0);
        }
        let keys = |m: &JsMap<Str, f64>| m.keys_list().iter().map(|k| k.to_string()).collect::<Vec<_>>().join("|");
        assert_eq!(keys(&m), "z|4294967295|4294967294|01|-1|10|+3|0|9");
        assert_eq!(keys(&m.as_record()), "0|9|10|4294967294|z|4294967295|01|-1|+3");
    }
    #[test]
    fn a_walk_over_a_set_goes_on_while_it_shrinks() {
        let s = JsSet::from_list(&(0..100).map(|n| n as f64).collect::<Vec<_>>());
        let (mut at, mut seen) = (-1.0, Vec::new());
        loop {
            at = s.after(at);
            if at < 0.0 { break }
            let n = s.key_at(at);
            seen.push(n);
            // Enough goes away for the holes to be closed up.
            for k in 0..100 { if k % 10 != 9 { s.delete(&(k as f64)); } }
        }
        assert_eq!(seen, [0.0, 9.0, 19.0, 29.0, 39.0, 49.0, 59.0, 69.0, 79.0, 89.0, 99.0]);
    }
    #[test]
    fn sorting_keeps_the_order_of_equals_and_survives_nonsense() {
        let v: Vec<(i32, usize)> = (0..200).map(|i| ((i * 7919) % 13, i as usize)).collect();
        let mut want = v.clone();
        want.sort_by_key(|p| p.0);
        assert_eq!(*sorted(&v, |a, b| (a.0 - b.0) as f64), want);
        assert_eq!(sorted(&v, |_, _| 1.0).len(), 200);
        assert_eq!(*sorted(&v, |_, _| f64::NAN), v);
        assert!(sorted(&[] as &[i32], |_, _| 0.0).is_empty());
    }
    #[test]
    fn random_numbers_stay_below_one_and_differ() {
        let v: Vec<f64> = (0..1000).map(|_| random()).collect();
        assert!(v.iter().all(|n| (0.0..1.0).contains(n)));
        assert!((0.4..0.6).contains(&(v.iter().sum::<f64>() / 1000.0)));
    }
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
