//! `async` and `await`. A function that waits is cut at every `await`: what comes after it becomes a
//! closure that runs once the answer is there. A loop that waits becomes a closure for one round, which
//! the round before starts.
use crate::flow::Around;
use crate::types::Ty;
use crate::ui::{contains_return, Body, Compiler, FnLike, Ret, Sig, R};
use oxc_ast::ast::*;
use oxc_span::{GetSpan, Span};
use std::collections::HashMap;

/// What belongs to the `async` function being compiled.
#[derive(Clone)]
pub struct Task {
    /// The `Later` it gives back, by its name in Rust.
    out: String,
    /// Who hears of what goes wrong here, and who does when nothing here catches it.
    fail: String,
    outermost: String,
    /// The same without any `finally`.
    top: String,
    /// Each `finally` around this place.
    finals: Vec<String>,
    /// Values of the `await`s that have been waited for, by where they are written.
    awaited: HashMap<u32, (String, Ty)>,
    /// Something can go wrong that this function does not catch.
    fails: Option<Span>,
}

/// Where the end of the function is, until it is known what the function gives back.
const END: &str = "\u{1}";

/// Looks for `await` in the order things are worked out in.
#[derive(Default)]
struct Look<'b, 'a> {
    found: Vec<&'b AwaitExpression<'a>>,
    /// Something was called before, whose effect would now come too late.
    called: Option<Span>,
    /// Inside of something that only happens under a condition.
    maybe: u32,
    bad: Option<(Span, &'static str)>,
    /// Names used so far, and those used before an `await`, which may have changed when it is over.
    read: Vec<&'b str>,
    before: Vec<(Span, &'b str)>,
    /// Names that get a new value.
    set: Vec<&'b str>,
}
impl<'b, 'a> Look<'b, 'a> {
    fn at(&mut self, e: &'b Expression<'a>) {
        match e {
            Expression::ParenthesizedExpression(p) => self.at(&p.expression),
            Expression::Identifier(i) => self.read.push(i.name.as_str()),
            Expression::ComputedMemberExpression(m) => {
                self.at(&m.object);
                self.at(&m.expression);
            }
            Expression::TemplateLiteral(t) => t.expressions.iter().for_each(|x| self.at(x)),
            Expression::UnaryExpression(u) => self.at(&u.argument),
            Expression::BinaryExpression(b) => {
                self.at(&b.left);
                self.at(&b.right);
            }
            Expression::LogicalExpression(l) => {
                self.at(&l.left);
                self.perhaps(|s| s.at(&l.right));
            }
            Expression::ConditionalExpression(c) => {
                self.at(&c.test);
                self.perhaps(|s| {
                    s.at(&c.consequent);
                    s.at(&c.alternate);
                });
            }
            Expression::StaticMemberExpression(m) => {
                self.at(&m.object);
                if m.property.name == "current" {
                    self.called.get_or_insert(m.span);
                }
            }
            Expression::CallExpression(c) => {
                if let Expression::StaticMemberExpression(m) = &c.callee {
                    self.at(&m.object);
                }
                c.arguments.iter().filter_map(|a| a.as_expression()).for_each(|a| self.at(a));
                if !harmless(c) {
                    self.called.get_or_insert(c.span);
                }
            }
            Expression::NewExpression(c) => {
                c.arguments.iter().filter_map(|a| a.as_expression()).for_each(|a| self.at(a));
                self.called.get_or_insert(c.span);
            }
            Expression::ArrayExpression(a) => {
                for x in &a.elements {
                    match x {
                        ArrayExpressionElement::SpreadElement(s) => self.at(&s.argument),
                        x => {
                            if let Some(x) = x.as_expression() {
                                self.at(x);
                            }
                        }
                    }
                }
            }
            Expression::ObjectExpression(o) => {
                for p in &o.properties {
                    match p {
                        ObjectPropertyKind::ObjectProperty(p) => self.at(&p.value),
                        ObjectPropertyKind::SpreadProperty(s) => self.at(&s.argument),
                    }
                }
            }
            Expression::AssignmentExpression(a) => {
                // `n += await f()` reads `n` first.
                if let (false, AssignmentTarget::AssignmentTargetIdentifier(i)) = (a.operator == AssignmentOperator::Assign, &a.left) {
                    self.read.push(i.name.as_str());
                }
                self.at(&a.right);
                if let AssignmentTarget::AssignmentTargetIdentifier(i) = &a.left {
                    self.set.push(i.name.as_str());
                }
            }
            Expression::ChainExpression(c) => {
                if let ChainElement::CallExpression(c) = &c.expression {
                    c.arguments.iter().filter_map(|a| a.as_expression()).for_each(|a| self.at(a));
                }
            }
            Expression::TSAsExpression(x) => self.at(&x.expression),
            Expression::TSNonNullExpression(x) => self.at(&x.expression),
            Expression::AwaitExpression(a) => {
                if self.maybe > 0 {
                    self.bad.get_or_insert((a.span, "await in a ? : or && condition does not work yet"));
                }
                if self.called.is_some() {
                    self.bad.get_or_insert((a.span, "Another function is called before await on the same line"));
                }
                let n = self.read.len();
                self.at(&a.argument);
                self.read.truncate(n);
                self.before.extend(self.read.iter().map(|r| (a.span, *r)));
                // What the argument calls comes before this one by itself.
                self.called = None;
                self.found.push(a);
            }
            _ => {}
        }
    }
    fn perhaps(&mut self, f: impl FnOnce(&mut Self)) {
        self.maybe += 1;
        f(self);
        self.maybe -= 1;
    }
}
/// Calls that change nothing, so that it does not matter when they happen.
fn harmless(c: &CallExpression) -> bool {
    match &c.callee {
        Expression::Identifier(i) => matches!(i.name.as_str(), "String" | "Number" | "isNaN" | "encodeURIComponent"),
        Expression::StaticMemberExpression(m) => {
            matches!(&m.object, Expression::Identifier(i) if i.name == "Math") || matches!(m.property.name.as_str(), "trim" | "toFixed" | "toUpperCase" | "toLowerCase" | "includes" | "startsWith" | "endsWith" | "slice" | "join" | "concat" | "split" | "replace" | "replaceAll" | "indexOf" | "substring" | "charAt" | "at" | "padStart" | "padEnd" | "repeat" | "trimStart" | "trimEnd")
        }
        _ => false,
    }
}

fn exprs<'b, 'a>(s: &'b Statement<'a>) -> Vec<&'b Expression<'a>> {
    match s {
        Statement::ExpressionStatement(e) => vec![&e.expression],
        Statement::ReturnStatement(r) => r.argument.iter().collect(),
        Statement::ThrowStatement(t) => vec![&t.argument],
        Statement::IfStatement(i) => vec![&i.test],
        Statement::SwitchStatement(s) => vec![&s.discriminant],
        Statement::ForOfStatement(f) => vec![&f.right],
        Statement::ForInStatement(f) => vec![&f.right],
        Statement::VariableDeclaration(v) => v.declarations.iter().filter_map(|d| d.init.as_ref()).collect(),
        _ => Vec::new(),
    }
}
fn look<'b, 'a>(e: impl IntoIterator<Item = &'b Expression<'a>>) -> Look<'b, 'a> {
    let mut l = Look::default();
    e.into_iter().for_each(|e| l.at(e));
    l
}
/// Whether the function has to be cut somewhere in this statement.
fn waits(s: &Statement) -> bool {
    match s {
        Statement::TryStatement(_) => true,
        Statement::BlockStatement(b) => b.body.iter().any(waits),
        Statement::IfStatement(i) if waits(&i.consequent) || i.alternate.as_ref().is_some_and(waits) => true,
        Statement::SwitchStatement(x) if x.cases.iter().any(|c| c.consequent.iter().any(waits)) => true,
        Statement::ForOfStatement(f) if waits(&f.body) => true,
        Statement::ForInStatement(f) if waits(&f.body) => true,
        Statement::WhileStatement(w) => waits(&w.body) || finds(&w.test),
        Statement::DoWhileStatement(w) => waits(&w.body) || finds(&w.test),
        Statement::ForStatement(f) => waits(&f.body) || for_parts(f).into_iter().any(finds),
        s => !look(exprs(s)).found.is_empty(),
    }
}
/// Every name that gets a new value somewhere in this statement.
fn sets<'b>(s: &'b Statement, out: &mut Vec<&'b str>) {
    out.extend(look(exprs(s)).set);
    let mut all = |b: &'b [Statement]| b.iter().for_each(|s| sets(s, out));
    match s {
        Statement::BlockStatement(b) => all(&b.body),
        Statement::IfStatement(i) => {
            all(std::slice::from_ref(&i.consequent));
            all(i.alternate.as_slice());
        }
        Statement::SwitchStatement(x) => x.cases.iter().for_each(|c| all(&c.consequent)),
        Statement::ForOfStatement(f) => all(std::slice::from_ref(&f.body)),
        Statement::ForInStatement(f) => all(std::slice::from_ref(&f.body)),
        Statement::TryStatement(t) => {
            all(&t.block.body);
            all(t.handler.as_ref().map_or(&[], |h| &h.body.body));
            all(t.finalizer.as_ref().map_or(&[], |f| &f.body));
        }
        Statement::WhileStatement(w) => {
            all(std::slice::from_ref(&w.body));
            out.extend(look([&w.test]).set);
        }
        Statement::DoWhileStatement(w) => {
            all(std::slice::from_ref(&w.body));
            out.extend(look([&w.test]).set);
        }
        Statement::ForStatement(f) => {
            all(std::slice::from_ref(&f.body));
            out.extend(look(for_parts(f)).set);
        }
        _ => {}
    }
}
fn finds(e: &Expression) -> bool {
    !look([e]).found.is_empty()
}
fn for_parts<'b, 'a>(f: &'b ForStatement<'a>) -> Vec<&'b Expression<'a>> {
    let mut v: Vec<_> = f.test.iter().collect();
    match &f.update {
        Some(Expression::SequenceExpression(s)) => v.extend(&s.expressions),
        u => v.extend(u),
    }
    match &f.init {
        Some(ForStatementInit::VariableDeclaration(d)) => v.extend(d.declarations.iter().filter_map(|d| d.init.as_ref())),
        Some(x) => v.push(x.to_expression()),
        None => {}
    }
    v
}
/// Leaves a loop or a round of it for `to`.
pub fn go_back(c: &mut Compiler, to: Option<String>, outside: usize) -> R<String> {
    let f = c.task().finals[outside..].to_vec();
    let finals: String = f.iter().rev().map(|f| format!("    {}(st);\n", c.seen(f))).collect();
    Ok(finals + &c.go_on(to.as_deref()) + "    return;\n")
}
fn body_of<'b, 'a>(s: &'b Statement<'a>) -> &'b [Statement<'a>] {
    match s { Statement::BlockStatement(b) => &b.body, s => std::slice::from_ref(s) }
}

impl<'a> Compiler<'a> {
    /// A name that no source can have, so that closures keep it like any other.
    pub fn hidden(&mut self, what: &str, ty: Ty) -> String {
        let rust = format!("v{}_{what}", self.next());
        let l = crate::ui::Local { rust: rust.clone(), ty, depth: self.frame.captures.len(), cell: false, late: false, drawn: false, deep: self.frame.deep, tag: None };
        self.frame.scopes.last_mut().unwrap().insert(format!("\0{rust}"), l);
        rust
    }
    /// Forgets what is known about everything that gets a new value in `code`, which runs before this but is compiled after it.
    fn doubt(&mut self, code: &[&'a Statement<'a>]) {
        let mut names = Vec::new();
        code.iter().for_each(|s| sets(s, &mut names));
        self.unsure(&names);
    }
    /// Uses such a name here.
    pub fn seen(&mut self, name: &str) -> String {
        self.local(&format!("\0{name}"));
        name.to_string()
    }
    /// The same for a name from the source, by what it is called in Rust.
    fn keep(&mut self, rust: &str) {
        let l = self.frame.scopes.iter().flat_map(|s| s.values()).find(|l| l.rust == rust).unwrap().clone();
        for c in self.frame.captures.iter_mut().skip(l.depth) {
            c.insert(l.rust.clone(), l.ty.clone());
        }
    }
    /// Code that runs later but still belongs to this function. Returns the clones it needs first.
    fn after<T>(&mut self, f: impl FnOnce(&mut Self) -> R<T>) -> R<(String, T)> {
        self.frame.captures.push(Default::default());
        let r = self.later(|c| c.scoped(f));
        let owned = self.frame.captures.pop().unwrap();
        Ok((owned.keys().map(|v| format!("let {v} = {v}.clone(); ")).collect(), r?))
    }
    fn task(&mut self) -> &mut Task {
        self.frame.task.as_mut().unwrap()
    }

    /// `T { code, message, status, body }` out of what the runtime tells.
    pub fn error_from(&mut self, code: &str, message: &str, status: &str, body: &str) -> String {
        let t = self.error_type();
        format!("{} {{ f_code: {code}, f_message: {message}, f_status: {status}, f_body: {body} }}", self.rust(&t))
    }

    /// The body of an `async` function: code for the `Later` it gives back, and its type.
    pub fn async_body(&mut self, f: FnLike<'a>) -> R<(String, Ty)> {
        let head = Span::new(f.span.start, f.span.start + 5);
        if self.frame.drawing {
            return self.fail_hint(head, "An async function cannot be used while rendering", "Call it in useEffect or in a button");
        }
        let (mode, alone) = match &self.frame.ret {
            Ret::Want(Ty::Promise(t)) => (Ret::Want((**t).clone()), false),
            Ret::Want(Ty::Void) if f.ret.is_none() => (Ret::Infer(None), true),
            Ret::Want(t) => {
                let s = self.show(&t.clone());
                return self.fail_hint(f.ret.map_or(head, |r| r.span), format!("An async function always returns a Promise, but the type here is {s}"), format!("Write the type as Promise<{s}>"));
            }
            _ => (Ret::Infer(None), false),
        };
        let was = (std::mem::replace(&mut self.frame.ret, mode), std::mem::replace(&mut self.frame.st, "st"), self.frame.task.take());
        let r = self.scoped(|c| {
            let out = c.hidden("out", Ty::Str);
            let fail = c.hidden("fail", Ty::Str);
            c.frame.task = Some(Task { out: out.clone(), fail: fail.clone(), outermost: fail.clone(), top: fail.clone(), finals: Vec::new(), awaited: HashMap::new(), fails: None });
            let code = c.scoped(|c| match f.body {
                Body::Block(s) => c.steps(s, None),
                Body::Expr(x) => c.whole(x),
            })?;
            Ok((out, fail, code))
        });
        let task = self.frame.task.take();
        let ret = match std::mem::replace(&mut self.frame.ret, was.0) { Ret::Want(t) => t, Ret::Infer(t) => t.unwrap_or(Ty::Void), _ => unreachable!() };
        (self.frame.st, self.frame.task) = (was.1, was.2);
        let (out, fail, code) = r?;
        if let (Body::Block(s), true) = (f.body, ret != Ty::Void) {
            if !self.returns_all(s) {
                return self.fail(head, format!("This function must return {} on every path", self.show(&ret)));
            }
        }
        let fails = task.and_then(|t| t.fails);
        if let (true, Some(at)) = (alone, fails) {
            self.warn(at, "If this step fails, people using the app will not know", Some("Wrap it in try { ... } catch (e) { ... } and show e.message"));
        }
        self.risky = fails.is_some();
        let end = if ret == Ty::Void { format!("{out}.resolve(st, ());") } else { "unreachable!();".into() };
        let code = code.replace(END, &end);
        let (rt, st) = (self.rust(&ret), self.frame.st);
        let code = format!("{{ let {out}: Later<{rt}> = Later::new(); let {fail}: OnTrouble = {{ let l = {out}.clone(); Rc::new(move |st: &mut Store, e: Trouble| l.reject(st, e)) }}; (|st: &mut Store| {{\n{code}}})({st}); {out} }}");
        if alone {
            return Ok((format!("let _ = {code};\n"), Ty::Void));
        }
        Ok((code, Ty::Promise(std::rc::Rc::new(ret))))
    }

    /// `async () => value`
    fn whole(&mut self, x: &'a Expression<'a>) -> R<String> {
        let l = look([x]);
        self.good_places(&l)?;
        self.wait_for(&l.found, &mut |c| {
            // Its value may be nothing at all.
            let (code, t) = c.expr(x, match &c.frame.ret { Ret::Want(t) if *t != Ty::Void => Some(t.clone()), _ => None }.as_ref())?;
            c.give_back(code, t, x.span())
        })
    }

    fn good_places(&mut self, l: &Look) -> R<()> {
        match l.bad {
            Some((s, m)) => self.fail_hint(s, m, "Put the await in a const of its own first, such as const data = await load(). For a condition, use if"),
            None => match l.before.iter().find(|(_, n)| self.local(n).is_some_and(|l| l.cell)) {
                Some((s, n)) => self.fail_hint(*s, format!("{n} is read before await on the same line, so it may be an old value once the wait is over"), "Put the await in a const of its own first, such as const more = await load(), and use it on the next line"),
                None => Ok(()),
            },
        }
    }

    /// Statements one after the other. `then` runs when the last of them has ended; without it, that is
    /// the end of the function.
    fn steps(&mut self, s: &'a [Statement<'a>], then: Option<&str>) -> R<String> {
        let (mut out, mut ok) = (String::new(), true);
        for (i, x) in s.iter().enumerate() {
            if waits(x) {
                let code = self.step(x, &s[i + 1..], then)?;
                return if ok { Ok(out + &code) } else { Err(()) };
            }
            match self.statement(x) {
                Ok(c) => out += &c,
                Err(()) if matches!(x, Statement::VariableDeclaration(_)) => return Err(()),
                Err(()) => ok = false,
            }
        }
        if !ok {
            return Err(());
        }
        if !self.returns_all(s) {
            out += &self.go_on(then);
        }
        Ok(out)
    }
    fn go_on(&mut self, then: Option<&str>) -> String {
        match then {
            Some(k) => format!("    {}(st);\n", self.seen(k)),
            None => {
                let out = self.task().out.clone();
                self.seen(&out);
                format!("    {END}\n")
            }
        }
    }
    /// What comes after a statement with more than one way through it, as a closure for all of them. `ways` are
    /// those that lead there. They are compiled later, so what they change is looked up here.
    fn join(&mut self, ways: &[&'a Statement<'a>], rest: &'a [Statement<'a>], then: Option<&str>) -> R<(String, Option<String>)> {
        if rest.is_empty() {
            return Ok((String::new(), then.map(String::from)));
        }
        let (clones, code) = self.after(|c| {
            c.doubt(ways);
            c.steps(rest, then)
        })?;
        let k = self.hidden("next", Ty::Str);
        Ok((format!("    let {k}: Task = {{ {clones}Rc::new(move |st: &mut Store| {{\n{code}}}) }};\n"), Some(k)))
    }

    fn step(&mut self, x: &'a Statement<'a>, rest: &'a [Statement<'a>], then: Option<&str>) -> R<String> {
        let l = look(exprs(x));
        self.good_places(&l)?;
        match x {
            Statement::BlockStatement(b) => {
                let (code, k) = self.join(&[x], rest, then)?;
                let inside = self.scoped(|c| c.steps(&b.body, k.as_deref()))?;
                Ok(format!("{code}    {{\n{inside}    }}\n"))
            }
            Statement::IfStatement(i) => self.wait_for(&l.found, &mut |c| {
                let test = c.condition(&i.test)?;
                let (yes, no) = c.proves(&i.test);
                // If one way ends here, what follows knows that it came the other way.
                let mut ways: Vec<_> = std::iter::once(&i.consequent).chain(&i.alternate).collect();
                let after = if c.returns_all(std::slice::from_ref(&i.consequent)) {
                    ways.remove(0);
                    no.clone()
                } else if i.alternate.as_ref().is_some_and(|e| c.returns_all(std::slice::from_ref(e))) {
                    ways.pop();
                    yes.clone()
                } else {
                    Vec::new()
                };
                let (code, k) = c.with(after, |c| c.join(&ways, rest, then))?;
                let a = c.with(yes, |c| c.scoped(|c| c.steps(body_of(&i.consequent), k.as_deref())))?;
                let b = match &i.alternate { Some(e) => c.with(no, |c| c.scoped(|c| c.steps(body_of(e), k.as_deref())))?, None => c.go_on(k.as_deref()) };
                Ok(format!("{code}    if {test} {{\n{a}    }} else {{\n{b}    }}\n"))
            }),
            Statement::TryStatement(t) => {
                let (code, k) = self.join(&[x], rest, then)?;
                self.try_(t, x, code, k)
            }
            Statement::SwitchStatement(s) => self.wait_for(&l.found, &mut |c| {
                let (code, k) = c.join(&[x], rest, then)?;
                let around = Around::Later { again: None, done: k.clone(), finals: c.task().finals.len() };
                let cases = c.cases(s, &mut |c, b| {
                    c.frame.loops.push(around.clone());
                    let r = c.steps(b, k.as_deref());
                    c.frame.loops.pop();
                    r
                })?;
                // No case at all is one more way through (unless every union variant was handled).
                let cases = if s.cases.iter().any(|c| c.test.is_none()) || c.switch_exhaustive(s) { cases } else { cases.strip_suffix("{\n    }\n").unwrap().to_string() + &format!("{{\n{}    }}\n", c.go_on(k.as_deref())) };
                Ok(format!("{code}    {{ {cases}    }}\n"))
            }),
            Statement::ForOfStatement(f) => self.wait_for(&l.found, &mut |c| {
                let (code, k) = c.join(&[x], rest, then)?;
                let e = c.each(f)?;
                let (list, at) = (c.hidden("list", Ty::Str), c.hidden("at", Ty::Str));
                let round = c.rounds(k.as_deref(), &mut |c, again| {
                    let (l, a) = (c.seen(&list), c.seen(&at));
                    let names = c.each_names(&e, "x", if e.walk.is_some() { "k" } else { "i" })?;
                    let inside = c.steps(body_of(&f.body), Some(again))?;
                    if let Some(read) = e.walk {
                        let key_bind = if e.index.is_some() { format!("let k = {l}.key_at(i); ") } else { String::new() };
                        return Ok(format!("    let i = {l}.after({a}.get());\n    {a}.put(i);\n    if i >= 0f64 {{ {key_bind}let x = {l}.{read}(i);\n{names}    let {again}: Task = Rc::new(move |st: &mut Store| turn.go(st));\n{inside}    }} else {{\n{}    }}\n", c.go_on(k.as_deref())));
                    }
                    Ok(format!("    let i = {a}.get();\n    match item_at(&{l}, i) {{ Some(x) => {{ {a}.put((i + 1f64));\n{names}    let {again}: Task = Rc::new(move |st: &mut Store| turn.go(st));\n{inside}    }} None => {{\n{}    }} }}\n", c.go_on(k.as_deref())))
                })?;
                Ok(format!("{code}    {{ let {list} = {}; let {at} = Ref::new({});\n{round}    }}\n", e.list, if e.walk.is_some() { "-1f64" } else { "0f64" }))
            }),
            Statement::ForInStatement(f) => self.wait_for(&l.found, &mut |c| {
                let (code, k) = c.join(&[x], rest, then)?;
                let e = c.each_in(f)?;
                let (list, at) = (c.hidden("list", Ty::Str), c.hidden("at", Ty::Str));
                let round = c.rounds(k.as_deref(), &mut |c, again| {
                    let (l, a) = (c.seen(&list), c.seen(&at));
                    let names = c.each_names(&e, "x", "i")?;
                    let inside = c.steps(body_of(&f.body), Some(again))?;
                    Ok(format!("    let i = {a}.get();\n    match item_at(&{l}, i) {{ Some(x) => {{ {a}.put((i + 1f64));\n{names}    let {again}: Task = Rc::new(move |st: &mut Store| turn.go(st));\n{inside}    }} None => {{\n{}    }} }}\n", c.go_on(k.as_deref())))
                })?;
                Ok(format!("{code}    {{ let {list} = {}; let {at} = Ref::new(0f64);\n{round}    }}\n", e.list))
            }),
            Statement::WhileStatement(w) => {
                let (code, k) = self.join(&[x], rest, then)?;
                let l = look([&w.test]);
                self.good_places(&l)?;
                let round = self.rounds(k.as_deref(), &mut |c, again| {
                    let inside = c.wait_for(&l.found, &mut |c| c.round(Some(&w.test), true, &w.body, again, k.as_deref()))?;
                    Ok(format!("    let {again}: Task = Rc::new(move |st: &mut Store| turn.go(st));\n{inside}"))
                })?;
                Ok(code + &round)
            }
            Statement::DoWhileStatement(w) => {
                self.no_wait(&[&w.test])?;
                let (code, k) = self.join(&[x], rest, then)?;
                let first = self.hidden("first", Ty::Str);
                let round = self.rounds(k.as_deref(), &mut |c, again| {
                    let f = c.seen(&first);
                    let inside = c.round(Some(&w.test), false, &w.body, again, k.as_deref())?;
                    let inside = inside.replacen("if ", &format!("if {f}.get() || "), 1);
                    Ok(format!("    let {again}: Task = {{ let {f} = {f}.clone(); Rc::new(move |st: &mut Store| {{ {f}.put(false); turn.go(st) }}) }};\n{inside}"))
                })?;
                Ok(format!("{code}    {{ let {first} = Ref::new(true);\n{round}    }}\n"))
            }
            Statement::ForStatement(f) => {
                self.no_wait(&for_parts(f))?;
                let (code, k) = self.join(&[x], rest, then)?;
                self.scoped(|c| {
                    let (start, names) = c.for_start(f)?;
                    let first = c.hidden("first", Ty::Str);
                    let round = c.rounds(k.as_deref(), &mut |c, again| {
                        let s = c.seen(&first);
                        // Each round has names of its own, and hands their values on to the next.
                        let (mut own, mut hand, mut kept) = (String::new(), String::new(), format!("let {s} = {s}.clone(); "));
                        for (i, n) in names.iter().enumerate() {
                            c.keep(n);
                            own += &format!("let m{i} = {n}.clone(); let {n} = Ref::new(m{i}.get()); ");
                            hand += &format!("m{i}.put({n}.get()); ");
                            kept += &format!("let {n} = {n}.clone(); ");
                        }
                        let next = match &f.update { Some(u) => c.between(u)?, None => String::new() };
                        let inside = c.round(f.test.as_ref(), true, &f.body, again, k.as_deref())?;
                        Ok(format!("    {own}if {s}.get() {{ {s}.put(false); }} else {{ {next}}}\n    let {again}: Task = {{ {kept}Rc::new(move |st: &mut Store| {{ {hand}turn.go(st) }}) }};\n{inside}"))
                    })?;
                    Ok(format!("{code}    {{\n{start}    let {first} = Ref::new(true);\n{round}    }}\n"))
                })
            }
            Statement::VariableDeclaration(v) => {
                if v.declarations.len() > 1 {
                    return self.fail_hint(v.span, "Several variables cannot be declared together with await in one statement yet", "Split it into one const per line");
                }
                if let Some(code) = self.several(&v.declarations[0], rest, then)? {
                    return Ok(code);
                }
                self.wait_for(&l.found, &mut |c| Ok(c.statement(x)? + &c.steps(rest, then)?))
            }
            _ => self.wait_for(&l.found, &mut |c| {
                let code = c.statement(x)?;
                Ok(if c.returns_all(std::slice::from_ref(x)) { code } else { code + &c.steps(rest, then)? })
            }),
        }
    }

    /// A loop that waits. `body` compiles one round, where `again` starts the next.
    fn rounds(&mut self, k: Option<&str>, body: &mut dyn FnMut(&mut Self, &str) -> R<String>) -> R<String> {
        let finals = self.task().finals.len();
        let (clones, code) = self.looped(&mut |c| c.after(|c| {
            let again = c.hidden("again", Ty::Str);
            c.frame.loops.push(Around::Later { again: Some(again.clone()), done: k.map(String::from), finals });
            let r = body(c, &again);
            c.frame.loops.pop();
            r
        }))?;
        Ok(format!("    {{ {clones}let turn = Turn::new(move |st: &mut Store, turn: Turn| {{\n{code}    }}); turn.go(st); }}\n"))
    }
    /// `if test { body, then again } else { on to what follows }`
    fn round(&mut self, test: Option<&'a Expression<'a>>, sure: bool, body: &'a Statement<'a>, again: &str, k: Option<&str>) -> R<String> {
        let t = match test { Some(t) => self.condition(t)?, None => "true".into() };
        let yes = match test { Some(t) if sure => self.proves(t).0, _ => Vec::new() };
        let inside = self.with(yes, |c| c.scoped(|c| c.steps(body_of(body), Some(again))))?;
        Ok(format!("    if {t} {{\n{inside}    }} else {{\n{}    }}\n", self.go_on(k)))
    }
    fn no_wait(&mut self, e: &[&Expression]) -> R<()> {
        match e.iter().find_map(|e| look([*e]).found.first().map(|a| a.span)) {
            Some(s) => self.fail_hint(s, "await cannot be used in the head of this loop", "Move the await before the loop or into it, or use while (await ...)"),
            None => Ok(()),
        }
    }

    /// `const [a, b] = await Promise.all([x(), y()])`, where each may be of another type.
    fn several(&mut self, d: &'a VariableDeclarator<'a>, rest: &'a [Statement<'a>], then: Option<&str>) -> R<Option<String>> {
        let BindingPattern::ArrayPattern(names) = &d.id else { return Ok(None) };
        let list = match d.init.as_ref().map(|i| i.without_parentheses()) {
            Some(Expression::AwaitExpression(a)) => promise_all(a.argument.without_parentheses()).and_then(|l| match l.without_parentheses() { Expression::ArrayExpression(a) => Some(a), _ => None }),
            _ => None,
        };
        let Some(list) = list else { return Ok(None) };
        if names.rest.is_some() || names.elements.len() > list.elements.len() {
            return self.fail(names.span, format!("The number of values here is {}", list.elements.len()));
        }
        let mut code = String::from("    { let gate = Gate::new(); ");
        let mut types = Vec::new();
        for (i, x) in list.elements.iter().enumerate() {
            let Some(x) = x.as_expression() else { return self.fail(x.span(), "... is not supported here yet") };
            let l = look([x]);
            if let Some(a) = l.found.first() {
                return self.fail_hint(a.span, "await is not needed in Promise.all", "Put the calls in directly, such as Promise.all([loadA(), loadB()])");
            }
            self.count_risk(x);
            let (c, t) = self.promise(x)?;
            code += &format!("let l{i} = {c}; gate.wait_for(st, &l{i}); ");
            types.push(t);
        }
        let fail = self.fail_name();
        let (clones, body) = self.after(|c| {
            let mut out = String::new();
            for (i, p) in names.elements.iter().enumerate() {
                if let Some(p) = p {
                    if types[i] == Ty::Void {
                        return c.fail(p.span(), "There is no value to keep here");
                    }
                    out += &c.pattern(p, format!("l{i}.value()"), &types[i].clone())?;
                }
            }
            Ok(out + &c.steps(rest, then)?)
        })?;
        Ok(Some(code + &format!("let l = gate.open(st); let b = {fail}.clone(); {clones}l.then(st, Box::new(move |st: &mut Store, _: ()| {{\n{body}}}), b); }}\n")))
    }

    fn fail_name(&mut self) -> String {
        let f = self.task().fail.clone();
        self.seen(&f)
    }

    /// Code for something that must be a promise, and what it brings.
    fn promise(&mut self, x: &'a Expression<'a>) -> R<(String, Ty)> {
        match self.expr(x, None)? {
            (c, Ty::Promise(t)) => Ok((c, (*t).clone())),
            (_, Ty::Task) => self.fail_hint(x.span(), "await cannot be used on a task that has onDone or onError", "Remove onDone and onError, use the value that await gives, and catch errors with try/catch"),
            (_, t) => {
                let s = self.show(&t);
                self.fail_hint(x.span(), format!("This is {s}, not a Promise"), "Remove await")
            }
        }
    }

    /// Waits for each in turn, then goes on with `f`.
    fn wait_for(&mut self, list: &[&'a AwaitExpression<'a>], f: &mut dyn FnMut(&mut Self) -> R<String>) -> R<String> {
        let Some((a, more)) = list.split_first() else { return f(self) };
        self.count_risk(&a.argument);
        let (code, t) = self.promise(&a.argument)?;
        let (fail, rt) = (self.fail_name(), self.rust(&t));
        let (clones, (name, body)) = self.after(|c| {
            let v = c.hidden("got", t.clone());
            c.task().awaited.insert(a.span.start, (v.clone(), t.clone()));
            Ok((v, c.wait_for(more, f)?))
        })?;
        Ok(format!("    {{ let l = {code}; let b = {fail}.clone(); {clones}l.then(st, Box::new(move |st: &mut Store, {name}: {rt}| {{\n{body}}}), b); }}\n"))
    }
    /// The value of an `await` that was waited for before the statement it is in.
    pub fn awaited(&mut self, a: &'a AwaitExpression<'a>) -> R<(String, Ty)> {
        match self.frame.task.as_ref().map(|t| t.awaited.get(&a.span.start).cloned()) {
            Some(Some((v, t))) => {
                self.seen(&v);
                Ok((if t.is_copy() { v } else { format!("{v}.clone()") }, t))
            }
            Some(None) => self.fail_hint(a.span, "await cannot be used here", "Put the await in a const of its own first, such as const data = await load()"),
            None => self.fail_hint(a.span, "await only works in an async function", "Add async before the function, such as async () => { ... }"),
        }
    }

    /// Whether what this starts can fail without having said so itself.
    pub fn may_fail(&mut self, x: &Expression) -> bool {
        match x.without_parentheses() {
            Expression::CallExpression(c) => {
                if let Expression::StaticMemberExpression(m) = c.callee.without_parentheses() {
                    if matches!(m.object.without_parentheses(), Expression::Identifier(i) if i.name == "Promise") {
                        return match m.property.name.as_str() {
                            "all" | "race" => match c.arguments.first().and_then(|a| a.as_expression()).map(|e| e.without_parentheses()) {
                                Some(Expression::ArrayExpression(a)) => a.elements.iter().filter_map(|x| x.as_expression()).any(|x| self.may_fail(x)),
                                Some(other) => self.may_fail(other),
                                None => false,
                            },
                            "reject" => true,
                            "resolve" => c.arguments.first().and_then(|a| a.as_expression()).is_some_and(|e| self.may_fail(e)),
                            _ => false,
                        };
                    }
                    match m.property.name.as_str() {
                        "catch" => return false,
                        "then" => return c.arguments.len() < 2 && self.may_fail(&m.object),
                        "finally" => return self.may_fail(&m.object),
                        _ => {}
                    }
                }
                let Expression::Identifier(i) = c.callee.without_parentheses() else { return false };
                if let Some(l) = self.local(&i.name) {
                    return self.failing.contains(&l.rust);
                }
                match self.global(&i.name) {
                    Some(g) => matches!(self.signature(g), Ok(Sig::Func { rust, .. }) if self.failing.contains(&rust)),
                    None => self.native_function(&i.name).is_some(),
                }
            }
            _ => false,
        }
    }
    fn count_risk(&mut self, x: &Expression) {
        if self.may_fail(x) {
            self.trouble_here(x.span());
        }
    }
    fn trouble_here(&mut self, at: Span) {
        let t = self.task();
        if t.fail == t.outermost {
            t.fails.get_or_insert(at);
        }
    }

    /// `return x`
    pub fn give_back(&mut self, code: String, t: Ty, span: Span) -> R<String> {
        let (inner, promised) = match &t { Ty::Promise(t) => ((**t).clone(), true), t => (t.clone(), false) };
        let want = match &self.frame.ret { Ret::Want(t) => Some(t.clone()), Ret::Infer(t) => t.clone(), _ => unreachable!() };
        let want = match want {
            Some(w) => w,
            None => {
                self.clear_return(&inner, span)?;
                self.frame.ret = Ret::Infer(Some(inner.clone()));
                inner.clone()
            }
        };
        let (out, rt) = (self.task().out.clone(), self.rust(&inner));
        self.seen(&out);
        let finals: String = self.finals();
        if promised {
            let top = self.task().top.clone();
            self.seen(&top);
            let v = if want == Ty::Void { "()".into() } else { self.coerce("v".into(), &inner, &want, span)? };
            return Ok(format!("    {{ let l = {code}; {finals}let b = {top}.clone(); let o = {out}.clone(); l.then(st, Box::new(move |st: &mut Store, v: {rt}| {{ o.resolve(st, {v}); }}), b); }}\n    return;\n"));
        }
        let v = if want == Ty::Void { format!("let _ = {code}; let v = ();") } else { format!("let v = {};", self.coerce(code, &inner, &want, span)?) };
        Ok(format!("    {{ {v} {finals}{out}.resolve(st, v); }}\n    return;\n"))
    }
    pub fn return_nothing(&mut self, span: Span) -> R<String> {
        self.give_back("()".into(), Ty::Void, span)
    }
    fn finals(&mut self) -> String {
        let f = self.task().finals.clone();
        f.iter().rev().map(|f| format!("{}(st); ", self.seen(f))).collect()
    }

    /// `throw x`
    pub fn throw(&mut self, t: &'a ThrowStatement<'a>) -> R<String> {
        if self.frame.task.is_none() {
            return self.fail_hint(Span::new(t.span.start, t.span.start + 5), "throw only works in an async function", "In a plain function, return a value that means it failed, such as \"\" or -1");
        }
        self.trouble_here(t.span);
        let e = self.error_type();
        if matches!(t.argument.without_parentheses(), Expression::StringLiteral(_) | Expression::TemplateLiteral(_) | Expression::NumericLiteral(_)) {
            return self.fail_hint(t.argument.span(), "throw needs a new Error or an error that came from catch", "Such as throw new Error(\"The name cannot be empty\")");
        }
        let code = self.expr_as(&t.argument, &e)?;
        let fail = self.fail_name();
        Ok(format!("    {{ let e = {code}; {fail}(st, Trouble {{ code: e.f_code, message: e.f_message, status: e.f_status, body: e.f_body }}); }}\n    return;\n"))
    }

    /// `x` is the whole statement, `code` what comes after it, which is called `k`.
    fn try_(&mut self, t: &'a TryStatement<'a>, x: &'a Statement<'a>, mut code: String, k: Option<String>) -> R<String> {
        let outer = self.task().fail.clone();
        let (mut after, mut fail) = (k, outer.clone());
        let mut fin = None;
        if let Some(f) = &t.finalizer {
            if f.body.iter().any(waits) || f.body.iter().any(contains_return) {
                return self.fail(Span::new(f.span.start, f.span.start + 1), "await, try and return do not work in finally yet");
            }
            let (clones, b) = self.after(|c| {
                c.doubt(&[x]);
                c.block(&f.body)
            })?;
            let n = self.hidden("finally", Ty::Str);
            code += &format!("    let {n}: Task = {{ {clones}Rc::new(move |st: &mut Store| {{\n{b}}}) }};\n");
            let (clones, b) = self.after(|c| {
                let a = c.seen(&n);
                Ok(format!("    {a}(st);\n{}", c.go_on(after.as_deref())))
            })?;
            let a = self.hidden("next", Ty::Str);
            code += &format!("    let {a}: Task = {{ {clones}Rc::new(move |st: &mut Store| {{\n{b}}}) }};\n");
            after = Some(a);
            let (clones, b) = self.after(|c| Ok(format!("    {}(st);\n    {}(st, e);\n", c.seen(&n), c.seen(&outer))))?;
            let e = self.hidden("fail", Ty::Str);
            code += &format!("    let {e}: OnTrouble = {{ {clones}Rc::new(move |st: &mut Store, e: Trouble| {{\n{b}}}) }};\n");
            fail = e;
            fin = Some(n);
        }
        // Failing on after a `finally` still ends outside of this function.
        let lost = fail != outer && outer == self.task().outermost;
        let was = self.task().clone();
        self.task().finals.extend(fin);
        self.task().fail = fail.clone();
        if lost {
            self.task().outermost = fail.clone();
        }
        let r = (|| {
            if let Some(c) = &t.handler {
                let (clones, b) = self.after(|s| {
                    s.doubt(&[x]);
                    let mut start = String::new();
                    if let Some(p) = &c.param {
                        let BindingPattern::BindingIdentifier(i) = &p.pattern else { return s.fail(p.span, "Only one name can follow catch, such as catch (e)") };
                        let made = s.error_from("e.code", "e.message", "e.status", "e.body");
                        let ty = s.error_type();
                        let l = s.bind(&i.name, ty);
                        start = format!("    let {l} = {made};\n");
                    }
                    Ok(start + &s.scoped(|s| s.steps(&c.body.body, after.as_deref()))?)
                })?;
                let n = self.hidden("catch", Ty::Str);
                code += &format!("    let {n}: OnTrouble = {{ {clones}Rc::new(move |st: &mut Store, e: Trouble| {{\n{b}}}) }};\n");
                self.task().fail = n;
            }
            let inside = self.scoped(|c| c.steps(&t.block.body, after.as_deref()))?;
            Ok(format!("{code}    {{\n{inside}    }}\n"))
        })();
        let t = self.task();
        (t.finals, t.fail, t.outermost) = (was.finals, was.fail, was.outermost);
        r
    }

    // ---- things around it ----

    /// `new Error("...")` and `new Promise<T>((resolve, reject) => ...)`
    pub fn new_(&mut self, n: &'a NewExpression<'a>, want: Option<&Ty>) -> R<(String, Ty)> {
        let Expression::Identifier(i) = &n.callee else { return self.fail(n.span, "This use of new is not supported yet") };
        let args: Vec<&'a Expression<'a>> = n.arguments.iter().filter_map(|a| a.as_expression()).collect();
        if args.len() != n.arguments.len() {
            return self.fail(n.span, "... is not supported here yet");
        }
        match (i.name.as_str(), &args[..]) {
            ("Error", [m]) => {
                let m = self.expr_as(m, &Ty::Str)?;
                Ok((self.error_from("Str::Static(\"error\")", &m, "0f64", "Str::EMPTY"), self.error_type()))
            }
            ("Error", _) => self.fail_hint(n.span, "new Error needs a message", "Such as new Error(\"The name cannot be empty\")"),
            ("Promise", [f]) => {
                if self.frame.drawing {
                    return self.fail(n.span, "A Promise cannot be created while rendering");
                }
                let t = match (n.type_arguments.as_ref().map(|t| &t.params[..]), want) {
                    (Some([t]), _) => self.ty(t)?,
                    (_, Some(Ty::Promise(t))) => (**t).clone(),
                    _ => Ty::Void,
                };
                let error = self.error_type();
                let one = if t == Ty::Void { Vec::new() } else { vec![t.clone()] };
                let (good, bad) = (Ty::func(one, Ty::Void), Ty::func(vec![error], Ty::Void));
                let f = self.expr_as(f, &Ty::func(vec![good.clone(), bad.clone()], Ty::Void))?;
                let (rt, gt, bt, st) = (self.rust(&t), self.rust(&good), self.rust(&bad), self.frame.st);
                let (param, value) = if t == Ty::Void { (String::new(), "()") } else { (format!(", v: {rt}"), "v") };
                let Ty::Func(b) = &bad else { unreachable!() };
                let et = self.rust(&b.params[0]);
                Ok((format!(
                    "{{ let l: Later<{rt}> = Later::new(); let run = {f}; let good = {{ let l = l.clone(); let f: {gt} = Rc::new(move |st: &mut Store{param}| {{ l.resolve(st, {value}); }}); f }}; \
                     let bad = {{ let l = l.clone(); let f: {bt} = Rc::new(move |st: &mut Store, e: {et}| {{ l.reject(st, Trouble {{ code: e.f_code, message: e.f_message, status: e.f_status, body: e.f_body }}); }}); f }}; run({st}, good, bad); l }}"
                ), Ty::Promise(std::rc::Rc::new(t))))
            }
            ("Promise", _) => self.fail_hint(n.span, "new Promise needs one function", "Such as new Promise<void>((resolve) => setTimeout(resolve, 1000))"),
            ("Set", _) => {
                if args.len() > 1 {
                    return self.fail(n.span, "new Set takes at most 1 value");
                }
                let explicit = match n.type_arguments.as_ref().map(|t| &t.params[..]) {
                    Some([t]) => Some(self.ty(t)?),
                    Some(_) => return self.fail(n.span, "Set takes 1 type parameter, such as new Set<string>()"),
                    None => match want { Some(Ty::Set(t)) => Some((**t).clone()), _ => None },
                };
                match args.first() {
                    None => {
                        let Some(k) = explicit else {
                            return self.fail_hint(n.span, "This does not say what the Set holds", "Name the type too, such as new Set<string>()");
                        };
                        if !matches!(k, Ty::Num | Ty::Str | Ty::Bool) {
                            return self.fail_hint(n.span, format!("Set<{}> is not supported yet", self.show(&k)), "Set values must be string, number or boolean");
                        }
                        let rk = self.rust(&k);
                        Ok((format!("JsSet::<{rk}>::new()"), Ty::Set(std::rc::Rc::new(k))))
                    }
                    Some(arg) => {
                        let arg_want = explicit.clone().map(Ty::array);
                        let (c, t) = self.expr(arg, arg_want.as_ref())?;
                        let (k, code) = match &t {
                            Ty::EmptyArray => {
                                let Some(ref k) = explicit else {
                                    return self.fail_hint(n.span, "This does not say what the Set holds", "Name the type too, such as new Set<string>([])");
                                };
                                (k.clone(), format!("JsSet::<{}>::new()", self.rust(k)))
                            }
                            Ty::Set(item) => ((**item).clone(), format!("JsSet::from_set(&{c})")),
                            Ty::Array(item) | Ty::Iter(item) => ((**item).clone(), format!("JsSet::from_list(&{c})")),
                            _ => return self.fail_hint(arg.span(), format!("new Set cannot be created from {}", self.show(&t)), "Pass a list or another Set"),
                        };
                        if let Some(ex) = &explicit {
                            if *ex != k {
                                return self.fail(arg.span(), format!("This Set holds {}, not {}", self.show(ex), self.show(&k)));
                            }
                        }
                        if !matches!(k, Ty::Num | Ty::Str | Ty::Bool) {
                            return self.fail_hint(n.span, format!("Set<{}> is not supported yet", self.show(&k)), "Set values must be string, number or boolean");
                        }
                        Ok((code, Ty::Set(std::rc::Rc::new(k))))
                    }
                }
            }
            ("Map", _) => {
                if args.len() > 1 {
                    return self.fail(n.span, "new Map takes at most 1 value");
                }
                let explicit = match n.type_arguments.as_ref().map(|t| &t.params[..]) {
                    Some([k, v]) => Some((self.ty(k)?, self.ty(v)?)),
                    Some(_) => return self.fail(n.span, "Map takes 2 type parameters, such as new Map<string, number>()"),
                    None => match want { Some(Ty::Map(k, v)) => Some(((**k).clone(), (**v).clone())), _ => None },
                };
                match args.first() {
                    None => {
                        let Some((k, v)) = explicit else {
                            return self.fail_hint(n.span, "This does not say what the Map holds", "Name the types too, such as new Map<string, number>()");
                        };
                        if !matches!(k, Ty::Num | Ty::Str | Ty::Bool) {
                            return self.fail_hint(n.span, format!("Map key {} is not supported yet", self.show(&k)), "Map keys must be string, number or boolean");
                        }
                        if v.is_event() || v == Ty::Void {
                            return self.fail(n.span, format!("{} cannot be kept in a Map", self.show(&v)));
                        }
                        let (rk, rv) = (self.rust(&k), self.rust(&v));
                        Ok((format!("JsMap::<{rk}, {rv}>::new()"), Ty::Map(std::rc::Rc::new(k), std::rc::Rc::new(v))))
                    }
                    Some(arg) => {
                        let (c, t) = self.expr(arg, want)?;
                        let Ty::Map(ak, av) = t else {
                            return self.fail_hint(arg.span(), format!("new Map cannot be created from {}", self.show(&t)), "Use new Map<K, V>() and fill it with .set(key, value), or copy another Map with new Map(other)");
                        };
                        let (k, v) = ((*ak).clone(), (*av).clone());
                        if let Some((ek, ev)) = &explicit {
                            if *ek != k || *ev != v {
                                return self.fail(arg.span(), format!("This Map is Map<{}, {}>, not Map<{}, {}>", self.show(&k), self.show(&v), self.show(ek), self.show(ev)));
                            }
                        }
                        Ok((format!("JsMap::from_map(&{c})"), Ty::Map(std::rc::Rc::new(k), std::rc::Rc::new(v))))
                    }
                }
            }
            ("Date", []) => Ok(("date_at(date_now())".into(), Ty::Date)),
            ("Date", [x]) => {
                if let Expression::StringLiteral(s) = x.without_parentheses() {
                    if !is_date(s.value.as_str().unwrap_or("")) {
                        return self.fail_hint(x.span(), "This date cannot be read", "Write it like \"2026-12-31\" or \"2026-12-31T18:30\", or as numbers with new Date(2026, 11, 31), where January is 0");
                    }
                }
                let (c, t) = self.expr(x, None)?;
                match t {
                    Ty::Num => Ok((format!("date_at({c})"), Ty::Date)),
                    Ty::Str => Ok((format!("date_from(&{c})"), Ty::Date)),
                    Ty::Date => Ok((format!("date_copy(&{c})"), Ty::Date)),
                    Ty::Opt(..) => self.perhaps_nothing(x.span(), &t),
                    t => self.fail(x.span(), format!("new Date cannot be created from {}", self.show(&t))),
                }
            }
            ("Date", _) => {
                if args.len() > 7 {
                    return self.fail(n.span, "new Date takes at most 7 values");
                }
                let v = args.iter().map(|x| self.expr_as(x, &Ty::Num)).collect::<R<Vec<_>>>()?;
                Ok((format!("date_of(vec![{}])", v.join(", ")), Ty::Date))
            }
            (x, _) => self.fail(n.span, format!("new {x} is not supported yet")),
        }
    }

    /// Methods of `Promise` itself, and of one that was made.
    pub fn promise_static(&mut self, name: &str, args: &[&'a Expression<'a>], span: Span, want: Option<&Ty>) -> R<(String, Ty)> {
        if self.frame.drawing {
            return self.fail(span, "Promise cannot be used while rendering");
        }
        match name {
            "all" => {
                let [list] = args else { return self.fail(span, "Write Promise.all([loadA(), loadB()])") };
                if let Expression::ArrayExpression(a) = list.without_parentheses() {
                    // Each may bring something else. Without names for them that is of no use, but waiting is.
                    let mut all = Vec::new();
                    for x in a.elements.iter().filter_map(|x| x.as_expression()) {
                        all.push(self.promise(x)?);
                    }
                    if all.len() == a.elements.len() && all.iter().any(|x| x.1 != all[0].1) {
                        let st = self.frame.st;
                        let code: String = all.iter().map(|(c, _)| format!("let x = {c}; gate.wait_for({st}, &x); ")).collect();
                        return Ok((format!("{{ let gate = Gate::new(); {code}gate.open({st}) }}"), Ty::Promise(std::rc::Rc::new(Ty::Void))));
                    }
                }
                let (c, t) = self.expr(list, None)?;
                match &t {
                    Ty::Array(i) => match &**i {
                        Ty::Promise(t) if **t == Ty::Void => {
                            let st = self.frame.st;
                            // A list of nothings is of no use to anybody.
                            Ok((format!("{{ let a = {c}; let gate = Gate::new(); for (i, x) in a.iter().enumerate() {{ gate.wait_for({st}, x); }} gate.open({st}) }}"), Ty::Promise(t.clone())))
                        }
                        Ty::Promise(t) => Ok((format!("{{ let a = {c}; Later::all({}, a) }}", self.frame.st), Ty::Promise(std::rc::Rc::new(Ty::Array(t.clone()))))),
                        _ => {
                            let s = self.show(&t);
                            self.fail(list.span(), format!("Promise.all needs a list of Promises, but got {s}"))
                        }
                    },
                    _ => {
                        let s = self.show(&t);
                        self.fail(list.span(), format!("Promise.all needs a list of Promises, but got {s}"))
                    }
                }
            }
            "race" => {
                let [list] = args else { return self.fail(span, "Write Promise.race([loadA(), loadB()])") };
                let want_list = match want { Some(Ty::Promise(inner)) => Some(Ty::array(Ty::Promise(inner.clone()))), _ => None };
                let (c, t) = self.expr(list, want_list.as_ref())?;
                match &t {
                    Ty::EmptyArray => {
                        let inner = match want { Some(Ty::Promise(inner)) => (**inner).clone(), _ => Ty::Void };
                        let rt = self.rust(&inner);
                        Ok((format!("{{ let l: Later<{rt}> = Later::new(); l }}"), Ty::Promise(std::rc::Rc::new(inner))))
                    }
                    Ty::Array(i) => match &**i {
                        Ty::Promise(inner) => Ok((format!("{{ let a = {c}; Later::race({}, a) }}", self.frame.st), Ty::Promise(inner.clone()))),
                        _ => {
                            let s = self.show(&t);
                            self.fail(list.span(), format!("Promise.race needs a list of Promises, but got {s}"))
                        }
                    },
                    _ => {
                        let s = self.show(&t);
                        self.fail(list.span(), format!("Promise.race needs a list of Promises, but got {s}"))
                    }
                }
            }
            "resolve" => match args {
                [] => Ok((format!("{{ let l: Later<()> = Later::new(); l.resolve({}, ()); l }}", self.frame.st), Ty::Promise(std::rc::Rc::new(Ty::Void)))),
                [val] => {
                    let want_inner = match want { Some(Ty::Promise(inner)) => Some((**inner).clone()), _ => None };
                    let (c, t) = self.expr(val, want_inner.as_ref())?;
                    if let Ty::Promise(inner) = t {
                        return Ok((c, Ty::Promise(inner)));
                    }
                    if t.is_event() {
                        return self.fail(val.span(), format!("A Promise of {} cannot be used", self.show(&t)));
                    }
                    let (c, t) = if t.is_vague() {
                        let Some(w) = want_inner else {
                            return self.fail_hint(val.span(), "This does not say what type the Promise holds", "Give the variable or function a type, such as const p: Promise<string | null> = Promise.resolve(null)");
                        };
                        (self.coerce(c, &t, &w, val.span())?, w)
                    } else {
                        (c, t)
                    };
                    let rt = self.rust(&t);
                    Ok((format!("{{ let l: Later<{rt}> = Later::new(); let v = {c}; l.resolve({}, v); l }}", self.frame.st), Ty::Promise(std::rc::Rc::new(t))))
                }
                _ => self.fail(span, "Promise.resolve takes at most 1 value"),
            },
            "reject" => match args {
                [err] => {
                    if matches!(err.without_parentheses(), Expression::StringLiteral(_) | Expression::TemplateLiteral(_) | Expression::NumericLiteral(_)) {
                        return self.fail_hint(err.span(), "Promise.reject needs a new Error or an error that came from catch", "Such as Promise.reject(new Error(\"Something went wrong\"))");
                    }
                    let e = self.error_type();
                    let c = self.expr_as(err, &e)?;
                    let inner = match want { Some(Ty::Promise(inner)) => (**inner).clone(), _ => Ty::Void };
                    let rt = self.rust(&inner);
                    Ok((format!(
                        "{{ let l: Later<{rt}> = Later::new(); let e = {c}; l.reject({}, Trouble {{ code: e.f_code, message: e.f_message, status: e.f_status, body: e.f_body }}); l }}",
                        self.frame.st
                    ), Ty::Promise(std::rc::Rc::new(inner))))
                }
                _ => self.fail_hint(span, "Promise.reject needs an error", "Such as Promise.reject(new Error(\"Something went wrong\"))"),
            },
            _ => self.fail_hint(span, format!("There is no Promise.{name} yet"), "Available: Promise.all, Promise.race, Promise.resolve, Promise.reject and new Promise"),
        }
    }

    /// `like` is what a value such as `[]` or `null` stands for, which does not say so itself.
    fn promise_fn(&mut self, e: &'a Expression<'a>, params: &[Ty], like: Option<&Ty>) -> R<(String, Ty)> {
        let f = match e.without_parentheses() {
            Expression::ArrowFunctionExpression(f) => Some(self.arrow_like(f)?),
            Expression::FunctionExpression(f) => Some(self.fn_like(f)?),
            _ => None,
        };
        if let Some(f) = f {
            let like = like.filter(|t| !f.is_async && matches!(f.body, Body::Expr(x) if match (x.without_parentheses(), t) {
                (Expression::ArrayExpression(_), Ty::Array(_)) | (Expression::ObjectExpression(_), Ty::Object(_)) | (Expression::NullLiteral(_), Ty::Opt(..)) => true,
                (Expression::Identifier(i), Ty::Opt(..)) => i.name == "undefined",
                _ => false,
            }));
            let (code, ty) = self.closure_with_params(f, params, like)?;
            let Ty::Func(ft) = ty else { unreachable!() };
            return Ok((code, ft.ret.clone()));
        }
        let (code, t) = self.expr(e, None)?;
        let Ty::Func(ft) = &t else { return self.fail(e.span(), "This must be a function") };
        if !params.starts_with(&ft.params) {
            let s = self.show(&t);
            return self.fail(e.span(), format!("The function {s} cannot be used here, because the types do not match"));
        }
        if ft.params.len() == params.len() {
            return Ok((code, ft.ret.clone()));
        }
        let ps: String = params.iter().enumerate().map(|(i, p)| format!(", p{i}: {}", self.rust(p))).collect();
        let args: String = (0..ft.params.len()).map(|i| format!(", p{i}")).collect();
        let wrapped = Ty::func(params.to_vec(), ft.ret.clone());
        let (rt, rr) = (self.rust(&wrapped), self.rust(&ft.ret));
        Ok((format!("{{ let g = {code}; let f: {rt} = Rc::new(move |st: &mut Store{ps}| -> {rr} {{ g(st{args}) }}); f }}"), ft.ret.clone()))
    }

    pub fn promise_method(&mut self, name: &str, o: String, t: &Ty, args: &[&'a Expression<'a>], span: Span) -> R<(String, Ty)> {
        match name {
            "then" => {
                if args.is_empty() || args.len() > 2 {
                    return self.fail(span, "then expects 1 or 2 functions");
                }
                let params = if *t == Ty::Void { Vec::new() } else { vec![t.clone()] };
                let (ok_code, ok_ret) = self.promise_fn(args[0], &params, None)?;
                let (out_ty, ok_is_promise) = match &ok_ret { Ty::Promise(inner) => ((**inner).clone(), true), r => (r.clone(), false) };
                if out_ty.is_event() {
                    return self.fail(args[0].span(), format!("A Promise of {} cannot be used", self.show(&out_ty)));
                }
                let (rt, r_out, st) = (self.rust(t), self.rust(&out_ty), self.frame.st);
                let (v_pat, call_ok) = if *t == Ty::Void { ("_", "ok(st)") } else { ("v", "ok(st, v)") };
                let on_ok = if ok_is_promise {
                    format!("let p = {call_ok}; let (a1, a2) = (a.clone(), a.clone()); p.then(st, Box::new(move |st: &mut Store, x: {r_out}| {{ a1.resolve(st, x); }}), Rc::new(move |st: &mut Store, e: Trouble| {{ a2.reject(st, e); }}));")
                } else {
                    format!("let x = {call_ok}; a.resolve(st, x);")
                };
                if args.len() == 1 {
                    return Ok((format!(
                        "{{ let l = {o}; let ok = {ok_code}; let out: Later<{r_out}> = Later::new(); let (a, b) = (out.clone(), out.clone()); l.then({st}, Box::new(move |st: &mut Store, {v_pat}: {rt}| {{ {on_ok} }}), Rc::new(move |st: &mut Store, e: Trouble| {{ b.reject(st, e); }})); out }}"
                    ), Ty::Promise(std::rc::Rc::new(out_ty))));
                }
                let error = self.error_type();
                let (err_code, err_ret) = self.promise_fn(args[1], &[error], Some(&out_ty))?;
                let (err_ty, err_is_promise) = match &err_ret { Ty::Promise(inner) => ((**inner).clone(), true), r => (r.clone(), false) };
                if err_ty != out_ty {
                    return self.fail(args[1].span(), format!("Both functions in .then() must return the same type, but the first returns {} and the second returns {}", self.show(&out_ty), self.show(&err_ty)));
                }
                let e_obj = self.error_from("e.code", "e.message", "e.status", "e.body");
                let on_err = if err_is_promise {
                    format!("let p = err(st, {e_obj}); let (b1, b2) = (b.clone(), b.clone()); p.then(st, Box::new(move |st: &mut Store, x: {r_out}| {{ b1.resolve(st, x); }}), Rc::new(move |st: &mut Store, e: Trouble| {{ b2.reject(st, e); }}));")
                } else {
                    format!("let x = err(st, {e_obj}); b.resolve(st, x);")
                };
                Ok((format!(
                    "{{ let l = {o}; let ok = {ok_code}; let err = {err_code}; let out: Later<{r_out}> = Later::new(); let (a, b) = (out.clone(), out.clone()); l.then({st}, Box::new(move |st: &mut Store, {v_pat}: {rt}| {{ {on_ok} }}), Rc::new(move |st: &mut Store, e: Trouble| {{ {on_err} }})); out }}"
                ), Ty::Promise(std::rc::Rc::new(out_ty))))
            }
            "catch" => {
                let [f] = args else { return self.fail(span, "catch expects 1 value") };
                let error = self.error_type();
                // What it gives back may have no type here, such as null or two kinds of things. Then only the waiting counts.
                let before = self.diags.len();
                let (f_code, f_ret) = match self.promise_fn(f, std::slice::from_ref(&error), Some(t)) {
                    Err(()) => {
                        self.diags.truncate(before);
                        (self.expr_as(f, &Ty::func(vec![error], Ty::Void))?, Ty::Void)
                    }
                    Ok(f) => f,
                };
                let (rt, st) = (self.rust(t), self.frame.st);
                let e_obj = self.error_from("e.code", "e.message", "e.status", "e.body");
                let (err_ty, err_is_promise) = match &f_ret { Ty::Promise(inner) => ((**inner).clone(), true), r => (r.clone(), false) };
                // One that gives something else back can only be waited for: there is no type for either of two things.
                let same = err_ty == *t;
                let (out, v, ok, x) = if same { (rt.clone(), "v", "v", "x") } else { ("()".into(), "_", "()", "()") };
                let on_err = if err_is_promise {
                    let r_err = self.rust(&err_ty);
                    let x_pat = if same { "x" } else { "_" };
                    format!("let p = f(st, {e_obj}); let (b1, b2) = (b.clone(), b.clone()); p.then(st, Box::new(move |st: &mut Store, {x_pat}: {r_err}| {{ b1.resolve(st, {x}); }}), Rc::new(move |st: &mut Store, e: Trouble| {{ b2.reject(st, e); }}));")
                } else if same {
                    format!("let x = f(st, {e_obj}); b.resolve(st, x);")
                } else {
                    format!("f(st, {e_obj}); b.resolve(st, ());")
                };
                Ok((format!(
                    "{{ let l = {o}; let f = {f_code}; let out: Later<{out}> = Later::new(); let (a, b) = (out.clone(), out.clone()); l.then({st}, Box::new(move |st: &mut Store, {v}: {rt}| {{ a.resolve(st, {ok}); }}), Rc::new(move |st: &mut Store, e: Trouble| {{ {on_err} }})); out }}"
                ), Ty::Promise(std::rc::Rc::new(if same { t.clone() } else { Ty::Void }))))
            }
            "finally" => {
                let [f] = args else { return self.fail(span, "finally expects 1 value") };
                let (f_code, f_ret) = self.promise_fn(f, &[], None)?;
                let (rt, st) = (self.rust(t), self.frame.st);
                // What it gives back does not count, but a Promise is waited for, and its error takes the place of what was there.
                let (ok, bad) = if let Ty::Promise(inner) = &f_ret {
                    let wait = |then: &str| format!("let p = f(st); let (a1, a2) = (a.clone(), a.clone()); p.then(st, Box::new(move |st: &mut Store, _: {}| {{ {then} }}), Rc::new(move |st: &mut Store, e: Trouble| {{ a2.reject(st, e); }}));", self.rust(inner));
                    (wait("a1.resolve(st, v);"), wait("a1.reject(st, e);"))
                } else {
                    ("f(st); a.resolve(st, v);".into(), "f(st); a.reject(st, e);".into())
                };
                Ok((format!(
                    "{{ let l = {o}; let f = {f_code}; let out: Later<{rt}> = Later::new(); let (a, b) = (out.clone(), out.clone()); let f2 = f.clone(); l.then({st}, Box::new(move |st: &mut Store, v: {rt}| {{ {ok} }}), Rc::new(move |st: &mut Store, e: Trouble| {{ let (a, f) = (b.clone(), f2.clone()); {bad} }})); out }}"
                ), Ty::Promise(std::rc::Rc::new(t.clone()))))
            }
            _ => self.fail_hint(span, format!(".{name}() of a Promise is not supported yet"), "Available: .then(), .catch() and .finally(), or use await"),
        }
    }
}

/// The list in `Promise.all(list)`.
fn promise_all<'b, 'a>(x: &'b Expression<'a>) -> Option<&'b Expression<'a>> {
    let Expression::CallExpression(c) = x else { return None };
    let Expression::StaticMemberExpression(m) = &c.callee else { return None };
    (matches!(&m.object, Expression::Identifier(i) if i.name == "Promise") && m.property.name == "all").then(|| c.arguments.first()?.as_expression()).flatten()
}

/// Whether a date that is written out has a form that the app reads. See `date.rs` of the runtime.
fn is_date(s: &str) -> bool {
    let shape: String = s.chars().map(|c| if c.is_ascii_digit() { '9' } else { c }).collect();
    let (day, time) = shape.split_once(['T', ' ']).map_or((&*shape, None), |(d, t)| (d, Some(t)));
    let day_ok = ["9999", "9999-99", "9999-99-99"].contains(&day.strip_prefix(['+', '-']).and_then(|d| d.strip_prefix("99")).unwrap_or(day));
    day_ok && time.is_none_or(|t| {
        let t = t.strip_suffix('Z').or(t.strip_suffix("+99:99")).or(t.strip_suffix("-99:99")).or(t.strip_suffix("+9999")).or(t.strip_suffix("-9999")).unwrap_or(t);
        t == "99:99" || t == "99:99:99" || t.strip_prefix("99:99:99.").is_some_and(|f| !f.is_empty() && f.chars().all(|c| c == '9'))
    })
}
