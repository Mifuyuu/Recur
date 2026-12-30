//! Values of an app that runs from its source. Their types are only known while it runs.
use crate::run::Live;
use recur_compiler::{TagLit, UnionInfo, VariantInfo};
use recur_native::{json, Bad, Json};
use recur_runtime::store::{Dispatch, Event, Setter};
use recur_runtime::{Dep, Gate, JobRef, JsDate, JsMap, JsSet, Key, Later, MapKey, NodeRef, PickedFile, Ref, Str, Turn};
use std::any::Any;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::{Mutex, OnceLock};

/// What the fields of an object are called, and what they are in JSON.
pub struct Shape {
    pub fields: Vec<u32>,
    pub names: Vec<&'static str>,
    pub types: OnceLock<Vec<JsonType>>,
    pub union: Option<UnionInfo>,
}
impl Shape {
    /// The variant whose tag `is` finds in one of the fields.
    fn variant(&self, is: impl Fn(usize, &TagLit) -> bool) -> Option<&VariantInfo> {
        let u = self.union.as_ref()?;
        let at = self.names.iter().position(|n| *n == u.tag_field)?;
        u.variants.iter().find(|v| is(at, &v.tag))
    }
}
#[derive(Clone)]
pub enum JsonType {
    Num,
    Bool,
    Str,
    List(Box<JsonType>),
    /// Or nothing. True when it is then left out of an object.
    Maybe(Box<JsonType>, bool),
    Object(&'static Shape),
    Dict(Box<JsonType>),
    /// Something that is never read, like a function.
    Other,
}

#[derive(Clone)]
pub struct Object {
    pub shape: &'static Shape,
    pub values: Vec<V>,
}
impl Object {
    pub fn get(&self, field: u32) -> Option<&V> {
        self.shape.fields.iter().position(|f| *f == field).map(|i| &self.values[i])
    }
}

pub struct Function {
    pub live: Rc<Live>,
    pub code: u32,
    pub kept: Vec<V>,
}

#[derive(Clone)]
pub enum V {
    Nothing,
    Num(f64),
    Bool(bool),
    Str(Str),
    /// Text that is still being put together.
    Text(String),
    List(Rc<Vec<V>>),
    Set(JsSet<V>),
    Map(JsMap<V, V>),
    Date(JsDate),
    Object(Rc<Object>),
    Maybe(Option<Rc<V>>),
    Fn(Rc<Function>),
    Setter(Setter<V>),
    Dispatch(Dispatch<V, V>),
    Job(JobRef),
    File(PickedFile),
    Folder(Rc<recur_runtime::native::PickedFolder>),
    Event(Rc<Event>),
    /// What an `async` function gives back, and what `Promise.all` waits with.
    Later(Later<V>),
    Gate(Rc<Gate>),
    /// A loop that waits.
    Turn(Turn),
    /// `useRef`, for a value and for an element.
    Ref(Ref<V>),
    Node(NodeRef),
    Pair(Rc<(V, V)>),
    /// From and to, for `slice`.
    Span(usize, usize),
    /// A piece of a `console.log`: 0 from the source, 1 text, 2 number, 3 yes or no.
    Part(u8, Rc<V>),
    /// An object in the list of an effect, compared by what is in it.
    Fields(Rc<Vec<V>>),
}
// Every step of a running app has several of these on the stack, so one large kind makes all code need more of it.
const _: () = assert!(size_of::<V>() <= 32);

impl MapKey for V {
    fn map_key(&self) -> Key {
        match self {
            V::Num(n) => Key::num(*n),
            V::Str(s) => Key::Str(s.clone()),
            V::Bool(b) => Key::Bool(*b),
            _ => Key::Bool(false),
        }
    }
}

impl V {
    pub fn some(v: V) -> V {
        V::Maybe(Some(Rc::new(v)))
    }
    pub fn list(v: Vec<V>) -> V {
        V::List(Rc::new(v))
    }
    pub fn kind(&self) -> &'static str {
        match self {
            V::Nothing => "nothing", V::Num(_) => "number", V::Bool(_) => "bool", V::Str(_) => "text", V::Text(_) => "unfinished text", V::List(_) => "list", V::Set(_) => "set", V::Map(_) => "map", V::Date(_) => "date", V::Object(_) => "object",
            V::Maybe(_) => "option", V::Fn(_) => "function", V::Setter(_) => "setter", V::Dispatch(_) => "dispatch", V::Job(_) => "job", V::File(_) => "file", V::Folder(_) => "folder", V::Event(_) => "event", V::Pair(_) => "pair", V::Later(_) => "promise", V::Gate(_) => "gate", V::Turn(_) => "loop", V::Ref(_) => "ref", V::Node(_) => "ref of an element",
            V::Span(..) => "span", V::Part(..) => "part", V::Fields(_) => "fields",
        }
    }
    /// For the list of an effect.
    pub fn dep(self) -> Dep {
        match self {
            V::Num(n) => Dep::num(n),
            V::Bool(b) => Dep::bool(b),
            V::Str(s) => Dep::text(s),
            V::Setter(s) => Dep::setter(s),
            V::Dispatch(d) => Dep::dispatch(d),
            V::List(l) => Dep::held(l),
            V::Set(s) => s.dep(),
            V::Map(m) => m.dep(),
            V::Date(d) => d.dep(),
            V::Fn(f) => Dep::held(f),
            V::Object(o) => Dep::held(o),
            V::Fields(f) => Dep::Fields(f.iter().cloned().map(V::dep).collect()),
            _ => Dep::Fields(Vec::new()),
        }
    }
}
impl PartialEq for V {
    fn eq(&self, o: &V) -> bool {
        match (self, o) {
            (V::Num(a), V::Num(b)) => a == b,
            (V::Bool(a), V::Bool(b)) => a == b,
            (V::Str(a), V::Str(b)) => a == b,
            (V::Job(a), V::Job(b)) => a == b,
            (V::File(a), V::File(b)) => a == b,
            (V::Folder(a), V::Folder(b)) => a == b,
            (V::Maybe(a), V::Maybe(b)) => match (a, b) { (Some(a), Some(b)) => **a == **b, (None, None) => true, _ => false },
            _ => false,
        }
    }
}

impl Json for V {
    fn write(&self, w: &mut json::Writer) {
        match self {
            V::Num(n) => n.write(w),
            V::Bool(b) => b.write(w),
            V::Str(s) => s.write(w),
            V::List(l) => l.write(w),
            V::Maybe(v) => v.as_deref().cloned().write(w),
            V::Object(o) => {
                let mut first = true;
                w.open('{');
                if !w.too_deep() {
                    let types = o.shape.types.get().map_or(&[][..], |t| t);
                    let kind = o.shape.variant(|i, t| match (&o.values[i], t) { (V::Str(a), TagLit::Str(b)) => **a == **b, (V::Num(a), TagLit::Num(b)) => a == b, (V::Bool(a), TagLit::Bool(b)) => a == b, _ => false });
                    for ((n, v), t) in o.shape.names.iter().zip(&o.values).zip(types) {
                        // Nothing in a field that this variant must have is a `null`.
                        if !matches!((v, t), (V::Maybe(None), JsonType::Maybe(_, true))) || kind.is_some_and(|k| k.required.iter().any(|r| r == n)) {
                            w.field(&mut first, n, v);
                        }
                    }
                }
                w.close('}');
            }
            V::Map(m) => {
                let mut first = true;
                w.open('{');
                if !w.too_deep() {
                    for (k, v) in m.entries_list() {
                        if let V::Str(s) = k {
                            w.field(&mut first, &s, &v);
                        }
                    }
                }
                w.close('}');
            }
            _ => 0.0f64.write(w),
        }
    }
    fn read(r: &mut json::Reader) -> Result<V, Bad> {
        r.shape("a type")
    }
}

/// Data on its way from the thread that read it to the window.
pub enum Raw {
    Num(f64),
    Bool(bool),
    Str(String),
    List(Vec<Raw>),
    Maybe(Option<Box<Raw>>),
    Object(&'static Shape, Vec<Raw>),
    Dict(Vec<(String, Raw)>),
}
impl Raw {
    fn read(r: &mut json::Reader, t: &JsonType) -> Result<Raw, Bad> {
        Ok(match t {
            JsonType::Num => Raw::Num(r.number()?),
            JsonType::Bool => Raw::Bool(r.boolean()?),
            JsonType::Str => Raw::Str(r.string()?),
            JsonType::List(t) => {
                let mut v = Vec::new();
                r.list(|r| {
                    v.push(Raw::read(r, t)?);
                    Ok(())
                })?;
                Raw::List(v)
            }
            JsonType::Maybe(t, _) => Raw::Maybe(if r.null()? { None } else { Some(Box::new(Raw::read(r, t)?)) }),
            JsonType::Object(s) => {
                let types = s.types.get().map_or(&[][..], |t| t);
                let mut v: Vec<Option<Raw>> = types.iter().map(|_| None).collect();
                r.object(|r, name| match s.names.iter().position(|n| *n == name) {
                    Some(i) => {
                        v[i] = Some(Raw::read(r, &types[i])?);
                        Ok(true)
                    }
                    None => Ok(false),
                })?;
                if let Some(u) = &s.union {
                    let kind = s.variant(|i, t| match (&v[i], t) { (Some(Raw::Str(a)), TagLit::Str(b)) => a == b, (Some(Raw::Num(a)), TagLit::Num(b)) => a == b, (Some(Raw::Bool(a)), TagLit::Bool(b)) => a == b, _ => false });
                    let Some(kind) = kind else { return r.unknown(&u.tag_field) };
                    let has = |n: &String| u.nulls.contains(n) || s.names.iter().zip(&v).any(|(m, v)| m == n && !matches!(v, None | Some(Raw::Maybe(None))));
                    if let Some(n) = kind.required.iter().find(|n| !has(n)) {
                        return r.missing(n);
                    }
                }
                let mut out = Vec::with_capacity(v.len());
                for ((v, n), t) in v.into_iter().zip(&s.names).zip(types) {
                    match (v, t) { (Some(v), _) => out.push(v), (None, JsonType::Maybe(..)) => out.push(Raw::Maybe(None)), _ => return r.missing(n) }
                }
                Raw::Object(s, out)
            }
            JsonType::Dict(t) => {
                let mut out = Vec::new();
                r.object(|r, name| {
                    let k = name.to_string();
                    out.push((k, Raw::read(r, t)?));
                    Ok(true)
                })?;
                Raw::Dict(out)
            }
            JsonType::Other => return r.shape("a type"),
        })
    }
    pub fn value(self) -> V {
        match self {
            Raw::Num(n) => V::Num(n),
            Raw::Bool(b) => V::Bool(b),
            Raw::Str(s) => V::Str(s.into()),
            Raw::Maybe(v) => v.map_or(V::Maybe(None), |v| V::some(v.value())),
            Raw::List(l) => V::list(l.into_iter().map(Raw::value).collect()),
            Raw::Object(shape, v) => V::Object(Rc::new(Object { shape, values: v.into_iter().map(Raw::value).collect() })),
            Raw::Dict(entries) => {
                let m = JsMap::new();
                for (k, v) in entries {
                    m.set(V::Str(k.into()), v.value());
                }
                V::Map(m.as_record())
            }
        }
    }
}

/// Types that something was asked to be read as. A number stands for them on other threads.
static ASKED: Mutex<Vec<&'static JsonType>> = Mutex::new(Vec::new());

pub fn ask(t: JsonType) -> usize {
    let mut a = ASKED.lock().unwrap();
    a.push(Box::leak(Box::new(t)));
    a.len() - 1
}
pub fn parse(text: &str, n: usize) -> Result<Box<dyn Any + Send>, Bad> {
    let t = ASKED.lock().unwrap()[n];
    let mut r = json::Reader::new(text);
    let v = Raw::read(&mut r, t);
    match v {
        Ok(v) => r.end().map(|_| Box::new(v) as Box<dyn Any + Send>),
        // Cut off or damaged matters more than being something else.
        Err(e) => Err(json::check(text).err().unwrap_or(e)),
    }
}

/// Text that stays for as long as the program runs, once.
pub fn intern(s: &str) -> &'static str {
    static ALL: Mutex<Option<HashMap<&'static str, ()>>> = Mutex::new(None);
    let mut all = ALL.lock().unwrap();
    let all = all.get_or_insert_with(HashMap::new);
    if let Some((k, _)) = all.get_key_value(s) {
        return k;
    }
    let k: &'static str = Box::leak(s.into());
    all.insert(k, ());
    k
}
/// A number for the name of a field.
pub fn symbol(s: &str) -> u32 {
    static ALL: Mutex<Vec<String>> = Mutex::new(Vec::new());
    let mut all = ALL.lock().unwrap();
    all.iter().position(|x| x == s).unwrap_or_else(|| {
        all.push(s.into());
        all.len() - 1
    }) as u32
}
