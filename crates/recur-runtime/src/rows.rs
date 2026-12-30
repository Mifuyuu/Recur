//! `<VirtualList>`: a list of any length of which only the rows near the screen exist. The others are
//! known by nothing but their height, which is guessed from the rows that have been seen.
use crate::dom::{Cx, Rect, Ui, NONE};
use crate::layout::{px_of, row_input};
use crate::store::{Store, Task};
use crate::style::Tag;
use std::cmp::Ordering;
use std::rc::Rc;
use taffy::prelude::*;
use taffy::{compute_leaf_layout, LayoutInput, LayoutOutput, LayoutPartialTree, OofPositioningArea, RunMode};

/// The key of a row.
pub type RowKey = Rc<dyn Fn(&mut Store, usize) -> u64>;
/// Draws a row.
pub type RowFn = Rc<dyn Fn(&mut Cx, usize)>;

/// Rows made beyond what is seen, on either side, when new ones are needed.
const SPARE: usize = 4;
/// Never more rows at once than this, whatever their height.
const MOST: usize = 400;

#[derive(Clone, Copy, Debug)]
struct Made {
    index: usize,
    key: u64,
    /// How many children of the list belong to it.
    nodes: usize,
}

/// A row with another height than most.
#[derive(Clone, Copy, Debug)]
struct Odd {
    index: u32,
    height: f32,
    key: u32,
}

pub(crate) struct Rows {
    /// Names the list in the store, and in the path of its rows.
    pub path: u64,
    n: usize,
    /// Which list of data this shows. The same one needs no second look.
    data: usize,
    key: RowKey,
    row: RowFn,
    made: Vec<Made>,
    want: Vec<usize>,
    usual: Option<f32>,
    /// Sorted by index.
    odd: Vec<Odd>,
    /// Width for which heights were measured.
    width: f32,
    /// The first row in view. When heights above it turn out different, it stays where it is.
    anchor: usize,
    /// How far it would have moved since the last look.
    shift: f32,
    /// Extra rows for walking on with Tab, or for copying.
    pub extra: Vec<usize>,
    /// Active context values when the list rendered, empty when no context provider is used.
    contexts: Vec<(u32, Rc<dyn std::any::Any>)>,
}

impl Rows {
    fn usual(&self) -> f32 {
        self.usual.unwrap_or(24.0).max(1.0)
    }
    /// Tops of rows, which have to come in rising order.
    fn tops(&self, rows: impl Iterator<Item = usize>) -> Vec<f32> {
        let (u, mut k, mut extra) = (self.usual() as f64, 0, 0.0f64);
        rows.map(|i| {
            while let Some(o) = self.odd.get(k).filter(|o| (o.index as usize) < i) {
                extra += o.height as f64 - u;
                k += 1;
            }
            (i as f64 * u + extra) as f32
        }).collect()
    }
    fn top(&self, i: usize) -> f32 {
        self.tops(std::iter::once(i))[0]
    }
    /// The place of the `nth` element that exists among those of all rows, and how many that would be.
    // shortcut: takes every row to be as many elements as this one, count them per row if rows ever differ
    pub fn position(&self, nth: usize) -> Option<(usize, usize)> {
        let mut left = nth.checked_sub(1)?;
        for m in &self.made {
            if left < m.nodes {
                return Some((m.index * m.nodes + left + 1, self.n * m.nodes));
            }
            left -= m.nodes;
        }
        None
    }
    pub fn height(&self) -> f32 {
        self.top(self.n)
    }
    /// The row at a height.
    fn at(&self, y: f32) -> usize {
        let (u, y) = (self.usual() as f64, y as f64);
        let (mut from, mut top) = (0usize, 0.0f64);
        for o in &self.odd {
            let start = top + (o.index as usize - from) as f64 * u;
            if y < start {
                break;
            }
            if y < start + o.height as f64 {
                return o.index as usize;
            }
            top = start + o.height as f64;
            from = o.index as usize + 1;
        }
        (from + ((y - top).max(0.0) / u) as usize).min(self.n.saturating_sub(1))
    }

    /// The data changed: finds the rows again by their keys, so that what is in view, has the focus or
    /// was measured keeps its place.
    fn follow(&mut self, store: &mut Store, n: usize, key: &RowKey, keep: &[u64]) {
        let old = self.made.clone();
        let before = self.top(self.anchor);
        let is = |store: &mut Store, i: isize, k: u64| i >= 0 && (i as usize) < n && key(store, i as usize) == k;
        // Rows usually move together. Look close by first, then everywhere.
        let mut moved: Option<(usize, isize)> = None;
        let mut sorted: Vec<&Made> = old.iter().collect();
        sorted.sort_by_key(|m| (m.index as isize - self.anchor as isize).unsigned_abs());
        for m in sorted.iter().filter(|m| m.index >= self.anchor).take(3) {
            let near = (0..64isize).flat_map(|d| [d, -d]).find(|d| is(store, m.index as isize + d, m.key));
            if let Some(d) = near.or_else(|| (0..n).find(|&i| key(store, i) == m.key).map(|i| i as isize - m.index as isize)) {
                moved = Some((m.index, d));
                break;
            }
        }
        let d = moved.map_or(0, |m| m.1);
        self.want = old.iter().filter_map(|m| [m.index as isize + d, m.index as isize].into_iter().find(|&i| is(store, i, m.key))).map(|i| i as usize).collect();
        let mut lost: Vec<u64> = keep.iter().copied().filter(|k| !old.iter().any(|m| m.key == *k && (is(store, m.index as isize + d, *k) || is(store, m.index as isize, *k)))).collect();
        if !lost.is_empty() {
            for i in 0..n {
                let k = key(store, i);
                if let Some(p) = lost.iter().position(|l| *l == k) {
                    lost.swap_remove(p);
                    self.want.push(i);
                    if lost.is_empty() {
                        break;
                    }
                }
            }
        }
        let mut odd: Vec<Odd> = self.odd.iter().filter_map(|o| {
            let i = [o.index as isize + d, o.index as isize].into_iter().find(|&i| i >= 0 && (i as usize) < n && key(store, i as usize) as u32 == o.key)?;
            Some(Odd { index: i as u32, ..*o })
        }).collect();
        odd.sort_unstable_by_key(|o| o.index);
        odd.dedup_by_key(|o| o.index);
        self.odd = odd;
        self.n = n;
        if let Some((_, d)) = moved {
            self.anchor = (self.anchor as isize + d).clamp(0, n as isize) as usize;
            self.shift += self.top(self.anchor) - before;
        } else {
            self.anchor = self.anchor.min(n.saturating_sub(1));
        }
    }
}

impl Cx<'_> {
    /// The rows of the `<VirtualList>` that was opened last. `data` tells one list of data from another.
    pub fn list_rows(&mut self, n: usize, data: usize, key: RowKey, row: RowFn) {
        if self.store.in_row() {
            // Inside a row of another such list all rows exist, because that row is measured whole.
            (0..n).for_each(|i| row(self, i));
            return;
        }
        let id = self.here();
        let path = self.path_now();
        let mut r = match self.ui.more(id).rows.take() {
            Some(r) => r,
            None => {
                self.ui.lists.push(id);
                Box::new(Rows {
                    path, n, data, key: key.clone(), row: row.clone(), made: Vec::new(), want: (0..n.min(16)).collect(), usual: None, odd: Vec::new(), width: 0.0, anchor: 0, shift: 0.0, extra: Vec::new(), contexts: Vec::new(),
                })
            }
        };
        if r.data != data || r.n != n {
            // The rows that exist may stay the same ones and still stand somewhere else.
            self.ui.invalidate(id);
            let keep = self.kept_rows(id, &r);
            r.follow(self.store, n, &key, &keep);
            let missing = self.store.parked(path);
            if !missing.is_empty() {
                let mut left = missing;
                for i in 0..n {
                    if left.is_empty() {
                        break;
                    }
                    let k = key(self.store, i);
                    left.retain(|l| *l != k);
                }
                self.store.forget_rows(path, &left);
            }
        }
        (r.data, r.key, r.row, r.path) = (data, key, row, path);
        r.contexts = self.contexts.clone();
        if r.want.is_empty() {
            r.want = (r.anchor..n.min(r.anchor + 16)).collect();
        }
        self.store.saw_list(path);
        self.make_rows(&mut r);
        self.ui.more(id).rows = Some(r);
        // The same rows may have another place now.
        self.siblings_changed();
    }

    /// Keys of rows that have to go on existing, given what the frame of the list still holds.
    fn kept_rows(&self, id: u32, r: &Rows) -> Vec<u64> {
        let kids = self.waiting_children();
        let mut at = 0;
        let mut out = Vec::new();
        for m in &r.made {
            let nodes = &kids[at.min(kids.len())..(at + m.nodes).min(kids.len())];
            at += m.nodes;
            if nodes.iter().any(|&c| c != NONE && self.ui.must_stay(c, id)) {
                out.push(m.key);
            }
        }
        out
    }

    fn make_rows(&mut self, r: &mut Rows) {
        r.want.sort_unstable();
        r.want.dedup();
        r.made.clear();
        let mut keys = Vec::with_capacity(r.want.len());
        for &i in r.want.iter().filter(|i| **i < r.n) {
            let k = (r.key)(self.store, i);
            keys.push(k);
            let before = self.children_so_far();
            self.store.enter_row(Some((r.path, k)));
            (r.row)(self, i);
            self.store.enter_row(None);
            r.made.push(Made { index: i, key: k, nodes: self.children_so_far() - before });
        }
        self.check_keys(&mut keys);
    }

    /// Makes other rows of one list, and nothing else.
    fn refill(ui: &mut Ui, store: &mut Store, id: u32) -> Vec<Task> {
        let Some(mut r) = ui.more_mut(id).and_then(|m| m.rows.take()) else { return Vec::new() };
        store.begin_rows();
        let path = r.path;
        let mut cx = Cx::start(ui, store, path, id);
        cx.contexts = r.contexts.clone();
        cx.make_rows(&mut r);
        cx.ui.more(id).rows = Some(r);
        cx.siblings_changed();
        cx.close();
        // The number of children may be the same although the rows are others.
        ui.invalidate(id);
        store.end_rows(path)
    }
}

impl Ui {
    /// The row that a node is in: the list, and its index.
    pub(crate) fn row_of(&self, id: u32) -> Option<(u32, usize)> {
        if self.lists.is_empty() {
            return None;
        }
        let chain = self.chain(id);
        let i = chain.iter().position(|&i| self.rows_of(i).is_some())?;
        let (list, child) = (chain[i], *chain.get(i.checked_sub(1)?)?);
        let mut at = self.node(list).children.iter().position(|&c| c == child)?;
        for m in &self.rows_of(list)?.made {
            if at < m.nodes {
                return Some((list, m.index));
            }
            at -= m.nodes;
        }
        None
    }
    pub(crate) fn rows_of(&self, id: u32) -> Option<&Rows> {
        self.more_of(id)?.rows.as_deref()
    }
    /// Index of the row that every child of a list belongs to, and how many rows there are.
    #[cfg(feature = "reader-tree")]
    pub(crate) fn row_places(&self, id: u32) -> Option<(Vec<usize>, usize)> {
        let r = self.rows_of(id)?;
        Some((r.made.iter().flat_map(|m| std::iter::repeat_n(m.index, m.nodes)).collect(), r.n))
    }

    /// Whether something in a row would be lost without it: the focus, an end of the selected text, or
    /// what was typed into a field that looks after itself.
    fn must_stay(&self, child: u32, list: u32) -> bool {
        let inside = |mut i: u32| {
            while i != NONE && i != list {
                if i == child {
                    return true;
                }
                i = self.node(i).parent;
            }
            false
        };
        inside(self.focused)
            || inside(self.pressed)
            || self.picked.is_some_and(|p| inside(p.anchor.node) || inside(p.focus.node))
            || self.edits.iter().any(|&e| inside(e) && self.edit(e).is_some_and(|x| x.touched && !x.controlled))
            || self.touched_boxes.iter().any(|&b| inside(b))
    }

    /// The part of the list's inside that can be seen: from and to.
    fn view_of(&self, id: u32) -> Option<(f32, f32)> {
        let n = self.node(id);
        let st = self.style_of(id);
        let mut seen = self.window_of(id).0;
        if st.clip[1] {
            seen = seen.intersect(&self.inside_border(id));
        }
        if seen.is_empty() || self.is_hidden(id) {
            return None;
        }
        let (_, y, k) = self.spot(id);
        let top = y + (px_of(st.layout.padding.top, n.rect.w) + st.border_width[0] - self.scroll_of(id)[1]) * k;
        Some(((seen.y - top) / k, (seen.y + seen.h - top) / k))
    }

    /// Looks at every list and says which need other rows than they have.
    fn lists_to_fill(&mut self) -> Vec<u32> {
        let mut out = Vec::new();
        for i in 0..self.lists.len() {
            let id = self.lists[i];
            let Some(r) = self.rows_of(id).filter(|r| r.n > 0) else { continue };
            let mut need = Vec::new();
            let view = self.view_of(id);
            let mut anchor = r.anchor;
            let more = if self.read { self.viewport.1 } else { 0.0 };
            if let Some((from, to)) = view.filter(|v| v.1 > 0.0 && v.0 < r.height()) {
                let (a, b) = (r.at((from - more).max(0.0)), r.at((to + more).max(0.0)));
                anchor = r.at(from.max(0.0));
                let has = |i: usize| r.made.binary_search_by_key(&i, |m| m.index).is_ok();
                let b = b.min(a + MOST);
                let whole = (a..=b).all(has);
                // One more on each side, so that a small step shows no gap; more when at it.
                let ready = whole && (a == 0 || has(a - 1)) && (b + 1 >= r.n || has(b + 1));
                let pad = if ready { 1 } else { SPARE };
                need.extend(a.saturating_sub(pad)..=(b + pad).min(r.n - 1));
            }
            // The first and the last row are always there: Tab enters the list through them.
            need.extend([0, r.n - 1]);
            let mut at = 0;
            for m in &r.made {
                let kids = &self.node(id).children;
                let nodes = &kids[at.min(kids.len())..(at + m.nodes).min(kids.len())];
                at += m.nodes;
                if nodes.iter().any(|&c| self.must_stay(c, id)) {
                    // Its neighbours too, so that Tab and Shift+Tab find something to go to.
                    need.extend(m.index.saturating_sub(1)..=(m.index + 1).min(r.n - 1));
                }
            }
            need.extend(r.extra.iter().copied().filter(|i| *i < r.n));
            need.sort_unstable();
            need.dedup();
            let have: Vec<usize> = r.made.iter().map(|m| m.index).collect();
            let missing = need.iter().any(|i| have.binary_search(i).is_err());
            let spare = have.iter().filter(|i| need.binary_search(i).is_err()).count();
            let r = self.more_mut(id).unwrap().rows.as_mut().unwrap();
            r.anchor = anchor;
            if missing || spare > 3 * SPARE {
                r.want = need;
                out.push(id);
            }
        }
        out
    }

    /// Boxes that are scrolled to their very end and have a long list in them. They stay there while
    /// the last rows show how high they really are.
    pub(crate) fn at_ends(&self) -> Vec<u32> {
        self.lists.iter().map(|&l| self.scroller_with(l)).filter(|&s| {
            let max = self.scroll_range(s)[1];
            max > 0.0 && self.scroll_of(s)[1] >= max - 0.5
        }).collect()
    }
    /// What scrolls the rows of a list: itself, or a box around it.
    fn scroller_with(&self, list: u32) -> u32 {
        if self.scroll_range(list)[1] > 0.0 { list } else { self.scroller_of(self.node(list).parent) }
    }

    /// Makes the rows that are in view now, and lets go of others. Returns what these leave to do, or
    /// None if everything is in place.
    pub(crate) fn fill_lists(&mut self, store: &mut Store, ends: &[u32]) -> Option<Vec<Task>> {
        if self.lists.is_empty() {
            return None;
        }
        self.keep_in_view();
        for &e in ends {
            self.scroll_node(e, 0.0, f32::MAX);
        }
        let lists = self.lists_to_fill();
        if lists.is_empty() {
            return None;
        }
        self.settle_born();
        let gone = lists.into_iter().flat_map(|id| Cx::refill(self, store, id)).collect();
        self.settle_focus();
        Some(gone)
    }

    /// Heights above the rows in view turned out different: scrolls by as much, so that nothing jumps.
    fn keep_in_view(&mut self) {
        for i in 0..self.lists.len() {
            let id = self.lists[i];
            let Some(r) = self.more_mut(id).and_then(|m| m.rows.as_mut()) else { continue };
            let by = std::mem::take(&mut r.shift);
            if by == 0.0 {
                continue;
            }
            let scroller = self.scroller_with(id);
            // At the very top people look at what comes first, not at what was first.
            if self.scroll_of(scroller)[1] > 0.0 {
                self.scroll_node(scroller, 0.0, by);
            }
        }
    }

    /// Asks for rows that nobody sees, for walking on with Tab.
    pub(crate) fn want_rows(&mut self, list: u32, rows: std::ops::Range<usize>) {
        if let Some(r) = self.more_mut(list).and_then(|m| m.rows.as_mut()) {
            r.extra = rows.collect();
        }
    }
    /// Indices of the rows that exist.
    pub(crate) fn made_rows(&self, list: u32) -> Vec<usize> {
        self.rows_of(list).map_or(Vec::new(), |r| r.made.iter().map(|m| m.index).collect())
    }
    /// Makes exactly these rows for a moment, to read them. Their effects do not run.
    pub(crate) fn show_rows(&mut self, store: &mut Store, list: u32, rows: Vec<usize>) {
        if let Some(r) = self.more_mut(list).and_then(|m| m.rows.as_mut()) {
            r.want = rows;
            self.settle_born();
            Cx::refill(self, store, list);
        }
    }
    /// The hidden rows of long lists that Tab would pass on its way from one element to another, the
    /// nearest first: the list, and which rows.
    pub(crate) fn rows_between(&self, from: u32, to: u32, back: bool) -> Vec<(u32, std::ops::Range<usize>)> {
        let mut found: Vec<(bool, u32, u32, std::ops::Range<usize>)> = Vec::new();
        for &list in &self.lists {
            let have = self.made_rows(list);
            for w in have.windows(2).filter(|w| w[0] + 1 < w[1]) {
                let Some(&next) = self.nodes_of_rows(list, &(w[1]..w[1] + 1)).first() else { continue };
                // Whether the gap comes after an element in reading order.
                let after = |id: u32| id == NONE || self.order(id, next) == Ordering::Less;
                let (a, b) = (from != NONE && after(from) != back, to == NONE || after(to) == back);
                let wraps = from == NONE || (self.order(from, to) != Ordering::Less) != back;
                if if wraps { a || b } else { a && b } {
                    found.push((!a, next, list, w[0] + 1..w[1]));
                }
            }
        }
        found.sort_by(|x, y| x.0.cmp(&y.0).then(if back { self.order(y.1, x.1) } else { self.order(x.1, y.1) }));
        found.into_iter().map(|f| (f.2, f.3)).collect()
    }
    /// The children that make up some rows.
    pub(crate) fn nodes_of_rows(&self, list: u32, rows: &std::ops::Range<usize>) -> Vec<u32> {
        let Some(r) = self.rows_of(list) else { return Vec::new() };
        let mut at = 0;
        let mut out = Vec::new();
        for m in &r.made {
            if rows.contains(&m.index) {
                out.extend(&self.node(list).children[at..at + m.nodes]);
            }
            at += m.nodes;
        }
        out
    }

    /// Lays out the rows that exist, one below the other, each at its place in the whole list.
    pub(crate) fn rows_layout(&mut self, id: u32, i: LayoutInput) -> LayoutOutput {
        let style = self.style_of(id).layout.clone();
        let of = i.parent_size.width.unwrap_or(0.0);
        let gap = px_of(style.gap.height, 0.0);
        let mut out = compute_leaf_layout(i, &style, |_, _| 0.0, |known, avail| {
            let w = known.width.or(avail.width.into_option()).unwrap_or(0.0);
            self.measure_rows(id, w, gap);
            Size { width: w, height: known.height.unwrap_or(self.rows_of(id).map_or(0.0, |r| r.height() - if r.n > 0 { gap } else { 0.0 })) }
        });
        if i.run_mode != RunMode::PerformLayout {
            return out;
        }
        let e = self.style_of(id).border_width;
        let (left, top) = (px_of(style.padding.left, of) + e[3], px_of(style.padding.top, of) + e[0]);
        let w = out.size.width - left - px_of(style.padding.right, of) - e[1];
        // The height may have come from outside, without a measure of the rows before.
        self.measure_rows(id, w, gap);
        let r = self.rows_of(id).unwrap();
        let made = r.made.clone();
        let tops = r.tops(made.iter().map(|m| m.index));
        let mut at = 0;
        let mut loose = taffy::OofCandidates::NONE;
        for (m, row) in made.iter().zip(tops) {
            let mut y = top + row;
            for _ in 0..m.nodes {
                let c = self.node(id).children[at];
                at += 1;
                if self.is_hidden(c) || self.is_loose(c) {
                    continue;
                }
                let (o, margin) = self.lay_row(c, w, RunMode::PerformLayout);
                let place = Rect { x: left + margin[3], y: y + margin[0], w: o.size.width, h: o.size.height };
                if self.node(c).tag == Tag::Text {
                    self.node_mut(c).rect = place;
                } else {
                    self.set_box(c, place, &o);
                }
                if !o.oof_candidates.is_empty() {
                    let mut list = o.oof_candidates.clone();
                    list.translate(taffy::Point { x: place.x, y: place.y });
                    loose.append(&mut list);
                }
                y += o.size.height + margin[0].max(margin[2]);
            }
        }
        out.oof_candidates = loose;
        out.oof_positioning_area = Some(OofPositioningArea { size: Size { width: out.size.width - e[1] - e[3], height: out.size.height - e[0] - e[2] }, offset: taffy::Point { x: e[3], y: e[0] } });
        out
    }

    fn lay_row(&mut self, c: u32, w: f32, mode: RunMode) -> (LayoutOutput, [f32; 4]) {
        let (margin, auto) = if self.node(c).tag == Tag::Text { ([0.0; 4], true) } else {
            let st = &self.style_of(c).layout;
            let px = |v: LengthPercentageAuto| v.resolve_to_option(w, |_, _| 0.0).unwrap_or(0.0);
            ([px(st.margin.top), px(st.margin.right), px(st.margin.bottom), px(st.margin.left)], st.size.width.is_auto() && !st.item_is_replaced)
        };
        let known = auto.then_some((w - margin[1] - margin[3]).max(0.0));
        (self.compute_child_layout(NodeId::from(c as usize), row_input(known, w, mode)), margin)
    }

    fn measure_rows(&mut self, id: u32, w: f32, gap: f32) {
        let Some(mut r) = self.more_mut(id).and_then(|m| m.rows.take()) else { return };
        let before = r.top(r.anchor);
        if r.width != w {
            // Text breaks differently now, so other rows have other heights as well.
            r.width = w;
            r.odd.clear();
            r.usual = None;
        }
        let mut at = 0;
        let mut heights: Vec<(Made, f32)> = Vec::with_capacity(r.made.len());
        for m in &r.made {
            let mut h = gap;
            for _ in 0..m.nodes {
                let c = self.node(id).children[at];
                at += 1;
                if !self.is_hidden(c) && !self.is_loose(c) {
                    let (o, margin) = self.lay_row(c, w, RunMode::PerformLayout);
                    // Margins between two rows overlap, as in a page.
                    h += o.size.height + margin[0].max(margin[2]);
                }
            }
            heights.push((*m, h));
        }
        if r.usual.is_none() {
            // The height that most of the rows share.
            let mut all: Vec<f32> = heights.iter().map(|h| h.1).filter(|h| *h > 0.0).collect();
            all.sort_by(f32::total_cmp);
            let same = |h: f32| all.iter().filter(|o| (**o - h).abs() < 0.01).count();
            r.usual = all.iter().copied().max_by_key(|h| same(*h)).map(|most| if same(most) * 2 >= all.len() { most } else { all.iter().sum::<f32>() / all.len() as f32 });
        }
        let u = r.usual();
        for (m, h) in heights {
            let i = m.index as u32;
            let odd = (h - u).abs() > 0.01;
            match r.odd.binary_search_by_key(&i, |o| o.index) {
                Ok(p) if odd => r.odd[p] = Odd { index: i, height: h, key: m.key as u32 },
                Ok(p) => {
                    r.odd.remove(p);
                }
                Err(p) if odd => r.odd.insert(p, Odd { index: i, height: h, key: m.key as u32 }),
                Err(_) => {}
            }
        }
        r.shift += r.top(r.anchor) - before;
        self.more(id).rows = Some(r);
    }
}

