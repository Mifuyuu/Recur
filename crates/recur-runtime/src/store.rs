//! State of components (`useState`, `useEffect`) and timers. It lives outside the node tree so event
//! handlers can change it.
use crate::Str;
use std::any::Any;
use std::cell::Cell;
use std::collections::HashMap;
use std::marker::PhantomData;
use std::rc::Rc;

#[derive(Default)]
struct Instance {
    seen: u32,
    /// The list and the row of a `<VirtualList>` it is part of.
    row: Option<(u64, u64)>,
    /// A setter was used, so that starting over would lose something.
    changed: bool,
    slots: Vec<Box<dyn Any>>,
}

impl Instance {
    /// Its row left the screen. Effects end and will start again when it is back, while state that was
    /// changed stays. Returns whether there is anything to keep.
    fn rest(&mut self, gone: &mut Vec<(u64, Task)>) -> bool {
        for e in self.slots.iter_mut().filter_map(|s| s.downcast_mut::<EffectSlot>()) {
            gone.extend(e.cleanup.take().map(|c| (e.born, c)));
            (e.deps, e.next) = (None, None);
        }
        self.changed
    }
    /// It is gone for good.
    fn leave(&mut self, gone: &mut Vec<(u64, Task)>) {
        gone.extend(self.slots.iter_mut().filter_map(|s| s.downcast_mut::<EffectSlot>()).filter_map(|e| Some((e.born, e.cleanup.take()?))));
    }
}

/// Cleanups in the order their effects were first met: a component before those inside it, as in React.
fn in_order(mut gone: Vec<(u64, Task)>) -> Vec<Task> {
    gone.sort_by_key(|g| g.0);
    gone.into_iter().map(|g| g.1).collect()
}

pub type Task = Rc<dyn Fn(&mut Store)>;
/// The body of `useEffect`. What it returns runs before the next time and when the component goes away.
pub type EffectFn = Rc<dyn Fn(&mut Store) -> Option<Task>>;

/// One value from a dependency list, compared the way React compares them.
pub enum Dep {
    Bits(u64, u64),
    Text(Str),
    /// Lists and functions are the same only when they are the same one. Keeping it alive keeps its
    /// address from being used again.
    Held(usize, #[allow(dead_code)] Box<dyn Any>),
    /// Objects are plain values here, so they are compared field by field.
    Fields(Vec<Dep>),
}
impl PartialEq for Dep {
    fn eq(&self, o: &Dep) -> bool {
        match (self, o) {
            (Dep::Bits(a, b), Dep::Bits(c, d)) => a == c && b == d,
            (Dep::Text(a), Dep::Text(b)) => a == b,
            (Dep::Held(a, _), Dep::Held(b, _)) => a == b,
            (Dep::Fields(a), Dep::Fields(b)) => a == b,
            _ => false,
        }
    }
}
impl Dep {
    pub fn num(n: f64) -> Dep {
        // `Object.is`: every NaN is the same, 0 and -0 are not.
        Dep::Bits(if n.is_nan() { f64::NAN.to_bits() } else { n.to_bits() }, 0)
    }
    pub fn bool(b: bool) -> Dep {
        Dep::Bits(b as u64, 1)
    }
    pub fn text(s: Str) -> Dep {
        Dep::Text(s)
    }
    pub fn held<T: ?Sized + 'static>(r: Rc<T>) -> Dep {
        Dep::Held(Rc::as_ptr(&r) as *const () as usize, Box::new(r))
    }
    pub fn setter<T>(s: Setter<T>) -> Dep {
        Dep::Bits(s.instance, s.slot as u64 + 2)
    }
    pub fn dispatch<S, A>(d: Dispatch<S, A>) -> Dep {
        Dep::Bits(d.instance, d.slot as u64 + 2)
    }
}

struct EffectSlot {
    /// Counts up over all effects, so that those that end together do so in the order they were written.
    born: u64,
    deps: Option<Vec<Dep>>,
    cleanup: Option<Task>,
    /// Set while the component renders, taken when the effect runs.
    next: Option<EffectFn>,
}

struct MemoSlot<T> {
    deps: Vec<Dep>,
    value: T,
}

struct ReducerSlot<S, A> {
    state: S,
    reducer: Rc<dyn Fn(&mut Store, S, A) -> S>,
}

/// A place in the list of a component's hooks that nothing uses, because the code changed while it ran.
#[cfg(feature = "live")]
struct Empty;

struct Timer {
    id: f64,
    at: f64,
    every: Option<f64>,
    run: Task,
}

#[derive(Default)]
pub struct Store {
    instances: HashMap<u64, Instance>,
    generation: u32,
    pub(crate) dirty: bool,
    pub(crate) rendering: bool,
    /// Effects of components still rendering, with the one they belong to, then effects ready to run: children before parents.
    waiting: Vec<(u64, (u64, u32))>,
    ready: Vec<(u64, u32)>,
    effects: u64,
    timers: Vec<Timer>,
    last_timer: f64,
    /// Milliseconds since the app started, as of the event being handled.
    pub(crate) now: f64,
    pub(crate) native: Option<Box<crate::native::Natives>>,
    /// The row being drawn, and the lists drawn in this round.
    row: Option<(u64, u64)>,
    lists: Vec<u64>,
    /// Cleanups of hooks that the code no longer has.
    #[cfg(feature = "live")]
    pub(crate) dropped: Vec<Task>,
    /// What goes on after an `await`, in order.
    pub(crate) soon: std::collections::VecDeque<Box<dyn FnOnce(&mut Store)>>,
    /// What is asked of elements through `useRef`.
    pub(crate) wishes: Vec<(crate::later::NodeRef, crate::later::Wish)>,
    /// What the app wants done to its window, and how that is: maximised, and in use.
    pub(crate) asks: Vec<crate::bar::Ask>,
    pub(crate) window: (bool, bool),
    /// `useWindow` is used, so a change there is worth drawing.
    pub(crate) window_seen: bool,
    /// Whether things should not move much.
    pub(crate) calm: bool,
    /// Dark or light, if the app chose with `setTheme`.
    pub(crate) theme: Option<bool>,
    /// What `showMenu` was asked for.
    pub(crate) menu: Option<Vec<crate::menu::MenuItem>>,
    /// Queued `readClipboard` / `writeClipboard` requests, drained on the next flush.
    pub(crate) clipboard_ops: std::collections::VecDeque<ClipboardOp>,
    pub(crate) clipboard_count: u64,
    #[cfg(feature = "pictures")]
    pub(crate) pictures: crate::outside::Mail,
}

pub(crate) enum ClipboardOp {
    Read { id: u64, done: Option<crate::native::Done<Str>>, fail: Option<crate::native::Fail> },
    Write { id: u64, text: Str, done: Option<crate::native::Done<()>>, fail: Option<crate::native::Fail> },
}

/// The `setX` half of `useState`.
pub struct Setter<T> {
    instance: u64,
    slot: u32,
    _t: PhantomData<fn(T)>,
}
impl<T> Clone for Setter<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for Setter<T> {}

/// The `dispatch` half of `useReducer`.
pub struct Dispatch<S, A> {
    instance: u64,
    slot: u32,
    _t: PhantomData<fn(S, A)>,
}
impl<S, A> Clone for Dispatch<S, A> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<S, A> Copy for Dispatch<S, A> {}

/// What event handlers receive. Each kind of event fills in the parts it has.
#[derive(Default)]
pub struct Event {
    pub(crate) stopped: Cell<bool>,
    pub(crate) prevented: Cell<bool>,
    /// `e.target.value` and `e.target.checked`
    pub value: Str,
    pub checked: bool,
    /// `e.key`, with the names browsers use.
    pub key: Str,
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub meta: bool,
    pub repeat: bool,
    /// `MouseEvent` coordinates in CSS pixels and button index (0 left, 1 middle, 2 right).
    pub client_x: f64,
    pub client_y: f64,
    pub button: f64,
    /// `UIEvent` scroll metrics on `e.target` / `e.currentTarget`.
    pub scroll_top: f64,
    pub scroll_left: f64,
    pub scroll_height: f64,
    pub scroll_width: f64,
    pub client_height: f64,
    pub client_width: f64,
}
impl Event {
    pub fn stop_propagation(&self) {
        self.stopped.set(true);
    }
    pub fn prevent_default(&self) {
        self.prevented.set(true);
    }
}

pub type Handler = Rc<dyn Fn(&mut Store, &Event)>;

impl Store {
    /// `minimizeWindow()`, `maximizeWindow()` and `closeWindow()`, by the numbers in `bar.rs`.
    pub fn ask_window(&mut self, which: f64) {
        self.asks.extend(crate::bar::Ask::of(which as u8));
    }
    /// `useWindow().maximized` and `.focused`, and what `matchMedia` says of less movement.
    pub fn window_is(&mut self, which: f64) -> bool {
        if which == 2.0 {
            return self.calm;
        }
        self.window_seen = true;
        if which == 0.0 { self.window.0 } else { self.window.1 }
    }
    /// `setTheme("dark")`. Anything but dark and light means what the system has.
    pub fn set_theme(&mut self, t: Str) {
        self.theme = match &*t { "dark" => Some(true), "light" => Some(false), _ => None };
    }
    /// `showMenu([...])`: opens a menu at the pointer.
    pub fn show_menu(&mut self, items: Vec<crate::menu::MenuItem>) {
        self.menu = Some(items);
    }

    pub(crate) fn begin(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.dirty = false;
        self.rendering = true;
        self.lists.clear();
    }

    // ---- rows of long lists ----

    pub(crate) fn in_row(&self) -> bool {
        self.row.is_some()
    }
    pub(crate) fn enter_row(&mut self, row: Option<(u64, u64)>) {
        self.row = row;
    }
    pub(crate) fn saw_list(&mut self, list: u64) {
        self.lists.push(list);
    }
    /// Like `begin`, when only the rows of one list are drawn again.
    pub(crate) fn begin_rows(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.rendering = true;
    }
    pub(crate) fn end_rows(&mut self, list: u64) -> Vec<Task> {
        self.rendering = false;
        let g = self.generation;
        let mut gone = Vec::new();
        self.instances.retain(|_, i| i.row.map_or(true, |r| r.0 != list) || i.seen == g || i.rest(&mut gone));
        in_order(gone)
    }
    /// Keys of rows that are out of sight but whose state is kept.
    pub(crate) fn parked(&self, list: u64) -> Vec<u64> {
        let mut v: Vec<u64> = self.instances.values().filter_map(|i| i.row.filter(|r| r.0 == list && i.changed).map(|r| r.1)).collect();
        v.sort_unstable();
        v.dedup();
        v
    }
    /// These rows are no longer in the data.
    pub(crate) fn forget_rows(&mut self, list: u64, keys: &[u64]) {
        for i in self.instances.values_mut().filter(|i| i.row.is_some_and(|r| r.0 == list && keys.contains(&r.1))) {
            i.changed = false;
        }
    }
    /// Drops the state of components that are no longer on screen. Returns their cleanups.
    pub(crate) fn end(&mut self) -> Vec<Task> {
        self.rendering = false;
        let g = self.generation;
        let mut gone = Vec::new();
        self.instances.retain(|_, i| {
            if i.seen != g && i.row.is_some_and(|r| self.lists.contains(&r.0)) {
                return i.rest(&mut gone);
            }
            if i.seen != g {
                i.leave(&mut gone);
            }
            i.seen == g
        });
        #[cfg_attr(not(feature = "live"), allow(unused_mut))]
        let mut gone = in_order(gone);
        #[cfg(feature = "live")]
        gone.append(&mut self.dropped);
        gone
    }

    pub(crate) fn use_state<T: Clone + 'static>(&mut self, instance: u64, slot: u32, init: impl FnOnce(&mut Store) -> T) -> (T, Setter<T>) {
        let have = self.instances.get(&instance).map_or(0, |i| i.slots.len());
        if have <= slot as usize {
            let v = init(self);
            let row = self.row;
            let inst = self.instances.entry(instance).or_default();
            debug_assert_eq!(inst.slots.len(), slot as usize, "hooks must run in order");
            inst.row = row;
            inst.slots.push(Box::new(v));
        }
        let inst = self.instances.get_mut(&instance).unwrap();
        inst.seen = self.generation;
        let v = inst.slots[slot as usize].downcast_ref::<T>().unwrap().clone();
        (v, Setter { instance, slot, _t: PhantomData })
    }

    pub(crate) fn use_memo<T: Clone + 'static>(&mut self, instance: u64, slot: u32, deps: Vec<Dep>, compute: impl FnOnce(&mut Store) -> T) -> T {
        if let Some(inst) = self.instances.get_mut(&instance) {
            if let Some(m) = inst.slots.get(slot as usize).and_then(|s| s.downcast_ref::<MemoSlot<T>>()) {
                if m.deps == deps {
                    inst.seen = self.generation;
                    return m.value.clone();
                }
            }
        }
        let value = compute(self);
        let row = self.row;
        let inst = self.instances.entry(instance).or_default();
        inst.seen = self.generation;
        inst.row = row;
        let cell = Box::new(MemoSlot { deps, value: value.clone() });
        if inst.slots.len() <= slot as usize {
            debug_assert_eq!(inst.slots.len(), slot as usize, "hooks must run in order");
            inst.slots.push(cell);
        } else {
            inst.slots[slot as usize] = cell;
        }
        value
    }

    pub(crate) fn use_reducer<S: Clone + 'static, A: 'static>(
        &mut self,
        instance: u64,
        slot: u32,
        init: impl FnOnce(&mut Store) -> S,
        reducer: Rc<dyn Fn(&mut Store, S, A) -> S>,
    ) -> (S, Dispatch<S, A>) {
        let existing = self.instances.get(&instance).and_then(|i| i.slots.get(slot as usize)).is_some_and(|s| s.is::<ReducerSlot<S, A>>());
        if !existing {
            let state = init(self);
            let row = self.row;
            let inst = self.instances.entry(instance).or_default();
            inst.row = row;
            let cell = Box::new(ReducerSlot { state, reducer });
            if inst.slots.len() <= slot as usize {
                debug_assert_eq!(inst.slots.len(), slot as usize, "hooks must run in order");
                inst.slots.push(cell);
            } else {
                inst.slots[slot as usize] = cell;
            }
        } else {
            let inst = self.instances.get_mut(&instance).unwrap();
            inst.slots[slot as usize].downcast_mut::<ReducerSlot<S, A>>().unwrap().reducer = reducer;
        }
        let inst = self.instances.get_mut(&instance).unwrap();
        inst.seen = self.generation;
        let v = inst.slots[slot as usize].downcast_ref::<ReducerSlot<S, A>>().unwrap().state.clone();
        (v, Dispatch { instance, slot, _t: PhantomData })
    }

    pub(crate) fn use_effect(&mut self, instance: u64, slot: u32, deps: Option<Vec<Dep>>, f: EffectFn) {
        let row = self.row;
        let inst = self.instances.entry(instance).or_default();
        inst.seen = self.generation;
        inst.row = row;
        if inst.slots.len() <= slot as usize {
            debug_assert_eq!(inst.slots.len(), slot as usize, "hooks must run in order");
            self.effects += 1;
            inst.slots.push(Box::new(EffectSlot { born: self.effects, deps: None, cleanup: None, next: None }));
        } else {
            let e = inst.slots[slot as usize].downcast_ref::<EffectSlot>().unwrap();
            if deps.is_some() && e.deps == deps {
                return;
            }
        }
        let e = inst.slots[slot as usize].downcast_mut::<EffectSlot>().unwrap();
        e.deps = deps;
        e.next = Some(f);
        self.waiting.push((instance, (instance, slot)));
    }

    /// Makes sure that a hook can be used on its own, whichever others there are.
    #[cfg(feature = "live")]
    pub(crate) fn make_room(&mut self, instance: u64, slot: u32, state: bool) {
        if let Some(i) = self.instances.get_mut(&instance) {
            while i.slots.len() < slot as usize {
                i.slots.push(Box::new(Empty));
            }
            if !state && i.slots.get(slot as usize).is_some_and(|s| s.is::<Empty>()) {
                self.effects += 1;
                i.slots[slot as usize] = Box::new(EffectSlot { born: self.effects, deps: None, cleanup: None, next: None });
            }
        } else if slot > 0 {
            let row = self.row;
            let i = self.instances.entry(instance).or_default();
            i.row = row;
            i.slots.resize_with(slot as usize, || Box::new(Empty));
        }
    }
    /// The code no longer has this hook.
    #[cfg(feature = "live")]
    pub(crate) fn drop_hook(&mut self, instance: u64, slot: u32) -> Option<Task> {
        let s = self.instances.get_mut(&instance)?.slots.get_mut(slot as usize)?;
        std::mem::replace(s, Box::new(Empty)).downcast::<EffectSlot>().ok()?.cleanup
    }
    #[cfg(feature = "live")]
    pub(crate) fn fill(&mut self, instance: u64, slot: u32, v: Box<dyn Any>) {
        if let Some(s) = self.instances.get_mut(&instance).and_then(|i| i.slots.get_mut(slot as usize)).filter(|s| s.is::<Empty>()) {
            *s = v;
        }
    }
    #[cfg(feature = "live")]
    pub(crate) fn is_empty_hook(&self, instance: u64, slot: u32) -> bool {
        self.instances.get(&instance).and_then(|i| i.slots.get(slot as usize)).is_some_and(|s| s.is::<Empty>())
    }

    /// A component has rendered, and so have its children: its effects may join the queue.
    pub(crate) fn rendered(&mut self, instance: u64) {
        if !self.waiting.is_empty() {
            let ready = &mut self.ready;
            self.waiting.retain(|w| {
                if w.0 == instance {
                    ready.push(w.1);
                }
                w.0 != instance
            });
        }
    }

    /// A custom hook is done: its effects belong to whoever called it, in the place of the call.
    pub(crate) fn hand_over(&mut self, hook: u64, caller: u64) {
        self.waiting.iter_mut().filter(|w| w.0 == hook).for_each(|w| w.0 = caller);
    }

    /// Runs what the last render asked for: first every cleanup, then every effect.
    pub(crate) fn run_effects(&mut self, gone: Vec<Task>) {
        for c in gone {
            c(self);
        }
        let list = std::mem::take(&mut self.ready);
        for w in &list {
            if let Some(c) = self.effect(*w).and_then(|e| e.cleanup.take()) {
                c(self);
            }
        }
        for w in &list {
            if let Some(f) = self.effect(*w).and_then(|e| e.next.take()) {
                let cleanup = f(self);
                if let Some(e) = self.effect(*w) {
                    e.cleanup = cleanup;
                }
            }
        }
    }

    /// The app closes: every component goes away, so their cleanups run once more.
    pub(crate) fn end_all(&mut self) {
        let mut all = Vec::new();
        self.instances.values_mut().for_each(|i| i.leave(&mut all));
        self.timers.clear();
        in_order(all).into_iter().for_each(|c| c(self));
        self.run_soon();
        self.instances.clear();
        self.timers.clear();
    }

    fn effect(&mut self, (instance, slot): (u64, u32)) -> Option<&mut EffectSlot> {
        self.instances.get_mut(&instance)?.slots.get_mut(slot as usize)?.downcast_mut()
    }

    fn slot<T: 'static>(&mut self, s: Setter<T>) -> Option<&mut T> {
        self.instances.get_mut(&s.instance)?.slots.get_mut(s.slot as usize)?.downcast_mut::<T>()
    }

    /// `setX(value)`. Does nothing if the component is gone, as in React.
    pub fn set<T: 'static>(&mut self, s: Setter<T>, value: T) {
        if self.rendering {
            eprintln!("recur: a state setter was called while rendering; the call was ignored");
            return;
        }
        if let Some(v) = self.slot(s) {
            *v = value;
            self.dirty = true;
            if let Some(i) = self.instances.get_mut(&s.instance) {
                i.changed = true;
            }
        }
    }

    /// `setX(previous => next)`. Sees changes made earlier in the same event.
    pub fn update<T: Clone + 'static>(&mut self, s: Setter<T>, f: impl FnOnce(&mut Store, T) -> T) {
        if let Some(v) = self.slot(s) {
            let old = v.clone();
            let new = f(self, old);
            self.set(s, new);
        }
    }

    /// `dispatch(action)` from `useReducer`. Uses the latest reducer and sees earlier dispatches.
    pub fn dispatch<S: Clone + 'static, A: 'static>(&mut self, d: Dispatch<S, A>, action: A) {
        if self.rendering {
            eprintln!("recur: a reducer dispatch was called while rendering; the call was ignored");
            return;
        }
        let Some((old, reducer)) = self.instances.get(&d.instance).and_then(|i| i.slots.get(d.slot as usize)).and_then(|s| s.downcast_ref::<ReducerSlot<S, A>>()).map(|r| (r.state.clone(), r.reducer.clone())) else {
            return;
        };
        let next = reducer(self, old, action);
        if let Some(inst) = self.instances.get_mut(&d.instance) {
            if let Some(r) = inst.slots.get_mut(d.slot as usize).and_then(|s| s.downcast_mut::<ReducerSlot<S, A>>()) {
                r.state = next;
                inst.changed = true;
                self.dirty = true;
            }
        }
    }

    // ---- timers ----

    /// `setTimeout` and `setInterval`. Returns the number that clears it.
    pub fn timer(&mut self, run: Task, ms: f64, repeat: bool) -> f64 {
        if self.rendering {
            eprintln!("recur: a timer was started while rendering; the call was ignored");
            return 0.0;
        }
        // Browsers do not repeat faster than this either.
        let ms = if ms.is_finite() { ms.max(if repeat { 4.0 } else { 0.0 }) } else { 0.0 };
        self.last_timer += 1.0;
        self.timers.push(Timer { id: self.last_timer, at: self.now + ms, every: repeat.then_some(ms), run });
        self.last_timer
    }
    pub fn clear_timer(&mut self, id: f64) {
        self.timers.retain(|t| t.id != id);
    }
    pub(crate) fn next_timer(&self) -> Option<f64> {
        self.timers.iter().map(|t| t.at).reduce(f64::min)
    }
    /// Runs the earliest timer that is due. Returns whether there was one.
    pub(crate) fn run_timer(&mut self) -> bool {
        // Timers for the same moment run in the order they were started.
        let due = (0..self.timers.len()).filter(|&i| self.timers[i].at <= self.now).min_by(|&a, &b| self.timers[a].at.total_cmp(&self.timers[b].at));
        let Some(i) = due else { return false };
        let run = match self.timers[i].every {
            Some(ms) => {
                // After a pause (a sleeping computer), carry on from now instead of catching up.
                let t = &mut self.timers[i];
                t.at = if t.at + ms > self.now { t.at + ms } else { self.now + ms };
                t.run.clone()
            }
            None => self.timers.remove(i).run,
        };
        run(self);
        true
    }
    pub(crate) fn timers_running(&self) -> usize {
        self.timers.len()
    }
}
