//! Where things are in the window, and which of them lie on top: `position`, `z-index`, `transform`
//! and `opacity`. Apps that use none of these pay nothing for them.
use crate::dom::{Rect, Ui, NONE, ROOT};
use crate::inline::RUN;
use crate::style::{Computed, Outer, Place, Shift, Tag};
use std::collections::HashMap;

/// Something drawn on its own within a stacking context.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Item {
    Box(u32),
    /// The scroll bars of a box whose inside holds layers, so that they stay on top of these.
    Bars(u32),
}

#[derive(Default)]
pub(crate) struct Layers {
    /// Whether any style asks for layers, or moves boxes. False means that nothing here is needed.
    pub used: bool,
    pub shifts: bool,
    /// Whether tags within lines may be moved or see-through.
    pub leans: bool,
    pub faint: bool,
    /// How far the largest shadow or ring reaches out of its box.
    pub reach: f32,
    /// The largest letters.
    pub letters: f32,
    pub stale: bool,
    /// For each stacking context what it holds, lowest first, and how many of these lie below its text.
    contexts: HashMap<u32, (Vec<Item>, usize)>,
}

impl Layers {
    /// Takes note of a style that was not there before.
    pub fn saw(&mut self, c: &Computed) {
        if c.layer {
            self.used = true;
            self.stale = true;
        }
        self.shifts |= c.moved();
        self.leans |= c.place == Place::Relative && c.outer != Outer::Block;
        self.faint |= c.opacity < 1.0 && c.outer == Outer::Inline;
        self.reach = self.reach.max(c.reach());
        self.letters = self.letters.max(c.text.size);
    }
    /// Looks at all styles again.
    pub fn look(&mut self, all: &[Computed]) {
        (self.used, self.shifts, self.leans, self.faint, self.reach, self.letters) = (false, false, false, false, 0.0, 0.0);
        all.iter().for_each(|c| self.saw(c));
        self.stale = true;
        if !self.used {
            self.contexts = HashMap::new();
        }
    }
    pub fn below(&self, id: u32) -> &[Item] {
        self.contexts.get(&id).map_or(&[], |c| &c.0[..c.1])
    }
    pub fn above(&self, id: u32) -> &[Item] {
        self.contexts.get(&id).map_or(&[], |c| &c.0[c.1..])
    }
    pub fn holds_bars(&self, ctx: u32, id: u32) -> bool {
        self.contexts.get(&ctx).map_or(false, |c| c.0.contains(&Item::Bars(id)))
    }
}

/// A place in the window: left, top, and how much larger things are than their own pixels.
pub(crate) type Spot = (f32, f32, f32);

impl Ui {
    /// The node a position is measured from. `NONE` stands for the window.
    pub(crate) fn anchor(&self, id: u32) -> u32 {
        let mut p = self.node(id).parent;
        if !self.layers.used || self.node(id).tag == Tag::Text {
            return p;
        }
        match self.style_of(id).place {
            Place::Fixed => NONE,
            Place::Absolute => {
                while p != NONE && !(self.style_of(p).layout.position.is_positioned() && self.outer(p) != Outer::Inline) {
                    p = self.node(p).parent;
                }
                p
            }
            _ => p,
        }
    }

    /// Like `outer` of its style, but a tag in a line that holds something with `position: absolute`
    /// goes through the line as one piece, because that needs a box to be in.
    pub(crate) fn outer(&self, id: u32) -> Outer {
        let o = self.style_of(id).outer;
        if o == Outer::Inline && self.layers.used && self.node(id).children.iter().any(|&c| self.is_loose(c)) { Outer::Piece } else { o }
    }
    /// Taken out of the flow by `position`.
    pub(crate) fn is_loose(&self, id: u32) -> bool {
        self.layers.used && self.node(id).tag != Tag::Text && self.style_of(id).out_of_flow()
    }

    /// Top left corner in the window, and scale.
    pub(crate) fn spot(&self, id: u32) -> Spot {
        let at = self.still_spot(id);
        if self.layers.shifts && self.node(id).tag != Tag::Text { self.shifted(id, at) } else { at }
    }
    /// The same without its own `transform`.
    pub(crate) fn still_spot(&self, id: u32) -> Spot {
        let n = self.node(id);
        let a = self.anchor(id);
        let (px, py, k) = if a != NONE {
            let s = self.scroll_of(a);
            let (x, y, k) = self.spot(a);
            (x - s[0] * k, y - s[1] * k, k)
        } else if id == ROOT || self.style_of(id).place == Place::Fixed {
            (0.0, 0.0, 1.0)
        } else {
            let s = self.scroll_of(ROOT);
            (-s[0], -s[1], 1.0)
        };
        let mut at = (px + n.rect.x * k, py + n.rect.y * k, k);
        if self.layers.used && n.tag != Tag::Text {
            if self.style_of(id).place == Place::Sticky {
                let d = self.stick(id);
                (at.0, at.1) = (at.0 + d.0 * k, at.1 + d.1 * k);
            }
        }
        at
    }
    /// What `transform` makes of a place.
    pub(crate) fn shifted(&self, id: u32, at: Spot) -> Spot {
        let st = self.style_of(id);
        if st.moved() { self.shifted_by(id, &st.shift, at) } else { at }
    }
    pub(crate) fn shifted_by(&self, id: u32, t: &Shift, (x, y, k): Spot) -> Spot {
        let r = self.node(id).rect;
        let (dx, dy) = (t.x[0] + t.x[1] * r.w, t.y[0] + t.y[1] * r.h);
        (x + k * (dx + r.w * (1.0 - t.scale) / 2.0), y + k * (dy + r.h * (1.0 - t.scale) / 2.0), k * t.scale)
    }

    #[cfg(feature = "reader-tree")]
    pub(crate) fn origin(&self, id: u32) -> (f32, f32) {
        let s = self.spot(id);
        (s.0, s.1)
    }
    /// The box in the window as it is drawn.
    pub(crate) fn seen_box(&self, id: u32) -> Rect {
        let (x, y, k) = self.spot(id);
        let r = self.node(id).rect;
        Rect { x, y, w: r.w * k, h: r.h * k }
    }

    /// How far `position: sticky` moves a box from its own place right now.
    pub(crate) fn stick(&self, id: u32) -> (f32, f32) {
        let st = self.style_of(id);
        let r = self.node(id).rect;
        let parent = self.node(id).parent;
        // From the parent up to the box that scrolls.
        let (mut x, mut y, mut b) = (r.x, r.y, parent);
        while b != ROOT && !self.style_of(b).clip.iter().any(|c| *c) {
            let n = self.node(b).rect;
            let own = if self.style_of(b).place == Place::Sticky { self.stick(b) } else { (0.0, 0.0) };
            (x, y) = (x + n.x + own.0, y + n.y + own.1);
            b = self.node(b).parent;
        }
        let s = self.scroll_of(b);
        let (left, top, w, h) = if b == ROOT {
            let n = self.node(ROOT).rect;
            (x + n.x - s[0], y + n.y - s[1], self.viewport.0, self.viewport.1)
        } else {
            let e = self.style_of(b).border_width;
            let p = self.style_of(b).layout.padding;
            let n = self.node(b).rect;
            let of = self.node(self.node(b).parent).rect.w;
            let px = |v: taffy::LengthPercentage| taffy::LengthPercentageAuto::from(v).resolve_to_option(of, |_, _| 0.0).unwrap_or(0.0);
            // The padding of the scrolling box keeps things away from its edge.
            let (pl, pr, pt, pb) = (px(p.left), px(p.right), px(p.top), px(p.bottom));
            (x - e[3] - pl - s[0], y - e[0] - pt - s[1], n.w - e[1] - e[3] - pl - pr, n.h - e[0] - e[2] - pt - pb)
        };
        // It never leaves the inside of its parent.
        let (pr, ps) = (self.node(parent).rect, self.style_of(parent));
        let (inside_w, inside_h) = if parent == b { (pr.w + self.node(b).overflow[0], pr.h + self.node(b).overflow[1]) } else { (pr.w, pr.h) };
        let around = self.node(ps_parent(self, parent)).rect.w;
        let px = |v: taffy::LengthPercentage| taffy::LengthPercentageAuto::from(v).resolve_to_option(around, |_, _| 0.0).unwrap_or(0.0);
        let mg = |v: taffy::LengthPercentageAuto| v.resolve_to_option(pr.w, |_, _| 0.0).unwrap_or(0.0);
        let (pp, pb, m) = (ps.layout.padding, ps.border_width, st.layout.margin);
        let room = |lo: f32, hi: f32| (lo.min(0.0), hi.max(0.0));
        let xs = room(pb[3] + px(pp.left) + mg(m.left) - r.x, inside_w - pb[1] - px(pp.right) - mg(m.right) - r.x - r.w);
        let ys = room(pb[0] + px(pp.top) + mg(m.top) - r.y, inside_h - pb[2] - px(pp.bottom) - mg(m.bottom) - r.y - r.h);
        let one = |at: f32, len: f32, room: f32, lo: Option<f32>, hi: Option<f32>, limit: (f32, f32)| {
            let mut d = 0.0f32;
            if let Some(hi) = hi {
                d = (room - hi - len - at).min(0.0).max(limit.0);
            }
            if let Some(lo) = lo {
                d = d.max((lo - at).max(0.0).min(limit.1));
            }
            d
        };
        let i = st.layout.inset;
        let len = |v: taffy::LengthPercentageAuto, of: f32| v.resolve_to_option(of, |_, _| 0.0);
        (one(left, r.w, w, len(i.left, w), len(i.right, w), xs), one(top, r.h, h, len(i.top, h), len(i.bottom, h), ys))
    }

    /// Sorts everything that is drawn on its own into its stacking context.
    pub(crate) fn sort_layers(&mut self) {
        if !self.layers.stale {
            return;
        }
        self.layers.stale = false;
        if !self.layers.used {
            return;
        }
        type Lists = HashMap<u32, Vec<(i32, Item)>>;
        fn go(ui: &Ui, id: u32, ctx: u32, out: &mut Lists) {
            for &c in &ui.node(id).children {
                if ui.node(c).tag == Tag::Text {
                    continue;
                }
                let st = ui.style_of(c);
                if st.layout.display == taffy::Display::None {
                    continue;
                }
                let mut within = ctx;
                if st.layer {
                    out.entry(ctx).or_default().push((st.z.unwrap_or(0), Item::Box(c)));
                    if st.context {
                        within = c;
                    }
                }
                let before = out.get(&within).map_or(0, |v| v.len());
                go(ui, c, within, out);
                if st.scroll.iter().any(|s| *s) {
                    if let Some(z) = out.get(&within).and_then(|v| v[before..].iter().map(|l| l.0).filter(|z| *z >= 0).max()) {
                        out.get_mut(&within).unwrap().push((z, Item::Bars(c)));
                    }
                }
            }
        }
        let mut lists = Lists::new();
        go(self, ROOT, ROOT, &mut lists);
        self.layers.contexts = lists.into_iter().map(|(ctx, mut v)| {
            v.sort_by_key(|l| l.0);
            let below = v.iter().take_while(|l| l.0 < 0).count();
            (ctx, (v.into_iter().map(|l| l.1).collect(), below))
        }).collect();
    }

    /// The part of the window in which a layer can be seen, in CSS pixels. Boxes that scroll or hide
    /// what sticks out only hold what is placed in them. Also the innermost such box with round corners.
    pub(crate) fn window_of(&self, id: u32) -> (Rect, Option<u32>) {
        let a = self.anchor(id);
        if a == NONE || a == ROOT {
            return (Rect { x: 0.0, y: 0.0, w: self.viewport.0, h: self.viewport.1 }, None);
        }
        let (mut r, mut round) = self.window_of(a);
        let st = self.style_of(a);
        if self.outer(a) != Outer::Inline && (st.clip[0] || st.clip[1]) {
            r = r.intersect(&self.inside_border(a));
            if st.radius.iter().any(|r| *r > 0.0) {
                round = Some(a);
            }
        }
        (r, round)
    }
    /// Everything a layer draws, as a place in the window.
    pub(crate) fn extent(&self, id: u32) -> Rect {
        let (x, y, k) = self.spot(id);
        let n = self.node(id);
        let m = (self.layers.reach + 4.0 + self.turned_out(id)) * k;
        let mut r = Rect { x: x - m, y: y - m, w: (n.rect.w + n.overflow[0]) * k + 2.0 * m, h: (n.rect.h + n.overflow[1]) * k + 2.0 * m };
        for i in self.layers.below(id).iter().chain(self.layers.above(id)) {
            if let Item::Box(c) = *i {
                r = r.join(&self.extent(c));
            }
        }
        r
    }
    pub(crate) fn inside_border(&self, id: u32) -> Rect {
        let (x, y, k) = self.spot(id);
        let (n, b) = (self.node(id).rect, self.style_of(id).border_width);
        Rect { x: x + b[3] * k, y: y + b[0] * k, w: (n.w - b[1] - b[3]) * k, h: (n.h - b[0] - b[2]) * k }
    }

    // ---- what is under a point ----

    /// Topmost node under a point.
    pub(crate) fn hit(&mut self, x: f32, y: f32) -> u32 {
        self.sort_layers();
        let r = self.node(ROOT).rect;
        self.hit_context(ROOT, x - r.x, y - r.y).unwrap_or(ROOT)
    }
    fn hit_layers(&self, items: &[Item], x: f32, y: f32) -> Option<u32> {
        items.iter().rev().find_map(|i| {
            let Item::Box(id) = *i else { return None };
            if !self.window_of(id).0.contains(x, y) {
                return None;
            }
            let (ox, oy, k) = self.spot(id);
            if k <= 0.0 {
                return None;
            }
            self.hit_context(id, (x - ox) / k, (y - oy) / k)
        })
    }
    /// `x` and `y` are measured from the corner of the box.
    fn hit_context(&self, id: u32, x: f32, y: f32) -> Option<u32> {
        if !self.layers.used {
            return self.hit_flow(id, x, y);
        }
        let (ox, oy, k) = self.spot(id);
        let (wx, wy) = (ox + x * k, oy + y * k);
        self.hit_layers(self.layers.above(id), wx, wy)
            .or_else(|| self.hit_flow(id, x, y).filter(|&h| h != id))
            .or_else(|| self.hit_layers(self.layers.below(id), wx, wy))
            .or_else(|| {
                let r = self.node(id).rect;
                (x >= 0.0 && y >= 0.0 && x < r.w && y < r.h && self.style_of(id).hits && self.style_of(id).visible).then_some(id)
            })
    }
    fn hit_flow(&self, id: u32, lx: f32, ly: f32) -> Option<u32> {
        let n = self.node(id);
        let st = self.style_of(id);
        if n.tag != Tag::Text && st.layout.display == taffy::Display::None {
            return None;
        }
        let inside = lx >= 0.0 && ly >= 0.0 && lx < n.rect.w && ly < n.rect.h;
        let clips = n.tag != Tag::Text && (st.clip[0] || st.clip[1]);
        if inside || !clips {
            let s = self.scroll_of(id);
            let (x, y) = (lx + s[0], ly + s[1]);
            for &c in self.flow(id).iter().rev() {
                let h = if c & RUN != 0 {
                    self.hit_run(c, x, y)
                } else {
                    let r = self.node(c).rect;
                    if self.is_layer(c) { None } else { self.hit_flow(c, x - r.x, y - r.y) }
                };
                if h.is_some() {
                    return h;
                }
            }
        }
        (inside && st.hits && st.visible).then_some(id)
    }
    pub(crate) fn is_layer(&self, id: u32) -> bool {
        self.layers.used && self.node(id).tag != Tag::Text && self.style_of(id).layer
    }

    fn hit_run(&self, id: u32, x: f32, y: f32) -> Option<u32> {
        let run = self.run(id)?;
        let (x, y) = (x - run.rect.x, y - run.rect.y);
        run.frags.iter().rev().find_map(|f| {
            if self.node(f.node).tag != Tag::Text && self.outer(f.node) == Outer::Piece {
                return if self.is_layer(f.node) { None } else { self.hit_flow(f.node, x - f.rect.x, y - f.rect.y) };
            }
            (f.rect.contains(x, y) && self.style_of(f.node).hits && self.style_of(f.node).visible).then_some(f.node)
        })
    }
}

fn ps_parent(ui: &Ui, id: u32) -> u32 {
    let p = ui.node(id).parent;
    if p == NONE { ROOT } else { p }
}
