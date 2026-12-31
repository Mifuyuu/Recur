//! Reads the Rust code that the compiler writes and turns it into steps for `run.rs`. It knows the forms
//! that the compiler uses and no others; the tests run every example and test app through it.
use crate::data::{last, unknown, Read, Tables, R};
use crate::run::*;
use crate::value::*;
use proc_macro2::{Delimiter, TokenStream, TokenTree};
use quote::ToTokens;
use recur_compiler::UnionInfo;
use recur_runtime::style::Tag;
use recur_runtime::On;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use syn::punctuated::Punctuated;
use syn::{BinOp, Block, Expr, FnArg, Item, Lit, Member, Pat, Stmt, Token, Type, UnOp};

/// What a hook or an element is, to find it again in another version of the code.
#[derive(Clone, PartialEq, Default)]
pub struct Mark {
    pub kind: String,
    pub detail: String,
    /// What tells it from others that are alike: the text inside, or what a component is given.
    pub more: String,
}
/// One function of the app, as far as other versions of it care.
#[derive(Default)]
pub struct Trace {
    pub name: String,
    /// Marks of elements and hooks, with the numbers the compiler gave them.
    pub sites: Vec<(Mark, u32)>,
    pub hooks: Vec<(Mark, u32)>,
    /// What its code comes to, together with everything it uses.
    pub hash: u64,
    pub once: bool,
}
pub struct Lowered {
    pub program: Program,
    pub traces: Vec<Trace>,
}

/// Without the numbers that change whenever something above it does.
fn plain_name(n: &str) -> Option<(char, &str)> {
    let kind = n.chars().next().filter(|c| "vkcfo".contains(*c))?;
    let digits = n[1..].bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 {
        return None;
    }
    let rest = &n[1 + digits..];
    if rest.is_empty() { (kind == 'o').then_some((kind, "")) } else { rest.strip_prefix('_').map(|r| (kind, r)) }
}
fn number_after(n: &str, first: char) -> Option<usize> {
    n.strip_prefix(first)?.parse().ok()
}

/// `T5`, and `T5In` for what is in one that can hold itself.
fn type_number(n: &str) -> Option<usize> {
    number_after(n.strip_suffix("In").unwrap_or(n), 'T')
}

struct Shapes<'a> {
    structs: HashMap<usize, &'a syn::ItemStruct>,
    /// Fields that JSON goes without when there is nothing in them.
    left_out: HashSet<(usize, String)>,
    json_names: HashMap<(usize, String), String>,
    unions: &'a HashMap<usize, UnionInfo>,
    made: HashMap<usize, &'static Shape>,
}
impl Shapes<'_> {
    /// A type written so that it reads the same whichever number its structs have.
    fn text(&self, t: &Type, inside: &mut Vec<usize>) -> String {
        let mut out = String::new();
        self.write(t.to_token_stream(), inside, &mut out);
        out
    }
    fn write(&self, t: TokenStream, inside: &mut Vec<usize>, out: &mut String) {
        for x in t {
            match x {
                TokenTree::Ident(i) => {
                    let i = i.to_string();
                    match type_number(&i).filter(|n| self.structs.contains_key(n)) {
                        Some(n) => out.push_str(&self.object(n, inside)),
                        None => {
                            out.push_str(&i);
                            out.push(' ');
                        }
                    }
                }
                TokenTree::Group(g) => {
                    out.push('(');
                    self.write(g.stream(), inside, out);
                    out.push(')');
                }
                x => out.push_str(&x.to_string()),
            }
        }
    }
    fn object(&self, n: usize, inside: &mut Vec<usize>) -> String {
        if let Some(i) = inside.iter().rev().position(|x| *x == n) {
            return format!("^{i}");
        }
        inside.push(n);
        let f: String = self.structs[&n].fields.iter().map(|f| {
            let name = f.ident.as_ref().unwrap().to_string();
            let mark = if self.left_out.contains(&(n, name.clone())) { "?" } else { "" };
            format!("{name}{mark}:{};", self.text(&f.ty, inside))
        }).collect();
        inside.pop();
        // What is kept from before has a tag that the code still knows.
        let kinds = self.unions.get(&n).map_or(String::new(), |u| format!("{u:?}"));
        format!("{{{f}{kinds}}}")
    }
    fn shape(&mut self, n: usize) -> R<&'static Shape> {
        if let Some(s) = self.made.get(&n) {
            return Ok(s);
        }
        let Some(s) = self.structs.get(&n).copied() else { return Err(format!("no type T{n}")) };
        let id = self.object(n, &mut Vec::new());
        static ALL: std::sync::Mutex<Option<HashMap<String, &'static Shape>>> = std::sync::Mutex::new(None);
        let names: Vec<String> = s.fields.iter().map(|f| f.ident.as_ref().unwrap().to_string()).collect();
        let shape = *ALL.lock().unwrap().get_or_insert_with(HashMap::new).entry(id).or_insert_with(|| {
            Box::leak(Box::new(Shape {
                fields: names.iter().map(|n| symbol(n)).collect(),
                names: names.iter().map(|x| intern(self.json_names.get(&(n, x.clone())).map_or(x.trim_start_matches("f_"), |s| s))).collect(),
                types: Default::default(),
                union: self.unions.get(&n).cloned(),
            }))
        });
        self.made.insert(n, shape);
        if shape.types.get().is_none() {
            let t = s.fields.iter().map(|f| Ok(match self.json(&f.ty)? {
                JsonType::Maybe(t, _) => JsonType::Maybe(t, self.left_out.contains(&(n, f.ident.as_ref().unwrap().to_string()))),
                t => t,
            })).collect::<R<Vec<_>>>()?;
            let _ = shape.types.set(t);
        }
        Ok(shape)
    }
    fn json(&mut self, t: &Type) -> R<JsonType> {
        let Type::Path(p) = t else { return Ok(JsonType::Other) };
        let s = p.path.segments.last().unwrap();
        let n = s.ident.to_string();
        Ok(match n.as_str() {
            "f64" => JsonType::Num,
            "bool" => JsonType::Bool,
            "Str" => JsonType::Str,
            "List" | "Option" => match &s.arguments {
                syn::PathArguments::AngleBracketed(a) => match a.args.first() {
                    Some(syn::GenericArgument::Type(t)) => {
                        let t = Box::new(self.json(t)?);
                        if n == "List" { JsonType::List(t) } else { JsonType::Maybe(t, false) }
                    }
                    _ => JsonType::Other,
                },
                _ => JsonType::Other,
            },
            "JsMap" => match &s.arguments {
                syn::PathArguments::AngleBracketed(a) if a.args.len() == 2 => match (&a.args[0], &a.args[1]) {
                    (syn::GenericArgument::Type(k), syn::GenericArgument::Type(v)) if matches!(self.json(k)?, JsonType::Str) => {
                        JsonType::Dict(Box::new(self.json(v)?))
                    }
                    _ => JsonType::Other,
                },
                _ => JsonType::Other,
            },
            n => match number_after(n, 'T') { Some(n) => JsonType::Object(self.shape(n)?), None => JsonType::Other },
        })
    }
}

/// Names and slots of one function while it is read.
#[derive(Default)]
struct Scope {
    names: Vec<HashMap<String, u32>>,
    size: u32,
    /// From the slot outside to the one inside.
    kept: Vec<(u32, u32)>,
    /// Loops and blocks with a name around this place.
    labels: Vec<String>,
}

struct Reader<'a> {
    shapes: Shapes<'a>,
    /// Functions of the app, by name.
    known: HashMap<String, u32>,
    drawings: HashMap<String, u32>,
    class_names: &'static [(&'static str, u16)],
    scopes: Vec<Scope>,
    codes: Vec<Code>,
    trace: Trace,
    /// Hash of every function by itself, and what it calls.
    own: HashMap<String, (u64, HashSet<String>)>,
    /// What the effect that is being read comes to.
    effect: u64,
    sites: u32,
    hooks: u32,
    /// Slots around the closure read last that it keeps the values of.
    outside: Vec<u32>,
}

fn hash(x: &impl Hash) -> u64 {
    let mut h = std::hash::DefaultHasher::new();
    x.hash(&mut h);
    h.finish()
}

fn name_of(e: &Expr) -> Option<String> {
    match e { Expr::Path(p) => p.path.get_ident().map(|i| i.to_string()), _ => None }
}
/// `cx`, `st` or `cx.store`: it says where code runs, which the steps know by themselves.
fn is_place(e: &Expr) -> bool {
    match e {
        Expr::Path(_) => matches!(name_of(e).as_deref(), Some("cx" | "st")),
        Expr::Field(f) => is_place(&f.base) && matches!(&f.member, Member::Named(n) if n == "store"),
        _ => false,
    }
}
fn bare(mut e: &Expr) -> &Expr {
    loop {
        e = match e {
            Expr::Paren(p) => &p.expr,
            Expr::Group(p) => &p.expr,
            Expr::Cast(c) => &c.expr,
            Expr::Reference(r) => &r.expr,
            Expr::Unary(u) if matches!(u.op, UnOp::Deref(_)) => &u.expr,
            e => return e,
        }
    }
}

impl Reader<'_> {
    // ---- comparing code ----

    /// Adds up what code says, without what only numbers things.
    fn sum(&self, t: TokenStream, out: &mut String, uses: &mut HashSet<String>) {
        let v: Vec<TokenTree> = t.into_iter().collect();
        let mut i = 0;
        while i < v.len() {
            // `let x = x.clone();` says nothing, and its order depends on the numbers.
            if let [TokenTree::Ident(l), TokenTree::Ident(a), TokenTree::Punct(_), TokenTree::Ident(b), TokenTree::Punct(_), TokenTree::Ident(c), TokenTree::Group(_), TokenTree::Punct(_), ..] = &v[i..] {
                if l == "let" && c == "clone" && a == b {
                    i += 8;
                    continue;
                }
            }
            match &v[i] {
                TokenTree::Ident(n) => {
                    let n = n.to_string();
                    if self.known.contains_key(&n) {
                        uses.insert(n.clone());
                    }
                    if let Some((k, r)) = plain_name(&n) {
                        out.push(k);
                        out.push_str(r);
                    } else if let Some(k) = type_number(&n).filter(|k| self.shapes.structs.contains_key(k)) {
                        out.push_str(&self.shapes.object(k, &mut Vec::new()));
                    } else {
                        out.push_str(&n);
                    }
                    out.push(' ');
                }
                TokenTree::Group(g) => {
                    out.push(match g.delimiter() { Delimiter::Brace => '{', Delimiter::Bracket => '[', _ => '(' });
                    self.sum(g.stream(), out, uses);
                    out.push(')');
                }
                x => out.push_str(&x.to_string()),
            }
            i += 1;
        }
    }
    fn hash_with_uses(&self, text: &str, uses: HashSet<String>) -> u64 {
        let mut todo: Vec<String> = uses.into_iter().collect();
        let mut seen: HashSet<String> = HashSet::new();
        let mut all = vec![hash(&text)];
        while let Some(n) = todo.pop() {
            if seen.insert(n.clone()) {
                if let Some((h, u)) = self.own.get(&n) {
                    all.push(*h);
                    todo.extend(u.iter().cloned());
                }
            }
        }
        all[1..].sort_unstable();
        hash(&all)
    }

    // ---- names ----

    fn scope(&mut self) -> &mut Scope {
        self.scopes.last_mut().unwrap()
    }
    fn bind(&mut self, n: String) -> u32 {
        let s = self.scope();
        s.size += 1;
        let i = s.size - 1;
        s.names.last_mut().unwrap().insert(n, i);
        i
    }
    fn look(&mut self, n: &str) -> Option<u32> {
        self.look_from(n, self.scopes.len() - 1)
    }
    fn look_from(&mut self, n: &str, level: usize) -> Option<u32> {
        if let Some(i) = self.scopes[level].names.iter().rev().find_map(|s| s.get(n)) {
            return Some(*i);
        }
        let outside = self.look_from(n, level.checked_sub(1)?)?;
        let s = &mut self.scopes[level];
        s.size += 1;
        let i = s.size - 1;
        s.names[0].insert(n.into(), i);
        s.kept.push((outside, i));
        Some(i)
    }
    fn site(&mut self, kind: &str, detail: String, e: &Expr) -> R<u32> {
        let n = <u32 as Read>::read(e, &Tables::default())?;
        self.trace.sites.push((Mark { kind: kind.into(), detail, more: String::new() }, n));
        self.sites = self.sites.max(n + 1);
        Ok(n)
    }
    fn hook(&mut self, mark: Mark) -> u32 {
        self.trace.hooks.push((mark, self.hooks));
        self.hooks += 1;
        self.hooks - 1
    }

    // ---- code ----

    fn boxed(&mut self, e: &Expr) -> R<Box<Op>> {
        self.expr(e).map(Box::new)
    }
    
    fn block(&mut self, b: &Block) -> R<Op> {
        self.scope().names.push(HashMap::new());
        // An effect, an attribute, or a component in a page is told apart by all that belongs to it but its number.
        let before = self.effect;
        if let Some((Stmt::Expr(Expr::MethodCall(m), _), rest)) = b.stmts.split_last() {
            if name_of(&m.receiver).as_deref() == Some("cx") && m.method != "text" {
                let (mut text, mut uses) = (String::new(), HashSet::new());
                rest.iter().for_each(|s| self.sum(s.to_token_stream(), &mut text, &mut uses));
                self.effect = self.hash_with_uses(&text, uses);
            }
        }
        let r = self.statements(&b.stmts);
        self.effect = before;
        self.scope().names.pop();
        r
    }
    fn statements(&mut self, s: &[Stmt]) -> R<Op> {
        let mut out = Vec::new();
        for x in s {
            match x {
                Stmt::Expr(e, end) => {
                    out.push(self.expr(e)?);
                    if end.is_some() {
                        out.push(Op::Fixed(Fixed::Nothing));
                    }
                }
                Stmt::Local(l) => {
                    let Some(init) = &l.init else { return unknown("let", l) };
                    self.bound(&l.pat, &init.expr, init.diverge.as_ref().map(|d| &*d.1), &mut out)?;
                    out.push(Op::Fixed(Fixed::Nothing));
                }
                Stmt::Macro(m) if m.mac.path.is_ident("unreachable") => out.push(Op::Never),
                x => return unknown("statement", x),
            }
        }
        // Only the last value counts.
        let n = out.len();
        let mut i = 0;
        out.retain(|o| {
            i += 1;
            i == n || !matches!(o, Op::Fixed(_))
        });
        Ok(if out.len() == 1 { out.pop().unwrap() } else { Op::Block(out) })
    }

    fn bound(&mut self, p: &Pat, e: &Expr, other: Option<&Expr>, out: &mut Vec<Op>) -> R<()> {
        match p {
            Pat::Type(t) => return self.bound(&t.pat, e, other, out),
            Pat::Wild(_) => out.push(self.expr(e)?),
            Pat::Ident(i) => {
                // `let cx = &mut KeyCx { ... }`: still the same place.
                if i.ident == "cx" {
                    return Ok(());
                }
                let v = self.boxed(e)?;
                let n = self.bind(i.ident.to_string());
                out.push(Op::Let(n, v));
            }
            Pat::TupleStruct(s) if last(&s.path) == "Some" => {
                let Some(other) = other else { return unknown("let", p) };
                let (v, other) = (self.boxed(e)?, self.boxed(other)?);
                let Pat::Ident(i) = &s.elems[0] else { return unknown("let", p) };
                let n = self.bind(i.ident.to_string());
                out.push(Op::LetElse(n, v, other));
            }
            Pat::Tuple(t) if t.elems.len() == 2 => {
                let name = |p: &Pat| match p { Pat::Ident(i) => Some(i.ident.to_string()), _ => None };
                let (a, b) = (name(&t.elems[0]), name(&t.elems[1]));
                if let Expr::MethodCall(m) = e {
                    if m.method == "use_state" && m.args.len() == 2 {
                        let Some(syn::GenericArgument::Type(ty)) = m.turbofish.as_ref().and_then(|t| t.args.first()) else { return unknown("useState", m) };
                        let label = a.as_ref().or(b.as_ref()).map_or("", |n| plain_name(n).map_or(n.as_str(), |p| p.1)).to_string();
                        let mark = Mark { kind: "state".into(), detail: format!("{label}:{}", self.shapes.text(ty, &mut Vec::new())), more: String::new() };
                        let hook = self.hook(mark);
                        let Expr::Closure(c) = &m.args[1] else { return unknown("useState", m) };
                        let first = self.boxed(&c.body)?;
                        let (a, b) = (a.map(|a| self.bind(a)), b.map(|b| self.bind(b)));
                        out.push(Op::State(hook, a, b, first));
                        return Ok(());
                    }
                    if m.method == "use_reducer" && m.args.len() == 3 {
                        let Some(syn::GenericArgument::Type(ty)) = m.turbofish.as_ref().and_then(|t| t.args.first()) else { return unknown("useReducer", m) };
                        let label = a.as_ref().or(b.as_ref()).map_or("", |n| plain_name(n).map_or(n.as_str(), |p| p.1)).to_string();
                        let mark = Mark { kind: "reducer".into(), detail: format!("{label}:{}", self.shapes.text(ty, &mut Vec::new())), more: String::new() };
                        let hook = self.hook(mark);
                        let Expr::Closure(c) = &m.args[1] else { return unknown("useReducer", m) };
                        let first = self.boxed(&c.body)?;
                        let reducer = self.boxed(&m.args[2])?;
                        let (a, b) = (a.map(|a| self.bind(a)), b.map(|b| self.bind(b)));
                        out.push(Op::Reducer(hook, a, b, first, reducer));
                        return Ok(());
                    }
                }
                let v = self.boxed(e)?;
                let (a, b) = (a.map(|a| self.bind(a)), b.map(|b| self.bind(b)));
                out.push(Op::LetPair(a, b, v));
            }
            p => return unknown("pattern", p),
        }
        Ok(())
    }

    /// The body of a function that is made here, with its arguments.
    fn closure(&mut self, args: Vec<Option<String>>, body: &dyn Fn(&mut Self) -> R<Op>) -> R<Code> {
        let mut s = Scope { names: vec![HashMap::new()], ..Default::default() };
        for a in args {
            if let Some(a) = a {
                s.names[0].insert(a, s.size);
            }
            s.size += 1;
        }
        self.scopes.push(s);
        let r = body(self);
        let s = self.scopes.pop().unwrap();
        // The slots outside come along for `Op::Fn`, which is made from this at once.
        self.outside = s.kept.iter().map(|k| k.0).collect();
        Ok(Code { size: s.size, kept: s.kept.iter().map(|k| k.1).collect(), body: r? })
    }
    /// What a function calls its arguments, without the first one, which says where it runs.
    fn arguments<'p>(p: impl Iterator<Item = (&'p Pat, Option<&'p Type>)>) -> R<Vec<Option<String>>> {
        let mut out = Vec::new();
        for (p, t) in p {
            if matches!(t, Some(Type::Reference(r)) if r.mutability.is_some()) {
                continue;
            }
            match p {
                Pat::Ident(i) if t.is_none() && matches!(i.ident.to_string().as_str(), "st" | "cx") => {}
                Pat::Ident(i) => out.push(Some(i.ident.to_string())),
                Pat::Wild(_) => out.push(None),
                p => return unknown("argument", p),
            }
        }
        Ok(out)
    }
    fn function(&mut self, c: &syn::ExprClosure) -> R<Op> {
        let args = Self::arguments(c.inputs.iter().map(|p| match p { Pat::Type(t) => (&*t.pat, Some(&*t.ty)), p => (p, None) }))?;
        let code = self.closure(args, &|s| s.expr(&c.body))?;
        let from = std::mem::take(&mut self.outside);
        self.codes.push(code);
        Ok(Op::Fn(self.codes.len() as u32 - 1, from))
    }
    /// A closure that runs right here, among the names around it.
    fn inside(&mut self, e: &Expr) -> R<Box<Op>> {
        match e { Expr::Closure(c) => self.boxed(&c.body), e => unknown("closure", e) }
    }

    fn slot(&mut self, e: &Expr) -> R<u32> {
        match name_of(bare(e)).and_then(|n| self.look(&n)) { Some(i) => Ok(i), None => unknown("name", e) }
    }

    fn expr(&mut self, e: &Expr) -> R<Op> {
        Ok(match e {
            Expr::Paren(_) | Expr::Group(_) | Expr::Cast(_) | Expr::Reference(_) => return self.expr(bare(e)),
            Expr::Lit(l) => Op::Fixed(match &l.lit {
                Lit::Bool(b) => Fixed::Bool(b.value),
                Lit::Str(s) => Fixed::Str(intern(&s.value())),
                _ => Fixed::Num(<f64 as Read>::read(e, &Tables::default())?),
            }),
            Expr::Block(b) => match &b.label {
                Some(l) => return self.named(l, |s, n| Ok(Op::Named(n, Box::new(s.block(&b.block)?)))),
                None => return self.block(&b.block),
            },
            Expr::While(w) => {
                let Some(l) = &w.label else { return unknown("loop", e) };
                return self.named(l, |s, n| {
                    let test = s.boxed(&w.cond)?;
                    let round = Op::Round(n, Box::new(s.block(&w.body)?));
                    Ok(Op::Named(n, Box::new(Op::While(test, Box::new(round)))))
                });
            }
            Expr::If(i) => {
                let c = self.boxed(&i.cond)?;
                let a = Box::new(self.block(&i.then_branch)?);
                let b = match &i.else_branch { Some(b) => self.boxed(&b.1)?, None => Box::new(Op::Fixed(Fixed::Nothing)) };
                Op::If(c, a, b)
            }
            Expr::Unary(u) => match u.op {
                UnOp::Not(_) => Op::One(not, self.boxed(&u.expr)?),
                UnOp::Neg(_) => match self.expr(&u.expr)? { Op::Fixed(Fixed::Num(n)) => Op::Fixed(Fixed::Num(-n)), o => Op::One(minus, Box::new(o)) },
                _ => return self.expr(&u.expr),
            },
            Expr::Binary(b) => {
                let (l, r) = (self.boxed(&b.left)?, self.boxed(&b.right)?);
                let t = match b.op {
                    BinOp::Add(_) => Two::Add,
                    BinOp::Sub(_) => Two::Sub,
                    BinOp::Mul(_) => Two::Mul,
                    BinOp::Div(_) => Two::Div,
                    BinOp::Rem(_) => Two::Rem,
                    BinOp::Lt(_) => Two::Lt,
                    BinOp::Le(_) => Two::Le,
                    BinOp::Gt(_) => Two::Gt,
                    BinOp::Ge(_) => Two::Ge,
                    BinOp::Eq(_) => Two::Eq,
                    BinOp::Ne(_) => Two::Ne,
                    BinOp::And(_) => return Ok(Op::And(l, r)),
                    BinOp::Or(_) => return Ok(Op::Or(l, r)),
                    _ => return unknown("operator", e),
                };
                Op::Two(t, l, r)
            }
            Expr::Return(r) => Op::Return(match &r.expr { Some(e) => self.boxed(e)?, None => Box::new(Op::Fixed(Fixed::Nothing)) }),
            Expr::Break(b) => match &b.label { Some(l) => Op::Leave(self.label(l)?), None => Op::Break },
            Expr::Continue(c) => match &c.label { Some(l) => Op::Next(self.label(l)?), None => return unknown("continue", e) },
            Expr::Closure(c) => return self.function(c),
            Expr::Array(a) => Op::List(a.elems.iter().map(|e| self.expr(e)).collect::<R<_>>()?),
            Expr::Tuple(t) if t.elems.is_empty() => Op::Fixed(Fixed::Nothing),
            Expr::Tuple(t) if t.elems.len() == 2 => Op::Both(self.boxed(&t.elems[0])?, self.boxed(&t.elems[1])?),
            Expr::Assign(a) => {
                match &*a.left {
                    Expr::Field(f) => {
                        let Member::Named(n) = &f.member else { return unknown("assignment", e) };
                        let v = self.boxed(&a.right)?;
                        Op::SetField(self.slot(&f.base)?, symbol(&n.to_string()), v)
                    }
                    l => {
                        let v = self.boxed(&a.right)?;
                        Op::Let(self.slot(l)?, v)
                    }
                }
            }
            Expr::Field(f) => {
                let n = match &f.member { Member::Named(n) => n.to_string(), Member::Unnamed(i) => i.index.to_string() };
                Op::Field(self.boxed(&f.base)?, symbol(&n), intern(&n))
            }
            Expr::Match(m) => {
                let v = self.boxed(&m.expr)?;
                let (mut some, mut none) = (None, None);
                for a in &m.arms {
                    match &a.pat {
                        Pat::TupleStruct(t) if last(&t.path) == "Some" => {
                            let Pat::Ident(i) = &t.elems[0] else { return unknown("match", e) };
                            self.scope().names.push(HashMap::new());
                            let i = self.bind(i.ident.to_string());
                            some = Some((i, self.boxed(&a.body)?));
                            self.scope().names.pop();
                        }
                        _ => none = Some(self.boxed(&a.body)?),
                    }
                }
                let (Some((i, some)), Some(none)) = (some, none) else { return unknown("match", e) };
                Op::Match(v, i, some, none)
            }
            Expr::ForLoop(l) => {
                self.scope().names.push(HashMap::new());
                let r = match &l.label {
                    Some(name) => self.named(name, |s, n| Ok(Op::Named(n, Box::new(s.each(l, Some(n))?)))),
                    None => self.each(l, None),
                };
                self.scope().names.pop();
                return r;
            }
            Expr::Macro(m) if m.mac.path.is_ident("vec") => {
                let l = m.mac.parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated).map_err(|e| e.to_string())?;
                Op::List(l.iter().map(|e| self.expr(e)).collect::<R<_>>()?)
            }
            Expr::Macro(m) if m.mac.path.is_ident("unreachable") => Op::Never,
            Expr::Struct(s) => {
                let n = last(&s.path);
                let (shape, names): (_, Vec<String>) = match (n.as_str(), type_number(&n)) {
                    (_, Some(i)) => (self.shapes.shape(i)?, self.shapes.structs[&i].fields.iter().map(|f| f.ident.as_ref().unwrap().to_string()).collect()),
                    ("MenuItem", _) => (plain(&["label", "disabled", "run"]), ["label", "disabled", "run"].map(String::from).to_vec()),
                    ("Fetch", _) => (plain(&["method", "headers", "body", "timeout"]), ["method", "headers", "body", "timeout"].map(String::from).to_vec()),
                    ("Trouble", _) => (plain(&["code", "message", "status", "body"]), ["code", "message", "status", "body"].map(String::from).to_vec()),
                    _ => return unknown("struct", e),
                };
                // They are worked out in the order they are written, which need not be the order of the type.
                let written: Vec<usize> = s.fields.iter().map(|f| f.member.to_token_stream().to_string()).filter_map(|f| names.iter().position(|n| *n == f)).collect();
                if written.len() != names.len() {
                    return unknown("fields", e);
                }
                let values = s.fields.iter().map(|f| self.expr(&f.expr)).collect::<R<_>>()?;
                if written.is_sorted() { Op::New(shape, values) } else { Op::NewMixed(shape, written, values) }
            }
            Expr::Path(p) => {
                let n = last(&p.path);
                if let Some(i) = p.path.get_ident().and_then(|i| self.look(&i.to_string())) {
                    return Ok(Op::Get(i));
                }
                let of = (p.path.segments.len() > 1).then(|| p.path.segments[p.path.segments.len() - 2].ident.to_string()).unwrap_or_default();
                match (of.as_str(), n.as_str()) {
                    (_, "None") => Op::Fixed(Fixed::None),
                    (_, "NAN") => Op::Fixed(Fixed::Num(f64::NAN)),
                    (_, "INFINITY") => Op::Fixed(Fixed::Num(f64::INFINITY)),
                    ("consts", "PI") => Op::Fixed(Fixed::Num(std::f64::consts::PI)),
                    ("consts", "E") => Op::Fixed(Fixed::Num(std::f64::consts::E)),
                    ("Str", "EMPTY") => Op::Fixed(Fixed::Str("")),
                    ("JobRef", "NONE") => Op::Fixed(Fixed::NoJob),
                    ("PickedFile", "NONE") => Op::Fixed(Fixed::NoFile),
                    ("PickedFolder", "NONE") => Op::Fixed(Fixed::NoFolder),
                    ("Fetch", "JSON") => Op::Fixed(Fixed::Str(recur_runtime::native::Fetch::JSON)),
                    ("Fetch", "TEXT") => Op::Fixed(Fixed::Str(recur_runtime::native::Fetch::TEXT)),
                    ("Wish", k) => Op::Fixed(Fixed::Num(match k { "Focus" => 0.0, "Blur" => 1.0, "Select" => 2.0, _ => 3.0 })),
                    ("MenuItem", "LINE") => Op::New(plain(&["label", "disabled", "run"]), vec![Op::Fixed(Fixed::Str("")), Op::Fixed(Fixed::Bool(true)), Op::Fixed(Fixed::None)]),
                    _ => return unknown("name", e),
                }
            }
            Expr::Call(c) => return self.call(c),
            Expr::MethodCall(m) => return self.method(m),
            e => return unknown("form", e),
        })
    }

    /// `f` gets a number for the label, which `break` and `continue` in it find.
    fn named(&mut self, l: &syn::Label, f: impl FnOnce(&mut Self, u32) -> R<Op>) -> R<Op> {
        let s = self.scope();
        s.labels.push(l.name.ident.to_string());
        let n = s.labels.len() as u32 - 1;
        let r = f(self, n);
        self.scope().labels.pop();
        r
    }
    fn label(&mut self, l: &syn::Lifetime) -> R<u32> {
        let n = l.ident.to_string();
        self.scope().labels.iter().rposition(|x| *x == n).map(|i| i as u32).ok_or_else(|| format!("no loop {n}"))
    }
    fn each(&mut self, l: &syn::ExprForLoop, round: Option<u32>) -> R<Op> {
        if let Expr::Range(r) = &*l.expr {
            let (Some(n), Pat::Ident(i)) = (&r.end, &*l.pat) else { return unknown("loop", l) };
            let n = self.boxed(n)?;
            let i = self.bind(i.ident.to_string());
            return Ok(Op::Count(n, i, Box::new(self.block(&l.body)?)));
        }
        let Expr::MethodCall(m) = &*l.expr else { return unknown("loop", l) };
        let Pat::Tuple(t) = &*l.pat else { return unknown("loop", l) };
        let (Pat::Ident(i), Pat::Ident(x)) = (&t.elems[0], &t.elems[1]) else { return unknown("loop", l) };
        if m.method != "enumerate" {
            return unknown("loop", l);
        }
        let a = self.boxed(&m.receiver)?;
        let (i, x) = (self.bind(i.ident.to_string()), self.bind(x.ident.to_string()));
        let mut body = self.block(&l.body)?;
        if let Some(n) = round {
            body = Op::Round(n, Box::new(body));
        }
        Ok(Op::Each(a, Some(i), x, Box::new(body)))
    }

    fn call(&mut self, c: &syn::ExprCall) -> R<Op> {
        let args: Vec<&Expr> = c.args.iter().filter(|a| !is_place(a)).collect();
        let Expr::Path(p) = bare(&c.func) else {
            let f = self.boxed(&c.func)?;
            return Ok(Op::Call(f, args.into_iter().map(|a| self.expr(a)).collect::<R<_>>()?));
        };
        let n = last(&p.path);
        let of = (p.path.segments.len() > 1).then(|| p.path.segments[p.path.segments.len() - 2].ident.to_string()).unwrap_or_default();
        if of.is_empty() {
            if let Some(i) = self.look(&n) {
                return Ok(Op::Call(Box::new(Op::Get(i)), args.into_iter().map(|a| self.expr(a)).collect::<R<_>>()?));
            }
            if let Some(i) = self.known.get(&n).copied() {
                return Ok(Op::CallKnown(i, args.into_iter().map(|a| self.expr(a)).collect::<R<_>>()?));
            }
        }
        Ok(match (of.as_str(), n.as_str(), &args[..]) {
            // What a native command would get. It is never called here, but its data is worked out.
            ("", n, [x]) if n.starts_with("to_plain_") => return self.expr(x),
            ("Later", "new", []) => Op::One(new_later, Box::new(Op::Fixed(Fixed::Nothing))),
            ("Gate", "new", []) => Op::One(new_gate, Box::new(Op::Fixed(Fixed::Nothing))),
            ("NodeRef", "new", []) => Op::One(new_node, Box::new(Op::Fixed(Fixed::Nothing))),
            ("Ref", "new", [x]) => Op::One(new_ref, self.boxed(x)?),
            ("JsSet", "new", []) => Op::One(new_set, Box::new(Op::Fixed(Fixed::Nothing))),
            ("JsSet", "from_list", [x]) => Op::One(set_from_list, self.boxed(x)?),
            ("JsSet", "from_set", [x]) => Op::One(set_from_set, self.boxed(x)?),
            ("JsMap", "new", []) => Op::One(new_map, Box::new(Op::Fixed(Fixed::Nothing))),
            ("JsMap", "from_map", [x]) => Op::One(map_from_map, self.boxed(x)?),
            ("native", "try_parse_json", [x]) => {
                let seg = p.path.segments.last().unwrap();
                let syn::PathArguments::AngleBracketed(ab) = &seg.arguments else { return unknown("json type", c) };
                let Some(syn::GenericArgument::Type(t)) = ab.args.first() else { return unknown("json type", c) };
                let id = ask(self.shapes.json(t)?);
                Op::Pair(try_parse_json, Box::new(Op::Fixed(Fixed::Num(id as f64))), self.boxed(x)?)
            }
            ("Turn", "new", [x]) => Op::NewTurn(self.boxed(x)?),
            ("", "sorted", [a, f]) => Op::Sorted(self.boxed(a)?, self.boxed(f)?),
            // One that can hold itself.
            ("", n, [x]) if type_number(n).is_some() => return self.expr(x),
            ("Later", "all", [x]) => Op::Do(Do::All, vec![self.expr(x)?]),
            ("Later", "race", [x]) => Op::Do(Do::Race, vec![self.expr(x)?]),
            ("Vec", "new" | "with_capacity", _) => Op::List(Vec::new()),
            ("String", "new", _) => Op::One(new_text, Box::new(Op::Fixed(Fixed::Nothing))),
            ("Str", "from", [x]) => Op::One(finish, self.boxed(x)?),
            ("Rc" | "Box", "new", [x]) | ("Str", "Static", [x]) | ("Key", "key", [x]) | ("Dep", "num" | "text" | "bool" | "setter" | "dispatch" | "held", [x]) => return self.expr(x),
            ("Dep", "Fields", [x]) => Op::Fields(self.boxed(x)?),
            ("LogPart", k, [x]) => Op::Part(match k { "Source" => 0, "Text" => 1, "Num" => 2, _ => 3 }, self.boxed(x)?),
            ("", "date_now", []) => Op::Now,
            ("", "slice_range", [n, a, b]) => Op::Span(self.boxed(n)?, self.boxed(a)?, self.boxed(b)?),
            (_, _, [x]) if one(&n).is_some() => Op::One(one(&n).unwrap(), self.boxed(x)?),
            (_, _, [x, y]) if two(&n).is_some() => Op::Pair(two(&n).unwrap(), self.boxed(x)?, self.boxed(y)?),
            _ if many(&n).is_some() => Op::Many(many(&n).unwrap(), args.into_iter().map(|a| self.expr(a)).collect::<R<_>>()?),
            _ => return unknown("call", c),
        })
    }

    fn method(&mut self, m: &syn::ExprMethodCall) -> R<Op> {
        let n = m.method.to_string();
        let args: Vec<&Expr> = m.args.iter().collect();
        if is_place(&m.receiver) {
            let drawing = name_of(&m.receiver).as_deref() == Some("cx");
            if drawing {
                if let Some(o) = self.draw(&n, &args, m)? {
                    return Ok(o);
                }
            }
            return self.act(&n, &args, m);
        }
        if let Expr::Index(i) = &*m.receiver {
            if n == "to_vec" {
                return Ok(Op::Slice(self.boxed(&i.expr)?, self.boxed(&i.index)?));
            }
        }
        // Of an `async` function: the store that these are given says nothing new.
        let what = match n.as_str() { "resolve" => Some(Do::Resolve), "reject" => Some(Do::Reject), "then" => Some(Do::Then), "wait_for" => Some(Do::WaitFor), "open" => Some(Do::Open), "wish" => Some(Do::Wish), "go" => Some(Do::Turn), _ => None };
        if let (Some(what), Some(first)) = (what, args.first().filter(|a| is_place(a))) {
            let _ = first;
            return Ok(Op::Do(what, std::iter::once(&*m.receiver).chain(args[1..].iter().copied()).map(|e| self.expr(e)).collect::<R<_>>()?));
        }
        Ok(match (n.as_str(), &args[..]) {
            ("clone" | "iter" | "into_iter" | "cloned" | "into" | "to_string" | "collect" | "dep" | "to_vec", []) => return self.expr(&m.receiver),
            ("shrink_to_fit", []) => Op::Fixed(Fixed::Nothing),
            ("push", [x]) => {
                let v = self.boxed(x)?;
                Op::Push(self.slot(&m.receiver)?, v)
            }
            ("extend", [x]) => {
                let v = self.boxed(x)?;
                Op::Extend(self.slot(&m.receiver)?, v)
            }
            ("push_str", [x]) => {
                let v = self.boxed(x)?;
                Op::AddText(self.slot(&m.receiver)?, v)
            }
            ("any" | "position", [f]) => Op::Find(self.boxed(&m.receiver)?, self.boxed(f)?, n == "position"),
            ("map_or", [d, f]) => Op::MapOr(self.boxed(&m.receiver)?, self.boxed(d)?, self.boxed(f)?),
            ("map", [f]) => Op::Map(self.boxed(&m.receiver)?, self.boxed(f)?),
            ("set", [k, v]) => Op::Many(map_set, vec![self.expr(&m.receiver)?, self.expr(k)?, self.expr(v)?]),
            (_, []) if method(&n).is_some() => Op::One(method(&n).unwrap(), self.boxed(&m.receiver)?),
            (_, [x]) if method_two(&n).is_some() => Op::Pair(method_two(&n).unwrap(), self.boxed(&m.receiver)?, self.boxed(x)?),
            _ => return unknown("method", m),
        })
    }

    /// Methods of `cx`.
    fn draw(&mut self, n: &str, a: &[&Expr], m: &syn::ExprMethodCall) -> R<Option<Op>> {
        let tag = |e: &Expr| <Tag as Read>::read(e, &Tables::default());
        let none = Tables::default();
        // A closure of `cx.component` has its arguments with it.
        let say = |s: Say, v: Vec<Op>| Ok(Some(Op::Say(s, v)));
        match (n, a) {
            ("open", [t, site, classes]) => {
                let c = <&'static [u16] as Read>::read(classes, &none)?;
                let names: Vec<&str> = c.iter().filter_map(|c| self.class_names.iter().find(|n| n.1 == *c)).map(|n| n.0).collect();
                let t = tag(t)?;
                let site = self.site(&format!("{t:?}"), names.join(" "), site)?;
                Ok(Some(Op::Open(t, site, c.into())))
            }
            ("open_dynamic", [t, site, c]) => {
                let t = tag(t)?;
                let site = self.site(&format!("{t:?}"), "?".into(), site)?;
                say(Say::OpenNamed(t, site), vec![self.expr(c)?])
            }
            ("close", []) => Ok(Some(Op::Close)),
            ("text", [site, t]) => {
                let v = self.expr(t)?;
                let detail = match &v { Op::Fixed(Fixed::Str(s)) => s.to_string(), _ => String::new() };
                let site = self.site("text", detail, site)?;
                say(Say::Text(site), vec![v])
            }
            ("svg", [d, w, h]) => {
                let d = name_of(bare(d)).and_then(|n| self.drawings.get(&n).copied()).ok_or("no such drawing")?;
                say(Say::Svg(d), vec![self.expr(w)?, self.expr(h)?])
            }
            ("on", [k, h]) => {
                let Expr::Path(k) = k else { return unknown("event", m) };
                let k = match last(&k.path).as_str() {
                    "Change" => On::Change, "KeyDown" => On::KeyDown, "KeyUp" => On::KeyUp, "Submit" => On::Submit, "Focus" => On::Focus, "Blur" => On::Blur, "ContextMenu" => On::ContextMenu,
                    "DoubleClick" => On::DoubleClick, "MouseDown" => On::MouseDown, "MouseUp" => On::MouseUp, "MouseMove" => On::MouseMove, "MouseEnter" => On::MouseEnter, "MouseLeave" => On::MouseLeave,
                    "Scroll" => On::Scroll,
                    _ => return unknown("event", m),
                };
                say(Say::On(k), vec![self.expr(h)?])
            }
            ("keyed", [site, k, f]) => {
                let site = self.site("item", String::new(), site)?;
                let k = self.boxed(k)?;
                Ok(Some(Op::Keyed(site, k, self.inside(f)?)))
            }
            ("component", [site, f]) => {
                let what = match f { Expr::Closure(c) => match &*c.body { Expr::Call(c) => name_of(&c.func), _ => None }, _ => None };
                let what = what.ok_or("no component")?;
                let site = self.site("component", plain_name(&what).map_or(what.clone(), |p| p.1.into()), site)?;
                self.trace.sites.last_mut().unwrap().0.more = format!("{:x}", self.effect);
                Ok(Some(Op::Component(site, self.inside(f)?)))
            }
            ("hook", [site, f]) => {
                let what = match f { Expr::Closure(c) => match &*c.body { Expr::Call(c) => name_of(&c.func), _ => None }, _ => None };
                let what = what.ok_or("no hook")?;
                let site = self.site("hook", plain_name(&what).map_or(what.clone(), |p| p.1.into()), site)?;
                self.trace.sites.last_mut().unwrap().0.more = format!("{:x}", self.effect);
                Ok(Some(Op::Hook(site, self.inside(f)?)))
            }
            ("provide", [id, val, f]) => {
                let id = <u32 as Read>::read(id, &none)?;
                Ok(Some(Op::Provide(id, self.boxed(val)?, self.inside(f)?)))
            }
            ("context", [id]) => {
                let id = <u32 as Read>::read(id, &none)?;
                Ok(Some(Op::Context(id)))
            }
            ("use_effect", [_, deps, f]) => {
                let mark = Mark { kind: "effect".into(), detail: format!("{:x}", self.effect), more: String::new() };
                let (hook, version) = (self.hook(mark), self.effect);
                let deps = self.boxed(deps)?;
                Ok(Some(Op::Effect(hook, version, deps, self.boxed(f)?)))
            }
            ("use_memo", [_, deps, f]) => {
                let Some(syn::GenericArgument::Type(ty)) = m.turbofish.as_ref().and_then(|t| t.args.first()) else { return unknown("useMemo", m) };
                let Expr::Closure(c) = f else { return unknown("useMemo", m) };
                let (mut text, mut uses) = (String::new(), HashSet::new());
                self.sum(c.body.to_token_stream(), &mut text, &mut uses);
                let version = self.hash_with_uses(&text, uses);
                let mark = Mark { kind: "memo".into(), detail: format!("{:x}:{}", version, self.shapes.text(ty, &mut Vec::new())), more: String::new() };
                let hook = self.hook(mark);
                let deps = self.boxed(deps)?;
                let body = self.boxed(&c.body)?;
                Ok(Some(Op::Memo(hook, version, deps, body)))
            }
            _ => {
                let s = match n {
                    "on_click" => Say::Click, "label" => Say::Label, "value" => Say::Value, "default_value" => Say::DefaultValue, "placeholder" => Say::Placeholder, "password" => Say::Password,
                    "read_only" => Say::ReadOnly, "id" => Say::Id, "html_for" => Say::HtmlFor, "name" => Say::Name, "radio_value" => Say::RadioValue,
                    "min" => Say::Min, "max" => Say::Max, "step" => Say::Step, "range_value" => Say::RangeValue, "default_range_value" => Say::DefaultRangeValue,
                    "max_length" => Say::MaxLength, "rows" => Say::Rows, "auto_focus" => Say::AutoFocus, "checked" => Say::Checked, "default_checked" => Say::DefaultChecked, "disabled" => Say::Disabled,
                    "live" => Say::Live, "tab_index" => Say::TabIndex, "mark" => Say::Mark, "style" => Say::Style, "trace" => Say::Trace, "say" => Say::Role, "window_button" => Say::WindowButton, "plain_button" => Say::PlainButton, "image" => Say::Image, "on_load" => Say::OnLoad, "on_fail" => Say::OnFail, "check_keys" => Say::CheckKeys, "list_rows" => Say::ListRows,
                    _ => return Ok(None),
                };
                let v: Vec<Op> = a.iter().map(|e| self.expr(e)).collect::<R<_>>()?;
                // The element was opened just before, and has nothing inside yet.
                if let (false, Some(m)) = (v.is_empty(), self.trace.sites.last_mut()) {
                    m.0.more.push_str(&format!("{n} {:x} ", self.effect));
                }
                say(s, v)
            }
        }
    }

    /// Methods of the store.
    fn act(&mut self, n: &str, a: &[&Expr], m: &syn::ExprMethodCall) -> R<Op> {
        let what = match n {
            "set" => Do::Set, "update" => Do::Update, "dispatch" => Do::Dispatch, "timer" => Do::Timer, "clear_timer" => Do::ClearTimer, "cancel" => Do::Cancel, "console" => Do::Console, "show_menu" => Do::Menu, "set_theme" => Do::Theme, "ask_window" => Do::AskWindow, "window_is" => Do::WindowIs,
            "read_text" => Do::ReadText, "write_text" => Do::WriteText, "save_data" => Do::SaveData, "delete_file" => Do::DeleteFile, "list_files" => Do::ListFiles,
            "open_file" => Do::OpenFile, "open_files" => Do::OpenFiles, "open_folder" => Do::OpenFolder, "list_folder" => Do::ListFolder, "read_folder_file" => Do::ReadFolderFile, "save_file" => Do::SaveFile, "save_file_as" => Do::SaveFileAs, "fetch_text" => Do::FetchText,
            "open_image" => Do::OpenImage, "keep_image" => Do::KeepImage, "check_update" => Do::CheckUpdate, "install_update" => Do::InstallUpdate,
            "read_clipboard" => Do::ReadClipboard, "write_clipboard" => Do::WriteClipboard, "open_url" => Do::OpenUrl,
            "load_data" | "fetch_json" => {
                let Some(syn::GenericArgument::Type(t)) = m.turbofish.as_ref().and_then(|t| t.args.first()) else { return unknown("type", m) };
                let t = ask(self.shapes.json(t)?);
                if n == "load_data" { Do::Load(t) } else { Do::FetchJson(t) }
            }
            // Only what happens when it cannot be done, because here it never can.
            "start_task" => return Ok(Op::Do(Do::StartTask, vec![self.expr(a[a.len() - 1])?])),
            _ => return unknown("method", m),
        };
        Ok(Op::Do(what, a.iter().map(|e| self.expr(e)).collect::<R<_>>()?))
    }
}

/// Things of the runtime that generated code fills in.
fn plain(names: &[&'static str]) -> &'static Shape {
    static ALL: std::sync::Mutex<Vec<&'static Shape>> = std::sync::Mutex::new(Vec::new());
    let mut all = ALL.lock().unwrap();
    all.iter().find(|s| s.names == names).copied().unwrap_or_else(|| {
        let s: &'static Shape = Box::leak(Box::new(Shape { fields: names.iter().map(|n| symbol(n)).collect(), names: names.to_vec(), types: Default::default(), union: None }));
        all.push(s);
        s
    })
}

/// Reads a whole generated file.
pub fn lower(file: &syn::File, class_names: &'static [(&'static str, u16)], drawings: HashMap<String, u32>, unions: &HashMap<usize, UnionInfo>) -> R<Lowered> {
    let mut structs = HashMap::new();
    let (mut json_names, mut left_out) = (HashMap::new(), HashSet::new());
    let mut functions: Vec<&syn::ItemFn> = Vec::new();
    for i in &file.items {
        match i {
            Item::Struct(s) if matches!(s.fields, syn::Fields::Named(_)) => {
                if let Some(n) = type_number(&s.ident.to_string()) {
                    structs.insert(n, s);
                }
            }
            Item::Fn(f) => {
                let n = f.sig.ident.to_string();
                if matches!(plain_name(&n), Some(('k' | 'c' | 'f', _))) {
                    functions.push(f);
                }
            }
            // `w.field(&mut first, "name", &self.f_name)` tells what a field is called in JSON.
            Item::Impl(i) => {
                let Type::Path(p) = &*i.self_ty else { continue };
                let Some(n) = number_after(&last(&p.path), 'T') else { continue };
                fields_of(i.to_token_stream(), &mut |name, field, out| {
                    if out {
                        left_out.insert((n, field.clone()));
                    }
                    json_names.insert((n, field), name);
                });
            }
            _ => {}
        }
    }
    let known: HashMap<String, u32> = functions.iter().enumerate().map(|(i, f)| (f.sig.ident.to_string(), i as u32)).collect();
    let mut r = Reader {
        shapes: Shapes { structs, left_out, json_names, unions, made: HashMap::new() }, known, drawings, class_names, scopes: Vec::new(), codes: Vec::new(), trace: Trace::default(), own: HashMap::new(), effect: 0, sites: 0, hooks: 0, outside: Vec::new(),
    };
    for f in &functions {
        let (mut text, mut uses) = (String::new(), HashSet::new());
        r.sum(f.sig.inputs.to_token_stream(), &mut text, &mut uses);
        r.sum(f.block.to_token_stream(), &mut text, &mut uses);
        r.own.insert(f.sig.ident.to_string(), (hash(&text), uses));
    }
    let mut out = Lowered { program: Program::default(), traces: Vec::new() };
    let mut seen: HashMap<String, usize> = HashMap::new();
    for f in &functions {
        let name = f.sig.ident.to_string();
        let (kind, plain) = plain_name(&name).unwrap();
        let mut key = format!("{kind} {plain}");
        // Two files may each have a function of this name.
        let n = seen.entry(key.clone()).or_default();
        *n += 1;
        key += &format!(" {n}");
        r.trace = Trace { name: key, hash: r.hash_with_uses("", HashSet::from([name.clone()])), ..Default::default() };
        let args = Reader::arguments(f.sig.inputs.iter().filter_map(|a| match a { FnArg::Typed(t) => Some((&*t.pat, Some(&*t.ty))), _ => None }))?;
        // A constant is worked out once, and the lines around it see to that in a program that is built.
        let once = f.block.stmts.iter().find_map(|s| match s {
            Stmt::Local(l) if f.block.stmts.len() > 1 && kind == 'k' => match &l.pat { Pat::Type(t) if matches!(&*t.pat, Pat::Ident(i) if i.ident == "v") => l.init.as_ref().map(|i| &*i.expr), _ => None },
            _ => None,
        });
        let code = r.closure(args, &|r| match once { Some(e) => r.expr(e), None => r.block(&f.block) }).map_err(|e| format!("{name}: {e}"))?;
        r.trace.once = once.is_some();
        // From the front, so that each only hears of the next one.
        for i in 1..r.trace.sites.len() {
            let next = r.trace.sites[i].0.clone();
            let this = &mut r.trace.sites[i - 1].0;
            if this.kind != "text" && this.kind != "component" && this.kind != "hook" {
                this.more += &(next.detail + &next.more);
            }
        }
        out.traces.push(std::mem::take(&mut r.trace));
        out.program.known.push(Known { code, once: once.is_some(), gone: Vec::new() });
    }
    out.program.codes = r.codes;
    out.program.sites = (0..r.sites).collect();
    out.program.hooks = vec![0; r.hooks as usize];
    // `root: c6_App`
    let app = file.items.iter().find_map(|i| match i { Item::Static(s) if s.ident == "APP" => Some(&*s.expr), _ => None });
    let Some(Expr::Struct(app)) = app else { return Err("no APP".into()) };
    let root = app.fields.iter().find(|f| matches!(&f.member, Member::Named(n) if n == "root")).and_then(|f| name_of(&f.expr)).ok_or("no root")?;
    out.program.root = *r.known.get(&root).ok_or("no root")?;
    Ok(out)
}

fn fields_of(t: TokenStream, found: &mut dyn FnMut(String, String, bool)) {
    let v: Vec<TokenTree> = t.into_iter().collect();
    for (i, x) in v.iter().enumerate() {
        let TokenTree::Group(g) = x else { continue };
        let writes = match i.checked_sub(1).map(|i| &v[i]) { Some(TokenTree::Ident(n)) if n == "field" => Some(false), Some(TokenTree::Ident(n)) if n == "field_if" => Some(true), _ => None };
        if let Some(left_out) = writes {
            let a: Vec<TokenTree> = g.stream().into_iter().collect();
            let name = a.iter().find_map(|x| match x { TokenTree::Literal(l) => syn::parse_str::<syn::LitStr>(&l.to_string()).ok().map(|l| l.value()), _ => None });
            if let (Some(n), Some(TokenTree::Ident(f))) = (name, a.last()) {
                found(n, f.to_string(), left_out);
            }
        } else {
            fields_of(g.stream(), found);
        }
    }
}
