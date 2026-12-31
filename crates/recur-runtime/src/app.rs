//! The app without a window: state, tree, layout and input. The window and the tests both drive this.
use crate::dom::{Cx, On, Rect, Ui, NONE, ROOT};
use crate::edit::{Edit, Move};
use crate::images::{ImageFile, Images};
use crate::menu::{Act, Entry, Menu, MenuItem};
use crate::paint::{self, cpu::Canvas, Masks};
use crate::select::At;
use crate::store::{Event, Store};
use crate::style::{Cursor, Select, Sheet, Tag, TextAlign, ACTIVE, CHECKED, DISABLED};
use crate::text::FontFile;
use crate::Str;

/// Written by the compiler for every app.
pub struct App {
    pub title: &'static str,
    pub width: f32,
    pub height: f32,
    pub sheet: &'static Sheet,
    pub fonts: &'static [FontFile],
    pub images: &'static [ImageFile],
    /// Files made of shapes, by name.
    pub drawings: &'static [(&'static str, &'static crate::vector::Drawing)],
    /// Most memory pictures may use, in bytes.
    pub image_memory: usize,
    pub root: fn(&mut Cx),
    /// The app's own name, which its folder for files is called after. Empty if it keeps none.
    pub id: &'static str,
    /// What `recur.json` declares. Everything else is refused.
    pub permissions: &'static [&'static str],
    /// Most bytes in one file, or going in or out of one native command.
    pub file_limit: usize,
    /// Most bytes in one answer from the network.
    pub network_limit: usize,
    /// Encrypt the app's own files.
    pub encrypt_files: bool,
    /// The app draws its own title bar.
    pub own_bar: bool,
    /// How the app finds newer versions of itself.
    pub update: Option<&'static crate::Update>,
}

/// A key going down, with the names browsers use (`Enter`, `ArrowLeft`, `a`).
#[derive(Default, Clone, Debug)]
pub struct Press {
    pub key: String,
    /// What the key types, if anything.
    pub text: Option<String>,
    /// The Latin letter on the key itself, so that Ctrl+C works while the keyboard is set to Thai.
    pub letter: Option<char>,
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub meta: bool,
    pub repeat: bool,
}

pub trait Clipboard {
    fn get(&mut self) -> Option<String>;
    fn set(&mut self, text: &str);
}
/// Used until the window brings the real one.
#[derive(Default)]
struct Pocket(String);
impl Clipboard for Pocket {
    fn get(&mut self) -> Option<String> {
        Some(self.0.clone())
    }
    fn set(&mut self, text: &str) {
        self.0 = text.into();
    }
}

enum Drag {
    /// Box, axis, scroll position and pointer position at the start.
    Thumb(u32, usize, f32, f32),
    /// Field, and what the first click selected.
    Text(u32, std::ops::Range<usize>),
    /// Text on the page, and what the first click selected.
    Page(At, At),
    /// `<input type="range">` slider being dragged.
    Range(u32),
}

/// The caret blinks this often, and stops blinking (staying visible) when nothing happens for a while,
/// so that a window left open does no work.
const BLINK: f64 = 530.0;
const BLINK_FOR: f64 = BLINK * 20.0;

pub struct Session {
    pub ui: Ui,
    pub(crate) store: Store,
    root: fn(&mut Cx),
    pointer: (f32, f32),
    /// `onMouseEnter` and `onMouseLeave` have run for this event and changed something.
    hover_told: bool,
    drag: Option<Drag>,
    pub clipboard: Box<dyn Clipboard>,
    /// Time, place and number of the last click, for double clicks.
    last_click: (f64, (f32, f32), u32),
    /// When the caret last did something.
    caret_since: f64,
    /// Something drawn is not final yet, for example a picture still being unpacked.
    unfinished: bool,
    /// The last thing used was the keyboard, so a menu opens at what has the focus.
    by_keys: bool,
    /// When a selection that reaches out of its box scrolls on.
    pull_at: Option<f64>,
    /// This press only closed a menu; letting go does nothing more.
    swallow: bool,
    system_dark: bool,
    /// The caret came or went by blinking, which is worth a new frame but nothing else.
    blinked: bool,
    /// Current keyboard modifiers `(shift, ctrl, alt, meta)` for mouse events.
    modifiers: (bool, bool, bool, bool),
}

impl Session {
    pub fn new(app: &App, viewport: (f32, f32)) -> Session {
        Session::with_data(app, viewport, None)
    }
    /// `data` takes the place of the system's folder for data.
    pub fn with_data(app: &App, viewport: (f32, f32), data: Option<std::path::PathBuf>) -> Session {
        Session::prepared(app, viewport, data, |_| ())
    }
    /// `prepare` runs before the app can ask for anything, which it may do as soon as it opens.
    pub fn prepared(app: &App, viewport: (f32, f32), data: Option<std::path::PathBuf>, prepare: impl FnOnce(&recur_native::Engine)) -> Session {
        let images = Images::new(app.images, app.image_memory);
        let mut s = Session {
            ui: Ui::new(app.sheet, app.fonts, images, viewport), store: Store::default(), root: app.root, pointer: (-1.0, -1.0), hover_told: false, drag: None,
            clipboard: Box::new(Pocket::default()), last_click: (-1e9, (0.0, 0.0), 0), caret_since: 0.0, unfinished: false, by_keys: false, swallow: false, pull_at: None, system_dark: false, blinked: false,
            modifiers: (false, false, false, false),
        };
        s.store.native = Some(Box::new(crate::native::Natives::new(app, data)));
        prepare(s.engine());
        s.ui.drawings = app.drawings;
        #[cfg(feature = "pictures")]
        {
            s.ui.images.outside.opener = Some(s.store.natives().engine.opener());
        }
        s.store.dirty = true;
        s.flush();
        s
    }

    /// Renders, moves the focus and runs effects until nothing asks for another round.
    pub(crate) fn flush(&mut self) {
        let mut rounds = 0;
        #[cfg(feature = "pictures")]
        self.see_to_pictures();
        self.run_clipboard();
        self.store.run_soon();
        self.ui.set_dark(self.store.theme.unwrap_or(self.system_dark));
        while self.store.dirty || !self.store.clipboard_ops.is_empty() {
            if !self.store.clipboard_ops.is_empty() {
                self.run_clipboard();
                self.store.run_soon();
                if !self.store.dirty {
                    continue;
                }
            }
            rounds += 1;
            if rounds > 50 {
                eprintln!("recur: state keeps changing in every render; look for a useEffect that sets state without a dependency list");
                self.store.dirty = false;
                break;
            }
            let gone = Cx::render(&mut self.ui, &mut self.store, self.root);
            self.ui.needs_paint = true;
            self.ui.settle_focus();
            self.settle_once();
            self.ui.note_places();
            if let Some(id) = self.ui.want_focus.take() {
                self.focus_by_app(id);
            }
            self.store.run_effects(gone);
            self.run_clipboard();
            self.store.run_soon();
            #[cfg(feature = "pictures")]
            self.see_to_pictures();
        }
        self.ui.set_dark(self.store.theme.unwrap_or(self.system_dark));
        self.ui.sweep_styles();
        if !self.store.wishes.is_empty() {
            self.grant_wishes();
        }
        if let Some(items) = self.store.menu.take() {
            self.show_app_menu(items);
        }
        self.settle();
    }

    /// Runs queued `readClipboard` / `writeClipboard` requests against the session's clipboard.
    fn run_clipboard(&mut self) {
        use crate::native::Failure;
        use crate::store::ClipboardOp;
        while let Some(op) = self.store.clipboard_ops.pop_front() {
            match op {
                ClipboardOp::Read { done, fail, .. } => {
                    if !self.store.natives().engine.allows("clipboard:read") {
                        let f = Failure::known("denied").detail("needs clipboard:read");
                        match fail {
                            Some(g) => g(&mut self.store, f),
                            None => eprintln!("recur: readClipboard failed and has no onError: {f}"),
                        }
                    } else {
                        let text = self.clipboard.get().unwrap_or_default();
                        if let Some(d) = done {
                            d(&mut self.store, text.into());
                        }
                    }
                }
                ClipboardOp::Write { text, done, fail, .. } => {
                    if !self.store.natives().engine.allows("clipboard:write") {
                        let f = Failure::known("denied").detail("needs clipboard:write");
                        match fail {
                            Some(g) => g(&mut self.store, f),
                            None => eprintln!("recur: writeClipboard failed and has no onError: {f}"),
                        }
                    } else {
                        self.clipboard.set(&text);
                        if let Some(d) = done {
                            d(&mut self.store, ());
                        }
                    }
                }
            }
        }
    }

    /// What the app asked of its elements: `inputRef.current?.focus()` and the like.
    fn grant_wishes(&mut self) {
        use crate::later::Wish;
        for (r, w) in std::mem::take(&mut self.store.wishes) {
            let id = r.0.node.get();
            if id == NONE {
                continue;
            }
            match w {
                Wish::Focus if self.ui.can_focus(id) => self.focus_by_app(id),
                Wish::Blur if self.ui.focused == id => self.focus(NONE, false),
                Wish::Select if self.ui.can_focus(id) => {
                    self.focus_by_app(id);
                    if let Some(e) = self.ui.edit_mut(id) {
                        e.select(0, e.text.len());
                    }
                    self.ui.needs_paint = true;
                }
                Wish::Show => {
                    self.settle_once();
                    self.ui.reveal(self.ui.node(id).parent, self.ui.seen_box(id));
                }
                _ => {}
            }
        }
    }

    pub fn set_modifiers(&mut self, shift: bool, ctrl: bool, alt: bool, meta: bool) {
        self.modifiers = (shift, ctrl, alt, meta);
    }

    fn mouse_event(&self, button: u8, shift: bool) -> Event {
        let (s, c, a, m) = self.modifiers;
        Event {
            client_x: self.pointer.0.max(0.0) as f64,
            client_y: self.pointer.1.max(0.0) as f64,
            button: button as f64,
            shift: shift || s,
            ctrl: c,
            alt: a,
            meta: m,
            ..Default::default()
        }
    }

    /// Tells the elements that the pointer left or came to. When a handler changes something, that may move
    /// what is under the pointer; this is looked at again after the next event, not at once, or an element
    /// that steps aside for the pointer would come and go without end.
    fn update_hover(&mut self, target: u32) {
        let (left, entered) = self.ui.hover_diff(target);
        if left.is_empty() && entered.is_empty() {
            return;
        }
        let ev = self.mouse_event(0, false);
        for id in left {
            if !self.ui.is_disabled(id) {
                self.ui.send_direct(id, On::MouseLeave, &ev, &mut self.store);
            }
        }
        for id in entered {
            if !self.ui.is_disabled(id) {
                self.ui.send_direct(id, On::MouseEnter, &ev, &mut self.store);
            }
        }
        self.hover_told = self.store.dirty;
    }

    fn fire_scroll(&mut self) {
        let ids = std::mem::take(&mut self.ui.scrolled);
        for id in ids {
            let s = self.ui.scroll_of(id);
            let client = if id == ROOT {
                self.ui.viewport
            } else {
                let r = self.ui.inside_border(id);
                (r.w, r.h)
            };
            let over = self.ui.node(id).overflow;
            let ev = Event {
                scroll_left: s[0] as f64,
                scroll_top: s[1] as f64,
                client_width: client.0 as f64,
                client_height: client.1 as f64,
                scroll_width: (client.0 + over[0]) as f64,
                scroll_height: (client.1 + over[1]) as f64,
                ..Default::default()
            };
            self.ui.send_direct(id, On::Scroll, &ev, &mut self.store);
        }
    }

    /// Brings layout up to date and re-checks what is under the pointer.
    fn settle(&mut self) {
        self.settle_once();
        self.fire_scroll();
        if self.store.dirty {
            // Effects of rows that came or went, or hover/scroll handlers, changed something.
            self.flush();
        }
        self.ui.note_places();
        self.hover_told = false;
    }
    fn settle_once(&mut self) {
        // The text where a selection was started may have gone.
        if matches!(self.drag, Some(Drag::Page(..))) && self.ui.picked.is_none() {
            self.drag = None;
        }
        self.ui.layout();
        // Rows show their heights only once they are there, which may bring more into view.
        let ends = self.ui.at_ends();
        for _ in 0..12 {
            let Some(gone) = self.ui.fill_lists(&mut self.store, &ends) else { break };
            self.ui.layout();
            self.store.run_effects(gone);
        }
        self.ui.lay_fields();
        if self.pointer.0 >= 0.0 && self.drag.is_none() && !self.hover_told {
            let h = self.ui.hit(self.pointer.0, self.pointer.1);
            self.update_hover(h);
            self.ui.layout();
        }
    }

    pub fn wants_paint(&self) -> bool {
        self.ui.needs_paint || self.blinked || self.ui.part.is_some()
    }
    /// Whether the next frame only takes something that moves one step on.
    pub fn moves_only(&self) -> bool {
        self.ui.part.is_some() && !self.ui.needs_paint && !self.blinked && !self.unfinished
    }
    /// The frame is on screen. Returns whether screen readers have to look again: not for the caret's
    /// blinking, nor for every step of something that moves, but once it has arrived.
    pub fn painted(&mut self) -> bool {
        self.blinked = false;
        let part = self.ui.part.take().is_some();
        let new = std::mem::take(&mut self.ui.needs_paint);
        if new || !part {
            // A frame that is only a part does not show which texts are still in use.
            self.ui.fonts.next_frame();
        }
        new || part && self.ui.next_move().is_none()
    }
    pub fn is_unfinished(&self) -> bool {
        self.unfinished
    }

    /// Goes on with another version of the same app. State stays wherever the new version still has it.
    #[cfg(feature = "live")]
    pub fn swap(&mut self, app: &'static App) {
        self.close_menu();
        self.ui.still = true;
        self.ui.exchange(app);
        self.root = app.root;
        self.store.dirty = true;
        self.flush();
        self.ui.still = false;
        self.ui.needs_paint = true;
    }
    /// Lines at the bottom of the window, over everything. None to take them away.
    #[cfg(feature = "live")]
    pub fn tell(&mut self, lines: Vec<String>) {
        self.ui.needs_paint |= self.ui.notice != lines;
        self.ui.notice = lines;
    }

    pub fn resize(&mut self, viewport: (f32, f32)) {
        self.close_menu();
        self.ui.resize(viewport);
        self.settle();
    }

    // ---- native commands ----

    /// Hands answers and events of native commands to the app, for a few milliseconds at most.
    /// Returns whether there is more, which should wait until the window has seen to other things.
    pub fn poll_native(&mut self) -> bool {
        let more = self.store.run_answers();
        self.flush();
        more
    }
    /// The same until nothing is under way, or until the time is up.
    pub fn wait_native(&mut self, ms: u64) -> bool {
        let end = std::time::Instant::now() + std::time::Duration::from_millis(ms);
        while !self.store.natives().engine.is_quiet() {
            self.poll_native();
            if std::time::Instant::now() > end {
                return false;
            }
            std::thread::sleep(std::time::Duration::from_micros(200));
        }
        true
    }
    /// Waits only for files, at most this long, for the start of the app.
    pub fn wait_files(&mut self, ms: u64) {
        let end = std::time::Instant::now() + std::time::Duration::from_millis(ms);
        // One file may lead to the next, so look again after every answer.
        while self.engine().saving().0 && std::time::Instant::now() < end {
            std::thread::sleep(std::time::Duration::from_micros(200));
            self.poll_native();
        }
        self.poll_native();
    }
    /// The window that the system's own windows belong to.
    pub fn set_owner(&mut self, window: isize) {
        self.store.natives().owner = window;
    }
    pub fn engine(&mut self) -> &recur_native::Engine {
        &self.store.natives().engine
    }
    /// The last thing before the program ends: cleanups run, saves finish, native commands stop.
    pub fn close(&mut self) -> recur_native::Left {
        self.store.end_all();
        self.engine().close(std::time::Duration::from_secs(5), std::time::Duration::from_secs(2))
    }

    // ---- time ----

    /// Moves the clock, in milliseconds since the start. Runs timers that are due.
    pub fn tick(&mut self, now: f64) {
        self.store.now = self.store.now.max(now);
        self.ui.now = self.store.now;
        #[cfg(feature = "pictures")]
        {
            for i in std::mem::take(&mut self.ui.images.broke) {
                self.ui.picture_broke(i);
            }
            if self.ui.images.outside.has_news() {
                self.flush();
            }
        }
        if self.ui.move_on() {
            self.settle();
        }
        if self.pull_at.is_some_and(|t| t <= self.store.now) {
            self.pull();
        }
        // A timer may start another for right now; leave those for the next round.
        for _ in 0..self.store.timers_running() {
            if !self.store.run_timer() {
                break;
            }
            self.flush();
        }
        let on = self.caret_phase().map_or(true, |p| p % 2 == 0);
        if on != self.ui.caret_on {
            self.ui.caret_on = on;
            self.blinked = true;
        }
    }
    fn caret_phase(&self) -> Option<i64> {
        let t = self.store.now - self.caret_since;
        let blinking = self.ui.focused != NONE && self.ui.active && self.ui.node(self.ui.focused).tag.is_edit() && t < BLINK_FOR;
        blinking.then_some((t / BLINK) as i64)
    }
    /// When `tick` has something to do next.
    pub fn next_tick(&mut self) -> Option<f64> {
        let blink = self.caret_phase().map(|p| self.caret_since + (p + 1) as f64 * BLINK);
        let moves = self.ui.next_move();
        [self.store.next_timer(), blink, moves, self.pull_at].into_iter().flatten().reduce(f64::min)
    }

    /// The caret moved or the text changed: show it, and start the blinking over.
    fn show_caret(&mut self, id: u32) {
        self.caret_since = self.store.now;
        self.ui.caret_on = true;
        self.ui.needs_paint = true;
        self.ui.lay_field(id);
        let (x, y, k) = self.ui.spot(id);
        let i = self.ui.field_inside(id);
        let r = self.caret_rect(id);
        if self.ui.edit(id).map_or(false, |e| e.multiline) {
            // The field itself is the first box that scrolls.
            self.ui.reveal(id, r);
        } else if let Some(e) = self.ui.edit_mut(id) {
            let width = e.lines.first().map_or(0.0, |l| l.width);
            let at = (r.x - x) / k - i.x;
            if at < 0.0 {
                e.shift += at;
            } else if at > i.w {
                e.shift += at - i.w;
            }
            e.shift = e.shift.clamp(0.0, (width - i.w).max(0.0));
            let line = Rect { x: x + i.x * k, y: y + i.y * k, w: 1.0, h: i.h * k };
            self.ui.reveal(id, line);
        }
    }

    /// Where the caret is in the window.
    pub fn caret_rect(&mut self, id: u32) -> Rect {
        let (x, y, k) = self.ui.spot(id);
        let i = self.ui.field_inside(id);
        let ts = self.ui.style_of(id).text;
        let line = self.ui.fonts.line_metrics(&ts).1;
        let scroll = self.ui.scroll_of(id)[1];
        let Some(e) = self.ui.more_mut(id).and_then(|m| m.edit.take()) else { return Rect::default() };
        let (row, cx) = e.caret_place(&mut self.ui.fonts, &ts);
        let r = Rect {
            x: x + k * (i.x + indent(&e, row, i.w, ts.align) + cx),
            y: y + k * (i.y + if e.multiline { row as f32 * line - scroll } else { (i.h - line) / 2.0 }),
            w: 1.0,
            h: line * k,
        };
        self.ui.more(id).edit = Some(e);
        r
    }
    /// The caret of the field in use, for placing the window of an input method.
    pub fn typing_at(&mut self) -> Option<Rect> {
        let id = self.ui.focused;
        (id != NONE && self.ui.node(id).tag.is_edit()).then(|| self.caret_rect(id))
    }

    // ---- focus ----

    /// Shows `:focus-visible` only to people who use the keyboard, as browsers do.
    fn focus_by_app(&mut self, id: u32) {
        self.focus(id, self.by_keys || self.pointer.0 < 0.0);
        if self.ui.focused == id {
            self.ui.reveal(self.ui.node(id).parent, self.ui.seen_box(id));
        }
    }

    fn focus(&mut self, id: u32, visible: bool) {
        let old = self.ui.focused;
        if old == id {
            return;
        }
        self.ui.set_focus(id, visible);
        if id != NONE && self.ui.node(id).tag.is_edit() {
            self.ui.unpick();
        }
        let value = |ui: &Ui, id: u32| {
            let val: Str = if let Some(e) = ui.edit(id) {
                e.text.clone().into()
            } else if let Some(r) = ui.range(id) {
                crate::value::num(r.current()).into()
            } else if ui.node(id).tag == Tag::Radio {
                ui.more_of(id).and_then(|m| m.radio_value.clone()).unwrap_or(Str::Static("on"))
            } else {
                "".into()
            };
            Event { value: val, checked: ui.node(id).state & CHECKED != 0, ..Default::default() }
        };
        if old != NONE {
            let ev = value(&self.ui, old);
            self.ui.send(old, On::Blur, &ev, &mut self.store);
        }
        if id != NONE {
            let ev = value(&self.ui, id);
            self.ui.send(id, On::Focus, &ev, &mut self.store);
            if self.ui.node(id).tag.is_edit() {
                self.show_caret(id);
            } else {
                if visible {
                    self.ui.reveal(self.ui.node(id).parent, self.ui.seen_box(id));
                }
            }
        }
    }

    /// Tab and Shift+Tab.
    fn focus_next(&mut self, back: bool) {
        let stops = self.ui.tab_stops();
        if stops.is_empty() {
            return;
        }
        let at = stops.iter().position(|&i| i == self.ui.focused);
        let n = stops.len();
        let to = match (at, back) { (Some(i), false) => (i + 1) % n, (Some(i), true) => (i + n - 1) % n, (None, false) => 0, (None, true) => n - 1 };
        let to = self.stop_in_hidden_rows(stops[to], back).unwrap_or(stops[to]);
        self.focus(to, true);
        // Like in browsers, arriving by Tab selects what is in a one-line field.
        if let Some(e) = self.ui.edit_mut(to).filter(|e| !e.multiline) {
            e.select(0, e.text.len());
        }
        self.flush();
    }

    /// Something to stop at in rows of a long list that do not exist yet but lie on the way.
    fn stop_in_hidden_rows(&mut self, to: u32, back: bool) -> Option<u32> {
        for (list, gap) in self.ui.rows_between(self.ui.focused, to, back) {
            // Where no row shown has anything to stop at, the others will not have it either.
            let ui = &self.ui;
            if ui.tab_stops().iter().all(|&s| ui.row_of(s).map_or(true, |r| r.0 != list)) {
                continue;
            }
            let (mut at, mut step) = (0, 8);
            while at < gap.len().min(4000) {
                let end = (at + step).min(gap.len());
                let some = if back { gap.end - end..gap.end - at } else { gap.start + at..gap.start + end };
                self.ui.want_rows(list, some.clone());
                self.settle();
                self.ui.want_rows(list, 0..0);
                let ui = &self.ui;
                let mut stops = ui.tab_stops().into_iter().filter(|&s| ui.row_of(s).is_some_and(|r| r.0 == list && some.contains(&r.1)));
                if let Some(s) = if back { stops.last() } else { stops.next() } {
                    return Some(s);
                }
                (at, step) = (end, (step * 2).min(200));
            }
        }
        None
    }

    /// The window gained or lost the keyboard.
    pub fn set_active(&mut self, on: bool) {
        self.ui.active = on;
        self.caret_since = self.store.now;
        self.ui.needs_paint = true;
        if !on {
            self.ui.press(NONE);
            self.close_menu();
        }
        self.settle();
    }

    // ---- pointer ----

    pub fn pointer_moved(&mut self, x: f32, y: f32) {
        self.pointer = (x, y);
        if let Some(m) = &mut self.ui.menu {
            let hot = m.at(x, y).filter(|&i| m.entries[i].on);
            if m.hot != hot {
                m.hot = hot;
                self.ui.needs_paint = true;
            }
            return;
        }
        match self.drag {
            Some(Drag::Thumb(id, axis, start, from)) => {
                let max = self.ui.scroll_range(id)[axis];
                if let Some(t) = paint::thumb(&self.ui, id, axis) {
                    let n = self.ui.node(id);
                    let (w, h) = if id == ROOT { self.ui.viewport } else { (n.rect.w, n.rect.h) };
                    let room = (if axis == 1 { h - t[3] } else { w - t[2] } - 4.0).max(1.0);
                    let now = if axis == 1 { y } else { x };
                    let to = start + (now - from) * max / room;
                    let d = to - self.ui.scroll_of(id)[axis];
                    if self.ui.scroll_node(id, if axis == 0 { d } else { 0.0 }, if axis == 1 { d } else { 0.0 }) {
                        self.settle();
                    }
                }
            }
            Some(Drag::Text(id, ref first)) => {
                let first = first.clone();
                let at = self.text_at(id, x, y);
                if let Some(e) = self.ui.edit_mut(id) {
                    // After a double click whole words are added, after a triple click whole lines.
                    let unit = match self.last_click.2 { 2 => e.word_at(at), 3 => e.paragraph_at(at), _ => at..at };
                    if at < first.start { e.select(first.end, unit.start) } else { e.select(first.start, unit.end.max(first.end)) }
                    self.show_caret(id);
                }
                let h = self.ui.hit(x, y);
                let ev = self.mouse_event(0, false);
                self.ui.send_pointer(h, On::MouseMove, &ev, &mut self.store);
                if self.store.dirty {
                    self.flush();
                }
            }
            Some(Drag::Page(a, b)) => {
                self.stretch(a, b);
                self.pull_at = self.pull_by().map(|_| self.store.now + 16.0);
                let h = self.ui.hit(x, y);
                let ev = self.mouse_event(0, false);
                self.ui.send_pointer(h, On::MouseMove, &ev, &mut self.store);
                if self.store.dirty {
                    self.flush();
                }
            }
            Some(Drag::Range(id)) => {
                self.set_range_at(id, x);
                let h = self.ui.hit(x, y);
                let ev = self.mouse_event(0, false);
                self.ui.send_pointer(h, On::MouseMove, &ev, &mut self.store);
                if self.store.dirty {
                    self.flush();
                }
            }
            None => {
                let h = self.ui.hit(x, y);
                self.update_hover(h);
                let ev = self.mouse_event(0, false);
                self.ui.send_pointer(h, On::MouseMove, &ev, &mut self.store);
                if self.store.dirty {
                    self.flush();
                } else {
                    self.ui.layout();
                }
            }
        }
    }

    // ---- selecting text on the page ----

    /// Selects from what the first click took to where the pointer is now.
    fn stretch(&mut self, a: At, b: At) {
        let (x, y) = self.pointer;
        // Outside the window the nearest text still counts.
        let (vw, vh) = self.ui.viewport;
        let under = self.ui.hit(x.clamp(0.0, vw - 1.0), y.clamp(0.0, vh - 1.0));
        let Some(at) = self.ui.text_near(under, x, y) else { return };
        let (from, to) = match self.last_click.2 { 2 => self.ui.word_near(at), 3 => self.ui.block_near(at), _ => (at, at) };
        self.ui.pick(a, to);
        if self.ui.picked_ends().map_or(true, |e| e.0 != a) {
            self.ui.pick(b, from);
        }
    }
    /// How far to scroll while a selection is pulled beyond the edge of its box.
    fn pull_by(&self) -> Option<(u32, f32)> {
        let Some(Drag::Page(a, _)) = self.drag else { return None };
        let id = self.ui.scroller_of(self.ui.node(a.node).parent);
        if id == ROOT && self.ui.nearest(a.node, |i| self.ui.scrolls_next(i) == NONE) != Some(ROOT) {
            return None;
        }
        let r = if id == ROOT { Rect { x: 0.0, y: 0.0, w: self.ui.viewport.0, h: self.ui.viewport.1 } } else { self.ui.seen_box(id) };
        let y = self.pointer.1;
        // The window's own edge cannot be passed when it fills the screen, so the last pixels count too.
        let by = if y < r.y + 2.0 { y - r.y - 2.0 } else if y > r.y + r.h - 3.0 { y - r.y - r.h + 3.0 } else { return None };
        Some((id, (by / 3.0).clamp(-60.0, 60.0)))
    }
    fn pull(&mut self) {
        self.pull_at = None;
        if let Some((id, by)) = self.pull_by() {
            if self.ui.scroll_node(id, 0.0, by) {
                self.pull_at = Some(self.store.now + 16.0);
                self.settle();
                if let Some(Drag::Page(a, b)) = self.drag {
                    self.stretch(a, b);
                }
            }
        }
    }
    /// The text selected on the page.
    pub fn selected_text(&mut self) -> String {
        let t = self.ui.picked_text(&mut self.store);
        self.settle();
        t
    }
    fn copy_page(&mut self) -> bool {
        let t = self.selected_text();
        if t.is_empty() {
            return false;
        }
        self.clipboard.set(&t);
        true
    }

    // ---- menus ----

    fn close_menu(&mut self) {
        if self.ui.menu.take().is_some() {
            self.ui.needs_paint = true;
        }
    }
    pub fn menu_is_open(&self) -> bool {
        self.ui.menu.is_some()
    }
    /// What the open menu offers, for tests. What cannot be chosen is in brackets.
    pub fn menu_text(&self) -> Vec<String> {
        self.ui.menu.iter().flat_map(|m| &m.entries).map(|e| if e.is_line() { "---".into() } else if e.on { e.label.to_string() } else { format!("[{}]", e.label) }).collect()
    }
    /// Chooses an entry by its name, for tests.
    pub fn choose(&mut self, label: &str) {
        let m = self.ui.menu.as_ref().expect("no menu is open");
        let i = m.entries.iter().position(|e| *e.label == *label).unwrap_or_else(|| panic!("no {label:?} in {:?}", self.menu_text()));
        let (_, y, h) = m.places().nth(i).unwrap();
        let x = m.rect.x + 10.0;
        self.pointer_moved(x, y + h / 2.0);
        self.pointer_down();
        self.pointer_up();
    }

    fn open_menu(&mut self, entries: Vec<Entry>, field: Option<u32>, at: (f32, f32)) {
        if entries.is_empty() {
            return;
        }
        self.drag = None;
        self.pull_at = None;
        self.ui.press(NONE);
        let mut m = Menu::new(entries, field, at, self.ui.viewport, &mut self.ui.fonts);
        if self.by_keys {
            m.step(false);
        }
        self.ui.menu = Some(m);
        self.ui.needs_paint = true;
    }
    /// Where a menu belongs: at the pointer, or under what has the focus.
    fn menu_place(&mut self) -> (f32, f32) {
        let f = self.ui.focused;
        if !self.by_keys && self.pointer.0 >= 0.0 {
            return self.pointer;
        }
        if f == NONE {
            return (8.0, 8.0);
        }
        let r = if self.ui.node(f).tag.is_edit() { self.caret_rect(f) } else { self.ui.seen_box(f) };
        (r.x, r.y + r.h + 2.0)
    }
    fn show_app_menu(&mut self, items: Vec<MenuItem>) {
        let at = self.menu_place();
        let entries = items.into_iter().map(|i| Entry { on: !i.disabled && i.run.is_some(), hint: "", act: i.run.map_or(Act::Nothing, Act::App), label: i.label }).collect();
        self.open_menu(entries, None, at);
    }

    /// The right mouse button, at the pointer. The app may show a menu of its own; otherwise this
    /// offers what can be done with the text here.
    pub fn context_menu(&mut self) {
        self.close_menu();
        self.by_keys = false;
        let (x, y) = self.pointer;
        if x < 0.0 {
            return;
        }
        let target = self.ui.hit(x, y);
        let field = self.ui.nearest(target, |i| self.ui.can_focus(i));
        if let Some(id) = field.filter(|&i| self.ui.node(i).tag.is_edit()) {
            self.focus(id, false);
            let at = self.text_at(id, x, y);
            let e = self.ui.edit_mut(id).unwrap();
            if !e.selection().contains(&at) {
                e.select(at, at);
            }
            self.show_caret(id);
        }
        let ev = self.mouse_event(2, false);
        self.menu_for(target, ev);
    }
    /// The menu key, or Shift+F10.
    fn context_key(&mut self) {
        self.by_keys = true;
        let f = self.ui.focused;
        self.menu_for(if f == NONE { ROOT } else { f }, Event::default());
    }
    fn menu_for(&mut self, target: u32, ev: Event) {
        self.ui.send(target, On::ContextMenu, &ev, &mut self.store);
        let shown = self.store.menu.is_some();
        self.flush();
        if shown || ev.prevented.get() {
            return;
        }
        let th = crate::menu::thai();
        let entry = |label: (&'static str, &'static str), hint, on, act| Entry { label: Str::Static(if th { label.0 } else { label.1 }), hint, on, act };
        let (cut, copy, paste, all) = (("ตัด", "Cut"), ("คัดลอก", "Copy"), ("วาง", "Paste"), ("เลือกทั้งหมด", "Select all"));
        let field = self.ui.nearest(target, |i| self.ui.node(i).tag.is_edit());
        let at = self.menu_place();
        if let Some(id) = field {
            let e = self.ui.edit(id).unwrap();
            let on = self.ui.node(id).state & DISABLED == 0 && !e.read_only;
            let can_paste = on && self.clipboard.get().is_some_and(|t| !t.is_empty());
            let some = !e.selection().is_empty() && !e.password;
            let key_mod = if cfg!(target_os = "macos") { "Cmd" } else { "Ctrl" };
            let (cut_h, copy_h, paste_h, all_h) = if key_mod == "Cmd" {
                ("Cmd+X", "Cmd+C", "Cmd+V", "Cmd+A")
            } else {
                ("Ctrl+X", "Ctrl+C", "Ctrl+V", "Ctrl+A")
            };
            let entries = vec![
                entry(cut, cut_h, some && on, Act::Cut), entry(copy, copy_h, some, Act::Copy), entry(paste, paste_h, can_paste, Act::Paste),
                Entry { label: Str::EMPTY, hint: "", on: false, act: Act::Nothing },
                entry(all, all_h, !e.text.is_empty(), Act::All),
            ];
            return self.open_menu(entries, Some(id), at);
        }
        let some = self.ui.picked_ends().is_some();
        // Nothing to offer over plain boxes and pictures.
        if some || self.ui.node(target).tag == Tag::Text && self.ui.may_pick(target) {
            let (copy_h, all_h) = if cfg!(target_os = "macos") { ("Cmd+C", "Cmd+A") } else { ("Ctrl+C", "Ctrl+A") };
            self.open_menu(vec![entry(copy, copy_h, some, Act::Copy), entry(all, all_h, true, Act::All)], None, at);
        }
    }
    pub(crate) fn menu_choose(&mut self, i: usize) {
        let Some(m) = self.ui.menu.take() else { return };
        self.ui.needs_paint = true;
        let Some(e) = m.entries.get(i).filter(|e| e.on) else { return };
        let keys = |s: &mut Session, id: u32, k: &str| {
            s.edit_key(id, &Press { key: k.into(), ctrl: true, ..Default::default() });
        };
        match (&e.act, m.field) {
            (Act::App(f), _) => f(&mut self.store),
            (Act::Cut, Some(id)) => keys(self, id, "x"),
            (Act::Copy, Some(id)) => keys(self, id, "c"),
            (Act::Paste, Some(id)) => keys(self, id, "v"),
            (Act::All, Some(id)) => keys(self, id, "a"),
            (Act::Copy, None) => {
                self.copy_page();
            }
            (Act::All, None) => self.ui.pick_all(),
            _ => {}
        }
        self.flush();
        self.settle();
    }
    /// Keys while a menu is open. They go nowhere else.
    fn menu_key(&mut self, key: &str) {
        let Some(m) = &mut self.ui.menu else { return };
        match key {
            "ArrowDown" => m.step(false),
            "ArrowUp" => m.step(true),
            "Home" | "End" => {
                m.hot = None;
                m.step(key == "End");
            }
            "Enter" | " " => match m.hot {
                Some(i) => return self.menu_choose(i),
                None => {}
            },
            "Shift" | "Control" | "Alt" | "Meta" | "Super" => return,
            _ => return self.close_menu(),
        }
        self.ui.needs_paint = true;
    }

    pub fn pointer_left(&mut self) {
        self.pointer = (-1.0, -1.0);
        if self.drag.is_none() {
            self.update_hover(NONE);
            if self.store.dirty {
                self.flush();
            } else {
                self.ui.layout();
            }
        }
    }

    /// The place in a field's text nearest to a point in the window.
    fn text_at(&mut self, id: u32, x: f32, y: f32) -> usize {
        let (ox, oy, k) = self.ui.spot(id);
        let (x, y) = ((x - ox) / k, (y - oy) / k);
        let i = self.ui.field_inside(id);
        let ts = self.ui.style_of(id).text;
        let line = self.ui.fonts.line_metrics(&ts).1;
        let scroll = self.ui.scroll_of(id)[1];
        self.ui.lay_field(id);
        let Some(e) = self.ui.more_mut(id).and_then(|m| m.edit.take()) else { return 0 };
        let row = if e.multiline { ((y - i.y + scroll) / line).floor().clamp(0.0, e.lines.len() as f32 - 1.0) as usize } else { 0 };
        let at = e.place_at(row, x - i.x - indent(&e, row, i.w, ts.align), &mut self.ui.fonts, &ts);
        self.ui.more(id).edit = Some(e);
        at
    }

    pub fn pointer_down(&mut self) {
        self.pointer_down_with(false)
    }
    pub fn pointer_button_down(&mut self, button: u8) {
        if button == 0 {
            return self.pointer_down_with(self.modifiers.0);
        }
        let (x, y) = self.pointer;
        if x < 0.0 || self.ui.menu.is_some() {
            return;
        }
        self.by_keys = false;
        let target = self.ui.hit(x, y);
        let ev = self.mouse_event(button, false);
        self.ui.send_pointer(target, On::MouseDown, &ev, &mut self.store);
        self.flush();
        self.ui.layout();
    }
    pub fn pointer_button_up(&mut self, button: u8) {
        if button == 0 {
            return self.pointer_up();
        }
        let (x, y) = self.pointer;
        if x < 0.0 || self.ui.menu.is_some() {
            return;
        }
        let target = self.ui.hit(x, y);
        let ev = self.mouse_event(button, false);
        self.ui.send_pointer(target, On::MouseUp, &ev, &mut self.store);
        self.flush();
        self.ui.layout();
    }
    pub fn pointer_down_with(&mut self, shift: bool) {
        let (x, y) = self.pointer;
        if x < 0.0 {
            return;
        }
        self.by_keys = false;
        if let Some(m) = &self.ui.menu {
            // Entries act when the button goes up again; a press anywhere else only closes the menu.
            if !m.rect.contains(x, y) {
                self.close_menu();
                self.swallow = true;
            }
            return;
        }
        let target = self.ui.hit(x, y);
        if let Some((id, axis)) = paint::thumb_at(&self.ui, target, x, y) {
            let at = self.ui.scroll_of(id)[axis];
            self.drag = Some(Drag::Thumb(id, axis, at, if axis == 1 { y } else { x }));
            return;
        }
        let (then, place, n) = self.last_click;
        let near = (place.0 - x).abs() < 5.0 && (place.1 - y).abs() < 5.0;
        let n = if near && self.store.now - then < 500.0 { n % 3 + 1 } else { 1 };
        self.last_click = (self.store.now, (x, y), n);

        let ev = self.mouse_event(0, shift);
        let allow = self.ui.send_pointer(target, On::MouseDown, &ev, &mut self.store);

        self.ui.press(target);
        if allow {
            let field = self.ui.nearest(target, |i| self.ui.can_focus(i));
            let on_label = field.is_none() && self.ui.nearest(target, |i| self.ui.node(i).tag == Tag::Label).is_some();
            // A click beside every field takes the focus away, except on a label, which will pass it on.
            if !on_label {
                self.focus(field.unwrap_or(NONE), false);
            }
            if let Some(id) = field.filter(|&i| self.ui.node(i).tag.is_edit()) {
                let at = self.text_at(id, x, y);
                let e = self.ui.edit_mut(id).unwrap();
                e.compose("", None);
                let first = match n { 2 => e.word_at(at), 3 => e.paragraph_at(at), _ => at..at };
                if shift && n == 1 { e.select(e.anchor, at) } else { e.select(first.start, first.end) }
                let first = if shift && n == 1 { e.anchor..e.anchor } else { first };
                self.drag = Some(Drag::Text(id, first));
                self.show_caret(id);
            } else if let Some(id) = field.filter(|&i| self.ui.node(i).tag == Tag::Range) {
                self.drag = Some(Drag::Range(id));
                self.set_range_at(id, x);
            } else if self.ui.may_pick(target) && self.ui.nearest(target, |i| self.ui.node(i).tag == Tag::Button).is_none() {
                self.start_picking(target, x, y, n, shift);
            } else if !shift {
                self.ui.unpick();
            }
        }
        self.flush();
        self.ui.layout();
    }

    fn start_picking(&mut self, target: u32, x: f32, y: f32, n: u32, shift: bool) {
        let old = self.ui.picked;
        if !shift {
            self.ui.unpick();
        }
        let Some(at) = self.ui.text_near(target, x, y) else { return };
        if let (true, Some(p)) = (shift, old) {
            self.ui.pick(p.anchor, at);
            self.drag = Some(Drag::Page(p.anchor, p.anchor));
            return;
        }
        // `user-select: all`: one click takes everything.
        let whole = self.ui.chain(target).into_iter().take_while(|&i| self.ui.style_of(i).select == Select::All).last();
        let (a, b) = match (whole, n) {
            (Some(_), _) | (_, 3) => self.ui.block_near(at),
            (_, 2) => self.ui.word_near(at),
            _ => (at, at),
        };
        self.ui.pick(a, b);
        self.drag = Some(Drag::Page(a, b));
    }

    /// A click is a press and a release on the same element (or inside a shared parent).
    pub fn pointer_up(&mut self) {
        if std::mem::take(&mut self.swallow) {
            return self.settle();
        }
        if let Some(m) = &self.ui.menu {
            if let Some(i) = m.at(self.pointer.0, self.pointer.1).filter(|&i| m.entries[i].on) {
                self.menu_choose(i);
            }
            return;
        }
        self.pull_at = None;
        if let Some(Drag::Thumb(..) | Drag::Range(..)) = self.drag.take() {
            self.ui.press(NONE);
            return self.settle();
        }
        let pressed = self.ui.pressed;
        self.ui.press(NONE);
        if self.pointer.0 >= 0.0 {
            let released = self.ui.hit(self.pointer.0, self.pointer.1);
            let ev = self.mouse_event(0, false);
            self.ui.send_pointer(released, On::MouseUp, &ev, &mut self.store);
            if pressed != NONE {
                if let Some(a) = self.ui.nearest(pressed, |a| self.ui.nearest(released, |b| a == b).is_some()) {
                    let click_ev = self.mouse_event(0, false);
                    self.click_node_with(a, &click_ev);
                    if self.last_click.2 == 2 {
                        let dbl_ev = self.mouse_event(0, false);
                        self.ui.send_pointer(a, On::DoubleClick, &dbl_ev, &mut self.store);
                    }
                }
            }
        }
        self.flush();
        self.ui.layout();
    }

    /// A click from any source: pointer, keyboard or screen reader.
    fn click_node(&mut self, id: u32) {
        self.click_node_with(id, &Event::default());
    }
    fn click_node_with(&mut self, id: u32, ev: &Event) {
        if !self.ui.click_with(id, ev, &mut self.store) {
            return;
        }
        // Then what the element itself does. Handlers may have asked for a render; that comes after.
        let acts = |i: u32| matches!(self.ui.node(i).tag, Tag::Button | Tag::Checkbox | Tag::Radio | Tag::Range | Tag::Label | Tag::Input | Tag::Textarea);
        let Some(on) = self.ui.nearest(id, acts) else { return };
        match self.ui.node(on).tag {
            Tag::Checkbox => self.toggle(on),
            Tag::Radio => self.select_radio(on),
            Tag::Button if self.ui.more_of(on).is_some_and(|m| m.window_button != 0) => {
                let which = self.ui.more_of(on).map_or(0, |m| m.window_button);
                self.store.asks.extend(crate::bar::Ask::of(which));
            }
            Tag::Button if !self.ui.more_of(on).map_or(false, |m| m.plain_button) => {
                if let Some(form) = self.ui.nearest(on, |i| self.ui.node(i).tag == Tag::Form) {
                    self.ui.send(form, On::Submit, &Event::default(), &mut self.store);
                }
            }
            Tag::Label => {
                let target = self.ui.more_of(on).and_then(|m| m.html_for.as_deref().map(str::to_string))
                    .and_then(|f| self.ui.find_by_id(&f))
                    .filter(|&c| self.ui.can_focus(c))
                    .or_else(|| self.ui.first_inside(on, &|i| self.ui.can_focus(i)));
                if let Some(c) = target {
                    self.focus(c, false);
                    match self.ui.node(c).tag {
                        Tag::Button => {
                            self.ui.click(c, &mut self.store);
                        }
                        Tag::Checkbox => {
                            self.ui.click(c, &mut self.store);
                            self.toggle(c);
                        }
                        Tag::Radio => {
                            self.ui.click(c, &mut self.store);
                            self.select_radio(c);
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    fn toggle(&mut self, id: u32) {
        if self.ui.node(id).state & DISABLED != 0 {
            return;
        }
        let on = self.ui.node(id).state & CHECKED == 0;
        if !self.ui.edit(id).map_or(false, |e| e.controlled) {
            if !self.ui.touched_boxes.contains(&id) {
                self.ui.touched_boxes.push(id);
            }
            self.ui.set_state(id, CHECKED, on);
        }
        self.ui.send(id, On::Change, &Event { checked: on, value: "on".into(), ..Default::default() }, &mut self.store);
    }

    fn select_radio(&mut self, id: u32) {
        if self.ui.node(id).state & DISABLED != 0 || self.ui.node(id).state & CHECKED != 0 {
            return;
        }
        if !self.ui.edit(id).map_or(false, |e| e.controlled) {
            let group = self.ui.radio_group(id);
            for other in group {
                if other != id && !self.ui.edit(other).map_or(false, |e| e.controlled) {
                    if !self.ui.touched_boxes.contains(&other) {
                        self.ui.touched_boxes.push(other);
                    }
                    self.ui.set_state(other, CHECKED, false);
                }
            }
            if !self.ui.touched_boxes.contains(&id) {
                self.ui.touched_boxes.push(id);
            }
            self.ui.set_state(id, CHECKED, true);
        }
        let value = self.ui.more_of(id).and_then(|m| m.radio_value.clone()).unwrap_or(Str::Static("on"));
        self.ui.send(id, On::Change, &Event { checked: true, value, ..Default::default() }, &mut self.store);
    }

    fn set_range_at(&mut self, id: u32, x: f32) {
        if self.ui.node(id).state & DISABLED != 0 {
            return;
        }
        let (ox, _, k) = self.ui.spot(id);
        let r_rect = self.ui.node(id).rect;
        let thumb_d = r_rect.h.min(14.0).max(8.0);
        let thumb_r = thumb_d / 2.0;
        let track_w = (r_rect.w - thumb_d).max(1.0);
        let local_x = (x - ox) / k;
        let frac = ((local_x - thumb_r) / track_w).clamp(0.0, 1.0) as f64;
        let Some(r) = self.ui.range(id) else { return };
        let target = r.min + frac * (r.max - r.min);
        self.set_range(id, target);
    }

    fn set_range(&mut self, id: u32, raw: f64) {
        if self.ui.node(id).state & DISABLED != 0 {
            return;
        }
        let Some(r) = self.ui.range(id).copied() else { return };
        let next = r.snap(raw);
        if (next - r.current()).abs() < 1e-12 {
            return;
        }
        if !r.controlled {
            if let Some(rm) = self.ui.range_mut(id) {
                rm.value = next;
                rm.touched = true;
            }
            self.ui.needs_paint = true;
        }
        let value: Str = crate::value::num(next).into();
        self.ui.send(id, On::Change, &Event { value, ..Default::default() }, &mut self.store);
        self.flush();
    }

    fn step_range(&mut self, id: u32, steps: f64) {
        let Some(r) = self.ui.range(id).copied() else { return };
        let step = if r.step > 0.0 && r.step.is_finite() { r.step } else { (r.max - r.min) / 100.0 };
        self.set_range(id, r.current() + step * steps);
    }

    /// Enter in a field. A form with a button behaves as if that button was clicked.
    fn submit(&mut self, from: u32) {
        let Some(form) = self.ui.nearest(from, |i| self.ui.node(i).tag == Tag::Form) else { return };
        let button = self.ui.first_inside(form, &|i| self.ui.node(i).tag == Tag::Button && !self.ui.more_of(i).map_or(false, |m| m.plain_button));
        match button {
            Some(b) => self.click_node(b),
            None => self.ui.send(form, On::Submit, &Event::default(), &mut self.store),
        }
    }

    pub fn wheel(&mut self, dx: f32, dy: f32) {
        self.close_menu();
        let t = if self.pointer.0 >= 0.0 { self.ui.hit(self.pointer.0, self.pointer.1) } else { ROOT };
        if self.ui.scroll(t, dx, dy) {
            self.settle();
        }
    }

    // ---- keyboard ----

    pub fn key_down(&mut self, p: &Press) {
        if self.ui.menu.is_some() {
            return self.menu_key(&p.key);
        }
        self.by_keys = true;
        let at = self.ui.focused;
        let target = if at == NONE { ROOT } else { at };
        let ev = Event { key: p.key.clone().into(), shift: p.shift, ctrl: p.ctrl, alt: p.alt, meta: p.meta, repeat: p.repeat, value: self.ui.edit(target).map_or("".into(), |e| e.text.clone().into()), ..Default::default() };
        self.ui.send(target, On::KeyDown, &ev, &mut self.store);
        self.flush();
        // The app may have taken care of the key, or moved on to another field.
        if ev.prevented.get() || self.ui.focused != at {
            return;
        }
        if p.key == "ContextMenu" || p.key == "F10" && p.shift {
            return self.context_key();
        }
        if p.key == "Tab" && !p.ctrl && !p.alt && !p.meta {
            return self.focus_next(p.shift);
        }
        if at != NONE {
            let tag = self.ui.node(at).tag;
            if tag.is_edit() && self.edit_key(at, p) {
                return;
            }
            match tag {
                Tag::Button | Tag::Checkbox | Tag::Radio => match p.key.as_str() {
                    "Enter" if matches!(tag, Tag::Checkbox | Tag::Radio) => {
                        self.submit(at);
                        return self.flush();
                    }
                    "Enter" => {
                        if !p.repeat {
                            self.click_node(at);
                        }
                        return self.flush();
                    }
                    " " => {
                        self.ui.set_state(at, ACTIVE, true);
                        return self.ui.layout();
                    }
                    "ArrowDown" | "ArrowRight" | "ArrowUp" | "ArrowLeft" if tag == Tag::Radio => {
                        let group: Vec<u32> = self.ui.radio_group(at).into_iter().filter(|&i| self.ui.can_focus(i)).collect();
                        if let Some(pos) = group.iter().position(|&i| i == at).filter(|_| group.len() > 1) {
                            let back = matches!(p.key.as_str(), "ArrowUp" | "ArrowLeft");
                            let next = group[if back { (pos + group.len() - 1) % group.len() } else { (pos + 1) % group.len() }];
                            self.focus(next, true);
                            self.select_radio(next);
                            return self.flush();
                        }
                        return;
                    }
                    _ => {}
                },
                Tag::Range => {
                    match p.key.as_str() {
                        "ArrowRight" | "ArrowUp" => { self.step_range(at, 1.0); return; }
                        "ArrowLeft" | "ArrowDown" => { self.step_range(at, -1.0); return; }
                        "PageUp" => { self.step_range(at, 10.0); return; }
                        "PageDown" => { self.step_range(at, -10.0); return; }
                        "Home" => {
                            if let Some(r) = self.ui.range(at) { let min = r.min; self.set_range(at, min); }
                            return;
                        }
                        "End" => {
                            if let Some(r) = self.ui.range(at) { let max = r.max; self.set_range(at, max); }
                            return;
                        }
                        "Enter" => {
                            self.submit(at);
                            return self.flush();
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        let letter = p.key.chars().next().filter(|c| c.is_ascii_alphabetic() && p.key.len() == 1).or(p.letter).map(|c| c.to_ascii_lowercase());
        if (p.ctrl && !p.alt || p.meta) && !p.shift {
            match (p.key.as_str(), letter) {
                ("Insert", _) | (_, Some('c')) => {
                    self.copy_page();
                }
                (_, Some('a')) => self.ui.pick_all(),
                _ => {}
            }
        }
        if p.ctrl || p.alt || p.meta {
            return;
        }
        match p.key.as_str() {
            "PageDown" => self.scroll_keys(1.0, 0.0),
            "PageUp" => self.scroll_keys(-1.0, 0.0),
            "ArrowDown" => self.scroll_keys(0.0, 40.0),
            "ArrowUp" => self.scroll_keys(0.0, -40.0),
            "Home" => self.scroll_keys(0.0, -1e9),
            "End" => self.scroll_keys(0.0, 1e9),
            _ => {}
        }
    }

    pub fn key_up(&mut self, key: &str) {
        self.key_up_press(&Press { key: key.into(), ..Default::default() });
    }
    pub fn key_up_press(&mut self, p: &Press) {
        if self.ui.menu.is_some() {
            return;
        }
        let at = self.ui.focused;
        let target = if at == NONE { ROOT } else { at };
        let ev = Event {
            key: p.key.clone().into(), shift: p.shift, ctrl: p.ctrl, alt: p.alt, meta: p.meta, repeat: false,
            value: self.ui.edit(target).map_or("".into(), |e| e.text.clone().into()),
            ..Default::default()
        };
        self.ui.send(target, On::KeyUp, &ev, &mut self.store);
        self.flush();
        if ev.prevented.get() {
            return;
        }
        let at = self.ui.focused;
        // Like in browsers, the space bar clicks when it is let go.
        if p.key == " " && at != NONE && self.ui.node(at).state & ACTIVE != 0 && matches!(self.ui.node(at).tag, Tag::Button | Tag::Checkbox | Tag::Radio) {
            self.ui.set_state(at, ACTIVE, false);
            self.click_node(at);
            self.flush();
        }
    }

    /// A key in a text field. Returns whether the field used it.
    fn edit_key(&mut self, id: u32, p: &Press) -> bool {
        let command = (p.ctrl && !p.alt) || p.meta;
        let ts = self.ui.style_of(id).text;
        let rows = (self.ui.field_inside(id).h / self.ui.fonts.line_metrics(&ts).1).floor().max(1.0) as i32;
        self.ui.lay_field(id);
        let multiline = self.ui.edit(id).unwrap().multiline;
        let letter = p.key.chars().next().filter(|c| c.is_ascii_alphabetic() && p.key.len() == 1).or(p.letter).map(|c| c.to_ascii_lowercase());

        // Moving and selecting.
        let mac_word = cfg!(target_os = "macos") && p.alt && !p.ctrl && !p.meta;
        let mac_cmd = cfg!(target_os = "macos") && p.meta && !p.alt;
        let go = match p.key.as_str() {
            "ArrowLeft" => Some(if mac_cmd { Move::LineStart } else if mac_word || command { Move::WordLeft } else { Move::Left }),
            "ArrowRight" => Some(if mac_cmd { Move::LineEnd } else if mac_word || command { Move::WordRight } else { Move::Right }),
            "Home" => Some(if command { Move::Start } else { Move::LineStart }),
            "End" => Some(if command { Move::End } else { Move::LineEnd }),
            "ArrowUp" if mac_cmd => Some(Move::Start),
            "ArrowDown" if mac_cmd => Some(Move::End),
            "ArrowUp" if !command => Some(if multiline { Move::Up } else { Move::Start }),
            "ArrowDown" if !command => Some(if multiline { Move::Down } else { Move::End }),
            "PageUp" if multiline => Some(Move::Page(-rows)),
            "PageDown" if multiline => Some(Move::Page(rows)),
            _ => None,
        };
        if let Some(m) = go {
            let mut e = self.ui.more(id).edit.take().unwrap();
            e.go(m, p.shift, &mut self.ui.fonts, &ts);
            self.ui.more(id).edit = Some(e);
            self.show_caret(id);
            return true;
        }

        if mac_word {
            match p.key.as_str() {
                "Backspace" => {
                    self.change(id, |e| e.backspace(true));
                    return true;
                }
                "Delete" => {
                    self.change(id, |e| e.delete(true));
                    return true;
                }
                _ => {}
            }
        }

        if command {
            let copy = |s: &mut Session| {
                let e = s.ui.edit(id).unwrap();
                let text = e.selected().to_string();
                // Hidden text stays hidden.
                if e.password || text.is_empty() {
                    return false;
                }
                s.clipboard.set(&text);
                true
            };
            match (p.key.as_str(), letter) {
                ("Backspace", _) => self.change(id, |e| e.backspace(true)),
                ("Delete", _) => self.change(id, |e| e.delete(true)),
                ("Insert", _) | (_, Some('c')) => {
                    copy(self);
                }
                (_, Some('x')) => {
                    if copy(self) {
                        self.change(id, |e| e.delete(false));
                    }
                }
                (_, Some('v')) => self.paste(id),
                (_, Some('a')) => {
                    let e = self.ui.edit_mut(id).unwrap();
                    e.select(0, e.text.len());
                    self.ui.needs_paint = true;
                }
                (_, Some('z')) if p.shift => self.change(id, Edit::redo),
                (_, Some('z')) => self.change(id, Edit::undo),
                (_, Some('y')) => self.change(id, Edit::redo),
                _ => return false,
            }
            return true;
        }

        match p.key.as_str() {
            "Backspace" => self.change(id, |e| e.backspace(false)),
            "Delete" if p.shift => {
                let text = self.ui.edit(id).map(|e| if e.password { String::new() } else { e.selected().to_string() }).unwrap_or_default();
                if !text.is_empty() {
                    self.clipboard.set(&text);
                    self.change(id, |e| e.delete(false));
                }
            }
            "Delete" => self.change(id, |e| e.delete(false)),
            "Insert" if p.shift => self.paste(id),
            "Enter" if multiline => self.change(id, |e| e.insert("\n", true)),
            "Enter" => {
                self.submit(id);
                self.flush();
            }
            _ => match p.text.as_deref().filter(|t| !t.chars().any(char::is_control) && !t.is_empty()) {
                Some(t) => self.change(id, |e| e.insert(t, true)),
                None => return false,
            },
        }
        true
    }

    fn paste(&mut self, id: u32) {
        if let Some(t) = self.clipboard.get() {
            self.change(id, |e| e.insert(&t, false));
        }
    }

    /// Changes a field and tells the app. If the app decides the value and does not take the change,
    /// the field goes back to what it was.
    fn change(&mut self, id: u32, f: impl FnOnce(&mut Edit) -> bool) {
        let Some(e) = self.ui.edit_mut(id) else { return };
        if e.read_only {
            return;
        }
        let old = e.controlled.then(|| (e.text.clone(), e.anchor, e.caret));
        if f(e) {
            let value: crate::Str = e.text.clone().into();
            self.ui.send(id, On::Change, &Event { value, ..Default::default() }, &mut self.store);
            if let (false, Some((text, anchor, caret)), Some(e)) = (self.store.dirty, old, self.ui.edit_mut(id)) {
                e.assign(&text);
                e.select(anchor, caret);
            }
        }
        self.show_caret(id);
        self.flush();
        // The app may have changed the text once more, or taken the field away.
        if self.ui.focused == id && self.ui.node(id).tag.is_edit() {
            self.show_caret(id);
        }
    }

    /// Letters an input method is still putting together.
    pub fn compose(&mut self, text: &str, caret: Option<usize>) {
        let id = self.ui.focused;
        if id != NONE && self.ui.node(id).tag.is_edit() {
            self.change(id, |e| e.compose(text, caret));
        }
    }
    /// Finished text from an input method, an emoji panel or dictation.
    pub fn type_text(&mut self, text: &str) {
        let id = self.ui.focused;
        if id != NONE && self.ui.node(id).tag.is_edit() {
            self.change(id, |e| {
                e.compose("", None);
                e.insert(text, true)
            });
        }
    }

    /// Keyboard scrolling acts on the box around the focus or under the pointer, or else the first one
    /// that can scroll.
    pub fn scroll_keys(&mut self, pages: f32, pixels: f32) {
        let mut t = if self.ui.focused != NONE { self.ui.focused } else if self.pointer.0 >= 0.0 { self.ui.hit(self.pointer.0, self.pointer.1) } else { ROOT };
        let mut last = t;
        while t != NONE && self.ui.scroll_range(t)[1] <= 0.0 {
            (last, t) = (t, self.ui.scrolls_next(t));
        }
        if t == NONE && last != ROOT {
            return;
        }
        if t == NONE {
            match self.first_scrollable(ROOT) { Some(i) => t = i, None => return }
        }
        let page = if t == ROOT { self.ui.viewport.1 } else { self.ui.node(t).rect.h };
        if self.ui.scroll_node(t, 0.0, pages * page * 0.9 + pixels) {
            self.settle();
        }
    }
    fn first_scrollable(&self, id: u32) -> Option<u32> {
        if self.ui.scroll_range(id)[1] > 0.0 {
            return Some(id);
        }
        self.ui.node(id).children.iter().find_map(|&c| self.first_scrollable(c))
    }

}

/// What a screen reader may ask for.
#[cfg(feature = "reader-tree")]
impl Session {
    /// Long lists make more rows from now on.
    pub(crate) fn act_listen(&mut self) {
        self.settle();
    }
    pub(crate) fn act_focus(&mut self, id: u32) {
        if self.ui.can_focus(id) {
            self.focus(id, true);
            self.flush();
        }
    }
    pub(crate) fn act_click(&mut self, id: u32) {
        self.click_node(id);
        self.flush();
    }
    pub(crate) fn act_value(&mut self, id: u32, text: &str) {
        if !self.ui.can_focus(id) {
            return;
        }
        if self.ui.node(id).tag == Tag::Range {
            let n = crate::value::to_number(text);
            if n.is_finite() {
                self.set_range(id, n);
            }
            return;
        }
        self.change(id, |e| {
            e.select(0, e.text.len());
            if text.is_empty() { e.delete(false) } else { e.insert(text, false) }
        });
    }
    pub(crate) fn act_range_step(&mut self, id: u32, steps: f64) {
        if self.ui.can_focus(id) && self.ui.node(id).tag == Tag::Range {
            self.step_range(id, steps);
        }
    }
    pub(crate) fn act_range_value(&mut self, id: u32, v: f64) {
        if self.ui.can_focus(id) && self.ui.node(id).tag == Tag::Range {
            self.set_range(id, v);
        }
    }
    pub(crate) fn act_insert(&mut self, id: u32, text: &str) {
        if !self.ui.can_focus(id) {
            return;
        }
        self.change(id, |e| if text.is_empty() { e.delete(false) } else { e.insert(text, false) });
    }
    pub(crate) fn act_select(&mut self, id: u32, anchor: usize, caret: usize) {
        if let Some(e) = self.ui.edit_mut(id).filter(|e| e.text.is_char_boundary(anchor) && e.text.is_char_boundary(caret)) {
            e.select(anchor, caret);
            self.show_caret(id);
        }
    }
    pub(crate) fn act_reveal(&mut self, id: u32) {
        self.ui.reveal(self.ui.node(id).parent, self.ui.seen_box(id));
        self.settle();
    }
}

impl Session {
    pub fn cursor(&self) -> Cursor {
        if self.ui.menu.is_some() {
            return Cursor::Default;
        }
        if let Some(Drag::Text(..) | Drag::Page(..)) = self.drag {
            return Cursor::Text;
        }
        let h = self.ui.hovered;
        if h == NONE {
            return Cursor::Default;
        }
        match self.ui.style_of(h).cursor {
            Cursor::Auto if self.ui.node(h).tag == Tag::Text && self.ui.may_pick(h) => Cursor::Text,
            Cursor::Auto => Cursor::Default,
            c => c,
        }
    }

    /// Draws what is new into a buffer that still holds the last frame. Returns the part that was
    /// drawn (left, top, right, bottom), or None if it was everything.
    pub fn draw_new(&mut self, pixels: &mut [u32], size: (u32, u32), scale: f32, masks: &mut Masks) -> Option<[i32; 4]> {
        let Some(r) = self.ui.part.filter(|_| !self.ui.needs_paint && !self.blinked && !self.unfinished) else {
            self.draw_cpu(pixels, size, scale, masks);
            return None;
        };
        let part = [
            ((r.x * scale).floor() as i32 - 1).clamp(0, size.0 as i32), ((r.y * scale).floor() as i32 - 1).clamp(0, size.1 as i32),
            (((r.x + r.w) * scale).ceil() as i32 + 1).clamp(0, size.0 as i32), (((r.y + r.h) * scale).ceil() as i32 + 1).clamp(0, size.1 as i32),
        ];
        let mut c = Canvas { pixels, width: size.0 as usize, masks, under: Vec::new() };
        let cover = paint::cover(&self.ui, scale, &part);
        if cover.is_empty() {
            c.clear(paint::canvas_color(&self.ui), &part);
        }
        paint::paint_part(&mut self.ui, scale, part, cover, &mut c);
        Some(part)
    }

    pub fn draw_cpu(&mut self, pixels: &mut [u32], size: (u32, u32), scale: f32, masks: &mut Masks) {
        let mut c = Canvas { pixels, width: size.0 as usize, masks, under: Vec::new() };
        let all = [0, 0, size.0 as i32, size.1 as i32];
        let cover = paint::cover(&self.ui, scale, &all);
        if cover.is_empty() {
            c.clear(paint::canvas_color(&self.ui), &all);
        }
        self.unfinished = paint::paint(&mut self.ui, scale, size, cover, &mut c);
    }

    pub fn node_count(&self) -> usize {
        self.ui.live_nodes()
    }
    /// How many different styles are kept.
    pub fn style_count(&self) -> usize {
        self.ui.styles.len()
    }
    /// Without transitions, for people who asked their system for less movement.
    pub fn set_calm(&mut self, on: bool) {
        self.store.calm = on;
        self.ui.set_calm(on);
        self.settle();
    }
    /// Whether the system wants dark colours. An app that chose for itself keeps what it chose.
    pub fn set_dark(&mut self, on: bool) {
        self.system_dark = on;
        self.ui.set_dark(self.store.theme.unwrap_or(on));
        self.settle();
    }
    /// What `setTheme` was last given: dark, light, or whatever the system has.
    pub fn theme(&self) -> Option<bool> {
        self.store.theme
    }
    pub fn is_dark(&self) -> bool {
        self.ui.dark
    }
    /// Whether the window is out of sight, so that things that move without an end can wait.
    pub fn set_asleep(&mut self, on: bool) {
        self.ui.asleep = on;
    }
    /// Bytes of unpacked pictures held right now.
    /// Pictures from outside that are remembered.
    #[cfg(feature = "pictures")]
    pub fn outside_pictures(&self) -> usize {
        self.ui.images.outside.len()
    }
    pub fn image_bytes(&self) -> usize {
        self.ui.images.bytes()
    }

    // ---- helpers for tests ----

    fn find(&self, id: u32, text: &str) -> Option<u32> {
        let n = self.ui.node(id);
        if n.tag == Tag::Text {
            return (n.text.trim() == text).then_some(id);
        }
        let mut all = String::new();
        self.ui.text_content(id, &mut all);
        if !all.contains(text) {
            return None;
        }
        n.children.iter().find_map(|&c| self.find(c, text)).or((all.trim() == text).then_some(id))
    }

    /// Everything on the page as text, one line per run.
    pub fn text(&self) -> String {
        fn go(ui: &Ui, id: u32, out: &mut String) {
            let n = ui.node(id);
            if n.tag == Tag::Text && !n.text.trim().is_empty() {
                out.push_str(n.text.trim());
                out.push('\n');
            }
            n.children.iter().for_each(|&c| go(ui, c, out));
        }
        let mut s = String::new();
        go(&self.ui, ROOT, &mut s);
        s
    }

    /// Every element with its box: (tag, x, y, w, h, own text). Used to compare with browsers.
    pub fn boxes(&self) -> Vec<(String, [f32; 4], String)> {
        fn go(ui: &Ui, id: u32, out: &mut Vec<(String, [f32; 4], String)>) {
            let n = ui.node(id);
            if n.tag == Tag::Text {
                return;
            }
            let b = ui.seen_box(id);
            let own = n.children.iter().filter(|&&c| ui.node(c).tag == Tag::Text).map(|&c| ui.node(c).text.to_string()).collect::<Vec<_>>().join("");
            out.push((if n.tag == Tag::List { "div".into() } else { format!("{:?}", n.tag).to_lowercase() }, [b.x, b.y, b.w, b.h], own));
            n.children.iter().for_each(|&c| go(ui, c, out));
        }
        let mut out = Vec::new();
        go(&self.ui, ROOT, &mut out);
        out
    }

    /// Window position and size of the element that shows exactly this text: x, y, w, h.
    pub fn bounds(&self, text: &str) -> Option<[f32; 4]> {
        let id = self.find(ROOT, text)?;
        let b = self.ui.seen_box(id);
        Some([b.x, b.y, b.w, b.h])
    }

    /// Bounds of the element around that text (its parent box).
    pub fn box_bounds(&self, text: &str) -> Option<[f32; 4]> {
        let id = self.ui.node(self.find(ROOT, text)?).parent;
        let b = self.ui.seen_box(id);
        Some([b.x, b.y, b.w, b.h])
    }

    /// Clicks the middle of the element with this text, through the same path as a real mouse.
    pub fn click(&mut self, text: &str) {
        let b = self.bounds(text).unwrap_or_else(|| panic!("no element shows {text:?}; the page has:\n{}", self.text()));
        self.pointer_moved(b[0] + b[2] / 2.0, b[1] + b[3] / 2.0);
        self.ui.verify();
        self.pointer_down();
        self.ui.verify();
        self.pointer_up();
        self.ui.verify();
    }

    /// Colour of the text that reads exactly like this, as 0xAARRGGBB.
    pub fn text_color(&self, text: &str) -> Option<u32> {
        self.find(ROOT, text).map(|id| self.ui.style_of(id).text.color)
    }

    /// A field by its placeholder or `aria-label`.
    pub fn field(&self, name: &str) -> u32 {
        let hit = |i: u32| self.ui.edit(i).map_or(false, |e| *e.placeholder == *name) || self.ui.more_of(i).and_then(|m| m.label.as_deref()).map_or(false, |l| l == name);
        self.ui.first_inside(ROOT, &hit).unwrap_or_else(|| panic!("no field {name:?}"))
    }
    pub fn click_field(&mut self, name: &str) {
        let id = self.field(name);
        let r = self.ui.seen_box(id);
        self.pointer_moved(r.x + r.w / 2.0, r.y + r.h / 2.0);
        self.pointer_down();
        self.ui.verify();
        self.pointer_up();
        self.ui.verify();
    }
    pub fn value_of(&self, name: &str) -> String {
        self.ui.edit(self.field(name)).map(|e| e.text.clone()).unwrap_or_default()
    }
    pub fn is_checked(&self, name: &str) -> bool {
        self.ui.node(self.field(name)).state & CHECKED != 0
    }
    /// The text of the field in use: before the selection, selected, after it.
    pub fn typing(&self) -> Option<(String, String, String)> {
        let e = self.ui.edit(self.ui.focused).filter(|_| self.ui.focused != NONE)?;
        let r = e.selection();
        Some((e.text[..r.start].into(), e.text[r.clone()].into(), e.text[r.end..].into()))
    }
    /// The words on, or the name of, what has the focus.
    pub fn focused(&self) -> String {
        if self.ui.focused == NONE {
            return String::new();
        }
        let mut s = String::new();
        self.ui.text_content(self.ui.focused, &mut s);
        if !s.is_empty() {
            return s;
        }
        let m = self.ui.more_of(self.ui.focused);
        m.and_then(|m| m.label.as_ref()).map(|l| l.to_string()).or(m.and_then(|m| m.edit.as_ref()).map(|e| e.placeholder.to_string())).unwrap_or_default()
    }

    /// Presses keys as a person would: `press("ctrl+shift+ArrowLeft")`, or a single letter.
    pub fn press(&mut self, keys: &str) {
        let mut p = Press::default();
        let mut rest = keys;
        while let Some((m, r)) = rest.split_once('+').filter(|(m, _)| matches!(*m, "ctrl" | "shift" | "alt" | "meta")) {
            match m { "ctrl" => p.ctrl = true, "shift" => p.shift = true, "alt" => p.alt = true, _ => p.meta = true }
            rest = r;
        }
        p.key = rest.into();
        if rest.chars().count() == 1 && !p.ctrl && !p.meta {
            p.text = Some(rest.into());
        }
        self.key_down(&p);
        self.ui.verify();
        self.key_up_press(&p);
        self.ui.verify();
    }
    /// Types letter by letter.
    pub fn type_keys(&mut self, text: &str) {
        for c in text.chars() {
            match c { '\n' => self.press("Enter"), c => self.press(&c.to_string()) }
        }
    }
    /// Works everything out again and compares, for tests.
    pub fn ui_check(&mut self) {
        self.ui.verify();
    }
    pub fn set_clipboard(&mut self, text: &str) {
        self.clipboard.set(text);
    }
    pub fn clipboard_text(&mut self) -> String {
        self.clipboard.get().unwrap_or_default()
    }
}

/// How far a row starts from the left edge of the letters' area.
pub(crate) fn indent(e: &Edit, row: usize, room: f32, align: TextAlign) -> f32 {
    let free = (room - e.lines.get(row).map_or(0.0, |r| r.width)).max(0.0);
    let by = match align { TextAlign::Left => 0.0, TextAlign::Center => free / 2.0, TextAlign::Right => free };
    by - e.shift
}
