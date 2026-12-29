//! Selecting text on the page with the pointer, and copying it.
use crate::dom::{Rect, Ui, ROOT};
use crate::store::Store;
use crate::style::{Outer, Select, Tag, TextAlign};
use crate::text::{word_starts, Shaped};
use std::cmp::Ordering;
use std::ops::Range;
use std::rc::Rc;

/// A place in a text: the node and a byte in it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct At {
    pub node: u32,
    pub byte: usize,
}

/// What is selected: where it began, and where it ends for now.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Picked {
    pub anchor: At,
    pub focus: At,
}

/// One line of a text on screen.
struct Row {
    /// In window coordinates.
    rect: Rect,
    from: u32,
    to: u32,
}
struct Rows {
    list: Vec<Row>,
    /// Scale, and bytes left out at the front.
    k: f32,
    lead: usize,
    shaped: Rc<Shaped>,
}

impl Ui {
    /// Whether text here may be selected.
    pub(crate) fn may_pick(&self, id: u32) -> bool {
        let s = self.style_of(id);
        s.visible && s.select != Select::None
    }

    /// The box that the lines around a text belong to.
    fn block_of(&self, id: u32) -> u32 {
        let mut p = self.node(id).parent;
        while p != ROOT && self.outer(p) == Outer::Inline {
            p = self.node(p).parent;
        }
        p
    }

    fn rows(&mut self, id: u32) -> Rows {
        let ts = self.style_of(id).text;
        let text = self.node(id).text.clone();
        let block = self.block_of(id);
        let (bx, by, k) = self.spot(block);
        let s = self.scroll_of(block);
        let (bx, by) = (bx - s[0] * k, by - s[1] * k);
        let place = |r: Rect| Rect { x: bx + r.x * k, y: by + r.y * k, w: r.w * k, h: r.h * k };
        let mut list = Vec::new();
        for run in self.more_of(block).map_or(&[][..], |m| &m.runs) {
            for f in run.frags.iter().filter(|f| f.node == id) {
                list.push(Row { rect: place(Rect { x: run.rect.x + f.rect.x, y: run.rect.y + f.rect.y, ..f.rect }), from: f.a, to: f.b });
            }
        }
        if !list.is_empty() {
            let shown = crate::style::apply_text_transform(&text, ts.transform);
            return Rows { list, k, lead: 0, shaped: self.fonts.shape(&shown, &ts) };
        }
        let lead = if ts.white_space.preserves_spaces() { 0 } else { text.len() - text.trim_start_matches(' ').len() };
        let shown = crate::text::display_text(&text, &ts);
        let shaped = self.fonts.shape(&shown, &ts);
        let r = self.node(id).rect;
        let line = self.fonts.line_metrics(&ts).1;
        for (i, l) in shaped.lines(r.w, !ts.white_space.wraps(), ts.cut).into_iter().enumerate() {
            let left = match ts.align { TextAlign::Left => 0.0, TextAlign::Center => ((r.w - l.width) / 2.0).max(0.0), TextAlign::Right => (r.w - l.width).max(0.0) };
            list.push(Row { rect: place(Rect { x: r.x + left, y: r.y + line * i as f32, w: l.width, h: line }), from: l.start, to: l.end });
        }
        Rows { list, k, lead, shaped }
    }

    /// Every text in a subtree that can be seen, with its box in the window.
    fn seen_texts(&self, id: u32, out: &mut Vec<(u32, Rect)>) {
        let window = Rect { x: 0.0, y: 0.0, w: self.viewport.0, h: self.viewport.1 };
        let n = self.node(id);
        if self.is_hidden(id) || !self.may_pick(id) && n.children.iter().all(|&c| self.node(c).tag == Tag::Text) {
            return;
        }
        let (x, y, k) = self.spot(id);
        if id != ROOT && !self.is_layer(id) && !self.layers.used {
            let r = Rect { x, y, w: (n.rect.w + n.overflow[0]) * k, h: (n.rect.h + n.overflow[1]) * k };
            if r.y > window.h || r.y + r.h < 0.0 {
                return;
            }
        }
        for &c in &n.children {
            if self.node(c).tag != Tag::Text {
                self.seen_texts(c, out);
            } else if self.may_pick(c) && !self.node(c).text.trim().is_empty() {
                let b = self.seen_box(c).intersect(&window).intersect(&self.window_of(c).0);
                if !b.is_empty() {
                    out.push((c, b));
                }
            }
        }
    }

    /// The place in the text nearest to a point, looking first at what is close to `from` in the tree.
    pub(crate) fn text_near(&mut self, from: u32, x: f32, y: f32) -> Option<At> {
        let far = |r: &Rect| ((r.y - y).max(y - r.y - r.h).max(0.0), (r.x - x).max(x - r.x - r.w).max(0.0));
        let less = |a: &(f32, f32), b: &(f32, f32)| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1));
        let mut id = if self.node(from).tag == Tag::Text { self.node(from).parent } else { from };
        let node = loop {
            let mut all = Vec::new();
            self.seen_texts(id, &mut all);
            if let Some((n, _)) = all.iter().min_by(|a, b| less(&far(&a.1), &far(&b.1))) {
                break *n;
            }
            if id == ROOT {
                return None;
            }
            id = self.node(id).parent;
        };
        let rows = self.rows(node);
        let row = rows.list.iter().min_by(|a, b| less(&far(&a.rect), &far(&b.rect)))?;
        let (s, mut at) = (&rows.shaped, (x - row.rect.x) / rows.k);
        let mut g = row.from;
        while g < row.to {
            let next = s.next_letter(g, row.to);
            let w = s.advance(g, next);
            if at < w / 2.0 {
                break;
            }
            at -= w;
            g = next;
        }
        Some(At { node, byte: rows.lead + s.clusters.get(g as usize).map_or(self.node(node).text.trim_end_matches(' ').len().saturating_sub(rows.lead), |c| *c as usize) })
    }

    /// Reading order of two nodes.
    pub(crate) fn order(&self, a: u32, b: u32) -> Ordering {
        if a == b {
            return Ordering::Equal;
        }
        let (mut x, mut y) = (self.chain(a), self.chain(b));
        x.reverse();
        y.reverse();
        let i = x.iter().zip(&y).take_while(|(a, b)| a == b).count();
        match (x.get(i), y.get(i)) {
            (Some(p), Some(q)) => {
                let kids = &self.node(x[i - 1]).children;
                // Whichever comes first among their siblings.
                if kids.iter().find(|c| *c == p || *c == q) == Some(p) { Ordering::Less } else { Ordering::Greater }
            }
            (None, _) => Ordering::Less,
            _ => Ordering::Greater,
        }
    }

    /// The two ends in reading order. None if nothing is selected.
    pub(crate) fn picked_ends(&self) -> Option<(At, At)> {
        let p = self.picked?;
        let (a, b) = (p.anchor, p.focus);
        let o = self.order(a.node, b.node).then(a.byte.cmp(&b.byte));
        match o { Ordering::Equal => None, Ordering::Less => Some((a, b)), Ordering::Greater => Some((b, a)) }
    }

    /// The selected part of one text, given the ends in order.
    pub(crate) fn picked_in(&self, id: u32, (a, b): (At, At)) -> Option<Range<usize>> {
        if !self.may_pick(id) {
            return None;
        }
        let text = &self.node(id).text;
        let start = match self.order(id, a.node) { Ordering::Less => return None, Ordering::Equal => a.byte, _ => 0 };
        let end = match self.order(id, b.node) { Ordering::Greater => return None, Ordering::Equal => b.byte, _ => text.len() };
        // The text may have changed since.
        let fit = |mut i: usize| {
            i = i.min(text.len());
            while !text.is_char_boundary(i) {
                i -= 1;
            }
            i
        };
        let r = fit(start)..fit(end);
        (!r.is_empty()).then_some(r)
    }

    pub(crate) fn pick(&mut self, anchor: At, focus: At) {
        let p = Some(Picked { anchor, focus });
        if self.picked != p {
            self.picked = p;
            self.needs_paint = true;
        }
    }
    pub(crate) fn unpick(&mut self) {
        if self.picked.take().is_some() {
            self.needs_paint = true;
        }
    }

    /// The word around a place.
    pub(crate) fn word_near(&self, at: At) -> (At, At) {
        let text = &self.node(at.node).text;
        let starts = word_starts(text);
        let i = starts.partition_point(|&i| i <= at.byte).max(1);
        // Behind the last letter: the word before it.
        (At { node: at.node, byte: starts.get(i - 1).copied().unwrap_or(0) }, At { node: at.node, byte: starts.get(i).copied().unwrap_or(text.len()) })
    }

    fn ends_of(&self, id: u32) -> Option<(At, At)> {
        fn edge(ui: &Ui, id: u32, back: bool) -> Option<u32> {
            let n = ui.node(id);
            if ui.is_hidden(id) || !ui.may_pick(id) && n.children.is_empty() {
                return None;
            }
            if n.tag == Tag::Text {
                return (!n.text.trim().is_empty()).then_some(id);
            }
            let f = |c: &u32| edge(ui, *c, back);
            if back { n.children.iter().rev().find_map(f) } else { n.children.iter().find_map(f) }
        }
        let (a, b) = (edge(self, id, false)?, edge(self, id, true)?);
        Some((At { node: a, byte: 0 }, At { node: b, byte: self.node(b).text.len() }))
    }
    /// All text in the box around a place, for a triple click.
    pub(crate) fn block_near(&self, at: At) -> (At, At) {
        self.ends_of(self.block_of(at.node)).unwrap_or((at, at))
    }
    pub(crate) fn pick_all(&mut self) {
        if let Some((a, b)) = self.ends_of(ROOT) {
            self.pick(a, b);
        }
    }

    /// What copying takes along: blocks stand on lines of their own.
    pub(crate) fn picked_text(&mut self, store: &mut Store) -> String {
        struct Out {
            s: String,
            line: bool,
        }
        fn go(ui: &mut Ui, store: &mut Store, id: u32, ends: (At, At), out: &mut Out) {
            let n = ui.node(id);
            if n.tag == Tag::Text {
                if let Some(r) = ui.picked_in(id, ends) {
                    let mut t = &n.text[r];
                    if out.line || out.s.is_empty() || out.s.ends_with(['\n', ' ']) {
                        t = t.trim_start_matches(' ');
                    }
                    if t.is_empty() {
                        return;
                    }
                    if std::mem::take(&mut out.line) && !out.s.is_empty() {
                        out.s.truncate(out.s.trim_end_matches(' ').len());
                        out.s.push('\n');
                    }
                    out.s.push_str(t);
                }
                return;
            }
            if ui.is_hidden(id) || n.tag.is_edit() || ui.order(id, ends.1.node) == Ordering::Greater {
                return;
            }
            let block = n.tag == Tag::Br || !ui.in_line(id);
            out.line |= block;
            // Rows of a long list that do not exist right now are made for a moment, a few at a time.
            let have = ui.made_rows(id);
            let mut last = None;
            for i in &have {
                let kids = ui.nodes_of_rows(id, &(*i..*i + 1));
                if let (Some(from), Some(&k)) = (last, kids.first()) {
                    let hidden: Range<usize> = from + 1..*i;
                    if !hidden.is_empty() && ui.order(ends.0.node, k) == Ordering::Less && ui.order(ends.1.node, k) != Ordering::Less {
                        for at in hidden.clone().step_by(200) {
                            let some = at..(at + 200).min(hidden.end);
                            ui.show_rows(store, id, have.iter().copied().chain(some.clone()).collect());
                            for c in ui.nodes_of_rows(id, &some) {
                                go(ui, store, c, ends, out);
                            }
                        }
                        ui.show_rows(store, id, have.clone());
                    }
                }
                last = Some(*i);
                kids.into_iter().for_each(|c| go(ui, store, c, ends, out));
            }
            if have.is_empty() {
                ui.node(id).children.clone().into_iter().for_each(|c| go(ui, store, c, ends, out));
            }
            out.line |= block;
        }
        let Some(ends) = self.picked_ends() else { return String::new() };
        let mut out = Out { s: String::new(), line: false };
        // Start at the smallest box that holds both ends.
        let (a, b) = (self.chain(ends.0.node), self.chain(ends.1.node));
        let top = a.into_iter().find(|i| b.contains(i)).unwrap_or(ROOT);
        go(self, store, top, ends, &mut out);
        out.s.truncate(out.s.trim_end_matches(' ').len());
        out.s
    }

    /// The box that scrolls under a selection being made.
    pub(crate) fn scroller_of(&self, id: u32) -> u32 {
        self.nearest(id, |i| i != ROOT && self.scroll_range(i)[1] > 0.0).unwrap_or(ROOT)
    }

    /// The part of a line of text that is selected: from and to, in pixels from its first glyph.
    pub(crate) fn picked_part(&self, id: u32, ends: (At, At), s: &Shaped, lead: usize, from: u32, to: u32) -> Option<(f32, f32)> {
        let r = self.picked_in(id, ends)?;
        let g = |b: usize| s.glyph_at(b.saturating_sub(lead)).clamp(from, to);
        let (a, b) = (g(r.start), g(r.end));
        (a < b).then(|| (s.advance(from, a), s.advance(from, b)))
    }
}

