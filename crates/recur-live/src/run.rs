//! Runs what `lower.rs` made of the generated code.
use crate::value::*;
use recur_runtime::dom::{Cx, Key};
use recur_runtime::style::Tag;
use recur_runtime::native::{self, Failure};
use recur_runtime::outside::PickedImage;
use recur_runtime::store::{Event, Handler, Store};
use recur_runtime::vector::Drawing;
use recur_runtime::{date, value, Dep, Gate, JobRef, Later, LogPart, MenuItem, NodeRef, On, PickedFile, Ref, Str, Task, Trouble, Turn, Wish};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Something the source said, that never changes.
#[derive(Clone, Copy)]
pub enum Fixed { Nothing, Num(f64), Bool(bool), Str(&'static str), None, NoJob, NoFile, NoFolder }
impl Fixed {
    fn value(self) -> V {
        match self {
            Fixed::Nothing => V::Nothing, Fixed::Num(n) => V::Num(n), Fixed::Bool(b) => V::Bool(b), Fixed::Str(s) => V::Str(Str::Static(s)),
            Fixed::None => V::Maybe(None), Fixed::NoJob => V::Job(JobRef::NONE), Fixed::NoFile => V::File(PickedFile::NONE), Fixed::NoFolder => V::Folder(Rc::new(recur_runtime::native::PickedFolder::NONE)),
        }
    }
}
#[derive(Clone, Copy, PartialEq)]
pub enum Two { Add, Sub, Mul, Div, Rem, Lt, Le, Gt, Ge, Eq, Ne }
pub type One = fn(V) -> Done;
pub type Pair = fn(V, V) -> Done;
pub type Many = fn(Vec<V>) -> Done;
type B = Box<Op>;

/// Attributes and the like: what is done with the element that is open.
#[derive(Clone, Copy)]
pub enum Say {
    Text(u32), OpenNamed(Tag, u32), Click, On(On), Label, Value, DefaultValue, Placeholder, Password, ReadOnly, Id, HtmlFor, Name, RadioValue, Min, Max, Step, RangeValue, DefaultRangeValue, MaxLength, Rows, AutoFocus, Checked, DefaultChecked, Disabled,
    Live, TabIndex, Mark, Style, Trace, Role, WindowButton, PlainButton, Image, OnLoad, OnFail, Svg(u32), CheckKeys, ListRows,
}
/// What the app asks of the world outside its window.
#[derive(Clone, Copy)]
pub enum Do {
    Set, Update, Dispatch, Timer, ClearTimer, Cancel, Console, Menu, Load(usize), ReadText, WriteText, SaveData, DeleteFile, ListFiles, OpenFile, OpenFiles, OpenFolder, ListFolder, ReadFolderFile, SaveFile, SaveFileAs, OpenImage, KeepImage, CheckUpdate, InstallUpdate, FetchJson(usize), FetchText, ReadClipboard, WriteClipboard, OpenUrl, StartTask,
    Resolve, Reject, Then, WaitFor, Open, All, Race, Turn, Wish, Theme, AskWindow, WindowIs,
}

pub enum Op {
    Fixed(Fixed),
    Get(u32),
    Block(Vec<Op>),
    Let(u32, B),
    LetPair(Option<u32>, Option<u32>, B),
    /// `let Some(x) = a else { ... }`
    LetElse(u32, B, B),
    If(B, B, B),
    And(B, B),
    Or(B, B),
    Two(Two, B, B),
    One(One, B),
    Pair(Pair, B, B),
    Now,
    Return(B),
    Break,
    /// Out of what has this number, or on to its next round.
    Leave(u32),
    Next(u32),
    Named(u32, B),
    Round(u32, B),
    While(B, B),
    Many(Many, Vec<Op>),
    NewTurn(B),
    Sorted(B, B),
    Never,
    Each(B, Option<u32>, u32, B),
    Count(B, u32, B),
    Match(B, u32, B, B),
    Field(B, u32, &'static str),
    SetField(u32, u32, B),
    New(&'static Shape, Vec<Op>),
    /// The same, with the place of each value.
    NewMixed(&'static Shape, Vec<usize>, Vec<Op>),
    List(Vec<Op>),
    Both(B, B),
    Fn(u32, Vec<u32>),
    Call(B, Vec<Op>),
    CallKnown(u32, Vec<Op>),
    Push(u32, B),
    Extend(u32, B),
    AddText(u32, B),
    Slice(B, B),
    Span(B, B, B),
    /// `any` and `position`
    Find(B, B, bool),
    MapOr(B, B, B),
    Map(B, B),
    Part(u8, B),
    Fields(B),
    // Only while drawing.
    Open(Tag, u32, Box<[u16]>),
    Close,
    Say(Say, Vec<Op>),
    Keyed(u32, B, B),
    Component(u32, B),
    Hook(u32, B),
    Provide(u32, B, B),
    Context(u32),
    State(u32, Option<u32>, Option<u32>, B),
    Memo(u32, u64, B, B),
    Reducer(u32, Option<u32>, Option<u32>, B, B),
    Effect(u32, u64, B, B),
    Do(Do, Vec<Op>),
}

pub struct Code {
    /// Slots for everything with a name; arguments come first.
    pub size: u32,
    /// Where values go that the function has kept from where it was made.
    pub kept: Vec<u32>,
    pub body: Op,
}
pub struct Known {
    pub code: Code,
    /// Worked out once.
    pub once: bool,
    /// Hooks that an earlier version had and this one has not.
    pub gone: Vec<u32>,
}
#[derive(Default)]
pub struct Program {
    pub known: Vec<Known>,
    pub codes: Vec<Code>,
    /// The number an element or hook goes by, for each that the compiler gave.
    pub sites: Vec<u32>,
    pub hooks: Vec<u32>,
    pub drawings: Vec<&'static Drawing>,
    pub root: u32,
}

pub enum Out { Return(V), Break, Leave(u32), Next(u32), Stop(String) }
pub type Done = Result<V, Out>;
pub fn stop<T>(m: impl Into<String>) -> Result<T, Out> {
    Err(Out::Stop(m.into()))
}
fn wrong<T>(want: &str, v: &V) -> Result<T, Out> {
    stop(format!("recur dev: expected {want}, got {}", v.kind()))
}

macro_rules! take {
    ($($n:ident $p:ident $t:ty;)*) => { $(pub fn $n(v: V) -> Result<$t, Out> { match v { V::$p(x) => Ok(x), v => wrong(stringify!($n), &v) } })* };
}
take! { num Num f64; truth Bool bool; text Str Str; list List Rc<Vec<V>>; function Fn Rc<Function>; job Job JobRef; file File PickedFile; folder Folder Rc<recur_runtime::native::PickedFolder>; later Later Later<V>; gate Gate Rc<Gate>; }
fn maybe(v: V) -> Result<Option<V>, Out> {
    match v { V::Maybe(m) => Ok(m.map(|m| Rc::try_unwrap(m).unwrap_or_else(|m| (*m).clone()))), v => wrong("option", &v) }
}

/// Where code runs: while the page is drawn, or in answer to something.
pub enum At<'a, 'b> { Cx(&'a mut Cx<'b>), St(&'a mut Store) }
impl<'b> At<'_, 'b> {
    fn store(&mut self) -> &mut Store {
        match self { At::Cx(c) => c.store, At::St(s) => s }
    }
    fn cx(&mut self) -> Result<&mut Cx<'b>, Out> {
        match self { At::Cx(c) => Ok(c), At::St(_) => stop("recur dev: drawing outside of drawing") }
    }
    fn again(&mut self) -> At<'_, 'b> {
        match self { At::Cx(c) => At::Cx(c), At::St(s) => At::St(s) }
    }
}

struct AsKey<'a>(&'a V);
impl Key for AsKey<'_> {
    fn key(&self) -> u64 {
        match self.0 { V::Num(n) => n.key(), V::Str(s) => s.key(), _ => 0 }
    }
}

/// How much of the stack a runaway function may use up. The program sets this to fit its own stack.
pub static STACK: AtomicUsize = AtomicUsize::new(1_200_000);
/// Milliseconds after which a loop counts as one that never ends, which half-typed code often is.
/// shortcut: loops with an `await` in them are not watched, do the same in `NewTurn` if they freeze windows.
pub static LOOP: AtomicU64 = AtomicU64::new(10_000);
thread_local! {
    static BASE: Cell<usize> = const { Cell::new(0) };
    /// What went wrong since the last look.
    pub static TROUBLE: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}
fn here() -> usize {
    let x = 0u8;
    std::hint::black_box(&x) as *const u8 as usize
}
pub fn trouble(m: String) {
    TROUBLE.with_borrow_mut(|t| if !t.contains(&m) {
        eprintln!("error while running: {m}");
        t.push(m);
    });
}

/// A program that runs, and what its constants came to.
pub struct Live {
    pub program: Arc<Program>,
    pub constants: RefCell<Vec<Option<V>>>,
}

impl Live {
    pub fn draw(self: &Rc<Live>, cx: &mut Cx) {
        BASE.set(here());
        self.component(self.program.root, Vec::new(), cx);
    }
    fn component(self: &Rc<Live>, i: u32, args: Vec<V>, cx: &mut Cx) {
        let open = cx.open_elements();
        if let Err(Out::Stop(m)) = self.known(i, args, &mut At::Cx(cx)) {
            cx.close_down_to(open);
            trouble(m);
        }
    }

    fn enter(self: &Rc<Live>, c: &Code, mut slots: Vec<V>, at: &mut At) -> Done {
        if BASE.get().abs_diff(here()) > STACK.load(Ordering::Relaxed) {
            return stop("A function calls itself too deeply");
        }
        slots.resize(c.size as usize, V::Nothing);
        match self.run(&c.body, &mut slots, at) {
            Err(Out::Return(v)) => Ok(v),
            Err(Out::Break) => Ok(V::Nothing),
            r => r,
        }
    }
    fn known(self: &Rc<Live>, i: u32, args: Vec<V>, at: &mut At) -> Done {
        let k = &self.program.known[i as usize];
        if k.once {
            if let Some(v) = &self.constants.borrow()[i as usize] {
                return Ok(v.clone());
            }
            let v = self.enter(&k.code, args, at)?;
            self.constants.borrow_mut()[i as usize] = Some(v.clone());
            return Ok(v);
        }
        for g in &k.gone {
            at.cx()?.drop_hook(*g);
        }
        self.enter(&k.code, args, at)
    }

    fn all(self: &Rc<Live>, ops: &[Op], f: &mut Vec<V>, at: &mut At) -> Result<Vec<V>, Out> {
        ops.iter().map(|o| self.run(o, f, at)).collect()
    }

    fn run(self: &Rc<Live>, op: &Op, f: &mut Vec<V>, at: &mut At) -> Done {
        Ok(match op {
            Op::Fixed(v) => v.value(),
            Op::Get(i) => f[*i as usize].clone(),
            Op::Block(ops) => {
                let mut v = V::Nothing;
                for o in ops {
                    v = self.run(o, f, at)?;
                }
                v
            }
            Op::Let(i, o) => {
                f[*i as usize] = self.run(o, f, at)?;
                V::Nothing
            }
            Op::Two(t, a, b) => {
                let (a, b) = (self.run(a, f, at)?, self.run(b, f, at)?);
                match (t, a, b) {
                    (Two::Add, V::Num(a), V::Num(b)) => V::Num(a + b),
                    (Two::Sub, V::Num(a), V::Num(b)) => V::Num(a - b),
                    (Two::Mul, V::Num(a), V::Num(b)) => V::Num(a * b),
                    (Two::Div, V::Num(a), V::Num(b)) => V::Num(a / b),
                    (Two::Rem, V::Num(a), V::Num(b)) => V::Num(a % b),
                    (Two::Lt, V::Num(a), V::Num(b)) => V::Bool(a < b),
                    (Two::Le, V::Num(a), V::Num(b)) => V::Bool(a <= b),
                    (Two::Gt, V::Num(a), V::Num(b)) => V::Bool(a > b),
                    (Two::Ge, V::Num(a), V::Num(b)) => V::Bool(a >= b),
                    (Two::Eq, a, b) => V::Bool(a == b),
                    (Two::Ne, a, b) => V::Bool(a != b),
                    (_, a, _) => return wrong("numbers", &a),
                }
            }
            Op::If(c, a, b) => return if truth(self.run(c, f, at)?)? { self.run(a, f, at) } else { self.run(b, f, at) },
            Op::And(a, b) => return if truth(self.run(a, f, at)?)? { self.run(b, f, at) } else { Ok(V::Bool(false)) },
            Op::Or(a, b) => return if truth(self.run(a, f, at)?)? { Ok(V::Bool(true)) } else { self.run(b, f, at) },
            Op::One(g, a) => return g(self.run(a, f, at)?),
            Op::Pair(g, a, b) => {
                let a = self.run(a, f, at)?;
                return g(a, self.run(b, f, at)?);
            }
            Op::Field(o, n, name) => return self.field(self.run(o, f, at)?, *n, name),
            Op::Fn(code, from) => V::Fn(Rc::new(Function { live: self.clone(), code: *code, kept: from.iter().map(|i| f[*i as usize].clone()).collect() })),
            Op::Return(o) => return Err(Out::Return(self.run(o, f, at)?)),
            Op::Break => return Err(Out::Break),
            Op::Leave(n) => return Err(Out::Leave(*n)),
            Op::Next(n) => return Err(Out::Next(*n)),
            Op::Named(n, o) => match self.run(o, f, at) { Err(Out::Leave(m)) if m == *n => V::Nothing, r => return r },
            Op::Round(n, o) => match self.run(o, f, at) { Err(Out::Next(m)) if m == *n => V::Nothing, r => return r },
            Op::While(test, body) => {
                let (since, most) = (Instant::now(), Duration::from_millis(LOOP.load(Ordering::Relaxed)));
                while truth(self.run(test, f, at)?)? {
                    self.run(body, f, at)?;
                    if since.elapsed() > most {
                        return stop("This loop does not seem to end, so it was stopped. If it is meant to take this long, try recur run, which is much faster");
                    }
                }
                V::Nothing
            }
            Op::Push(i, o) => {
                let v = self.run(o, f, at)?;
                match &mut f[*i as usize] { V::List(l) => Rc::make_mut(l).push(v), v => return wrong("list", v) }
                V::Nothing
            }
            Op::AddText(i, o) => {
                let v = text(self.run(o, f, at)?)?;
                match &mut f[*i as usize] { V::Text(t) => t.push_str(&v), v => return wrong("unfinished text", v) }
                V::Nothing
            }
            Op::Open(tag, site, classes) => {
                let s = self.program.sites[*site as usize];
                at.cx()?.open(*tag, s, classes);
                V::Nothing
            }
            Op::Close => {
                at.cx()?.close();
                V::Nothing
            }
            Op::CallKnown(i, a) => {
                let a = self.all(a, f, at)?;
                return self.known(*i, a, at);
            }
            Op::Call(g, a) => {
                let g = function(self.run(g, f, at)?)?;
                let a = self.all(a, f, at)?;
                return g.call(a, at);
            }
            Op::Each(l, i, x, body) => {
                let l = list(self.run(l, f, at)?)?;
                for (n, v) in l.iter().enumerate() {
                    if let Some(i) = i {
                        f[*i as usize] = V::Num(n as f64);
                    }
                    f[*x as usize] = v.clone();
                    match self.run(body, f, at) {
                        Err(Out::Break) => break,
                        r => r?,
                    };
                }
                V::Nothing
            }
            Op::Keyed(site, key, body) => {
                let k = self.run(key, f, at)?;
                let s = self.program.sites[*site as usize];
                let mut r = Ok(V::Nothing);
                at.cx()?.keyed(s, AsKey(&k), |cx| r = self.run(body, f, &mut At::Cx(cx)));
                match r { Err(Out::Return(_)) => V::Nothing, r => return r }
            }
            Op::Component(site, body) => {
                let s = self.program.sites[*site as usize];
                at.cx()?.component(s, |cx| {
                    let open = cx.open_elements();
                    if let Err(Out::Stop(m)) = self.run(body, f, &mut At::Cx(cx)) {
                        cx.close_down_to(open);
                        trouble(m);
                    }
                });
                V::Nothing
            }
            Op::State(hook, value, setter, first) => {
                let slot = self.program.hooks[*hook as usize];
                let mut bad = None;
                let (v, s) = at.cx()?.live_state::<V>(slot, |st| self.run(first, f, &mut At::St(st)).unwrap_or_else(|e| {
                    bad = Some(e);
                    V::Nothing
                }));
                if let Some(b) = bad {
                    return Err(b);
                }
                if let Some(i) = value {
                    f[*i as usize] = v;
                }
                if let Some(i) = setter {
                    f[*i as usize] = V::Setter(s);
                }
                V::Nothing
            }
            Op::Say(s, a) => {
                let a = self.all(a, f, at)?;
                return self.say(*s, a, at.cx()?);
            }
            Op::Do(d, a) => {
                let a = self.all(a, f, at)?;
                return self.act(*d, a, at.store());
            }
            op => return self.rare(op, f, at),
        })
    }

    /// Kept apart, so that code that calls itself needs less room for each call.
    #[inline(never)]
    fn rare(self: &Rc<Live>, op: &Op, f: &mut Vec<V>, at: &mut At) -> Done {
        Ok(match op {
            Op::Hook(site, body) => {
                let s = self.program.sites[*site as usize];
                let mut out = Ok(V::Nothing);
                at.cx()?.hook(s, |cx| {
                    out = self.run(body, f, &mut At::Cx(cx));
                });
                return out;
            }
            Op::Provide(id, val, body) => {
                let v = self.run(val, f, at)?;
                let mut err = None;
                at.cx()?.provide(*id, v, |cx| {
                    if let Err(e) = self.run(body, f, &mut At::Cx(cx)) {
                        err = Some(e);
                    }
                });
                if let Some(e) = err {
                    return Err(e);
                }
                V::Nothing
            }
            Op::Context(id) => match at.cx()?.context::<V>(*id) {
                Some(v) => V::some(v),
                None => V::Maybe(None),
            },
            Op::LetPair(a, b, o) => {
                let V::Pair(p) = self.run(o, f, at)? else { return stop("recur dev: expected a pair") };
                if let Some(a) = a { f[*a as usize] = p.0.clone(); }
                if let Some(b) = b { f[*b as usize] = p.1.clone(); }
                V::Nothing
            }
            Op::LetElse(i, o, other) => {
                match maybe(self.run(o, f, at)?)? { Some(v) => f[*i as usize] = v, None => return self.run(other, f, at) }
                V::Nothing
            }
            Op::Many(g, a) => return g(self.all(a, f, at)?),
            Op::NewTurn(g) => {
                let g = function(self.run(g, f, at)?)?;
                V::Turn(Turn::new(move |st, turn| { g.top(vec![V::Turn(turn)], &mut At::St(st)); }))
            }
            Op::Sorted(l, g) => {
                let (l, g) = (list(self.run(l, f, at)?)?, function(self.run(g, f, at)?)?);
                V::list(value::try_sorted(&l, |x, y| num(g.call(vec![x, y], at)?))?)
            }
            Op::Now => V::Num(value::date_now()),
            Op::Never => return stop("recur dev: reached what cannot be reached"),
            Op::Count(n, i, body) => {
                let n = num(self.run(n, f, at)?)? as usize;
                for k in 0..n {
                    f[*i as usize] = V::Num(k as f64);
                    self.run(body, f, at)?;
                }
                V::Nothing
            }
            Op::Match(v, i, some, none) => match maybe(self.run(v, f, at)?)? {
                Some(v) => {
                    f[*i as usize] = v;
                    return self.run(some, f, at);
                }
                None => return self.run(none, f, at),
            },
            Op::SetField(i, n, o) => {
                let v = self.run(o, f, at)?;
                let V::Object(o) = &mut f[*i as usize] else { return stop("recur dev: expected an object") };
                let Some(k) = o.shape.fields.iter().position(|x| x == n) else { return stop("recur dev: no such field") };
                Rc::make_mut(o).values[k] = v;
                V::Nothing
            }
            Op::New(shape, v) => V::Object(Rc::new(Object { shape, values: self.all(v, f, at)? })),
            Op::NewMixed(shape, places, v) => {
                let mut values = vec![V::Nothing; v.len()];
                for (p, v) in places.iter().zip(self.all(v, f, at)?) {
                    values[*p] = v;
                }
                V::Object(Rc::new(Object { shape, values }))
            }
            Op::List(v) => V::list(self.all(v, f, at)?),
            Op::Both(a, b) => V::Pair(Rc::new((self.run(a, f, at)?, self.run(b, f, at)?))),
            Op::Extend(i, o) => {
                let v = list(self.run(o, f, at)?)?;
                match &mut f[*i as usize] { V::List(l) => Rc::make_mut(l).extend(v.iter().cloned()), v => return wrong("list", v) }
                V::Nothing
            }
            Op::Slice(a, r) => {
                let a = list(self.run(a, f, at)?)?;
                match self.run(r, f, at)? { V::Span(x, y) => V::list(a[x..y].to_vec()), v => return wrong("span", &v) }
            }
            Op::Span(n, a, b) => {
                let n = num(self.run(n, f, at)?)? as usize;
                let a = maybe(self.run(a, f, at)?)?.map(num).transpose()?;
                let b = maybe(self.run(b, f, at)?)?.map(num).transpose()?;
                let r = value::slice_range(n, a, b);
                V::Span(r.start, r.end)
            }
            Op::Find(l, g, place) => {
                let (l, g) = (list(self.run(l, f, at)?)?, function(self.run(g, f, at)?)?);
                let mut found = None;
                for (i, x) in l.iter().enumerate() {
                    if truth(g.call(vec![x.clone()], at)?)? {
                        found = Some(V::Num(i as f64));
                        break;
                    }
                }
                if *place { found.map_or(V::Maybe(None), V::some) } else { V::Bool(found.is_some()) }
            }
            Op::MapOr(v, other, g) => match maybe(self.run(v, f, at)?)? {
                Some(v) => return function(self.run(g, f, at)?)?.call(vec![v], at),
                None => return self.run(other, f, at),
            },
            Op::Map(v, g) => match self.run(v, f, at)? {
                V::List(l) => {
                    let g = function(self.run(g, f, at)?)?;
                    V::list(l.iter().map(|x| g.call(vec![x.clone()], at)).collect::<Result<_, _>>()?)
                }
                v => match maybe(v)? {
                    Some(v) => V::some(function(self.run(g, f, at)?)?.call(vec![v], at)?),
                    None => V::Maybe(None),
                },
            },
            Op::Part(k, o) => V::Part(*k, Rc::new(self.run(o, f, at)?)),
            Op::Fields(o) => V::Fields(list(self.run(o, f, at)?)?),
            Op::Memo(hook, version, deps, compute) => {
                let mut d: Vec<Dep> = list(self.run(deps, f, at)?)?.iter().cloned().map(V::dep).collect();
                d.push(Dep::Bits(*version, 9));
                let slot = self.program.hooks[*hook as usize];
                let mut bad = None;
                let v = at.cx()?.live_memo::<V>(slot, d, |st| self.run(compute, f, &mut At::St(st)).unwrap_or_else(|e| {
                    bad = Some(e);
                    V::Nothing
                }));
                if let Some(b) = bad {
                    return Err(b);
                }
                v
            }
            Op::Reducer(hook, state, disp, first, red) => {
                let slot = self.program.hooks[*hook as usize];
                let g = function(self.run(red, f, at)?)?;
                let mut bad = None;
                let (v, d) = at.cx()?.live_reducer::<V, V>(
                    slot,
                    |st| self.run(first, f, &mut At::St(st)).unwrap_or_else(|e| {
                        bad = Some(e);
                        V::Nothing
                    }),
                    Rc::new(move |st, s, a| {
                        let old = s.clone();
                        match g.call(vec![s, a], &mut At::St(st)) {
                            Ok(v) => v,
                            Err(Out::Return(v)) => v,
                            Err(Out::Stop(m)) => {
                                trouble(m);
                                old
                            }
                            Err(_) => old,
                        }
                    }),
                );
                if let Some(b) = bad {
                    return Err(b);
                }
                if let Some(i) = state {
                    f[*i as usize] = v;
                }
                if let Some(i) = disp {
                    f[*i as usize] = V::Dispatch(d);
                }
                V::Nothing
            }
            Op::Effect(hook, version, deps, g) => {
                let deps = match maybe(self.run(deps, f, at)?)? {
                    Some(l) => {
                        let mut d: Vec<Dep> = list(l)?.iter().cloned().map(V::dep).collect();
                        // Other code: it has to run again.
                        d.push(Dep::Bits(*version, 9));
                        Some(d)
                    }
                    None => None,
                };
                let g = function(self.run(g, f, at)?)?;
                let slot = self.program.hooks[*hook as usize];
                at.cx()?.live_effect(slot, deps, Rc::new(move |st| match g.top(Vec::new(), &mut At::St(st)) {
                    V::Maybe(Some(v)) => match &*v { V::Fn(f) => Some(task(f.clone())), _ => None },
                    _ => None,
                }));
                V::Nothing
            }
            _ => return stop("recur dev: unknown step"),
        })
    }

    fn field(&self, o: V, n: u32, name: &str) -> Done {
        Ok(match &o {
            V::Object(_) if name == "0" => o.clone(),
            V::Object(o) => return o.get(n).cloned().ok_or(Out::Stop(format!("recur dev: no field {name}"))),
            V::Event(e) => match name {
                "value" => V::Str(e.value.clone()),
                "key" => V::Str(e.key.clone()),
                "checked" => V::Bool(e.checked),
                "shift" => V::Bool(e.shift),
                "ctrl" => V::Bool(e.ctrl),
                "alt" => V::Bool(e.alt),
                "meta" => V::Bool(e.meta),
                "repeat" => V::Bool(e.repeat),
                "client_x" => V::Num(e.client_x),
                "client_y" => V::Num(e.client_y),
                "button" => V::Num(e.button),
                "scroll_top" => V::Num(e.scroll_top),
                "scroll_left" => V::Num(e.scroll_left),
                "scroll_height" => V::Num(e.scroll_height),
                "scroll_width" => V::Num(e.scroll_width),
                "client_height" => V::Num(e.client_height),
                "client_width" => V::Num(e.client_width),
                _ => return stop(format!("recur dev: no field {name} in an event")),
            },
            V::File(f) if name == "name" => V::Str(f.name.clone()),
            V::Folder(f) if name == "name" => V::Str(f.name.clone()),
            V::Job(j) if name == "0" => V::Num(j.0 as f64),
            v => return stop(format!("recur dev: no field {name} in {}", v.kind())),
        })
    }

    #[inline(never)]
    fn say(self: &Rc<Live>, s: Say, a: Vec<V>, cx: &mut Cx) -> Done {
        let mut a = a.into_iter();
        let mut next = || a.next().unwrap_or(V::Nothing);
        let size = |v: V| -> Result<Option<f64>, Out> { maybe(v)?.map(num).transpose() };
        match s {
            Say::Text(site) => cx.text(self.program.sites[site as usize], text(next())?),
            Say::OpenNamed(tag, site) => cx.open_dynamic(tag, self.program.sites[site as usize], &text(next())?),
            Say::Click => cx.on_click(handler(function(next())?)),
            Say::On(k) => cx.on(k, handler(function(next())?)),
            Say::Label => cx.label(text(next())?),
            Say::Value => cx.value(text(next())?),
            Say::DefaultValue => cx.default_value(text(next())?),
            Say::Placeholder => cx.placeholder(text(next())?),
            Say::Password => cx.password(),
            Say::ReadOnly => cx.read_only(truth(next())?),
            Say::Id => cx.id(text(next())?),
            Say::HtmlFor => cx.html_for(text(next())?),
            Say::Name => cx.name(text(next())?),
            Say::RadioValue => cx.radio_value(text(next())?),
            Say::Min => cx.min(num(next())?),
            Say::Max => cx.max(num(next())?),
            Say::Step => cx.step(num(next())?),
            Say::RangeValue => cx.range_value(num(next())?),
            Say::DefaultRangeValue => cx.default_range_value(num(next())?),
            Say::MaxLength => cx.max_length(num(next())?),
            Say::Rows => cx.rows(num(next())?),
            Say::AutoFocus => cx.auto_focus(),
            Say::Checked => cx.checked(truth(next())?),
            Say::DefaultChecked => cx.default_checked(truth(next())?),
            Say::Disabled => cx.disabled(truth(next())?),
            Say::Live => cx.live(num(next())? as u8),
            Say::TabIndex => cx.tab_index(num(next())?),
            Say::Mark => match next() { V::Node(r) => cx.mark(r), v => return wrong("a ref", &v) },
            Say::Style => cx.style(text(next())?),
            Say::Trace => cx.trace(num(next())?, text(next())?),
            Say::Role => cx.say(num(next())?, num(next())?),
            Say::WindowButton => cx.window_button(num(next())?),
            Say::PlainButton => cx.plain_button(),
            Say::Image => {
                let (s, w, h) = (text(next())?, size(next())?, size(next())?);
                cx.image(s, w, h)
            }
            Say::OnLoad => {
                let f = function(next())?;
                cx.on_load(Rc::new(move |st| { f.top(Vec::new(), &mut At::St(st)); }))
            }
            Say::OnFail => {
                let f = function(next())?;
                cx.on_fail(Rc::new(move |st, e| { f.top(vec![failure(e)], &mut At::St(st)); }))
            }
            Say::Svg(d) => {
                let (w, h) = (size(next())?, size(next())?);
                cx.svg(self.program.drawings[d as usize], w, h)
            }
            Say::CheckKeys => cx.check_keys(&mut list(next())?.iter().map(|k| AsKey(k).key()).collect()),
            Say::ListRows => {
                let (n, data) = (num(next())? as usize, num(next())? as usize);
                let (key, row) = (function(next())?, function(next())?);
                cx.list_rows(
                    n, data, Rc::new(move |st, i| AsKey(&key.top(vec![V::Num(i as f64)], &mut At::St(st))).key()),
                    Rc::new(move |cx, i| {
                        let open = cx.open_elements();
                        if let Err(Out::Stop(m)) = row.call(vec![V::Num(i as f64)], &mut At::Cx(cx)) {
                            cx.close_down_to(open);
                            trouble(m);
                        }
                    }),
                );
            }
        }
        Ok(V::Nothing)
    }

    #[inline(never)]
    fn act(self: &Rc<Live>, d: Do, a: Vec<V>, st: &mut Store) -> Done {
        let mut a = a.into_iter();
        let mut next = || a.next().unwrap_or(V::Nothing);
        type Call = Option<Rc<Function>>;
        let call = |v: V| -> Result<Call, Out> { maybe(v)?.map(function).transpose() };
        let fail = |f: Call| -> Option<native::Fail> { f.map(|f| Box::new(move |st: &mut Store, e: Failure| { f.top(vec![failure(e)], &mut At::St(st)); }) as native::Fail) };
        let ended = |f: Call| -> Option<native::Done<()>> { f.map(|f| Box::new(move |st: &mut Store, _: ()| { f.top(vec![V::Nothing], &mut At::St(st)); }) as native::Done<()>) };
        Ok(V::Job(match d {
            Do::Set => {
                let (V::Setter(s), v) = (next(), next()) else { return stop("recur dev: expected a setter") };
                st.set(s, v);
                return Ok(V::Nothing);
            }
            Do::Update => {
                let (V::Setter(s), g) = (next(), function(next())?) else { return stop("recur dev: expected a setter") };
                let mut bad = None;
                st.update(s, |st, v| {
                    let old = v.clone();
                    g.call(vec![v], &mut At::St(st)).unwrap_or_else(|e| {
                        bad = Some(e);
                        old
                    })
                });
                return bad.map_or(Ok(V::Nothing), Err);
            }
            Do::Dispatch => {
                let (V::Dispatch(d), a) = (next(), next()) else { return stop("recur dev: expected a dispatch") };
                st.dispatch(d, a);
                return Ok(V::Nothing);
            }
            Do::Timer => {
                let (g, ms, again) = (function(next())?, num(next())?, truth(next())?);
                return Ok(V::Num(st.timer(task(g), ms, again)));
            }
            Do::AskWindow => {
                st.ask_window(num(next())?);
                return Ok(V::Nothing);
            }
            Do::WindowIs => return Ok(V::Bool(st.window_is(num(next())?))),
            Do::Theme => {
                st.set_theme(text(next())?);
                return Ok(V::Nothing);
            }
            Do::Resolve => {
                let (l, v) = (later(next())?, next());
                l.resolve(st, v);
                return Ok(V::Nothing);
            }
            Do::Reject => {
                let (l, e) = (later(next())?, trouble_of(next())?);
                l.reject(st, e);
                return Ok(V::Nothing);
            }
            Do::Then => {
                let (l, good, bad) = (later(next())?, function(next())?, function(next())?);
                l.then(st, Box::new(move |st, v| { good.top(vec![v], &mut At::St(st)); }), Rc::new(move |st, e| {
                    bad.top(vec![made(&["code", "message", "status", "body"], vec![V::Str(e.code), V::Str(e.message), V::Num(e.status), V::Str(e.body)])], &mut At::St(st));
                }));
                return Ok(V::Nothing);
            }
            Do::Turn => {
                let V::Turn(t) = next() else { return stop("recur dev: expected a loop") };
                t.go(st);
                return Ok(V::Nothing);
            }
            Do::WaitFor => {
                let (g, l) = (gate(next())?, later(next())?);
                g.wait_for(st, &l);
                return Ok(V::Nothing);
            }
            Do::Open => {
                let (g, out) = (gate(next())?, Later::new());
                let (a, b) = (out.clone(), out.clone());
                g.open(st).then(st, Box::new(move |st, _| a.resolve(st, V::Nothing)), Rc::new(move |st, e| b.reject(st, e)));
                return Ok(V::Later(out));
            }
            Do::All => {
                let (l, out) = (list(next())?, Later::new());
                let l = Rc::new(l.iter().cloned().map(later).collect::<Result<Vec<_>, _>>()?);
                let (a, b) = (out.clone(), out.clone());
                Later::all(st, l).then(st, Box::new(move |st, v| a.resolve(st, V::List(v))), Rc::new(move |st, e| b.reject(st, e)));
                return Ok(V::Later(out));
            }
            Do::Race => {
                let l = list(next())?;
                let l = Rc::new(l.iter().cloned().map(later).collect::<Result<Vec<_>, _>>()?);
                return Ok(V::Later(Later::race(st, l)));
            }
            Do::Wish => {
                let (V::Node(r), k) = (next(), num(next())?) else { return stop("recur dev: expected a ref") };
                r.wish(st, [Wish::Focus, Wish::Blur, Wish::Select, Wish::Show][k as usize]);
                return Ok(V::Nothing);
            }
            Do::ClearTimer => {
                st.clear_timer(num(next())?);
                return Ok(V::Nothing);
            }
            Do::Cancel => {
                st.cancel(job(next())?);
                return Ok(V::Nothing);
            }
            Do::Console => {
                let level = match &*text(next())? { "error" => "error", "warn" => "warn", _ => "info" };
                let mut parts = Vec::new();
                for p in list(next())?.iter() {
                    parts.push(match p {
                        V::Part(k, v) => match (k, (**v).clone()) {
                            (0, V::Str(Str::Static(s))) => LogPart::Source(s),
                            (_, V::Str(s)) => LogPart::Text(s),
                            (_, V::Num(n)) => LogPart::Num(n),
                            (_, V::Bool(b)) => LogPart::Bool(b),
                            (_, v) => return wrong("a part of a message", &v),
                        },
                        v => return wrong("a part of a message", v),
                    });
                }
                st.console(level, &parts);
                return Ok(V::Nothing);
            }
            Do::Menu => {
                let mut items = Vec::new();
                for i in list(next())?.iter() {
                    let V::Object(o) = i else { return wrong("an entry", i) };
                    let [label, off, run] = &o.values[..] else { return wrong("an entry", i) };
                    items.push(MenuItem { label: text(label.clone())?, disabled: truth(off.clone())?, run: call(run.clone())?.map(task) });
                }
                st.show_menu(items);
                return Ok(V::Nothing);
            }
            Do::Load(t) => {
                let (n, done, bad) = (text(next())?, call(next())?, call(next())?);
                let done = done.map(|f| Box::new(move |st: &mut Store, v: Box<dyn std::any::Any + Send>, i: native::FileInfo| {
                    let v = v.downcast::<Raw>().map_or(V::Nothing, |v| v.value());
                    f.top(vec![v, info(i)], &mut At::St(st));
                }) as Box<dyn FnOnce(&mut Store, Box<dyn std::any::Any + Send>, native::FileInfo)>);
                st.load_raw(n, recur_native::Parse(parse, t), done, fail(bad))
            }
            Do::ReadText => {
                let (n, done, bad) = (text(next())?, call(next())?, call(next())?);
                let done = done.map(|f| Box::new(move |st: &mut Store, t: Str, i: native::FileInfo| { f.top(vec![V::Str(t), info(i)], &mut At::St(st)); }) as Box<dyn FnOnce(&mut Store, Str, native::FileInfo)>);
                st.read_text(n, done, fail(bad))
            }
            Do::WriteText => {
                let (n, t, done, bad) = (text(next())?, text(next())?, call(next())?, call(next())?);
                st.write_text(n, t, ended(done), fail(bad))
            }
            Do::SaveData => {
                let (n, v, done, bad) = (text(next())?, next(), call(next())?, call(next())?);
                st.save_data(n, v, ended(done), fail(bad))
            }
            Do::DeleteFile => {
                let (n, done, bad) = (text(next())?, call(next())?, call(next())?);
                st.delete_file(n, ended(done), fail(bad))
            }
            Do::ListFiles => {
                let (done, bad) = (call(next())?, call(next())?);
                let done = done.map(|f| Box::new(move |st: &mut Store, l: recur_runtime::List<Str>| { f.top(vec![V::list(l.iter().cloned().map(V::Str).collect())], &mut At::St(st)); }) as native::Done<recur_runtime::List<Str>>);
                st.list_files(done, fail(bad))
            }
            Do::OpenFile => {
                let (t, done, bad) = (types(next())?, call(next())?, call(next())?);
                let done = done.map(|f| Box::new(move |st: &mut Store, p: PickedFile, t: Str| { f.top(vec![V::File(p), V::Str(t)], &mut At::St(st)); }) as Box<dyn FnOnce(&mut Store, PickedFile, Str)>);
                st.open_file(&t, done, fail(bad))
            }
            Do::OpenFiles => {
                let (t, done, bad) = (types(next())?, call(next())?, call(next())?);
                let done = done.map(|f| Box::new(move |st: &mut Store, v: Vec<native::Opened>| {
                    let list = v.into_iter().map(|o| made(&["file", "text"], vec![V::File(o.file), V::Str(o.text)])).collect();
                    f.top(vec![V::list(list)], &mut At::St(st));
                }) as native::Done<Vec<native::Opened>>);
                st.open_files(&t, done, fail(bad))
            }
            Do::OpenFolder => {
                let (done, bad) = (call(next())?, call(next())?);
                let done = done.map(|f| Box::new(move |st: &mut Store, p: recur_runtime::native::PickedFolder| { f.top(vec![V::Folder(Rc::new(p))], &mut At::St(st)); }) as native::Done<recur_runtime::native::PickedFolder>);
                st.open_folder(done, fail(bad))
            }
            Do::ListFolder => {
                let (d, done, bad) = (folder(next())?, call(next())?, call(next())?);
                let done = done.map(|f| Box::new(move |st: &mut Store, l: recur_runtime::List<Str>| { f.top(vec![V::list(l.iter().cloned().map(V::Str).collect())], &mut At::St(st)); }) as native::Done<recur_runtime::List<Str>>);
                st.list_folder((*d).clone(), done, fail(bad))
            }
            Do::ReadFolderFile => {
                let (d, n, done, bad) = (folder(next())?, text(next())?, call(next())?, call(next())?);
                let done = done.map(|f| Box::new(move |st: &mut Store, p: PickedFile, t: Str| { f.top(vec![V::File(p), V::Str(t)], &mut At::St(st)); }) as Box<dyn FnOnce(&mut Store, PickedFile, Str)>);
                st.read_folder_file((*d).clone(), n, done, fail(bad))
            }
            Do::SaveFile => {
                let (p, t, over, done, bad) = (file(next())?, text(next())?, truth(next())?, call(next())?, call(next())?);
                st.save_file(p, t, over, ended(done), fail(bad))
            }
            Do::SaveFileAs => {
                let (n, t, ty, done, bad) = (text(next())?, text(next())?, types(next())?, call(next())?, call(next())?);
                let done = done.map(|f| Box::new(move |st: &mut Store, p: PickedFile| { f.top(vec![V::File(p)], &mut At::St(st)); }) as native::Done<PickedFile>);
                st.save_file_as(n, t, &ty, done, fail(bad))
            }
            Do::OpenImage => {
                let (done, bad) = (call(next())?, call(next())?);
                let done = done.map(|f| Box::new(move |st: &mut Store, p: PickedImage| {
                    f.top(vec![made(&["src", "name", "width", "height"], vec![V::Str(p.src), V::Str(p.name), V::Num(p.width), V::Num(p.height)])], &mut At::St(st));
                }) as native::Done<PickedImage>);
                st.open_image(done, fail(bad))
            }
            Do::KeepImage => {
                let (s, n, done, bad) = (text(next())?, text(next())?, call(next())?, call(next())?);
                let done = done.map(|f| Box::new(move |st: &mut Store, t: Str| { f.top(vec![V::Str(t)], &mut At::St(st)); }) as native::Done<Str>);
                st.keep_image(s, n, done, fail(bad))
            }
            Do::CheckUpdate => {
                let (done, bad) = (call(next())?, call(next())?);
                let done = done.map(|f| Box::new(move |st: &mut Store, u: native::Offered| {
                    f.top(vec![made(&["available", "version", "notes", "size"], vec![V::Bool(u.available), V::Str(u.version), V::Str(u.notes), V::Num(u.size)])], &mut At::St(st));
                }) as native::Done<native::Offered>);
                st.check_update(done, fail(bad))
            }
            Do::InstallUpdate => {
                let (part, bad) = (call(next())?, call(next())?);
                let part = part.map(|f| Rc::new(move |st: &mut Store, n: f64| { f.top(vec![V::Num(n)], &mut At::St(st)); }) as Rc<dyn Fn(&mut Store, f64)>);
                st.install_update(part, fail(bad))
            }
            Do::FetchJson(t) => {
                let (n, s, done, bad) = (text(next())?, settings(next())?, call(next())?, call(next())?);
                let done = done.map(|f| Box::new(move |st: &mut Store, v: Box<dyn std::any::Any + Send>, r: native::Reply| {
                    let v = v.downcast::<Raw>().map_or(V::Nothing, |v| v.value());
                    f.top(vec![v, reply(r)], &mut At::St(st));
                }) as Box<dyn FnOnce(&mut Store, Box<dyn std::any::Any + Send>, native::Reply)>);
                st.fetch_raw(n, s, recur_native::Parse(parse, t), done, fail(bad))
            }
            Do::FetchText => {
                let (n, s, done, bad) = (text(next())?, settings(next())?, call(next())?, call(next())?);
                let done = done.map(|f| Box::new(move |st: &mut Store, t: Str, r: native::Reply| { f.top(vec![V::Str(t), reply(r)], &mut At::St(st)); }) as Box<dyn FnOnce(&mut Store, Str, native::Reply)>);
                st.fetch_text(n, s, done, fail(bad))
            }
            Do::ReadClipboard => {
                let (done, bad) = (call(next())?, call(next())?);
                let done = done.map(|f| Box::new(move |st: &mut Store, t: Str| { f.top(vec![V::Str(t)], &mut At::St(st)); }) as native::Done<Str>);
                st.read_clipboard(done, fail(bad))
            }
            Do::WriteClipboard => {
                let (t, done, bad) = (text(next())?, call(next())?, call(next())?);
                st.write_clipboard(t, ended(done), fail(bad))
            }
            Do::OpenUrl => {
                let (u, done, bad) = (text(next())?, call(next())?, call(next())?);
                st.open_url(u, ended(done), fail(bad))
            }
            Do::StartTask => {
                if let Some(f) = fail(call(next())?) {
                    st.later(Box::new(move |st| f(st, Failure::new("not_in_dev", "recur dev cannot call the app's Rust commands yet. Try this command with recur run"))));
                } else {
                    trouble("recur dev cannot call the app's Rust commands yet. Try this command with recur run".into());
                }
                JobRef::NONE
            }
        }))
    }
}

impl Function {
    pub fn call(&self, args: Vec<V>, at: &mut At) -> Done {
        let program = self.live.program.clone();
        let c = &program.codes[self.code as usize];
        let mut slots = args;
        slots.resize(c.size as usize, V::Nothing);
        for (i, v) in c.kept.iter().zip(&self.kept) {
            slots[*i as usize] = v.clone();
        }
        self.live.enter(c, slots, &mut at.again())
    }
    /// Called by the runtime, with nobody above that could take a mistake.
    pub fn top(&self, args: Vec<V>, at: &mut At) -> V {
        if BASE.get() == 0 {
            BASE.set(here());
        }
        self.call(args, at).unwrap_or_else(|e| {
            if let Out::Stop(m) = e {
                trouble(m);
            }
            V::Nothing
        })
    }
}

fn task(f: Rc<Function>) -> Task {
    Rc::new(move |st| { f.top(Vec::new(), &mut At::St(st)); })
}
fn handler(f: Rc<Function>) -> Handler {
    Rc::new(move |st: &mut Store, e: &Event| {
        let twin = Rc::new(e.twin());
        f.top(vec![V::Event(twin.clone())], &mut At::St(st));
        e.join(&twin);
    })
}
fn types(v: V) -> Result<Vec<&'static str>, Out> {
    list(v)?.iter().map(|t| match t { V::Str(Str::Static(s)) => Ok(*s), v => wrong("a kind of file", v) }).collect()
}

/// Objects that the runtime makes. Generated code reads their fields by the names they have in Rust.
fn made(names: &[&'static str], values: Vec<V>) -> V {
    thread_local!(static SHAPES: RefCell<Vec<&'static Shape>> = const { RefCell::new(Vec::new()) });
    let shape = SHAPES.with_borrow_mut(|s| {
        s.iter().find(|s| s.names == names).copied().unwrap_or_else(|| {
            let n: &'static Shape = Box::leak(Box::new(Shape { fields: names.iter().map(|n| symbol(n)).collect(), names: names.to_vec(), types: Default::default(), union: None }));
            s.push(n);
            n
        })
    });
    V::Object(Rc::new(Object { shape, values }))
}
fn info(i: native::FileInfo) -> V {
    made(&["recovered", "read_only"], vec![V::Bool(i.recovered), V::Bool(i.read_only)])
}
fn reply(r: native::Reply) -> V {
    let headers: Vec<V> = r.headers.into_iter().map(|h| made(&["name", "value"], vec![V::Str(h.name.into()), V::Str(h.value.into())])).collect();
    made(&["status", "address", "headers"], vec![V::Num(r.status as f64), V::Str(r.address.into()), V::List(Rc::new(headers))])
}
fn failure(e: Failure) -> V {
    made(&["code", "message", "status", "body"], vec![V::Str(Str::Static(e.code)), V::Str(e.message.into()), V::Num(e.status as f64), V::Str(e.body.into())])
}
fn trouble_of(v: V) -> Result<Trouble, Out> {
    let V::Object(o) = &v else { return wrong("a mistake", &v) };
    let [code, message, status, body] = &o.values[..] else { return wrong("a mistake", &v) };
    Ok(Trouble { code: text(code.clone())?, message: text(message.clone())?, status: num(status.clone())?, body: text(body.clone())? })
}
fn settings(v: V) -> Result<native::Fetch, Out> {
    let V::Object(o) = &v else { return wrong("settings", &v) };
    let [method, headers, body, timeout] = &o.values[..] else { return wrong("settings", &v) };
    let fixed = |v: &V| match v { V::Str(Str::Static(s)) => Ok(*s), v => wrong("a name", v) };
    let mut h = Vec::new();
    for p in list(headers.clone())?.iter() {
        let V::Pair(p) = p else { return wrong("a header", p) };
        h.push((fixed(&p.0)?, text(p.1.clone())?));
    }
    let body = match maybe(body.clone())? {
        Some(V::Pair(p)) => Some((fixed(&p.0)?, text(p.1.clone())?.to_string())),
        _ => None,
    };
    Ok(native::Fetch { method: fixed(method)?, headers: h, body, timeout: maybe(timeout.clone())?.map(num).transpose()? })
}

/// What generated code calls by name.
pub fn one(name: &str) -> Option<One> {
    Some(match name {
        "num" => |v| Ok(V::Str(value::num(num(v)?).into())),
        "str_len" => |v| Ok(V::Num(value::str_len(&text(v)?))),
        "to_number" => |v| Ok(V::Num(value::to_number(&text(v)?))),
        "encode_part" => |v| Ok(V::Str(value::encode_part(&text(v)?))),
        "round" => |v| Ok(V::Num(value::round(num(v)?))),
        "floor" => |v| Ok(V::Num(num(v)?.floor())),
        "ceil" => |v| Ok(V::Num(num(v)?.ceil())),
        "abs" => |v| Ok(V::Num(num(v)?.abs())),
        "sqrt" => |v| Ok(V::Num(num(v)?.sqrt())),
        "trunc" => |v| Ok(V::Num(num(v)?.trunc())),
        "is_nan" => |v| Ok(V::Bool(num(v)?.is_nan())),
        "is_finite" => |v| Ok(V::Bool(num(v)?.is_finite())),
        "is_whole" => |v| Ok(V::Bool(value::is_whole(num(v)?))),
        "sign" => |v| Ok(V::Num(value::sign(num(v)?))),
        "sin" => |v| Ok(V::Num(num(v)?.sin())),
        "cos" => |v| Ok(V::Num(num(v)?.cos())),
        "tan" => |v| Ok(V::Num(num(v)?.tan())),
        "asin" => |v| Ok(V::Num(num(v)?.asin())),
        "acos" => |v| Ok(V::Num(num(v)?.acos())),
        "atan" => |v| Ok(V::Num(num(v)?.atan())),
        "exp" => |v| Ok(V::Num(num(v)?.exp())),
        "ln" => |v| Ok(V::Num(num(v)?.ln())),
        "log2" => |v| Ok(V::Num(num(v)?.log2())),
        "log10" => |v| Ok(V::Num(num(v)?.log10())),
        "cbrt" => |v| Ok(V::Num(num(v)?.cbrt())),
        "parse_float" => |v| Ok(V::Num(value::parse_float(&text(v)?))),
        "date_at" => |v| Ok(V::Date(date::date_at(num(v)?))),
        "date_from" => |v| Ok(V::Date(date::date_from(&text(v)?))),
        "date_copy" => |v| Ok(V::Date(date::date_copy(&day(v)?))),
        "date_of" => |v| Ok(V::Date(date::date_of(numbers(v)?))),
        "date_time" => |v| Ok(V::Num(date::date_time(&day(v)?))),
        "date_text" => |v| Ok(V::Str(date::date_text(&day(v)?))),
        "chars" => |v| Ok(V::list(value::chars(&text(v)?).iter().cloned().map(V::Str).collect())),
        "reversed" => |v| Ok(V::List(value::reversed(&list(v)?))),
        "known" => |v| maybe(v)?.ok_or_else(|| Out::Stop("A value that was said to be there (with ! for example) is null or undefined".into())),
        "array_len" => |v| {
            let n = num(v)?;
            if n >= 4294967296.0 { stop(format!("Array.from: length {n} is too large")) } else { Ok(V::Num(value::array_len(n) as f64)) }
        },
        "body" => |v| Ok(V::Str(native::body(&v).into())),
        "to_json" => |v| Ok(V::Str(native::to_json(&v))),
        "as_ptr" => |v| Ok(V::Num(Rc::as_ptr(&list(v)?) as *const () as usize as f64)),
        "Some" => |v| Ok(V::some(v)),
        _ => return None,
    })
}
pub fn two(name: &str) -> Option<Pair> {
    Some(match name {
        "to_fixed" => |a, b| Ok(V::Str(value::to_fixed(num(a)?, num(b)?))),
        "min" => |a, b| Ok(V::Num(value::min(num(a)?, num(b)?))),
        "max" => |a, b| Ok(V::Num(value::max(num(a)?, num(b)?))),
        "powf" => |a, b| Ok(V::Num(num(a)?.powf(num(b)?))),
        "atan2" => |a, b| Ok(V::Num(num(a)?.atan2(num(b)?))),
        "hypot" => |a, b| Ok(V::Num(num(a)?.hypot(num(b)?))),
        "date_part" => |a, b| Ok(V::Num(date::date_part(&day(a)?, num(b)?))),
        "date_part_utc" => |a, b| Ok(V::Num(date::date_part_utc(&day(a)?, num(b)?))),
        "date_put" => |a, b| Ok(V::Num(date::date_put(&day(a)?, num(b)?))),
        "item_at" => |a, b| Ok(option(value::item_at(&list(a)?, num(b)?))),
        "item_from" => |a, b| Ok(option(value::item_from(&list(a)?, num(b)?))),
        "text_order" => |a, b| Ok(V::Num(value::text_order(&text(a)?, &text(b)?))),
        "text_index" => |a, b| Ok(V::Num(value::text_index(&text(a)?, &text(b)?))),
        "text_last_index" => |a, b| Ok(V::Num(value::text_last_index(&text(a)?, &text(b)?))),
        "parse_int" => |a, b| Ok(V::Num(value::parse_int(&text(a)?, num(b)?))),
        "char_at" => |a, b| Ok(V::Str(value::char_at(&text(a)?, num(b)?))),
        "split" => |a, b| Ok(V::list(value::split(&text(a)?, &text(b)?).iter().cloned().map(V::Str).collect())),
        "repeat" => |a, b| {
            let (s, n) = (text(a)?, num(b)?);
            if n <= -1.0 || n * s.len() as f64 >= 536870888.0 { stop(format!("repeat: count {n} is out of range")) } else { Ok(V::Str(value::repeat(&s, n))) }
        },
        _ => return None,
    })
}
fn day(v: V) -> Result<recur_runtime::JsDate, Out> {
    match v { V::Date(d) => Ok(d), v => wrong("a date", &v) }
}
fn numbers(v: V) -> Result<Vec<f64>, Out> {
    list(v)?.iter().cloned().map(num).collect()
}
fn option(v: Option<V>) -> V {
    v.map_or(V::Maybe(None), V::some)
}
/// Those with another number of arguments.
pub fn many(name: &str) -> Option<Many> {
    fn args<const N: usize>(a: Vec<V>) -> Result<[V; N], Out> {
        a.try_into().map_err(|_| Out::Stop("recur dev: another number of arguments".into()))
    }
    fn end(v: V) -> Result<Option<f64>, Out> {
        maybe(v)?.map(num).transpose()
    }
    Some(match name {
        "random" => |_| Ok(V::Num(value::random())),
        "date_set" => |a| { let [d, n, v] = args(a)?; Ok(V::Num(date::date_set(&day(d)?, num(n)?, numbers(v)?))) },
        "text_slice" => |a| { let [s, a, b] = args(a)?; Ok(V::Str(value::text_slice(&text(s)?, end(a)?, end(b)?))) },
        "substring" => |a| { let [s, a, b] = args(a)?; Ok(V::Str(value::substring(&text(s)?, end(a)?, end(b)?))) },
        "replace" => |a| { let [s, a, b, all] = args(a)?; Ok(V::Str(value::replace(&text(s)?, &text(a)?, &text(b)?, truth(all)?))) },
        "pad" => |a| {
            let [s, n, w, start] = args(a)?;
            let n = num(n)?;
            if n >= 536870888.0 { stop(format!("padStart: length {n} is too large")) } else { Ok(V::Str(value::pad(&text(s)?, n, &text(w)?, truth(start)?))) }
        },
        _ => return None,
    })
}
/// Methods without arguments that do more than hand on what they are called on.
pub fn method(name: &str) -> Option<One> {
    Some(match name {
        "len" => |v| Ok(V::Num(list(v)?.len() as f64)),
        "size" => |v| match v { V::Set(s) => Ok(V::Num(s.size())), V::Map(m) => Ok(V::Num(m.size())), v => wrong("a set or map", &v) },
        "clear" => |v| match v { V::Set(s) => { s.clear(); Ok(V::Nothing) } V::Map(m) => { m.clear(); Ok(V::Nothing) } v => wrong("a set or map", &v) },
        "to_list" => |v| match v { V::Set(s) => Ok(V::List(s.to_list())), v => wrong("a set", &v) },
        "keys_list" => |v| match v { V::Map(m) => Ok(V::List(m.keys_list())), v => wrong("a map", &v) },
        "values_list" => |v| match v { V::Map(m) => Ok(V::List(m.values_list())), v => wrong("a map", &v) },
        "as_record" => |v| match v { V::Map(m) => Ok(V::Map(m.as_record())), v => wrong("a map", &v) },
        "to_uppercase" => |v| Ok(V::Str(text(v)?.to_uppercase().into())),
        "to_lowercase" => |v| Ok(V::Str(text(v)?.to_lowercase().into())),
        "trim" => |v| Ok(V::Str(text(v)?.trim().to_string().into())),
        "trim_start" => |v| Ok(V::Str(text(v)?.trim_start().to_string().into())),
        "trim_end" => |v| Ok(V::Str(text(v)?.trim_end().to_string().into())),
        "number" => |v| Ok(V::Num(match v { V::Folder(f) => f.number(), v => file(v)?.number() })),
        "value" => |v| Ok(later(v)?.value()),
        "is_some" => |v| Ok(V::Bool(maybe(v)?.is_some())),
        "is_empty" => |v| Ok(V::Bool(text(v)?.is_empty())),
        "is_none" => |v| Ok(V::Bool(maybe(v)?.is_none())),
        "flatten" => |v| Ok(maybe(v)?.unwrap_or(V::Maybe(None))),
        "fresh" => |v| match v { V::Ref(r) => Ok(V::Ref(Ref::new(r.get()))), v => wrong("a ref", &v) },
        "get" => |v| match v { V::Ref(r) => Ok(r.get()), v => wrong("a ref", &v) },
        "is_there" => |v| match v { V::Node(r) => Ok(V::Bool(r.is_there())), v => wrong("a ref", &v) },
        "stop_propagation" => |v| { if let V::Event(e) = &v { e.stop_propagation() } Ok(V::Nothing) },
        "prevent_default" => |v| { if let V::Event(e) = &v { e.prevent_default() } Ok(V::Nothing) },
        _ => return None,
    })
}
pub fn method_two(name: &str) -> Option<Pair> {
    Some(match name {
        "put" => |a, b| match a { V::Ref(r) => { r.put(b); Ok(V::Nothing) } a => wrong("a ref", &a) },
        "side" => |a, b| match a { V::Node(r) => Ok(V::Num(r.side(num(b)?))), a => wrong("a ref", &a) },
        "contains" => |a, b| Ok(V::Bool(text(a)?.contains(&*text(b)?))),
        "starts_with" => |a, b| Ok(V::Bool(text(a)?.starts_with(&*text(b)?))),
        "ends_with" => |a, b| Ok(V::Bool(text(a)?.ends_with(&*text(b)?))),
        "has" => |a, b| match a { V::Set(s) => Ok(V::Bool(s.has(&b))), V::Map(m) => Ok(V::Bool(m.has(&b))), a => wrong("a set or map", &a) },
        "add" => |a, b| match a { V::Set(s) => Ok(V::Set(s.add(b))), a => wrong("a set", &a) },
        "delete" => |a, b| match a { V::Set(s) => Ok(V::Bool(s.delete(&b))), V::Map(m) => Ok(V::Bool(m.delete(&b))), a => wrong("a set or map", &a) },
        "after" => |a, b| match a { V::Set(s) => Ok(V::Num(s.after(num(b)?))), V::Map(m) => Ok(V::Num(m.after(num(b)?))), a => wrong("a set or map", &a) },
        "key_at" => |a, b| match a { V::Set(s) => Ok(s.key_at(num(b)?)), V::Map(m) => Ok(m.key_at(num(b)?)), a => wrong("a set or map", &a) },
        "value_at" => |a, b| match a { V::Map(m) => Ok(m.value_at(num(b)?)), a => wrong("a map", &a) },
        "get" => |a, b| match a {
            V::Map(m) => Ok(option(m.get(&b))),
            a => Ok(list(a)?.get(num(b)? as usize).cloned().map_or(V::Maybe(None), V::some)),
        },
        _ => return None,
    })
}
pub fn not(v: V) -> Done {
    Ok(V::Bool(!truth(v)?))
}
pub fn minus(v: V) -> Done {
    Ok(V::Num(-num(v)?))
}
/// `Str::from`: finishes a text.
pub fn finish(v: V) -> Done {
    Ok(match v { V::Text(t) => V::Str(t.into()), v => v })
}
pub fn new_text(_: V) -> Done {
    Ok(V::Text(String::new()))
}
pub fn new_later(_: V) -> Done {
    Ok(V::Later(Later::new()))
}
pub fn new_gate(_: V) -> Done {
    Ok(V::Gate(Rc::new(Gate::new())))
}
pub fn new_node(_: V) -> Done {
    Ok(V::Node(NodeRef::new()))
}
pub fn new_ref(v: V) -> Done {
    Ok(V::Ref(Ref::new(v)))
}
pub fn new_set(_: V) -> Done {
    Ok(V::Set(recur_runtime::JsSet::new()))
}
pub fn set_from_list(v: V) -> Done {
    Ok(V::Set(recur_runtime::JsSet::from_list(&list(v)?)))
}
pub fn set_from_set(v: V) -> Done {
    match v { V::Set(s) => Ok(V::Set(recur_runtime::JsSet::from_set(&s))), v => wrong("a set", &v) }
}
pub fn new_map(_: V) -> Done {
    Ok(V::Map(recur_runtime::JsMap::new()))
}
pub fn map_from_map(v: V) -> Done {
    match v { V::Map(m) => Ok(V::Map(recur_runtime::JsMap::from_map(&m))), v => wrong("a map", &v) }
}
pub fn map_set(a: Vec<V>) -> Done {
    let [m, k, v]: [V; 3] = a.try_into().map_err(|_| Out::Stop("recur dev: map.set expects 2 values".into()))?;
    match m { V::Map(m) => Ok(V::Map(m.set(k, v))), m => wrong("a map", &m) }
}
pub fn try_parse_json(n: V, s: V) -> Done {
    let (n, s) = (num(n)? as usize, text(s)?);
    Ok(match crate::value::parse(&s, n).ok().and_then(|b| b.downcast::<crate::value::Raw>().ok()) {
        Some(r) => V::some(r.value()),
        None => V::Maybe(None),
    })
}
