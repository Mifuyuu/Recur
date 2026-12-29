//! Draws letters that bring their own colours: emoji made of coloured shapes (`COLR`, as in Segoe UI
//! Emoji) or of small pictures (`CBDT` and `sbix`, as in Noto Color Emoji).
use rustybuzz::ttf_parser::{colr, Face, GlyphId, OutlineBuilder, RasterImageFormat, RgbaColor, Transform};

/// A drawn letter. Pixels are 0xAARRGGBB, already multiplied by alpha.
pub struct Colored {
    pub left: i32,
    pub top: i32,
    pub w: u32,
    pub h: u32,
    pub px: Box<[u32]>,
}

type Pixel = [f32; 4];

struct Canvas<'a> {
    face: &'a Face<'static>,
    w: usize,
    h: usize,
    /// From font units to pixels.
    base: Transform,
    moves: Vec<Transform>,
    shape: Vec<f32>,
    clips: Vec<Vec<f32>>,
    layers: Vec<(Vec<Pixel>, colr::CompositeMode)>,
}

struct Pen<'a> {
    r: ab_glyph_rasterizer::Rasterizer,
    t: &'a Transform,
    max: (f32, f32),
    last: (f32, f32),
    start: (f32, f32),
}
impl Pen<'_> {
    fn at(&self, x: f32, y: f32) -> (f32, f32) {
        let t = self.t;
        (t.a * x + t.c * y + t.e, t.b * x + t.d * y + t.f)
    }
    fn line(&mut self, to: (f32, f32)) {
        // What lies outside is pushed to the edge, where it still counts as covered.
        let p = |p: (f32, f32)| ab_glyph_rasterizer::point(p.0.clamp(0.0, self.max.0), p.1.clamp(0.0, self.max.1));
        self.r.draw_line(p(self.last), p(to));
        self.last = to;
    }
    fn curve(&mut self, f: impl Fn(f32) -> (f32, f32)) {
        for i in 1..=8 {
            self.line(f(i as f32 / 8.0));
        }
    }
}
impl OutlineBuilder for Pen<'_> {
    fn move_to(&mut self, x: f32, y: f32) {
        self.last = self.at(x, y);
        self.start = self.last;
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.line(self.at(x, y));
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (a, b, c) = (self.last, self.at(x1, y1), self.at(x, y));
        self.curve(|t| {
            let (p, q, r) = ((1.0 - t) * (1.0 - t), 2.0 * t * (1.0 - t), t * t);
            (p * a.0 + q * b.0 + r * c.0, p * a.1 + q * b.1 + r * c.1)
        });
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (a, b, c, d) = (self.last, self.at(x1, y1), self.at(x2, y2), self.at(x, y));
        self.curve(|t| {
            let u = 1.0 - t;
            let (p, q, r, s) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
            (p * a.0 + q * b.0 + r * c.0 + s * d.0, p * a.1 + q * b.1 + r * c.1 + s * d.1)
        });
    }
    fn close(&mut self) {
        self.line(self.start);
    }
}

fn plain(c: RgbaColor) -> Pixel {
    let a = c.alpha as f32 / 255.0;
    [c.red as f32 / 255.0 * a, c.green as f32 / 255.0 * a, c.blue as f32 / 255.0 * a, a]
}
fn mix(a: Pixel, b: Pixel, t: f32) -> Pixel {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

struct Stops(Vec<(f32, Pixel)>, colr::GradientExtend);
impl Stops {
    fn new(it: impl Iterator<Item = colr::ColorStop>, extend: colr::GradientExtend) -> Stops {
        let mut v: Vec<(f32, Pixel)> = it.map(|s| (s.stop_offset, plain(s.color))).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        Stops(v, extend)
    }
    fn at(&self, t: f32) -> Pixel {
        let (Some(first), Some(last)) = (self.0.first(), self.0.last()) else { return [0.0; 4] };
        let len = last.0 - first.0;
        let t = if len <= 0.0 { t } else {
            let u = (t - first.0) / len;
            let u = match self.1 {
                colr::GradientExtend::Pad => u,
                colr::GradientExtend::Repeat => u.rem_euclid(1.0),
                colr::GradientExtend::Reflect => 1.0 - (u.rem_euclid(2.0) - 1.0).abs(),
            };
            first.0 + u * len
        };
        match self.0.iter().position(|s| s.0 >= t) {
            None => last.1,
            Some(0) => first.1,
            Some(i) => {
                let (a, b) = (self.0[i - 1], self.0[i]);
                mix(a.1, b.1, if b.0 > a.0 { (t - a.0) / (b.0 - a.0) } else { 1.0 })
            }
        }
    }
}

impl Canvas<'_> {
    fn now(&self) -> Transform {
        *self.moves.last().unwrap_or(&self.base)
    }
    fn fill(&mut self, color: impl Fn(f32, f32) -> Pixel) {
        let t = self.now();
        let det = t.a * t.d - t.b * t.c;
        if det == 0.0 {
            return;
        }
        let clip = self.clips.last();
        let (px, _) = self.layers.last_mut().unwrap();
        for y in 0..self.h {
            for x in 0..self.w {
                let k = clip.map_or(1.0, |c| c[y * self.w + x]);
                if k <= 0.0 {
                    continue;
                }
                let (dx, dy) = (x as f32 + 0.5 - t.e, y as f32 + 0.5 - t.f);
                let c = color((t.d * dx - t.c * dy) / det, (t.a * dy - t.b * dx) / det);
                let d = &mut px[y * self.w + x];
                let a = 1.0 - c[3] * k;
                *d = std::array::from_fn(|i| c[i] * k + d[i] * a);
            }
        }
    }
    fn add_clip(&mut self, mut m: Vec<f32>) {
        if let Some(c) = self.clips.last() {
            m.iter_mut().zip(c).for_each(|(m, c)| *m *= c);
        }
        self.clips.push(m);
    }
}

impl<'a> colr::Painter<'a> for Canvas<'_> {
    fn outline_glyph(&mut self, id: GlyphId) {
        let t = self.now();
        let mut pen = Pen { r: ab_glyph_rasterizer::Rasterizer::new(self.w, self.h), t: &t, max: (self.w as f32, self.h as f32), last: (0.0, 0.0), start: (0.0, 0.0) };
        self.shape.fill(0.0);
        if self.face.outline_glyph(id, &mut pen).is_some() {
            let shape = &mut self.shape;
            pen.r.for_each_pixel(|i, a| if let Some(s) = shape.get_mut(i) { *s = a.clamp(0.0, 1.0) });
        }
    }
    fn paint(&mut self, p: colr::Paint<'a>) {
        match p {
            colr::Paint::Solid(c) => {
                let c = plain(c);
                self.fill(|_, _| c);
            }
            colr::Paint::LinearGradient(g) => {
                let s = Stops::new(g.stops(0, &[]), g.extend);
                // The colours run along the part of p0-p1 that is square to p0-p2.
                let (ax, ay, bx, by) = (g.x1 - g.x0, g.y1 - g.y0, g.x2 - g.x0, g.y2 - g.y0);
                let n = bx * bx + by * by;
                let k = if n > 0.0 { (ax * bx + ay * by) / n } else { 0.0 };
                let (dx, dy) = (ax - k * bx, ay - k * by);
                let len = dx * dx + dy * dy;
                if len > 0.0 {
                    self.fill(|x, y| s.at(((x - g.x0) * dx + (y - g.y0) * dy) / len));
                }
            }
            colr::Paint::RadialGradient(g) => {
                let s = Stops::new(g.stops(0, &[]), g.extend);
                let (cx, cy, r) = (g.x1 - g.x0, g.y1 - g.y0, g.r1 - g.r0);
                let a = cx * cx + cy * cy - r * r;
                self.fill(|x, y| {
                    let (px, py) = (x - g.x0, y - g.y0);
                    let b = px * cx + py * cy + g.r0 * r;
                    let c = px * px + py * py - g.r0 * g.r0;
                    let ok = |t: f32| (g.r0 + t * r >= 0.0).then_some(t);
                    let t = if a.abs() < 1e-6 { if b == 0.0 { None } else { ok(c / (2.0 * b)) } } else {
                        let d = b * b - a * c;
                        if d < 0.0 { None } else {
                            let (p, q) = ((b + d.sqrt()) / a, (b - d.sqrt()) / a);
                            ok(p.max(q)).or(ok(p.min(q)))
                        }
                    };
                    t.map_or([0.0; 4], |t| s.at(t))
                });
            }
            colr::Paint::SweepGradient(g) => {
                let s = Stops::new(g.stops(0, &[]), g.extend);
                // Angles come in half turns.
                let (from, to) = (g.start_angle, g.end_angle);
                self.fill(|x, y| {
                    let turn = (y - g.center_y).atan2(x - g.center_x).rem_euclid(std::f32::consts::TAU) / std::f32::consts::PI;
                    s.at(if to != from { (turn - from) / (to - from) } else { 0.0 })
                });
            }
        }
    }
    fn push_clip(&mut self) {
        self.add_clip(self.shape.clone());
    }
    fn push_clip_box(&mut self, _: colr::ClipBox) {
        // Only says that nothing is drawn beyond it.
        let all = vec![1.0; self.w * self.h];
        self.add_clip(all);
    }
    fn pop_clip(&mut self) {
        self.clips.pop();
    }
    fn push_layer(&mut self, mode: colr::CompositeMode) {
        self.layers.push((vec![[0.0; 4]; self.w * self.h], mode));
    }
    fn pop_layer(&mut self) {
        if self.layers.len() < 2 {
            return;
        }
        let (top, mode) = self.layers.pop().unwrap();
        let under = &mut self.layers.last_mut().unwrap().0;
        for (d, s) in under.iter_mut().zip(top) {
            use colr::CompositeMode::*;
            let (sa, da) = (s[3], d[3]);
            let porter = |fs: f32, fd: f32| -> Pixel { std::array::from_fn(|i| s[i] * fs + d[i] * fd) };
            let blend = |f: fn(f32, f32) -> f32| -> Pixel {
                let p = |v: f32, a: f32| if a > 0.0 { (v / a).min(1.0) } else { 0.0 };
                let mut o: Pixel = std::array::from_fn(|i| s[i] * (1.0 - da) + d[i] * (1.0 - sa) + f(p(s[i], sa), p(d[i], da)) * sa * da);
                o[3] = sa + da - sa * da;
                o
            };
            *d = match mode {
                Clear => [0.0; 4],
                Source => s,
                Destination => *d,
                DestinationOver => porter(1.0 - da, 1.0),
                SourceIn => porter(da, 0.0),
                DestinationIn => porter(0.0, sa),
                SourceOut => porter(1.0 - da, 0.0),
                DestinationOut => porter(0.0, 1.0 - sa),
                SourceAtop => porter(da, 1.0 - sa),
                DestinationAtop => porter(1.0 - da, sa),
                Xor => porter(1.0 - da, 1.0 - sa),
                Plus => std::array::from_fn(|i| (s[i] + d[i]).min(1.0)),
                Screen => blend(|s, d| s + d - s * d),
                Multiply => blend(|s, d| s * d),
                Darken => blend(f32::min),
                Lighten => blend(f32::max),
                Overlay => blend(|s, d| if d <= 0.5 { 2.0 * s * d } else { 1.0 - 2.0 * (1.0 - s) * (1.0 - d) }),
                HardLight => blend(|s, d| if s <= 0.5 { 2.0 * s * d } else { 1.0 - 2.0 * (1.0 - s) * (1.0 - d) }),
                Difference => blend(|s, d| (s - d).abs()),
                Exclusion => blend(|s, d| s + d - 2.0 * s * d),
                _ => porter(1.0, 1.0 - sa),
            };
        }
    }
    fn push_transform(&mut self, t: Transform) {
        // `t` applies first.
        self.moves.push(Transform::combine(self.now(), t));
    }
    fn pop_transform(&mut self) {
        self.moves.pop();
    }
}

/// Whether a font draws in colour at all.
pub fn has_color(f: &Face) -> bool {
    let t = f.tables();
    t.colr.is_some() || t.cbdt.is_some() || t.sbix.is_some()
}

/// A letter at `px` pixels per em, or None if this letter has no colours.
pub fn draw(face: &Face<'static>, id: u16, px: f32, ink: u32) -> Option<Colored> {
    let id = GlyphId(id);
    if let Some(i) = face.glyph_raster_image(id, px.ceil() as u16) {
        if i.format == RasterImageFormat::PNG {
            return picture(i.data, px / i.pixels_per_em as f32, i.x as f32, i.y as f32);
        }
    }
    if !face.is_color_glyph(id) || px > 512.0 {
        return None;
    }
    let k = px / face.units_per_em() as f32;
    let wide = face.glyph_hor_advance(id).unwrap_or(face.units_per_em()) as f32 * k;
    let m = px * 0.15;
    let (left, top) = ((-m).floor(), (-px * 1.15).floor());
    let (w, h) = ((wide + 2.0 * m).ceil() as usize, (px * 1.5).ceil() as usize);
    let mut c = Canvas {
        face, w, h, base: Transform { a: k, b: 0.0, c: 0.0, d: -k, e: -left, f: -top }, moves: Vec::new(), shape: vec![0.0; w * h], clips: Vec::new(),
        layers: vec![(vec![[0.0; 4]; w * h], colr::CompositeMode::SourceOver)],
    };
    let ink = RgbaColor::new((ink >> 16) as u8, (ink >> 8) as u8, ink as u8, 255);
    face.paint_color_glyph(id, 0, ink, &mut c)?;
    let pack = |p: &Pixel| {
        let v = |x: f32| (x.clamp(0.0, 1.0) * 255.0 + 0.5) as u32;
        v(p[3]) << 24 | v(p[0]) << 16 | v(p[1]) << 8 | v(p[2])
    };
    let all: Vec<u32> = c.layers[0].0.iter().map(pack).collect();
    // Only keep the part with something in it.
    let used = |x: usize, y: usize| all[y * w + x] != 0;
    let (y0, y1) = ((0..h).find(|&y| (0..w).any(|x| used(x, y)))?, (0..h).rfind(|&y| (0..w).any(|x| used(x, y)))? + 1);
    let (x0, x1) = ((0..w).find(|&x| (y0..y1).any(|y| used(x, y)))?, (0..w).rfind(|&x| (y0..y1).any(|y| used(x, y)))? + 1);
    let cut = (y0..y1).flat_map(|y| all[y * w + x0..y * w + x1].iter().copied()).collect();
    Some(Colored { left: left as i32 + x0 as i32, top: top as i32 + y0 as i32, w: (x1 - x0) as u32, h: (y1 - y0) as u32, px: cut })
}

/// A small picture, made smaller by averaging. `x` and `y` are its lower left corner.
fn picture(data: &[u8], k: f32, x: f32, y: f32) -> Option<Colored> {
    let mut d = png::Decoder::new(std::io::Cursor::new(data));
    d.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
    let mut r = d.read_info().ok()?;
    let mut buf = vec![0; r.output_buffer_size().filter(|n| *n < 16 << 20)?];
    let info = r.next_frame(&mut buf).ok()?;
    let (sw, sh, n) = (info.width as usize, info.height as usize, info.color_type.samples());
    let (w, h) = ((sw as f32 * k).round().max(1.0) as usize, (sh as f32 * k).round().max(1.0) as usize);
    if n != 4 && n != 2 || w > 1024 || h > 1024 {
        return None;
    }
    let mut out = Vec::with_capacity(w * h);
    for j in 0..h {
        let (y0, y1) = (j * sh / h, ((j + 1) * sh).div_ceil(h));
        for i in 0..w {
            let (x0, x1) = (i * sw / w, ((i + 1) * sw).div_ceil(w));
            let mut sum = [0u32; 4];
            for y in y0..y1 {
                for p in buf[(y * sw + x0) * n..(y * sw + x1) * n].chunks_exact(n) {
                    let a = p[n - 1] as u32;
                    let c = if n == 4 { [p[0], p[1], p[2]] } else { [p[0]; 3] };
                    (0..3).for_each(|i| sum[i] += c[i] as u32 * a);
                    sum[3] += a;
                }
            }
            let count = ((y1 - y0) * (x1 - x0)) as u32;
            let v = |i: usize| (sum[i] / 255 + count / 2) / count;
            out.push((sum[3] + count / 2) / count << 24 | v(0) << 16 | v(1) << 8 | v(2));
        }
    }
    Some(Colored { left: (x * k).round() as i32, top: -((y * k).round() as i32) - h as i32, w: w as u32, h: h as u32, px: out.into() })
}
