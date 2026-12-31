//! Turns the node tree into rectangles and glyphs. Two back ends draw them: `cpu` and `gpu`.
use crate::dom::{Rect, Ui, NONE, ROOT};
use crate::images::Pixmap;
use crate::inline::RUN;
use crate::layers::Item;
use crate::select::At;
use crate::style::{BorderPaint, BorderStyle, Color, Fit, Marker, Outer, Tag, TextAlign, TextStyle, WhiteSpace, CHECKED, DISABLED, LINE_THROUGH, UNDERLINE};
use crate::color::Colored;
use crate::text::{rasterize, Fonts, Mask, LEAN};
use crate::vector::{Drawing, Filler, Ink, Map, Shape, Stroke, Traced};
use shade::Blend;
use std::collections::HashMap;
use std::rc::Rc;

pub mod cpu;
mod rows;
pub mod shade;
#[cfg(all(feature = "painter-gpu", feature = "window"))]
pub mod gpu;

/// Pixel rectangle: left, top, right, bottom.
pub type Pixels = [i32; 4];

/// Where drawing is allowed. `round` is the innermost box with `overflow` and rounded corners.
#[derive(Clone, Copy)]
pub struct Clip {
    pub rect: Pixels,
    pub round: Option<(Pixels, [f32; 4])>,
}

static TICK: Drawing = Drawing { view: [0.0, 0.0, 16.0, 16.0], size: [16.0, 16.0], shapes: &[Shape {
    path: b"MLL", at: &[4.3, 8.4, 6.9, 10.9, 11.8, 5.4], fill: Ink::None, even: false,
    stroke: Some(&Stroke { ink: Ink::Current(1.0), width: 1.9, cap: 1, join: 1, miter: 4.0, dash: &[], dash_at: 0.0, fixed: false }),
}], stretch: false };
pub const SOLID_BORDERS: [BorderStyle; 4] = [BorderStyle::Solid; 4];

/// A box in device pixels. Sides and corners are ordered as in CSS.
pub struct Quad {
    pub rect: Pixels,
    pub radius: [f32; 4],
    pub border: [f32; 4],
    pub border_style: [BorderStyle; 4],
    pub fill: Color,
    pub border_color: [Color; 4],
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct GlyphKey {
    pub face: u8,
    pub sub: u8,
    pub id: u16,
    /// Font size in 1/16 pixel.
    pub size: u16,
}

/// One shadow in device pixels.
pub struct Shade {
    /// The box that throws the shadow, already moved and grown. For `inset`: the hole in it.
    pub rect: Pixels,
    pub radius: [f32; 4],
    /// Standard deviation of the blur: half of what CSS calls blur.
    pub sigma: f32,
    pub color: Color,
    pub inset: bool,
    /// Outside: nothing is drawn under this box. `inset`: nothing is drawn outside of it.
    pub edge: (Pixels, [f32; 4]),
}

pub trait Painter {
    fn shadow(&mut self, s: &Shade, clip: &Clip);
    /// What follows is drawn as a whole and then only partly covers what was there before.
    fn begin_group(&mut self, area: &Pixels);
    fn end_group(&mut self, alpha: f32);
    fn quad(&mut self, q: &Quad, clip: &Clip);
    /// Colours that run into each other, over a box with round corners.
    fn blend(&mut self, b: &Blend, clip: &Clip);
    /// Fills what was put into `f`.
    fn shape(&mut self, f: &mut Filler, even: bool, color: Color, clip: &Clip);
    /// Draws a glyph with its origin at a whole pixel; the fraction is in the key.
    fn glyph(&mut self, key: GlyphKey, x: i32, y: i32, color: Color, clip: &Clip, fonts: &Fonts);
    /// Draws a picture stretched over `to`.
    fn image(&mut self, map: &Pixmap, to: &Pixels, clip: &Clip);
}

/// Walks the page without drawing, to learn which pictures are on screen.
struct Nothing;
impl Painter for Nothing {
    fn shadow(&mut self, _: &Shade, _: &Clip) {}
    fn begin_group(&mut self, _: &Pixels) {}
    fn end_group(&mut self, _: f32) {}
    fn quad(&mut self, _: &Quad, _: &Clip) {}
    fn blend(&mut self, _: &Blend, _: &Clip) {}
    fn shape(&mut self, _: &mut Filler, _: bool, _: Color, _: &Clip) {}
    fn glyph(&mut self, _: GlyphKey, _: i32, _: i32, _: Color, _: &Clip, _: &Fonts) {}
    fn image(&mut self, _: &Pixmap, _: &Pixels, _: &Clip) {}
}

/// Glyph pictures that were drawn recently. Bounded: it starts over when full.
#[derive(Default)]
pub struct Masks {
    map: HashMap<GlyphKey, Option<Mask>>,
    colored: HashMap<GlyphKey, Option<Colored>>,
    /// Corners of blurred boxes.
    corners: HashMap<CornerKey, Rc<Corner>>,
    bytes: usize,
}

/// Width and height of the box as far as they matter, radius and blur in 1/8 pixel.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct CornerKey(u16, u16, u16, u16);

/// The top left corner of a blurred box, how dark each pixel is. The last row and column go on for the
/// rest of the box.
pub struct Corner {
    pub w: usize,
    pub h: usize,
    pub data: Vec<u8>,
}

/// Part of a normal distribution below `x`.
fn below(x: f32) -> f32 {
    let z = x.abs() * std::f32::consts::FRAC_1_SQRT_2;
    let t = 1.0 + z * (0.278393 + z * (0.230389 + z * (0.000972 + z * 0.078108)));
    let e = 0.5 / (t * t * t * t);
    if x < 0.0 { e } else { 1.0 - e }
}

impl Corner {
    /// `edge`: how far the blur reaches out of the box.
    fn new(w: f32, h: f32, r: f32, sigma: f32, edge: usize) -> Corner {
        let far = |len: f32| edge + ((len / 2.0).ceil() as usize).min((r + 3.0 * sigma).ceil() as usize + 1).max(1);
        let (cw, ch) = (far(w), far(h));
        let mut data = vec![0; cw * ch];
        // How far the round corner takes the side in at this height.
        let cut = |y: f32| {
            let d = if y < r { r - y } else if y > h - r { y - (h - r) } else { 0.0 };
            if d > 0.0 { r - (r * r - d * d).max(0.0).sqrt() } else { 0.0 }
        };
        const SLICES: usize = 16;
        for j in 0..ch {
            let y = j as f32 + 0.5 - edge as f32;
            // The box is cut into slices, each a line that is blurred sideways, and weighed by how
            // much of it reaches this height.
            let (from, to) = ((y - 3.0 * sigma).max(0.0), (y + 3.0 * sigma).min(h));
            let step = (to - from) / SLICES as f32;
            let slices: Vec<(f32, f32)> = if r <= 0.0 {
                vec![(below((h - y) / sigma) - below(-y / sigma), 0.0)]
            } else {
                (0..SLICES).filter(|_| step > 0.0).map(|i| {
                    let a = from + step * i as f32;
                    (below((a + step - y) / sigma) - below((a - y) / sigma), cut(a + step / 2.0))
                }).collect()
            };
            for i in 0..cw {
                let x = i as f32 + 0.5 - edge as f32;
                let v: f32 = slices.iter().map(|(k, d)| k * (below((w - d - x) / sigma) - below((d - x) / sigma))).sum();
                data[j * cw + i] = (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            }
        }
        Corner { w: cw, h: ch, data }
    }
    fn at(&self, x: i32, y: i32) -> u8 {
        if x < 0 || y < 0 { 0 } else { self.data[(y as usize).min(self.h - 1) * self.w + (x as usize).min(self.w - 1)] }
    }
}
impl Masks {
    const LIMIT: usize = 512 * 1024;
    fn make_room(&mut self) {
        if self.bytes > Self::LIMIT {
            self.map.clear();
            self.colored.clear();
            self.corners.clear();
            self.bytes = 0;
        }
    }
    /// The four corners of a blurred box, in CSS order, and how far they reach out of it.
    fn blurred(&mut self, s: &Shade) -> ([Rc<Corner>; 4], i32) {
        self.make_room();
        // In steps, so that a shadow on its way does not leave a corner behind for every frame.
        let step = |v: f32| (v * 8.0).round() / 8.0;
        let sigma = step(s.sigma).max(0.05);
        let edge = (3.0 * sigma).ceil();
        let (w, h) = ((s.rect[2] - s.rect[0]).max(0) as f32, (s.rect[3] - s.rect[1]).max(0) as f32);
        let corners = std::array::from_fn(|i| {
            let r = step(s.radius[i]);
            // Beyond this the other side of the box makes no difference.
            let most = (2.0 * (r + 6.0 * sigma)).ceil() + 2.0;
            let (w, h) = (w.min(most), h.min(most));
            let key = CornerKey(w as u16, h as u16, (r * 8.0) as u16, (sigma * 8.0) as u16);
            let bytes = &mut self.bytes;
            self.corners.entry(key).or_insert_with(|| {
                let c = Corner::new(w, h, r, sigma, edge as usize);
                *bytes += c.data.len() + 64;
                Rc::new(c)
            }).clone()
        });
        (corners, edge as i32)
    }
    /// A letter with colours of its own, if it has any.
    fn colored(&mut self, key: GlyphKey, ink: Color, fonts: &Fonts) -> Option<&Colored> {
        self.make_room();
        let bytes = &mut self.bytes;
        self.colored.entry(GlyphKey { sub: 0, ..key }).or_insert_with(|| {
            let c = crate::color::draw(fonts.face(key.face), key.id, key.size as f32 / 16.0, ink);
            *bytes += c.as_ref().map_or(0, |c| c.px.len() * 4) + 64;
            c
        }).as_ref()
    }
    pub fn get(&mut self, key: GlyphKey, fonts: &Fonts) -> Option<&Mask> {
        self.make_room();
        let bytes = &mut self.bytes;
        self.map
            .entry(key)
            .or_insert_with(|| {
                let m = rasterize(fonts.face(key.face), key.id, key.size as f32 / 16.0, key.sub);
                *bytes += m.as_ref().map_or(0, |m| m.data.len()) + 64;
                m
            })
            .as_ref()
    }
}

fn both(a: &Pixels, b: &Pixels) -> Pixels {
    [a[0].max(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].min(b[3])]
}
fn empty(c: &Pixels) -> bool {
    c[0] >= c[2] || c[1] >= c[3]
}

/// Colour behind everything: `<body>`'s background covers the whole window, as on the web.
pub fn canvas_color(ui: &Ui) -> Color {
    over(ui.style_of(ROOT).background, crate::style::PAPER[ui.is_dark() as usize])
}
fn over(c: Color, paper: Color) -> Color {
    let a = c >> 24;
    let ch = |s: u32| (((c >> s) & 255) * a + (paper >> s & 255) * (255 - a) + 127) / 255 << s;
    0xff00_0000 | ch(16) | ch(8) | ch(0)
}

/// A box that hides all that is drawn before it in one part of the window, after the boxes it is in,
/// outermost first. Whatever lies below it does not have to be drawn at all.
pub type Cover = Vec<u32>;

pub fn cover(ui: &Ui, scale: f32, part: &Pixels) -> Cover {
    fn go(ui: &Ui, id: u32, x: f32, y: f32, k: f32, part: &Pixels, path: &mut Vec<u32>) -> bool {
        let (n, st) = (ui.node(id), ui.style_of(id));
        path.push(id);
        let px = |v: f32| (v * k).round() as i32;
        let (x, y) = (x + n.rect.x, y + n.rect.y);
        let holds = |r: &Pixels| r[0] <= part[0] && r[1] <= part[1] && r[2] >= part[2] && r[3] >= part[3];
        let rect = [px(x), px(y), px(x + n.rect.w), px(y + n.rect.h)];
        let round = st.radius.iter().any(|r| *r > 0.0);
        // Boxes that cut off what is in them only show it inside of their border.
        let open = id == ROOT || !(st.clip[0] || st.clip[1]) || !round && st.border_width == [0.0; 4];
        let s = ui.scroll_of(id);
        for &c in ui.flow(id).iter().rev().filter(|c| open && **c & RUN == 0) {
            let r = ui.node(c).rect;
            let to = (x - s[0] + r.x, y - s[1] + r.y);
            if ui.node(c).tag != Tag::Text && !ui.is_layer(c) && ui.style_of(c).layout.display != taffy::Display::None
                && holds(&[px(to.0), px(to.1), px(to.0 + r.w), px(to.1 + r.h)]) && go(ui, c, x - s[0], y - s[1], k, part, path) {
                return true;
            }
        }
        let solid = |c: BorderPaint| match c { BorderPaint::Rgba(c) => c, BorderPaint::Current => st.text.color } >> 24 == 255;
        let shades = st.gradients.iter().any(|g| g.stops.iter().all(|s| solid(s.0)));
        // The plain colour of the page is what the window is cleared with.
        if st.visible && if id == ROOT { shades } else { !round && holds(&rect) && (shades || st.background >> 24 == 255) } {
            return true;
        }
        path.pop();
        false
    }
    let mut path = Vec::new();
    go(ui, ROOT, 0.0, 0.0, scale, part, &mut path);
    path
}

/// Draws the page. Returns whether something on it, like a large picture, will only be ready later.
pub fn paint(ui: &mut Ui, scale: f32, size: (u32, u32), cover: Cover, p: &mut dyn Painter) -> bool {
    let all = Clip { rect: [0, 0, size.0 as i32, size.1 as i32], round: None };
    ui.sort_layers();
    let mut later = false;
    if !ui.images.is_empty() {
        ui.images.begin();
        Walk { ui, k: scale, base: scale, limit: all.rect, ctx: ROOT, p: &mut Nothing, looking: true, picked: None, cover: Vec::new() }.node(ROOT, 0.0, 0.0, &all);
        later = ui.images.settle();
    }
    let picked = ui.picked_ends();
    let mut w = Walk { ui, k: scale, base: scale, limit: all.rect, ctx: ROOT, p, looking: false, picked, cover };
    w.node(ROOT, 0.0, 0.0, &all);
    w.menu(&all);
    #[cfg(feature = "live")]
    w.notice(&all);
    ui.shades.sweep();
    later
}

/// Draws only what lies in one part of the window. Everything else is still there from the last frame.
pub fn paint_part(ui: &mut Ui, scale: f32, part: Pixels, cover: Cover, p: &mut dyn Painter) {
    let clip = Clip { rect: part, round: None };
    if empty(&part) {
        return;
    }
    ui.sort_layers();
    let picked = ui.picked_ends();
    let mut w = Walk { ui, k: scale, base: scale, limit: part, ctx: ROOT, p, looking: false, picked, cover };
    w.node(ROOT, 0.0, 0.0, &clip);
    w.menu(&clip);
    #[cfg(feature = "live")]
    w.notice(&clip);
    ui.shades.sweep();
}

/// Scroll thumb of a box along one axis, in CSS pixels relative to the box: (x, y, w, h).
pub fn thumb(ui: &Ui, id: u32, axis: usize) -> Option<[f32; 4]> {
    let max = ui.scroll_range(id)[axis];
    if max <= 0.5 {
        return None;
    }
    let n = ui.node(id);
    let (w, h) = if id == ROOT { ui.viewport } else { (n.rect.w, n.rect.h) };
    let pos = ui.scroll_of(id)[axis];
    let b = if id == ROOT { [0.0; 4] } else { ui.style_of(id).border_width };
    let (track, across) = if axis == 1 { (h - b[0] - b[2] - 4.0, w - b[1]) } else { (w - b[1] - b[3] - 4.0, h - b[2]) };
    if track < 24.0 {
        return None;
    }
    let len = (track * track / (track + max)).max(24.0);
    let at = 2.0 + pos / max * (track - len);
    Some(if axis == 1 { [across - 9.0, b[0] + at, 7.0, len] } else { [b[3] + at, across - 9.0, len, 7.0] })
}

/// Corners that would overlap shrink together.
fn fit_corners(rect: &Pixels, r: [f32; 4]) -> [f32; 4] {
    let (w, h) = ((rect[2] - rect[0]) as f32, (rect[3] - rect[1]) as f32);
    let f = [w / (r[0] + r[1]), w / (r[3] + r[2]), h / (r[0] + r[3]), h / (r[1] + r[2])].into_iter().fold(1.0f32, |a, b| if b < a { b } else { a });
    r.map(|r| r * f)
}

/// Corners of the area inside a border.
fn inner_radius(r: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [(r[0] - b[0].max(b[3])).max(0.0), (r[1] - b[0].max(b[1])).max(0.0), (r[2] - b[2].max(b[1])).max(0.0), (r[3] - b[2].max(b[3])).max(0.0)]
}

struct Walk<'a> {
    ui: &'a mut Ui,
    /// Device pixels in one CSS pixel, here and in the window.
    k: f32,
    base: f32,
    /// Nothing outside of this is drawn.
    limit: Pixels,
    /// The stacking context being drawn.
    ctx: u32,
    p: &'a mut dyn Painter,
    /// Only looking for pictures.
    looking: bool,
    /// Both ends of the selected text.
    picked: Option<(At, At)>,
    /// Until the last of these is reached, nothing is drawn. Empty from then on.
    cover: Cover,
}

impl Walk<'_> {
    fn px(&self, v: f32) -> i32 {
        (v * self.k).round() as i32
    }

    fn node(&mut self, id: u32, px: f32, py: f32, clip: &Clip) {
        if !self.cover.is_empty() {
            if self.cover.last() == Some(&id) {
                self.cover = Vec::new();
            } else if !self.cover.contains(&id) {
                return;
            }
        }
        let below = !self.cover.is_empty();
        let n = self.ui.node(id);
        let (x, y) = (px + n.rect.x, py + n.rect.y);
        let (w, h) = (n.rect.w, n.rect.h);
        if id != ROOT {
            // Skip what is off screen, including anything that sticks out of the box.
            let turned = if n.tag == Tag::Svg { self.ui.turned_out(id) } else { 0.0 };
            let (o, m) = (n.overflow, 1.0 + self.ui.layers.reach + turned);
            let reach = [self.px(x - m), self.px(y - m), self.px(x + w + o[0] + m), self.px(y + h + o[1] + m)];
            if n.tag != Tag::Text && empty(&both(&reach, &clip.rect)) {
                if self.ctx == id {
                    self.stack(id, false);
                    self.stack(id, true);
                }
                return;
            }
        }
        if n.tag == Tag::Text {
            return self.text(id, x, y, w, h, clip);
        }
        let st = self.ui.style_of(id);
        if st.layout.display == taffy::Display::None {
            return;
        }
        let visible = st.visible;
        let k = self.k;
        let rect = [self.px(x), self.px(y), self.px(x + w), self.px(y + h)];
        let border = st.border_width.map(|b| if b > 0.0 { (b * k).round().max(1.0) } else { 0.0 });
        if visible {
            let fill = if id == ROOT { 0 } else { st.background };
            let visible_border = (0..4).any(|i| border[i] > 0.0 && st.border_color[i] >> 24 > 0);
            let shaded = !st.shadows.is_empty() && !self.looking && !below && id != ROOT;
            if shaded {
                self.shadows(id, &rect, &border, false, clip);
            }
            let st = self.ui.style_of(id);
            if below {
                // Something in it will hide this.
            } else if !st.gradients.is_empty() && !self.looking {
                self.gradients(id, &rect, border, clip);
            } else if (fill >> 24 > 0 || visible_border) && !empty(&both(&rect, &clip.rect)) {
                let q = Quad { rect, radius: fit_corners(&rect, st.radius.map(|r| r * k)), border, border_style: st.border_style, fill, border_color: st.border_color };
                self.p.quad(&q, clip);
            }
            if shaded {
                self.shadows(id, &rect, &border, true, clip);
            }
            let tag = self.ui.node(id).tag;
            if matches!(tag, Tag::Img | Tag::Svg) {
                self.picture(id, x, y, &rect, &border, clip);
            } else if tag.is_edit() {
                self.field(id, x, y, clip);
            } else if tag == Tag::Checkbox && self.ui.node(id).state & CHECKED != 0 {
                self.tick(id, x, y, w, h, clip);
            } else if tag == Tag::Radio && self.ui.node(id).state & CHECKED != 0 {
                self.radio_dot(id, x, y, w, h, &rect, &border, clip);
            } else if tag == Tag::Range {
                self.slider(id, x, y, w, h, clip);
            } else if tag == Tag::Li {
                self.list_marker(id, x, y, clip);
            }
        }
        let st = self.ui.style_of(id);
        let mut inner = *clip;
        if id != ROOT && (st.clip[0] || st.clip[1]) {
            let b = border.map(|b| b as i32);
            let r = [rect[0] + b[3], rect[1] + b[0], rect[2] - b[1], rect[3] - b[2]];
            inner.rect = both(&clip.rect, &r);
            if st.radius.iter().any(|r| *r > 0.0) {
                inner.round = Some((r, inner_radius(&fit_corners(&rect, st.radius.map(|r| r * k)), &border)));
            }
        }
        let own = self.ctx == id;
        if own && !below {
            self.stack(id, false);
        }
        if !empty(&inner.rect) {
            let s = self.ui.scroll_of(id);
            for i in 0..self.ui.flow(id).len() {
                let c = self.ui.flow(id)[i];
                if c & RUN != 0 {
                    if self.cover.is_empty() {
                        self.run(c, x - s[0], y - s[1], &inner);
                    }
                } else if !self.ui.is_layer(c) {
                    self.node(c, x - s[0], y - s[1], &inner);
                }
            }
        }
        if own {
            self.stack(id, true);
        }
        if visible {
            if !self.ui.layers.holds_bars(self.ctx, id) {
                self.bars(id, x, y, clip);
            }
            self.outline(id, &rect, clip);
        }
    }

    /// A background of colours that run into each other: the plain colour below, then the last one
    /// written, up to the first, then the border.
    fn gradients(&mut self, id: u32, rect: &Pixels, border: [f32; 4], clip: &Clip) {
        let st = self.ui.style_of(id);
        let (list, ink, colors, bstyle) = (st.gradients, st.text.color, st.border_color, st.border_style);
        let (mut rect, mut fill) = (*rect, st.background);
        let mut radius = fit_corners(&rect, st.radius.map(|r| r * self.k));
        if id == ROOT {
            // Like the plain colour, it covers all of the page, and at least the window.
            let (s, o, v) = (self.ui.scroll_of(ROOT), self.ui.node(ROOT).overflow, self.ui.viewport);
            rect = [self.px(-s[0]), self.px(-s[1]), self.px(v.0 + o[0] - s[0]), self.px(v.1 + o[1] - s[1])];
            (fill, radius) = (0, [0.0; 4]);
        }
        self.shades(rect, radius, if id == ROOT { [0.0; 4] } else { border }, bstyle, fill, colors, list, ink, clip);
    }
    fn shades(&mut self, rect: Pixels, radius: [f32; 4], border: [f32; 4], border_style: [BorderStyle; 4], fill: Color, border_color: [Color; 4], list: &[crate::style::Gradient], ink: Color, clip: &Clip) {
        if empty(&both(&rect, &clip.rect)) {
            return;
        }
        let b = border.map(|b| b as i32);
        let area = [rect[0] + b[3], rect[1] + b[0], rect[2] - b[1], rect[3] - b[2]];
        let tiles = (0..4).any(|i| b[i] > 0 && border_color[i] >> 24 < 255);
        let keep = !self.ui.moving.is_empty() || !self.ui.alive.is_empty();
        let all: Vec<Rc<Blend>> = if empty(&area) { Vec::new() } else {
            list.iter().map(|g| {
                let k = self.k;
                let make = || Blend::new(g, rect, radius, area, k, ink);
                if tiles { let mut b = make(); b.tile = Some(area); Rc::new(b) } else { self.ui.shades.get(shade::Made(g, rect, radius, area, k, ink), keep, make) }
            }).collect()
        };
        // Nothing shows through one that is solid.
        let from = all.iter().position(|b| b.opaque);
        if from.is_none() && fill >> 24 > 0 {
            self.p.quad(&Quad { rect, radius, border: [0.0; 4], border_style: SOLID_BORDERS, fill, border_color: [0; 4] }, clip);
        }
        for b in all[..from.map_or(all.len(), |i| i + 1)].iter().rev() {
            self.p.blend(b, clip);
        }
        if (0..4).any(|i| border[i] > 0.0 && border_color[i] >> 24 > 0) {
            self.p.quad(&Quad { rect, radius, border, border_style, fill: 0, border_color }, clip);
        }
    }

    /// The shapes of a picture. `to` is left, top, width and height in device pixels. `traced` are the outlines
    /// that the app gives itself.
    #[allow(clippy::too_many_arguments)]
    fn drawing(&mut self, d: &Drawing, traced: &[Traced], to: [f32; 4], turn: f32, mid: (f32, f32), ink: Color, clip: &Clip) {
        let m = Map::new(d, to, turn, mid, self.k);
        let mut f = Filler::default();
        let mut clip = *clip;
        if turn == 0.0 {
            let r = [to[0].round() as i32, to[1].round() as i32, (to[0] + to[2]).round() as i32, (to[1] + to[3]).round() as i32];
            clip.rect = both(&clip.rect, &r);
        } else {
            // Its edges turn along with it.
            let (s, c) = turn.to_radians().sin_cos();
            let at = |x: f32, y: f32| (mid.0 + c * (x - mid.0) - s * (y - mid.1), mid.1 + s * (x - mid.0) + c * (y - mid.1));
            let (l, t, r, b) = (to[0], to[1], to[0] + to[2], to[1] + to[3]);
            f.within = Some([at(l, t), at(r, t), at(r, b), at(l, b)]);
        }
        if empty(&clip.rect) {
            return;
        }
        let color = |i: Ink| match i {
            Ink::None => 0,
            Ink::Rgba(c) => c,
            Ink::Current(a) => ink & 0xff_ffff | (((ink >> 24) as f32 * a + 0.5) as u32) << 24,
        };
        for (i, s) in d.shapes.iter().enumerate() {
            let s = &traced.iter().find(|t| t.shape == i).map_or(*s, |t| t.on(s));
            let c = color(s.fill);
            if c >> 24 > 0 {
                f.fill(s, &m);
                self.p.shape(&mut f, s.even, c, &clip);
            }
            if let Some((k, c)) = s.stroke.map(|k| (k, color(k.ink))).filter(|k| k.1 >> 24 > 0) {
                f.stroke(s, k, &m);
                self.p.shape(&mut f, false, c, &clip);
            }
        }
    }

    fn bars(&mut self, id: u32, x: f32, y: f32, clip: &Clip) {
        let k = self.k;
        let (ox, oy) = if id == ROOT { (0.0, 0.0) } else { (x, y) };
        for axis in 0..2 {
            if let Some(t) = thumb(self.ui, id, axis) {
                let r = [self.px(ox + t[0]), self.px(oy + t[1]), self.px(ox + t[0] + t[2]), self.px(oy + t[1] + t[3])];
                let q = Quad { rect: r, radius: [3.5 * k; 4], border: [0.0; 4], border_style: SOLID_BORDERS, fill: if self.ui.is_dark() { 0x70c8_c8c8 } else { 0x7078_7878 }, border_color: [0; 4] };
                self.p.quad(&q, clip);
            }
        }
    }

    /// Draws the layers of a stacking context that lie below its text, or those above.
    fn stack(&mut self, id: u32, above: bool) {
        let n = if above { self.ui.layers.above(id).len() } else { self.ui.layers.below(id).len() };
        for i in 0..n {
            let item = if above { self.ui.layers.above(id)[i] } else { self.ui.layers.below(id)[i] };
            let (Item::Box(c) | Item::Bars(c)) = item;
            let (x, y, k) = self.ui.spot(c);
            let mut clip = self.window_of(c);
            if k <= 0.0 || empty(&clip.rect) {
                continue;
            }
            clip.rect = both(&clip.rect, &self.limit);
            let r = self.ui.node(c).rect;
            let (was_k, was_ctx) = (self.k, self.ctx);
            self.k = self.base * k;
            if item == Item::Bars(c) {
                if self.ui.style_of(c).visible {
                    self.bars(c, x / k, y / k, &clip);
                }
            } else {
                let st = self.ui.style_of(c);
                let alpha = st.opacity;
                if st.context {
                    self.ctx = c;
                }
                if alpha >= 1.0 {
                    self.node(c, x / k - r.x, y / k - r.y, &clip);
                } else if alpha > 0.0 {
                    let e = self.ui.extent(c);
                    let b = self.base;
                    let area = both(&clip.rect, &[(e.x * b).floor() as i32, (e.y * b).floor() as i32, ((e.x + e.w) * b).ceil() as i32, ((e.y + e.h) * b).ceil() as i32]);
                    if !empty(&area) {
                        self.p.begin_group(&area);
                        self.node(c, x / k - r.x, y / k - r.y, &Clip { rect: clip.rect, round: clip.round });
                        self.p.end_group(alpha);
                    }
                }
            }
            (self.k, self.ctx) = (was_k, was_ctx);
        }
    }
    fn window_of(&self, id: u32) -> Clip {
        let (r, round) = self.ui.window_of(id);
        let px = |r: &Rect| [(r.x * self.base).round() as i32, (r.y * self.base).round() as i32, ((r.x + r.w) * self.base).round() as i32, ((r.y + r.h) * self.base).round() as i32];
        let round = round.map(|a| {
            let k = self.ui.spot(a).2 * self.base;
            let st = self.ui.style_of(a);
            let outer = px(&self.ui.seen_box(a));
            (px(&self.ui.inside_border(a)), inner_radius(&fit_corners(&outer, st.radius.map(|r| r * k)), &st.border_width.map(|b| b * k)))
        });
        Clip { rect: px(&r), round }
    }

    fn shadows(&mut self, id: u32, rect: &Pixels, border: &[f32; 4], inset: bool, clip: &Clip) {
        let st = self.ui.style_of(id);
        let k = self.k;
        let radius = fit_corners(rect, st.radius.map(|r| r * k));
        let list: Vec<crate::style::Shadow> = st.shadows.iter().rev().filter(|s| s.inset == inset).copied().collect();
        for s in list {
            let BorderPaint::Rgba(color) = s.color else { continue };
            if color >> 24 == 0 {
                continue;
            }
            let b = border.map(|b| b as i32);
            let (from, corner) = if inset { ([rect[0] + b[3], rect[1] + b[0], rect[2] - b[1], rect[3] - b[2]], inner_radius(&radius, border)) } else { (*rect, radius) };
            let (dx, dy) = ((s.x * k).round() as i32, (s.y * k).round() as i32);
            let grow = (s.spread * k).round() * if inset { -1.0 } else { 1.0 };
            let g = grow as i32;
            let to = [from[0] + dx - g, from[1] + dy - g, from[2] + dx + g, from[3] + dy + g];
            // Sharp corners stay sharp, however much the shadow grows (CSS Backgrounds, 6.1).
            let r = corner.map(|r| if grow > 0.0 && r < grow { r + grow * (1.0 + (r / grow - 1.0).powi(3)) } else { (r + grow).max(0.0) });
            let r = if to[2] > to[0] && to[3] > to[1] { fit_corners(&to, r) } else if inset { [0.0; 4] } else { continue };
            self.p.shadow(&Shade { rect: to, radius: r, sigma: s.blur * k / 2.0, color, inset, edge: (from, corner) }, clip);
        }
    }

    /// The ring around a focused element. It lies outside the box and takes no room.
    fn outline(&mut self, id: u32, r: &Pixels, clip: &Clip) {
        let st = self.ui.style_of(id);
        let (w, gap, color) = st.outline;
        if w <= 0.0 || color >> 24 == 0 {
            return;
        }
        let (w, gap) = ((w * self.k).round().max(1.0), (gap * self.k).round());
        let d = (w + gap) as i32;
        let rect = [r[0] - d, r[1] - d, r[2] + d, r[3] + d];
        let radius = fit_corners(r, st.radius.map(|r| r * self.k)).map(|r| if r > 0.0 { (r + w + gap).max(0.0) } else { 0.0 });
        if !empty(&both(&rect, &clip.rect)) {
            self.p.quad(&Quad { rect, radius, border: [w; 4], border_style: [st.outline_style; 4], fill: 0, border_color: [color; 4] }, clip);
        }
    }

    /// Lines of text mixed with tags and other pieces.
    fn run(&mut self, id: u32, px: f32, py: f32, clip: &Clip) {
        let Some(run) = self.ui.run(id) else { return };
        let (x, y) = (px + run.rect.x, py + run.rect.y);
        let n = run.frags.len();
        self.frags(id, 0..n, NONE, x, y, clip);
    }

    /// The outermost see-through tag around something in a line, looking no further out than `within`.
    fn faint_tag(&self, mut id: u32, within: u32) -> Option<u32> {
        let mut found = None;
        if self.ui.layers.faint {
            while id != NONE && id != within && (self.ui.node(id).tag == Tag::Text || self.ui.outer(id) == Outer::Inline) {
                if self.ui.node(id).tag != Tag::Text && self.ui.style_of(id).opacity < 1.0 {
                    found = Some(id);
                }
                id = self.ui.node(id).parent;
            }
        }
        found
    }

    fn frags(&mut self, id: u32, range: std::ops::Range<usize>, within: u32, x: f32, y: f32, clip: &Clip) {
        let mut next = range.start;
        while next < range.end {
            let i = next;
            next += 1;
            let f = self.ui.run(id).unwrap().frags[i];
            if let Some(t) = self.faint_tag(f.node, within) {
                // Everything in that tag is drawn as a whole.
                let mut r = f.rect;
                while next < range.end && self.faint_tag(self.ui.run(id).unwrap().frags[next].node, within) == Some(t) {
                    r = r.join(&self.ui.run(id).unwrap().frags[next].rect);
                    next += 1;
                }
                let m = self.ui.style_of(t).text.size + self.ui.layers.reach;
                let area = both(&clip.rect, &[self.px(x + r.x - m), self.px(y + r.y - m), self.px(x + r.x + r.w + m), self.px(y + r.y + r.h + m)]);
                let alpha = self.ui.style_of(t).opacity;
                if alpha > 0.0 && !empty(&area) {
                    self.p.begin_group(&area);
                    self.frags(id, i..next, t, x, y, clip);
                    self.p.end_group(alpha);
                }
                continue;
            }
            let mut r = Rect { x: x + f.rect.x, y: y + f.rect.y, ..f.rect };
            let filled = self.ui.node(f.node).tag == Tag::Text || self.ui.outer(f.node) == Outer::Piece;
            let cut = if filled { self.cut_part(id, i) } else { None };
            if cut.as_ref().is_some_and(|c| c.0 < i) {
                continue;
            }
            let cut = cut.filter(|c| c.0 == i).map(|c| (x + c.1, c.2));
            if self.ui.node(f.node).tag == Tag::Text {
                let st = self.ui.style_of(f.node);
                if !st.visible {
                    continue;
                }
                let ts = st.text;
                let m = ts.size;
                if empty(&both(&[self.px(r.x - m), self.px(r.y - m), self.px(r.x + r.w + m), self.px(r.y + r.h + m)], &clip.rect)) {
                    continue;
                }
                let text = self.ui.node(f.node).text.clone();
                let shown = crate::style::apply_text_transform(&text, ts.transform);
                let shaped = self.ui.fonts.shape(&shown, &ts);
                let asc = self.ui.fonts.letter_box(&ts).0;
                let base = self.px(r.y + asc);
                let mut to = f.b;
                if let Some((limit, dots)) = cut {
                    (to, r.w) = fitting(&shaped, f.a, f.b, limit - r.x);
                    let block = self.ui.node(id & !RUN).parent;
                    let ts = self.ui.style_of(block).text;
                    self.glyphs(&dots.glyphs, (r.x + r.w).min(limit), base, &ts, clip);
                }
                self.mark(f.node, &shaped, 0, (f.a, to), r.x, r.y, r.h, clip);
                self.glyphs(&shaped.glyphs[f.a as usize..to as usize], r.x, base, &ts, clip);
                // Spaces at the end of the run's last line are not underlined; the ones between words are.
                self.decorate(&ts, r.x, r.w, r.y + asc, clip);
                continue;
            }
            if self.ui.outer(f.node) == Outer::Piece {
                // The first thing on a line is shown even if it does not fit.
                if let Some((limit, dots)) = cut.filter(|_| f.rect.x > 0.01) {
                    let ts = self.ui.style_of(self.ui.node(id & !RUN).parent).text;
                    let base = self.px(r.y + r.h);
                    self.glyphs(&dots.glyphs, r.x.min(limit), base, &ts, clip);
                    continue;
                }
                if !self.ui.is_layer(f.node) {
                    let own = self.ui.node(f.node).rect;
                    self.node(f.node, r.x - own.x, r.y - own.y, clip);
                }
                continue;
            }
            let st = self.ui.style_of(f.node);
            if !st.visible {
                continue;
            }
            // The box of a tag. Where it goes on to another line, that side has no border or corner.
            let (starts, ends) = (f.a & 1 != 0, f.a & 2 != 0);
            let rect = [self.px(r.x), self.px(r.y), self.px(r.x + r.w), self.px(r.y + r.h)];
            let mut border = st.border_width.map(|b| if b > 0.0 { (b * self.k).round().max(1.0) } else { 0.0 });
            let mut radius = fit_corners(&rect, st.radius.map(|r| r * self.k));
            if !starts {
                (border[3], radius[0], radius[3]) = (0.0, 0.0, 0.0);
            }
            if !ends {
                (border[1], radius[1], radius[2]) = (0.0, 0.0, 0.0);
            }
            let q = Quad { rect, radius, border, border_style: st.border_style, fill: st.background, border_color: st.border_color };
            if !st.gradients.is_empty() && !self.looking {
                let (fill, colors, bstyle, list, ink) = (st.background, st.border_color, st.border_style, st.gradients, st.text.color);
                self.shades(rect, radius, border, bstyle, fill, colors, list, ink, clip);
            } else if (q.fill >> 24 > 0 || (0..4).any(|i| border[i] > 0.0 && q.border_color[i] >> 24 > 0)) && !empty(&both(&rect, &clip.rect)) {
                self.p.quad(&q, clip);
            }
            self.outline(f.node, &rect, clip);
        }
    }

    /// The colour behind selected letters of one line.
    fn mark(&mut self, id: u32, s: &crate::text::Shaped, lead: usize, (from, to): (u32, u32), x: f32, y: f32, h: f32, clip: &Clip) {
        let Some(ends) = self.picked else { return };
        if let Some((a, b)) = self.ui.picked_part(id, ends, s, lead, from, to) {
            let color = self.pick_color();
            self.fill([self.px(x + a), self.px(y), self.px(x + b), self.px(y + h)], color, clip);
        }
    }
    fn pick_color(&self) -> Color {
        match (self.ui.is_dark(), self.ui.active) { (false, true) => 0xffb4_d5fe, (false, false) => 0xffd8_d8d8, (true, true) => 0xff2f_5c94, (true, false) => 0xff4a_4a4a }
    }

    /// What `recur dev` says, at the bottom of the window.
    #[cfg(feature = "live")]
    fn notice(&mut self, clip: &Clip) {
        if self.ui.notice.is_empty() || self.looking {
            return;
        }
        let k = self.k;
        let px = |v: f32| (v * k).round() as i32;
        let (w, h) = self.ui.viewport;
        let ts = TextStyle { color: 0xffff_ffff, ..crate::menu::TEXT };
        let (asc, line) = self.ui.fonts.line_metrics(&ts);
        let lines = std::mem::take(&mut self.ui.notice);
        let mut y = h - lines.len() as f32 * line - 16.0;
        self.fill([0, px(y), px(w), px(h)], 0xf0b9_1c1c, clip);
        y += 8.0;
        for l in &lines {
            let s = self.ui.fonts.shape(l, &ts);
            self.glyphs(&s.glyphs, 12.0, px(y + asc), &ts, clip);
            y += line;
        }
        self.ui.notice = lines;
    }

    /// The menu lies above everything.
    fn menu(&mut self, clip: &Clip) {
        let Some(m) = self.ui.menu.take() else { return };
        // Paper, frame, line, what the pointer is on, words, and words that say less.
        let [paper, frame, line_, hot, ink, pale] = if self.ui.is_dark() { [0xff26_2b33, 0xff47_5060, 0xff3a_424f, 0xff36_4a68, 0xfff1_f5f9, 0xff8a_96a8] } else { [0xffff_ffff, 0xffcb_d5e1, 0xffe2_e8f0, 0xffdb_eafe, crate::menu::TEXT.color, 0xff94_a3b8] };
        let k = self.k;
        let px = |v: f32| (v * k).round() as i32;
        let r = m.rect;
        let rect = [px(r.x), px(r.y), px(r.x + r.w), px(r.y + r.h)];
        let radius = [8.0 * k; 4];
        self.p.shadow(&Shade { rect: [rect[0], rect[1] + px(4.0), rect[2], rect[3] + px(4.0)], radius, sigma: 7.0 * k, color: 0x3800_0000, inset: false, edge: (rect, radius) }, clip);
        self.p.quad(&Quad { rect, radius, border: [k.round().max(1.0); 4], border_style: SOLID_BORDERS, fill: paper, border_color: [frame; 4] }, clip);
        let (asc, line) = self.ui.fonts.line_metrics(&crate::menu::TEXT);
        for (i, y, h) in m.places() {
            let e = &m.entries[i];
            if e.is_line() {
                let y = px(y + h / 2.0);
                self.fill([rect[0] + px(8.0), y, rect[2] - px(8.0), y + k.round().max(1.0) as i32], line_, clip);
                continue;
            }
            if m.hot == Some(i) && e.on {
                let q = Quad { rect: [px(r.x + 5.0), px(y), px(r.x + r.w - 5.0), px(y + h)], radius: [5.0 * k; 4], border: [0.0; 4], border_style: SOLID_BORDERS, fill: hot, border_color: [0; 4] };
                self.p.quad(&q, clip);
            }
            let ts = TextStyle { color: if e.on { ink } else { pale }, ..crate::menu::TEXT };
            let base = px(y + (h - line) / 2.0 + asc);
            let s = self.ui.fonts.shape(&e.label, &ts);
            self.glyphs(&s.glyphs, r.x + crate::menu::SIDE + 4.0, base, &ts, clip);
            if !e.hint.is_empty() {
                let ts = TextStyle { color: pale, ..ts };
                let s = self.ui.fonts.shape(e.hint, &ts);
                self.glyphs(&s.glyphs, r.x + r.w - crate::menu::SIDE - 4.0 - s.width, base, &ts, clip);
            }
        }
        self.ui.menu = Some(m);
    }

    fn draw_glyph_run(&mut self, glyphs: &[crate::text::Glyph], x: f32, base: i32, color: Color, ts: &TextStyle, clip: &Clip) {
        let size = (ts.size * self.k * 16.0).round().min(65535.0) as u16;
        let lean = if ts.italic { LEAN } else { 0 };
        let mut pen = x;
        for g in glyphs {
            let gx = ((pen + g.dx) * self.k * 4.0).round() as i32;
            let gy = base - (g.dy * self.k).round() as i32;
            let key = GlyphKey { face: g.face, sub: gx.rem_euclid(4) as u8 | lean, id: g.id, size };
            self.p.glyph(key, gx.div_euclid(4), gy, color, clip, &self.ui.fonts);
            pen += g.advance;
        }
    }

    fn glyphs(&mut self, glyphs: &[crate::text::Glyph], x: f32, base: i32, ts: &TextStyle, clip: &Clip) {
        if self.looking {
            return;
        }
        if !ts.text_shadows.is_empty() {
            for s in ts.text_shadows.iter().rev() {
                let color = match s.color { BorderPaint::Rgba(c) => c, BorderPaint::Current => ts.color };
                let alpha = color >> 24;
                if alpha == 0 {
                    continue;
                }
                let sy = base + (s.y * self.k).round() as i32;
                if s.blur <= 0.5 {
                    self.draw_glyph_run(glyphs, x + s.x, sy, color, ts, clip);
                } else {
                    let r = s.blur * 0.5;
                    let d = (r * self.k).round() as i32;
                    let taps = [(0.0, 0, 0.28), (-r, 0, 0.12), (r, 0, 0.12), (0.0, -d, 0.12), (0.0, d, 0.12), (-r * 0.7, -((d as f32 * 0.7).round() as i32), 0.06), (r * 0.7, -((d as f32 * 0.7).round() as i32), 0.06), (-r * 0.7, (d as f32 * 0.7).round() as i32, 0.06), (r * 0.7, (d as f32 * 0.7).round() as i32, 0.06)];
                    for (ox, oy, w) in taps {
                        let a = ((alpha as f32 * w).round() as u32).clamp(1, 255);
                        self.draw_glyph_run(glyphs, x + s.x + ox, sy + oy, (color & 0xff_ffff) | (a << 24), ts, clip);
                    }
                }
            }
        }
        self.draw_glyph_run(glyphs, x, base, ts.color, ts, clip);
    }

    /// Lines under or through text. `base` is where the letters stand.
    fn decorate(&mut self, ts: &TextStyle, x: f32, w: f32, base: f32, clip: &Clip) {
        let thick = (ts.size * self.k / 15.0).round().max(1.0) as i32;
        for (bit, up) in [(UNDERLINE, -0.12), (LINE_THROUGH, 0.28)] {
            if ts.decoration & bit != 0 && w > 0.0 {
                let y = self.px(base - ts.size * up) - thick / 2;
                self.fill([self.px(x), y, self.px(x + w), y + thick], ts.color, clip);
            }
        }
    }

    fn fill(&mut self, rect: Pixels, fill: Color, clip: &Clip) {
        if !empty(&both(&rect, &clip.rect)) {
            self.p.quad(&Quad { rect, radius: [0.0; 4], border: [0.0; 4], border_style: SOLID_BORDERS, fill, border_color: [0; 4] }, clip);
        }
    }

    fn picture(&mut self, id: u32, x: f32, y: f32, rect: &Pixels, border: &[f32; 4], clip: &Clip) {
        let Some(p) = self.ui.more_of(id).and_then(|m| m.image) else { return };
        let Some((nw, nh)) = self.ui.natural_size(id) else { return };
        let i = self.ui.field_inside(id);
        let (w, h) = (i.w * self.k, i.h * self.k);
        if w < 0.5 || h < 0.5 {
            return;
        }
        let st = self.ui.style_of(id);
        let (small, large) = ((w / nw).min(h / nh), (w / nw).max(h / nh));
        let (dw, dh) = match st.fit {
            Fit::Fill => (w, h),
            Fit::Contain => (nw * small, nh * small),
            Fit::Cover => (nw * large, nh * large),
            Fit::None => (nw * self.k, nh * self.k),
            Fit::ScaleDown => (nw * small.min(self.k), nh * small.min(self.k)),
        };
        let (left, top) = ((x + i.x) * self.k + (w - dw) / 2.0, (y + i.y) * self.k + (h - dh) / 2.0);
        let to = [left.round() as i32, top.round() as i32, (left + dw).round() as i32, (top + dh).round() as i32];
        let mut inner = *clip;
        let area = [self.px(x + i.x), self.px(y + i.y), self.px(x + i.x + i.w), self.px(y + i.y + i.h)];
        inner.rect = both(&clip.rect, &area);
        if st.radius.iter().any(|r| *r > 0.0) {
            let b = border.map(|b| b as i32);
            let r = [rect[0] + b[3], rect[1] + b[0], rect[2] - b[1], rect[3] - b[2]];
            inner.round = Some((r, inner_radius(&fit_corners(rect, st.radius.map(|r| r * self.k)), border)));
        }
        if empty(&both(&to, &inner.rect)) && st.shift.turn == 0.0 {
            return;
        }
        if let Some(d) = p.drawing {
            if !self.looking {
                let (st, n) = (self.ui.style_of(id), self.ui.node(id).rect);
                let own = self.ui.node(id).tag == Tag::Svg;
                // `<svg>` fits its shapes into the box itself, and takes the colour of the text around it.
                let (to, ink) = if own { ([(x + i.x) * self.k, (y + i.y) * self.k, w, h], st.text.color) } else { ([left, top, dw, dh], 0xff00_0000) };
                let mid = ((x + n.w / 2.0) * self.k, (y + n.h / 2.0) * self.k);
                let turn = st.shift.turn;
                if turn != 0.0 {
                    inner = *clip;
                }
                let traced = self.ui.more_of(id).and_then(|m| m.traced.clone()).unwrap_or_default();
                self.drawing(d, &traced, to, turn, mid, ink, &inner);
            }
            return;
        }
        let Some(file) = p.file else { return };
        if self.looking {
            return self.ui.images.want(file, (to[2] - to[0]).max(1) as u32, (to[3] - to[1]).max(1) as u32);
        }
        if let Some(map) = self.ui.images.get(file) {
            self.p.image(map, &to, &inner);
        }
    }

    /// The tick of a check box.
    fn tick(&mut self, id: u32, x: f32, y: f32, w: f32, h: f32, clip: &Clip) {
        if self.looking {
            return;
        }
        let to = [x, y, w, h].map(|v| v * self.k);
        self.drawing(&TICK, &[], to, 0.0, (0.0, 0.0), self.ui.style_of(id).text.color, clip);
    }

    /// Checked state of `<input type="radio">`: accent ring and centered dot.
    fn radio_dot(&mut self, id: u32, x: f32, y: f32, w: f32, h: f32, rect: &Pixels, border: &[f32; 4], clip: &Clip) {
        if self.looking {
            return;
        }
        let st = self.ui.style_of(id);
        let disabled = self.ui.node(id).state & DISABLED != 0;
        let accent = if disabled { 0xff9ca3af } else { st.accent };
        if border.iter().any(|&b| b > 0.0) {
            let q = Quad { rect: *rect, radius: fit_corners(rect, [999.0 * self.k; 4]), border: *border, border_style: SOLID_BORDERS, fill: 0, border_color: [accent; 4] };
            self.p.quad(&q, clip);
        }
        let side = w.min(h);
        let d = (side * 0.52).max(4.0);
        let rx = x + (w - d) / 2.0;
        let ry = y + (h - d) / 2.0;
        let dot = [self.px(rx), self.px(ry), self.px(rx + d), self.px(ry + d)];
        if !empty(&both(&dot, &clip.rect)) {
            let q = Quad { rect: dot, radius: fit_corners(&dot, [999.0 * self.k; 4]), border: [0.0; 4], border_style: SOLID_BORDERS, fill: accent, border_color: [0; 4] };
            self.p.quad(&q, clip);
        }
    }

    /// Track, active fill, and thumb of `<input type="range">`.
    fn slider(&mut self, id: u32, x: f32, y: f32, w: f32, h: f32, clip: &Clip) {
        if self.looking {
            return;
        }
        let frac = self.ui.range(id).map_or(0.5, |r| r.fraction());
        let st = self.ui.style_of(id);
        let disabled = self.ui.node(id).state & DISABLED != 0;
        let accent = if disabled { 0xff9ca3af } else { st.accent };
        let track_bg = if self.ui.is_dark() { 0xff4b5563 } else { 0xffd1d5db };
        let thumb_d = h.min(14.0).max(8.0);
        let thumb_r = thumb_d / 2.0;
        let track_h = 4.0f32.min(h);
        let track_y = y + (h - track_h) / 2.0;
        let track_l = x + thumb_r;
        let track_w = (w - thumb_d).max(1.0);
        let track = [self.px(track_l), self.px(track_y), self.px(track_l + track_w), self.px(track_y + track_h)];
        if !empty(&both(&track, &clip.rect)) {
            let q = Quad { rect: track, radius: fit_corners(&track, [2.0 * self.k; 4]), border: [0.0; 4], border_style: SOLID_BORDERS, fill: track_bg, border_color: [0; 4] };
            self.p.quad(&q, clip);
        }
        let fill_w = track_w * frac;
        if fill_w > 0.5 {
            let active = [self.px(track_l), self.px(track_y), self.px(track_l + fill_w), self.px(track_y + track_h)];
            if !empty(&both(&active, &clip.rect)) {
                let q = Quad { rect: active, radius: fit_corners(&active, [2.0 * self.k; 4]), border: [0.0; 4], border_style: SOLID_BORDERS, fill: accent, border_color: [0; 4] };
                self.p.quad(&q, clip);
            }
        }
        let cx = track_l + fill_w;
        let cy = y + h / 2.0;
        let thumb = [self.px(cx - thumb_r), self.px(cy - thumb_r), self.px(cx + thumb_r), self.px(cy + thumb_r)];
        if !empty(&both(&thumb, &clip.rect)) {
            let bw = (1.5 * self.k).round().max(1.0);
            let q = Quad { rect: thumb, radius: fit_corners(&thumb, [999.0 * self.k; 4]), border: [bw; 4], border_style: SOLID_BORDERS, fill: accent, border_color: [0xffffffff; 4] };
            self.p.quad(&q, clip);
        }
    }

    /// Bullet or number to the left of `<li>`.
    fn list_marker(&mut self, id: u32, x: f32, y: f32, clip: &Clip) {
        if self.looking {
            return;
        }
        let text = match self.ui.style_of(id).marker {
            Marker::None => return,
            Marker::Disc => "•".to_string(),
            Marker::Decimal => {
                let all = &self.ui.node(self.ui.node(id).parent).children;
                format!("{}.", 1 + all.iter().take_while(|&&c| c != id).filter(|&&c| self.ui.node(c).tag == Tag::Li && !self.ui.is_hidden(c)).count())
            }
        };
        let ts = self.ui.style_of(id).text;
        let (ascent, _) = self.ui.fonts.line_metrics(&ts);
        let s = self.ui.fonts.shape(&text, &ts);
        let mx = x - 8.0 - s.width;
        let base = self.px(y + ascent);
        self.glyphs(&s.glyphs, mx, base, &ts, clip);
    }

    /// What is inside a text field: selection, letters, caret.
    fn field(&mut self, id: u32, x: f32, y: f32, clip: &Clip) {
        if self.looking {
            return;
        }
        let i = self.ui.field_inside(id);
        let n = self.ui.node(id).rect;
        let b = self.ui.style_of(id).border_width;
        let ts = self.ui.style_of(id).text;
        let (ascent, line) = self.ui.fonts.line_metrics(&ts);
        let scroll = self.ui.scroll_of(id)[1];
        let focused = self.ui.focused == id;
        let Some(e) = self.ui.more_mut(id).and_then(|m| m.edit.take()) else { return };
        // Letters stay between the paddings sideways, but may scroll through them up and down. The
        // caret needs a little room at either end.
        let mut inner = *clip;
        inner.rect = both(&clip.rect, &[self.px(x + i.x - 1.0), self.px(y + b[0]), self.px(x + i.x + i.w + 1.5), self.px(y + n.h - b[2])]);
        let top = y + i.y + if e.multiline { -scroll } else { (i.h - line) / 2.0 };
        let shown = e.shown().into_owned();
        let empty_field = shown.is_empty();
        let sel = e.selection();
        let sel = e.to_shown(sel.start)..e.to_shown(sel.end);
        let pre = e.shown_preedit();
        let start = |r: &crate::edit::Row| x + i.x - e.shift + match ts.align {
            TextAlign::Left => 0.0,
            TextAlign::Center => ((i.w - r.width) / 2.0).max(0.0),
            TextAlign::Right => (i.w - r.width).max(0.0),
        };
        if empty_field && !e.placeholder.is_empty() {
            let hint = TextStyle { color: if self.ui.is_dark() { 0xffa0_a0a0 } else { 0xff75_7575 }, white_space: if e.multiline { WhiteSpace::Normal } else { WhiteSpace::NoWrap }, ..ts };
            let s = self.ui.fonts.shape(&e.placeholder, &hint);
            for (k, l) in s.lines(i.w, !e.multiline, hint.cut).into_iter().enumerate() {
                let row = crate::edit::Row { start: 0, end: 0, from: 0, to: 0, width: l.width };
                self.glyphs(&s.glyphs[l.start as usize..l.end as usize], start(&row), self.px(top + line * k as f32 + ascent), &hint, &inner);
            }
        }
        for (k, r) in e.lines.iter().enumerate() {
            let y = top + line * k as f32;
            if self.px(y + line + ts.size) < inner.rect[1] || self.px(y - ts.size) > inner.rect[3] {
                continue;
            }
            let left = start(r);
            let (from, to) = (sel.start.max(r.start as usize), sel.end.min(r.end as usize));
            // A selected line break shows as a narrow strip.
            let through = sel.end > r.end as usize && sel.start <= r.end as usize && r.end == r.to && k + 1 < e.lines.len();
            if !sel.is_empty() && (from < to || through) && focused {
                let a = e.x_of(k, from.min(r.end as usize), &mut self.ui.fonts, &ts);
                let z = e.x_of(k, to.max(r.start as usize), &mut self.ui.fonts, &ts) + if through { ts.size * 0.3 } else { 0.0 };
                let color = self.pick_color();
                self.fill([self.px(left + a), self.px(y), self.px(left + z), self.px(y + line)], color, &inner);
            }
            let s = self.ui.fonts.shape(&shown[r.from as usize..r.to as usize], &ts);
            let (g0, g1) = (s.glyph_at((r.start - r.from) as usize), s.glyph_at((r.end - r.from) as usize));
            self.glyphs(&s.glyphs[g0 as usize..g1 as usize], left, self.px(y + ascent), &ts, &inner);
            self.decorate(&ts, left, r.width, y + ascent, &inner);
            let (from, to) = (pre.start.max(r.start as usize), pre.end.min(r.end as usize));
            if from < to {
                // Unfinished letters of an input method are underlined.
                let a = e.x_of(k, from, &mut self.ui.fonts, &ts);
                let z = e.x_of(k, to, &mut self.ui.fonts, &ts);
                self.decorate(&TextStyle { decoration: UNDERLINE, ..ts }, left + a, z - a, y + ascent, &inner);
            }
        }
        if focused && self.ui.active && self.ui.caret_on && sel.is_empty() {
            let (k, cx) = e.caret_place(&mut self.ui.fonts, &ts);
            let left = e.lines.get(k).map_or(x + i.x, start) + cx;
            let y = top + line * k as f32;
            let w = self.k.round().max(1.0) as i32;
            let at = self.px(left);
            self.fill([at, self.px(y), at + w, self.px(y + line)], ts.color | 0xff00_0000, &inner);
        }
        self.ui.more(id).edit = Some(e);
    }

    /// `text-overflow: ellipsis`: where lines in this box have to end, from its left edge.
    fn dots_at(&self, block: u32) -> Option<f32> {
        if block == NONE {
            return None;
        }
        let st = self.ui.style_of(block);
        let r = self.ui.field_inside(block);
        (st.ellipsis && st.clip[0] && !st.text.white_space.wraps() && r.w > 0.0).then_some(r.x + r.w)
    }

    /// The same for one part of a line made of several: which part is cut, and the space up to the dots.
    fn cut_part(&mut self, id: u32, i: usize) -> Option<(usize, f32, Rc<crate::text::Shaped>)> {
        let block = self.ui.node(id & !RUN).parent;
        let end = self.dots_at(block)?;
        let ts = self.ui.style_of(block).text;
        let dots = self.ui.fonts.shape("…", &ts);
        let run = self.ui.run(id)?;
        let (end, all) = (end - run.rect.x, &run.frags);
        // Parts go from left to right, so one further left starts another line.
        let from = (1..=i).rev().find(|&j| all[j].rect.x < all[j - 1].rect.x).unwrap_or(0);
        let to = (i + 1..all.len()).find(|&j| all[j].rect.x < all[j - 1].rect.x).unwrap_or(all.len());
        let right = |f: &crate::inline::Frag| f.rect.x + f.rect.w;
        let filled = |j: &usize| self.ui.node(all[*j].node).tag == Tag::Text || self.ui.outer(all[*j].node) == Outer::Piece;
        if !(from..to).filter(filled).any(|j| right(&all[j]) > end + 0.01) {
            return None;
        }
        let limit = (end - dots.width).max(0.0);
        (from..to).filter(filled).find(|&j| right(&all[j]) > limit + 0.01).map(|j| (j, limit, dots))
    }

    fn text(&mut self, id: u32, x: f32, y: f32, w: f32, h: f32, clip: &Clip) {
        if !self.ui.style_of(id).visible {
            return;
        }
        let ts = self.ui.style_of(id).text;
        // Letters may reach a little outside their line.
        let m = ts.size;
        let nat = self.ui.node(id).text_width[0].max(w);
        if empty(&both(&[self.px(x - m), self.px(y - m), self.px(x + nat + m), self.px(y + h + m)], &clip.rect)) {
            return;
        }
        if self.looking {
            return;
        }
        let text = self.ui.node(id).text.clone();
        let shown = crate::text::display_text(&text, &ts);
        let lead = if ts.white_space.preserves_spaces() { 0 } else { text.len() - text.trim_start_matches(' ').len() };
        let (ascent, height) = self.ui.fonts.line_metrics(&ts);
        let room = self.dots_at(self.ui.node(id).parent).map(|e| e - self.ui.node(id).rect.x);
        let shaped = self.ui.fonts.shape(&shown, &ts);
        for (i, l) in shaped.lines(w, !ts.white_space.wraps(), ts.cut).into_iter().enumerate() {
            let row = y + height * i as f32;
            let base = self.px(row + ascent);
            if base + self.px(m) < clip.rect[1] || base - self.px(2.0 * m) > clip.rect[3] {
                continue;
            }
            let (mut end, mut width, mut wide) = (l.end, l.width, w);
            let mut dots = None;
            if let Some(room) = room.filter(|r| l.width > r + 0.01) {
                let d = self.ui.fonts.shape("…", &ts);
                let used;
                (end, used) = fitting(&shaped, l.start, l.end, room - d.width);
                (width, wide) = (used + d.width, room);
                dots = Some((d, used));
            }
            let left = x + match ts.align {
                TextAlign::Left => 0.0,
                TextAlign::Center => ((wide - width) / 2.0).max(0.0),
                TextAlign::Right => (wide - width).max(0.0),
            };
            self.mark(id, &shaped, lead, (l.start, end), left, row, height, clip);
            self.glyphs(&shaped.glyphs[l.start as usize..end as usize], left, base, &ts, clip);
            if let Some((d, used)) = dots {
                self.glyphs(&d.glyphs, left + used, base, &ts, clip);
            }
            self.decorate(&ts, left, width, row + ascent, clip);
        }
    }
}

/// How many letters from `from` on fit in a space, and how wide they are.
fn fitting(s: &crate::text::Shaped, from: u32, to: u32, room: f32) -> (u32, f32) {
    let (mut g, mut used) = (from, 0.0);
    while g < to {
        let next = s.next_letter(g, to);
        let w = s.advance(g, next);
        if used + w > room + 0.01 {
            break;
        }
        (g, used) = (next, used + w);
    }
    (g, used)
}

/// Which scroll thumb is under a point, if any.
pub fn thumb_at(ui: &Ui, mut id: u32, x: f32, y: f32) -> Option<(u32, usize)> {
    while id != NONE {
        let (ox, oy, k) = if id == ROOT { (0.0, 0.0, 1.0) } else { ui.spot(id) };
        for axis in 0..2 {
            if let Some(t) = thumb(ui, id, axis) {
                let (lx, ly) = ((x - ox) / k - t[0], (y - oy) / k - t[1]);
                // A little wider than drawn, to make it easy to grab.
                if lx >= -3.0 && ly >= -3.0 && lx <= t[2] + 3.0 && ly <= t[3] + 3.0 {
                    return Some((id, axis));
                }
            }
        }
        id = ui.scrolls_next(id);
    }
    None
}
