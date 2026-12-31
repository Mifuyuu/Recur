//! What is known at a place in the code from the checks around it, loops, `switch` and `?.`.
use crate::later::go_back;
use crate::types::{Nil, TagLit, Ty, UnionInfo, VariantInfo};
use crate::ui::{Compiler, R};
use oxc_ast::ast::*;
use oxc_span::{GetSpan, Span};
use oxc_syntax::operator::{BinaryOperator as B, LogicalOperator as L, UnaryOperator as U};

/// Something that is known at a place in the code.
#[derive(Clone, PartialEq)]
pub struct Fact {
    /// Its name in Rust, and the fields that lead to it.
    path: String,
    kind: FactKind,
    changes: Changes,
    deep: usize,
    waits: usize,
}
#[derive(Clone, PartialEq)]
enum FactKind {
    /// Known to be non-null/defined (e.g. after `if (x === null) return`).
    Present,
    /// Discriminated union at `path` is known not to have this tag value.
    NotTag(TagLit),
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

/// Whether a path is `of` or something in it.
fn within(path: &str, of: &str) -> bool {
    path.strip_prefix(of).is_some_and(|r| r.is_empty() || r.starts_with('.'))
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
    /// Best-effort read-only type lookup for local variables and member chains, used for flow narrowing.
    fn expr_type_readonly(&self, e: &Expression) -> Option<Ty> {
        let t = match e.without_parentheses() {
            Expression::Identifier(i) => self.frame.scopes.iter().rev().find_map(|s| s.get(i.name.as_str())).map(|l| l.ty.clone())?,
            Expression::StaticMemberExpression(m) => {
                let ot = self.expr_type_readonly(&m.object)?;
                let name = m.property.name.as_str();
                match ot {
                    Ty::Object(idx) => self.objects[idx].fields.iter().find(|f| f.0 == name).map(|f| f.1.clone())?,
                    Ty::Ref(inner) if name == "current" => (*inner).clone(),
                    _ => return None,
                }
            }
            Expression::TSNonNullExpression(x) => match self.expr_type_readonly(&x.expression)? {
                Ty::Opt(inner, _) => (*inner).clone(),
                other => other,
            },
            _ => return None,
        };
        match t {
            Ty::Opt(inner, _) if self.is_known(e) => Some((*inner).clone()),
            other => Some(other),
        }
    }
    /// Returns the discriminated union info and path of `obj` if `obj.<tag_field>` is its discriminant.
    /// Unwraps `Ty::Opt` so compound checks like `x && x.tag === "a"` and `x?.tag === "a"` can narrow too.
    fn union_for(&self, obj: &Expression, tag_field: &str) -> Option<(&UnionInfo, String, Changes)> {
        let (path, changes) = self.path(obj)?;
        let idx = match self.expr_type_readonly(obj)? {
            Ty::Object(idx) => idx,
            Ty::Opt(inner, _) => match &*inner { Ty::Object(idx) => *idx, _ => return None },
            _ => return None,
        };
        let info = self.objects[idx].union.as_ref()?;
        (info.tag_field == tag_field).then_some((info, path, changes))
    }
    /// If `x` reads the tag of a union: `yes` gets a `NotTag` for every variant that `is` is not true of, and `no` for the others.
    fn union_narrow_facts(&self, x: &Expression, is: &dyn Fn(&TagLit) -> bool, yes: &mut Vec<Fact>, no: &mut Vec<Fact>) {
        let Some((info, path, changes)) = Self::member_of(x).and_then(|m| self.union_for(&m.object, m.property.name.as_str())) else { return };
        for v in &info.variants {
            let out = if is(&v.tag) { &mut *no } else { &mut *yes };
            out.push(Fact { path: path.clone(), kind: FactKind::NotTag(v.tag.clone()), changes, deep: self.frame.deep, waits: self.frame.waits });
        }
    }
    /// The variants of the union `i`, which `e` reads, that are left with what is known here.
    fn variants_left(&self, e: &Expression, i: usize) -> Vec<&VariantInfo> {
        let path = self.path(e).map(|p| p.0);
        let gone = |v: &VariantInfo| self.frame.facts.iter().any(|f| path.as_ref() == Some(&f.path) && matches!(&f.kind, FactKind::NotTag(t) if *t == v.tag) && self.fact_live(f));
        self.objects[i].union.iter().flat_map(|u| &u.variants).filter(|v| !gone(v)).collect()
    }
    /// Remembers which variants of a union are left where one is read, for whoever takes the value.
    pub fn note_kinds(&mut self, e: &Expression, t: &Ty) {
        let i = match t { Ty::Object(i) => *i, Ty::Opt(t, _) => match **t { Ty::Object(i) => i, _ => return }, _ => return };
        if self.objects[i].union.is_some() && self.path(e).is_some() {
            let left = self.variants_left(e, i).into_iter().map(|v| v.tag.clone()).collect();
            self.kinds.insert(self.at(e.span()), left);
        }
    }
    /// If `e` is a field that all variants left of a union must have: whether it can be `null`.
    fn sure_field(&self, e: &Expression) -> Option<bool> {
        let Expression::StaticMemberExpression(m) = e.without_parentheses() else { return None };
        let Ty::Object(i) = self.expr_type_readonly(&m.object)? else { return None };
        let (u, field) = (self.objects[i].union.as_ref()?, m.property.name.as_str());
        let left = self.variants_left(&m.object, i);
        let sure = !left.is_empty() && left.iter().all(|v| v.required.iter().any(|r| r == field));
        sure.then(|| u.nulls.iter().any(|n| n == field))
    }
    pub fn is_there_or_null(&self, e: &Expression) -> bool {
        self.sure_field(e) == Some(true)
    }
    /// Whether a `switch` covers every variant of a discriminated union (even without `default:`).
    pub fn switch_exhaustive(&self, s: &SwitchStatement<'a>) -> bool {
        // Its names are only known while the code around it is compiled.
        if let Some(c) = self.covered.get(&self.at(s.span)) {
            return *c;
        }
        let Expression::StaticMemberExpression(m) = s.discriminant.without_parentheses() else { return false };
        if self.union_for(&m.object, m.property.name.as_str()).is_none() {
            return false;
        }
        let Some(Ty::Object(i)) = self.expr_type_readonly(&m.object) else { return false };
        let handled: Vec<TagLit> = s.cases.iter().filter_map(|c| self.tag_value(c.test.as_ref()?)).collect();
        self.variants_left(&m.object, i).iter().all(|v| handled.contains(&v.tag))
    }
    /// Whether this is about the variant of something that other functions can change too.
    fn loose(&self, f: &Fact) -> bool {
        matches!(f.kind, FactKind::NotTag(_)) && (f.changes == Changes::Anywhere || self.frame.shared.iter().any(|s| within(&f.path, s)))
    }
    /// A function of the app runs here. After that, what it can reach may be another variant of a union.
    pub fn others_run(&mut self, at: Span) {
        self.ran.insert(self.at(at));
        let gone: Vec<String> = self.frame.facts.iter().filter(|f| self.loose(f)).map(|f| f.path.clone()).collect();
        gone.into_iter().for_each(|p| self.changed(Some((p, Changes::Here)), false));
    }
    /// Drops what is known about the variables with these names.
    pub fn unsure(&mut self, names: &[&str]) {
        let gone: Vec<String> = names.iter().filter_map(|n| self.frame.scopes.iter().rev().find_map(|s| s.get(*n))).map(|l| l.rust.clone()).collect();
        self.frame.facts.retain(|f| !gone.iter().any(|g| within(&f.path, g)));
    }
    /// Whether nothing after these statements runs.
    pub fn returns_all(&self, s: &[Statement<'a>]) -> bool {
        s.iter().any(|s| match s {
            Statement::ReturnStatement(_) | Statement::ThrowStatement(_) | Statement::BreakStatement(_) | Statement::ContinueStatement(_) => true,
            Statement::WhileStatement(w) => matches!(w.test.without_parentheses(), Expression::BooleanLiteral(b) if b.value) && !has_break(std::slice::from_ref(&w.body)),
            Statement::ForStatement(f) => f.test.is_none() && !has_break(std::slice::from_ref(&f.body)),
            Statement::SwitchStatement(x) => {
                let ends = |c: &SwitchCase| self.returns_all(&c.consequent) && !has_break(&c.consequent);
                let covers_all = x.cases.iter().any(|c| c.test.is_none()) || self.switch_exhaustive(x);
                covers_all && x.cases.last().is_some_and(ends) && x.cases.iter().all(|c| c.consequent.is_empty() || ends(c))
            }
            Statement::TryStatement(t) => self.returns_all(&t.block.body) && t.handler.as_ref().map_or(true, |h| self.returns_all(&h.body.body)),
            Statement::BlockStatement(b) => self.returns_all(&b.body),
            Statement::IfStatement(i) => i.alternate.as_ref().map_or(false, |a| self.returns_all(std::slice::from_ref(&i.consequent)) && self.returns_all(std::slice::from_ref(a))),
            _ => false,
        })
    }
    fn fact_live(&self, f: &Fact) -> bool {
        match f.changes {
            Changes::Never => true,
            Changes::Here => f.deep == self.frame.deep,
            Changes::Anywhere => (f.deep, f.waits) == (self.frame.deep, self.frame.waits),
        }
    }
    fn is_fact(&self, p: Option<(String, Changes)>) -> bool {
        p.is_some_and(|(p, _)| self.frame.facts.iter().any(|f| f.path == p && f.kind == FactKind::Present && self.fact_live(f)))
    }
    pub fn is_known(&self, e: &Expression) -> bool {
        self.is_fact(self.path(e)) || self.sure_field(e) == Some(false)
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
            out.push(Fact { path, kind: FactKind::Present, changes, deep: self.frame.deep, waits: self.frame.waits });
        }
        // In `a?.b` there is an `a` if there is a `b`.
        if let Expression::ChainExpression(c) = e.without_parentheses() {
            optional(&c.expression).into_iter().for_each(|o| self.facts_of(o, out));
        }
    }
    /// Returns the static member if `e` is `obj.prop` or `obj?.prop`.
    fn member_of<'b>(e: &'b Expression<'b>) -> Option<&'b StaticMemberExpression<'b>> {
        match e.without_parentheses() {
            Expression::StaticMemberExpression(m) => Some(m),
            Expression::ChainExpression(c) => match &c.expression {
                ChainElement::StaticMemberExpression(m) => Some(m),
                _ => None,
            },
            _ => None,
        }
    }
    /// What must be there when this is true, and when it is false.
    pub fn proves(&self, e: &Expression<'a>) -> (Vec<Fact>, Vec<Fact>) {
        let (mut yes, mut no) = (Vec::new(), Vec::new());
        match e.without_parentheses() {
            Expression::UnaryExpression(u) if u.operator == U::LogicalNot => {
                let (a, b) = self.proves(&u.argument);
                return (b, a);
            }
            Expression::LogicalExpression(l) if l.operator != L::Coalesce => {
                let ((mut a, mut b), (c, d)) = (self.proves(&l.left), self.proves(&l.right));
                let (m, from, to) = self.at(l.right.span());
                if self.ran.range((m, from, 0)..(m, to, 0)).next().is_some() {
                    a.retain(|f| !self.loose(f));
                    b.retain(|f| !self.loose(f));
                }
                match l.operator {
                    L::And => {
                        yes = [a, c].concat();
                        no = b.into_iter().filter(|f| d.contains(f)).collect();
                    }
                    _ => {
                        yes = a.into_iter().filter(|f| c.contains(f)).collect();
                        no = [b, d].concat();
                    }
                }
            }
            Expression::BinaryExpression(b) => {
                let (x, other) = if is_null(&b.left).is_some() || self.tag_value(&b.left).is_some() { (&b.right, &b.left) } else { (&b.left, &b.right) };
                match (b.operator, self.tag_value(other)) {
                    (B::StrictInequality | B::Inequality, _) if is_null(other).is_some() => self.facts_of(x, &mut yes),
                    (B::StrictEquality | B::Equality, _) if is_null(other).is_some() => self.facts_of(x, &mut no),
                    (B::StrictEquality | B::StrictInequality, Some(tag)) => {
                        let (same, differs) = if b.operator == B::StrictEquality { (&mut yes, &mut no) } else { (&mut no, &mut yes) };
                        self.facts_of(x, same);
                        self.union_narrow_facts(x, &|t| *t == tag, same, differs);
                    }
                    _ => {}
                }
            }
            x => {
                self.facts_of(x, &mut yes);
                self.union_narrow_facts(x, &TagLit::truthy, &mut yes, &mut no);
            }
        }
        (yes, no)
    }
    pub fn learn(&mut self, f: Vec<Fact>) {
        self.frame.facts.extend(f);
    }
    /// Something new was put there, which is there or not.
    fn changed(&mut self, target: Option<(String, Changes)>, there: bool) {
        let Some((path, changes)) = target else { return };
        if changes == Changes::Anywhere {
            self.frame.shared.push(path.clone());
        }
        self.frame.killed.push(path.clone());
        self.forget(self.frame.killed.len() - 1);
        if there {
            self.frame.facts.push(Fact { path, kind: FactKind::Present, changes, deep: self.frame.deep, waits: self.frame.waits });
        }
    }
    /// Drops what no longer holds because of the changes since `mark`.
    fn forget(&mut self, mark: usize) {
        let gone = &self.frame.killed[mark..];
        self.frame.facts.retain(|f| !gone.iter().any(|g| within(&f.path, g)));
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
        let r = self.with(Vec::new(), |c| {
            c.others_run(Span::new(0, 0));
            f(c)
        });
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
        if self.returns_all(one(&i.consequent)) {
            // Only the other way leads on.
        } else if i.alternate.as_ref().is_some_and(|e| self.returns_all(one(e))) {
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
                        let (list, item) = match &t {
                            Ty::Dict(v) => (code, (**v).clone()),
                            Ty::Object(i) => {
                                let v = self.field_type(*i, "Object.entries", arg.span())?;
                                (self.coerce(code, &t, &Ty::Dict(std::rc::Rc::new(v.clone())), arg.span())?, v)
                            }
                            Ty::Opt(..) => return self.perhaps_nothing(arg.span(), &t),
                            _ => return self.fail(arg.span(), format!("Object.entries expects an object, but got {}", self.show(&t))),
                        };
                        return Ok(Each { list, walk: Some("value_at"), item, index_ty: Ty::Str, kind: v.kind, name, index });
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
            Ty::Dict(_) => format!("{code}.keys_list()"),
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
        let covers = self.switch_exhaustive(s);
        self.covered.insert(self.at(s.span), covers);
        let all_tags: Vec<Option<TagLit>> = s.cases.iter().filter_map(|c| c.test.as_ref()).map(|x| self.tag_value(x)).collect();
        let v = format!("o{}", self.next());
        let (mut out, mut other) = (format!("let {v} = {code};\n    "), None);
        let mut arms: Vec<(String, String)> = Vec::new();
        let (mut tests, mut case_tags, mut default) = (Vec::new(), Vec::new(), false);
        for (i, c) in s.cases.iter().enumerate() {
            match &c.test {
                Some(x) => {
                    tests.push(format!("{v} == {}", self.expr_as(x, &t)?));
                    case_tags.push(self.tag_value(x));
                }
                None => default = true,
            }
            let last = i + 1 == s.cases.len();
            if c.consequent.is_empty() && !last {
                continue;
            }
            let mut case_facts = Vec::new();
            // A case that is not written out may be any of them.
            if default || !case_tags.contains(&None) {
                let here = |t: &TagLit| case_tags.iter().any(|c| c.as_ref() == Some(t)) || (default && !all_tags.iter().any(|c| c.as_ref() == Some(t)));
                self.union_narrow_facts(&s.discriminant, &here, &mut case_facts, &mut Vec::new());
            }
            let b = self.with(case_facts, |x| x.scoped(|x| body(x, &c.consequent)));
            if !last && !self.returns_all(&c.consequent) {
                return self.fail_hint(Span::new(c.span.start, c.span.start + 4), "This case has no break, so it would go on into the next case", "Add break or return at the end of the case");
            }
            let b = b?;
            if std::mem::take(&mut default) {
                other = Some(b);
            } else {
                arms.push((tests.join(" || "), b));
            }
            tests.clear();
            case_tags.clear();
        }
        if other.is_none() && covers {
            if let Some((_, b)) = arms.pop() {
                other = Some(b);
            }
        }
        for (cond, b) in arms {
            out += &format!("if {cond} {{\n{b}    }} else ");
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
            Ty::Spot => {
                let (inside, t) = self.chained(e, rest)?;
                if t == Ty::Void {
                    return Ok((inside, t));
                }
                Ok((format!("(if {code}.is_there() {{ Some({inside}) }} else {{ None }})"), t.opt(Nil::Undefined)))
            }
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
