//! What `async` functions give back (`Promise`), and `useRef`.
use crate::store::Store;
use crate::value::{List, Str};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Why something did not come: what `catch (e)` gets.
#[derive(Clone, Debug, PartialEq)]
pub struct Trouble {
    pub code: Str,
    pub message: Str,
    /// The number a server answered with, or 0.
    pub status: f64,
    /// Text body returned with an HTTP error status, or empty.
    pub body: Str,
}
impl From<crate::native::Failure> for Trouble {
    fn from(e: crate::native::Failure) -> Trouble {
        Trouble { code: Str::Static(e.code), message: e.message.into(), status: e.status as f64, body: e.body.into() }
    }
}

type Good<T> = Box<dyn FnOnce(&mut Store, T)>;
pub type OnTrouble = Rc<dyn Fn(&mut Store, Trouble)>;

enum State<T> {
    Waiting(Vec<(Good<T>, OnTrouble)>),
    Here(T),
    /// And whether anybody has heard of it.
    Failed(Trouble, bool),
}

/// A value that comes later, or the reason why it does not.
pub struct Later<T>(Rc<RefCell<State<T>>>);
impl<T> Clone for Later<T> {
    fn clone(&self) -> Self {
        Later(self.0.clone())
    }
}

impl<T: Clone + 'static> Later<T> {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Later<T> {
        Later(Rc::new(RefCell::new(State::Waiting(Vec::new()))))
    }

    /// Only the first `resolve` or `reject` counts, as in JavaScript.
    pub fn resolve(&self, st: &mut Store, v: T) {
        let mut s = self.0.borrow_mut();
        let State::Waiting(w) = &mut *s else { return };
        for (good, _) in std::mem::take(w) {
            let v = v.clone();
            st.soon(Box::new(move |st| good(st, v)));
        }
        *s = State::Here(v);
    }
    pub fn reject(&self, st: &mut Store, e: Trouble) {
        let mut s = self.0.borrow_mut();
        let State::Waiting(w) = &mut *s else { return };
        let w = std::mem::take(w);
        *s = State::Failed(e.clone(), !w.is_empty());
        if w.is_empty() {
            // Whoever started it may still be about to look.
            let me = self.clone();
            st.soon(Box::new(move |st| me.unheard(st)));
        }
        for (_, bad) in w {
            let e = e.clone();
            st.soon(Box::new(move |st| bad(st, e)));
        }
    }
    fn unheard(&self, st: &mut Store) {
        if let State::Failed(e, false) = &*self.0.borrow() {
            use crate::native::LogPart::{Source, Text};
            st.console("error", &[Source("async function failed and nothing caught it: "), Text(e.code.clone()), Source(" "), Text(e.message.clone())]);
        }
    }

    /// `await`: goes on with one of the two once it is known how this ended.
    pub fn then(&self, st: &mut Store, good: Good<T>, bad: OnTrouble) {
        match &mut *self.0.borrow_mut() {
            State::Waiting(w) => w.push((good, bad)),
            State::Here(v) => {
                let v = v.clone();
                st.soon(Box::new(move |st| good(st, v)));
            }
            State::Failed(e, heard) => {
                *heard = true;
                let e = e.clone();
                st.soon(Box::new(move |st| bad(st, e)));
            }
        }
    }
    /// The value of one that has already come.
    pub fn value(&self) -> T {
        match &*self.0.borrow() { State::Here(v) => v.clone(), _ => unreachable!("not here yet") }
    }

    /// `Promise.all` for a list.
    pub fn all(st: &mut Store, l: List<Later<T>>) -> Later<List<T>> {
        let out = Later::new();
        let gate = Gate::new();
        l.iter().for_each(|p| gate.wait_for(st, p));
        let (o, o2) = (out.clone(), out.clone());
        gate.open(st).then(st, Box::new(move |st, _| o.resolve(st, Rc::new(l.iter().map(|p| p.value()).collect()))), Rc::new(move |st, e| o2.reject(st, e)));
        out
    }

    /// `Promise.race` for a list. Settles with the first promise that resolves or rejects.
    pub fn race(st: &mut Store, l: List<Later<T>>) -> Later<T> {
        let out = Later::new();
        for p in l.iter() {
            let (o, o2) = (out.clone(), out.clone());
            p.then(st, Box::new(move |st, v| o.resolve(st, v)), Rc::new(move |st, e| o2.reject(st, e)));
        }
        out
    }
}

/// Opens when everything it waits for is there, or as soon as one of them fails.
pub struct Gate {
    left: Rc<Cell<usize>>,
    out: Later<()>,
}
impl Gate {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Gate {
        // One more than there is, so that it cannot open while things are still being added.
        Gate { left: Rc::new(Cell::new(1)), out: Later::new() }
    }
    pub fn wait_for<T: Clone + 'static>(&self, st: &mut Store, p: &Later<T>) {
        self.left.set(self.left.get() + 1);
        let (left, out, bad) = (self.left.clone(), self.out.clone(), self.out.clone());
        p.then(st, Box::new(move |st, _| Gate { left, out }.one(st)), Rc::new(move |st, e| bad.reject(st, e)));
    }
    fn one(&self, st: &mut Store) {
        self.left.set(self.left.get() - 1);
        if self.left.get() == 0 {
            self.out.resolve(st, ());
        }
    }
    pub fn open(&self, st: &mut Store) -> Later<()> {
        self.one(st);
        self.out.clone()
    }
}

/// `useRef(value)`: a place that keeps a value. Changing it does not draw anything again.
pub struct Ref<T>(Rc<RefCell<T>>);
impl<T> Clone for Ref<T> {
    fn clone(&self) -> Self {
        Ref(self.0.clone())
    }
}
impl<T: Clone> Ref<T> {
    pub fn new(v: T) -> Ref<T> {
        Ref(Rc::new(RefCell::new(v)))
    }
    pub fn get(&self) -> T {
        self.0.borrow().clone()
    }
    /// For the next round of a loop: functions made in this one keep what they saw.
    pub fn fresh(&self) -> Ref<T> {
        if Rc::strong_count(&self.0) == 1 { self.clone() } else { Ref::new(self.get()) }
    }
    pub fn put(&self, v: T) {
        // What was there may be the last holder of something that looks at this place when it goes.
        let old = self.0.replace(v);
        drop(old);
    }
}

/// A loop with an `await` in it, one round at a time.
#[derive(Clone)]
pub struct Turn(Rc<(Cell<Round>, Box<dyn Fn(&mut Store, Turn)>)>);
#[derive(Clone, Copy, PartialEq)]
enum Round { Idle, Running, Again }
impl Turn {
    pub fn new(f: impl Fn(&mut Store, Turn) + 'static) -> Turn {
        Turn(Rc::new((Cell::new(Round::Idle), Box::new(f))))
    }
    /// Starts a round. When one is running, which then did not wait for anything, the next starts after it
    /// and not inside it, so that long loops do not use up the stack.
    pub fn go(&self, st: &mut Store) {
        let (state, f) = &*self.0;
        if state.get() != Round::Idle {
            return state.set(Round::Again);
        }
        loop {
            state.set(Round::Running);
            f(st, self.clone());
            if state.replace(Round::Idle) != Round::Again {
                break;
            }
        }
    }
}

/// `useRef<HTMLInputElement>(null)`: an element, while it is on the page.
#[derive(Clone)]
pub struct NodeRef(pub(crate) Rc<Spot>);
/// The element, and where it was when the page was last laid out: left, top, width and height.
pub(crate) struct Spot { pub node: Cell<u32>, pub at: Cell<[f32; 4]> }
/// What an app can ask of an element.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wish { Focus, Blur, Select, Show }
impl NodeRef {
    #[allow(clippy::new_without_default)]
    pub fn new() -> NodeRef {
        NodeRef(Rc::new(Spot { node: Cell::new(crate::dom::NONE), at: Cell::default() }))
    }
    pub fn is_there(&self) -> bool {
        self.0.node.get() != crate::dom::NONE
    }
    /// `getBoundingClientRect()`: left, top, width, height, right and bottom.
    pub fn side(&self, which: f64) -> f64 {
        let r = self.0.at.get().map(|v| v as f64);
        match which as u8 { 4 => r[0] + r[2], 5 => r[1] + r[3], n => r[n as usize & 3] }
    }
    /// Done once the page is as the app wants it, so that this also works for what was only just added.
    pub fn wish(&self, st: &mut Store, w: Wish) {
        st.wishes.push((self.clone(), w));
    }
}

impl Store {
    /// Runs something right after what runs now, before anything is drawn.
    pub(crate) fn soon(&mut self, f: Box<dyn FnOnce(&mut Store)>) {
        self.soon.push_back(f);
    }
    pub(crate) fn run_soon(&mut self) {
        let mut n = 0u32;
        while let Some(f) = self.soon.pop_front() {
            f(self);
            n += 1;
            if n == 100_000 {
                // The rest waits for the next round, so that the window still answers.
                self.timer(Rc::new(|_| {}), 0.0, false);
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn log() -> (Rc<RefCell<Vec<String>>>, impl Fn(&str) -> Good<f64>, OnTrouble) {
        let l: Rc<RefCell<Vec<String>>> = Default::default();
        let (a, b) = (l.clone(), l.clone());
        (l, move |n: &str| {
            let (a, n) = (a.clone(), n.to_string());
            Box::new(move |_: &mut Store, v: f64| a.borrow_mut().push(format!("{n}{v}"))) as Good<f64>
        }, Rc::new(move |_, e| b.borrow_mut().push(e.message.to_string())))
    }
    fn trouble(m: &'static str) -> Trouble {
        Trouble { code: "x".into(), message: m.into(), status: 0.0, body: Str::EMPTY }
    }

    #[test]
    fn a_long_loop_needs_no_deep_stack() {
        let n = Rc::new(Cell::new(0));
        let m = n.clone();
        Turn::new(move |st, turn| {
            m.set(m.get() + 1);
            if m.get() < 1_000_000 {
                turn.go(st);
            }
        }).go(&mut Store::default());
        assert_eq!(n.get(), 1_000_000);
    }

    #[test]
    fn answers_come_after_what_runs_now_and_only_the_first_counts() {
        let (l, good, bad) = log();
        let mut st = Store::default();
        let p = Later::new();
        p.then(&mut st, good("a"), bad.clone());
        p.resolve(&mut st, 1.0);
        p.resolve(&mut st, 2.0);
        p.reject(&mut st, trouble("no"));
        p.then(&mut st, good("b"), bad);
        assert!(l.borrow().is_empty());
        st.run_soon();
        assert_eq!(*l.borrow(), ["a1", "b1"]);
    }

    #[test]
    fn all_waits_for_every_one_and_fails_with_the_first() {
        let (l, _, bad) = log();
        let mut st = Store::default();
        let (a, b) = (Later::new(), Later::new());
        let out: Rc<RefCell<Vec<f64>>> = Default::default();
        let o = out.clone();
        Later::all(&mut st, Rc::new(vec![a.clone(), b.clone()])).then(&mut st, Box::new(move |_, v: List<f64>| o.borrow_mut().extend(v.iter())), bad.clone());
        b.resolve(&mut st, 2.0);
        st.run_soon();
        assert!(out.borrow().is_empty());
        a.resolve(&mut st, 1.0);
        st.run_soon();
        assert_eq!(*out.borrow(), [1.0, 2.0]);

        let (a, b) = (Later::<f64>::new(), Later::new());
        Later::all(&mut st, Rc::new(vec![a.clone(), b.clone()])).then(&mut st, Box::new(|_, _| panic!()), bad);
        b.reject(&mut st, trouble("b failed"));
        st.run_soon();
        assert_eq!(*l.borrow(), ["b failed"], "it does not wait for the other one");
        let empty = Later::all(&mut st, Rc::new(Vec::<Later<f64>>::new()));
        st.run_soon();
        assert_eq!(empty.value().len(), 0);
    }

    #[test]
    fn race_settles_with_the_first() {
        let (l, good, bad) = log();
        let mut st = Store::default();
        let (a, b) = (Later::new(), Later::new());
        Later::race(&mut st, Rc::new(vec![a.clone(), b.clone()])).then(&mut st, good("win:"), bad.clone());
        b.resolve(&mut st, 2.0);
        a.resolve(&mut st, 1.0);
        st.run_soon();
        assert_eq!(*l.borrow(), ["win:2"]);

        l.borrow_mut().clear();
        let (a, b) = (Later::<f64>::new(), Later::new());
        Later::race(&mut st, Rc::new(vec![a.clone(), b.clone()])).then(&mut st, good("win:"), bad);
        a.reject(&mut st, trouble("first fail"));
        b.resolve(&mut st, 9.0);
        st.run_soon();
        assert_eq!(*l.borrow(), ["first fail"]);
    }
}
