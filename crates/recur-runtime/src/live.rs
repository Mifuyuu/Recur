//! `recur dev`: exchanges the code, the CSS and the files of an app while it runs. Only the `live`
//! feature brings this in, and programs that `recur build` makes never have it.
use crate::app::App;
use crate::dom::{Cx, Ui, ROOT};
use crate::images::Images;
use crate::native::{Done, Fail, FileInfo, JobRef};
use crate::store::{Event, Setter, Store};
use crate::style::{Tag, DISABLED};
use crate::text::Fonts;
use crate::Str;
use recur_native::{Answer, FileOp, Parse};
use std::any::Any;

impl Ui {
    /// Takes over the CSS and files of another version of the app. A full render has to follow, which
    /// says again what each element is.
    pub(crate) fn exchange(&mut self, app: &'static App) {
        // Classes are numbered by name, so the same class can have another number now.
        let (old, new) = (self.sheet.class_names, app.sheet.class_names);
        for set in &mut self.class_sets {
            let ids = set.iter().filter_map(|c| {
                let name = old.iter().find(|n| n.1 == *c)?.0;
                new.binary_search_by(|n| n.0.cmp(name)).ok().map(|i| new[i].1)
            });
            *set = ids.collect();
        }
        self.sheet = app.sheet;
        self.media_on = self.look_at_media();
        self.drawings = app.drawings;
        let other_pictures = !self.images.same_files(app.images);
        if other_pictures {
            let (wake, moving) = (self.images.wake.take(), self.images.moving);
            #[cfg(feature = "pictures")]
            let outside = std::mem::take(&mut self.images.outside);
            self.images = Images::new(app.images, app.image_memory);
            (self.images.wake, self.images.moving) = (wake, moving);
            #[cfg(feature = "pictures")]
            {
                self.images.outside = outside;
            }
        }
        let other_fonts = !self.fonts.same_files(app.fonts);
        if other_fonts {
            self.fonts = Fonts::new(app.fonts);
        }
        let mut stack = vec![ROOT];
        while let Some(id) = stack.pop() {
            stack.extend(&self.node(id).children);
            self.node_mut(id).state &= !DISABLED;
            if let Some(e) = &mut self.node_mut(id).extra {
                e.on_click = None;
                if let Some(m) = &mut e.more {
                    m.handlers = Default::default();
                    (m.label, m.live, m.tab_index, m.plain_button, m.window_button, m.mark) = (None, 0, None, false, 0, None);
                    (m.worn, m.traced, m.said) = (None, None, None);
                    (m.id, m.html_for, m.name, m.radio_value) = (None, None, None, None);
                    #[cfg(feature = "pictures")]
                    {
                        m.heard = Default::default();
                    }
                    if other_pictures {
                        m.image = None;
                    }
                    if let Some(e) = &mut m.edit {
                        e.forget_attributes();
                    }
                    if let Some(r) = &mut m.range {
                        r.forget_attributes();
                    }
                }
            }
        }
        self.restyle_tree(ROOT, true);
        if other_fonts {
            let mut stack = vec![ROOT];
            while let Some(id) = stack.pop() {
                stack.extend(&self.node(id).children);
                self.node_mut(id).cache.clear();
                if self.node(id).tag == Tag::Text {
                    self.measure_text(id);
                }
            }
        }
        self.invalidate(ROOT);
    }
}

impl Cx<'_> {
    /// `useState` whose place among the hooks of its component does not depend on the others.
    pub fn live_state<T: Clone + 'static>(&mut self, slot: u32, init: impl FnOnce(&mut Store) -> T) -> (T, Setter<T>) {
        let me = self.path_now();
        self.store.make_room(me, slot, true);
        if self.store.is_empty_hook(me, slot) {
            let v = init(self.store);
            self.store.fill(me, slot, Box::new(v));
            return self.use_state(slot, |_| unreachable!());
        }
        self.use_state(slot, init)
    }
    pub fn live_effect(&mut self, slot: u32, deps: Option<Vec<crate::Dep>>, f: crate::EffectFn) {
        let me = self.path_now();
        self.store.make_room(me, slot, false);
        self.use_effect(slot, deps, f)
    }
    pub fn live_memo<T: Clone + 'static>(&mut self, slot: u32, deps: Vec<crate::Dep>, compute: impl FnOnce(&mut Store) -> T) -> T {
        let me = self.path_now();
        self.store.make_room(me, slot, true);
        self.use_memo(slot, deps, compute)
    }
    pub fn live_reducer<S: Clone + 'static, A: 'static>(
        &mut self,
        slot: u32,
        init: impl FnOnce(&mut Store) -> S,
        reducer: std::rc::Rc<dyn Fn(&mut Store, S, A) -> S>,
    ) -> (S, crate::store::Dispatch<S, A>) {
        let me = self.path_now();
        self.store.make_room(me, slot, true);
        self.use_reducer(slot, init, reducer)
    }
    pub fn drop_hook(&mut self, slot: u32) {
        let me = self.path_now();
        let c = self.store.drop_hook(me, slot);
        self.store.dropped.extend(c);
    }
    /// How many elements are open, and closing them down to that number after a mistake in the middle.
    pub fn open_elements(&self) -> usize {
        self.depth()
    }
    pub fn close_down_to(&mut self, n: usize) {
        while self.depth() > n {
            self.close();
        }
    }
}

impl Event {
    /// The same event, for code that has to own it. `join` brings back what that code said about it.
    pub fn twin(&self) -> Event {
        Event {
            stopped: self.stopped.clone(), prevented: self.prevented.clone(), value: self.value.clone(), checked: self.checked, key: self.key.clone(),
            shift: self.shift, ctrl: self.ctrl, alt: self.alt, meta: self.meta, repeat: self.repeat,
            client_x: self.client_x, client_y: self.client_y, button: self.button,
            scroll_top: self.scroll_top, scroll_left: self.scroll_left, scroll_height: self.scroll_height, scroll_width: self.scroll_width,
            client_height: self.client_height, client_width: self.client_width,
        }
    }
    pub fn join(&self, twin: &Event) {
        self.stopped.set(twin.stopped.get());
        self.prevented.set(twin.prevented.get());
    }
}

type Raw = Box<dyn Any + Send>;

impl Store {
    /// `loadData` for a type that is only known while the program runs.
    pub fn load_raw(&mut self, name: Str, parse: Parse, done: Option<Box<dyn FnOnce(&mut Store, Raw, FileInfo)>>, fail: Option<Fail>) -> JobRef {
        let id = self.natives().engine.file(FileOp::Read { name: name.to_string(), parse: Some(parse) });
        let done = done.map(|d| Box::new(move |st: &mut Store, a: Answer| if let Answer::Value(v, i) = a { d(st, v, i) }) as Done<Answer>);
        self.expect("loadData", id, done, fail)
    }
    #[cfg(feature = "network")]
    pub fn fetch_raw(&mut self, address: Str, send: crate::native::Fetch, parse: Parse, done: Option<Box<dyn FnOnce(&mut Store, Raw, crate::native::Reply)>>, fail: Option<Fail>) -> JobRef {
        let id = self.natives().engine.fetch(send.to(address), Some(parse));
        let done = done.map(|d| Box::new(move |st: &mut Store, a: Answer| if let Answer::Fetched(Ok(v), r) = a { d(st, v, r) }) as Done<Answer>);
        self.expect("fetchJson", id, done, fail)
    }
    /// Runs something once what is going on now has ended.
    pub fn later(&mut self, f: Box<dyn FnOnce(&mut Store)>) {
        self.timer_once(f);
    }
}
