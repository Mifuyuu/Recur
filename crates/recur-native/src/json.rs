//! JSON to and from typed values, in one pass and without a tree in between.
use std::rc::Rc;

/// Deepest nesting. A file made to be nested without end must not use up the stack.
pub const DEPTH: usize = 64;

#[derive(Clone, Debug, PartialEq)]
pub enum Bad {
    /// Not JSON, for example cut off half way.
    Syntax,
    /// JSON, but not the expected shape. Says where, never what is there.
    Shape(String),
}

pub trait Json: Sized {
    fn write(&self, w: &mut Writer);
    fn read(r: &mut Reader) -> Result<Self, Bad>;
}

pub fn to_text<T: Json>(v: &T) -> Result<String, crate::Failure> {
    let mut w = Writer { out: String::new(), depth: 0, deep: false };
    v.write(&mut w);
    // What cannot be read back must not be written.
    if w.deep { Err(crate::Failure::known("too_deep")) } else { Ok(w.out) }
}

pub fn from_text<T: Json>(text: &str) -> Result<T, Bad> {
    let mut r = Reader::new(text);
    let v = T::read(&mut r).and_then(|v| r.end().map(|_| v));
    match v {
        // A file can be both of an unknown shape and cut off; then it is damaged.
        Err(Bad::Shape(s)) => check(text).and(Err(Bad::Shape(s))),
        v => v,
    }
}

/// Whether this is JSON at all.
pub fn check(text: &str) -> Result<(), Bad> {
    let mut r = Reader::new(text);
    r.skip()?;
    r.end()
}

pub struct Writer {
    pub out: String,
    depth: usize,
    deep: bool,
}
impl Writer {
    /// `first` starts out true and tells whether a comma is needed.
    pub fn field<T: Json>(&mut self, first: &mut bool, name: &str, v: &T) {
        self.comma(first);
        self.text(name);
        self.out.push(':');
        v.write(self);
    }
    /// The same for a field that is left out when there is nothing in it.
    pub fn field_if<T: Json>(&mut self, first: &mut bool, name: &str, v: &Option<T>) {
        if let Some(v) = v {
            self.field(first, name, v);
        }
    }
    fn comma(&mut self, first: &mut bool) {
        if !std::mem::take(first) {
            self.out.push(',');
        }
    }
    pub fn open(&mut self, c: char) {
        self.depth += 1;
        self.deep |= self.depth > DEPTH;
        self.out.push(c);
    }
    pub fn close(&mut self, c: char) {
        self.depth -= 1;
        self.out.push(c);
    }
    pub fn too_deep(&self) -> bool {
        self.deep
    }
    pub fn text(&mut self, s: &str) {
        self.out.push('"');
        for c in s.chars() {
            match c {
                '"' => self.out.push_str("\\\""),
                '\\' => self.out.push_str("\\\\"),
                '\n' => self.out.push_str("\\n"),
                '\r' => self.out.push_str("\\r"),
                '\t' => self.out.push_str("\\t"),
                c if (c as u32) < 0x20 || c == '\u{7f}' => self.out.push_str(&format!("\\u{:04x}", c as u32)),
                c => self.out.push(c),
            }
        }
        self.out.push('"');
    }
}

pub struct Reader<'a> {
    text: &'a str,
    at: usize,
    depth: usize,
    /// Where we are, for messages: `todos[2].done`.
    path: Vec<String>,
}
impl<'a> Reader<'a> {
    pub fn new(text: &'a str) -> Reader<'a> {
        // Notepad may have put a mark in front.
        Reader { text: text.trim_start_matches('\u{feff}'), at: 0, depth: 0, path: Vec::new() }
    }
    fn peek(&mut self) -> Option<u8> {
        let b = self.text.as_bytes();
        while matches!(b.get(self.at), Some(b' ' | b'\n' | b'\r' | b'\t')) {
            self.at += 1;
        }
        b.get(self.at).copied()
    }
    fn take(&mut self, c: u8) -> Result<(), Bad> {
        if self.peek() == Some(c) {
            self.at += 1;
            Ok(())
        } else {
            Err(Bad::Syntax)
        }
    }
    fn word(&mut self, w: &str) -> Result<(), Bad> {
        if self.text[self.at..].starts_with(w) {
            self.at += w.len();
            Ok(())
        } else {
            Err(Bad::Syntax)
        }
    }
    pub fn end(&mut self) -> Result<(), Bad> {
        if self.peek().is_none() { Ok(()) } else { Err(Bad::Syntax) }
    }
    /// The value here is of another kind than the app expects.
    pub fn shape<T>(&mut self, want: &str) -> Result<T, Bad> {
        match self.peek() {
            None => Err(Bad::Syntax),
            _ => Err(Bad::Shape(format!("{} must be {want}", self.place()))),
        }
    }
    pub fn missing<T>(&mut self, field: &str) -> Result<T, Bad> {
        Err(Bad::Shape(format!("{} is missing {field}", self.place())))
    }
    /// For a union, when none of its variants has this value as its tag.
    pub fn unknown<T>(&mut self, tag: &str) -> Result<T, Bad> {
        Err(Bad::Shape(format!("{} has a {tag} that the app does not know", self.place())))
    }
    fn place(&self) -> String {
        if self.path.is_empty() { "the whole data".into() } else { self.path.concat().trim_start_matches('.').into() }
    }
    fn down(&mut self) -> Result<(), Bad> {
        self.depth += 1;
        if self.depth > DEPTH { Err(Bad::Syntax) } else { Ok(()) }
    }

    /// Reads `{ ... }`. `each` gets every name and must read its value; it answers false for names it
    /// does not know, which are then skipped.
    pub fn object(&mut self, mut each: impl FnMut(&mut Self, &str) -> Result<bool, Bad>) -> Result<(), Bad> {
        if self.peek() != Some(b'{') {
            return self.shape("{ ... }");
        }
        self.at += 1;
        self.down()?;
        if self.peek() == Some(b'}') {
            self.at += 1;
        } else {
            loop {
                if self.peek() != Some(b'"') {
                    return Err(Bad::Syntax);
                }
                let name = self.string()?;
                self.take(b':')?;
                self.path.push(format!(".{name}"));
                if !each(self, &name)? {
                    self.skip()?;
                }
                self.path.pop();
                match self.peek() {
                    Some(b',') => self.at += 1,
                    Some(b'}') => {
                        self.at += 1;
                        break;
                    }
                    _ => return Err(Bad::Syntax),
                }
            }
        }
        self.depth -= 1;
        Ok(())
    }

    pub fn list(&mut self, mut each: impl FnMut(&mut Self) -> Result<(), Bad>) -> Result<(), Bad> {
        if self.peek() != Some(b'[') {
            return self.shape("a list [ ]");
        }
        self.at += 1;
        self.down()?;
        if self.peek() == Some(b']') {
            self.at += 1;
        } else {
            for i in 0.. {
                self.path.push(format!("[{i}]"));
                each(self)?;
                self.path.pop();
                match self.peek() {
                    Some(b',') => self.at += 1,
                    Some(b']') => {
                        self.at += 1;
                        break;
                    }
                    _ => return Err(Bad::Syntax),
                }
            }
        }
        self.depth -= 1;
        Ok(())
    }

    pub fn string(&mut self) -> Result<String, Bad> {
        if self.peek() != Some(b'"') {
            return self.shape("string");
        }
        self.at += 1;
        let mut out = String::new();
        loop {
            let rest = &self.text[self.at..];
            let n = rest.bytes().position(|b| b == b'"' || b == b'\\' || b < 0x20).ok_or(Bad::Syntax)?;
            out.push_str(&rest[..n]);
            self.at += n + 1;
            match rest.as_bytes()[n] {
                b'"' => return Ok(out),
                b'\\' => {
                    let e = *self.text.as_bytes().get(self.at).ok_or(Bad::Syntax)?;
                    self.at += 1;
                    out.push(match e {
                        b'"' | b'\\' | b'/' => e as char,
                        b'n' => '\n',
                        b't' => '\t',
                        b'r' => '\r',
                        b'b' => '\u{8}',
                        b'f' => '\u{c}',
                        b'u' => {
                            let a = self.hex()?;
                            if (0xd800..0xdc00).contains(&a) && self.text[self.at..].starts_with("\\u") {
                                let back = self.at;
                                self.at += 2;
                                let b = self.hex()?;
                                if (0xdc00..0xe000).contains(&b) {
                                    char::from_u32(0x10000 + ((a - 0xd800) << 10) + (b - 0xdc00)).unwrap()
                                } else {
                                    self.at = back;
                                    char::REPLACEMENT_CHARACTER
                                }
                            } else {
                                // Half of a pair has no meaning by itself.
                                char::from_u32(a).unwrap_or(char::REPLACEMENT_CHARACTER)
                            }
                        }
                        _ => return Err(Bad::Syntax),
                    });
                }
                _ => return Err(Bad::Syntax),
            }
        }
    }
    fn hex(&mut self) -> Result<u32, Bad> {
        let h = self.text.get(self.at..self.at + 4).filter(|h| h.bytes().all(|b| b.is_ascii_hexdigit())).ok_or(Bad::Syntax)?;
        self.at += 4;
        Ok(u32::from_str_radix(h, 16).unwrap())
    }

    pub fn number(&mut self) -> Result<f64, Bad> {
        match self.peek() {
            Some(b'-' | b'0'..=b'9') => {}
            // How JSON writes NaN and Infinity.
            Some(b'n') => return self.word("null").map(|_| f64::NAN),
            _ => return self.shape("number"),
        }
        let b = self.text.as_bytes();
        let start = self.at;
        let digits = |at: &mut usize| {
            let from = *at;
            while matches!(b.get(*at), Some(b'0'..=b'9')) {
                *at += 1;
            }
            if *at > from { Ok(()) } else { Err(Bad::Syntax) }
        };
        let mut at = start + (b[start] == b'-') as usize;
        let first = at;
        digits(&mut at)?;
        if b[first] == b'0' && at > first + 1 {
            return Err(Bad::Syntax);
        }
        if b.get(at) == Some(&b'.') {
            at += 1;
            digits(&mut at)?;
        }
        if matches!(b.get(at), Some(b'e' | b'E')) {
            at += 1;
            at += matches!(b.get(at), Some(b'+' | b'-')) as usize;
            digits(&mut at)?;
        }
        self.at = at;
        self.text[start..at].parse().map_err(|_| Bad::Syntax)
    }

    /// Whether there is a `null` here, which is then passed over.
    pub fn null(&mut self) -> Result<bool, Bad> {
        if self.peek() == Some(b'n') { self.word("null").map(|_| true) } else { Ok(false) }
    }
    pub fn boolean(&mut self) -> Result<bool, Bad> {
        match self.peek() {
            Some(b't') => self.word("true").map(|_| true),
            Some(b'f') => self.word("false").map(|_| false),
            _ => self.shape("boolean"),
        }
    }

    /// Passes over any value.
    pub fn skip(&mut self) -> Result<(), Bad> {
        match self.peek() {
            Some(b'{') => self.object(|_, _| Ok(false)),
            Some(b'[') => self.list(|r| r.skip()),
            Some(b'"') => self.string().map(drop),
            Some(b't' | b'f') => self.boolean().map(drop),
            Some(b'n' | b'-' | b'0'..=b'9') => self.number().map(drop),
            _ => Err(Bad::Syntax),
        }
    }
}

impl Json for f64 {
    fn write(&self, w: &mut Writer) {
        let n = *self;
        w.out.push_str(&if !n.is_finite() {
            "null".into()
        } else if n.fract() == 0.0 && n.abs() < 1e15 {
            format!("{}", n as i64)
        } else {
            format!("{n:?}")
        });
    }
    fn read(r: &mut Reader) -> Result<f64, Bad> {
        r.number()
    }
}
impl Json for bool {
    fn write(&self, w: &mut Writer) {
        w.out.push_str(if *self { "true" } else { "false" });
    }
    fn read(r: &mut Reader) -> Result<bool, Bad> {
        r.boolean()
    }
}
impl Json for String {
    fn write(&self, w: &mut Writer) {
        w.text(self);
    }
    fn read(r: &mut Reader) -> Result<String, Bad> {
        r.string()
    }
}
impl<T: Json> Json for Option<T> {
    fn write(&self, w: &mut Writer) {
        match self { Some(v) => v.write(w), None => w.out.push_str("null") }
    }
    fn read(r: &mut Reader) -> Result<Option<T>, Bad> {
        if r.null()? { Ok(None) } else { T::read(r).map(Some) }
    }
}
impl<T: Json> Json for Vec<T> {
    fn write(&self, w: &mut Writer) {
        w.open('[');
        let mut first = true;
        for x in self {
            w.comma(&mut first);
            // Stop early: a value that contains itself many times over could go on for long.
            if !w.deep {
                x.write(w);
            }
        }
        w.close(']');
    }
    fn read(r: &mut Reader) -> Result<Vec<T>, Bad> {
        let mut v = Vec::new();
        r.list(|r| {
            v.push(T::read(r)?);
            Ok(())
        })?;
        v.shrink_to_fit();
        Ok(v)
    }
}
impl<T: Json> Json for Rc<Vec<T>> {
    fn write(&self, w: &mut Writer) {
        (**self).write(w)
    }
    fn read(r: &mut Reader) -> Result<Self, Bad> {
        Vec::read(r).map(Rc::new)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_come_back() {
        let v = vec!["ซื้อน้ำ \"ดื่ม\"\n\\ 😀".to_string(), "\u{1}\u{7f}\u{2028}".into(), String::new()];
        assert_eq!(from_text::<Vec<String>>(&to_text(&v).unwrap()).unwrap(), v);
        for n in [0.0, -1.0, 0.1 + 0.2, 1e300, 5e-324, 1e15, 123456789012345680000.0, -2.5e-7, f64::MAX] {
            assert_eq!(from_text::<f64>(&to_text(&n).unwrap()).unwrap(), n);
        }
        assert!(from_text::<f64>(&to_text(&f64::INFINITY).unwrap()).unwrap().is_nan());
        assert_eq!(from_text::<Vec<bool>>("\u{feff} [ true ,false ] \r\n").unwrap(), [true, false]);
        let v = vec![Some("null".to_string()), None];
        assert_eq!(to_text(&v).unwrap(), r#"["null",null]"#);
        assert_eq!(from_text::<Vec<Option<String>>>(&to_text(&v).unwrap()).unwrap(), v);
        assert_eq!(from_text::<String>(r#""\ud83d\ude00 \u0e01 \ud83d x \/""#).unwrap(), "😀 ก \u{fffd} x /");
    }

    #[test]
    fn broken_text_is_damage_and_another_shape_is_not() {
        for bad in ["", " ", "[", "[1", "[1,", "[1,]", "[01]", "[1.]", "[+1]", "[1]x", "[\"a]", "\"\\x\"", "\"\\u12\"", "{\"a\"}", "{\"a\":1,}", "{a:1}", "nul", "\u{0}\u{0}\u{0}", "\"a\nb\"", "[1 2]", "'a'"] {
            assert_eq!(check(bad), Err(Bad::Syntax), "{bad:?}");
            assert_eq!(from_text::<Vec<f64>>(bad), Err(Bad::Syntax), "{bad:?}");
        }
        for other in ["{}", "\"a\"", "[true]", "[1,\"2\"]", "null"] {
            assert!(matches!(from_text::<Vec<f64>>(other), Err(Bad::Shape(_))), "{other}");
        }
        assert_eq!(from_text::<Vec<f64>>("[1,2,\"x\"]"), Err(Bad::Shape("[2] must be number".into())));
        // Wrong at the start and cut off at the end.
        assert_eq!(from_text::<Vec<f64>>("[\"x\", 1"), Err(Bad::Syntax));
    }

    #[test]
    fn endless_nesting_is_refused_both_ways() {
        let deep = "[".repeat(5_000_000);
        assert_eq!(check(&deep), Err(Bad::Syntax));
        let ok = format!("{}{}", "[".repeat(DEPTH), "]".repeat(DEPTH));
        assert_eq!(check(&ok), Ok(()));
        struct Nest(usize);
        impl Json for Nest {
            fn write(&self, w: &mut Writer) {
                w.open('[');
                if self.0 > 0 {
                    Nest(self.0 - 1).write(w);
                }
                w.close(']');
            }
            fn read(r: &mut Reader) -> Result<Nest, Bad> {
                r.skip().map(|_| Nest(0))
            }
        }
        assert!(to_text(&Nest(DEPTH - 1)).is_ok());
        assert_eq!(to_text(&Nest(DEPTH)).unwrap_err().code, "too_deep");
    }

    /// Any bytes at all: an answer, never a crash. Small and repeatable, so it runs every time.
    #[test]
    fn noise_never_crashes() {
        let pieces = ["{", "}", "[", "]", ",", ":", "\"", "\\", "\\u", "d83d", "true", "null", "-", "0", "1e", "9", ".", " ", "ก", "\u{0}", "a"];
        let mut x = 7u64;
        for _ in 0..200_000 {
            let mut s = String::new();
            for _ in 0..(x % 12) + 1 {
                x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                s.push_str(pieces[(x >> 33) as usize % pieces.len()]);
            }
            let _ = check(&s);
            let _ = from_text::<Vec<String>>(&s);
        }
    }
}
