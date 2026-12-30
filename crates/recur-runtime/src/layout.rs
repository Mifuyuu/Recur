//! Flexbox and block layout, computed by `taffy` directly on our nodes.
use crate::dom::{Rect, Ui, ROOT};
use crate::inline::RUN;
use crate::style::{Cut, Tag};
use taffy::*;

/// Taffy's own cache is about 500 bytes per node. Two sizes and the final result are enough here.
#[derive(Default)]
pub struct SmallCache {
    last: Option<Box<(LayoutInput, LayoutOutput)>>,
    sizes: [Option<(MeasureKey, [f32; 2])>; 2],
    next: u8,
}

#[derive(PartialEq, Clone, Copy)]
struct MeasureKey {
    known: [u32; 2],
    space: [u32; 2],
    parent: [u32; 2],
    flags: u8,
}

fn opt(v: Option<f32>) -> u32 {
    v.map_or(u32::MAX, f32::to_bits)
}
fn space(v: AvailableSpace) -> u32 {
    match v {
        AvailableSpace::Definite(v) => v.to_bits(),
        AvailableSpace::MinContent => u32::MAX,
        AvailableSpace::MaxContent => u32::MAX - 1,
    }
}
impl MeasureKey {
    fn new(i: &LayoutInput) -> MeasureKey {
        MeasureKey {
            known: [opt(i.known_dimensions.width), opt(i.known_dimensions.height)],
            space: [space(i.available_space.width), space(i.available_space.height)],
            parent: [opt(i.parent_size.width), opt(i.parent_size.height)],
            flags: (i.sizing_mode == SizingMode::InherentSize) as u8
                | (i.known_dimensions_are_definite.width as u8) << 1
                | (i.known_dimensions_are_definite.height as u8) << 2
                | (i.vertical_margins_are_collapsible.start as u8) << 3
                | (i.vertical_margins_are_collapsible.end as u8) << 4
                | match i.axis { RequestedAxis::Horizontal => 0, RequestedAxis::Vertical => 1, RequestedAxis::Both => 2 } << 5,
        }
    }
}

impl SmallCache {
    pub fn clear(&mut self) {
        *self = SmallCache::default();
    }
    fn get(&self, i: &LayoutInput) -> Option<LayoutOutput> {
        match i.run_mode {
            RunMode::PerformLayout => self.last.as_ref().filter(|l| l.0 == *i).map(|l| l.1.clone()),
            RunMode::ComputeSize => {
                let k = MeasureKey::new(i);
                self.sizes.iter().flatten().find(|(s, _)| *s == k).map(|(_, v)| LayoutOutput::from_outer_size(Size { width: v[0], height: v[1] }))
            }
            _ => None,
        }
    }
    fn put(&mut self, i: &LayoutInput, o: LayoutOutput) {
        match i.run_mode {
            RunMode::PerformLayout => self.last = Some(Box::new((*i, o))),
            // Margins that collapse through a box are not part of the small entry, so skip those.
            RunMode::ComputeSize if o.top_margin == CollapsibleMarginSet::ZERO && o.bottom_margin == CollapsibleMarginSet::ZERO && !o.margins_can_collapse_through => {
                self.sizes[self.next as usize] = Some((MeasureKey::new(i), [o.size.width, o.size.height]));
                self.next ^= 1;
            }
            _ => {}
        }
    }
}

pub struct Children<'a>(std::slice::Iter<'a, u32>);
impl Iterator for Children<'_> {
    type Item = NodeId;
    fn next(&mut self) -> Option<NodeId> {
        self.0.next().map(|&i| NodeId::from(i as usize))
    }
}

/// Pixels of a length, given what percentages refer to.
pub(crate) fn px_of(v: LengthPercentage, of: f32) -> f32 {
    LengthPercentageAuto::from(v).resolve_to_option(of, |_, _| 0.0).unwrap_or(0.0)
}
/// For laying out a row as wide as its list, or as wide as it wants to be.
pub(crate) fn row_input(known: Option<f32>, w: f32, run_mode: RunMode) -> LayoutInput {
    LayoutInput {
        run_mode,
        sizing_mode: SizingMode::InherentSize,
        axis: RequestedAxis::Both,
        known_dimensions: Size { width: known, height: None },
        known_dimensions_are_definite: Size { width: true, height: true },
        parent_size: Size { width: Some(w), height: None },
        available_space: Size { width: AvailableSpace::Definite(w), height: AvailableSpace::MaxContent },
        vertical_margins_are_collapsible: Line::FALSE,
    }
}

fn ix(n: NodeId) -> u32 {
    usize::from(n) as u32
}

impl TraversePartialTree for Ui {
    type ChildIter<'a> = Children<'a>;
    fn child_ids(&self, n: NodeId) -> Children<'_> {
        Children(if ix(n) & RUN != 0 { [].iter() } else { self.flow(ix(n)).iter() })
    }
    fn child_count(&self, n: NodeId) -> usize {
        if ix(n) & RUN != 0 { 0 } else { self.flow(ix(n)).len() }
    }
    fn get_child_id(&self, n: NodeId, i: usize) -> NodeId {
        NodeId::from(self.flow(ix(n))[i] as usize)
    }
}
impl TraverseTree for Ui {}

impl CacheTree for Ui {
    fn cache_get(&self, n: NodeId, i: &LayoutInput) -> Option<LayoutOutput> {
        if ix(n) & RUN != 0 { None } else { self.node(ix(n)).cache.get(i) }
    }
    fn cache_store(&mut self, n: NodeId, i: &LayoutInput, o: LayoutOutput) {
        // Text is cheap to measure from the two widths kept on the node.
        if ix(n) & RUN == 0 && self.node(ix(n)).tag != Tag::Text {
            self.node_mut(ix(n)).cache.put(i, o)
        }
    }
    fn cache_clear(&mut self, n: NodeId) {
        if ix(n) & RUN == 0 {
            self.node_mut(ix(n)).cache.clear()
        }
    }
}

impl LayoutPartialTree for Ui {
    type CoreContainerStyle<'a> = &'a Style;
    type CustomIdent = String;
    fn get_core_container_style(&self, n: NodeId) -> &Style {
        self.box_style(ix(n))
    }
    fn set_unrounded_layout(&mut self, n: NodeId, l: &Layout) {
        if ix(n) & RUN != 0 {
            return self.place_run(ix(n), l.location.x, l.location.y, l.size.width, l.size.height);
        }
        let n = self.node_mut(ix(n));
        n.rect = Rect { x: l.location.x, y: l.location.y, w: l.size.width, h: l.size.height };
        n.overflow = [l.scroll_width(), l.scroll_height()];
    }
    fn compute_child_layout(&mut self, n: NodeId, i: LayoutInput) -> LayoutOutput {
        self.compute_block_child_layout(n, i, None)
    }
}

impl LayoutBlockContainer for Ui {
    type BlockContainerStyle<'a> = &'a Style;
    type BlockItemStyle<'a> = &'a Style;
    fn get_block_container_style(&self, n: NodeId) -> &Style {
        self.box_style(ix(n))
    }
    fn get_block_child_style(&self, n: NodeId) -> &Style {
        self.box_style(ix(n))
    }
    fn compute_block_child_layout(&mut self, n: NodeId, i: LayoutInput, ctx: Option<&mut BlockContext<'_>>) -> LayoutOutput {
        if ix(n) & RUN != 0 {
            return if i.run_mode == RunMode::PerformHiddenLayout { LayoutOutput::HIDDEN } else { self.run_layout(ix(n) & !RUN, i) };
        }
        if i.run_mode == RunMode::PerformHiddenLayout {
            return compute_hidden_layout(self, n);
        }
        compute_cached_layout(self, n, i, |ui, n, i| {
            let mut out = ui.plain_layout(n, i, ctx);
            // What `position` takes out of the flow is laid out by the box it is placed in.
            if i.run_mode == RunMode::PerformLayout && out.oof_positioning_area.is_some() && ui.layers.used {
                compute_oof_layout(ui, n, &mut out);
            }
            out
        })
    }
}
impl LayoutContainingBlock for Ui {
    type OofItemStyle<'a> = &'a Style;
    fn get_oof_item_style(&self, n: NodeId) -> &Style {
        self.box_style(ix(n))
    }
    // `Ui::anchor` finds the box a node is placed in, so there is no need for lists of these.
    fn clear_hoisted_children(&mut self, _: NodeId) {}
    fn add_hoisted_children(&mut self, _: NodeId, _: &[NodeId]) {}
}
impl LayoutGridContainer for Ui {
    type GridContainerStyle<'a> = &'a Style;
    type GridItemStyle<'a> = &'a Style;
    fn get_grid_container_style(&self, n: NodeId) -> &Style {
        self.box_style(ix(n))
    }
    fn get_grid_child_style(&self, n: NodeId) -> &Style {
        self.box_style(ix(n))
    }
}
impl Ui {
    fn plain_layout(&mut self, n: NodeId, i: LayoutInput, ctx: Option<&mut BlockContext<'_>>) -> LayoutOutput {
        let ui = self;
        {
            if ui.node(ix(n)).tag == Tag::Text {
                return ui.text_layout(ix(n), i);
            }
            let display = ui.box_style(ix(n)).display;
            if display != Display::None && ui.rows_of(ix(n)).is_some() {
                return ui.rows_layout(ix(n), i);
            }
            if display != Display::None {
                match ui.node(ix(n)).tag {
                    Tag::Input | Tag::Textarea | Tag::Checkbox => return ui.field_layout(ix(n), i),
                    Tag::Img | Tag::Svg => return ui.picture_layout(ix(n), i),
                    _ => ui.make_flow(ix(n)),
                }
            }
            match display {
                Display::None => compute_hidden_layout(ui, n),
                Display::Flex => compute_flexbox_layout(ui, n, i),
                Display::Grid => compute_grid_layout(ui, n, i),
                _ => compute_block_layout(ui, n, i, ctx),
            }
        }
    }
}

impl LayoutFlexboxContainer for Ui {
    type FlexboxContainerStyle<'a> = &'a Style;
    type FlexboxItemStyle<'a> = &'a Style;
    fn get_flexbox_container_style(&self, n: NodeId) -> &Style {
        self.box_style(ix(n))
    }
    fn get_flexbox_child_style(&self, n: NodeId) -> &Style {
        self.box_style(ix(n))
    }
}

impl Ui {
    fn text_layout(&mut self, id: u32, i: LayoutInput) -> LayoutOutput {
        let ts = self.style_of(id).text;
        let [natural, min] = self.node(id).text_width;
        let min = if ts.cut == Cut::Anywhere { min.min(ts.size) } else { min };
        let (ascent, line) = self.fonts.line_metrics(&ts);
        let style = style_ref(self, id);
        let nowrap = !ts.white_space.wraps();
        let mut out = compute_leaf_layout(i, &style, |_, _| 0.0, |known, avail| {
            let width = known.width.unwrap_or(match avail.width {
                _ if nowrap => natural,
                AvailableSpace::MinContent => min,
                AvailableSpace::MaxContent => natural,
                AvailableSpace::Definite(w) if ts.cut != Cut::Never => natural.min(w),
                AvailableSpace::Definite(w) => natural.min(w).max(min),
            });
            let text = self.node(id).text.clone();
            let lines = if ts.white_space.preserves_newlines() && text.contains('\n') {
                let shown = crate::text::display_text(&text, &ts);
                shown.split('\n').map(|p| {
                    if nowrap || p.is_empty() {
                        1
                    } else {
                        self.fonts.shape(p, &ts).lines(width, false, ts.cut).len().max(1)
                    }
                }).sum::<usize>().max(1)
            } else if nowrap || natural <= width + 0.01 {
                1
            } else {
                let shown = crate::text::display_text(&text, &ts);
                self.fonts.shape(&shown, &ts).lines(width, false, ts.cut).len().max(1)
            };
            Size { width, height: known.height.unwrap_or(lines as f32 * line) }
        });
        out.baselines.first = Some(ascent);
        out
    }

    /// Text fields and check boxes: their size never depends on what was typed.
    fn field_layout(&mut self, id: u32, i: LayoutInput) -> LayoutOutput {
        let ts = self.style_of(id).text;
        let (ascent, line) = self.fonts.line_metrics(&ts);
        let content = match self.node(id).tag {
            // As wide as browsers make them: room for about 20 letters.
            Tag::Input => Size { width: (ts.size * 11.5).round(), height: line },
            Tag::Textarea => Size { width: (ts.size * 13.5).round(), height: line * self.edit(id).map_or(2.0, |e| e.rows) },
            _ => Size::ZERO,
        };
        let style = self.style_of(id).layout.clone();
        let mut out = compute_leaf_layout(i, &style, |_, _| 0.0, |_, _| content);
        // What does not fit moves inside the field. It never makes the page around it wider.
        out.scrollable_overflow_rect = LayoutOutput::from_outer_size(out.size).scrollable_overflow_rect;
        if self.node(id).tag == Tag::Input {
            // One line sits in the middle, however tall the box is.
            let edge = |a: LengthPercentage, b: LengthPercentage| {
                let px = |v: LengthPercentage| LengthPercentageAuto::from(v).resolve_to_option(i.parent_size.width.unwrap_or(0.0), |_, _| 0.0).unwrap_or(0.0);
                px(a) + px(b)
            };
            let (top, bottom) = (edge(style.padding.top, style.border.top), edge(style.padding.bottom, style.border.bottom));
            out.baselines.first = Some(top + (out.size.height - top - bottom - line) / 2.0 + ascent);
        }
        out
    }

    /// Pictures keep their shape when only one side is set or limited (CSS 2.1, 10.4).
    fn picture_layout(&mut self, id: u32, i: LayoutInput) -> LayoutOutput {
        let st = &self.style_of(id).layout;
        let of = i.parent_size;
        let edge = |v: LengthPercentage| LengthPercentageAuto::from(v).resolve_to_option(of.width.unwrap_or(0.0), |_, _| 0.0).unwrap_or(0.0);
        let frame = Size {
            width: edge(st.padding.left) + edge(st.padding.right) + edge(st.border.left) + edge(st.border.right),
            height: edge(st.padding.top) + edge(st.padding.bottom) + edge(st.border.top) + edge(st.border.bottom),
        };
        let inner = if st.box_sizing == BoxSizing::BorderBox { frame } else { Size::ZERO };
        let own = i.sizing_mode == SizingMode::InherentSize;
        // A length in pixels, if it is one. Percentages of an unknown size are not.
        let dim = |v: Dimension, of: Option<f32>, cut: f32| {
            let v = match v.expand() { ExpandedDimension::Length(v) => Some(v), ExpandedDimension::Percent(p) => of.map(|o| o * p), _ => None };
            v.filter(|_| own).map(|v| (v - cut).max(0.0))
        };
        let lim = |v: LengthPercentageAuto, of: Option<f32>, cut: f32| dim(v.into(), of, cut);
        let w = i.known_dimensions.width.map(|w| (w - frame.width).max(0.0)).or(dim(st.size.width, of.width, inner.width));
        let h = i.known_dimensions.height.map(|h| (h - frame.height).max(0.0)).or(dim(st.size.height, of.height, inner.height));
        let (min_w, max_w) = (lim(st.min_size.width, of.width, inner.width).unwrap_or(0.0), lim(st.max_size.width, of.width, inner.width).unwrap_or(f32::INFINITY));
        let (min_h, max_h) = (lim(st.min_size.height, of.height, inner.height).unwrap_or(0.0), lim(st.max_size.height, of.height, inner.height).unwrap_or(f32::INFINITY));
        let bound_w = |w: f32| if i.known_dimensions.width.is_some() { w } else { w.min(max_w).max(min_w) };
        let bound_h = |h: f32| if i.known_dimensions.height.is_some() { h } else { h.min(max_h).max(min_h) };
        let ratio = st.aspect_ratio;
        let natural = self.natural_size(id).unwrap_or((0.0, 0.0));
        let (w, h) = match (w, h, ratio) {
            (Some(w), Some(h), _) => (bound_w(w), bound_h(h)),
            (Some(w), None, Some(r)) => {
                let w = bound_w(w);
                (w, bound_h(w / r))
            }
            (None, Some(h), Some(r)) => {
                let h = bound_h(h);
                (bound_w(h * r), h)
            }
            (None, None, Some(r)) => {
                let (mut w, mut h) = natural;
                if w > max_w { (w, h) = (max_w, max_w / r) }
                if h > max_h { (w, h) = (max_h * r, max_h) }
                if w < min_w { (w, h) = (min_w, min_w / r) }
                if h < min_h { (w, h) = (min_h * r, min_h) }
                (bound_w(w), bound_h(h))
            }
            (w, h, None) => (bound_w(w.unwrap_or(0.0)), bound_h(h.unwrap_or(0.0))),
        };
        LayoutOutput::from_outer_size(Size { width: w + frame.width, height: h + frame.height })
    }

    /// Stores the box of a node laid out by hand.
    pub(crate) fn set_box(&mut self, id: u32, rect: Rect, out: &LayoutOutput) {
        let b = self.style_of(id).border_width;
        let r = out.scrollable_overflow_rect;
        let n = self.node_mut(id);
        n.rect = rect;
        n.overflow = [(r.right() - rect.w + b[1] + b[3]).max(0.0), (r.bottom() - rect.h + b[0] + b[2]).max(0.0)];
    }

    /// The place for letters inside a field, relative to its box.
    pub(crate) fn field_inside(&self, id: u32) -> Rect {
        let (n, st) = (self.node(id).rect, self.style_of(id));
        let parent = self.node(id).parent;
        let of = if parent == crate::dom::NONE { 0.0 } else { self.node(parent).rect.w };
        let px = |v: LengthPercentage| LengthPercentageAuto::from(v).resolve_to_option(of, |_, _| 0.0).unwrap_or(0.0);
        let p = st.layout.padding;
        let (t, r, b, l) = (px(p.top), px(p.right), px(p.bottom), px(p.left));
        let e = st.border_width;
        Rect { x: l + e[3], y: t + e[0], w: (n.w - l - r - e[1] - e[3]).max(0.0), h: (n.h - t - b - e[0] - e[2]).max(0.0) }
    }

    /// Lines of every field, for its present width. Fields are few, so this looks at all of them.
    pub(crate) fn lay_fields(&mut self) {
        for k in 0..self.edits.len() {
            self.lay_field(self.edits[k]);
        }
    }
    pub(crate) fn lay_field(&mut self, id: u32) {
        let inside = self.field_inside(id);
        let ts = self.style_of(id).text;
        let line = self.fonts.line_metrics(&ts).1;
        let Some(mut e) = self.more_mut(id).and_then(|m| m.edit.take()) else { return };
        e.lay(inside.w, &mut self.fonts, &ts);
        let full = e.lines.len() as f32 * line;
        let multiline = e.multiline;
        self.more(id).edit = Some(e);
        if multiline {
            let b = self.style_of(id).border_width;
            let n = self.node_mut(id);
            // Padding scrolls along with the text, as in browsers.
            let pad = n.rect.h - b[0] - b[2] - inside.h;
            n.overflow = [0.0, (full + pad - (n.rect.h - b[0] - b[2])).max(0.0)];
            self.clamp_scroll(id);
        }
    }

    pub(crate) fn layout(&mut self) {
        if !self.needs_layout {
            return;
        }
        self.needs_layout = false;
        let (w, h) = self.viewport;
        // The page box: as wide as the window and at least as tall, minus its own margin, like <body>.
        let m = self.box_style(ROOT).margin;
        let px = |v: LengthPercentageAuto, of: f32| v.resolve_to_option(of, |_, _| 0.0).unwrap_or(0.0);
        let (mt, mr, mb, ml) = (px(m.top, w), px(m.right, w), px(m.bottom, w), px(m.left, w));
        let root = NodeId::from(ROOT as usize);
        let auto_height = self.box_style(ROOT).size.height.is_auto();
        let input = LayoutInput {
            run_mode: RunMode::PerformLayout,
            sizing_mode: SizingMode::InherentSize,
            axis: RequestedAxis::Both,
            known_dimensions: Size { width: Some((w - ml - mr).max(0.0)), height: None },
            known_dimensions_are_definite: Size { width: true, height: !auto_height },
            parent_size: Size { width: Some(w), height: Some(h) },
            available_space: Size { width: AvailableSpace::Definite(w), height: AvailableSpace::Definite(h) },
            vertical_margins_are_collapsible: Line::TRUE,
        };
        let mut out = self.compute_child_layout(root, input);
        // The first and last margins on the page merge with those of <body>.
        let mt = out.top_margin.collapse_with_margin(mt).resolve();
        let mb = out.bottom_margin.collapse_with_margin(mb).resolve();
        let content = out.scrollable_overflow_rect.bottom().max(out.size.height);
        let content_w = out.scrollable_overflow_rect.right().max(out.size.width);
        let mut reach = [ml + content_w, mt + content + mb];
        if !out.oof_candidates.is_empty() {
            // Placed in the window itself: `absolute` moves along with the page, `fixed` does not.
            let mut list = out.oof_candidates.take();
            list.translate(Point { x: ml, y: mt });
            let area = OofPositioningArea { size: Size { width: w, height: h }, offset: Point { x: 0.0, y: 0.0 } };
            for c in list.as_slice() {
                let fixed = self.style_of(ix(c.node)).place == crate::style::Place::Fixed;
                let r = compute_oof_layout_for_area(self, root, std::slice::from_ref(c), area, Direction::Ltr, ContainingBlockClaims::ALL);
                if !fixed {
                    reach = [reach[0].max(r.scrollable_overflow_rect.right), reach[1].max(r.scrollable_overflow_rect.bottom)];
                }
            }
        }
        let n = self.node_mut(ROOT);
        n.rect = Rect { x: ml, y: mt, w: out.size.width, h: out.size.height };
        n.overflow = [(reach[0] - w).max(0.0), (reach[1] - h).max(0.0)];
        self.lay_fields();
        self.clamp_scroll(ROOT);
    }

    /// Content may have become shorter than the current scroll position.
    fn clamp_scroll(&mut self, id: u32) {
        if self.node(id).extra.as_ref().map_or(false, |e| e.scroll != [0.0; 2]) {
            let max = self.scroll_range(id);
            let s = &mut self.extra(id).scroll;
            *s = [s[0].min(max[0]), s[1].min(max[1])];
        }
        for i in 0..self.node(id).children.len() {
            self.clamp_scroll(self.node(id).children[i]);
        }
    }
}

/// Leaf layout needs the style while the text cache is borrowed; text boxes all share one plain style.
fn style_ref(_: &Ui, _: u32) -> Style {
    crate::style::text_style()
}
