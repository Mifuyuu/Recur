//! CSS transitions and animations. A node on the move has a style of its own, which is made again for
//! every frame. Where only its looks change, only its part of the window is drawn again.
use crate::dom::{Change, Rect, Ui, NONE};
use crate::inline::RUN;
use crate::style::{can_mix, differs, mix, Anim, Computed, Ease, Frame, Keyframes, Outer, Prop, Tag, Trans, PROPS};
use std::rc::Rc;

/// One property on its way.
struct Item {
    prop: Prop,
    from: Rc<Computed>,
    start: f64,
    time: f32,
    ease: Ease,
    /// Where it came from before it was turned around, and how much of the way back that is. Going
    /// back takes only as long as going there did (CSS Transitions, 3.1).
    back: Rc<Computed>,
    part: f32,
}
impl Item {
    fn at(&self, now: f64) -> f32 {
        if self.time <= 0.0 {
            return if now >= self.start { 1.0 } else { 0.0 };
        }
        self.ease.at((((now - self.start) / self.time as f64) as f32).clamp(0.0, 1.0))
    }
    fn done(&self, now: f64) -> bool {
        now >= self.start + self.time as f64
    }
}

/// A node that is moving, and where to.
pub(crate) struct Move {
    pub node: u32,
    to: Rc<Computed>,
    items: Vec<Item>,
}

/// One `animation` of a node.
struct Play {
    keys: &'static Keyframes,
    /// When it started. Not known until the first frame after it came.
    start: Option<f64>,
    /// How far it was when it was paused.
    held: Option<f64>,
    over: bool,
    /// What the node looks like in each part of the `@keyframes`.
    looks: Vec<Rc<Computed>>,
}

/// A node with animations. It stays here when they are over, so that they do not start again.
pub(crate) struct Alive {
    pub node: u32,
    /// The style without animations, while it differs from what is shown.
    base: Option<Rc<Computed>>,
    plays: Vec<Play>,
}

/// Milliseconds between two pictures: 60 in a second, as most screens show.
const FRAME: f64 = 1000.0 / 60.0;

/// How far an animation is, `t` milliseconds after its delay: the place between the first and the last
/// part, if it shows at all, and whether it is over.
fn place(a: &Anim, t: f64) -> (Option<f32>, bool) {
    let turned = |n: f64, f: f64| Some(if (a.turn & 1 != 0) ^ (a.turn & 2 != 0 && n % 2.0 >= 1.0) { 1.0 - f } else { f } as f32);
    let (time, times) = (a.time as f64, a.times as f64);
    let all = if time > 0.0 && times > 0.0 { time * times } else { 0.0 };
    if t < 0.0 {
        return (if a.fill & 1 != 0 { turned(0.0, 0.0) } else { None }, false);
    }
    if t >= all {
        let (n, f) = if times <= 0.0 { (0.0, 0.0) } else if times.is_infinite() || times.fract() == 0.0 { (times - 1.0, 1.0) } else { (times.floor(), times.fract()) };
        return (if a.fill & 2 != 0 { turned(if n.is_finite() { n } else { 0.0 }, f) } else { None }, true);
    }
    (turned((t / time).floor(), (t / time).fract()), false)
}

/// What an animation adds to a style. `base` is the style without it.
fn play(a: &Anim, looks: &[Rc<Computed>], base: &Computed, at: f32, out: &mut Computed) {
    for &p in a.keys.props {
        // Parts that say nothing about a property are not there for it; both ends always are.
        let has = |f: &(usize, &'static Frame)| f.1.props.contains(&p);
        let frames = || a.keys.frames.iter().enumerate();
        let before = frames().filter(|f| f.1.at <= at && has(f)).last();
        let after = frames().find(|f| f.1.at > at && has(f));
        let look = |f: Option<(usize, &'static Frame)>, end: f32| f.map_or((base, end, None), |(i, f)| (&*looks[i], f.at, f.ease));
        let ((x, from, ease), (y, to, _)) = (look(before, 0.0), look(after, 1.0));
        if after.is_none() && before.is_some_and(|f| f.1.at >= 1.0) {
            mix(p, x, x, 1.0, out);
            continue;
        }
        let t = if to > from { (at - from) / (to - from) } else { 1.0 };
        let t = ease.unwrap_or(a.ease).at(t);
        if can_mix(p, x, y) {
            mix(p, x, y, t, out);
        } else {
            let z = if t < 0.5 { x } else { y };
            mix(p, z, z, 1.0, out);
        }
    }
}

/// Whether boxes can change their size or place.
fn lays_out(p: Prop) -> bool {
    !matches!(p, Prop::Color | Prop::Background | Prop::BorderColor | Prop::Radius | Prop::Outline | Prop::Opacity | Prop::Transform | Prop::Shadow | Prop::Accent)
}

impl Ui {
    pub(crate) fn stop_moving(&mut self, id: u32) {
        self.moving.retain(|m| m.node != id);
    }
    pub(crate) fn stop_all(&mut self, id: u32) {
        self.stop_moving(id);
        self.alive.retain(|a| a.node != id);
    }

    /// What a node looks like without its animations.
    fn plain_style(&self, id: u32) -> &Computed {
        self.alive.iter().find(|a| a.node == id).and_then(|a| a.base.as_deref()).unwrap_or(self.style_of(id))
    }
    /// Frames are counted from now on if nothing else is moving.
    fn start_clock(&mut self) {
        if self.moving.is_empty() && !self.alive.iter().any(|a| a.plays.iter().any(|p| !p.over)) {
            self.moved_at = self.now;
        }
    }

    /// `c` is the style the rules ask for. Starts, turns or ends transitions towards it, and leaves in
    /// `c` what the node looks like right now. `known`: the node was on screen before.
    pub(crate) fn set_moving(&mut self, id: u32, c: &mut Computed, known: bool) {
        let at = self.moving.iter().position(|m| m.node == id);
        let none = |c: &Computed| c.layout.display == taffy::Display::None;
        if !known || none(c) || none(self.style_of(id)) {
            if at.is_some() {
                self.stop_moving(id);
            }
            return;
        }
        let now = self.now;
        // Most changes have nothing to do with this node.
        let old = match at { Some(i) => self.moving[i].to.clone(), None if c.transitions.is_empty() || *self.plain_style(id) == *c => return, None => Rc::new(self.plain_style(id).clone()) };
        let mut items = at.map_or(Vec::new(), |i| std::mem::take(&mut self.moving[i].items));
        let mut seen: Option<Rc<Computed>> = None;
        for p in PROPS {
            if !differs(p, &old, c) {
                continue;
            }
            let was = items.iter().position(|i| i.prop == p).map(|i| items.swap_remove(i));
            // The last entry that names the property counts.
            let Some(t) = c.transitions.iter().rev().find(|t| t.prop == p || t.prop == Prop::All) else { continue };
            let Trans { mut time, delay, ease, .. } = *t;
            if time + delay <= 0.0 {
                continue;
            }
            let from = seen.get_or_insert_with(|| Rc::new(self.plain_style(id).clone())).clone();
            if !can_mix(p, &from, c) || !differs(p, &from, c) {
                continue;
            }
            let (mut back, mut part, mut delay) = (from.clone(), 1.0, delay);
            if let Some(w) = was.filter(|w| !w.done(now) && !differs(p, &w.back, c)) {
                part = (w.at(now) * w.part + 1.0 - w.part).abs().clamp(0.0, 1.0);
                time *= part;
                if delay < 0.0 { delay *= part }
                back = old.clone();
            }
            items.push(Item { prop: p, from, start: now + delay as f64, time, ease, back, part });
        }
        items.retain(|i| !i.done(now));
        if items.is_empty() {
            if at.is_some() {
                self.stop_moving(id);
            }
            return;
        }
        let to = Rc::new(c.clone());
        for i in &items {
            mix(i.prop, &i.from, &to, i.at(now), c);
        }
        c.own = self.node(id).serial;
        c.settle_layer(&to);
        self.start_clock();
        let m = Move { node: id, to, items };
        match self.moving.iter_mut().find(|m| m.node == id) {
            Some(x) => *x = m,
            None => self.moving.push(m),
        }
    }

    /// Starts, keeps or ends the animations that `c` asks for, and adds to `c` what they do right now.
    pub(crate) fn set_alive(&mut self, id: u32, c: &mut Computed) {
        let at = self.alive.iter().position(|a| a.node == id);
        if c.animations.is_empty() || c.layout.display == taffy::Display::None {
            if let Some(i) = at {
                self.alive.swap_remove(i);
            }
            return;
        }
        self.start_clock();
        let mut old = at.map_or(Vec::new(), |i| self.alive.swap_remove(i).plays);
        let plays = c.animations.iter().map(|a| {
            let looks = a.keys.frames.iter().map(|f| Rc::new(self.ask_style(id, Some(f.decls)))).collect();
            let mut p = match old.iter().position(|p| std::ptr::eq(p.keys, a.keys)) {
                Some(i) => Play { looks, ..old.remove(i) },
                None => Play { keys: a.keys, start: None, held: None, over: false, looks },
            };
            match (a.paused, p.held, p.start) {
                (true, None, start) => p.held = Some(start.map_or(0.0, |s| self.moved_at - s)),
                (false, Some(t), _) => (p.start, p.held) = (Some(self.moved_at - t), None),
                _ => {}
            }
            p
        }).collect();
        let mut a = Alive { node: id, base: None, plays };
        self.liven(&mut a, c);
        self.alive.push(a);
    }

    /// Adds what the animations of a node do right now to its style.
    fn liven(&self, a: &mut Alive, c: &mut Computed) {
        // People who asked their system for less movement only see how things end.
        let calm = self.calm;
        let base = Rc::new(c.clone());
        let mut shown = false;
        for (s, p) in base.animations.iter().zip(&mut a.plays) {
            let t = p.held.unwrap_or(p.start.map_or(0.0, |s| self.moved_at - s));
            let (at, over) = if calm { (if s.times.is_finite() && s.fill & 2 != 0 { place(s, f64::INFINITY).0 } else { None }, true) } else { place(s, t - s.delay as f64) };
            p.over = over;
            if let Some(at) = at {
                play(s, &p.looks, &base, at, c);
            }
            if at.is_some() || !over {
                shown = true;
                // It lies where it will lie all the time, so that nothing jumps on the way.
                p.looks.iter().for_each(|l| c.settle_layer(l));
            }
        }
        let going = a.plays.iter().any(|p| !p.over);
        if going || self.moving.iter().any(|m| m.node == a.node) {
            c.own = self.node(a.node).serial;
        }
        a.base = shown.then_some(base);
        if !going {
            // What is over needs nothing any more. A new style works all of it out again.
            a.plays.iter_mut().for_each(|p| p.looks = Vec::new());
        }
    }

    /// Whether a node or something around it has `display: none`.
    fn is_gone(&self, mut id: u32) -> bool {
        while id != NONE {
            if self.style_of(id).layout.display == taffy::Display::None {
                return true;
            }
            id = self.node(id).parent;
        }
        false
    }

    /// Moves everything on to the time `now`. Returns whether anything looks different.
    pub(crate) fn move_on(&mut self) -> bool {
        // Every event brings us here. More pictures than the screen shows would only cost time.
        if self.moving.is_empty() && self.alive.is_empty() || self.now < self.moved_at + FRAME - 1.0 {
            return false;
        }
        let mut nodes: Vec<(usize, u32)> = self.moving.iter().map(|m| (0, m.node)).collect();
        for i in 0..self.alive.len() {
            let id = self.alive[i].node;
            if self.is_gone(id) {
                // It starts over when it comes back.
                for p in &mut self.alive[i].plays {
                    (p.start, p.held, p.over) = (None, p.held.map(|_| 0.0), false);
                }
                continue;
            }
            let now = self.now;
            let mut busy = false;
            for p in self.alive[i].plays.iter_mut().filter(|p| !p.over && p.held.is_none()) {
                p.start.get_or_insert(now);
                busy = true;
            }
            if busy && !self.moving.iter().any(|m| m.node == id) {
                nodes.push((0, id));
            }
        }
        if nodes.is_empty() {
            return false;
        }
        self.moved_at = self.now;
        let left = std::mem::take(&mut self.left_styles);
        self.spare_styles.extend(left);
        // Parents first, because children take over colours and the like.
        nodes.iter_mut().for_each(|n| n.0 = self.chain(n.1).len());
        nodes.sort_unstable();
        let mut new = false;
        for (_, id) in nodes {
            new |= self.advance(id);
        }
        new
    }

    /// The next frame of one node.
    fn advance(&mut self, id: u32) -> bool {
        let now = self.now;
        let mut c = match self.moving.iter().position(|m| m.node == id) {
            Some(i) => {
                self.moving[i].items.retain(|x| !x.done(now));
                let m = &self.moving[i];
                let mut c = (*m.to).clone();
                if m.items.is_empty() {
                    self.moving.swap_remove(i);
                } else {
                    m.items.iter().for_each(|x| mix(x.prop, &x.from, &m.to, x.at(now), &mut c));
                    c.own = self.node(id).serial;
                    c.settle_layer(&m.to);
                }
                c
            }
            None => self.plain_style(id).clone(),
        };
        if let Some(i) = self.alive.iter().position(|a| a.node == id) {
            let mut a = self.alive.swap_remove(i);
            if a.plays.iter().any(|p| p.looks.is_empty()) {
                // Everything was over, and now starts again or changes underneath.
                self.alive.push(a);
                c.own = 0;
                self.set_alive(id, &mut c);
            } else {
                c.own = 0;
                self.liven(&mut a, &mut c);
                self.alive.push(a);
            }
        }

        let whole = std::mem::take(&mut self.needs_paint) || self.needs_layout || self.outer(id) == Outer::Inline;
        let before = if whole { None } else { Some(self.drawn(id)) };
        let change = self.put_style(id, c);
        if change == Change::Nothing {
            self.needs_paint |= whole;
            return false;
        }
        for i in 0..self.node(id).children.len() {
            let c = self.node(id).children[i];
            if change == Change::Inherited || self.node(c).tag == Tag::Text {
                self.restyle_tree(c, false);
            }
        }
        match before {
            Some(b) if !self.needs_layout => {
                self.needs_paint = false;
                for r in [b, self.drawn(id)] {
                    if !r.is_empty() {
                        self.part = Some(self.part.map_or(r, |p| p.join(&r)));
                    }
                }
            }
            _ => self.needs_paint = true,
        }
        true
    }

    /// When the next frame is due.
    pub(crate) fn next_move(&mut self) -> Option<f64> {
        let mut first = self.moving.iter().flat_map(|m| &m.items).map(|i| i.start).reduce(f64::min);
        for i in 0..self.alive.len() {
            let a = &self.alive[i];
            if a.plays.iter().all(|p| p.over || p.held.is_some()) || self.is_gone(a.node) {
                continue;
            }
            let style = self.plain_style(a.node);
            let (mut next, mut end) = (f64::INFINITY, f64::INFINITY);
            let fresh = a.plays.iter().any(|p| p.start.is_none() && p.held.is_none());
            for (s, p) in style.animations.iter().zip(&a.plays).filter(|(_, p)| !p.over && p.held.is_none()) {
                let start = p.start.unwrap_or(self.moved_at) + s.delay as f64;
                next = next.min(if p.start.is_none() { self.moved_at } else { start });
                end = end.min(start + s.time as f64 * s.times as f64);
            }
            // What nobody can see does not have to move, unless it pushes other things around. It is
            // brought up to date as soon as anything else happens, and when it ends.
            let pushes = a.plays.iter().any(|p| p.keys.props.iter().any(|p| lays_out(*p)));
            if !fresh && (self.asleep || !pushes && next <= self.moved_at && !self.comes_by(a)) {
                next = end;
            }
            if next.is_finite() {
                first = Some(first.map_or(next, |f| f.min(next)));
            }
        }
        Some(first?.max(self.moved_at + FRAME))
    }

    /// Whether a node is in sight, or its animations bring it there.
    fn comes_by(&self, a: &Alive) -> bool {
        let id = a.node;
        if !a.plays.iter().any(|p| p.keys.props.contains(&Prop::Transform)) || self.outer(id) == Outer::Inline {
            return !self.drawn(id).is_empty();
        }
        let (n, at) = (self.node(id), self.still_spot(id));
        let m = self.layers.reach + self.layers.letters + self.style_of(id).shift.turn.abs().min(1.0) * n.rect.w.max(n.rect.h);
        let mut way: Option<Rect> = None;
        for l in a.plays.iter().flat_map(|p| &p.looks).chain(&a.base) {
            let (x, y, k) = self.shifted_by(id, &l.shift, at);
            let r = Rect { x: x - m * k, y: y - m * k, w: (n.rect.w + n.overflow[0] + 2.0 * m) * k, h: (n.rect.h + n.overflow[1] + 2.0 * m) * k };
            way = Some(way.map_or(r, |w| w.join(&r)));
        }
        way.is_some_and(|w| !w.intersect(&self.window_of(id).0).is_empty())
    }

    // ---- which part of the window something takes up ----

    /// Where a node and everything in it can leave pixels, in CSS pixels of the window.
    pub(crate) fn drawn(&self, id: u32) -> Rect {
        let mut all = Rect::default();
        self.add_drawn(id, &mut all);
        all
    }
    fn add_drawn(&self, id: u32, all: &mut Rect) {
        let (x, y, k) = self.spot(id);
        self.walk_drawn(id, x, y, k, &self.window_of(id).0, all);
    }
    fn walk_drawn(&self, id: u32, x: f32, y: f32, k: f32, seen: &Rect, all: &mut Rect) {
        let mut add = |r: Rect, m: f32| {
            let r = Rect { x: x + (r.x - m) * k, y: y + (r.y - m) * k, w: (r.w + 2.0 * m) * k, h: (r.h + 2.0 * m) * k }.intersect(seen);
            if !r.is_empty() {
                *all = if all.is_empty() { r } else { all.join(&r) };
            }
        };
        let n = self.node(id);
        let st = self.style_of(id);
        if n.tag == Tag::Text {
            // Letters may reach a little outside their line.
            return add(Rect { x: 0.0, y: 0.0, w: n.rect.w.max(n.text_width[st.text.white_space.wraps() as usize]), h: n.rect.h }, st.text.size);
        }
        if st.layout.display == taffy::Display::None {
            return;
        }
        // A box that shows nothing of itself takes up only what the picture in it does.
        let bare = n.tag == Tag::Svg && st.background >> 24 == 0 && st.gradients.is_empty() && st.shadows.is_empty() && st.border_width == [0.0; 4] && st.outline.0 <= 0.0;
        let turned = if bare { self.turned_by(id) } else { self.turned_out(id) };
        add(Rect { x: 0.0, y: 0.0, w: n.rect.w, h: n.rect.h }, st.reach() + 1.0 + turned);
        let inner = if st.clip[0] || st.clip[1] {
            let b = st.border_width;
            seen.intersect(&Rect { x: x + b[3] * k, y: y + b[0] * k, w: (n.rect.w - b[1] - b[3]) * k, h: (n.rect.h - b[0] - b[2]) * k })
        } else {
            *seen
        };
        if inner.is_empty() {
            return;
        }
        let s = self.scroll_of(id);
        let to = |r: &Rect| (x + (r.x - s[0]) * k, y + (r.y - s[1]) * k);
        for &c in self.flow(id) {
            if c & RUN != 0 {
                let Some(run) = self.run(c) else { continue };
                let (rx, ry) = to(&run.rect);
                for f in &run.frags {
                    let (fx, fy) = (rx + f.rect.x * k, ry + f.rect.y * k);
                    if self.node(f.node).tag != Tag::Text && self.outer(f.node) == Outer::Piece {
                        if self.is_layer(f.node) { self.add_drawn(f.node, all) } else { self.walk_drawn(f.node, fx, fy, k, &inner, all) }
                        continue;
                    }
                    let st = self.style_of(f.node);
                    let m = (st.reach() + st.text.size) * k;
                    let r = Rect { x: fx - m, y: fy - m, w: f.rect.w * k + 2.0 * m, h: f.rect.h * k + 2.0 * m }.intersect(&inner);
                    if !r.is_empty() {
                        *all = if all.is_empty() { r } else { all.join(&r) };
                    }
                }
            } else if self.is_layer(c) {
                self.add_drawn(c, all);
            } else {
                let (cx, cy) = to(&self.node(c).rect);
                self.walk_drawn(c, cx, cy, k, &inner, all);
            }
        }
    }
    /// How far a turned picture reaches out of its box, on the shorter side. Below 0 if it stays that
    /// far away from the edge, however it is turned.
    fn turned_by(&self, id: u32) -> f32 {
        let (st, r) = (self.style_of(id), self.node(id).rect);
        if st.shift.turn == 0.0 {
            return 0.0;
        }
        let mut far = r.w.hypot(r.h) / 2.0;
        if let Some(d) = self.more_of(id).and_then(|m| m.image).and_then(|p| p.drawing) {
            let i = self.field_inside(id);
            let off = (i.x + i.w / 2.0 - r.w / 2.0).hypot(i.y + i.h / 2.0 - r.h / 2.0);
            far = far.min(off + d.reach() * (i.w / d.view[2]).min(i.h / d.view[3]));
        }
        far - r.w.min(r.h) / 2.0
    }
    pub(crate) fn turned_out(&self, id: u32) -> f32 {
        self.turned_by(id).max(0.0)
    }
}
