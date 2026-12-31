//! Pictures made of shapes (`<svg>`). The compiler turns every shape into a path of lines and curves;
//! here it is filled at the size it has on screen, so it is sharp at any size and needs no memory
//! between frames.
use crate::path::Op;
use crate::style::Color;
use crate::Str;

/// One picture. It fits into its box without changing its shape, in the middle.
#[derive(Debug)]
pub struct Drawing {
    /// Left, top, width and height of what is shown (`viewBox`).
    pub view: [f32; 4],
    /// Width and height it has by itself.
    pub size: [f32; 2],
    pub shapes: &'static [Shape<'static>],
    /// It fills its box in both directions, whatever that does to its shape (`preserveAspectRatio="none"`).
    pub stretch: bool,
}
impl Drawing {
    /// How far from the middle of `view` its shapes reach, in its own units. Curves stay within the
    /// points they are drawn with.
    pub fn reach(&self) -> f32 {
        let mid = (self.view[0] + self.view[2] / 2.0, self.view[1] + self.view[3] / 2.0);
        self.shapes.iter().fold(0.0f32, |most, s| {
            let far = s.at.chunks_exact(2).fold(0.0f32, |a, p| { let (x, y) = (p[0] - mid.0, p[1] - mid.1); a.max(x * x + y * y) });
            // Pointed corners and square ends stick out further than half of the line.
            let corners = || s.path.windows(2).any(|w| w[0] != b'M' && w[1] != b'M');
            most.max(far.sqrt() + s.stroke.map_or(0.0, |k| k.width / 2.0 * if k.join == 0 && corners() { k.miter.max(1.5) } else if k.cap == 2 { 1.5 } else { 1.0 }))
        })
    }
}
impl PartialEq for Drawing {
    fn eq(&self, o: &Drawing) -> bool {
        std::ptr::eq(self, o)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ink {
    None,
    /// `currentColor`, and how much of it.
    Current(f32),
    Rgba(Color),
}

#[derive(Clone, Copy, Debug)]
pub struct Shape<'a> {
    /// `M`, `L`, `C` and `Z` with their points in `at`.
    pub path: &'a [u8],
    pub at: &'a [f32],
    pub fill: Ink,
    /// `fill-rule: evenodd`
    pub even: bool,
    pub stroke: Option<&'static Stroke>,
}
#[derive(Debug)]
pub struct Stroke {
    pub ink: Ink,
    pub width: f32,
    /// 0 butt, 1 round, 2 square.
    pub cap: u8,
    /// 0 miter, 1 round, 2 bevel.
    pub join: u8,
    pub miter: f32,
    pub dash: &'static [f32],
    pub dash_at: f32,
    /// As wide as it says on screen, however large the picture is (`vectorEffect="non-scaling-stroke"`).
    pub fixed: bool,
}

/// The outline of one shape that the app draws itself: `<path d={line} />`.
#[derive(Clone, Debug)]
pub struct Traced {
    pub shape: usize,
    pub d: Str,
    path: Vec<u8>,
    at: Vec<f32>,
}
impl Traced {
    /// One that cannot be read shows nothing.
    pub fn new(shape: usize, d: Str) -> Traced {
        let mut t = Traced { shape, path: Vec::new(), at: Vec::new(), d };
        for o in crate::path::path(&t.d).unwrap_or_default() {
            let (c, p): (u8, &[(f32, f32)]) = match &o { Op::Move(p) => (b'M', std::slice::from_ref(p)), Op::Line(p) => (b'L', std::slice::from_ref(p)), Op::Curve(p) => (b'C', p), Op::Close => (b'Z', &[]) };
            t.path.push(c);
            t.at.extend(p.iter().flat_map(|p| [p.0, p.1]));
        }
        t
    }
    pub fn on<'a>(&'a self, s: &Shape<'a>) -> Shape<'a> {
        Shape { path: &self.path, at: &self.at, ..*s }
    }
}

/// From the picture's own units to pixels: (a x + c y + e, b x + d y + f). One number says how much
/// larger things get, unless it is stretched; then no line has a width that depends on it.
#[derive(Clone, Copy, Debug)]
pub struct Map {
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub d: f32,
    pub e: f32,
    pub f: f32,
    /// How many pixels one CSS pixel has.
    pub px: f32,
}
impl Map {
    /// Puts a picture into a box (left, top, width, height), turned around the point `mid`.
    pub fn new(d: &Drawing, to: [f32; 4], turn: f32, mid: (f32, f32), px: f32) -> Map {
        let view = &d.view;
        let (w, h) = (to[2] / view[2], to[3] / view[3]);
        let (w, h) = if d.stretch { (w, h) } else { (w.min(h), w.min(h)) };
        let (x, y) = (to[0] + (to[2] - view[2] * w) / 2.0 - view[0] * w - mid.0, to[1] + (to[3] - view[3] * h) / 2.0 - view[1] * h - mid.1);
        let (s, c) = turn.to_radians().sin_cos();
        Map { a: w * c, b: w * s, c: -h * s, d: h * c, e: c * x - s * y + mid.0, f: s * x + c * y + mid.1, px }
    }
    fn at(&self, x: f32, y: f32) -> P {
        (self.a * x + self.c * y + self.e, self.b * x + self.d * y + self.f)
    }
    fn scale(&self) -> f32 {
        self.a.hypot(self.b)
    }
}

type P = (f32, f32);

struct Edge {
    top: f32,
    bottom: f32,
    /// Where it is at `top`, and how far it goes to the side per row.
    x: f32,
    step: f32,
    way: i32,
}

/// Lines per row of pixels at which a shape is measured where its edges cross. Elsewhere it is exact.
const FINE: f32 = 16.0;

/// An edge that crosses the strip that is looked at: where it is at the top and at the bottom of it.
#[derive(Clone, Copy)]
struct Live {
    a: f32,
    b: f32,
    edge: u32,
}
/// Puts the last one where it belongs by what `key` says. The others are in order.
fn settle(list: &mut [Live], key: impl Fn(&Live) -> f32) {
    let Some((&v, _)) = list.split_last() else { return };
    let mut i = list.len() - 1;
    while i > 0 && key(&list[i - 1]) > key(&v) {
        list[i] = list[i - 1];
        i -= 1;
    }
    list[i] = v;
}

/// How much the covered part of a row grows from one pixel to the next, in 1/65536, and where it does,
/// one bit each. Whole numbers add up to the same whichever part of the window is drawn.
struct Row {
    /// The pixel that the first number stands for.
    left: i32,
    wide: usize,
    grow: Vec<i32>,
    touched: Vec<u64>,
}
impl Row {
    fn add(&mut self, k: usize, v: f32) {
        if k < self.wide {
            // To the nearest: this cuts off what comes after the point.
            self.grow[k] += (v * 65536.0 + if v < 0.0 { -0.5 } else { 0.5 }) as i32;
            self.touched[k / 64] |= 1 << (k % 64);
        }
    }
    /// Everything right of a line that goes from `a` to `b` while a strip `d` high goes by.
    fn right_of(&mut self, a: f32, b: f32, d: f32) {
        let (l, r) = (a.min(b), a.max(b));
        let (first, last) = (self.left as f32, (self.left + self.wide as i32) as f32);
        if l >= last {
            return;
        }
        if r <= first {
            return self.add(0, d);
        }
        if l < first || r > last {
            // The part that is out of sight goes the whole way outside.
            let long = r - l;
            if l < first {
                self.add(0, d * (first - l) / long);
            }
            return self.right_of(l.max(first), r.min(last), d * (r.min(last) - l.max(first)) / long);
        }
        // Nothing left of the window comes this far, so cutting off is the same as rounding down.
        let k = l as i32 as f32;
        let (at, x) = ((k as i32 - self.left) as usize, l - k);
        if r <= k + 1.0 {
            // Within one pixel: half of what lies between the two ends is covered.
            let part = x + (r - l) / 2.0;
            self.add(at, d * (1.0 - part));
            return self.add(at + 1, d * part);
        }
        // Over several pixels it covers a triangle of the first and the last, and grows evenly between.
        let per = 1.0 / (r - l);
        let up = { let c = r as i32 as f32; if c < r { c + 1.0 } else { c } };
        let n = (up - k) as usize;
        let rest = r - (up - 1.0);
        let (begin, end) = (0.5 * per * (1.0 - x) * (1.0 - x), 0.5 * per * rest * rest);
        self.add(at, d * begin);
        if n == 2 {
            self.add(at + 1, d * (1.0 - begin - end));
        } else {
            let second = per * (1.5 - x);
            self.add(at + 1, d * (second - begin));
            (2..n - 1).for_each(|i| self.add(at + i, d * per));
            self.add(at + n - 1, d * (1.0 - second - (n - 3) as f32 * per - end));
        }
        self.add(at + n, d * end);
    }
    /// Tells what came together, and starts over.
    fn tell(&mut self, mut each: impl FnMut(i32, usize, f32)) {
        let (mut sum, mut done) = (0, 0);
        // What is left over from rounding is nothing.
        let part = |sum: i32| if sum < 64 { 0.0 } else if sum > 65536 - 64 { 1.0 } else { sum as f32 / 65536.0 };
        for w in 0..self.touched.len() {
            let mut bits = std::mem::take(&mut self.touched[w]);
            while bits != 0 {
                let k = w * 64 + bits.trailing_zeros() as usize;
                bits &= bits - 1;
                // Between two such places nothing changes.
                let v = part(sum);
                if k > done && v > 0.0 {
                    each(self.left + done as i32, k - done, v);
                }
                sum += std::mem::take(&mut self.grow[k]);
                let v = part(sum);
                if v > 0.0 {
                    each(self.left + k as i32, 1, v);
                }
                done = k + 1;
            }
        }
        let v = part(sum);
        if self.wide > done && v > 0.0 {
            each(self.left + done as i32, self.wide - done, v);
        }
    }
}

/// Collects outlines and turns them into how much of each pixel they cover.
#[derive(Default)]
pub struct Filler {
    edges: Vec<Edge>,
    /// Nothing is drawn beyond these four corners.
    pub within: Option<[P; 4]>,
}

impl Filler {
    fn edge(&mut self, a: P, b: P) {
        if a.1 == b.1 || !(a.0 + a.1 + b.0 + b.1).is_finite() {
            return;
        }
        let (p, q, way) = if a.1 < b.1 { (a, b, 1) } else { (b, a, -1) };
        self.edges.push(Edge { top: p.1, bottom: q.1, x: p.0, step: (q.0 - p.0) / (q.1 - p.1), way });
    }
    /// Adds the area inside a closed line.
    fn area(&mut self, p: &[P]) {
        let mut cut;
        let mut p = p;
        if let Some(w) = self.within {
            cut = p.to_vec();
            for i in 0..4 {
                cut = half(&cut, w[i], w[(i + 1) % 4]);
            }
            p = &cut;
        }
        for i in 0..p.len() {
            self.edge(p[i], p[(i + 1) % p.len()]);
        }
    }
    /// The same, going around in one direction whichever way it was given, so that areas add up.
    fn solid(&mut self, p: &mut [P]) {
        let turn: f32 = (0..p.len()).map(|i| { let (a, b) = (p[i], p[(i + 1) % p.len()]); a.0 * b.1 - b.0 * a.1 }).sum();
        if turn < 0.0 {
            p.reverse();
        }
        self.area(p);
    }
    fn dot(&mut self, m: P, r: f32) {
        let n = round_steps(r);
        // Corners slightly outside, so that it covers as much as a real circle.
        let step = std::f32::consts::TAU / n as f32;
        let r = r * (step / step.sin()).sqrt();
        let mut p: Vec<P> = (0..n).map(|i| { let (s, c) = (i as f32 / n as f32 * std::f32::consts::TAU).sin_cos(); (m.0 + c * r, m.1 + s * r) }).collect();
        self.solid(&mut p);
    }

    /// Calls `each` with a row's number, a first pixel, how many from there on are covered alike, and
    /// how much, above 0 and up to 1. `clip` is left, top, right, bottom. Starts over afterwards.
    pub fn rows(&mut self, even: bool, clip: &[i32; 4], mut each: impl FnMut(i32, i32, usize, f32)) {
        let mut edges = std::mem::take(&mut self.edges);
        let (cl, cr) = (clip[0] as f32, clip[2] as f32);
        let (top, bottom, left, right) = edges.iter().fold((f32::MAX, f32::MIN, f32::MAX, f32::MIN), |a, e| {
            let end = e.x + e.step * (e.bottom - e.top);
            (a.0.min(e.top), a.1.max(e.bottom), a.2.min(e.x.min(end)), a.3.max(e.x.max(end)))
        });
        let (from, to) = ((top.floor() as i32).max(clip[1]), (bottom.ceil() as i32).min(clip[3]));
        let (x0, x1) = (left.clamp(cl, cr).floor() as i32, right.clamp(cl, cr).ceil() as i32);
        if from >= to || x0 >= x1 {
            return;
        }
        edges.sort_unstable_by(|a, b| a.top.total_cmp(&b.top));
        let wide = (x1 - x0) as usize;
        let mut row = Row { left: x0, wide, grow: vec![0; wide], touched: vec![0; wide.div_ceil(64)] };
        // Edges that cross the strip that is looked at, from left to right.
        let mut live: Vec<Live> = Vec::new();
        let mut next = 0;
        for y in from..to {
            let end = (y + 1) as f32;
            let mut a = y as f32;
            // The row is cut into strips wherever an edge begins or ends.
            while a < end {
                live.retain(|l| edges[l.edge as usize].bottom > a);
                while next < edges.len() && edges[next].top <= a {
                    if edges[next].bottom > a {
                        live.push(Live { a: 0.0, b: 0.0, edge: next as u32 });
                    }
                    next += 1;
                }
                let mut b = end;
                if let Some(e) = edges.get(next) {
                    b = b.min(e.top);
                }
                b = live.iter().fold(b, |b, l| b.min(edges[l.edge as usize].bottom));
                let d = b - a;
                if d > 1e-6 {
                    let mut crossed = false;
                    for i in 0..live.len() {
                        let e = &edges[live[i].edge as usize];
                        (live[i].a, live[i].b) = (e.x + (a - e.top) * e.step, e.x + (b - e.top) * e.step);
                        // Their order hardly changes, so each finds its place in a step or two.
                        settle(&mut live[..=i], |l| l.a + l.b);
                    }
                    for w in live.windows(2) {
                        crossed |= w[0].a > w[1].a + 0.01 || w[0].b > w[1].b + 0.01;
                    }
                    let lines = if crossed { (d * FINE).ceil() } else { 1.0 };
                    for i in 0..lines as i32 {
                        if crossed {
                            let at = a + d * (i as f32 + 0.5) / lines;
                            for i in 0..live.len() {
                                let e = &edges[live[i].edge as usize];
                                let x = e.x + (at - e.top) * e.step;
                                (live[i].a, live[i].b) = (x, x);
                                settle(&mut live[..=i], |l| l.a);
                            }
                        }
                        let mut n = 0;
                        for l in &live {
                            let was = if even { n & 1 != 0 } else { n != 0 };
                            n += edges[l.edge as usize].way;
                            let is = if even { n & 1 != 0 } else { n != 0 };
                            if was != is {
                                row.right_of(l.a, l.b, if is { d / lines } else { -d / lines });
                            }
                        }
                    }
                }
                a = b;
            }
            row.tell(|x, n, v| each(y, x, n, v));
        }
    }

    /// Adds the inside of a shape.
    pub fn fill(&mut self, s: &Shape, m: &Map) {
        for (p, _) in lines(s, m) {
            self.area(&p);
        }
    }

    /// Adds the line along a shape.
    pub fn stroke(&mut self, s: &Shape, k: &Stroke, m: &Map) {
        let scale = if k.fixed { m.px } else { m.scale() };
        let r = k.width * scale / 2.0;
        if r <= 0.0 {
            return;
        }
        for (mut p, closed) in lines(s, m) {
            p.dedup_by(|a, b| (a.0 - b.0).hypot(a.1 - b.1) < 1e-4);
            if closed && p.len() > 1 && (p[0].0 - p[p.len() - 1].0).hypot(p[0].1 - p[p.len() - 1].1) < 1e-4 {
                p.pop();
            }
            if k.dash.is_empty() {
                self.line(&p, closed && p.len() > 1, r, k);
                continue;
            }
            if closed && p.len() > 1 {
                p.push(p[0]);
            }
            for d in dashes(&p, k, scale) {
                self.line(&d, false, r, k);
            }
        }
    }

    fn line(&mut self, p: &[P], closed: bool, r: f32, k: &Stroke) {
        let n = p.len();
        if n == 1 {
            // No length at all: only its caps show.
            match k.cap {
                1 => self.dot(p[0], r),
                2 => self.solid(&mut [(p[0].0 - r, p[0].1 - r), (p[0].0 + r, p[0].1 - r), (p[0].0 + r, p[0].1 + r), (p[0].0 - r, p[0].1 + r)]),
                _ => {}
            }
            return;
        }
        if n == 2 && !closed && k.cap == 1 {
            // One straight line with round ends: a single outline, whose edges never cross.
            let (a, b) = (p[0], p[1]);
            let from = (b.1 - a.1).atan2(b.0 - a.0) - std::f32::consts::FRAC_PI_2;
            let half = (round_steps(r) / 2).max(4);
            let step = std::f32::consts::PI / half as f32;
            let q = r * (step / step.sin()).sqrt();
            let mut out: Vec<P> = Vec::with_capacity(2 * half + 2);
            for (m, from) in [(b, from), (a, from + std::f32::consts::PI)] {
                out.extend((0..=half).map(|i| { let (s, c) = (from + i as f32 * step).sin_cos(); let r = if i == 0 || i == half { r } else { q }; (m.0 + c * r, m.1 + s * r) }));
            }
            return self.solid(&mut out);
        }
        let count = if closed { n } else { n - 1 };
        let way = |i: usize| {
            let (a, b) = (p[i % n], p[(i + 1) % n]);
            let len = (b.0 - a.0).hypot(b.1 - a.1);
            ((b.0 - a.0) / len, (b.1 - a.1) / len)
        };
        for i in 0..count {
            let (mut a, mut b, d) = (p[i], p[(i + 1) % n], way(i));
            if k.cap == 2 && !closed {
                if i == 0 { a = (a.0 - d.0 * r, a.1 - d.1 * r) }
                if i == count - 1 { b = (b.0 + d.0 * r, b.1 + d.1 * r) }
            }
            let s = (-d.1 * r, d.0 * r);
            self.solid(&mut [(a.0 + s.0, a.1 + s.1), (b.0 + s.0, b.1 + s.1), (b.0 - s.0, b.1 - s.1), (a.0 - s.0, a.1 - s.1)]);
            if i + 1 < count || closed {
                self.corner(b, d, way(i + 1), r, k);
            }
        }
        if k.cap == 1 && !closed {
            self.dot(p[0], r);
            self.dot(p[n - 1], r);
        }
    }

    /// Fills the gap on the outer side where two lines meet.
    fn corner(&mut self, p: P, d: P, e: P, r: f32, k: &Stroke) {
        let (cross, dot) = (d.0 * e.1 - d.1 * e.0, d.0 * e.0 + d.1 * e.1);
        if cross.abs() < 1e-4 && dot > 0.0 {
            return;
        }
        let side = if cross > 0.0 { -r } else { r };
        let a = (p.0 - d.1 * side, p.1 + d.0 * side);
        let b = (p.0 - e.1 * side, p.1 + e.0 * side);
        // Curves come as short lines that turn little by little.
        if dot > 0.97 || k.join == 2 {
            return self.solid(&mut [p, a, b]);
        }
        // Half of the angle between the two lines decides how far the tip reaches.
        let half = ((1.0 - dot) / 2.0).max(0.0).sqrt();
        let long = 1.0 / (1.0 - half * half).max(1e-9).sqrt();
        if k.join == 0 && long <= k.miter {
            let m = ((a.0 + b.0) / 2.0 - p.0, (a.1 + b.1) / 2.0 - p.1);
            let f = r * long / m.0.hypot(m.1).max(1e-6);
            return self.solid(&mut [p, a, (p.0 + m.0 * f, p.1 + m.1 * f), b]);
        }
        if k.join == 1 { self.dot(p, r) } else { self.solid(&mut [p, a, b]) }
    }

    /// Adds a box with round corners, turned like the picture in it.
    #[cfg(test)]
    fn boxed(&mut self, l: f32, t: f32, r: f32, b: f32) {
        self.area(&[(l, t), (r, t), (r, b), (l, b)]);
    }
}

/// How many corners a circle needs to look round.
fn round_steps(r: f32) -> usize {
    (std::f32::consts::PI / (1.0 - 0.05 / r.max(0.1)).clamp(-1.0, 0.999).acos()).ceil().clamp(8.0, 90.0) as usize
}

/// The part of an area on the right of the line from `a` to `b`.
fn half(p: &[P], a: P, b: P) -> Vec<P> {
    let side = |q: P| (b.0 - a.0) * (q.1 - a.1) - (b.1 - a.1) * (q.0 - a.0);
    let mut out = Vec::with_capacity(p.len() + 4);
    for i in 0..p.len() {
        let (q, n) = (p[i], p[(i + 1) % p.len()]);
        let (s, t) = (side(q), side(n));
        if s >= 0.0 {
            out.push(q);
        }
        if (s >= 0.0) != (t >= 0.0) {
            let f = s / (s - t);
            out.push((q.0 + (n.0 - q.0) * f, q.1 + (n.1 - q.1) * f));
        }
    }
    out
}

/// The parts of a path as straight lines in pixels, and whether each is closed.
fn lines(s: &Shape, m: &Map) -> Vec<(Vec<P>, bool)> {
    let mut out: Vec<(Vec<P>, bool)> = Vec::new();
    let mut at = s.at.chunks_exact(2).map(|p| m.at(p[0], p[1]));
    let mut now: Vec<P> = Vec::new();
    for op in s.path {
        match op {
            b'M' => {
                if now.len() > 1 {
                    out.push((std::mem::take(&mut now), false));
                }
                now.clear();
                now.extend(at.next());
            }
            b'L' => now.extend(at.next()),
            b'C' => {
                let (Some(&a), Some(b), Some(c), Some(d)) = (now.last(), at.next(), at.next(), at.next()) else { return out };
                let far = |a: P, b: P, c: P| (a.0 - 2.0 * b.0 + c.0).hypot(a.1 - 2.0 * b.1 + c.1);
                let n = (far(a, b, c).max(far(b, c, d)) * 0.75 / 0.06).sqrt().ceil().clamp(1.0, 200.0) as usize;
                for i in 1..=n {
                    let t = i as f32 / n as f32;
                    let u = 1.0 - t;
                    let (p, q, r, s) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
                    now.push((p * a.0 + q * b.0 + r * c.0 + s * d.0, p * a.1 + q * b.1 + r * c.1 + s * d.1));
                }
            }
            _ => {
                if let Some(&first) = now.first() {
                    out.push((std::mem::take(&mut now), true));
                    // What follows without a new start goes on from here.
                    now.push(first);
                }
            }
        }
    }
    if now.len() > 1 {
        out.push((now, false));
    }
    out
}

/// Cuts a line into its dashes.
fn dashes(p: &[P], k: &Stroke, scale: f32) -> Vec<Vec<P>> {
    let all: f32 = k.dash.iter().sum::<f32>() * scale;
    if all <= 0.0 {
        return vec![p.to_vec()];
    }
    let mut left = (k.dash_at * scale).rem_euclid(all * if k.dash.len() % 2 == 1 { 2.0 } else { 1.0 });
    let mut i = 0;
    while left > 0.0 && left >= k.dash[i % k.dash.len()] * scale {
        left -= k.dash[i % k.dash.len()] * scale;
        i += 1;
    }
    let mut rest = k.dash[i % k.dash.len()] * scale - left;
    let mut out = Vec::new();
    let mut now = if i % 2 == 0 { vec![p[0]] } else { Vec::new() };
    for w in p.windows(2) {
        let (mut a, b) = (w[0], w[1]);
        loop {
            let len = (b.0 - a.0).hypot(b.1 - a.1);
            if len <= rest {
                rest -= len;
                if i % 2 == 0 {
                    now.push(b);
                }
                break;
            }
            let f = if len > 0.0 { rest / len } else { 0.0 };
            a = (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f);
            if i % 2 == 0 {
                now.push(a);
                out.push(std::mem::take(&mut now));
            } else {
                now = vec![a];
            }
            i += 1;
            rest = k.dash[i % k.dash.len()] * scale;
            if out.len() > 20_000 {
                return out;
            }
        }
    }
    if now.len() > 1 {
        out.push(now);
    }
    out.iter_mut().for_each(|d| d.dedup());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sum(f: &mut Filler, even: bool) -> f32 {
        let mut s = 0.0;
        f.rows(even, &[0, 0, 100, 100], |_, _, n, v| s += n as f32 * v);
        s
    }
    const SAME: Map = Map { a: 1.0, b: 0.0, c: 0.0, d: 1.0, e: 0.0, f: 0.0, px: 1.0 };

    #[test]
    fn areas_are_right() {
        let mut f = Filler::default();
        f.boxed(10.25, 10.0, 20.75, 20.0);
        assert!((sum(&mut f, false) - 105.0).abs() < 0.01);
        f.dot((50.0, 50.0), 20.0);
        assert!((sum(&mut f, false) - 1256.6).abs() < 6.0);
        // A hole, when both go around the same way.
        f.boxed(10.0, 10.0, 30.0, 30.0);
        f.boxed(15.0, 15.0, 25.0, 25.0);
        assert!((sum(&mut f, true) - 300.0).abs() < 0.01);
        f.boxed(10.0, 10.0, 30.0, 30.0);
        f.boxed(15.0, 15.0, 25.0, 25.0);
        assert!((sum(&mut f, false) - 400.0).abs() < 0.01);
        // What reaches out of the window counts only inside of it.
        f.boxed(-50.0, -50.0, 10.0, 10.0);
        assert!((sum(&mut f, false) - 100.0).abs() < 0.01);
        f.within = Some([(0.0, 0.0), (40.0, 0.0), (40.0, 40.0), (0.0, 40.0)]);
        f.boxed(30.0, 30.0, 60.0, 60.0);
        assert!((sum(&mut f, false) - 100.0).abs() < 0.01);
    }

    #[test]
    fn strokes_have_their_width_corners_and_caps() {
        let k = Stroke { ink: Ink::None, width: 4.0, cap: 0, join: 0, miter: 4.0, dash: &[], dash_at: 0.0, fixed: false };
        let l = Shape { path: b"MLL", at: &[20.0, 20.0, 60.0, 20.0, 60.0, 60.0], fill: Ink::None, even: false, stroke: None };
        let mut f = Filler::default();
        let mut area = |k: &Stroke, s: &Shape| {
            f.stroke(s, k, &SAME);
            sum(&mut f, false)
        };
        // Two bars of 40 x 4 that share a quarter of the corner, and the tip outside.
        assert!((area(&k, &l) - 320.0).abs() < 0.5, "{}", area(&k, &l));
        assert!((area(&Stroke { join: 2, ..k }, &l) - 318.0).abs() < 0.5);
        let k = Stroke { join: 0, ..k };
        assert!((area(&Stroke { cap: 2, ..k }, &l) - 336.0).abs() < 0.5);
        assert!((area(&Stroke { cap: 1, ..k }, &l) - 332.5).abs() < 0.8);
        let z = Shape { path: b"MLLLZ", at: &[20.0, 20.0, 60.0, 20.0, 60.0, 60.0, 20.0, 60.0], ..l };
        assert!((area(&k, &z) - 640.0).abs() < 0.5);
        // Dashes of 10 with gaps of 10, starting 5 into the first.
        assert!((area(&Stroke { dash: &[10.0], dash_at: 5.0, ..k }, &l) - 160.0).abs() < 4.0);
        // A point shows only with caps.
        let p = Shape { path: b"ML", at: &[20.0, 20.0, 20.0, 20.0], ..l };
        assert_eq!(area(&k, &p), 0.0);
        assert!((area(&Stroke { cap: 1, ..k }, &p) - 12.5).abs() < 0.3);
    }
}
