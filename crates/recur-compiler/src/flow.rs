//! What is known at a place in the code from the checks around it, loops, `switch` and `?.`.
use crate::expr::literal;
use crate::later::go_back;
use crate::types::{ident, Nil, Ty};
use crate::ui::{always_returns, Compiler, R};
use oxc_ast::ast::*;
use oxc_span::{GetSpan, Span};
use oxc_syntax::operator::{BinaryOperator as B, LogicalOperator as L, UnaryOperator as U};

/// Something that is known to be there, like `x` after `if (x === null) return`.
#[derive(Clone, PartialEq)]
pub struct Fact {
    /// Its name in Rust, and the fields that lead to it.
    path: String,
    changes: Changes,
    deep: usize,
    waits: usize,
}
#[derive(Clone, Copy, PartialEq)]
enum Changes {
    Never,
    /// A variable of this function: what is known holds until it changes here, also over an `await`.
    /// shortcut: a function made here may change it in between, as TypeScript allows; look for those if it happens
    Here,
    /// Anything may change it once other code gets to run.
    Anywhere,
}

/// What `break` and `continue` mean here.
#[derive(Clone)]
pub enum Around {
    Loop(String),
    Switch(String),
    /// In an `async` function that waits inside: what goes on after, how many `finally` are outside.
    Later { again: Option<String>, done: Option<String>, finals: usize },
}

pub fn is_null(e: &Expression) -> Option<Nil> {
    match e.without_parentheses() {
        Expression::NullLiteral(_) => Some(Nil::Null),
        Expression::Identifier(i) if i.name == "undefined" => Some(Nil::Undefined),
        _ => None,
    }
}

/// A loop over a Set or Map, `at` being where it is.
pub fn walk(label: &str, of: &str) -> String {
    format!("'{label}: while {{ at = {of}.after(at); at >= 0f64 }}")
}

/// The head of a `for (const x of list)`.
pub struct Each<'a> {
    pub list: String,
    /// For a Set or Map: what reads the value at a place in it.
    pub walk: Option<&'static str>,
    pub item: Ty,
    pub index_ty: Ty,
    kind: VariableDeclarationKind,
    name: Option<&'a BindingPattern<'a>>,
    pub index: Option<&'a BindingPattern<'a>>,
}

impl<'a> Compiler<'a> {
    // ---- what is known ----

    fn path(&self, e: &Expression) -> Option<(String, Changes)> {
        match e {
            Expression::Identifier(i) => self.name_path(i),
            Expression::StaticMemberExpression(m) => self.member_path(m),
            Expression::ParenthesizedExpression(p) => self.path(&p.expression),
            Expression::TSNonNullExpression(x) => self.path(&x.expression),
            Expression::ChainExpression(c) => match &c.expression {
                ChainElement::StaticMemberExpression(m) => self.member_path(m),
                _ => None,
            },
            _ => None,
        }
    }
    fn name_path(&self, i: &IdentifierReference) -> Option<(String, Changes)> {
        self.frame.scopes.iter().rev().find_map(|s| s.get(i.name.as_str())).map(|l| {
            (l.rust.clone(), if !l.cell { Changes::Never } else if l.deep == self.frame.deep { Changes::Here } else { Changes::Anywhere })
        })
    }
    fn member_path(&self, m: &StaticMemberExpression) -> Option<(String, Changes)> {
        let (p, c) = self.path(&m.object)?;
        let name = m.property.name.as_str();
        Some((format!("{p}.{name}"), if name == "current" { Changes::Anywhere } else { c }))
    }
    fn is_fact(&self, p: Option<(String, Changes)>) -> bool {
        p.is_some_and(|(p, _)| self.frame.facts.iter().any(|f| f.path == p && match f.changes {
            Changes::Never => true,
            Changes::Here => f.deep == self.frame.deep,
            Changes::Anywhere => (f.deep, f.waits) == (self.frame.deep, self.frame.waits),
        }))
    }
    pub fn is_known(&self, e: &Expression) -> bool {
        self.is_fact(self.path(e))
    }
    pub fn is_known_name(&self, i: &IdentifierReference) -> bool {
        self.is_fact(self.name_path(i))
    }
    pub fn is_known_member(&self, m: &StaticMemberExpression) -> bool {
        self.is_fact(self.member_path(m))
    }
    pub fn changed_name(&mut self, i: &IdentifierReference, there: bool) {
        self.changed(self.name_path(i), there);
    }
    pub fn changed_member(&mut self, m: &StaticMemberExpression, there: bool) {
        self.changed(self.member_path(m), there);
    }
    fn facts_of(&self, e: &Expression, out: &mut Vec<Fact>) {
        if let Some((path, changes)) = self.path(e) {
            out.push(Fact { path, changes, deep: self.frame.deep, waits: self.frame.waits });
        }
        // In `a?.b` there is an `a` if there is a `b`.
        if let Expression::ChainExpression(c) = e.without_parentheses() {
            optional(&c.expression).into_iter().for_each(|o| self.facts_of(o, out));
        }
    }
    /// What must be there when this is true, and when it is false.
    pub fn proves(&self, e: &Expression) -> (Vec<Fact>, Vec<Fact>) {
        let (mut yes, mut no) = (Vec::new(), Vec::new());
        match e.without_parentheses() {
            Expression::UnaryExpression(u) if u.operator == U::LogicalNot => {
                let (a, b) = self.proves(&u.argument);
                return (b, a);
            }
            Expression::LogicalExpression(l) if l.operator != L::Coalesce => {
                let ((a, b), (c, d)) = (self.proves(&l.left), self.proves(&l.right));
                match l.operator {
                    L::And => yes = [a, c].concat(),
                    _ => no = [b, d].concat(),
                }
            }
            Expression::BinaryExpression(b) => {
                let (x, other) = if is_null(&b.left).is_some() { (&b.right, &b.left) } else { (&b.left, &b.right) };
                let literal = matches!(other.without_parentheses(), Expression::StringLiteral(_) | Expression::NumericLiteral(_) | Expression::BooleanLiteral(_));
                match b.operator {
                    B::StrictInequality | B::Inequality if is_null(other).is_some() => self.facts_of(x, &mut yes),
                    B::StrictEquality | B::Equality if is_null(other).is_some() => self.facts_of(x, &mut no),
                    B::StrictEquality if literal => self.facts_of(x, &mut yes),
                    B::StrictInequality if literal => self.facts_of(x, &mut no),
                    _ => {}
                }
            }
            x => self.facts_of(x, &mut yes),
        }
        (yes, no)
    }
    pub fn learn(&mut self, f: Vec<Fact>) {
        self.frame.facts.extend(f);
    }
    /// Something new was put there, which is there or not.
    fn changed(&mut self, target: Option<(String, Changes)>, there: bool) {
        let Some((path, changes)) = target else { return };
        self.frame.killed.push(path.clone());
        self.forget(self.frame.killed.len() - 1);
        if there {
            self.frame.facts.push(Fact { path, changes, deep: self.frame.deep, waits: self.frame.waits });
        }
    }
    /// Drops what no longer holds because of the changes since `mark`.
    fn forget(&mut self, mark: usize) {
        let gone = &self.frame.killed[mark..];
        self.frame.facts.retain(|f| !gone.iter().any(|g| f.path.strip_prefix(g.as_str()).is_some_and(|r| r.is_empty() || r.starts_with('.'))));
    }
    /// Compiles something for which more is known than for what follows.
    pub fn with<T>(&mut self, facts: Vec<Fact>, f: impl FnOnce(&mut Self) -> T) -> T {
        let (was, mark) = (self.frame.facts.clone(), self.frame.killed.len());
        self.learn(facts);
        let r = f(self);
        self.frame.facts = was;
        self.forget(mark);
        r
    }
    /// Code of a function that may run at another time than the code around it.
    pub fn apart<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        self.frame.deep += 1;
        // A `return` in there is not one of the component.
        let after_return = self.frame.after_return;
        let r = self.with(Vec::new(), f);
        self.frame.after_return = after_return;
        self.frame.deep -= 1;
        r
    }
    /// Code of this function that runs after an `await`.
    pub fn later<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        self.frame.waits += 1;
        let r = self.with(Vec::new(), f);
        self.frame.waits -= 1;
        r
    }
    /// Code that runs more than once: what changes at its end is not known at its start either.
    pub fn looped<T>(&mut self, f: &mut dyn FnMut(&mut Self) -> R<T>) -> R<T> {
        let mark = self.frame.killed.len();
        let was = self.frame.facts.clone();
        let mut r = self.with(Vec::new(), &mut *f);
        if self.frame.facts.len() < was.len() {
            r = self.with(Vec::new(), f);
        }
        self.forget(mark);
        r
    }

    // ---- if and loops ----

    pub fn if_(&mut self, i: &'a IfStatement<'a>) -> R<String> {
        let test = self.condition(&i.test)?;
        let (yes, no) = self.proves(&i.test);
        let was = self.frame.facts.clone();
        self.learn(yes);
        let a = self.nested(&i.consequent);
        let after = std::mem::replace(&mut self.frame.facts, was);
        self.learn(no);
        let b = i.alternate.as_ref().map(|e| self.nested(e)).transpose();
        let one = std::slice::from_ref;
        if always_returns(one(&i.consequent)) {
            // Only the other way leads on.
        } else if i.alternate.as_ref().is_some_and(|e| always_returns(one(e))) {
            self.frame.facts = after;
        } else {
            self.frame.facts.retain(|f| after.contains(f));
        }
        let mut out = format!("    if {test} {{\n{}    }}", a?);
        if let Some(b) = b? {
            out += &format!(" else {{\n{b}    }}");
        }
        Ok(out + "\n")
    }

    /// `for`, `while` and `do`, where nothing inside waits.
    pub fn loop_(&mut self, s: &'a Statement<'a>) -> R<String> {
        let label = format!("c{}_loop", self.next());
        let (body, test) = match s {
            Statement::ForOfStatement(f) => {
                let e = self.each(f)?;
                if let Some(read) = e.walk {
                    let key_expr = if e.index.is_some() { "a.key_at(at)" } else { "" };
                    let code = self.looped(&mut |c| c.scoped(|c| Ok(c.each_names(&e, &format!("a.{read}(at)"), key_expr)? + &c.inside(&label, &f.body)?)))?;
                    return Ok(format!("    {{ let a = {}; let mut at = -1f64; {} {{\n{code}    }} }}\n", e.list, walk(&label, "a")));
                }
                let code = self.looped(&mut |c| c.scoped(|c| Ok(c.each_names(&e, "x.clone()", "(i as f64)")? + &c.inside(&label, &f.body)?)))?;
                return Ok(format!("    {{ let a = {}; '{label}: for (i, x) in a.iter().enumerate() {{\n{code}    }} }}\n", e.list));
            }
            Statement::ForInStatement(f) => {
                let e = self.each_in(f)?;
                let code = self.looped(&mut |c| c.scoped(|c| Ok(c.each_names(&e, "x.clone()", "(i as f64)")? + &c.inside(&label, &f.body)?)))?;
                return Ok(format!("    {{ let a = {}; '{label}: for (i, x) in a.iter().enumerate() {{\n{code}    }} }}\n", e.list));
            }
            Statement::WhileStatement(w) => (&w.body, Some(&w.test)),
            Statement::DoWhileStatement(w) => (&w.body, Some(&w.test)),
            Statement::ForStatement(f) => (&f.body, f.test.as_ref()),
            _ => return self.fail(s.span(), "This kind of loop is not supported yet"),
        };
        self.scoped(|c| {
            let (mut start, mut next) = (String::new(), String::new());
            let mut names = Vec::new();
            if let Statement::ForStatement(f) = s {
                (start, names) = c.for_start(f)?;
            }
            // `first` is there so that `continue` still does what comes between two rounds.
            let code = c.looped(&mut |c| {
                next.clear();
                if let Statement::ForStatement(f) = s {
                    // Functions made in one round keep the value of that round.
                    next = names.iter().map(|n| format!("{n} = {n}.fresh(); ")).collect();
                    if let Some(u) = &f.update {
                        next += &c.between(u)?;
                    }
                }
                let t = match test { Some(t) => c.condition(t)?, None => "true".into() };
                let yes = match (s, test) { (Statement::DoWhileStatement(_), _) | (_, None) => Vec::new(), (_, Some(t)) => c.proves(t).0 };
                let body = c.with(yes, |c| c.inside(&label, body))?;
                Ok(match s {
                    Statement::WhileStatement(_) => format!("    '{label}: while {t} {{\n{body}    }}\n"),
                    Statement::DoWhileStatement(_) => format!("    '{label}: while {{ if first {{ first = false; true }} else {{ {t} }} }} {{\n{body}    }}\n"),
                    _ => format!("    '{label}: while {{ if first {{ first = false; }} else {{ {next}}} {t} }} {{\n{body}    }}\n"),
                })
            })?;
            if let (Some(t), false) = (test, has_break(std::slice::from_ref(body))) {
                let no = c.proves(t).1;
                c.learn(no);
            }
            if let Statement::WhileStatement(_) = s {
                return Ok(code);
            }
            Ok(format!("    {{\n{start}    let mut first = true;\n{code}    }}\n"))
        })
    }
    fn inside(&mut self, label: &str, body: &'a Statement<'a>) -> R<String> {
        self.frame.loops.push(Around::Loop(label.into()));
        let r = self.nested(body);
        self.frame.loops.pop();
        r
    }
    /// What stands before the first `;`, and the names there that change.
    pub fn for_start(&mut self, f: &'a ForStatement<'a>) -> R<(String, Vec<String>)> {
        let mut names = Vec::new();
        let code = match &f.init {
            None => String::new(),
            Some(ForStatementInit::VariableDeclaration(v)) => {
                let code = self.variables(v)?;
                for d in &v.declarations {
                    if let (VariableDeclarationKind::Let, BindingPattern::BindingIdentifier(i)) = (v.kind, &d.id) {
                        names.extend(self.local(&i.name).filter(|l| l.cell).map(|l| l.rust));
                    }
                }
                code
            }
            Some(x) => format!("    let _ = {};\n", self.expr(x.to_expression(), None)?.0),
        };
        Ok((code, names))
    }

    /// What comes between two rounds, like `i++, j--`.
    pub fn between(&mut self, e: &'a Expression<'a>) -> R<String> {
        match e {
            Expression::SequenceExpression(s) => s.expressions.iter().map(|e| self.between(e)).collect(),
            e => Ok(format!("let _ = {}; ", self.expr(e, None)?.0)),
        }
    }

    pub fn each(&mut self, f: &'a ForOfStatement<'a>) -> R<Each<'a>> {
        let like = "Such as for (const item of items) { ... }";
        let ForStatementLeft::VariableDeclaration(v) = &f.left else { return self.fail_hint(f.left.span(), "This must declare a new name", like) };
        if f.r#await || v.kind == VariableDeclarationKind::Var {
            return self.fail_hint(v.span, "This kind of for is not supported yet", like);
        }
        let id = &v.declarations[0].id;
        // `for (const [k, v] of Object.entries(obj))`
        if let (BindingPattern::ArrayPattern(p), Expression::CallExpression(c)) = (id, f.right.without_parentheses()) {
            if let (Expression::StaticMemberExpression(m), None, 1..=2) = (&c.callee, &p.rest, p.elements.len()) {
                if matches!(&m.object, Expression::Identifier(i) if i.name == "Object") && m.property.name == "entries" && c.arguments.len() == 1 {
                    if let Some(arg) = c.arguments[0].as_expression() {
                        let index = p.elements[0].as_ref();
                        let name = p.elements.get(1).and_then(|x| x.as_ref());
                        let (code, t) = self.expr(arg, None)?;
                        match t {
                            Ty::Dict(val_ty) => {
                                return Ok(Each { list: code, walk: Some("value_at"), item: (*val_ty).clone(), index_ty: Ty::Str, kind: v.kind, name, index });
                            }
                            Ty::Object(oid) => {
                                self.listed.push(oid);
                                let all = self.objects[oid].fields.clone();
                                let fields: Vec<(String, Ty)> = Self::listed_order(all.iter().map(|f| f.0.clone())).iter().filter_map(|n| all.iter().find(|f| f.0 == *n).cloned()).collect();
                                let optional = self.objects[oid].optional.clone();
                                if fields.is_empty() {
                                    return self.fail(arg.span(), "Object.entries needs an object with at least one field");
                                }
                                let mut elem = fields[0].1.clone();
                                for (_, ft) in &fields[1..] {
                                    let merged = match (&elem, ft) {
                                        (a, b) if a == b => Some(a.clone()),
                                        (Ty::Opt(a, na), Ty::Opt(b, nb)) if a == b => Some(Ty::Opt(a.clone(), na.and(*nb))),
                                        (Ty::Opt(a, na), b) if **a == *b => Some(Ty::Opt(a.clone(), *na)),
                                        (a, Ty::Opt(b, nb)) if *a == **b => Some(Ty::Opt(b.clone(), *nb)),
                                        _ => None,
                                    };
                                    let Some(m) = merged else {
                                        return self.fail_hint(arg.span(), "Object.entries needs all fields of the object to have the same type", "Lists in Recur can only hold one type of value");
                                    };
                                    elem = m;
                                }
                                let re = self.rust(&elem);
                                let mut body = format!("let o = {code}; let m = JsMap::<Str, {re}>::new(); ");
                                for (fname, ft) in &fields {
                                    let lit = literal(fname);
                                    let read = format!("o.f_{}.clone()", ident(fname));
                                    if optional.contains(fname) {
                                        body += &format!("match {read} {{ Some(v) => {{ let _ = m.set({lit}, Some(v)); }}, None => {{}} }} ");
                                    } else {
                                        let val = self.coerce(read, ft, &elem, arg.span())?;
                                        body += &format!("let _ = m.set({lit}, {val}); ");
                                    }
                                }
                                return Ok(Each { list: format!("{{ {body}m }}"), walk: Some("value_at"), item: elem, index_ty: Ty::Str, kind: v.kind, name, index });
                            }
                            _ => return self.fail(arg.span(), format!("Object.entries expects an object, but got {}", self.show(&t))),
                        }
                    }
                }
            }
        }
        let (mut name, mut index, mut list) = (Some(id), None, &f.right);
        if let (BindingPattern::ArrayPattern(p), Expression::CallExpression(c)) = (id, f.right.without_parentheses()) {
            if let (Expression::StaticMemberExpression(m), None, 1..=2) = (&c.callee, &p.rest, p.elements.len()) {
                if m.property.name == "entries" && c.arguments.is_empty() {
                    index = p.elements[0].as_ref();
                    name = p.elements.get(1).and_then(|x| x.as_ref());
                    list = &m.object;
                }
            }
        }
        let (code, t) = self.expr(list, None)?;
        if let (Ty::Set(_), Some(_)) = (&t, index) {
            return self.fail_hint(list.span(), "for...of over the entries of a Set is not supported yet", "Use for (const value of set)");
        }
        if let (Ty::Map(k, val), Some(_)) = (&t, index) {
            return Ok(Each { list: code, walk: Some("value_at"), item: (**val).clone(), index_ty: (**k).clone(), kind: v.kind, name, index });
        }
        // Loops over a Set or Map see what the loop itself adds and takes away.
        let mut walk = matches!(t, Ty::Set(_)).then_some("key_at");
        let (list, item) = match &t {
            Ty::Array(i) => (code, (**i).clone()),
            Ty::Set(i) => (code, (**i).clone()),
            Ty::Iter(i) => {
                let of = [(".to_list()", "key_at"), (".keys_list()", "key_at"), (".values_list()", "value_at")].into_iter().find_map(|(end, read)| Some((code.strip_suffix(end)?.to_string(), read)));
                walk = of.as_ref().map(|o| o.1);
                (of.map_or(code, |o| o.0), (**i).clone())
            }
            Ty::Str => (format!("chars(&{code})"), Ty::Str),
            Ty::Opt(..) => return self.perhaps_nothing(list.span(), &t),
            _ => {
                let s = self.show(&t);
                return self.fail(list.span(), format!("Cannot loop over {s}. Lists, Sets, Map keys/values and strings work"));
            }
        };
        Ok(Each { list, walk, item, index_ty: Ty::Num, kind: v.kind, name, index })
    }
    pub fn each_in(&mut self, f: &'a ForInStatement<'a>) -> R<Each<'a>> {
        let like = "Such as for (const key in item) { ... }";
        let ForStatementLeft::VariableDeclaration(v) = &f.left else { return self.fail_hint(f.left.span(), "This must declare a new name", like) };
        if v.kind == VariableDeclarationKind::Var {
            return self.fail_hint(v.span, "This kind of for is not supported yet", like);
        }
        let id = &v.declarations[0].id;
        if !matches!(id, BindingPattern::BindingIdentifier(_)) {
            return self.fail_hint(id.span(), "for...in needs a single variable name", like);
        }
        let (code, t) = self.expr(&f.right, None)?;
        let list = match &t {
            Ty::Object(obj_id) => self.object_keys_code(code, *obj_id),
            Ty::Opt(..) => return self.perhaps_nothing(f.right.span(), &t),
            _ => {
                let s = self.show(&t);
                return self.fail_hint(f.right.span(), format!("for...in expects an object, but got {s}"), "Use for...of for lists, Sets, Maps and strings");
            }
        };
        Ok(Each { list, walk: None, item: Ty::Str, index_ty: Ty::Num, kind: v.kind, name: Some(id), index: None })
    }
    pub fn each_names(&mut self, e: &Each<'a>, value: &str, index: &str) -> R<String> {
        let mut out = String::new();
        if let Some(p) = e.index {
            out += &self.declared(p, e.kind, index.into(), &e.index_ty)?;
        }
        if let Some(p) = e.name {
            out += &self.declared(p, e.kind, value.into(), &e.item)?;
        }
        Ok(out)
    }

    pub fn switch(&mut self, s: &'a SwitchStatement<'a>) -> R<String> {
        let label = format!("o{}", self.next());
        let code = self.cases(s, &mut |c, b| {
            c.frame.loops.push(Around::Switch(label.clone()));
            let r = c.block(b);
            c.frame.loops.pop();
            r
        })?;
        Ok(format!("    '{label}: {{ {code}    }}\n"))
    }
    /// A chain of `if` for the cases. `body` compiles the statements of one.
    pub fn cases(&mut self, s: &'a SwitchStatement<'a>, body: &mut dyn FnMut(&mut Self, &'a [Statement<'a>]) -> R<String>) -> R<String> {
        let (code, t) = self.expr(&s.discriminant, None)?;
        if !matches!(match &t { Ty::Opt(t, _) => &**t, t => t }, Ty::Num | Ty::Str | Ty::Bool) {
            let n = self.show(&t);
            return self.fail(s.discriminant.span(), format!("Cannot switch on {n}. string, number and boolean work"));
        }
        let v = format!("o{}", self.next());
        let (mut out, mut other) = (format!("let {v} = {code};\n    "), None);
        let (mut tests, mut default) = (Vec::new(), false);
        for (i, c) in s.cases.iter().enumerate() {
            match &c.test {
                Some(x) => tests.push(format!("{v} == {}", self.expr_as(x, &t)?)),
                None => default = true,
            }
            let last = i + 1 == s.cases.len();
            if c.consequent.is_empty() && !last {
                continue;
            }
            if !last && !always_returns(&c.consequent) {
                return self.fail_hint(Span::new(c.span.start, c.span.start + 4), "This case has no break, so it would go on into the next case", "Add break or return at the end of the case");
            }
            let b = self.with(Vec::new(), |x| x.scoped(|x| body(x, &c.consequent)))?;
            if std::mem::take(&mut default) { other = Some(b) } else { out += &format!("if {} {{\n{b}    }} else ", tests.join(" || ")) }
            tests.clear();
        }
        Ok(out + &format!("{{\n{}    }}\n", other.unwrap_or_default()))
    }

    pub fn jump(&mut self, s: &'a Statement<'a>) -> R<String> {
        let (word, label, goes_on) = match s {
            Statement::BreakStatement(b) => ("break", &b.label, false),
            Statement::ContinueStatement(c) => ("continue", &c.label, true),
            _ => unreachable!(),
        };
        if label.is_some() {
            return self.fail_hint(s.span(), format!("{word} with a label is not supported yet"), "Move the inner loop into a function and use return");
        }
        let at = self.frame.loops.iter().rev().find(|l| !goes_on || !matches!(l, Around::Switch(_) | Around::Later { again: None, .. })).cloned();
        match at {
            None => self.fail(s.span(), format!("{word} only works inside a loop")),
            Some(Around::Loop(l) | Around::Switch(l)) => Ok(format!("    {word} '{l};\n")),
            Some(Around::Later { again, done, finals }) => go_back(self, if goes_on { again } else { done }, finals),
        }
    }

    // ---- `?.` ----

    pub fn chain(&mut self, c: &'a ChainExpression<'a>) -> R<(String, Ty)> {
        self.chained(&c.expression, &optional(&c.expression))
    }
    fn chained(&mut self, e: &'a ChainElement<'a>, objects: &[&'a Expression<'a>]) -> R<(String, Ty)> {
        let Some((o, rest)) = objects.split_first() else {
            return match e {
                ChainElement::CallExpression(c) => self.call(c, false, None),
                ChainElement::StaticMemberExpression(m) => self.member(m),
                ChainElement::ComputedMemberExpression(m) => self.index(m),
                e => self.fail(e.span(), "This use of ?. is not supported yet"),
            };
        };
        let checked = self.is_known(o);
        let (code, t) = self.expr(o, None)?;
        match t {
            // Whether an element is there is looked at when it is asked for something.
            Ty::Spot => self.chained(e, rest),
            Ty::Opt(t, _) => {
                let v = self.hidden("there", (*t).clone());
                self.given.push((o.span(), v.clone()));
                let r = self.chained(e, rest);
                self.given.pop();
                let (inside, r) = r?;
                if r == Ty::Void {
                    return Ok((format!("(match {code} {{ Some({v}) => {{ let _ = {inside}; }} None => {{}} }})"), Ty::Void));
                }
                let (some, r) = match r { Ty::Opt(t, n) => (inside, Ty::Opt(t, n.and(Nil::Undefined))), t => (format!("Some({inside})"), t.opt(Nil::Undefined)) };
                let Ty::Opt(kept, _) = &r else { return self.fail(e.span(), format!("?. cannot be used to get {} yet", self.show(&r))) };
                Ok((format!("(match {code} {{ Some({v}) => {some}, None => {} }})", self.nothing(kept)), r))
            }
            _ if checked => self.chained(e, rest),
            t => {
                let s = self.show(&t);
                self.fail_hint(o.span(), format!("This does not need ?. after it, because it is {s}, which always has a value"), "Use . instead")
            }
        }
    }
}

/// Everything in `a?.b.c?.d` with `?.` behind it, from the left.
fn optional<'b, 'a>(e: &'b ChainElement<'a>) -> Vec<&'b Expression<'a>> {
    fn of<'b, 'a>(e: &'b Expression<'a>, out: &mut Vec<&'b Expression<'a>>) {
        let (inside, there) = match e {
            Expression::StaticMemberExpression(m) => (&m.object, m.optional),
            Expression::ComputedMemberExpression(m) => (&m.object, m.optional),
            Expression::CallExpression(c) => (&c.callee, c.optional),
            Expression::TSNonNullExpression(x) => (&x.expression, false),
            _ => return,
        };
        of(inside, out);
        if there {
            out.push(inside);
        }
    }
    let mut out = Vec::new();
    let (inside, there) = match e {
        ChainElement::StaticMemberExpression(m) => (&m.object, m.optional),
        ChainElement::ComputedMemberExpression(m) => (&m.object, m.optional),
        ChainElement::CallExpression(c) => (&c.callee, c.optional),
        _ => return out,
    };
    of(inside, &mut out);
    if there {
        out.push(inside);
    }
    out
}

/// Whether a `break` in here leaves what these statements stand in.
pub fn has_break(s: &[Statement]) -> bool {
    s.iter().any(|s| match s {
        Statement::BreakStatement(_) => true,
        Statement::BlockStatement(b) => has_break(&b.body),
        Statement::IfStatement(i) => has_break(std::slice::from_ref(&i.consequent)) || i.alternate.as_ref().is_some_and(|a| has_break(std::slice::from_ref(a))),
        Statement::TryStatement(t) => has_break(&t.block.body) || t.handler.as_ref().is_some_and(|h| has_break(&h.body.body)),
        _ => false,
    })
}
