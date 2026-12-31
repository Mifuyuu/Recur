//! The outline of a shape, as it is written in the `d` of a `<path>`. The compiler reads those that are
//! known beforehand, and the program those that change while it runs.

pub type P = (f32, f32);
#[derive(Clone, Copy, Debug)]
pub enum Op { Move(P), Line(P), Curve([P; 3]), Close }

/// Goes through a text that is made of numbers.
pub struct Scan<'a> {
    pub s: &'a [u8],
    pub i: usize,
}
impl Scan<'_> {
    fn space(&mut self) {
        while self.s.get(self.i).is_some_and(|c| c.is_ascii_whitespace() || *c == b',') {
            self.i += 1;
        }
    }
    pub fn done(&mut self) -> bool {
        self.space();
        self.i >= self.s.len()
    }
    /// `-1.5.5` is two numbers.
    pub fn number(&mut self) -> Option<f32> {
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

/// Reads the `d` of a `<path>`.
pub fn path(d: &str) -> Result<Vec<Op>, String> {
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
}
