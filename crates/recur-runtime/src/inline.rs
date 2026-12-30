//! Lines made of text, tags, buttons and pictures next to each other (CSS inline layout).
//!
//! Every stretch of such children in a block becomes one `Run`. The layout engine sees a run as a
//! single child, whose number is that of its first node with `RUN` added.
use crate::dom::{Rect, Ui};
use crate::style::{Outer, Place, Tag, TextAlign};
use taffy::prelude::*;
use taffy::{Baselines, LayoutInput, LayoutOutput, LayoutPartialTree, RequestedAxis, RunMode, ScrollableOverflow, SizingMode};

pub(crate) const RUN: u32 = 1 << 31;

/// Part of a line. Text: a range of glyphs. Tag: its box on this line. Anything else: one whole piece.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Frag {
    pub node: u32,
    /// Text: glyphs from `a` to `b`. Tag: bit 0 of `a` if it starts here, bit 1 if it ends here.
    pub a: u32,
    pub b: u32,
    /// Relative to the run.
    pub rect: Rect,
}

#[derive(Debug)]
pub(crate) struct Run {
    pub first: u32,
    /// Relative to the block that holds the run.
    pub rect: Rect,
    pub frags: Vec<Frag>,
}

enum Bit {
    Glyphs { node: u32, from: u32, to: u32, width: f32, spaces: f32 },
    Open { node: u32, width: f32 },
    Close { node: u32, width: f32 },
    /// `margin` is top, right, bottom, left. `base` is measured from the top of the box.
    Piece { node: u32, size: Size<f32>, base: f32, margin: [f32; 4] },
}
impl Bit {
    fn width(&self) -> f32 {
        match self {
            Bit::Glyphs { width, .. } | Bit::Open { width, .. } | Bit::Close { width, .. } => *width,
            Bit::Piece { size, margin, .. } => size.width + margin[1] + margin[3],
        }
    }
    fn is_content(&self) -> bool {
        matches!(self, Bit::Glyphs { .. } | Bit::Piece { .. })
    }
}

/// Bits that must stay on one line.
struct Unit {
    bits: Vec<Bit>,
    /// `<br>` after this one.
    ends_line: bool,
}
impl Unit {
    fn width(&self) -> f32 {
        self.bits.iter().map(Bit::width).sum()
    }
    /// Spaces at the end, which may hang over the edge.
    fn spaces(&self) -> f32 {
        match self.bits.iter().rev().find(|b| b.is_content()) {
            Some(Bit::Glyphs { spaces, .. }) => *spaces,
            _ => 0.0,
        }
    }
}

/// Padding of a tag inside a line. Percentages count as nothing there.
fn inset(p: LengthPercentage) -> f32 {
    LengthPercentageAuto::from(p).resolve_to_option(0.0, |_, _| 0.0).unwrap_or(0.0)
}

fn space(n: Option<f32>, a: AvailableSpace) -> AvailableSpace {
    n.map_or(a, AvailableSpace::Definite)
}

/// Everything in a run, in reading order.
#[derive(Clone, Copy)]
enum Part {
    Text(u32),
    Open(u32),
    Close(u32),
    Piece(u32),
    Br,
}

impl Ui {
    pub(crate) fn is_hidden(&self, id: u32) -> bool {
        self.node(id).tag != Tag::Text && self.style_of(id).layout.display == Display::None
    }
    fn is_blank(&self, id: u32) -> bool {
        let n = self.node(id);
        n.tag == Tag::Text && n.text.bytes().all(|b| b == b' ')
    }
    /// Text with line breaks of its own, which `white-space` keeps.
    fn has_lines(&self, id: u32) -> bool {
        let n = self.node(id);
        n.tag == Tag::Text && n.text.contains('\n') && self.style_of(id).text.white_space.preserves_newlines()
    }
    /// Whether a child of a block belongs in a line of text.
    pub(crate) fn in_line(&self, id: u32) -> bool {
        match self.node(id).tag {
            Tag::Text | Tag::Br => true,
            _ => match self.outer(id) {
                Outer::Block => false,
                Outer::Piece => true,
                // A block inside a tag like <span> makes the whole tag a block.
                Outer::Inline => self.node(id).children.iter().all(|&c| self.is_hidden(c) || self.in_line(c)),
            },
        }
    }

    /// Sorts the children of a box into blocks and runs, before the layout engine asks for them.
    pub(crate) fn make_flow(&mut self, id: u32) {
        let flex = matches!(self.box_style(id).display, Display::Flex | Display::Grid);
        let kids = &self.node(id).children;
        let ordered = flex && kids.iter().any(|&c| self.node(c).tag != Tag::Text && self.style_of(c).order != 0);
        // Most boxes hold only blocks, or a single text. Those need no list.
        let plain = |&c: &u32| {
            let n = self.node(c);
            if n.tag == Tag::Text { !self.has_lines(c) && (flex || kids.len() == 1) && !self.is_blank(c) } else { n.tag != Tag::Br && (flex || self.style_of(c).outer == Outer::Block) }
        };
        if !ordered && kids.iter().all(plain) {
            if let Some(m) = self.more_mut(id) {
                m.flow = None;
                m.runs = Vec::new();
            }
            return;
        }
        let mut flow = Vec::new();
        let mut firsts = Vec::new();
        let mut i = 0;
        while i < kids.len() {
            let c = kids[i];
            if flex && self.has_lines(c) {
                flow.push(c | RUN);
                firsts.push(c);
                i += 1;
                continue;
            }
            if flex || !self.in_line(c) {
                if self.node(c).tag != Tag::Br && !self.is_blank(c) {
                    flow.push(c);
                }
                i += 1;
                continue;
            }
            let start = i;
            while i < kids.len() && (self.is_hidden(kids[i]) || self.is_loose(kids[i]) || self.in_line(kids[i])) {
                i += 1;
            }
            let mut rest = kids[start..i].iter().filter(|&&c| !self.is_hidden(c) && !self.is_blank(c) && !self.is_loose(c));
            match (rest.next(), rest.next()) {
                (None, _) => {}
                (Some(&one), None) if self.node(one).tag == Tag::Text && !self.has_lines(one) => flow.push(one),
                _ => {
                    flow.push(c | RUN);
                    firsts.push(c);
                }
            }
            // What is placed by `position` does not part the words around it.
            flow.extend(kids[start..i].iter().filter(|&&c| self.is_loose(c) && !self.is_hidden(c)));
        }
        if ordered {
            flow.sort_by_key(|&c| {
                let id = c & !RUN;
                if self.node(id).tag == Tag::Text { 0 } else { self.style_of(id).order }
            });
        }
        flow.shrink_to_fit();
        let m = self.more(id);
        m.flow = Some(flow);
        // Keep the lines of runs that are still there: they are only made again when needed.
        let mut old = std::mem::take(&mut m.runs);
        m.runs = firsts.into_iter().map(|f| match old.iter().position(|r| r.first == f) {
            Some(i) => old.swap_remove(i),
            None => Run { first: f, rect: Rect::default(), frags: Vec::new() },
        }).collect();
    }

    pub(crate) fn run(&self, id: u32) -> Option<&Run> {
        let first = id & !RUN;
        self.more_of(self.node(first).parent)?.runs.iter().find(|r| r.first == first)
    }

    fn parts(&self, id: u32, out: &mut Vec<Part>) {
        if self.is_hidden(id) {
            return;
        }
        let n = self.node(id);
        match n.tag {
            Tag::Text => out.push(Part::Text(id)),
            Tag::Br => out.push(Part::Br),
            _ if self.is_loose(id) => {}
            _ if self.outer(id) == Outer::Inline => {
                out.push(Part::Open(id));
                n.children.iter().for_each(|&c| self.parts(c, out));
                out.push(Part::Close(id));
            }
            _ => out.push(Part::Piece(id)),
        }
    }

    /// Lays out one run. `id` is the number of its first node.
    pub(crate) fn run_layout(&mut self, id: u32, i: LayoutInput) -> LayoutOutput {
        let block = self.node(id).parent;
        let limit = space(i.known_dimensions.width, i.available_space.width);
        // Percentages inside refer to the block that holds the run.
        let around = Size { width: i.known_dimensions.width.or(i.available_space.width.into_option()), height: i.parent_size.height };
        let mut parts = Vec::new();
        if matches!(self.box_style(block).display, Display::Flex | Display::Grid) {
            parts.push(Part::Text(id));
        } else {
            let kids = &self.node(block).children;
            let start = kids.iter().position(|&c| c == id).unwrap_or(0);
            for &c in &kids[start..] {
                if !self.is_hidden(c) && !self.is_loose(c) && !self.in_line(c) {
                    break;
                }
                self.parts(c, &mut parts);
            }
        }
        let units = self.units(block, &parts, limit, around);
        let max = match limit {
            AvailableSpace::Definite(w) => w,
            AvailableSpace::MinContent => 0.0,
            AvailableSpace::MaxContent => f32::INFINITY,
        };

        // Fill lines.
        let mut lines: Vec<(Vec<Bit>, f32)> = Vec::new();
        let (mut line, mut width, mut trimmed) = (Vec::new(), 0.0f32, 0.0f32);
        for u in units {
            let (w, s) = (u.width(), u.spaces());
            if width > 0.0 && width + w - s > max + 0.01 {
                lines.push((std::mem::take(&mut line), trimmed));
                width = 0.0;
            }
            trimmed = width + w - s;
            width += w;
            line.extend(u.bits);
            if u.ends_line {
                lines.push((std::mem::take(&mut line), trimmed));
                (width, trimmed) = (0.0, 0.0);
            }
        }
        if !line.is_empty() {
            lines.push((line, trimmed));
        }
        let widest = lines.iter().map(|l| l.1).fold(0.0, f32::max);
        let own = i.known_dimensions.width.unwrap_or(match limit { AvailableSpace::Definite(w) => widest.min(w).max(widest.min(w)), _ => widest });

        // Place everything.
        let done = i.run_mode == RunMode::PerformLayout;
        let ts = self.style_of(block).text;
        let (strut_up, strut_line) = self.fonts.line_metrics(&ts);
        let mut frags: Vec<Frag> = Vec::new();
        let mut open: Vec<(u32, usize)> = Vec::new();
        let mut loose = taffy::OofCandidates::NONE;
        let mut y = 0.0;
        let mut first_base = None;
        for (bits, w) in &lines {
            let (mut up, mut down) = (strut_up, strut_line - strut_up);
            for b in bits {
                let (u, d) = match b {
                    Bit::Glyphs { node, .. } => {
                        let (u, h) = self.fonts.line_metrics(&self.style_of(*node).text);
                        (u, h - u)
                    }
                    Bit::Piece { size, base, margin, .. } => (base + margin[0], size.height - base + margin[2]),
                    _ => continue,
                };
                (up, down) = (up.max(u), down.max(d));
            }
            let base = y + up;
            first_base.get_or_insert(base);
            if done {
                let line_first = frags.len();
                let mut x = match ts.align {
                    TextAlign::Left => 0.0,
                    TextAlign::Center => ((own - w) / 2.0).max(0.0),
                    TextAlign::Right => (own - w).max(0.0),
                };
                // Tags that began on an earlier line go on here.
                for o in &mut open {
                    let r = self.tag_rect(o.0, x, base);
                    frags.push(Frag { node: o.0, a: 0, b: 0, rect: r });
                    o.1 = frags.len() - 1;
                }
                for b in bits {
                    let start = x;
                    x += b.width();
                    match *b {
                        Bit::Glyphs { node, from, to, width, .. } => {
                            let joins = frags.len() > line_first;
                            if let Some(l) = frags.last_mut().filter(|l| joins && l.node == node && l.b == from) {
                                l.b = to;
                                l.rect.w += width;
                                continue;
                            }
                            let (asc, desc) = self.fonts.letter_box(&self.style_of(node).text);
                            frags.push(Frag { node, a: from, b: to, rect: Rect { x: start, y: base - asc, w: width, h: asc + desc } });
                        }
                        Bit::Open { node, .. } => {
                            let m = self.side(node, 3).0;
                            let mut r = self.tag_rect(node, start + m, base);
                            r.x = start + m;
                            frags.push(Frag { node, a: 1, b: 0, rect: r });
                            open.push((node, frags.len() - 1));
                        }
                        Bit::Close { node, .. } => {
                            if let Some((_, f)) = open.pop() {
                                let m = self.side(node, 1).0;
                                frags[f].a |= 2;
                                frags[f].rect.w = x - m - frags[f].rect.x;
                            }
                        }
                        Bit::Piece { node, size, base: b, margin } => {
                            let r = Rect { x: start + margin[3], y: base - b, w: size.width, h: size.height };
                            let out = self.piece(node, Size { width: Some(size.width), height: Some(size.height) }, around, limit, RunMode::PerformLayout);
                            self.set_box(node, r, &out);
                            if !out.oof_candidates.is_empty() {
                                let mut list = out.oof_candidates.clone();
                                list.translate(taffy::Point { x: r.x, y: r.y });
                                loose.append(&mut list);
                            }
                            frags.push(Frag { node, a: 0, b: 0, rect: r });
                        }
                    }
                }
                for o in &open {
                    frags[o.1].rect.w = x - frags[o.1].rect.x;
                }
            }
            y += up + down;
        }
        if done {
            if self.layers.leans {
                self.move_frags(&mut frags, own);
            }
            frags.shrink_to_fit();
            let run = self.more(block).runs.iter_mut().find(|r| r.first == id).expect("runs are made before layout");
            run.frags = frags;
        }
        let size = Size { width: own, height: i.known_dimensions.height.unwrap_or(y) };
        let reach = taffy::Rect { left: 0.0, top: 0.0, right: widest.max(0.0), bottom: y.max(0.0) };
        let mut out = LayoutOutput::from_sizes_and_baselines(size, ScrollableOverflow::new(reach, taffy::Point { x: false, y: false }), Baselines::from_first(first_base));
        out.oof_candidates = loose;
        out
    }

    /// `position: relative` within a line: moves what it applies to, and all it holds.
    fn move_frags(&mut self, frags: &mut [Frag], width: f32) {
        for f in frags {
            let mut id = f.node;
            let (mut dx, mut dy) = (0.0, 0.0);
            // Every tag from here up to the block may add its own bit.
            loop {
                if self.node(id).tag != Tag::Text {
                    let st = self.style_of(id);
                    if id != f.node && self.outer(id) != Outer::Inline {
                        break;
                    }
                    if st.place == Place::Relative {
                        let i = st.layout.inset;
                        let px = |v: LengthPercentageAuto, of: f32| v.resolve_to_option(of, |_, _| 0.0);
                        dx += px(i.left, width).unwrap_or_else(|| -px(i.right, width).unwrap_or(0.0));
                        dy += px(i.top, 0.0).unwrap_or_else(|| -px(i.bottom, 0.0).unwrap_or(0.0));
                    }
                }
                id = self.node(id).parent;
                if id == crate::dom::NONE {
                    break;
                }
            }
            if (dx, dy) != (0.0, 0.0) {
                (f.rect.x, f.rect.y) = (f.rect.x + dx, f.rect.y + dy);
                if self.node(f.node).tag != Tag::Text && self.outer(f.node) == Outer::Piece {
                    let r = &mut self.node_mut(f.node).rect;
                    (r.x, r.y) = (r.x + dx, r.y + dy);
                }
            }
        }
    }

    /// Margin and border plus padding on one side of a tag, in pixels.
    fn side(&self, id: u32, side: usize) -> (f32, f32) {
        let st = self.style_of(id);
        let (m, p) = match side { 1 => (st.layout.margin.right, st.layout.padding.right), _ => (st.layout.margin.left, st.layout.padding.left) };
        (m.resolve_to_option(0.0, |_, _| 0.0).unwrap_or(0.0), inset(p) + st.border_width[side])
    }

    /// The box a tag paints on one line: around its letters, plus padding and border.
    fn tag_rect(&mut self, id: u32, x: f32, base: f32) -> Rect {
        let st = self.style_of(id);
        let (pt, pb) = (inset(st.layout.padding.top), inset(st.layout.padding.bottom));
        let (bt, bb) = (st.border_width[0], st.border_width[2]);
        let (asc, desc) = self.fonts.letter_box(&st.text);
        Rect { x, y: base - asc - pt - bt, w: 0.0, h: asc + desc + pt + bt + pb + bb }
    }

    fn piece(&mut self, id: u32, known: Size<Option<f32>>, parent: Size<Option<f32>>, limit: AvailableSpace, run_mode: RunMode) -> LayoutOutput {
        let input = LayoutInput {
            run_mode,
            sizing_mode: SizingMode::InherentSize,
            axis: RequestedAxis::Both,
            known_dimensions: known,
            known_dimensions_are_definite: Size { width: true, height: true },
            parent_size: parent,
            available_space: Size { width: limit, height: AvailableSpace::MaxContent },
            vertical_margins_are_collapsible: Line::FALSE,
        };
        self.compute_child_layout(NodeId::from(id as usize), input)
    }

    /// Cuts a run into the smallest stretches that lines may be made of.
    fn units(&mut self, block: u32, parts: &[Part], limit: AvailableSpace, around: Size<Option<f32>>) -> Vec<Unit> {
        // The whole run as one text, so that words reaching over a tag are found as one word.
        // Pieces count as one object sign, which may be parted from its neighbours.
        let mut all = String::new();
        let mut texts: Vec<(u32, usize, crate::Str)> = Vec::new();
        let mut after_space = true;
        for p in parts {
            match *p {
                Part::Text(id) => {
                    let raw = self.node(id).text.clone();
                    let ts = self.style_of(id).text;
                    let t: crate::Str = match crate::style::apply_text_transform(&raw, ts.transform) {
                        std::borrow::Cow::Borrowed(_) => raw,
                        std::borrow::Cow::Owned(s) => s.into(),
                    };
                    // Two spaces meeting across a tag count once, and none start a line.
                    let skip = (!ts.white_space.preserves_spaces() && after_space && t.starts_with(' ')) as usize;
                    if t.len() > skip {
                        after_space = t.ends_with([' ', '\n']);
                    }
                    texts.push((id, skip, t.clone()));
                    all.push_str(&t[skip..]);
                }
                Part::Piece(_) => {
                    all.push('\u{fffc}');
                    after_space = false;
                }
                Part::Br => {
                    all.push('\n');
                    after_space = true;
                }
                _ => {}
            }
        }
        let breaks = self.fonts.break_offsets(&all);
        let can_break = |at: usize| breaks.binary_search(&at).is_ok();

        let mut units = vec![Unit { bits: Vec::new(), ends_line: false }];
        let mut texts = texts.into_iter();
        let mut at = 0usize;
        // Starts a new unit. Tags opened since the last letter move along with what follows.
        fn cut(units: &mut Vec<Unit>) {
            let u = units.last_mut().unwrap();
            let Some(last) = u.bits.iter().rposition(Bit::is_content) else { return };
            let mut keep = last + 1;
            while matches!(u.bits.get(keep), Some(Bit::Close { .. })) {
                keep += 1;
            }
            let moved = u.bits.split_off(keep);
            units.push(Unit { bits: moved, ends_line: false });
        }
        for p in parts {
            match *p {
                Part::Open(node) => {
                    let (m, pb) = self.side(node, 3);
                    units.last_mut().unwrap().bits.push(Bit::Open { node, width: m + pb });
                }
                Part::Close(node) => {
                    let (m, pb) = self.side(node, 1);
                    units.last_mut().unwrap().bits.push(Bit::Close { node, width: m + pb });
                }
                Part::Br => {
                    units.last_mut().unwrap().ends_line = true;
                    units.push(Unit { bits: Vec::new(), ends_line: false });
                    at += 1;
                }
                Part::Piece(node) => {
                    if can_break(at) {
                        cut(&mut units);
                    }
                    at += '\u{fffc}'.len_utf8();
                    let m = self.style_of(node).layout.margin;
                    let px = |v: LengthPercentageAuto| v.resolve_to_option(around.width.unwrap_or(0.0), |_, _| 0.0).unwrap_or(0.0);
                    let margin = [px(m.top), px(m.right), px(m.bottom), px(m.left)];
                    let room = match limit { AvailableSpace::Definite(w) => AvailableSpace::Definite((w - margin[1] - margin[3]).max(0.0)), l => l };
                    // A full layout: only that says where the text line inside is.
                    let out = self.piece(node, Size::NONE, around, room, RunMode::PerformLayout);
                    // Without text inside, a piece stands on the line with its lower margin.
                    let tag = self.node(node).tag;
                    let stands = matches!(tag, Tag::Img | Tag::Svg | Tag::Textarea) || self.style_of(node).clip[1] && !tag.is_edit();
                    let base = out.baselines.first.filter(|_| !stands).unwrap_or(out.size.height + if tag == Tag::Checkbox { 0.0 } else { margin[2] });
                    units.last_mut().unwrap().bits.push(Bit::Piece { node, size: out.size, base, margin });
                }
                Part::Text(_) => {
                    let (node, skip, t) = texts.next().unwrap();
                    let ts = self.style_of(node).text;
                    let s = self.fonts.shape(&t, &ts);
                    let begin = at;
                    let end = at + t.len() - skip;
                    let mut from = s.glyph_at(skip);
                    let push = |units: &mut Vec<Unit>, from: &mut u32, to: u32| {
                        if to > *from {
                            units.last_mut().unwrap().bits.push(Bit::Glyphs { node, from: *from, to, width: s.advance(*from, to), spaces: s.spaces_before(&t, *from, to) });
                            *from = to;
                        }
                    };
                    if end > begin && can_break(at) && ts.white_space.wraps() {
                        cut(&mut units);
                    }
                    // New lines are only left in text that keeps them.
                    let mut line = begin;
                    for part in t[skip..].split('\n') {
                        let stop = line + part.len();
                        let first = breaks.partition_point(|&b| b <= line);
                        if ts.white_space.wraps() {
                            for &b in breaks[first..].iter().take_while(|&&b| b < stop) {
                                push(&mut units, &mut from, s.glyph_at(b - begin + skip));
                                cut(&mut units);
                            }
                        }
                        push(&mut units, &mut from, s.glyph_at(stop - begin + skip));
                        if stop < end {
                            units.last_mut().unwrap().ends_line = true;
                            units.push(Unit { bits: Vec::new(), ends_line: false });
                            from = s.glyph_at(stop + 1 - begin + skip);
                        }
                        line = stop + 1;
                    }
                    at = end;
                }
            }
        }
        // `overflow-wrap`: words wider than the box come apart letter by letter.
        let cut_rule = self.style_of(block).text.cut;
        let max = match (limit, cut_rule) {
            (_, crate::style::Cut::Never) => f32::INFINITY,
            (AvailableSpace::Definite(w), _) => w,
            (AvailableSpace::MinContent, crate::style::Cut::Anywhere) => 0.0,
            _ => f32::INFINITY,
        };
        if units.iter().any(|u| u.width() - u.spaces() > max + 0.01) {
            let mut out: Vec<Unit> = Vec::new();
            for u in units {
                if u.width() - u.spaces() <= max + 0.01 {
                    out.push(u);
                    continue;
                }
                let ends_line = u.ends_line;
                out.push(Unit { bits: Vec::new(), ends_line: false });
                for b in u.bits {
                    let Bit::Glyphs { node, from, to, spaces, .. } = b else {
                        out.last_mut().unwrap().bits.push(b);
                        continue;
                    };
                    let (raw, ts) = (self.node(node).text.clone(), self.style_of(node).text);
                    let t = crate::style::apply_text_transform(&raw, ts.transform);
                    let s = self.fonts.shape(&t, &ts);
                    let mut g = from;
                    while g < to {
                        let next = s.next_letter(g, to);
                        let width = s.advance(g, next);
                        // Spaces stay with the last letter.
                        let hang = s.spaces_before(&t, g, to) >= s.advance(g, to) - 0.001 && spaces > 0.0;
                        if hang && g > from {
                            out.last_mut().unwrap().bits.push(Bit::Glyphs { node, from: g, to, width: s.advance(g, to), spaces: s.advance(g, to) });
                            break;
                        }
                        cut(&mut out);
                        out.last_mut().unwrap().bits.push(Bit::Glyphs { node, from: g, to: next, width, spaces: 0.0 });
                        g = next;
                    }
                }
                out.last_mut().unwrap().ends_line = ends_line;
            }
            units = out;
        }
        if units.last().map_or(false, |u| u.bits.is_empty()) {
            units.pop();
        }
        units
    }

    /// Gives every node of a run its box, once the place of the run is known.
    pub(crate) fn place_run(&mut self, id: u32, x: f32, y: f32, w: f32, h: f32) {
        let first = id & !RUN;
        let block = self.node(first).parent;
        let Some(run) = self.more(block).runs.iter_mut().find(|r| r.first == first) else { return };
        run.rect = Rect { x, y, w, h };
        let frags = std::mem::take(&mut run.frags);
        // First in the block's own coordinates, joining the parts of a node on different lines.
        let mut boxes: Vec<(u32, Rect)> = Vec::new();
        for f in &frags {
            let r = Rect { x: f.rect.x + x, y: f.rect.y + y, ..f.rect };
            match boxes.iter_mut().rev().find(|b| b.0 == f.node) {
                Some((_, b)) => *b = b.join(&r),
                None => boxes.push((f.node, r)),
            }
        }
        // Then relative to the parent, which comes before its children.
        for i in 0..boxes.len() {
            let (node, mut r) = boxes[i];
            let parent = self.node(node).parent;
            if parent != block {
                if let Some((_, p)) = boxes[..i].iter().find(|b| b.0 == parent) {
                    (r.x, r.y) = (r.x - p.x, r.y - p.y);
                }
            }
            self.node_mut(node).rect = r;
        }
        self.more(block).runs.iter_mut().find(|r| r.first == first).unwrap().frags = frags;
    }
}
