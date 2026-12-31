//! What a screen reader is told about the window, and what it may ask for in return.
//! The tree is made only while a screen reader (or another assistive program) is listening, and only
//! for what is near the screen: any program may ask for it, and thousands of rows would cost
//! megabytes. Lists say how many rows they really have, and scrolling to the last row given out
//! brings the next ones.
use crate::app::Session;
use crate::dom::{Rect, Ui, NONE, ROOT};
use crate::style::{Tag, CHECKED, DISABLED};
use crate::text::{letters, word_starts};
use accesskit::{Action, ActionData, ActionRequest, Affine, Live, Node, NodeId, Role, TextPosition, TextSelection, Toggled, TreeId, TreeInfo, TreeUpdate};

const WINDOW: NodeId = NodeId(0);
/// Marks the list inside an element that has a role of its own.
const LIST: u64 = 1 << 63;
/// Marks an entry of the open menu, and the menu itself.
const MENU: u64 = 1 << 62;
/// Above this many letters a field no longer says where each one is on screen.
const PLACED: usize = 4000;

/// Lines of a field come after the field's own number.
fn row_id(serial: u32, row: usize) -> NodeId {
    NodeId((row as u64 + 1) << 32 | serial as u64)
}

pub fn tree(s: &mut Session, title: &str, scale: f32) -> TreeUpdate {
    if !std::mem::replace(&mut s.ui.read, true) {
        s.act_listen();
    }
    let mut focused = Vec::new();
    let mut at = s.ui.focused;
    while at != NONE {
        focused.push(at);
        at = s.ui.node(at).parent;
    }
    let mut t = Tree { ui: &mut s.ui, out: Vec::new(), focused };
    let mut kids = Vec::new();
    t.walk(ROOT, &mut kids);
    let mut window = Node::new(Role::Window);
    window.set_label(title);
    window.set_children(kids);
    window.set_transform(Affine::scale(scale as f64));
    let (w, h) = t.ui.viewport;
    window.set_bounds(bounds(Rect { x: 0.0, y: 0.0, w, h }));
    let menu = t.menu();
    if menu.is_some() {
        window.push_child(NodeId(MENU));
    }
    let focus = t.ui.focused;
    let focus = if focus == NONE { WINDOW } else { NodeId(t.ui.node(focus).serial as u64) };
    let mut nodes = t.out;
    nodes.push((WINDOW, window));
    let focus = menu.unwrap_or(focus);
    let focus = if nodes.iter().any(|n| n.0 == focus) { focus } else { WINDOW };
    let mut info = TreeInfo::new(WINDOW);
    info.toolkit_name = Some("Recur".into());
    info.toolkit_version = Some(env!("CARGO_PKG_VERSION").into());
    TreeUpdate { nodes, tree: Some(info), tree_id: TreeId::ROOT, focus }
}

fn bounds(r: Rect) -> accesskit::Rect {
    accesskit::Rect { x0: r.x as f64, y0: r.y as f64, x1: (r.x + r.w) as f64, y1: (r.y + r.h) as f64 }
}

/// All text inside an element, with the names of pictures and of labelled parts in their place.
fn content(ui: &Ui, id: u32, own: bool, out: &mut String) {
    let n = ui.node(id);
    if ui.is_hidden(id) {
        return;
    }
    if n.tag == Tag::Text {
        if ui.style_of(id).visible {
            out.push_str(&n.text);
        }
        return;
    }
    let block = !ui.in_line(id);
    if block || n.tag == Tag::Br {
        out.push(' ');
    }
    match ui.more_of(id).and_then(|m| m.label.as_ref()) {
        Some(l) if !own && ui.style_of(id).visible => out.push_str(l),
        _ => n.children.iter().for_each(|&c| content(ui, c, false, out)),
    }
    if block {
        out.push(' ');
    }
}
fn words(ui: &Ui, id: u32) -> String {
    let mut s = String::new();
    content(ui, id, true, &mut s);
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}
/// `aria-label` or `alt`. Buttons of the window have a name also without: there is mostly only a sign on them.
fn label_of(ui: &Ui, id: u32) -> Option<crate::Str> {
    let m = ui.more_of(id)?;
    m.label.clone().or_else(|| crate::bar::name(m.window_button, ui.maximized).map(crate::Str::Static))
}
/// `aria-label` or `alt`, else the text inside.
fn name(ui: &Ui, id: u32) -> String {
    match label_of(ui, id) {
        Some(l) => l.to_string(),
        None => words(ui, id),
    }
}
/// Nothing in here but words, so that it can be read in one go.
fn only_words(ui: &Ui, id: u32) -> bool {
    let n = ui.node(id);
    ui.is_hidden(id)
        || n.tag == Tag::Text
        || n.tag == Tag::Br
        || n.tag == Tag::Svg && ui.more_of(id).map_or(true, |m| m.label.is_none())
        || !ui.can_focus(id)
            && !matches!(n.tag, Tag::Img | Tag::Svg | Tag::Button | Tag::Input | Tag::Textarea | Tag::Checkbox | Tag::Radio | Tag::Range | Tag::Hr)
            && n.extra.as_ref().map_or(true, |e| e.on_click.is_none())
            && ui.more_of(id).map_or(true, |m| m.label.is_none() && m.live == 0 && m.said.is_none())
            && n.children.iter().all(|&c| (ui.is_hidden(c) || ui.in_line(c)) && only_words(ui, c))
}

/// `role`, in the order of `dom::ROLES`.
const ROLES: [Role; crate::dom::ROLES.len()] = [
    Role::Alert, Role::AlertDialog, Role::Button, Role::Cell, Role::CheckBox, Role::ColumnHeader, Role::ComboBox, Role::Dialog, Role::Group, Role::Image, Role::Link, Role::List, Role::ListBox, Role::ListItem, Role::Menu, Role::MenuBar, Role::MenuItem,
    Role::Navigation, Role::ListBoxOption, Role::ProgressIndicator, Role::RadioButton, Role::RadioGroup, Role::Region, Role::Row, Role::Splitter, Role::Slider, Role::Status, Role::Switch, Role::Tab, Role::Table, Role::TabList, Role::TabPanel, Role::Tooltip,
];
/// Those that are read as one thing, whatever is in them.
fn is_whole(r: Role) -> bool {
    matches!(r, Role::Button | Role::CheckBox | Role::ComboBox | Role::Image | Role::Link | Role::MenuItem | Role::ListBoxOption | Role::ProgressIndicator | Role::RadioButton | Role::Splitter | Role::Slider | Role::Switch | Role::Tab)
}

/// The rows of a list that exist, with the place of each, and how many the list has.
#[derive(Default)]
struct Rows {
    list: Vec<(u32, usize)>,
    all: usize,
}

struct Tree<'a> {
    ui: &'a mut Ui,
    out: Vec<(NodeId, Node)>,
    /// What has the focus and everything around it. This is always given out, wherever it is.
    focused: Vec<u32>,
}

impl Tree<'_> {
    /// The open menu. Returns what has the focus in it.
    fn menu(&mut self) -> Option<NodeId> {
        let m = self.ui.menu.as_ref()?;
        let mut menu = Node::new(Role::Menu);
        menu.set_bounds(bounds(m.rect));
        let mut focus = NodeId(MENU);
        for (i, top, h) in m.places() {
            let e = &m.entries[i];
            if e.is_line() {
                continue;
            }
            let id = NodeId(MENU | (i as u64 + 1));
            let mut n = Node::new(Role::MenuItem);
            n.set_label(e.label.to_string());
            n.set_bounds(bounds(Rect { y: top, h, ..m.rect }));
            if !e.hint.is_empty() {
                n.set_keyboard_shortcut(e.hint);
            }
            if e.on {
                n.add_action(Action::Click);
            } else {
                n.set_disabled();
            }
            if m.hot == Some(i) {
                focus = id;
            }
            menu.push_child(id);
            self.out.push((id, n));
        }
        self.out.push((NodeId(MENU), menu));
        Some(focus)
    }

    /// Whether any of it lies less than one window away from the window.
    fn is_near(&self, id: u32) -> bool {
        let ui = &*self.ui;
        let n = ui.node(id);
        let clips = n.tag != Tag::Text && ui.style_of(id).clip != [false; 2];
        let (x, y) = ui.origin(id);
        let (w, h) = if clips { (n.rect.w, n.rect.h) } else { (n.rect.w + n.overflow[0], n.rect.h + n.overflow[1]) };
        let (vw, vh) = ui.viewport;
        x + w >= -vw && x <= 2.0 * vw && y + h >= -vh && y <= 2.0 * vh || id == ROOT || self.focused.contains(&id)
    }

    /// The rows of a list: children made by `.map()`, or several of one component, inside a box that
    /// scrolls or that reaches far beyond the window.
    fn rows(&self, id: u32) -> Rows {
        let ui = &*self.ui;
        let n = ui.node(id);
        if let Some((places, all)) = ui.row_places(id) {
            let mut list: Vec<(u32, usize)> = n.children.iter().copied().zip(places).filter(|(c, _)| ui.node(*c).tag != Tag::Text && !ui.is_hidden(*c)).collect();
            list.dedup_by_key(|r| r.1);
            return Rows { list, all };
        }
        if n.children.len() < 2 {
            return Rows::default();
        }
        // What is written directly in the same component shares its key.
        let list: Vec<u32> = n.children.iter().copied().filter(|&c| ui.node(c).key != n.key && ui.node(c).tag != Tag::Text && !ui.is_hidden(c)).collect();
        let alike = list.windows(2).any(|w| ui.node(w[0]).site == ui.node(w[1]).site);
        if alike && (ui.style_of(id).scroll[1] || list.iter().any(|&c| !self.is_near(c))) { Rows { all: list.len(), list: list.into_iter().zip(0..).collect() } } else { Rows::default() }
    }

    /// The children worth giving out. Rows of a list become items that know their place in it.
    fn inside(&mut self, id: u32, rows: &[(u32, usize)], kids: &mut Vec<NodeId>) {
        let mut place = 0;
        for c in self.ui.node(id).children.clone() {
            let row = rows.get(place).filter(|r| r.0 == c).map(|r| r.1);
            place += row.is_some() as usize;
            if !self.is_near(c) {
                continue;
            }
            let Some(row) = row else {
                self.walk(c, kids);
                continue;
            };
            let mut parts = Vec::new();
            self.walk(c, &mut parts);
            // A row that is one button or one line of text is the item itself.
            let me = NodeId(self.ui.node(c).serial as u64);
            if parts != [me] {
                let mut item = Node::new(Role::ListItem);
                let (x, y) = self.ui.origin(c);
                let r = self.ui.node(c).rect;
                item.set_bounds(bounds(Rect { x, y, w: r.w, h: r.h }));
                item.add_action(Action::ScrollIntoView);
                let mut words = String::new();
                self.out.iter().filter(|n| n.1.role() == Role::Label && parts.contains(&n.0)).for_each(|n| {
                    words.push_str(if words.is_empty() { "" } else { " " });
                    words.push_str(n.1.value().unwrap_or_default());
                });
                if !words.is_empty() {
                    item.set_label(words);
                }
                item.set_children(std::mem::take(&mut parts));
                self.out.push((me, item));
            }
            if let Some(n) = self.out.last_mut().filter(|n| n.0 == me) {
                if n.1.role() == Role::Label {
                    let words = n.1.value().unwrap_or_default().to_string();
                    n.1.set_role(Role::ListItem);
                    n.1.clear_value();
                    n.1.set_label(words);
                }
                n.1.set_position_in_set(row);
                kids.push(me);
            }
        }
    }

    /// Adds an element, or what is inside it if the element itself says nothing.
    fn walk(&mut self, id: u32, kids: &mut Vec<NodeId>) {
        let ui = &*self.ui;
        if ui.is_hidden(id) {
            return;
        }
        if !ui.style_of(id).visible {
            let children = ui.node(id).children.clone();
            for c in children {
                self.walk(c, kids);
            }
            return;
        }
        let n = ui.node(id);
        let (tag, serial) = (n.tag, n.serial);
        let label = label_of(ui, id);
        let live = ui.more_of(id).map_or(0, |m| m.live);
        let on_click = n.extra.as_ref().map_or(false, |e| e.on_click.is_some());
        let focusable = ui.can_focus(id);
        let scrolls = !tag.is_edit() && ui.scroll_range(id)[1] > 0.0;
        let heading = match tag { Tag::H1 => 1, Tag::H2 => 2, Tag::H3 => 3, Tag::H4 => 4, Tag::H5 => 5, Tag::H6 => 6, _ => 0 };
        let words_only = only_words(ui, id) && live == 0;
        let said = ui.more_of(id).and_then(|m| m.said.as_deref().copied()).unwrap_or_default();
        let given = (said.role as usize).checked_sub(1).and_then(|i| ROLES.get(i).copied());

        // Elements that are read as one thing.
        let leaf = match tag {
            _ if given.is_some() && !tag.is_edit() => given.filter(|r| is_whole(*r)),
            Tag::Text | Tag::Br => {
                let blank = ui.node(id).text.trim().is_empty();
                if blank {
                    return;
                }
                Some(Role::Label)
            }
            Tag::Button => Some(Role::Button),
            Tag::Checkbox => Some(Role::CheckBox),
            Tag::Radio => Some(Role::RadioButton),
            Tag::Range => Some(Role::Slider),
            Tag::Hr => Some(Role::Splitter),
            Tag::Img | Tag::Svg => {
                if label.as_ref().map_or(true, |l| l.trim().is_empty()) {
                    return;
                }
                Some(Role::Image)
            }
            Tag::Input => Some(if ui.edit(id).map_or(false, |e| e.password) { Role::PasswordInput } else { Role::TextInput }),
            Tag::Textarea => Some(Role::MultilineTextInput),
            _ if heading > 0 && (words_only || label.is_some()) => Some(Role::Heading),
            // Something else that can be clicked works like a button, unless it holds controls of its own.
            _ if (on_click || focusable) && tag != Tag::Label && ui.first_inside(id, &|c| c != id && ui.can_focus(c)).is_none() => Some(Role::Button),
            _ if words_only && !scrolls => {
                if words(ui, id).is_empty() {
                    return;
                }
                Some(Role::Label)
            }
            _ => None,
        };
        let rows = if leaf.is_some() || given.is_some() { Rows::default() } else { self.rows(id) };
        let ui = &*self.ui;
        let role = match tag {
            _ if leaf.is_some() => leaf.unwrap(),
            _ if given.is_some() => given.unwrap(),
            Tag::Main => Role::Main,
            Tag::Nav => Role::Navigation,
            Tag::Header => Role::Header,
            Tag::Footer => Role::Footer,
            Tag::Article => Role::Article,
            Tag::Aside => Role::Complementary,
            Tag::Form => Role::Form,
            Tag::Ul | Tag::Ol => Role::List,
            Tag::Li => Role::ListItem,
            Tag::Section if label.is_some() => Role::Region,
            _ if heading > 0 => Role::Heading,
            _ if !rows.list.is_empty() => Role::List,
            _ if scrolls => Role::ScrollView,
            _ if label.is_some() => Role::Group,
            _ if live > 0 || focusable => Role::GenericContainer,
            // A plain box: only its content matters.
            _ => return self.inside(id, &[], kids),
        };

        let mut out = Node::new(role);
        let (x, y) = ui.origin(id);
        let rect = ui.node(id).rect;
        out.set_bounds(bounds(Rect { x, y, w: rect.w, h: rect.h }));
        if heading > 0 {
            // Counted from zero here.
            out.set_level(heading - 1);
        }
        if live > 0 {
            out.set_live(if live == 1 { Live::Polite } else { Live::Assertive });
        }
        let state = ui.node(id).state;
        if state & DISABLED != 0 {
            out.set_disabled();
        }
        if focusable {
            out.add_action(Action::Focus);
        }
        out.add_action(Action::ScrollIntoView);
        if scrolls {
            let max = ui.scroll_range(id)[1];
            out.set_scroll_y(ui.scroll_of(id)[1] as f64);
            out.set_scroll_y_min(0.0);
            out.set_scroll_y_max(max as f64);
            out.set_clips_children();
        }
        match role {
            Role::Label => out.set_value(words(ui, id)),
            Role::TextInput | Role::PasswordInput | Role::MultilineTextInput | Role::CheckBox | Role::RadioButton | Role::Slider => {
                // The name of a control is its aria-label, a `<label htmlFor="...">` targeting its `id`, or a wrapping `<label>`.
                let for_me = || {
                    let my_id = ui.more_of(id)?.id.as_deref().filter(|s| !s.is_empty())?;
                    find_label_for(ui, ROOT, my_id).map(|l| words(ui, l))
                };
                let around = || ui.nearest(id, |i| ui.node(i).tag == Tag::Label).map(|l| words(ui, l));
                if let Some(l) = label.map(|l| l.to_string()).or_else(for_me).or_else(around).filter(|l| !l.is_empty()) {
                    out.set_label(l);
                }
            }
            _ if leaf.is_some() => out.set_label(name(ui, id)),
            _ => {
                if let Some(l) = label {
                    out.set_label(l.to_string());
                }
            }
        }
        if matches!(role, Role::CheckBox | Role::RadioButton) {
            out.set_toggled(if state & CHECKED != 0 { Toggled::True } else { Toggled::False });
        }
        if let Some(on) = said.on[0] {
            out.set_toggled(on.into());
        }
        match said.on[1] {
            // Something in a menu is ticked instead.
            Some(on) if role == Role::MenuItem => if on { out.set_toggled(Toggled::True) },
            Some(on) => out.set_selected(on),
            None => {}
        }
        if let Some(on) = said.on[2] {
            out.set_expanded(on);
        }
        for (v, set) in said.value.iter().zip([Node::set_numeric_value, Node::set_min_numeric_value, Node::set_max_numeric_value]) {
            if let Some(v) = v {
                set(&mut out, *v);
            }
        }
        if matches!(role, Role::Dialog | Role::AlertDialog) {
            out.set_modal();
        }
        if (matches!(role, Role::Button | Role::CheckBox | Role::RadioButton) || leaf.is_some() && (on_click || tag == Tag::Button)) && state & DISABLED == 0 {
            out.add_action(Action::Click);
        }
        if role == Role::Slider {
            if let Some(r) = ui.range(id) {
                out.set_numeric_value(r.current());
                out.set_min_numeric_value(r.min);
                out.set_max_numeric_value(r.max);
                out.set_numeric_value_step(r.step);
            }
            if state & DISABLED == 0 {
                out.add_action(Action::Increment);
                out.add_action(Action::Decrement);
                out.add_action(Action::SetValue);
            }
        }
        if tag.is_edit() {
            self.field(id, &mut out);
        } else if leaf.is_none() {
            let mut inside = Vec::new();
            self.inside(id, &rows.list, &mut inside);
            if rows.list.is_empty() {
                out.set_children(inside);
            } else if role == Role::List {
                out.set_size_of_set(rows.all);
                out.set_children(inside);
            } else {
                // <main> and the like stay what they are, with the list inside.
                let mut list = Node::new(Role::List);
                list.set_bounds(bounds(Rect { x, y, w: rect.w, h: rect.h }));
                list.set_size_of_set(rows.all);
                list.set_children(inside);
                let id = NodeId(LIST | serial as u64);
                self.out.push((id, list));
                out.set_children(vec![id]);
            }
        }
        let me = NodeId(serial as u64);
        kids.push(me);
        self.out.push((me, out));
    }

    /// A text field: its text line by line, and the caret and selection in it.
    fn field(&mut self, id: u32, out: &mut Node) {
        let serial = self.ui.node(id).serial;
        let (x, y) = self.ui.origin(id);
        let inside = self.ui.field_inside(id);
        let ts = self.ui.style_of(id).text;
        let line = self.ui.fonts.line_metrics(&ts).1;
        let scroll = self.ui.scroll_of(id)[1];
        let Some(e) = self.ui.more_mut(id).and_then(|m| m.edit.take()) else { return };
        let shown = e.shown().into_owned();
        if e.read_only {
            out.set_read_only();
        }
        if self.ui.node(id).state & DISABLED == 0 {
            if !e.read_only {
                [Action::SetValue, Action::ReplaceSelectedText].into_iter().for_each(|a| out.add_action(a));
            }
            out.add_action(Action::SetTextSelection);
        }
        if !e.placeholder.is_empty() {
            out.set_placeholder(e.placeholder.to_string());
        }
        out.set_value(shown.clone());
        let (anchor, caret) = (e.to_shown(e.anchor), e.shown_caret());
        let mut places = [None, None];
        let mut kids = Vec::new();
        let exact = shown.len() <= PLACED;
        for (r, row) in e.lines.iter().enumerate() {
            let start = row.start as usize;
            let end = e.lines.get(r + 1).map_or(shown.len(), |n| n.start as usize);
            let text = &shown[start..end];
            let cuts = pieces(text);
            let node = row_id(serial, r);
            for (p, at) in places.iter_mut().zip([anchor, caret]) {
                if at >= start && (at < end || r + 1 == e.lines.len()) {
                    *p = Some(TextPosition { node, character_index: cuts.iter().take_while(|&&c| start + c < at).count().min(cuts.len().saturating_sub(1)) });
                }
            }
            let mut n = Node::new(Role::TextRun);
            n.set_value(text);
            n.set_text_direction(accesskit::TextDirection::LeftToRight);
            n.set_character_lengths(cuts.windows(2).map(|w| (w[1] - w[0]) as u8).collect::<Vec<_>>());
            let starts = word_starts(text).into_iter().filter_map(|b| cuts.binary_search(&b).ok()).filter(|&i| i + 1 < cuts.len()).filter_map(|i| u8::try_from(i).ok());
            n.set_word_starts(starts.collect::<Vec<u8>>());
            let left = x + inside.x + crate::app::indent(&e, r, inside.w, ts.align);
            let top = y + inside.y + if e.multiline { r as f32 * line - scroll } else { (inside.h - line) / 2.0 };
            n.set_bounds(bounds(Rect { x: left, y: top, w: row.width.max(1.0), h: line }));
            if exact {
                let xs: Vec<f32> = cuts.iter().map(|c| e.x_of(r, (start + c).min(row.end as usize), &mut self.ui.fonts, &ts)).collect();
                n.set_character_positions(xs[..xs.len() - 1].to_vec());
                n.set_character_widths(xs.windows(2).map(|w| (w[1] - w[0]).max(0.0)).collect::<Vec<_>>());
            }
            kids.push(node);
            self.out.push((node, n));
        }
        if let [Some(anchor), Some(focus)] = places {
            out.set_text_selection(TextSelection { anchor, focus });
        }
        out.set_children(kids);
        self.ui.more(id).edit = Some(e);
    }
}

fn find_label_for(ui: &Ui, at: u32, target: &str) -> Option<u32> {
    let n = ui.node(at);
    if n.tag == Tag::Label && ui.more_of(at).and_then(|m| m.html_for.as_deref()) == Some(target) {
        return Some(at);
    }
    for &c in &n.children {
        if let Some(hit) = find_label_for(ui, c, target) {
            return Some(hit);
        }
    }
    None
}

/// Where each letter starts, and the end. The tree stores lengths in one byte, so a "letter" with
/// very many marks is given out code point by code point.
fn pieces(text: &str) -> Vec<usize> {
    let mut cuts: Vec<usize> = letters(text).chain([0, text.len()]).collect();
    cuts.sort_unstable();
    cuts.dedup();
    if cuts.windows(2).any(|w| w[1] - w[0] > 255) {
        cuts = text.char_indices().map(|c| c.0).chain([text.len()]).collect();
    }
    cuts
}

/// Does what a screen reader asks.
pub fn act(s: &mut Session, r: &ActionRequest) {
    // The list's bit is the higher one, so a menu entry is below it.
    if r.target_node.0 & (LIST | MENU) == MENU {
        if let (Action::Click, Some(i)) = (r.action, ((r.target_node.0 & 0xffff) as usize).checked_sub(1)) {
            s.menu_choose(i);
        }
        return;
    }
    let serial = r.target_node.0 as u32;
    let find = |s: &Session, serial: u32| (0..s.ui.nodes.len() as u32).find(|&i| s.ui.node(i).serial == serial && (i == ROOT || s.ui.node(i).parent != NONE));
    let Some(id) = find(s, serial) else { return };
    match (r.action, &r.data) {
        (Action::Focus, _) => s.act_focus(id),
        (Action::Click, _) => s.act_click(id),
        (Action::ScrollIntoView, _) => s.act_reveal(id),
        (Action::Increment, _) => s.act_range_step(id, 1.0),
        (Action::Decrement, _) => s.act_range_step(id, -1.0),
        (Action::SetValue, Some(ActionData::NumericValue(v))) => s.act_range_value(id, *v),
        (Action::SetValue, Some(ActionData::Value(v))) => s.act_value(id, v),
        (Action::ReplaceSelectedText, Some(ActionData::Value(v))) => s.act_insert(id, v),
        (Action::SetTextSelection, Some(ActionData::SetTextSelection(t))) => {
            let place = |s: &Session, p: &TextPosition| {
                let e = s.ui.edit(id).filter(|_| p.node.0 as u32 == serial)?;
                let r = ((p.node.0 >> 32) as usize).checked_sub(1)?;
                let shown = e.shown();
                let start = e.lines.get(r)?.start as usize;
                let end = e.lines.get(r + 1).map_or(shown.len(), |n| n.start as usize);
                let cuts = pieces(shown.get(start..end)?);
                Some(e.from_shown(start + cuts[p.character_index.min(cuts.len() - 1)]))
            };
            if let (Some(a), Some(c)) = (place(s, &t.anchor), place(s, &t.focus)) {
                s.act_select(id, a, c);
            }
        }
        _ => {}
    }
}
