//! `<svg>`: from tags in JSX, or from a `.svg` file, to paths of lines and curves. What cannot be drawn
//! is an error here, never left out.
use crate::css::color_of;
use std::fmt::Write;

pub type Pos = (usize, usize);
/// Place, message, hint.
pub type Problem = (Pos, String, Option<String>);
type Res<T> = Result<T, Problem>;

/// A tag, wherever it came from. Attributes are named as in SVG (`stroke-width`).
pub struct El {
    pub tag: String,
    pub pos: Pos,
    pub attrs: Vec<(String, String, Pos)>,
    pub kids: Vec<El>,
}

fn fail<T>(p: Pos, m: impl Into<String>, h: impl Into<String>) -> Res<T> {
    let h = h.into();
    Err((p, m.into(), (!h.is_empty()).then_some(h)))
}

/// Attributes that go down to the shapes inside.
pub const PAINT: &[&str] = &[
    "fill", "stroke", "stroke-width", "stroke-linecap", "stroke-linejoin", "stroke-miterlimit", "stroke-dasharray", "stroke-dashoffset", "fill-rule", "fill-opacity", "stroke-opacity",
    "opacity", "transform",
];
pub const SHAPES: &[&str] = &["path", "circle", "ellipse", "rect", "line", "polyline", "polygon"];

/// How JSX writes an attribute, if it differs.
pub fn jsx_name(svg: &str) -> String {
    let mut out = String::new();
    let mut up = false;
    for c in svg.chars() {
        if c == '-' { up = true } else { out.push(if std::mem::take(&mut up) { c.to_ascii_uppercase() } else { c }) }
    }
    out
}

#[derive(Clone, Copy, PartialEq)]
enum Ink { None, Current, Rgba(u32) }

type Mat = [f32; 6];
fn join(m: Mat, n: Mat) -> Mat {
    [m[0] * n[0] + m[2] * n[1], m[1] * n[0] + m[3] * n[1], m[0] * n[2] + m[2] * n[3], m[1] * n[2] + m[3] * n[3], m[0] * n[4] + m[2] * n[5] + m[4], m[1] * n[4] + m[3] * n[5] + m[5]]
}
const SAME: Mat = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

#[derive(Clone)]
struct Look {
    fill: Ink,
    stroke: Ink,
    width: f32,
    cap: u8,
    join: u8,
    miter: f32,
    dash: Vec<f32>,
    dash_at: f32,
    even: bool,
    fill_part: f32,
    stroke_part: f32,
    /// `opacity` of a group with a single shape in it.
    whole: f32,
    map: Mat,
}

/// The size a picture has by itself and its shapes, as Rust.
pub struct Done {
    pub code: String,
    /// The file does not say how large it is.
    pub no_size: bool,
}

pub fn draw(svg: &El) -> Result<Done, Vec<Problem>> {
    let mut problems = Vec::new();
    let get = |n: &str| svg.attrs.iter().find(|a| a.0 == n);
    let mut size = [None, None];
    for (i, n) in ["width", "height"].iter().enumerate() {
        if let Some(a) = get(n) {
            match number(&a.1) {
                Some(v) if v > 0.0 => size[i] = Some(v),
                // `100%` is what a picture without a size does anyway.
                _ if a.1.trim().ends_with('%') => {}
                _ => problems.push((a.2, format!("{n}=\"{}\" is not valid", a.1), Some("Use a number, such as 24".into()))),
            }
        }
    }
    let view = match get("viewBox") {
        Some(a) => match numbers(&a.1).as_deref() {
            Some(&[x, y, w, h]) if w > 0.0 && h > 0.0 => [x, y, w, h],
            _ => {
                problems.push((a.2, "viewBox must be four numbers".into(), Some("Such as viewBox=\"0 0 24 24\"".into())));
                [0.0, 0.0, 1.0, 1.0]
            }
        },
        None => match size {
            [Some(w), Some(h)] => [0.0, 0.0, w, h],
            _ => {
                problems.push((svg.pos, "<svg> needs a viewBox".into(), Some("Such as viewBox=\"0 0 24 24\"".into())));
                [0.0, 0.0, 1.0, 1.0]
            }
        },
    };
    if let Some(a) = get("preserveAspectRatio").filter(|a| !matches!(a.1.trim(), "xMidYMid" | "xMidYMid meet")) {
        problems.push((a.2, "preserveAspectRatio only supports its default value for now".into(), Some("Remove it. Recur always centers the image and keeps its proportions".into())));
    }
    let start = Look { fill: Ink::Rgba(0xff00_0000), stroke: Ink::None, width: 1.0, cap: 0, join: 0, miter: 4.0, dash: Vec::new(), dash_at: 0.0, even: false, fill_part: 1.0, stroke_part: 1.0, whole: 1.0, map: SAME };
    let mut shapes = Vec::new();
    walk(svg, &start, &mut shapes, &mut problems);
    if !problems.is_empty() {
        return Err(problems);
    }
    let ratio = view[2] / view[3];
    let own = match size { [Some(w), Some(h)] => [w, h], [Some(w), None] => [w, w / ratio], [None, Some(h)] => [h * ratio, h], _ => [view[2], view[3]] };
    Ok(Done { code: format!("vector::Drawing {{ view: {view:?}, size: {own:?}, shapes: &[{}] }}", shapes.join(", ")), no_size: size == [None, None] })
}

fn walk(e: &El, from: &Look, out: &mut Vec<String>, problems: &mut Vec<Problem>) {
    let mut look = from.clone();
    let mut faint = None;
    let shape = SHAPES.contains(&e.tag.as_str());
    let mut attrs: Vec<(&str, &str, Pos)> = Vec::new();
    for (n, v, p) in &e.attrs {
        if n == "style" {
            for d in v.split(';').filter(|d| !d.trim().is_empty()) {
                let (n, v) = d.split_once(':').unwrap_or((d, ""));
                attrs.push((n.trim(), v.trim(), *p));
            }
        } else {
            attrs.push((n, v, *p));
        }
    }
    for &(n, v, p) in &attrs {
        let r = if n == "opacity" {
            fraction(v).map(|o| faint = Some((o, p))).ok_or((p, format!("opacity=\"{v}\" is not valid"), Some("Use a number from 0 to 1".to_string())))
        } else if n == "transform" && e.tag == "svg" {
            fail(p, "transform cannot be put on the <svg>", "Use transform in CSS, or wrap what is inside in <g transform=\"...\">")
        } else if PAINT.contains(&n) {
            look.set(n, v, p)
        } else if own(&e.tag, n) || ignored(n) {
            Ok(())
        } else {
            fail(p, format!("{n} on <{}> is not supported yet", e.tag), "")
        };
        if let Err(x) = r {
            problems.push(x);
        }
    }
    // Shapes that lie on each other would show through, so this works only for a single one that is
    // either filled or outlined.
    let faint = faint.filter(|f| f.0 != 1.0);
    look.whole *= faint.map_or(1.0, |f| f.0);
    if look.whole != 1.0 && !(shape && look.fill != Ink::None && look.stroke != Ink::None) && count(e) <= 1 {
        if shape {
            look.fill_part *= look.whole;
            look.stroke_part *= look.whole;
        }
    } else if look.whole != 1.0 {
        if let Some((_, p)) = faint.or(shape.then_some((1.0, e.pos))) {
            problems.push((p, "opacity in an <svg> only works on shapes with just a fill or just a stroke".into(), Some(if e.tag == "svg" { "Use opacity in the CSS of the <svg> instead" } else { "Use fill-opacity or stroke-opacity instead" }.into())));
        }
    }
    let get = |n: &str| attrs.iter().find(|a| a.0 == n).map(|a| (a.1, a.2));
    if shape {
        if let Some(k) = e.kids.iter().find(|k| !describes(&k.tag)) {
            problems.push((k.pos, format!("<{}> cannot have tags in it", e.tag), None));
        }
        match outline(e, &get) {
            Ok(path) => match look.code(&path, e.pos) {
                Ok(Some(c)) => out.push(c),
                Ok(None) => {}
                Err(p) => problems.push(p),
            },
            Err(p) => problems.push(p),
        }
        return;
    }
    for k in &e.kids {
        match k.tag.as_str() {
            "g" => walk(k, &look, out, problems),
            t if SHAPES.contains(&t) => walk(k, &look, out, problems),
            t if describes(t) => {}
            "defs" if k.kids.is_empty() => {}
            "defs" | "linearGradient" | "radialGradient" => problems.push((k.pos, "Gradients and parts defined for reuse in an <svg> are not supported yet".into(), Some("Use a single color, or convert the image to .png".into()))),
            "text" | "tspan" => problems.push((k.pos, "Text in an <svg> is not supported yet".into(), Some("Convert the letters to paths in a drawing program, or put the text outside the <svg>".into()))),
            "animate" | "animateTransform" | "animateMotion" | "set" => problems.push((k.pos, format!("<{}> is not supported yet", k.tag), Some("Animate the whole <svg> with animation in CSS instead".into()))),
            t => problems.push((k.pos, format!("<{t}> in an <svg> is not supported yet"), Some(format!("Available: g, {}", SHAPES.join(", "))))),
        }
    }
}

/// How many shapes there are.
fn count(e: &El) -> usize {
    SHAPES.contains(&e.tag.as_str()) as usize + e.kids.iter().map(count).sum::<usize>()
}

/// Tags that only tell people or other programs something.
fn describes(tag: &str) -> bool {
    matches!(tag, "title" | "desc" | "metadata") || tag.contains(':')
}
/// Attributes that change nothing in what is drawn here.
fn ignored(n: &str) -> bool {
    n.contains(':') || n.starts_with("aria-") || n.starts_with("data-") || matches!(n, "xmlns" | "version" | "id" | "class" | "role" | "focusable" | "enable-background" | "baseProfile" | "shape-rendering" | "color-interpolation-filters")
}
fn own(tag: &str, n: &str) -> bool {
    match tag {
        "svg" => matches!(n, "viewBox" | "width" | "height" | "preserveAspectRatio" | "x" | "y"),
        "path" => matches!(n, "d"),
        "circle" => matches!(n, "cx" | "cy" | "r"),
        "ellipse" => matches!(n, "cx" | "cy" | "rx" | "ry"),
        "rect" => matches!(n, "x" | "y" | "width" | "height" | "rx" | "ry"),
        "line" => matches!(n, "x1" | "y1" | "x2" | "y2"),
        "polyline" | "polygon" => n == "points",
        _ => false,
    }
}

impl Look {
    fn set(&mut self, n: &str, v: &str, p: Pos) -> Res<()> {
        let v = v.trim();
        let wrong = |h: &str| fail(p, format!("{n}=\"{v}\" cannot be used"), h);
        let part = |list: &[&str]| list.iter().position(|x| *x == v).map(|i| i as u8);
        match n {
            "fill" | "stroke" => {
                let ink = if v == "none" { Ink::None } else if v.starts_with("url(") {
                    return fail(p, format!("{n}=\"{v}\" is not supported yet"), "Use a single color, or convert the image to .png");
                } else {
                    match color_of(v) { Ok(None) => Ink::Current, Ok(Some(c)) => Ink::Rgba(c), Err(_) => return wrong("Use a color, such as #0ea5e9, currentColor or none") }
                };
                if n == "fill" { self.fill = ink } else { self.stroke = ink }
            }
            "stroke-width" => match number(v) { Some(w) if w >= 0.0 => self.width = w, _ => return wrong("Use a number, such as 2") },
            "stroke-miterlimit" => match number(v) { Some(w) if w >= 1.0 => self.miter = w, _ => return wrong("Use a number from 1") },
            "stroke-dashoffset" => match number(v) { Some(w) => self.dash_at = w, _ => return wrong("Use a number") },
            "stroke-dasharray" => self.dash = if v == "none" { Vec::new() } else { match numbers(v) { Some(l) if l.iter().all(|x| *x >= 0.0) => l, _ => return wrong("Use numbers separated by spaces, such as 4 2") } },
            "stroke-linecap" => match part(&["butt", "round", "square"]) { Some(i) => self.cap = i, None => return wrong("Available: butt, round and square") },
            "stroke-linejoin" => match part(&["miter", "round", "bevel"]) { Some(i) => self.join = i, None => return wrong("Available: miter, round and bevel") },
            "fill-rule" => match part(&["nonzero", "evenodd"]) { Some(i) => self.even = i == 1, None => return wrong("Available: nonzero and evenodd") },
            "fill-opacity" => match fraction(v) { Some(o) => self.fill_part = o, None => return wrong("Use a number from 0 to 1") },
            "stroke-opacity" => match fraction(v) { Some(o) => self.stroke_part = o, None => return wrong("Use a number from 0 to 1") },
            _ => match transform(v) { Some(m) => self.map = join(self.map, m), None => return wrong("Available: translate, scale, rotate, matrix, skewX and skewY") },
        }
        Ok(())
    }

    /// The finished shape, or None if nothing of it shows.
    fn code(&self, path: &[Op], pos: Pos) -> Res<Option<String>> {
        let ink = |i: Ink, part: f32| match i {
            Ink::Current if part > 0.0 => Some(format!("vector::Ink::Current({part:?})")),
            Ink::Rgba(c) => { let a = ((c >> 24) as f32 * part).round() as u32; (a > 0).then(|| format!("vector::Ink::Rgba({:#010x})", c & 0xff_ffff | a << 24)) }
            _ => None,
        };
        let (fill, stroke) = (ink(self.fill, self.fill_part), ink(self.stroke, self.stroke_part).filter(|_| self.width > 0.0));
        if path.len() < 2 || fill.is_none() && stroke.is_none() {
            return Ok(None);
        }
        let m = self.map;
        let (long, wide) = (m[0].hypot(m[1]), m[2].hypot(m[3]));
        if stroke.is_some() && ((long - wide).abs() > 0.001 * long.max(wide) || (m[0] * m[2] + m[1] * m[3]).abs() > 0.001 * long * wide) {
            return fail(pos, "The stroke of a shape that is skewed or stretched in one direction cannot be drawn yet", "Scale both directions equally, or use only a fill");
        }
        let (mut ops, mut at) = (String::new(), String::new());
        for o in path {
            let (c, p): (char, &[(f32, f32)]) = match o { Op::Move(p) => ('M', std::slice::from_ref(p)), Op::Line(p) => ('L', std::slice::from_ref(p)), Op::Curve(p) => ('C', p), Op::Close => ('Z', &[]) };
            ops.push(c);
            for (x, y) in p {
                // More digits than any screen can show would only make the program larger.
                let n = |v: f32| (v * 10000.0).round() / 10000.0;
                let _ = write!(at, "{:?}, {:?}, ", n(m[0] * x + m[2] * y + m[4]), n(m[1] * x + m[3] * y + m[5]));
            }
        }
        let stroke = stroke.map_or("None".to_string(), |s| {
            // An odd number of dashes counts twice, which the program does by itself.
            let dash: Vec<f32> = if self.dash.iter().sum::<f32>() > 0.0 { self.dash.iter().map(|d| d * long).collect() } else { Vec::new() };
            format!("Some(&vector::Stroke {{ ink: {s}, width: {:?}, cap: {}, join: {}, miter: {:?}, dash: &{dash:?}, dash_at: {:?} }})", self.width * long, self.cap, self.join, self.miter, self.dash_at * long)
        });
        Ok(Some(format!("vector::Shape {{ path: b\"{ops}\", at: &[{at}], fill: {}, even: {}, stroke: {stroke} }}", fill.unwrap_or("vector::Ink::None".into()), self.even)))
    }
}

/// A length without a unit, or in `px`.
fn number(v: &str) -> Option<f32> {
    v.trim().trim_end_matches("px").trim().parse::<f32>().ok().filter(|v| v.is_finite())
}
fn fraction(v: &str) -> Option<f32> {
    let v = v.trim();
    match v.strip_suffix('%') { Some(p) => number(p).map(|p| p / 100.0), None => number(v) }.map(|v| v.clamp(0.0, 1.0))
}
/// Numbers with spaces or commas between them.
fn numbers(v: &str) -> Option<Vec<f32>> {
    let mut s = Scan { s: v.as_bytes(), i: 0 };
    let mut out = Vec::new();
    while !s.done() {
        out.push(s.number()?);
        if s.s[s.i..].starts_with(b"px") {
            s.i += 2;
        }
    }
    Some(out)
}
fn transform(v: &str) -> Option<Mat> {
    let mut m = SAME;
    let mut rest = v.trim();
    while !rest.is_empty() {
        let (name, r) = rest.split_once('(')?;
        let (args, r) = r.split_once(')')?;
        let a = numbers(args)?;
        let turn = |d: f32| { let (s, c) = d.to_radians().sin_cos(); [c, s, -s, c, 0.0, 0.0] };
        let n = match (name.trim(), &a[..]) {
            ("translate", [x]) => [1.0, 0.0, 0.0, 1.0, *x, 0.0],
            ("translate", [x, y]) => [1.0, 0.0, 0.0, 1.0, *x, *y],
            ("scale", [k]) => [*k, 0.0, 0.0, *k, 0.0, 0.0],
            ("scale", [x, y]) => [*x, 0.0, 0.0, *y, 0.0, 0.0],
            ("rotate", [d]) => turn(*d),
            ("rotate", [d, x, y]) => join(join([1.0, 0.0, 0.0, 1.0, *x, *y], turn(*d)), [1.0, 0.0, 0.0, 1.0, -x, -y]),
            ("skewX", [d]) => [1.0, 0.0, d.to_radians().tan(), 1.0, 0.0, 0.0],
            ("skewY", [d]) => [1.0, d.to_radians().tan(), 0.0, 1.0, 0.0, 0.0],
            ("matrix", &[a, b, c, d, e, f]) => [a, b, c, d, e, f],
            _ => return None,
        };
        m = join(m, n);
        rest = r.trim_start_matches([' ', ',', '\n', '\t', '\r']);
    }
    Some(m)
}

// ---- outlines ----

type P = (f32, f32);
#[derive(Clone, Copy, Debug)]
enum Op { Move(P), Line(P), Curve([P; 3]), Close }

/// A quarter of a circle as a curve.
const ROUND: f32 = 0.552_284_8;

fn outline<'a>(e: &El, get: &dyn Fn(&str) -> Option<(&'a str, Pos)>) -> Res<Vec<Op>> {
    let n = |name: &str| match get(name) {
        None => Ok(0.0),
        Some((v, p)) => number(v).ok_or((p, format!("{name}=\"{v}\" is not valid"), Some("Use a number, such as 12".to_string()))),
    };
    let round = |cx: f32, cy: f32, rx: f32, ry: f32| {
        if rx <= 0.0 || ry <= 0.0 {
            return Vec::new();
        }
        let (kx, ky) = (rx * ROUND, ry * ROUND);
        vec![
            Op::Move((cx + rx, cy)),
            Op::Curve([(cx + rx, cy + ky), (cx + kx, cy + ry), (cx, cy + ry)]),
            Op::Curve([(cx - kx, cy + ry), (cx - rx, cy + ky), (cx - rx, cy)]),
            Op::Curve([(cx - rx, cy - ky), (cx - kx, cy - ry), (cx, cy - ry)]),
            Op::Curve([(cx + kx, cy - ry), (cx + rx, cy - ky), (cx + rx, cy)]),
            Op::Close,
        ]
    };
    Ok(match e.tag.as_str() {
        "circle" => round(n("cx")?, n("cy")?, n("r")?, n("r")?),
        "ellipse" => round(n("cx")?, n("cy")?, n("rx")?, n("ry")?),
        "line" => vec![Op::Move((n("x1")?, n("y1")?)), Op::Line((n("x2")?, n("y2")?))],
        "rect" => {
            let (x, y, w, h) = (n("x")?, n("y")?, n("width")?, n("height")?);
            if w <= 0.0 || h <= 0.0 {
                return Ok(Vec::new());
            }
            // One radius stands for both.
            let (rx, ry) = match (get("rx"), get("ry")) { (Some(_), None) => (n("rx")?, n("rx")?), (None, Some(_)) => (n("ry")?, n("ry")?), _ => (n("rx")?, n("ry")?) };
            let (rx, ry) = (rx.clamp(0.0, w / 2.0), ry.clamp(0.0, h / 2.0));
            if rx == 0.0 || ry == 0.0 {
                return Ok(vec![Op::Move((x, y)), Op::Line((x + w, y)), Op::Line((x + w, y + h)), Op::Line((x, y + h)), Op::Close]);
            }
            let (kx, ky, r, b) = (rx * (1.0 - ROUND), ry * (1.0 - ROUND), x + w, y + h);
            vec![
                Op::Move((x + rx, y)), Op::Line((r - rx, y)), Op::Curve([(r - kx, y), (r, y + ky), (r, y + ry)]), Op::Line((r, b - ry)), Op::Curve([(r, b - ky), (r - kx, b), (r - rx, b)]),
                Op::Line((x + rx, b)), Op::Curve([(x + kx, b), (x, b - ky), (x, b - ry)]), Op::Line((x, y + ry)), Op::Curve([(x, y + ky), (x + kx, y), (x + rx, y)]), Op::Close,
            ]
        }
        "polyline" | "polygon" => {
            let (v, p) = get("points").ok_or((e.pos, format!("<{}> needs points", e.tag), None))?;
            let Some(l) = numbers(v).filter(|l| l.len() % 2 == 0) else { return fail(p, "points must be pairs of numbers", "Such as points=\"4 12 10 18 20 6\"") };
            let mut out: Vec<Op> = l.chunks(2).enumerate().map(|(i, p)| if i == 0 { Op::Move((p[0], p[1])) } else { Op::Line((p[0], p[1])) }).collect();
            if e.tag == "polygon" && !out.is_empty() {
                out.push(Op::Close);
            }
            out
        }
        _ => {
            let (v, p) = get("d").ok_or((e.pos, "<path> needs d".to_string(), None))?;
            path(v).map_err(|m| (p, format!("Cannot read the d of this <path>: {m}"), None))?
        }
    })
}

struct Scan<'a> {
    s: &'a [u8],
    i: usize,
}
impl Scan<'_> {
    fn space(&mut self) {
        while self.s.get(self.i).is_some_and(|c| c.is_ascii_whitespace() || *c == b',') {
            self.i += 1;
        }
    }
    fn done(&mut self) -> bool {
        self.space();
        self.i >= self.s.len()
    }
    /// `-1.5.5` is two numbers.
    fn number(&mut self) -> Option<f32> {
        self.space();
        let from = self.i;
        let at = |i: usize| self.s.get(i).copied().unwrap_or(0);
        let mut i = from;
        if matches!(at(i), b'+' | b'-') { i += 1 }
        while at(i).is_ascii_digit() { i += 1 }
        if at(i) == b'.' {
            i += 1;
            while at(i).is_ascii_digit() { i += 1 }
        }
        if matches!(at(i), b'e' | b'E') && (at(i + 1).is_ascii_digit() || matches!(at(i + 1), b'+' | b'-') && at(i + 2).is_ascii_digit()) {
            i += 2;
            while at(i).is_ascii_digit() { i += 1 }
        }
        let v = std::str::from_utf8(&self.s[from..i]).ok()?.parse().ok()?;
        self.i = i;
        Some(v)
    }
    /// 0 or 1, which may stick to the next number.
    fn flag(&mut self) -> Option<bool> {
        self.space();
        let c = *self.s.get(self.i)?;
        self.i += 1;
        match c { b'0' => Some(false), b'1' => Some(true), _ => None }
    }
}

fn path(d: &str) -> Result<Vec<Op>, String> {
    let mut s = Scan { s: d.as_bytes(), i: 0 };
    let mut out = Vec::new();
    let (mut at, mut start): (P, P) = ((0.0, 0.0), (0.0, 0.0));
    // The last control point, for curves that go on smoothly: of a cubic and of a quadratic one.
    let (mut cubic, mut quad): (Option<P>, Option<P>) = (None, None);
    let mut cmd = 0u8;
    while !s.done() {
        let c = s.s[s.i];
        if c.is_ascii_alphabetic() {
            cmd = c;
            s.i += 1;
        } else if cmd == 0 || cmd == b'Z' || cmd == b'z' {
            return Err(format!("{:?} was not expected", c as char));
        }
        let own = cmd.is_ascii_lowercase();
        if out.is_empty() && !matches!(cmd, b'M' | b'm') {
            return Err("it must start with M".into());
        }
        let bad = || format!("there are not enough numbers after {}", cmd as char);
        let base = if own { at } else { (0.0, 0.0) };
        let pair = |s: &mut Scan| -> Result<P, String> { Ok((s.number().ok_or_else(bad)? + base.0, s.number().ok_or_else(bad)? + base.1)) };
        let (c0, q0) = (cubic.take(), quad.take());
        let mirror = |p: Option<P>| p.map_or(at, |p| (2.0 * at.0 - p.0, 2.0 * at.1 - p.1));
        match cmd.to_ascii_uppercase() {
            b'M' => {
                at = pair(&mut s)?;
                start = at;
                out.push(Op::Move(at));
                // More pairs after the first are lines.
                cmd = if own { b'l' } else { b'L' };
            }
            b'L' => {
                at = pair(&mut s)?;
                out.push(Op::Line(at));
            }
            b'H' => {
                at.0 = s.number().ok_or_else(bad)? + base.0;
                out.push(Op::Line(at));
            }
            b'V' => {
                at.1 = s.number().ok_or_else(bad)? + base.1;
                out.push(Op::Line(at));
            }
            k @ (b'C' | b'S') => {
                let a = if k == b'C' { pair(&mut s)? } else { mirror(c0) };
                let (b, e) = (pair(&mut s)?, pair(&mut s)?);
                out.push(Op::Curve([a, b, e]));
                cubic = Some(b);
                at = e;
            }
            k @ (b'Q' | b'T') => {
                let q = if k == b'Q' { pair(&mut s)? } else { mirror(q0) };
                let e = pair(&mut s)?;
                let third = |p: P| (p.0 + (q.0 - p.0) * 2.0 / 3.0, p.1 + (q.1 - p.1) * 2.0 / 3.0);
                out.push(Op::Curve([third(at), third(e), e]));
                quad = Some(q);
                at = e;
            }
            b'A' => {
                let (rx, ry, turn) = (s.number().ok_or_else(bad)?, s.number().ok_or_else(bad)?, s.number().ok_or_else(bad)?);
                let (large, sweep) = (s.flag().ok_or_else(bad)?, s.flag().ok_or_else(bad)?);
                let e = pair(&mut s)?;
                arc(at, e, rx.abs(), ry.abs(), turn, large, sweep, &mut out);
                at = e;
            }
            b'Z' => {
                out.push(Op::Close);
                at = start;
            }
            _ => return Err(format!("unknown command {}", cmd as char)),
        }
    }
    Ok(out)
}

/// Part of an ellipse as curves (SVG 1.1, F.6).
#[allow(clippy::too_many_arguments)]
fn arc(a: P, b: P, rx: f32, ry: f32, turn: f32, large: bool, sweep: bool, out: &mut Vec<Op>) {
    if a == b {
        return;
    }
    if rx == 0.0 || ry == 0.0 {
        return out.push(Op::Line(b));
    }
    let (ax, ay, bx, by) = (a.0 as f64, a.1 as f64, b.0 as f64, b.1 as f64);
    let (mut rx, mut ry) = (rx as f64, ry as f64);
    let (sin, cos) = (turn as f64).to_radians().sin_cos();
    let (dx, dy) = ((ax - bx) / 2.0, (ay - by) / 2.0);
    let (x, y) = (cos * dx + sin * dy, -sin * dx + cos * dy);
    let need = (x / rx).powi(2) + (y / ry).powi(2);
    if need > 1.0 {
        rx *= need.sqrt();
        ry *= need.sqrt();
    }
    let k = ((rx * rx * ry * ry - rx * rx * y * y - ry * ry * x * x) / (rx * rx * y * y + ry * ry * x * x)).max(0.0).sqrt() * if large == sweep { -1.0 } else { 1.0 };
    let (mx, my) = (k * rx * y / ry, -k * ry * x / rx);
    let (cx, cy) = (cos * mx - sin * my + (ax + bx) / 2.0, sin * mx + cos * my + (ay + by) / 2.0);
    let from = ((y - my) / ry).atan2((x - mx) / rx);
    let to = ((-y - my) / ry).atan2((-x - mx) / rx);
    let mut way = to - from;
    if sweep && way < 0.0 { way += std::f64::consts::TAU }
    if !sweep && way > 0.0 { way -= std::f64::consts::TAU }
    let n = (way.abs() / std::f64::consts::FRAC_PI_2 - 1e-6).ceil().max(1.0) as usize;
    let step = way / n as f64;
    let h = 4.0 / 3.0 * (step / 4.0).tan();
    let at = |u: f64, v: f64| ((cx + cos * rx * u - sin * ry * v) as f32, (cy + sin * rx * u + cos * ry * v) as f32);
    for i in 0..n {
        let (s0, c0) = (from + step * i as f64).sin_cos();
        let (s1, c1) = (from + step * (i + 1) as f64).sin_cos();
        let end = if i + 1 == n { b } else { at(c1, s1) };
        out.push(Op::Curve([at(c0 - h * s0, s0 + h * c0), at(c1 + h * s1, s1 - h * c1), end]));
    }
}

/// Reads a `.svg` file.
pub fn file(text: &str) -> Result<Done, Vec<Problem>> {
    let doc = roxmltree::Document::parse_with_options(text, roxmltree::ParsingOptions { allow_dtd: true, ..Default::default() }).map_err(|e| {
        let p = e.pos();
        let line: usize = text.split_inclusive('\n').take(p.row.saturating_sub(1) as usize).map(|l| l.len()).sum();
        let at = line + text[line..].chars().take(p.col.saturating_sub(1) as usize).map(char::len_utf8).sum::<usize>();
        vec![((at, at + 1), format!("The svg file is not well formed: {e}"), None)]
    })?;
    fn el(n: roxmltree::Node) -> El {
        const SVG: &str = "http://www.w3.org/2000/svg";
        let r = n.range();
        let foreign = n.tag_name().namespace().is_some_and(|x| x != SVG);
        let name = n.tag_name().name();
        El {
            tag: if foreign { format!("x:{name}") } else { name.to_string() },
            pos: (r.start, (r.start + 1 + name.len()).min(r.end)),
            attrs: n.attributes().map(|a| (if a.namespace().is_some() { format!("x:{}", a.name()) } else { a.name().to_string() }, a.value().to_string(), (a.range().start, a.range().end))).collect(),
            kids: n.children().filter(|c| c.is_element()).map(el).collect(),
        }
    }
    let root = el(doc.root_element());
    if root.tag != "svg" {
        return Err(vec![(root.pos, "This file does not start with <svg>".into(), None)]);
    }
    draw(&root)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ends(d: &str) -> Vec<P> {
        path(d).unwrap().iter().filter_map(|o| match o { Op::Move(p) | Op::Line(p) => Some(*p), Op::Curve(p) => Some(p[2]), Op::Close => None }).collect()
    }

    fn near(a: &[P], b: &[P]) {
        assert!(a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a.0 - b.0).abs() < 0.001 && (a.1 - b.1).abs() < 0.001), "{a:?} != {b:?}");
    }

    #[test]
    fn paths_in_every_spelling() {
        near(&ends("M1 2 3 4l1-1.5.5.25"), &[(1.0, 2.0), (3.0, 4.0), (4.0, 2.5), (4.5, 2.75)]);
        near(&ends("m1,2 1e1,0H5v-3zl1 1"), &[(1.0, 2.0), (11.0, 2.0), (5.0, 2.0), (5.0, -1.0), (2.0, 3.0)]);
        near(&ends("M0 0a5 5 0 0110 0A5 5 0 1 1 0 0"), &[(0.0, 0.0), (5.0, -5.0), (10.0, 0.0), (5.0, 5.0), (0.0, 0.0)]);
        // A circle too small for its ends grows until it fits.
        near(&ends("M0 0a1 1 0 0 1 10 0"), &[(0.0, 0.0), (5.0, -5.0), (10.0, 0.0)]);
        let Op::Curve(s) = path("M0 0C0 1 2 3 4 4S8 8 9 9").unwrap()[2] else { panic!() };
        near(&s, &[(6.0, 5.0), (8.0, 8.0), (9.0, 9.0)]);
        let Op::Curve(t) = path("M0 0Q3 3 6 0T12 0").unwrap()[2] else { panic!() };
        near(&t, &[(8.0, -2.0), (10.0, -2.0), (12.0, 0.0)]);
        for wrong in ["L1 1", "M1", "M1 1 2", "M1 1X", "M1 1Z3", "M0 0A1 1 0 2 0 1 1"] {
            assert!(path(wrong).is_err(), "{wrong}");
        }
    }

    #[test]
    fn transforms_go_from_the_outside_in() {
        let m = transform("translate(10 20) scale(2), rotate(90)").unwrap();
        let at = |x: f32, y: f32| (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]);
        near(&[at(1.0, 0.0), at(0.0, 1.0)], &[(10.0, 22.0), (8.0, 20.0)]);
        let m = transform("rotate(180 5 5)").unwrap();
        near(&[(m[4], m[5])], &[(10.0, 10.0)]);
        assert!(transform("turn(4)").is_none() && transform("scale()").is_none());
    }

    #[test]
    fn files() {
        let ok = |s: &str| file(s).unwrap_or_else(|p| panic!("{:?}", p[0].1));
        let d = ok("<?xml version='1.0'?><!DOCTYPE svg PUBLIC 'a' 'b'><svg xmlns='http://www.w3.org/2000/svg' xmlns:i='x:y' i:v='1' viewBox='0 0 24 12' width='48px'><title>t</title><i:thing/><metadata/><defs/>\
            <g style='fill:none; stroke:#f00' transform='scale(2)'><path d='M1 1h2'/><circle r='0'/></g></svg>");
        assert_eq!(d.code, "vector::Drawing { view: [0.0, 0.0, 24.0, 12.0], size: [48.0, 24.0], shapes: &[vector::Shape { path: b\"ML\", at: &[2.0, 2.0, 6.0, 2.0, ], fill: vector::Ink::None, even: false, \
            stroke: Some(&vector::Stroke { ink: vector::Ink::Rgba(0xffff0000), width: 2.0, cap: 0, join: 0, miter: 4.0, dash: &[], dash_at: 0.0 }) }] }");
        for (inside, says) in [
            ("<linearGradient/>", "Gradients"), ("<text>a</text>", "Text"), ("<rect fill='url(#a)'/>", "url"), ("<image/>", "<image>"), ("<g opacity='.5'><path d='M0 0h1'/><path d='M0 0h1'/></g>", "opacity"),
            ("<rect width='50%'/>", "width"), ("<path d='M0 0h1' stroke='red' transform='scale(1 2)'/>", "stretched"), ("<path d='q'/>", "M"), ("<circle clip-path='x'/>", "clip-path"), ("<use/>", "<use>"),
        ] {
            let e = file(&format!("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 1 1'>{inside}</svg>")).err().unwrap_or_else(|| panic!("{inside} was accepted"));
            assert!(e[0].1.contains(says), "{inside}: {}", e[0].1);
        }
        assert!(file("<svg").is_err() && file("<a/>").is_err() && file("<svg xmlns='http://www.w3.org/2000/svg'/>").is_err());
    }
}
