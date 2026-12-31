//! The retained node tree and the calls compiled components make to update it in place.
//! There is no virtual DOM: a render walks the existing nodes and changes only what differs.
use crate::edit::Edit;
use crate::images::Images;
use crate::inline::{Run, RUN};
use crate::store::{Dep, EffectFn, Event, Handler, Setter, Store, Task};
use crate::layers::Layers;
use crate::moves::{Alive, Move};
use crate::style::{self, Computed, Sheet, Tag, ACTIVE, CHECKED, DISABLED, FOCUS, FOCUS_VISIBLE, FOCUS_WITHIN, HOVER};
use crate::text::{FontFile, Fonts};
use crate::vector::{Drawing, Traced};
use crate::Str;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

pub(crate) const NONE: u32 = u32::MAX;

/// An element passed around as a value (`children`, or JSX kept in a variable).
pub type Element = Rc<dyn Fn(&mut Cx)>;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
impl Rect {
    pub fn intersect(&self, o: &Rect) -> Rect {
        let (x, y) = (self.x.max(o.x), self.y.max(o.y));
        Rect { x, y, w: ((self.x + self.w).min(o.x + o.w) - x).max(0.0), h: ((self.y + self.h).min(o.y + o.h) - y).max(0.0) }
    }
    pub fn join(&self, o: &Rect) -> Rect {
        let (x, y) = (self.x.min(o.x), self.y.min(o.y));
        Rect { x, y, w: (self.x + self.w).max(o.x + o.w) - x, h: (self.y + self.h).max(o.y + o.h) - y }
    }
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
    pub fn is_empty(&self) -> bool {
        self.w <= 0.0 || self.h <= 0.0
    }
}

/// Things most nodes do not have.
#[derive(Default)]
pub(crate) struct Extra {
    pub on_click: Option<Handler>,
    pub scroll: [f32; 2],
    pub more: Option<Box<More>>,
}

/// State of `<input type="range">`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Range {
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub value: f64,
    pub controlled: bool,
    pub has_value: bool,
    pub touched: bool,
}
impl Range {
    pub fn new() -> Range {
        Range { min: 0.0, max: 100.0, step: 1.0, value: 50.0, controlled: false, has_value: false, touched: false }
    }
    #[cfg(feature = "live")]
    pub fn forget_attributes(&mut self) {
        // What it stands at stays: `defaultValue` is only read when it is new.
        (self.min, self.max, self.step, self.controlled) = (0.0, 100.0, 1.0, false);
    }
    pub fn snap(&self, v: f64) -> f64 {
        if !v.is_finite() {
            return self.min;
        }
        if self.max <= self.min {
            return self.min;
        }
        let clamped = v.clamp(self.min, self.max);
        let s = if self.step > 0.0 && self.step.is_finite() {
            // The last step may end before `max`.
            let last = ((self.max - self.min) / self.step + 1e-9).floor();
            self.min + ((clamped - self.min) / self.step).round().min(last) * self.step
        } else {
            clamped
        };
        // Avoid floating point noise like 0.30000000000000004.
        (s * 1e9).round() / 1e9
    }
    pub fn current(&self) -> f64 {
        if !self.has_value && !self.touched {
            self.snap((self.min + self.max) / 2.0)
        } else {
            self.snap(self.value)
        }
    }
    pub fn fraction(&self) -> f32 {
        if self.max <= self.min {
            0.0
        } else {
            ((self.current() - self.min) / (self.max - self.min)).clamp(0.0, 1.0) as f32
        }
    }
}

/// Things few nodes have, kept apart so that lists with thousands of buttons stay small.
#[derive(Default)]
pub(crate) struct More {
    /// In the order of `On`.
    pub handlers: [Option<Handler>; 14],
    pub edit: Option<Box<Edit>>,
    pub range: Option<Range>,
    pub image: Option<Picture>,
    /// `aria-label` or `alt`.
    pub label: Option<Str>,
    /// `id` attribute (for `<label htmlFor="...">`).
    pub id: Option<Str>,
    /// `htmlFor` attribute on `<label>`.
    pub html_for: Option<Str>,
    /// `name` attribute (for `<input type="radio">` grouping).
    pub name: Option<Str>,
    /// `value` attribute on `<input type="radio">`.
    pub radio_value: Option<Str>,
    /// `aria-live`: 1 polite, 2 assertive.
    pub live: u8,
    /// `tabIndex`: 0 joins the Tab order, below 0 leaves it.
    pub tab_index: Option<i32>,
    /// `<button type="button">` inside a form.
    pub plain_button: bool,
    /// `windowButton`: which one, see `bar.rs`.
    pub window_button: u8,
    /// The `useRef` that points here.
    pub mark: Option<crate::later::NodeRef>,
    /// `style={{ ... }}`: as it was written, and what that means.
    pub worn: Option<Box<(Str, Vec<style::Decl>)>>,
    /// What the app drew itself in an `<svg>`.
    pub traced: Option<Rc<Vec<Traced>>>,
    /// `role` and the `aria-` attributes that go with it.
    pub said: Option<Box<Said>>,
    pub flow: Option<Vec<u32>>,
    /// `<VirtualList>`
    pub rows: Option<Box<crate::rows::Rows>>,
    pub runs: Vec<Run>,
    #[cfg(feature = "pictures")]
    pub heard: crate::outside::Heard,
}

/// What `role` can say. `access.rs` knows them by their place here.
pub const ROLES: [&str; 33] = [
    "alert", "alertdialog", "button", "cell", "checkbox", "columnheader", "combobox", "dialog", "group", "img", "link", "list", "listbox", "listitem", "menu", "menubar", "menuitem",
    "navigation", "option", "progressbar", "radio", "radiogroup", "region", "row", "separator", "slider", "status", "switch", "tab", "table", "tablist", "tabpanel", "tooltip",
];

/// What an element says it is, for people who cannot see it.
#[derive(Clone, Copy, Default)]
pub(crate) struct Said {
    /// Place in `ROLES`, counted from 1.
    pub role: u8,
    /// `aria-checked` or `aria-pressed`, `aria-selected` and `aria-expanded`
    pub on: [Option<bool>; 3],
    /// `aria-valuenow`, `aria-valuemin` and `aria-valuemax`
    pub value: [Option<f64>; 3],
}

#[derive(Clone, Copy, PartialEq)]
pub enum On {
    Change, KeyDown, KeyUp, Submit, Focus, Blur, ContextMenu,
    DoubleClick, MouseDown, MouseUp, MouseMove, MouseEnter, MouseLeave, Scroll,
}

#[derive(Clone, Copy, PartialEq, Default)]
pub(crate) struct Picture {
    /// Number of the file, if it is known.
    pub file: Option<u16>,
    pub width: Option<f32>,
    pub height: Option<f32>,
    /// Made of shapes: `<svg>`, or a file of that kind.
    pub drawing: Option<&'static Drawing>,
}

pub(crate) struct Node {
    pub parent: u32,
    pub tag: Tag,
    pub state: u8,
    pub site: u32,
    pub key: u64,
    /// Never used twice, unlike the node's number.
    #[cfg_attr(not(feature = "reader-tree"), allow(dead_code))]
    pub serial: u32,
    pub classes: u32,
    pub style: u32,
    pub children: Vec<u32>,
    pub text: Str,
    /// Text only: width on one line and width of the longest word.
    pub text_width: [f32; 2],
    pub extra: Option<Box<Extra>>,
    pub rect: Rect,
    /// How far the content can scroll.
    pub overflow: [f32; 2],
    pub cache: crate::layout::SmallCache,
}

pub struct Ui {
    pub(crate) nodes: Vec<Node>,
    free: Vec<u32>,
    pub(crate) sheet: &'static Sheet,
    pub(crate) styles: Vec<Computed>,
    /// Linear `calc(px + pct * basis)` entries referenced by Taffy `CalcHandle`s.
    pub(crate) calcs: std::cell::RefCell<Vec<(f32, f32)>>,
    text_boxes: taffy::Style,
    pub(crate) class_sets: Vec<Box<[u16]>>,
    pub(crate) fonts: Fonts,
    pub(crate) viewport: (f32, f32),
    pub(crate) needs_layout: bool,
    pub(crate) needs_paint: bool,
    /// Whether the last look at the rules asked which of its siblings an element is.
    asked_place: std::cell::Cell<bool>,
    /// The part of the window to draw again when the rest is as it was, in CSS pixels.
    pub(crate) part: Option<Rect>,
    pub(crate) hovered: u32,
    pub(crate) pressed: u32,
    pub(crate) focused: u32,
    /// Asked for with `autoFocus` during this render.
    pub(crate) want_focus: Option<u32>,
    /// The focused node went away during this render.
    focus_lost: bool,
    /// Open dialogs that took the focus, and what had it before.
    before: Vec<(u32, u32)>,
    pub(crate) edits: Vec<u32>,
    /// What has a `ref`.
    marked: Vec<u32>,
    pub(crate) images: Images,
    pub(crate) drawings: &'static [(&'static str, &'static Drawing)],
    /// When transitions were last moved on.
    pub(crate) moved_at: f64,
    /// Every `<VirtualList>`, and check boxes that people ticked and no app looks after.
    pub(crate) lists: Vec<u32>,
    /// A screen reader listens, so long lists hold a window's height more on both sides.
    pub(crate) read: bool,
    pub(crate) touched_boxes: Vec<u32>,
    /// Whether the window is the one being typed into.
    pub(crate) active: bool,
    pub(crate) caret_on: bool,
    serial: u32,
    styles_kept: usize,
    warned_duplicate_key: bool,
    /// Text selected on the page.
    pub(crate) picked: Option<crate::select::Picked>,
    /// The menu that is open.
    pub(crate) menu: Option<crate::menu::Menu>,
    /// What is drawn on its own and in which order. Worked out again when something moved.
    pub(crate) layers: Layers,
    /// Nodes on their way from one style to another.
    pub(crate) moving: Vec<Move>,
    pub(crate) alive: Vec<Alive>,
    pub(crate) shades: crate::paint::shade::Kept,
    /// Nobody can see the window, so what goes on without an end can wait.
    pub(crate) asleep: bool,
    /// Which `@media` hold, one bit each.
    pub(crate) media_on: u64,
    /// Places in `styles` that a moving node has just left.
    pub(crate) left_styles: Vec<u32>,
    pub(crate) spare_styles: Vec<u32>,
    /// Milliseconds since the start, for transitions.
    pub(crate) now: f64,
    /// Changes of style happen at once: while the window changes its size, for new nodes, and when the
    /// system asks for less movement.
    pub(crate) still: bool,
    pub(crate) calm: bool,
    /// Whether the window fills the screen, for what one of its buttons is called.
    pub(crate) maximized: bool,
    /// The system, or the app itself, wants dark colours.
    pub(crate) dark: bool,
    /// Nodes with a higher number were made in this render.
    born: u32,
    /// Nodes whose scroll position changed and still need an `onScroll` event.
    pub(crate) scrolled: Vec<u32>,
    /// What `recur dev` has to say, at the bottom of the window.
    #[cfg(feature = "live")]
    pub(crate) notice: Vec<String>,
}

pub(crate) const ROOT: u32 = 0;

impl Ui {
    /// The size of a picture: from CSS, else from its attributes, else from the file itself.
    fn picture_style(&self, id: u32, c: &mut Computed) {
        let p = self.more_of(id).and_then(|m| m.image).unwrap_or_default();
        let natural = self.natural_size(id);
        let auto = (c.layout.size.width.is_auto(), c.layout.size.height.is_auto());
        if let (true, Some(w)) = (auto.0, p.width) {
            c.layout.size.width = taffy::Dimension::length(w);
        }
        if let (true, Some(h)) = (auto.1, p.height) {
            c.layout.size.height = taffy::Dimension::length(h);
        }
        if self.node(id).tag == Tag::Svg && auto == (true, true) && p.width.is_none() && p.height.is_none() {
            // Nothing says how large it is, so it takes all the width there is, as in browsers.
            c.layout.size.width = taffy::Dimension::percent(1.0);
        }
        if c.layout.box_sizing == taffy::BoxSizing::BorderBox {
            // The picture keeps its shape inside of the padding and the border, so say its size without them.
            // With other limits on it, or parts in percent, it stays as it is.
            let l = &mut c.layout;
            let px = |v: taffy::LengthPercentage| { let v = v.into_raw(); if v.tag() == taffy::CompactLength::LENGTH_TAG { v.value() } else { f32::NAN } };
            let (x, y) = (px(l.padding.left) + px(l.padding.right) + px(l.border.left) + px(l.border.right), px(l.padding.top) + px(l.padding.bottom) + px(l.border.top) + px(l.border.bottom));
            let fits = |v: &taffy::Dimension| v.is_auto() || v.tag() == taffy::CompactLength::LENGTH_TAG;
            let free = l.min_size.width.is_auto() && l.min_size.height.is_auto() && l.max_size.width.is_auto() && l.max_size.height.is_auto();
            if x + y > 0.0 && free && fits(&l.size.width) && fits(&l.size.height) {
                for (v, by) in [(&mut l.size.width, x), (&mut l.size.height, y)] {
                    if !v.is_auto() {
                        *v = taffy::Dimension::length((v.value() - by).max(0.0));
                    }
                }
                l.box_sizing = taffy::BoxSizing::ContentBox;
            }
        }
        c.layout.aspect_ratio = match (natural, p.width, p.height) {
            (Some((w, h)), ..) => Some(w / h),
            (None, Some(w), Some(h)) if w > 0.0 && h > 0.0 => Some(w / h),
            _ => None,
        };
    }

    /// The size and shape a picture has by itself.
    pub(crate) fn natural_size(&self, id: u32) -> Option<(f32, f32)> {
        let p = self.more_of(id)?.image?;
        match (p.file, p.drawing) {
            (Some(f), _) => {
                let (w, h) = self.images.size(f)?;
                Some((w as f32, h as f32))
            }
            (_, Some(d)) => Some((d.size[0], d.size[1])),
            _ => None,
        }
    }

    pub(crate) fn look_at_media(&self) -> u64 {
        let holds = |m: &&[&[style::Cond]]| m.iter().any(|all| all.iter().all(|c| c.holds(self.viewport, self.calm, self.dark)));
        self.sheet.media.iter().enumerate().filter(|(_, m)| holds(m)).fold(0, |a, (i, _)| a | 1 << i)
    }
    /// Without anything that moves by itself, for people who asked their system for that.
    pub(crate) fn set_calm(&mut self, on: bool) {
        if std::mem::replace(&mut self.calm, on) != on {
            self.media_on = self.look_at_media();
            self.restyle_tree(ROOT, true);
        }
    }

    pub(crate) fn set_dark(&mut self, on: bool) {
        if std::mem::replace(&mut self.dark, on) != on && self.sheet.minds_dark() {
            self.media_on = self.look_at_media();
            // Everything at once: a page that fades from one to the other is hard to look at.
            let was = std::mem::replace(&mut self.still, true);
            self.restyle_tree(ROOT, true);
            self.still = was;
            self.needs_paint = true;
        }
    }
    /// Whether what the app says nothing about is dark.
    pub(crate) fn is_dark(&self) -> bool {
        self.sheet.scheme == 2 || self.sheet.scheme == 1 && self.dark
    }

    pub(crate) fn new(sheet: &'static Sheet, fonts: &[FontFile], images: Images, viewport: (f32, f32)) -> Ui {
        let mut ui = Ui {
            nodes: Vec::new(),
            free: Vec::new(),
            sheet,
            styles: Vec::new(),
            calcs: std::cell::RefCell::new(Vec::new()),
            text_boxes: style::text_style(),
            class_sets: vec![Box::new([])],
            fonts: Fonts::new(fonts),
            viewport,
            needs_layout: true,
            needs_paint: true,
            asked_place: std::cell::Cell::new(false),
            part: None,
            hovered: NONE,
            pressed: NONE,
            focused: NONE,
            want_focus: None,
            focus_lost: false, before: Vec::new(),
            marked: Vec::new(),
            edits: Vec::new(),
            images,
            drawings: &[],
            moved_at: f64::MIN,
            lists: Vec::new(),
            read: false,
            touched_boxes: Vec::new(),
            active: true,
            caret_on: true,
            serial: 0,
            styles_kept: 0,
            warned_duplicate_key: false,
            picked: None,
            menu: None,
            layers: Layers::default(),
            moving: Vec::new(),
            alive: Vec::new(),
            shades: Default::default(),
            asleep: false,
            media_on: 0,
            left_styles: Vec::new(),
            spare_styles: Vec::new(),
            now: 0.0,
            still: false,
            calm: false,
            dark: false,
            maximized: false,
            born: 0,
            scrolled: Vec::new(),
            #[cfg(feature = "live")]
            notice: Vec::new(),
        };
        ui.media_on = ui.look_at_media();
        ui.create(NONE, Tag::Body, 0, 0, 0);
        ui
    }

    pub(crate) fn node(&self, id: u32) -> &Node {
        &self.nodes[id as usize]
    }
    pub(crate) fn node_mut(&mut self, id: u32) -> &mut Node {
        &mut self.nodes[id as usize]
    }
    pub(crate) fn style_of(&self, id: u32) -> &Computed {
        &self.styles[self.node(id).style as usize]
    }
    pub(crate) fn box_style(&self, id: u32) -> &taffy::Style {
        if id & RUN != 0 || self.node(id).tag == Tag::Text { &self.text_boxes } else { &self.style_of(id).layout }
    }
    pub(crate) fn extra(&mut self, id: u32) -> &mut Extra {
        self.node_mut(id).extra.get_or_insert_with(Default::default)
    }
    pub(crate) fn more(&mut self, id: u32) -> &mut More {
        self.extra(id).more.get_or_insert_with(Default::default)
    }
    pub(crate) fn more_mut(&mut self, id: u32) -> Option<&mut More> {
        self.node_mut(id).extra.as_mut()?.more.as_deref_mut()
    }
    pub(crate) fn more_of(&self, id: u32) -> Option<&More> {
        self.node(id).extra.as_ref()?.more.as_deref()
    }
    pub(crate) fn edit(&self, id: u32) -> Option<&Edit> {
        self.more_of(id)?.edit.as_deref()
    }
    pub(crate) fn edit_mut(&mut self, id: u32) -> Option<&mut Edit> {
        self.more_mut(id)?.edit.as_deref_mut()
    }
    pub(crate) fn range(&self, id: u32) -> Option<&Range> {
        self.more_of(id)?.range.as_ref()
    }
    pub(crate) fn range_mut(&mut self, id: u32) -> Option<&mut Range> {
        self.more_mut(id)?.range.as_mut()
    }
    /// First node in tree order whose `id` attribute matches `target`.
    pub(crate) fn find_by_id(&self, target: &str) -> Option<u32> {
        fn go(ui: &Ui, id: u32, target: &str) -> Option<u32> {
            if ui.more_of(id).and_then(|m| m.id.as_deref()) == Some(target) {
                return Some(id);
            }
            for &c in &ui.node(id).children {
                if let Some(hit) = go(ui, c, target) {
                    return Some(hit);
                }
            }
            None
        }
        if target.is_empty() { None } else { go(self, ROOT, target) }
    }
    /// All `<input type="radio">` nodes in the same group (same non-empty `name` inside the same `<form>` or document).
    pub(crate) fn radio_group(&self, id: u32) -> Vec<u32> {
        let Some(name) = self.more_of(id).and_then(|m| m.name.as_deref()).filter(|n| !n.is_empty()) else {
            return vec![id];
        };
        let scope = self.nearest(id, |i| self.node(i).tag == Tag::Form).unwrap_or(ROOT);
        let mut out = Vec::new();
        fn go(ui: &Ui, at: u32, scope: u32, name: &str, out: &mut Vec<u32>) {
            let n = ui.node(at);
            if at != scope && n.tag == Tag::Form {
                return;
            }
            if ui.style_of(at).layout.display == taffy::Display::None {
                return;
            }
            if n.tag == Tag::Radio && ui.more_of(at).and_then(|m| m.name.as_deref()) == Some(name) {
                out.push(at);
            }
            for &c in &n.children {
                go(ui, c, scope, name, out);
            }
        }
        go(self, scope, scope, name, &mut out);
        out
    }
    /// Children as the layout sees them: blocks, texts on their own, and runs.
    pub(crate) fn flow(&self, id: u32) -> &[u32] {
        self.more_of(id).and_then(|m| m.flow.as_deref()).unwrap_or(&self.node(id).children)
    }
    pub(crate) fn scroll_of(&self, id: u32) -> [f32; 2] {
        self.node(id).extra.as_ref().map_or([0.0; 2], |e| e.scroll)
    }

    fn create(&mut self, parent: u32, tag: Tag, site: u32, key: u64, classes: u32) -> u32 {
        self.serial += 1;
        let extra = if tag.is_edit() {
            let edit = Edit::new(tag == Tag::Textarea);
            Some(Box::new(Extra { more: Some(Box::new(More { edit: Some(Box::new(edit)), ..Default::default() })), ..Default::default() }))
        } else if tag == Tag::Range {
            Some(Box::new(Extra { more: Some(Box::new(More { range: Some(Range::new()), ..Default::default() })), ..Default::default() }))
        } else {
            None
        };
        let n = Node {
            parent, tag, state: 0, site, key, serial: self.serial, classes, style: 0,
            children: Vec::new(), text: Str::EMPTY, text_width: [0.0; 2], extra,
            rect: Rect::default(), overflow: [0.0; 2], cache: Default::default(),
        };
        let id = if let Some(id) = self.free.pop() {
            self.nodes[id as usize] = n;
            id
        } else {
            self.nodes.push(n);
            self.nodes.len() as u32 - 1
        };
        if tag.is_edit() {
            self.edits.push(id);
        }
        self.restyle(id);
        id
    }

    fn remove(&mut self, id: u32) {
        for c in std::mem::take(&mut self.node_mut(id).children) {
            self.remove(c);
        }
        let n = self.node_mut(id);
        if let Some(m) = n.extra.take().and_then(|e| e.more?.mark) {
            // Another element may have taken it over already.
            if m.0.node.get() == id {
                m.0.node.set(NONE);
            }
        }
        n.text = Str::EMPTY;
        let parent = std::mem::replace(&mut n.parent, NONE);
        // The nearest surviving parent takes over, so its own hover state can still be cleared later.
        if self.hovered == id { self.hovered = parent }
        if self.pressed == id { self.pressed = parent }
        if self.focused == id {
            self.focused = NONE;
            self.focus_lost = true;
        }
        if self.want_focus == Some(id) { self.want_focus = None }
        self.before.retain(|b| b.1 != id);
        if let Some(i) = self.before.iter().position(|b| b.0 == id) {
            let (_, back) = self.before.remove(i);
            if self.focus_lost && self.want_focus.is_none() && self.can_focus(back) { self.want_focus = Some(back) }
        }
        if self.picked.is_some_and(|p| p.anchor.node == id || p.focus.node == id) { self.picked = None }
        self.marked.retain(|&e| e != id);
        self.edits.retain(|&e| e != id);
        self.lists.retain(|&e| e != id);
        self.touched_boxes.retain(|&e| e != id);
        self.scrolled.retain(|&e| e != id);
        if !self.moving.is_empty() || !self.alive.is_empty() {
            self.stop_all(id);
        }
        self.free.push(id);
    }

    /// Forgets measured sizes of a node and everything above it.
    pub(crate) fn invalidate(&mut self, mut id: u32) {
        self.needs_layout = true;
        self.needs_paint = true;
        self.layers.stale = true;
        while id != NONE {
            let n = self.node_mut(id);
            n.cache.clear();
            id = n.parent;
        }
    }

    /// 1-based position among element siblings (skipping `Tag::Text`), and total element siblings.
    fn element_position(&self, id: u32) -> (usize, usize) {
        self.asked_place.set(true);
        let parent = self.node(id).parent;
        if parent == NONE {
            return (1, 1);
        }
        let (mut pos, mut total) = (0usize, 0usize);
        for &c in &self.node(parent).children {
            if self.node(c).tag != Tag::Text {
                total += 1;
                if c == id {
                    pos = total;
                }
            }
        }
        // Most rows of a long list do not exist, but they count.
        self.rows_of(parent).and_then(|r| r.position(pos)).unwrap_or((pos, total))
    }

    /// Previous element sibling (skipping `Tag::Text`), if any.
    fn prev_element_sibling(&self, id: u32) -> Option<u32> {
        self.asked_place.set(true);
        let parent = self.node(id).parent;
        if parent == NONE {
            return None;
        }
        let mut prev = None;
        for &c in &self.node(parent).children {
            if c == id {
                return prev;
            }
            if self.node(c).tag != Tag::Text {
                prev = Some(c);
            }
        }
        None
    }

    fn matches_nth(a: i16, b: i16, index: usize) -> bool {
        if index == 0 {
            return false;
        }
        let (idx, a, b) = (index as i32, a as i32, b as i32);
        if a == 0 {
            idx == b
        } else {
            let diff = idx - b;
            diff % a == 0 && diff / a >= 0
        }
    }

    fn matches_check(&self, check: style::Check, id: u32) -> bool {
        match check {
            style::Check::First => {
                let (pos, _) = self.element_position(id);
                pos == 1
            }
            style::Check::Last => {
                let (pos, total) = self.element_position(id);
                pos > 0 && pos == total
            }
            style::Check::Only => {
                let (pos, total) = self.element_position(id);
                pos == 1 && total == 1
            }
            style::Check::Empty => self.node(id).children.iter().all(|&c| {
                let cn = self.node(c);
                cn.tag == Tag::Text && cn.text.is_empty()
            }),
            style::Check::Nth(a, b) => {
                let (pos, _) = self.element_position(id);
                Self::matches_nth(a, b, pos)
            }
            style::Check::NthLast(a, b) => {
                let (pos, total) = self.element_position(id);
                pos > 0 && Self::matches_nth(a, b, total + 1 - pos)
            }
            style::Check::Not(inner) => !self.matches(inner, id, false),
        }
    }

    fn matches(&self, c: &style::Compound, id: u32, own: bool) -> bool {
        let n = self.node(id);
        // The built-in rules tell text fields and check boxes apart; `input` in an app means both.
        c.tag.map_or(true, |t| t == n.tag || !own && t == n.tag.selector())
            && n.state & c.states == c.states
            && c.classes.iter().all(|k| self.class_sets[n.classes as usize].contains(k))
            && c.checks.iter().all(|&k| self.matches_check(k, id))
    }

    fn rule_applies(&self, r: &style::Rule, id: u32, own: bool) -> bool {
        let last = r.parts.len() - 1;
        (r.media == 0 || self.media_on >> (r.media - 1) & 1 != 0) && self.matches(&r.parts[last], id, own) && self.chain_match(r, last, id)
    }

    fn chain_match(&self, r: &style::Rule, part: usize, id: u32) -> bool {
        if part == 0 {
            return true;
        }
        match r.comb[part - 1] {
            style::Comb::Desc => {
                let mut p = self.node(id).parent;
                while p != NONE {
                    if self.matches(&r.parts[part - 1], p, false) && self.chain_match(r, part - 1, p) {
                        return true;
                    }
                    p = self.node(p).parent;
                }
                false
            }
            style::Comb::Child => {
                let p = self.node(id).parent;
                p != NONE && self.matches(&r.parts[part - 1], p, false) && self.chain_match(r, part - 1, p)
            }
            style::Comb::Next => {
                let Some(prev) = self.prev_element_sibling(id) else { return false };
                self.matches(&r.parts[part - 1], prev, false) && self.chain_match(r, part - 1, prev)
            }
            style::Comb::Later => {
                let mut prev = self.prev_element_sibling(id);
                while let Some(s) = prev {
                    if self.matches(&r.parts[part - 1], s, false) && self.chain_match(r, part - 1, s) {
                        return true;
                    }
                    prev = self.prev_element_sibling(s);
                }
                false
            }
        }
    }

    /// The style that the rules give a node, and `more` after them.
    pub(crate) fn ask_style(&self, id: u32, more: Option<&'static [style::Decl]>) -> Computed {
        let n = self.node(id);
        let dark: &[style::Rule] = if self.is_dark() { style::dark_defaults() } else { &[] };
        let decls = style::defaults().iter().chain(dark).filter(|r| self.rule_applies(r, id, true)).chain(self.sheet.rules.iter().filter(|r| self.rule_applies(r, id, false))).map(|r| r.decls);
        let p = if n.parent == NONE { None } else { Some(self.style_of(n.parent)) };
        let worn = self.more_of(id).and_then(|m| m.worn.as_ref()).map(|w| &w.1[..]);
        let mut c = style::compute(n.tag, p, decls.chain(worn).chain(more), self.viewport, &self.calcs);
        if matches!(n.tag, Tag::Img | Tag::Svg) {
            self.picture_style(id, &mut c);
        }
        c
    }

    /// Tells every `ref` where its element is now.
    pub(crate) fn note_places(&self) {
        for &id in &self.marked {
            // Another element may have taken it over.
            if let Some(m) = self.more_of(id).and_then(|m| m.mark.as_ref()).filter(|m| m.0.node.get() == id) {
                let r = self.seen_box(id);
                m.0.at.set([r.x, r.y, r.w, r.h]);
            }
        }
    }

    /// Picks the style again and says what children have to know about it.
    pub(crate) fn restyle(&mut self, id: u32) -> Change {
        if self.node(id).tag == Tag::Text {
            // Text shares its parent's entry; only the text half of it is used.
            return self.point_to(id, self.node(self.node(id).parent).style);
        }
        let mut c = self.ask_style(id, None);
        if !self.moving.is_empty() || !c.transitions.is_empty() {
            let known = !self.still && !self.calm && self.node(id).serial <= self.born;
            self.set_moving(id, &mut c, known);
        }
        if !self.alive.is_empty() || !c.animations.is_empty() {
            self.set_alive(id, &mut c);
        }
        self.put_style(id, c)
    }

    /// Gives a node a style that is ready.
    pub(crate) fn put_style(&mut self, id: u32, c: Computed) -> Change {
        let old = self.node(id).style as usize;
        // The very first node has none yet.
        if let Some(a) = self.styles.get(old).filter(|a| c.own != 0 && c.own == a.own && a.same_for_children(&c)) {
            // It keeps its place, so that nothing around it has to be looked at.
            if *a == c {
                return Change::Nothing;
            }
            let new_box = a.layout != c.layout || a.outer != c.outer || a.order != c.order;
            self.layers.stale |= a.layer != c.layer || a.context != c.context || a.z != c.z;
            self.layers.saw(&c);
            self.styles[old] = c;
            self.needs_paint = true;
            if new_box {
                self.invalidate(id);
            }
            return Change::Own;
        }
        let index = self.place_style(c);
        self.point_to(id, index)
    }

    fn point_to(&mut self, id: u32, index: u32) -> Change {
        let tag = self.node(id).tag;
        let old = std::mem::replace(&mut self.node_mut(id).style, index);
        if old == index {
            return Change::Nothing;
        }
        self.needs_paint = true;
        let (a, b) = (&self.styles[old as usize], &self.styles[index as usize]);
        let new_box = tag != Tag::Text && (a.layout != b.layout || a.outer != b.outer || a.order != b.order || (a.text != b.text && (tag.is_edit() || self.more_of(id).map_or(false, |m| !m.runs.is_empty()))));
        let new_text = tag == Tag::Text && !a.text.same_metrics(&b.text);
        let same_layers = a.layer == b.layer && a.context == b.context && a.z == b.z;
        let change = if a.same_for_children(b) { Change::Own } else { Change::Inherited };
        if a.own != 0 && tag != Tag::Text {
            // Texts inside still point there; it is free from the next frame on.
            self.left_styles.push(old);
        }
        self.layers.stale |= !same_layers;
        if new_text {
            self.measure_text(id);
        }
        if new_box || new_text {
            self.invalidate(id);
        }
        change
    }

    /// Finds the place of a style, or makes one.
    fn place_style(&mut self, c: Computed) -> u32 {
        if c.own == 0 {
            if let Some(i) = self.styles.iter().position(|s| *s == c) {
                return i as u32;
            }
        }
        self.layers.saw(&c);
        match self.spare_styles.pop() {
            Some(i) => {
                self.styles[i as usize] = c;
                i
            }
            None => {
                self.styles.push(c);
                self.styles.len() as u32 - 1
            }
        }
    }

    /// Restyles a subtree, stopping where nothing can have changed.
    pub(crate) fn restyle_tree(&mut self, id: u32, all: bool) {
        let change = self.restyle(id);
        if change == Change::Nothing && !all {
            return;
        }
        for i in 0..self.node(id).children.len() {
            let c = self.node(id).children[i];
            if all || change == Change::Inherited || self.node(c).tag == Tag::Text {
                self.restyle_tree(c, all);
            }
        }
    }

    pub(crate) fn measure_text(&mut self, id: u32) {
        let text = self.node(id).text.clone();
        let ts = self.style_of(id).text;
        let shown = crate::text::display_text(&text, &ts);
        let s = self.fonts.shape(&shown, &ts);
        self.node_mut(id).text_width = [s.width, s.min_width];
    }

    pub(crate) fn set_state(&mut self, id: u32, bit: u8, on: bool) {
        let n = self.node_mut(id);
        let new = if on { n.state | bit } else { n.state & !bit };
        if new != n.state && n.tag != Tag::Text {
            n.state = new;
            let outer = self.sheet.outer_states & bit != 0;
            self.restyle_tree(id, outer);
            if outer && self.sheet.has_structural {
                let parent = self.node(id).parent;
                if parent != NONE {
                    let mut seen = false;
                    let siblings: Vec<u32> = self.node(parent).children.iter().copied().filter(|&c| {
                        if c == id { seen = true; false } else { seen && self.node(c).tag != Tag::Text }
                    }).collect();
                    for s in siblings {
                        self.restyle_tree(s, true);
                    }
                }
            }
        }
    }

    pub(crate) fn resize(&mut self, viewport: (f32, f32)) {
        if self.viewport == viewport {
            return;
        }
        self.viewport = viewport;
        let media = self.look_at_media();
        if std::mem::replace(&mut self.media_on, media) != media || self.styles.iter().any(|s| s.uses_viewport) {
            self.still = true;
            self.restyle_tree(ROOT, true);
            self.still = false;
        }
        self.invalidate(ROOT);
        self.sweep_styles();
    }

    /// Sizes in `vh` and the like make new styles whenever the window changes. Drops those that no
    /// node uses any more, once there are clearly too many.
    pub(crate) fn sweep_styles(&mut self) {
        if self.styles.len() < 64 || self.styles.len() < self.styles_kept * 2 {
            return;
        }
        let mut new = vec![u32::MAX; self.styles.len()];
        let mut kept = Vec::new();
        let mut old: Vec<Option<Computed>> = std::mem::take(&mut self.styles).into_iter().map(Some).collect();
        let mut stack = vec![ROOT];
        while let Some(id) = stack.pop() {
            let s = self.nodes[id as usize].style as usize;
            if let Some(c) = old[s].take() {
                new[s] = kept.len() as u32;
                kept.push(c);
            }
            self.nodes[id as usize].style = new[s];
            stack.extend(&self.nodes[id as usize].children);
        }
        self.styles_kept = kept.len();
        self.styles = kept;
        self.spare_styles.clear();
        self.left_styles.clear();
        self.layers.look(&self.styles);
    }

    fn class_set(&mut self, set: &[u16]) -> u32 {
        match self.class_sets.iter().position(|s| **s == *set) {
            Some(i) => i as u32,
            None => {
                self.class_sets.push(set.into());
                self.class_sets.len() as u32 - 1
            }
        }
    }

    /// Updates `:hover` state and returns `(left, entered)` nodes in browser dispatch order.
    pub(crate) fn hover_diff(&mut self, target: u32) -> (Vec<u32>, Vec<u32>) {
        if self.hovered == target {
            return (Vec::new(), Vec::new());
        }
        let old = std::mem::replace(&mut self.hovered, target);
        let (a, b) = (self.chain(old), self.chain(target));
        let left: Vec<u32> = a.iter().copied().filter(|i| !b.contains(i)).collect();
        let entered: Vec<u32> = b.iter().rev().copied().filter(|i| !a.contains(i)).collect();
        for &id in &left {
            self.set_state(id, HOVER, false);
        }
        for &id in &entered {
            self.set_state(id, HOVER, true);
        }
        (left, entered)
    }
    pub(crate) fn press(&mut self, target: u32) {
        let old = std::mem::replace(&mut self.pressed, target);
        self.move_state(old, target, ACTIVE);
    }
    pub(crate) fn chain(&self, mut id: u32) -> Vec<u32> {
        let mut v = Vec::new();
        while id != NONE {
            v.push(id);
            id = self.node(id).parent;
        }
        v
    }
    pub(crate) fn is_disabled(&self, id: u32) -> bool {
        self.chain(id).iter().any(|&i| self.node(i).state & DISABLED != 0)
    }
    fn move_state(&mut self, old: u32, new: u32, bit: u8) {
        let (a, b) = (self.chain(old), self.chain(new));
        for id in a.iter().filter(|i| !b.contains(i)) {
            self.set_state(*id, bit, false);
        }
        for id in b.iter().rev().filter(|i| !a.contains(i)) {
            self.set_state(*id, bit, true);
        }
    }

    /// Runs click handlers from the clicked node outwards. Returns whether the usual effect of the
    /// click should follow.
    pub(crate) fn click(&mut self, target: u32, store: &mut Store) -> bool {
        self.click_with(target, &Event::default(), store)
    }
    pub(crate) fn click_with(&mut self, target: u32, ev: &Event, store: &mut Store) -> bool {
        let chain = self.chain(target);
        if chain.iter().any(|&i| self.node(i).state & DISABLED != 0) {
            return false;
        }
        let handlers: Vec<Handler> = chain.iter().filter_map(|&i| self.node(i).extra.as_ref()?.on_click.clone()).collect();
        for h in handlers {
            h(store, ev);
            if ev.stopped.get() {
                break;
            }
        }
        !ev.prevented.get()
    }

    /// Runs the handlers for another kind of event, from a node outwards.
    pub(crate) fn send(&mut self, target: u32, kind: On, ev: &Event, store: &mut Store) {
        let handlers: Vec<Handler> = self.chain(target).iter().filter_map(|&i| self.more_of(i)?.handlers[kind as usize].clone()).collect();
        for h in handlers {
            h(store, ev);
            if ev.stopped.get() {
                break;
            }
        }
    }
    /// Runs pointer handlers from a node outwards, but none in disabled subtrees. Returns whether nothing stopped what follows by itself, such as moving the focus.
    pub(crate) fn send_pointer(&mut self, target: u32, kind: On, ev: &Event, store: &mut Store) -> bool {
        let chain = self.chain(target);
        if chain.iter().any(|&i| self.node(i).state & DISABLED != 0) {
            return true;
        }
        let handlers: Vec<Handler> = chain.iter().filter_map(|&i| self.more_of(i)?.handlers[kind as usize].clone()).collect();
        for h in handlers {
            h(store, ev);
            if ev.stopped.get() {
                break;
            }
        }
        !ev.prevented.get()
    }
    /// Runs a non-bubbling event handler on a single node (e.g., `mouseenter`, `mouseleave`, `scroll`).
    pub(crate) fn send_direct(&self, target: u32, kind: On, ev: &Event, store: &mut Store) {
        if let Some(h) = self.more_of(target).and_then(|m| m.handlers[kind as usize].clone()) {
            h(store, ev);
        }
    }

    // ---- focus ----

    pub(crate) fn can_focus(&self, id: u32) -> bool {
        let n = self.node(id);
        self.style_of(id).visible && n.state & DISABLED == 0 && (matches!(n.tag, Tag::Button | Tag::Input | Tag::Textarea | Tag::Checkbox | Tag::Radio | Tag::Range) || self.more_of(id).map_or(false, |m| m.tab_index.is_some()))
    }

    /// Moves the focus without telling the app. `visible` asks for the ring around it.
    pub(crate) fn set_focus(&mut self, id: u32, visible: bool) {
        let old = std::mem::replace(&mut self.focused, id);
        // A dialog gives the focus back when it closes, as <dialog> does in browsers.
        if old != NONE && id != NONE {
            let asks = |i: u32| self.more_of(i).and_then(|m| m.said.as_ref()).and_then(|s| ROLES.get((s.role as usize).wrapping_sub(1))).is_some_and(|r| r.ends_with("dialog"));
            if let Some(d) = self.nearest(id, asks).filter(|d| !self.chain(old).contains(d) && !self.before.iter().any(|b| b.0 == *d)) {
                self.before.push((d, old));
            }
        }
        if old != NONE && old != id {
            self.set_state(old, FOCUS, false);
            self.set_state(old, FOCUS_VISIBLE, false);
            if let Some(e) = self.edit_mut(old) {
                e.compose("", None);
                e.shift = 0.0;
                e.select(e.caret, e.caret);
            }
        }
        if id != NONE {
            self.set_state(id, FOCUS, true);
            self.set_state(id, FOCUS_VISIBLE, visible || self.node(id).tag.is_edit());
        }
        self.move_state(old, id, FOCUS_WITHIN);
        self.needs_paint = true;
    }

    /// After a render that removed the focused node, its former parents no longer hold the focus.
    pub(crate) fn settle_focus(&mut self) {
        if std::mem::take(&mut self.focus_lost) {
            let inside = self.chain(self.focused);
            let mut stack = vec![ROOT];
            while let Some(id) = stack.pop() {
                if self.node(id).state & FOCUS_WITHIN != 0 && !inside.contains(&id) {
                    self.set_state(id, FOCUS_WITHIN, false);
                }
                stack.extend(&self.node(id).children);
            }
        }
        if self.focused != NONE && !self.can_focus(self.focused) {
            self.set_focus(NONE, false);
        }
    }

    /// Everything Tab stops at, in the order it is written. What has the focus is always there, so that
    /// Tab goes on from it also when it has `tabIndex={-1}`.
    pub(crate) fn tab_stops(&self) -> Vec<u32> {
        fn go(ui: &Ui, id: u32, out: &mut Vec<u32>) {
            let n = ui.node(id);
            if n.tag == Tag::Text || ui.style_of(id).layout.display == taffy::Display::None {
                return;
            }
            if ui.can_focus(id) && ui.more_of(id).and_then(|m| m.tab_index).map_or(true, |t| t >= 0 || id == ui.focused) {
                out.push(id);
            }
            n.children.iter().for_each(|&c| go(ui, c, out));
        }
        let mut v = Vec::new();
        go(self, ROOT, &mut v);
        v
    }

    /// The nearest node upwards, itself included, for which `f` holds.
    pub(crate) fn nearest(&self, id: u32, f: impl Fn(u32) -> bool) -> Option<u32> {
        self.chain(id).into_iter().find(|&i| f(i))
    }
    pub(crate) fn first_inside(&self, id: u32, f: &dyn Fn(u32) -> bool) -> Option<u32> {
        self.node(id).children.iter().find_map(|&c| if f(c) { Some(c) } else { self.first_inside(c, f) })
    }

    /// Scrolls every box around a place so that it can be seen. The place is in window coordinates.
    pub(crate) fn reveal(&mut self, from: u32, mut r: Rect) {
        let mut id = from;
        while id != NONE {
            let max = self.scroll_range(id);
            if max != [0.0; 2] {
                let view = if id == ROOT {
                    Rect { x: 0.0, y: 0.0, w: self.viewport.0, h: self.viewport.1 }
                } else {
                    self.inside_border(id)
                };
                let need = |at: f32, len: f32, from: f32, room: f32| {
                    // What does not fit is shown from its start.
                    if at < from || len > room { at - from } else { (at + len - from - room).max(0.0) }
                };
                let before = self.scroll_of(id);
                self.scroll_node(id, if max[0] > 0.0 { need(r.x, r.w, view.x, view.w) } else { 0.0 }, if max[1] > 0.0 { need(r.y, r.h, view.y, view.h) } else { 0.0 });
                let after = self.scroll_of(id);
                (r.x, r.y) = (r.x + before[0] - after[0], r.y + before[1] - after[1]);
            }
            // What is placed in the window does not move with the boxes around it.
            id = if self.is_loose(id) && self.anchor(id) == NONE && self.style_of(id).place == style::Place::Absolute { ROOT } else { self.anchor(id) };
        }
    }

    /// Scrolls the nearest box that can move in that direction. Returns whether anything moved.
    pub(crate) fn scroll(&mut self, mut id: u32, dx: f32, dy: f32) -> bool {
        while id != NONE {
            if self.node(id).tag != Tag::Text && self.scroll_node(id, dx, dy) {
                return true;
            }
            id = self.scrolls_next(id);
        }
        false
    }
    /// The box that scrolls when this one cannot: the one around it, unless `overscroll-behavior` forbids it.
    pub(crate) fn scrolls_next(&self, id: u32) -> u32 {
        if self.node(id).tag != Tag::Text && self.style_of(id).scroll_stays { NONE } else { self.node(id).parent }
    }
    pub(crate) fn scroll_node(&mut self, id: u32, dx: f32, dy: f32) -> bool {
        let max = self.scroll_range(id);
        if max == [0.0; 2] {
            return false;
        }
        let old = self.scroll_of(id);
        let new = [(old[0] + dx).clamp(0.0, max[0]), (old[1] + dy).clamp(0.0, max[1])];
        if new == old {
            return false;
        }
        self.extra(id).scroll = new;
        if !self.scrolled.contains(&id) {
            self.scrolled.push(id);
        }
        self.needs_paint = true;
        true
    }
    pub(crate) fn scroll_range(&self, id: u32) -> [f32; 2] {
        let n = self.node(id);
        if n.tag == Tag::Text {
            return [0.0; 2];
        }
        let can = if id == ROOT { [true, true] } else { self.style_of(id).scroll };
        [if can[0] { n.overflow[0] } else { 0.0 }, if can[1] { n.overflow[1] } else { 0.0 }]
    }

    /// Works everything out again from nothing and compares. Finds updates that missed something.
    pub(crate) fn verify(&mut self) {
        fn walk(ui: &mut Ui, id: u32, out: &mut Vec<(u32, Rect)>) {
            let had = ui.style_of(id).clone();
            ui.restyle(id);
            assert_eq!(had, *ui.style_of(id), "stale style on {:?}", ui.node(id).tag);
            ui.node_mut(id).cache.clear();
            if ui.node(id).tag == Tag::Text {
                let w = ui.node(id).text_width;
                ui.measure_text(id);
                assert_eq!(w, ui.node(id).text_width, "stale text size");
            }
            out.push((id, ui.node(id).rect));
            for i in 0..ui.node(id).children.len() {
                let c = ui.node(id).children[i];
                assert_eq!(ui.node(c).parent, id);
                walk(ui, c, out);
            }
        }
        self.layout();
        let paint = self.needs_paint;
        let mut before = Vec::new();
        walk(self, ROOT, &mut before);
        self.needs_layout = true;
        self.layout();
        self.needs_paint = paint;
        for (id, r) in before {
            assert_eq!(r, self.node(id).rect, "stale layout of {:?} {:?}", self.node(id).tag, &*self.node(id).text);
        }
    }

    /// Text of a subtree, for tests and tools.
    pub(crate) fn text_content(&self, id: u32, out: &mut String) {
        out.push_str(&self.node(id).text);
        for &c in &self.node(id).children {
            self.text_content(c, out);
        }
    }

    /// Nodes made from now on are new: they appear as they are, without a transition.
    pub(crate) fn settle_born(&mut self) {
        self.born = self.serial;
    }

    pub(crate) fn live_nodes(&self) -> usize {
        self.nodes.len() - self.free.len()
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Change { Nothing, Own, Inherited }

struct Frame {
    node: u32,
    old: Vec<u32>,
    cursor: usize,
    used: usize,
    moved: bool,
    sibling_changed: bool,
    index: Option<HashMap<(u32, u64), u32>>,
    new: Vec<u32>,
    /// The node was made in this render.
    fresh: bool,
}

/// Passed through every component while it renders.
pub struct Cx<'a> {
    pub(crate) ui: &'a mut Ui,
    pub store: &'a mut Store,
    frames: Vec<Frame>,
    path: Vec<u64>,
    fresh: bool,
    /// Active context provider values (`(context_id, value)`), empty unless a Provider is open.
    pub(crate) contexts: Vec<(u32, Rc<dyn std::any::Any>)>,
    /// How many of them are around the component that is rendering. It does not see its own.
    around: usize,
}

fn mix(a: u64, b: u64) -> u64 {
    (a.rotate_left(23) ^ b).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ (b >> 29)
}

/// Types usable as `key`.
/// Stands in for `Cx` where only the key of a row is worked out.
pub struct KeyCx<'a> {
    pub store: &'a mut Store,
}

pub trait Key {
    fn key(&self) -> u64;
}
impl Key for f64 {
    fn key(&self) -> u64 {
        mix(1, self.to_bits())
    }
}
impl Key for Str {
    fn key(&self) -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        str::hash(self, &mut h);
        mix(2, h.finish())
    }
}

impl<'a> Cx<'a> {
    /// Runs the whole app once and patches the tree.
    pub(crate) fn render(ui: &'a mut Ui, store: &'a mut Store, app: fn(&mut Cx)) -> Vec<Task> {
        store.begin();
        ui.born = ui.serial;
        let mut cx = Cx { ui, store, frames: Vec::new(), path: vec![0], fresh: false, contexts: Vec::new(), around: 0 };
        cx.push(ROOT);
        app(&mut cx);
        cx.close();
        cx.store.rendered(0);
        cx.ui.born = cx.ui.serial;
        cx.store.end()
    }

    /// For drawing the inside of one element. `path` is the place it is written at.
    pub(crate) fn start(ui: &'a mut Ui, store: &'a mut Store, path: u64, node: u32) -> Cx<'a> {
        let mut cx = Cx { ui, store, frames: Vec::new(), path: vec![path], fresh: false, contexts: Vec::new(), around: 0 };
        cx.push(node);
        cx
    }
    pub(crate) fn path_now(&self) -> u64 {
        *self.path.last().unwrap()
    }
    /// Rules such as `:nth-child()` are looked at again for what is inside the open element.
    pub(crate) fn siblings_changed(&mut self) {
        self.frames.last_mut().unwrap().sibling_changed = true;
    }
    /// What the element had inside before this render and has not been used again yet.
    pub(crate) fn waiting_children(&self) -> &[u32] {
        &self.frames.last().unwrap().old
    }
    pub(crate) fn children_so_far(&self) -> usize {
        self.frames.last().unwrap().new.len()
    }

    #[cfg(feature = "live")]
    pub(crate) fn depth(&self) -> usize {
        self.frames.len()
    }
    fn push(&mut self, node: u32) {
        let old = std::mem::take(&mut self.ui.node_mut(node).children);
        let new = Vec::with_capacity(old.len());
        self.frames.push(Frame { node, old, cursor: 0, used: 0, moved: false, sibling_changed: false, index: None, new, fresh: self.fresh });
    }

    fn take(&mut self, site: u32, key: u64) -> Option<u32> {
        let ui = &mut *self.ui;
        let f = self.frames.last_mut().unwrap();
        let same = |id: u32| {
            let n = ui.node(id);
            n.site == site && n.key == key
        };
        while f.cursor < f.old.len() && f.old[f.cursor] == NONE {
            f.cursor += 1;
        }
        // The usual case: nothing moved.
        let near = (f.cursor..f.old.len().min(f.cursor + 8)).find(|&i| f.old[i] != NONE && same(f.old[i]));
        let at = near.or_else(|| {
            if f.cursor >= f.old.len() {
                return None;
            }
            let old = &f.old;
            let index = f.index.get_or_insert_with(|| {
                old.iter().enumerate().filter(|(_, &id)| id != NONE).map(|(i, &id)| ((ui.node(id).site, ui.node(id).key), i as u32)).collect()
            });
            index.get(&(site, key)).map(|&i| i as usize).filter(|&i| old[i] != NONE)
        })?;
        f.used += 1;
        f.moved |= at != f.cursor;
        Some(std::mem::replace(&mut f.old[at], NONE))
    }

    fn enter(&mut self, tag: Tag, site: u32) -> u32 {
        let key = *self.path.last().unwrap();
        let parent = self.frames.last().unwrap().node;
        let id = match self.take(site, key) {
            Some(id) => {
                self.fresh = false;
                id
            }
            None => {
                self.fresh = true;
                self.ui.create(parent, tag, site, key, 0)
            }
        };
        self.frames.last_mut().unwrap().new.push(id);
        id
    }

    pub fn open(&mut self, tag: Tag, site: u32, classes: &[u16]) {
        let id = self.enter(tag, site);
        let set = self.ui.class_set(classes);
        self.open_with(id, set);
    }

    /// `className` computed at run time.
    pub fn open_dynamic(&mut self, tag: Tag, site: u32, names: &str) {
        let id = self.enter(tag, site);
        let table = self.ui.sheet.class_names;
        let ids: Vec<u16> = names.split_ascii_whitespace().filter_map(|n| table.binary_search_by(|e| e.0.cmp(n)).ok().map(|i| table[i].1)).collect();
        let set = self.ui.class_set(&ids);
        self.open_with(id, set);
    }

    fn open_with(&mut self, id: u32, set: u32) {
        if self.ui.node(id).classes != set {
            self.ui.node_mut(id).classes = set;
            if let Some(parent) = self.frames.last_mut() {
                parent.sibling_changed = true;
            }
            // Children may match `.a .b` rules, so look at all of them.
            self.ui.restyle_tree(id, true);
        }
        self.push(id);
    }

    pub fn on_click(&mut self, h: Handler) {
        let id = self.frames.last().unwrap().node;
        self.ui.extra(id).on_click = Some(h);
    }

    pub fn disabled(&mut self, on: bool) {
        let id = self.frames.last().unwrap().node;
        let before = self.ui.node(id).state;
        self.ui.set_state(id, DISABLED, on);
        if self.ui.node(id).state != before {
            let n = self.frames.len();
            if n >= 2 {
                self.frames[n - 2].sibling_changed = true;
            }
            self.restyle_waiting(true);
        }
    }
    /// While an element is being updated its children wait in the frame, not in the tree.
    fn restyle_waiting(&mut self, all: bool) {
        for i in 0..self.frames.last().unwrap().old.len() {
            let c = self.frames.last().unwrap().old[i];
            if c != NONE {
                self.ui.restyle_tree(c, all);
            }
        }
    }

    pub fn close(&mut self) {
        let f = self.frames.pop().unwrap();
        let removed = f.used < f.old.len();
        let empty_changed = f.old.is_empty() != f.new.is_empty();
        // Same nodes in the same order leave the layout alone.
        let added_or_moved = removed || f.moved || f.new.len() != f.old.len();
        for id in f.old {
            if id != NONE {
                self.ui.remove(id);
            }
        }
        let mut new = f.new;
        new.shrink_to_fit();
        self.ui.node_mut(f.node).children = new;
        if added_or_moved {
            self.ui.invalidate(f.node);
        }
        if self.ui.sheet.has_structural {
            if added_or_moved || f.sibling_changed {
                // Not the element itself: its own siblings are not back in the tree yet.
                for i in 0..self.ui.node(f.node).children.len() {
                    let c = self.ui.node(f.node).children[i];
                    self.ui.restyle_tree(c, true);
                }
            }
            if empty_changed {
                match self.frames.last_mut() {
                    Some(parent) => parent.sibling_changed = true,
                    None => self.ui.restyle_tree(f.node, true),
                }
            }
        }
    }

    pub fn text(&mut self, site: u32, text: Str) {
        let ws = self.ui.style_of(self.here()).text.white_space;
        let text = crate::text::collapse_ws(&text, ws);
        if text.is_empty() {
            return;
        }
        let id = self.enter(Tag::Text, site);
        if self.ui.node(id).text != text {
            self.ui.node_mut(id).text = text;
            self.ui.measure_text(id);
            self.ui.invalidate(id);
        }
    }

    /// Marks an item of a list.
    pub fn keyed(&mut self, site: u32, key: impl Key, f: impl FnOnce(&mut Cx)) {
        self.scope(mix(site as u64, key.key()), f)
    }

    /// Runs a component. `site` is the place it is written, which together with keys names its state.
    pub fn component(&mut self, site: u32, f: impl FnOnce(&mut Cx)) {
        self.scope(mix(site as u64, 3), |cx| {
            let around = std::mem::replace(&mut cx.around, cx.contexts.len());
            f(cx);
            cx.around = around;
            let me = *cx.path.last().unwrap();
            cx.store.rendered(me);
        })
    }

    /// Runs a custom hook call at `site`, giving its inner hooks their own isolated state and effect lifecycle.
    pub fn hook<R>(&mut self, site: u32, f: impl FnOnce(&mut Cx) -> R) -> R {
        let caller = *self.path.last().unwrap();
        let p = mix(caller, mix(site as u64, 5));
        self.path.push(p);
        let out = f(self);
        self.store.hand_over(p, caller);
        self.path.pop();
        out
    }

    /// Runs `f` with a context value active for `id`.
    pub fn provide<T: 'static>(&mut self, id: u32, value: T, f: impl FnOnce(&mut Cx)) {
        self.contexts.push((id, Rc::new(value)));
        f(self);
        self.contexts.pop();
    }

    /// Reads the innermost value for `id` provided around this component, or `None` if there is none.
    pub fn context<T: Clone + 'static>(&self, id: u32) -> Option<T> {
        self.contexts[..self.around]
            .iter()
            .rev()
            .find(|(k, _)| *k == id)
            .and_then(|(_, v)| v.downcast_ref::<T>())
            .cloned()
    }

    fn scope(&mut self, id: u64, f: impl FnOnce(&mut Cx)) {
        let p = mix(*self.path.last().unwrap(), id);
        self.path.push(p);
        f(self);
        self.path.pop();
    }

    pub fn use_state<T: Clone + 'static>(&mut self, slot: u32, init: impl FnOnce(&mut Store) -> T) -> (T, Setter<T>) {
        self.store.use_state(*self.path.last().unwrap(), slot, init)
    }

    pub fn use_memo<T: Clone + 'static>(&mut self, slot: u32, deps: Vec<Dep>, compute: impl FnOnce(&mut Store) -> T) -> T {
        self.store.use_memo(*self.path.last().unwrap(), slot, deps, compute)
    }

    pub fn use_reducer<S: Clone + 'static, A: 'static>(
        &mut self,
        slot: u32,
        init: impl FnOnce(&mut Store) -> S,
        reducer: Rc<dyn Fn(&mut Store, S, A) -> S>,
    ) -> (S, crate::store::Dispatch<S, A>) {
        self.store.use_reducer(*self.path.last().unwrap(), slot, init, reducer)
    }

    pub fn use_effect(&mut self, slot: u32, deps: Option<Vec<Dep>>, f: EffectFn) {
        self.store.use_effect(*self.path.last().unwrap(), slot, deps, f)
    }

    // ---- attributes; each acts on the element that was opened last ----

    pub(crate) fn here(&self) -> u32 {
        self.frames.last().unwrap().node
    }
    fn edit(&mut self) -> &mut Edit {
        let id = self.here();
        self.ui.more(id).edit.get_or_insert_with(Default::default)
    }

    pub fn on(&mut self, kind: On, h: Handler) {
        let id = self.here();
        self.ui.more(id).handlers[kind as usize] = Some(h);
    }
    /// `value`: the app decides what the field holds.
    pub fn value(&mut self, v: Str) {
        let e = self.edit();
        e.controlled = true;
        if e.text != *v {
            e.assign(&v);
            self.ui.needs_paint = true;
        }
    }
    /// `defaultValue`: only the start; then the field looks after itself.
    pub fn default_value(&mut self, v: Str) {
        if self.frames.last().unwrap().fresh {
            self.edit().assign(&v);
        }
    }
    pub fn placeholder(&mut self, v: Str) {
        if self.edit().placeholder != v {
            self.edit().placeholder = v;
            self.ui.needs_paint = true;
        }
    }
    pub fn password(&mut self) {
        self.edit().password = true;
    }
    pub fn read_only(&mut self, on: bool) {
        self.edit().read_only = on;
    }
    pub fn id(&mut self, s: Str) {
        let id = self.here();
        self.ui.more(id).id = Some(s);
    }
    pub fn html_for(&mut self, s: Str) {
        let id = self.here();
        self.ui.more(id).html_for = Some(s);
    }
    pub fn name(&mut self, s: Str) {
        let id = self.here();
        self.ui.more(id).name = Some(s);
    }
    pub fn radio_value(&mut self, v: Str) {
        let id = self.here();
        self.ui.more(id).radio_value = Some(v);
    }
    fn range(&mut self) -> &mut Range {
        let id = self.here();
        self.ui.more(id).range.get_or_insert_with(Range::new)
    }
    pub fn min(&mut self, v: f64) {
        let r = self.range();
        if r.min != v {
            r.min = v;
            self.ui.needs_paint = true;
        }
    }
    pub fn max(&mut self, v: f64) {
        let r = self.range();
        if r.max != v {
            r.max = v;
            self.ui.needs_paint = true;
        }
    }
    pub fn step(&mut self, v: f64) {
        let r = self.range();
        if r.step != v {
            r.step = v;
            self.ui.needs_paint = true;
        }
    }
    pub fn range_value(&mut self, v: f64) {
        let r = self.range();
        r.controlled = true;
        r.has_value = true;
        if r.value != v {
            r.value = v;
            self.ui.needs_paint = true;
        }
    }
    pub fn default_range_value(&mut self, v: f64) {
        if self.frames.last().unwrap().fresh {
            let r = self.range();
            r.has_value = true;
            r.value = v;
        }
    }
    pub fn max_length(&mut self, n: f64) {
        self.edit().max = (n >= 0.0).then_some(n as usize);
    }
    pub fn rows(&mut self, n: f64) {
        let n = (n as f32).clamp(1.0, 1000.0);
        if self.edit().rows != n {
            self.edit().rows = n;
            let id = self.here();
            self.ui.invalidate(id);
        }
    }
    pub fn auto_focus(&mut self) {
        if self.frames.last().unwrap().fresh {
            self.ui.want_focus = Some(self.here());
        }
    }
    /// `ref={...}`
    pub fn mark(&mut self, r: crate::later::NodeRef) {
        let id = self.here();
        r.0.node.set(id);
        let old = self.ui.more(id).mark.replace(r.clone());
        if old.is_none() {
            self.ui.marked.push(id);
        }
        if let Some(o) = old.filter(|o| !Rc::ptr_eq(&o.0, &r.0) && o.0.node.get() == id) {
            o.0.node.set(NONE);
        }
    }
    /// Its siblings are not in the tree now, so where rules ask for its place the element around it looks again later.
    fn restyle_here(&mut self, id: u32) -> Change {
        self.ui.asked_place.set(false);
        let change = self.ui.restyle(id);
        if let (true, Some(n)) = (self.ui.asked_place.get(), self.frames.len().checked_sub(2)) {
            self.frames[n].sibling_changed = true;
        }
        change
    }
    /// `style={{ ... }}`, written as CSS.
    pub fn style(&mut self, text: Str) {
        let id = self.here();
        if self.ui.more(id).worn.as_ref().is_some_and(|w| w.0 == text) {
            return;
        }
        let decls = style::worn(&text);
        self.ui.more(id).worn = Some(Box::new((text, decls)));
        let change = self.restyle_here(id);
        if change != Change::Nothing {
            // Text shares the entry of its parent, which may be another one now.
            for c in self.frames.last().unwrap().old.clone() {
                if c != NONE && (change == Change::Inherited || self.ui.node(c).tag == Tag::Text) {
                    self.ui.restyle_tree(c, false);
                }
            }
        }
    }
    /// `<path d={...}>`: the outline of one shape of the `<svg>`.
    pub fn trace(&mut self, shape: f64, d: Str) {
        let id = self.here();
        let all = Rc::make_mut(self.ui.more(id).traced.get_or_insert_default());
        let old = all.iter().position(|t| t.shape == shape as usize);
        if old.is_some_and(|i| all[i].d == d) {
            return;
        }
        let new = Traced::new(shape as usize, d);
        match old { Some(i) => all[i] = new, None => all.push(new) }
        self.ui.needs_paint = true;
    }
    /// `role` (0), then what goes with it, in the order of `Said`.
    pub fn say(&mut self, which: f64, v: f64) {
        let id = self.here();
        let s = self.ui.more(id).said.get_or_insert_default();
        match which as usize { 0 => s.role = v as u8, n @ 1..=3 => s.on[n - 1] = Some(v != 0.0), n => s.value[(n - 4).min(2)] = Some(v) }
    }
    pub fn checked(&mut self, on: bool) {
        self.edit().controlled = true;
        let id = self.here();
        let before = self.ui.node(id).state;
        self.ui.set_state(id, CHECKED, on);
        if self.ui.node(id).state != before && self.frames.len() >= 2 {
            let n = self.frames.len();
            self.frames[n - 2].sibling_changed = true;
        }
    }
    pub fn default_checked(&mut self, on: bool) {
        if self.frames.last().unwrap().fresh {
            let id = self.here();
            let before = self.ui.node(id).state;
            self.ui.set_state(id, CHECKED, on);
            if self.ui.node(id).state != before && self.frames.len() >= 2 {
                let n = self.frames.len();
                self.frames[n - 2].sibling_changed = true;
            }
        }
    }
    pub fn label(&mut self, s: Str) {
        let id = self.here();
        self.ui.more(id).label = Some(s);
    }
    pub fn live(&mut self, level: u8) {
        let id = self.here();
        self.ui.more(id).live = level;
    }
    pub fn tab_index(&mut self, n: f64) {
        let id = self.here();
        self.ui.more(id).tab_index = Some(n as i32);
    }
    /// `<button windowButton="close">`
    pub fn window_button(&mut self, which: f64) {
        let id = self.here();
        self.ui.more(id).window_button = which as u8;
    }
    pub fn plain_button(&mut self) {
        let id = self.here();
        self.ui.more(id).plain_button = true;
    }
    /// `<img>`: the file, and the `width` and `height` attributes if given.
    pub fn image(&mut self, src: Str, width: Option<f64>, height: Option<f64>) {
        let size = |v: Option<f64>| v.map(|v| v.max(0.0) as f32);
        let drawing = self.ui.drawings.iter().find(|d| *d.0 == *src).map(|d| d.1);
        #[cfg(feature = "pictures")]
        if crate::outside::is_outside(&src) {
            let id = self.here();
            let more = self.ui.more(id);
            more.heard.missing = None;
            let before = more.image.and_then(|p| p.file);
            let file = self.ui.images.outside.find(&src, before);
            return self.set_picture(Picture { file, width: size(width), height: size(height), drawing: None });
        }
        let file = if drawing.is_some() { None } else { self.ui.images.find(&src) };
        #[cfg(feature = "pictures")]
        {
            let id = self.here();
            let bad = (file.is_none() && drawing.is_none() && !src.is_empty()).then(|| src.clone());
            let heard = &mut self.ui.more(id).heard;
            if heard.missing != bad {
                heard.missing = bad;
                if heard.missing.is_some() {
                    self.ui.picture_set(id, None);
                }
            }
        }
        self.set_picture(Picture { file, width: size(width), height: size(height), drawing });
    }
    /// `onLoad` of an `<img>`
    #[cfg(feature = "pictures")]
    pub fn on_load(&mut self, h: Rc<dyn Fn(&mut Store)>) {
        let id = self.here();
        self.ui.more(id).heard.done = Some(h);
    }
    /// `onError` of an `<img>`
    #[cfg(feature = "pictures")]
    pub fn on_fail(&mut self, h: Rc<dyn Fn(&mut Store, crate::native::Failure)>) {
        let id = self.here();
        self.ui.more(id).heard.failed = Some(h);
    }
    /// `<svg>`
    pub fn svg(&mut self, drawing: &'static Drawing, width: Option<f64>, height: Option<f64>) {
        let size = |v: Option<f64>| v.map(|v| v.max(0.0) as f32);
        self.set_picture(Picture { file: None, width: size(width), height: size(height), drawing: Some(drawing) });
    }
    fn set_picture(&mut self, new: Picture) {
        let id = self.here();
        if self.ui.more(id).image != Some(new) {
            #[cfg(feature = "pictures")]
            if new.file.is_some() && self.ui.more(id).image.and_then(|p| p.file) != new.file {
                self.ui.picture_set(id, new.file);
            }
            self.ui.more(id).image = Some(new);
            self.restyle_here(id);
            self.ui.invalidate(id);
        }
    }

    /// Two items with one key would share their state, so say it once.
    pub fn check_keys(&mut self, keys: &mut Vec<u64>) {
        let n = keys.len();
        keys.sort_unstable();
        keys.dedup();
        if keys.len() != n && !self.ui.warned_duplicate_key {
            self.ui.warned_duplicate_key = true;
            eprintln!("recur: some list items have the same `key`; their state will be mixed up");
        }
    }
}
