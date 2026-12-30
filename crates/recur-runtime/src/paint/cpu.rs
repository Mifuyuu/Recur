//! Draws straight into the window's own pixel buffer, so there is no second copy of the picture.
use super::rows::{blend, fill, give_back, mix};
use super::*;

pub struct Canvas<'a> {
    pub pixels: &'a mut [u32],
    pub width: usize,
    pub masks: &'a mut Masks,
    /// What was there before each group that is being drawn.
    pub under: Vec<(Pixels, Vec<u32>)>,
}

/// Signed distance to a rounded box; corners in CSS order.
fn distance(x: f32, y: f32, l: f32, t: f32, r: f32, b: f32, rad: &[f32; 4]) -> f32 {
    let (cx, cy) = ((l + r) / 2.0, (t + b) / 2.0);
    let q = match (x < cx, y < cy) { (true, true) => rad[0], (false, true) => rad[1], (false, false) => rad[2], (true, false) => rad[3] };
    let dx = (x - cx).abs() - (r - l) / 2.0 + q;
    let dy = (y - cy).abs() - (b - t) / 2.0 + q;
    dx.max(dy).min(0.0) + dx.max(0.0).hypot(dy.max(0.0)) - q
}

/// How much of a pixel the rounded clip lets through, and which columns of a row are not affected.
struct Mask4<'a>(&'a Option<(Pixels, [f32; 4])>);
impl Mask4<'_> {
    fn open_columns(&self, y: i32) -> (i32, i32) {
        let Some((b, r)) = self.0 else { return (i32::MIN, i32::MAX) };
        let up = |a: f32| a.ceil() as i32;
        let (mut s, mut e) = (i32::MIN, i32::MAX);
        if y < b[1] + up(r[0]) { s = s.max(b[0] + up(r[0])) }
        if y < b[1] + up(r[1]) { e = e.min(b[2] - up(r[1])) }
        if y >= b[3] - up(r[2]) { e = e.min(b[2] - up(r[2])) }
        if y >= b[3] - up(r[3]) { s = s.max(b[0] + up(r[3])) }
        (s, e)
    }
    fn at(&self, x: i32, y: i32) -> f32 {
        let Some((b, r)) = self.0 else { return 1.0 };
        let [l, t, rr, bb] = b.map(|v| v as f32);
        (0.5 - distance(x as f32 + 0.5, y as f32 + 0.5, l, t, rr, bb, r)).clamp(0.0, 1.0)
    }
}

impl Canvas<'_> {
    pub fn clear(&mut self, c: Color, part: &Pixels) {
        for y in part[1]..part[3] {
            fill(&mut self.pixels[y as usize * self.width..][part[0] as usize..part[2].max(part[0]) as usize], c);
        }
    }

    fn span(&mut self, y: i32, x0: i32, x1: i32, c: Color) {
        let a = c >> 24;
        if x0 >= x1 || a == 0 {
            return;
        }
        mix(&mut self.pixels[y as usize * self.width..][x0 as usize..x1 as usize], c, a);
    }
}

impl Painter for Canvas<'_> {
    fn begin_group(&mut self, area: &Pixels) {
        let mut kept = Vec::with_capacity(((area[2] - area[0]) * (area[3] - area[1])) as usize);
        for y in area[1]..area[3] {
            kept.extend_from_slice(&self.pixels[y as usize * self.width..][area[0] as usize..area[2] as usize]);
        }
        self.under.push((*area, kept));
    }
    fn end_group(&mut self, alpha: f32) {
        // The group was drawn over what was there; now part of that comes back. This gives the same
        // picture as drawing the group by itself first, without a second canvas with alpha.
        let Some((a, kept)) = self.under.pop() else { return };
        let back = 256 - (alpha * 256.0).round() as u32;
        let w = (a[2] - a[0]) as usize;
        for (y, was) in (a[1]..a[3]).zip(kept.chunks_exact(w)) {
            give_back(&mut self.pixels[y as usize * self.width..][a[0] as usize..a[2] as usize], was, back);
        }
    }

    fn shadow(&mut self, s: &Shade, clip: &Clip) {
        let (corners, reach) = self.masks.blurred(s);
        let hollow = s.rect[0] >= s.rect[2] || s.rect[1] >= s.rect[3];
        let [l, t, r, b] = s.rect;
        let area = if s.inset { s.edge.0 } else { [l - reach, t - reach, r + reach, b + reach] };
        let c = both(&area, &clip.rect);
        if empty(&c) {
            return;
        }
        let mask = Mask4(&clip.round);
        let edge = Some(s.edge);
        let edge = Mask4(&edge);
        let e = s.edge.0;
        let (mx, my) = ((l + r) / 2, (t + b) / 2);
        let alpha = s.color >> 24;
        // Columns where the blur no longer changes from pixel to pixel.
        let flat = |i: usize| corners[i].w as i32 - 1;
        for y in c[1]..c[3] {
            let up = y < my;
            let (li, ri) = if up { (0, 1) } else { (3, 2) };
            let row = if up { y - (t - reach) } else { b + reach - 1 - y };
            let (from, to) = (l - reach + flat(li), r + reach - flat(ri));
            let same = corners[li].at(i32::MAX, row);
            let open = mask.open_columns(y);
            let in_edge = edge.open_columns(y);
            let edge_row = y >= e[1] && y < e[3];
            let mut x = c[0];
            while x < c[2] {
                // Long even stretches in one go.
                if x >= from && x < to {
                    let end = to.min(c[2]);
                    let v = if hollow { 255 } else if s.inset { 255 - same } else { same };
                    let inside = edge_row && x >= in_edge.0.max(e[0]) && end <= in_edge.1.min(e[2]);
                    let outside = !edge_row || end <= e[0] || x >= e[2];
                    if x >= open.0 && end <= open.1 && (inside || outside) {
                        if v > 0 && inside == s.inset {
                            let a = (v as u32 * alpha + 127) / 255;
                            self.span(y, x, end, s.color & 0xff_ffff | a << 24);
                        }
                        x = end;
                        continue;
                    }
                }
                let v = if hollow {
                    0
                } else if x < mx {
                    corners[li].at(x - (l - reach), row)
                } else {
                    corners[ri].at(r + reach - 1 - x, row)
                };
                let v = if s.inset { 255 - v } else { v };
                if v > 0 {
                    // Under the box itself there is no shadow, and `inset` stays within it.
                    let cover = if x < e[0] || x >= e[2] || !edge_row { 0.0 } else if x >= in_edge.0 && x < in_edge.1 { 1.0 } else { edge.at(x, y) };
                    let part = if s.inset { cover } else { 1.0 - cover };
                    let seen = if x < open.0 || x >= open.1 { mask.at(x, y) } else { 1.0 };
                    let a = (v as f32 * alpha as f32 / 255.0 * part * seen + 0.5) as u32;
                    if a > 0 {
                        blend(&mut self.pixels[y as usize * self.width + x as usize], s.color, a);
                    }
                }
                x += 1;
            }
        }
    }

    fn quad(&mut self, q: &Quad, clip: &Clip) {
        let c = both(&q.rect, &clip.rect);
        let mask = Mask4(&clip.round);
        if empty(&c) {
            return;
        }
        let [l, t, r, b] = q.rect.map(|v| v as f32);
        let round = q.radius.iter().any(|r| *r > 0.0);
        let ir = inner_radius(&q.radius, &q.border);
        let bw = q.border;
        // Inside this box every pixel is plain fill.
        let m = |a: f32, b: f32, c: f32| a.max(b).max(c).ceil() as i32;
        let inner = [
            q.rect[0] + m(bw[3], q.radius[0], q.radius[3]), q.rect[1] + m(bw[0], q.radius[0], q.radius[1]),
            q.rect[2] - m(bw[1], q.radius[1], q.radius[2]), q.rect[3] - m(bw[2], q.radius[2], q.radius[3]),
        ];
        let plain_sides = bw == [0.0; 4];
        let plain_style = q.border_style.iter().all(|s| matches!(s, BorderStyle::None | BorderStyle::Solid));
        for y in c[1]..c[3] {
            let mid = y >= inner[1] && y < inner[3];
            // Without borders only the corner rows need care.
            let (s, e) = if mid && plain_sides { (c[0], c[2]) } else if mid || plain_sides { (inner[0].clamp(c[0], c[2]), inner[2].clamp(c[0], c[2])) } else { (c[2], c[2]) };
            let open = mask.open_columns(y);
            let (s, e) = (s.max(open.0.clamp(c[0], c[2])), e.min(open.1));
            let e = e.max(s);
            self.span(y, s, e, q.fill);
            for x in (c[0]..s).chain(e..c[2]) {
                let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                let outer = if round { (0.5 - distance(fx, fy, l, t, r, b, &q.radius)).clamp(0.0, 1.0) } else { 1.0 };
                let seen = if x < open.0 || x >= open.1 { mask.at(x, y) } else { 1.0 };
                if outer * seen <= 0.0 {
                    continue;
                }
                let dst = &mut self.pixels[y as usize * self.width + x as usize];
                let cov = |c: Color, k: f32| ((c >> 24) as f32 * k * seen + 0.5) as u32;
                if plain_sides {
                    blend(dst, q.fill, cov(q.fill, outer));
                    continue;
                }
                let inside = (0.5 - distance(fx, fy, l + bw[3], t + bw[0], r - bw[1], b - bw[2], &ir)).clamp(0.0, 1.0);
                let side = nearest_side([fy - t, r - fx, b - fy, fx - l], &bw);
                let mut bc = q.border_color[side];
                if !plain_style && inside < outer {
                    let thick = bw[side].max(1.0);
                    let along = if side == 0 || side == 2 { fx - l } else { fy - t };
                    let across = match side { 0 => fy - t, 1 => r - fx, 2 => b - fy, _ => fx - l };
                    let pattern = match q.border_style[side] {
                        BorderStyle::Solid => 1.0,
                        BorderStyle::None => 0.0,
                        BorderStyle::Dashed => {
                            let step = (thick * 3.0).max(3.0);
                            let period = step + (thick * 2.0).max(2.0);
                            if along.rem_euclid(period) < step { 1.0 } else { 0.0 }
                        }
                        BorderStyle::Dotted => {
                            let period = (thick * 2.0).max(2.0);
                            let u = along.rem_euclid(period) - thick * 0.5;
                            let v = across - thick * 0.5;
                            if thick <= 1.5 {
                                if along.rem_euclid(period) < thick { 1.0 } else { 0.0 }
                            } else {
                                (thick * 0.5 + 0.5 - u.hypot(v)).clamp(0.0, 1.0)
                            }
                        }
                    };
                    if pattern <= 0.0 {
                        bc = 0;
                    } else if pattern < 1.0 {
                        let a = ((bc >> 24) as f32 * pattern + 0.5) as u32;
                        bc = (bc & 0xff_ffff) | (a << 24);
                    }
                }
                if bc >> 24 == 255 && q.fill >> 24 == 255 {
                    blend(dst, bc, cov(bc, outer));
                    blend(dst, q.fill, cov(q.fill, inside.min(outer)));
                } else {
                    blend(dst, q.fill, cov(q.fill, if bc >> 24 == 255 { inside.min(outer) } else { outer }));
                    blend(dst, bc, cov(bc, (outer - inside).max(0.0)));
                }
            }
        }
    }

    fn blend(&mut self, b: &Blend, clip: &Clip) {
        let c = both(&b.rect, &clip.rect);
        if empty(&c) {
            return;
        }
        let mask = Mask4(&clip.round);
        let shape = Some((b.rect, b.radius));
        let shape = Mask4(&shape);
        for y in c[1]..c[3] {
            let (open, own) = (mask.open_columns(y), shape.open_columns(y));
            // Between these two every pixel is covered.
            let s = open.0.max(own.0).clamp(c[0], c[2]);
            let e = open.1.min(own.1).clamp(s, c[2]);
            let row = &mut self.pixels[y as usize * self.width..][..c[2] as usize];
            let even = b.row(y);
            for x in (c[0]..s).chain(e..c[2]) {
                let seen = mask.at(x, y) * shape.at(x, y);
                if seen > 0.0 {
                    lay_over(&mut row[x as usize], even.unwrap_or_else(|| b.at(x, y)), (seen * 256.0) as u32);
                }
            }
            let row = &mut row[s as usize..e as usize];
            match even {
                Some(p) if b.opaque => fill(row, p),
                Some(p) => row.iter_mut().for_each(|d| lay_over(d, p, 256)),
                None if b.opaque => b.along(y, s, row, |d, c| *d = c & 0xff_ffff),
                None => b.along(y, s, row, |d, c| lay_over(d, c, 256)),
            }
        }
    }

    fn shape(&mut self, f: &mut Filler, even: bool, color: Color, clip: &Clip) {
        let mask = Mask4(&clip.round);
        let alpha = (color >> 24) as f32;
        let (pixels, width) = (&mut *self.pixels, self.width);
        f.rows(even, &clip.rect, |y, x, n, v| {
            let row = &mut pixels[y as usize * width..][x as usize..x as usize + n];
            let open = mask.open_columns(y);
            if x >= open.0 && x + n as i32 <= open.1 {
                let a = (v * alpha + 0.5) as u32;
                return if n == 1 { blend(&mut row[0], color, a) } else { mix(row, color, a) };
            }
            for (d, x) in row.iter_mut().zip(x..) {
                let seen = if x < open.0 || x >= open.1 { mask.at(x, y) } else { 1.0 };
                blend(d, color, (v * alpha * seen + 0.5) as u32);
            }
        });
    }

    fn glyph(&mut self, key: GlyphKey, x: i32, y: i32, color: Color, clip: &Clip, fonts: &Fonts) {
        if fonts.is_color(key.face) {
            if let Some(m) = self.masks.colored(key, color, fonts) {
                let (gx, gy) = (x + m.left, y + m.top);
                let c = both(&[gx, gy, gx + m.w as i32, gy + m.h as i32], &clip.rect);
                let mask = Mask4(&clip.round);
                for y in c[1]..c[3] {
                    for x in c[0]..c[2] {
                        let p = m.px[(y - gy) as usize * m.w as usize + (x - gx) as usize];
                        let seen = if clip.round.is_some() { mask.at(x, y) } else { 1.0 };
                        lay_over(&mut self.pixels[y as usize * self.width + x as usize], p, (seen * (color >> 24) as f32 / 255.0 * 256.0) as u32);
                    }
                }
                return;
            }
        }
        let Some(m) = self.masks.get(key, fonts) else { return };
        let (gx, gy) = (x + m.left, y + m.top);
        let c = both(&[gx, gy, gx + m.w as i32, gy + m.h as i32], &clip.rect);
        let mask = Mask4(&clip.round);
        if empty(&c) {
            return;
        }
        let alpha = color >> 24;
        for y in c[1]..c[3] {
            let src = &m.data[(y - gy) as usize * m.w as usize..][(c[0] - gx) as usize..(c[2] - gx) as usize];
            let dst = &mut self.pixels[y as usize * self.width..][c[0] as usize..c[2] as usize];
            let open = mask.open_columns(y);
            let cut = open.0 > c[0] || open.1 < c[2];
            for (x, (d, &s)) in dst.iter_mut().zip(src).enumerate() {
                if s > 0 {
                    let a = (s as u32 * alpha + 127) / 255;
                    let a = if cut { (a as f32 * mask.at(c[0] + x as i32, y) + 0.5) as u32 } else { a };
                    blend(d, color, a);
                }
            }
        }
    }

    fn image(&mut self, m: &Pixmap, to: &Pixels, clip: &Clip) {
        let c = both(to, &clip.rect);
        if empty(&c) {
            return;
        }
        let mask = Mask4(&clip.round);
        let (tw, th) = ((to[2] - to[0]) as u32, (to[3] - to[1]) as u32);
        let same = (tw, th) == (m.w, m.h);
        // Where each pixel comes from, in 1/65536 of a source pixel, measured between centres.
        let step = |from: u32, to: u32| ((from as u64) << 16) / to as u64;
        let (sx, sy) = (step(m.w, tw), step(m.h, th));
        let at = |i: i32, step: u64, len: u32| {
            let v = (i as u64 * step + step / 2).saturating_sub(0x8000).min(((len - 1) as u64) << 16);
            ((v >> 16) as usize, (v >> 8 & 255) as u32)
        };
        let mw = m.w as usize;
        for y in c[1]..c[3] {
            let open = mask.open_columns(y);
            let row = &mut self.pixels[y as usize * self.width..][c[0] as usize..c[2] as usize];
            if same && m.opaque && open.0 <= c[0] && open.1 >= c[2] {
                let from = (y - to[1]) as usize * mw + (c[0] - to[0]) as usize;
                row.iter_mut().zip(&m.px[from..]).for_each(|(d, s)| *d = s & 0x00ff_ffff);
                continue;
            }
            let (y0, fy) = if same { ((y - to[1]) as usize, 0) } else { at(y - to[1], sy, m.h) };
            let y1 = (y0 + 1).min(m.h as usize - 1);
            for (i, d) in row.iter_mut().enumerate() {
                let x = c[0] + i as i32;
                let p = if same {
                    m.px[y0 * mw + (x - to[0]) as usize]
                } else {
                    let (x0, fx) = at(x - to[0], sx, m.w);
                    let x1 = (x0 + 1).min(mw - 1);
                    between([m.px[y0 * mw + x0], m.px[y0 * mw + x1], m.px[y1 * mw + x0], m.px[y1 * mw + x1]], fx, fy)
                };
                let seen = if x < open.0 || x >= open.1 { (mask.at(x, y) * 256.0) as u32 } else { 256 };
                lay_over(d, p, seen);
            }
        }
    }
}

/// Puts a pixel over another. Its colours are already multiplied by alpha, so only what is behind gets
/// weakened. `seen` says how much of it counts, up to 256.
#[inline]
fn lay_over(d: &mut u32, p: u32, seen: u32) {
    let p = if seen == 256 { p } else { ((p & 0x00ff_00ff) * seen >> 8 & 0x00ff_00ff) | (p >> 8 & 0x00ff_00ff) * seen & 0xff00_ff00 };
    let inv = 255 - (p >> 24);
    let mix = |s: u32| ((p >> s & 255) + ((*d >> s & 255) * inv + 127) / 255).min(255) << s;
    *d = mix(16) | mix(8) | mix(0);
}

/// Mixes four pixels by how close each is; `fx` and `fy` run from 0 to 256.
fn between(p: [u32; 4], fx: u32, fy: u32) -> u32 {
    let w = [(256 - fx) * (256 - fy), fx * (256 - fy), (256 - fx) * fy, fx * fy];
    let ch = |s: u32| (((0..4).map(|i| (p[i] >> s & 255) * w[i]).sum::<u32>() + 0x8000) >> 16) << s;
    ch(24) | ch(16) | ch(8) | ch(0)
}

/// The side a border pixel belongs to: corners are cut diagonally between the two sides.
fn nearest_side(d: [f32; 4], w: &[f32; 4]) -> usize {
    let mut best = (f32::INFINITY, 0);
    for i in 0..4 {
        if w[i] > 0.0 && d[i] / w[i] < best.0 {
            best = (d[i] / w[i], i);
        }
    }
    best.1
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draw(q: Quad) -> Vec<u32> {
        draw_in(q, None)
    }

    fn draw_in(q: Quad, clip: Option<(Pixels, [f32; 4])>) -> Vec<u32> {
        let mut px = vec![0xffffff; 20 * 20];
        let mut masks = Masks::default();
        Canvas { pixels: &mut px, width: 20, masks: &mut masks, under: Vec::new() }.quad(&q, &Clip { rect: [0, 0, 20, 20], round: clip });
        px
    }

    #[test]
    fn square_box_with_different_borders() {
        let px = draw(Quad { rect: [2, 2, 18, 18], radius: [0.0; 4], border: [2.0, 0.0, 0.0, 3.0], border_style: SOLID_BORDERS, fill: 0xff00ff00, border_color: [0xffff0000, 0, 0, 0xff0000ff] });
        assert_eq!(px[1 * 20 + 10], 0xffffff);
        assert_eq!(px[2 * 20 + 10], 0xff0000);
        assert_eq!(px[3 * 20 + 10], 0xff0000);
        assert_eq!(px[4 * 20 + 10], 0x00ff00);
        assert_eq!(px[10 * 20 + 2], 0x0000ff);
        assert_eq!(px[10 * 20 + 5], 0x00ff00);
        assert_eq!(px[17 * 20 + 17], 0x00ff00);
    }

    #[test]
    fn dashed_and_dotted_borders_have_gaps() {
        let dashed = draw(Quad { rect: [0, 0, 20, 20], radius: [0.0; 4], border: [2.0; 4], border_style: [BorderStyle::Dashed; 4], fill: 0xffffffff, border_color: [0xffff0000; 4] });
        let top: Vec<u32> = (0..20).map(|x| dashed[x]).collect();
        assert!(top.contains(&0xff0000) && top.contains(&0xffffff));
        let dotted = draw(Quad { rect: [0, 0, 20, 20], radius: [0.0; 4], border: [2.0; 4], border_style: [BorderStyle::Dotted; 4], fill: 0xffffffff, border_color: [0xff0000ff; 4] });
        let top_d: Vec<u32> = (0..20).map(|x| dotted[x]).collect();
        assert!(top_d.iter().any(|&p| p != 0xffffff) && top_d.contains(&0xffffff));
    }

    #[test]
    fn round_corners_are_smooth_and_symmetric() {
        let px = draw(Quad { rect: [0, 0, 20, 20], radius: [8.0; 4], border: [0.0; 4], border_style: SOLID_BORDERS, fill: 0xff000000, border_color: [0; 4] });
        assert_eq!(px[0], 0xffffff);
        assert_eq!(px[10 * 20 + 10], 0);
        let edge = px[2 * 20 + 2];
        assert!(px.iter().any(|&p| p != 0 && p != 0xffffff));
        assert_eq!(edge, px[2 * 20 + 17]);
        assert_eq!(edge, px[17 * 20 + 2]);
        assert_eq!(edge, px[17 * 20 + 17]);
    }

    #[test]
    fn a_rounded_clip_cuts_like_a_rounded_box() {
        let plain = Quad { rect: [0, 0, 20, 20], radius: [0.0; 4], border: [0.0; 4], border_style: SOLID_BORDERS, fill: 0xff000000, border_color: [0; 4] };
        let round = Quad { radius: [8.0, 3.0, 0.0, 5.0], ..plain };
        let plain = Quad { rect: [0, 0, 20, 20], radius: [0.0; 4], border: [0.0; 4], border_style: SOLID_BORDERS, fill: 0xff000000, border_color: [0; 4] };
        assert_eq!(draw_in(plain, Some(([0, 0, 20, 20], [8.0, 3.0, 0.0, 5.0]))), draw(round));
    }

    #[test]
    fn half_transparent_fill_mixes_evenly() {
        let px = draw(Quad { rect: [0, 0, 20, 20], radius: [0.0; 4], border: [0.0; 4], border_style: SOLID_BORDERS, fill: 0x80000000, border_color: [0; 4] });
        assert_eq!(px[0], 0x7f7f7f);
    }
}
