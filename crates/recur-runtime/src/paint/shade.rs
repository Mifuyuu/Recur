//! Colours that run into each other (`linear-gradient` and `radial-gradient`).
use super::Pixels;
use crate::style::{BorderPaint, Color, Gradient, Len, Reach, Run};

/// What a worked out gradient depends on.
#[derive(PartialEq)]
pub struct Made(pub *const Gradient, pub Pixels, pub [f32; 4], pub Pixels, pub f32, pub Color);
/// Gradients of the last frame, for as long as something moves: most of them come again just the same.
#[derive(Default)]
pub struct Kept(Vec<(Made, std::rc::Rc<Blend>, bool)>);
impl Kept {
    const MOST: usize = 16;
    pub fn get(&mut self, m: Made, keep: bool, make: impl FnOnce() -> Blend) -> std::rc::Rc<Blend> {
        if let Some(k) = self.0.iter_mut().find(|k| k.0 == m) {
            k.2 = true;
            return k.1.clone();
        }
        let b = std::rc::Rc::new(make());
        if keep && self.0.len() < Self::MOST {
            self.0.push((m, b.clone(), true));
        }
        b
    }
    /// After every frame: what it did not use goes.
    pub fn sweep(&mut self) {
        self.0.retain_mut(|k| std::mem::take(&mut k.2));
        if self.0.is_empty() {
            self.0 = Vec::new();
        }
    }
}

/// A gradient worked out for one box, in device pixels.
pub struct Blend {
    pub rect: Pixels,
    pub radius: [f32; 4],
    pub way: Way,
    /// Colours along the way, 0xAARRGGBB multiplied by alpha.
    pub table: Vec<u32>,
    /// What comes before the first colour, and after the last.
    ends: [u32; 2],
    /// Below a border that lets light through the colours start over, as in browsers.
    pub tile: Option<Pixels>,
    pub repeat: bool,
    pub opaque: bool,
}
/// Turns the place of a pixel into a place along the colours, 0 to 1.
#[derive(Clone, Copy)]
pub enum Way {
    /// x * a + y * b + c
    Line(f32, f32, f32),
    /// Middle, 1 / radius both ways, then times `a` plus `b`.
    Round { mid: (f32, f32), per: (f32, f32), a: f32, b: f32 },
    /// Middle, starting angle in radians (0 is up, clockwise), then times `a` plus `b`.
    Conic { mid: (f32, f32), from: f32, a: f32, b: f32 },
}

/// How finely the colours are worked out, at least and at most.
const STEPS: [usize; 2] = [1024, 8192];

/// A colour as four numbers, multiplied by alpha.
fn parts(c: Color) -> [f32; 4] {
    let a = (c >> 24) as f32;
    [a, (c >> 16 & 255) as f32 * a / 255.0, (c >> 8 & 255) as f32 * a / 255.0, (c & 255) as f32 * a / 255.0]
}
/// The same in Oklab, where the middle between two colours looks like the middle.
// shortcut: colours outside sRGB are cut to it before they are mixed, keep them as floats if a gradient must be exactly that of a browser
fn to_oklab([a, r, g, b]: [f32; 4]) -> [f32; 4] {
    let line = |v: f32| { let v = v / a.max(1e-6); if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } };
    let (r, g, b) = (line(r), line(g), line(b));
    let l = (0.41222147 * r + 0.53633254 * g + 0.05144599 * b).cbrt();
    let m = (0.2119035 * r + 0.68069955 * g + 0.10739696 * b).cbrt();
    let s = (0.08830246 * r + 0.28171884 * g + 0.6299787 * b).cbrt();
    [a, a * (0.21045426 * l + 0.7936178 * m - 0.004072047 * s), a * (1.9779985 * l - 2.4285922 * m + 0.45059371 * s), a * (0.025904037 * l + 0.78277177 * m - 0.80867577 * s)]
}
fn from_oklab([a, l, x, y]: [f32; 4]) -> [f32; 4] {
    let (l, x, y) = (l / a.max(1e-6), x / a.max(1e-6), y / a.max(1e-6));
    let (l, m, s) = ((l + 0.39633778 * x + 0.21580376 * y).powi(3), (l - 0.105561346 * x - 0.06385417 * y).powi(3), (l - 0.08948418 * x - 1.2914855 * y).powi(3));
    let back = |v: f32| a * if v <= 0.0031308 { 12.92 * v.max(0.0) } else { 1.055 * v.min(1.0).powf(1.0 / 2.4) - 0.055 };
    [a, back(4.0767417 * l - 3.3077116 * m + 0.23096993 * s), back(-1.268438 * l + 2.6097574 * m - 0.3413194 * s), back(-0.0041960863 * l - 0.7034186 * m + 1.7076147 * s)]
}

impl Blend {
    /// `area` is the box inside the border, which the colours are measured in; `k` is device pixels in
    /// one CSS pixel.
    pub fn new(g: &Gradient, rect: Pixels, radius: [f32; 4], area: Pixels, k: f32, ink: Color) -> Blend {
        let (w, h) = ((area[2] - area[0]) as f32, (area[3] - area[1]) as f32);
        let len = |l: Len, of: f32| match l { Len::Px(v) => v * k, Len::Pct(p) => p * of, _ => 0.0 };
        // How long the way of the colours is, and how to measure along it.
        let (long, way) = match g.shape {
            Run::Angle(_) | Run::Corner(..) => {
                let (dx, dy) = match g.shape {
                    Run::Angle(a) => {
                        let (s, c) = a.to_radians().sin_cos();
                        // Straight lines stay straight, whatever the computer makes of pi.
                        let fix = |v: f32| if v.abs() < 1e-5 { 0.0 } else { v };
                        (fix(s), -fix(c))
                    }
                    // Square to the line between the two other corners.
                    Run::Corner(right, down) => {
                        let n = w.hypot(h).max(1e-6);
                        (if right { h / n } else { -h / n }, if down { w / n } else { -w / n })
                    }
                    Run::Radial(..) | Run::Conic(..) => unreachable!(),
                };
                let long = ((w * dx).abs() + (h * dy).abs()).max(1e-6);
                let (cx, cy) = (area[0] as f32 + w / 2.0, area[1] as f32 + h / 2.0);
                (long, Way::Line(dx / long, dy / long, 0.5 - (cx * dx + cy * dy) / long))
            }
            Run::Radial(circle, reach, at) => {
                let (x, y) = (len(at[0], w), len(at[1], h));
                let (near, far) = ((x.abs().min((w - x).abs()), y.abs().min((h - y).abs())), (x.abs().max((w - x).abs()), y.abs().max((h - y).abs())));
                let corner = |d: (f32, f32)| if circle { (d.0.hypot(d.1), d.0.hypot(d.1)) } else { (d.0 * std::f32::consts::SQRT_2, d.1 * std::f32::consts::SQRT_2) };
                let (rx, ry) = match reach {
                    Reach::ClosestSide if circle => (near.0.min(near.1), near.0.min(near.1)),
                    Reach::FarthestSide if circle => (far.0.max(far.1), far.0.max(far.1)),
                    Reach::ClosestSide => near,
                    Reach::FarthestSide => far,
                    Reach::ClosestCorner => corner(near),
                    Reach::FarthestCorner => corner(far),
                    Reach::Size(a, b) => (len(a, w), len(b, h)),
                };
                let (rx, ry) = (rx.max(1e-4), ry.max(1e-4));
                (rx, Way::Round { mid: (area[0] as f32 + x, area[1] as f32 + y), per: (1.0 / rx, 1.0 / ry), a: 1.0, b: 0.0 })
            }
            Run::Conic(from, at) => {
                let (x, y) = (len(at[0], w), len(at[1], h));
                let long = (w.max(h) * std::f32::consts::PI).max(1.0);
                (long, Way::Conic { mid: (area[0] as f32 + x, area[1] as f32 + y), from: from.to_radians(), a: 1.0, b: 0.0 })
            }
        };
        // Places of all colours: the first and last are the ends unless they say something else, none
        // comes before the one written earlier, and the rest spread evenly.
        let n = g.stops.len();
        let mut at: Vec<Option<f32>> = g.stops.iter().map(|s| s.1.map(|l| len(l, long) / long)).collect();
        at[0].get_or_insert(0.0);
        at[n - 1].get_or_insert(1.0);
        let mut most = f32::MIN;
        for a in at.iter_mut().flatten() {
            most = most.max(*a);
            *a = most;
        }
        let mut i = 0;
        while i < n {
            if at[i].is_none() {
                let end = (i..n).find(|&j| at[j].is_some()).unwrap();
                let (a, b) = (at[i - 1].unwrap(), at[end].unwrap());
                for j in i..end {
                    at[j] = Some(a + (b - a) * (j + 1 - i) as f32 / (end + 1 - i) as f32);
                }
            }
            i += 1;
        }
        let parts = |c| if g.oklab { to_oklab(parts(c)) } else { parts(c) };
        let stops: Vec<(f32, [f32; 4])> = at.iter().zip(g.stops).map(|(a, s)| (a.unwrap(), parts(match s.0 { BorderPaint::Rgba(c) => c, BorderPaint::Current => ink }))).collect();
        let (first, span) = (stops[0].0, (stops[n - 1].0 - stops[0].0).max(1e-5));
        let steps = ((span * long * 2.0) as usize).clamp(STEPS[0], STEPS[1]).next_power_of_two();
        let pack = |c: [f32; 4]| if g.oklab { from_oklab(c) } else { c }.into_iter().fold(0, |all, c| all << 8 | (c + 0.5) as u32);
        let mut i = 0;
        let table: Vec<u32> = (0..steps).map(|s| {
            let t = first + span * (s as f32 + 0.5) / steps as f32;
            while i + 1 < n && stops[i + 1].0 <= t {
                i += 1;
            }
            let (a, b) = (stops[i], stops[(i + 1).min(n - 1)]);
            let f = if b.0 > a.0 { ((t - a.0) / (b.0 - a.0)).clamp(0.0, 1.0) } else { 0.0 };
            pack(std::array::from_fn(|i| a.1[i] + (b.1[i] - a.1[i]) * f))
        }).collect();
        let way = match way {
            Way::Line(a, b, c) => Way::Line(a / span, b / span, (c - first) / span),
            Way::Round { mid, per, .. } => Way::Round { mid, per, a: 1.0 / span, b: -first / span },
            Way::Conic { mid, from, .. } => Way::Conic { mid, from, a: 1.0 / span, b: -first / span },
        };
        let ends = [pack(stops[0].1), pack(stops[n - 1].1)];
        let opaque = table.iter().chain(&ends).all(|c| c >> 24 == 255);
        Blend { rect, radius, way, table, ends, tile: None, repeat: g.repeat, opaque }
    }

    #[inline(always)]
    fn pick(&self, t: f32) -> u32 {
        let t = if self.repeat { t - t.floor() } else if t < 0.0 { return self.ends[0] } else if t >= 1.0 { return self.ends[1] } else { t };
        self.table[((t * self.table.len() as f32) as usize).min(self.table.len() - 1)]
    }
    /// The colour at a place in the table, which counts in 1 / 2^32.
    #[inline(always)]
    fn spot(&self, at: i64) -> u32 {
        let (i, n) = (at >> 32, self.table.len() as i64);
        if self.repeat { self.table[(i & (n - 1)) as usize] } else if i < 0 { self.ends[0] } else if i >= n { self.ends[1] } else { self.table[i as usize] }
    }
    /// For straight ones: the place of the pixel at x = 0 in a row, and how far each pixel goes on. In
    /// whole numbers, so that a pixel gets the same colour wherever drawing starts.
    fn steps(&self, y: i32) -> Option<(i64, i64)> {
        let Way::Line(a, b, c) = self.way else { return None };
        let n = self.table.len() as f64 * 4294967296.0;
        let most = (1u64 << 46) as f64;
        let step = (a as f64 * n).clamp(-most, most);
        Some((((a as f64 * 0.5 + (y as f64 + 0.5) * b as f64 + c as f64) * n) as i64, step as i64))
    }
    /// The colour of a whole row, if it has only one.
    pub fn row(&self, y: i32) -> Option<u32> {
        match self.way {
            Way::Line(a, ..) if a == 0.0 => Some(self.at(0, y)),
            _ => None,
        }
    }
    fn start_over(&self, way: usize, v: i32) -> i32 {
        self.tile.map_or(v, |t| t[way] + (v - t[way]).rem_euclid(t[way + 2] - t[way]))
    }
    pub fn at(&self, x: i32, y: i32) -> u32 {
        let (x, y) = if self.tile.is_some() { (self.start_over(0, x), self.start_over(1, y)) } else { (x, y) };
        match self.way {
            Way::Line(..) => {
                let (from, step) = self.steps(y).unwrap_or_default();
                self.spot(from.wrapping_add(step.wrapping_mul(x as i64)))
            }
            Way::Round { mid, per, a, b } => {
                let (dx, dy) = ((x as f32 + 0.5 - mid.0) * per.0, (y as f32 + 0.5 - mid.1) * per.1);
                self.pick((dx * dx + dy * dy).sqrt() * a + b)
            }
            Way::Conic { mid, from, a, b } => {
                let (dx, dy) = (x as f32 + 0.5 - mid.0, y as f32 + 0.5 - mid.1);
                let turn = ((dx.atan2(-dy) - from) * (0.5 * std::f32::consts::FRAC_1_PI)).rem_euclid(1.0);
                self.pick(turn * a + b)
            }
        }
    }
    /// Calls `each` with every pixel of a part of a row and its colour. The same as `at`, only faster.
    #[inline(always)]
    pub fn along(&self, y: i32, x: i32, row: &mut [u32], each: impl Fn(&mut u32, u32)) {
        if self.tile.is_some() {
            return row.iter_mut().zip(x..).for_each(|(d, x)| each(d, self.at(x, y)));
        }
        match (self.steps(y), self.way) {
            (Some((from, step)), _) => {
                let mut at = from.wrapping_add(step.wrapping_mul(x as i64));
                let end = at.wrapping_add(step.wrapping_mul(row.len() as i64 - 1));
                let inside = |at: i64| at >= 0 && at >> 32 < self.table.len() as i64;
                let mut row = row;
                if inside(at) && inside(end) {
                    // So is everything between the two, and nothing more has to be asked.
                    let mut four = row.chunks_exact_mut(4);
                    for p in &mut four {
                        // SAFETY: `at` goes from one end to the other in even steps.
                        let mut next = |d: &mut u32| {
                            each(d, unsafe { *self.table.get_unchecked((at >> 32) as usize) });
                            at = at.wrapping_add(step);
                        };
                        let [a, b, c, d] = p else { break };
                        next(a);
                        next(b);
                        next(c);
                        next(d);
                    }
                    row = four.into_remainder();
                }
                for d in row {
                    each(d, self.spot(at));
                    at = at.wrapping_add(step);
                }
            }
            (_, Way::Round { mid, per, a, b }) => {
                let dy = (y as f32 + 0.5 - mid.1) * per.1;
                for (d, x) in row.iter_mut().zip(x..) {
                    let dx = (x as f32 + 0.5 - mid.0) * per.0;
                    each(d, self.pick((dx * dx + dy * dy).sqrt() * a + b));
                }
            }
            (_, Way::Conic { mid, from, a, b }) => {
                let dy = y as f32 + 0.5 - mid.1;
                for (d, x) in row.iter_mut().zip(x..) {
                    let dx = x as f32 + 0.5 - mid.0;
                    let turn = ((dx.atan2(-dy) - from) * (0.5 * std::f32::consts::FRAC_1_PI)).rem_euclid(1.0);
                    each(d, self.pick(turn * a + b));
                }
            }
            _ => {}
        }
    }
}
