//! Expressions. Each becomes a Rust expression that owns its value.
use crate::diag::closest;
use crate::flow::{is_null, walk};
use crate::types::{expr_tag_lit, ident, key_name, plain_word, Ev, Nil, TagLit, Ty, VariantInfo};
use crate::ui::{Compiler, FnLike, Ret, Sig, R};
use oxc_ast::ast::*;
use oxc_span::{GetSpan, Span};
use oxc_syntax::operator::{BinaryOperator as B, LogicalOperator as L, UnaryOperator as U};
use std::collections::BTreeMap;

pub fn number(n: f64) -> String {
    if n.is_infinite() { "f64::INFINITY".into() } else { format!("{n:?}f64") }
}
pub fn literal(s: &str) -> String {
    format!("Str::Static({s:?})")
}

impl<'a> Compiler<'a> {
    pub fn expr_as(&mut self, e: &'a Expression<'a>, want: &Ty) -> R<String> {
        let (c, t) = self.expr(e, Some(want))?;
        self.coerce(c, &t, want, e.span())
    }

    /// Something used as a yes/no question.
    pub fn condition(&mut self, e: &'a Expression<'a>) -> R<String> {
        let (c, t) = self.expr(e, Some(&Ty::Bool))?;
        self.truth(c, &t, e.span())
    }
    /// The same for what stands before `&&` in a page, where React shows a 0 and not nothing.
    pub fn shown_condition(&mut self, e: &'a Expression<'a>) -> R<String> {
        if let Expression::LogicalExpression(l) = e.without_parentheses() {
            if l.operator == L::And {
                let a = self.shown_condition(&l.left)?;
                let yes = self.proves(&l.left).0;
                return Ok(format!("({a} && {})", self.with(yes, |c| c.shown_condition(&l.right))?));
            }
        }
        let (c, t) = self.expr(e, Some(&Ty::Bool))?;
        match &t {
            Ty::Num => self.coerce(c, &t, &Ty::Bool, e.span()),
            Ty::Opt(i, _) if **i == Ty::Num => {
                let s = self.show(&t);
                self.fail_hint(e.span(), format!("This must be boolean, but it is {s}"), "React would show a 0 on the screen here. Write the condition out, such as n != null && n > 0")
            }
            t => self.truth(c, t, e.span()),
        }
    }
    /// `a ?? b`, where `a` was read already.
    fn or_else(&mut self, l: &'a LogicalExpression<'a>, a: String, t: Ty, want: Option<&Ty>) -> R<(String, Ty)> {
        match &t {
            Ty::Nil(_) => self.branched(|c| c.expr(&l.right, want)),
            Ty::Opt(i, _) => {
                let (b, tb) = self.branched(|c| c.expr(&l.right, Some(i)))?;
                // `a ?? b ?? c`: `b` may be nothing as well.
                let (some, out) = match &tb { Ty::Opt(_, n) | Ty::Nil(n) => ("Some(v)", Ty::Opt(i.clone(), *n)), _ => ("v", (**i).clone()) };
                let b = self.coerce(b, &tb, &out, l.right.span())?;
                Ok((format!("(match {a} {{ Some(v) => {some}, None => {b} }})"), out))
            }
            _ if self.is_known(&l.left) => Ok((a, t)),
            _ => {
                let s = self.show(&t);
                self.fail_hint(l.span, format!("This does not need ?? after it, because it is {s}, which always has a value"), "Remove ?? and the value after it")
            }
        }
    }
    fn truth(&mut self, code: String, t: &Ty, span: Span) -> R<String> {
        match t {
            Ty::Opt(t, _) if **t == Ty::Bool => Ok(format!("({code} == Some(true))")),
            Ty::Opt(i, _) if matches!(**i, Ty::Num | Ty::Str) => Ok(format!("(match {code} {{ Some(v) => {}, None => false }})", self.truth("v".into(), i, span)?)),
            Ty::Opt(..) => Ok(format!("{code}.is_some()")),
            Ty::Str => Ok(format!("!{code}.is_empty()")),
            Ty::Num => Ok(format!("{{ let v = {code}; ((v != 0f64) && !f64::is_nan(v)) }}")),
            t => self.coerce(code, t, &Ty::Bool, span),
        }
    }

    pub fn expr(&mut self, e: &'a Expression<'a>, want: Option<&Ty>) -> R<(String, Ty)> {
        let span = e.span();
        if let Some((_, v)) = self.given.iter().rev().find(|g| g.0 == span).cloned() {
            let t = self.local(&format!("\0{v}")).unwrap().ty;
            return Ok((if t.is_copy() { v } else { format!("{v}.clone()") }, t));
        }
        // Whoever takes nothing also takes something. What may be nothing itself hears of both.
        let want = match want {
            Some(Ty::Opt(t, _)) if !matches!(e.without_parentheses(), Expression::NullLiteral(_) | Expression::Identifier(_) | Expression::ConditionalExpression(_) | Expression::LogicalExpression(_)) => Some(&**t),
            w => w,
        };
        let (code, t) = self.plain_expr(e, want)?;
        self.note_kinds(e, &t);
        match t {
            // `(x)` was dealt with inside.
            Ty::Opt(t, _) if !matches!(e, Expression::ParenthesizedExpression(_)) && self.is_known(e) => Ok((format!("known({code})"), (*t).clone())),
            Ty::Opt(t, Nil::Both) if self.is_there_or_null(e) => Ok((code, Ty::Opt(t, Nil::Null))),
            t => Ok((code, t)),
        }
    }
    fn plain_expr(&mut self, e: &'a Expression<'a>, want: Option<&Ty>) -> R<(String, Ty)> {
        let span = e.span();
        match e {
            Expression::ParenthesizedExpression(p) => self.expr(&p.expression, want),
            Expression::NumericLiteral(n) => Ok((number(n.value), Ty::Num)),
            Expression::BooleanLiteral(b) => Ok((b.value.to_string(), Ty::Bool)),
            Expression::StringLiteral(s) => {
                let Some(t) = s.value.as_str() else { return self.fail(span, "This text has an incomplete character code") };
                self.check_glyphs(t, span);
                Ok((literal(t), Ty::Str))
            }
            Expression::TemplateLiteral(t) => {
                let mut parts = Vec::new();
                for (i, q) in t.quasis.iter().enumerate() {
                    if let Some(s) = q.value.cooked.and_then(|c| c.as_str()) {
                        if !s.is_empty() {
                            self.check_glyphs(s, q.span);
                            parts.push(Part::Text(s.to_string()));
                        }
                    }
                    if let Some(x) = t.expressions.get(i) {
                        parts.push(self.text_part(x)?);
                    }
                }
                Ok((join(parts), Ty::Str))
            }
            Expression::Identifier(i) if i.name == "undefined" => Ok(self.null(Nil::Undefined, want)),
            Expression::Identifier(i) => self.name(&i.name, span),
            Expression::UnaryExpression(u) => match u.operator {
                U::LogicalNot => Ok((format!("(!{})", self.condition(&u.argument)?), Ty::Bool)),
                U::UnaryNegation => Ok((format!("(-{})", self.expr_as(&u.argument, &Ty::Num)?), Ty::Num)),
                U::UnaryPlus => Ok((self.expr_as(&u.argument, &Ty::Num)?, Ty::Num)),
                _ => self.fail(span, format!("{} is not supported yet", u.operator.as_str())),
            },
            Expression::BinaryExpression(b) => self.binary(b),
            Expression::LogicalExpression(l) => {
                if want == Some(&Ty::Bool) && l.operator != L::Coalesce {
                    let a = self.condition(&l.left)?;
                    let (yes, no) = self.proves(&l.left);
                    let (op, known) = if l.operator == L::And { ("&&", yes) } else { ("||", no) };
                    let b = self.branched(|c| c.with(known, |c| c.condition(&l.right)))?;
                    return Ok((format!("({a} {op} {b})"), Ty::Bool));
                }
                let (a, t) = self.expr(&l.left, None)?;
                let (yes, no) = self.proves(&l.left);
                match (l.operator, &t) {
                    (L::Coalesce, _) => self.or_else(l, a, t, want),
                    // `name || "nobody"`
                    (L::Or, Ty::Str | Ty::Num) => {
                        let b = self.branched(|c| c.expr_as(&l.right, &t))?;
                        let empty = if t == Ty::Str { "(str_len(&a) == 0f64)" } else { "((a == 0f64) || f64::is_nan(a))" };
                        Ok((format!("{{ let a = {a}; if {empty} {{ {b} }} else {{ a }} }}"), t))
                    }
                    (L::Or, Ty::Opt(i, _)) if **i == Ty::Str => {
                        let b = self.branched(|c| c.expr_as(&l.right, &Ty::Str))?;
                        Ok((format!("{{ let a = (match {a} {{ Some(v) => v, None => Str::EMPTY }}); if (str_len(&a) == 0f64) {{ {b} }} else {{ a }} }}"), Ty::Str))
                    }
                    (op, _) => {
                        let a = self.truth(a, &t, l.left.span())?;
                        let (op, known) = if op == L::And { ("&&", yes) } else { ("||", no) };
                        let b = self.branched(|c| c.with(known, |c| c.condition(&l.right)))?;
                        Ok((format!("({a} {op} {b})"), Ty::Bool))
                    }
                }
            }
            Expression::ConditionalExpression(c) => {
                let test = self.condition(&c.test)?;
                let (yes, no) = self.proves(&c.test);
                let (a, ta) = self.branched(|x| x.with(yes, |x| x.expr(&c.consequent, want)))?;
                let (b, tb) = self.branched(|x| x.with(no, |x| x.expr(&c.alternate, want.or(Some(&ta).filter(|t| !t.is_vague())))))?;
                let t = match (want, &ta, &tb) {
                    (Some(w), ..) => w.clone(),
                    (_, Ty::Element, Ty::Nil(_)) | (_, Ty::Nil(_), Ty::Element) => Ty::Element,
                    (_, a, Ty::Nil(n)) | (_, Ty::Nil(n), a) => a.clone().opt(*n),
                    (_, a, Ty::Opt(b, n)) if *a == **b => tb.clone().opt(*n),
                    (_, Ty::Opt(a, n), Ty::Opt(b, _)) if a == b => tb.clone().opt(*n),
                    (_, Ty::EmptyArray, _) => tb.clone(),
                    _ => ta.clone(),
                };
                let a = self.coerce(a, &ta, &t, c.consequent.span())?;
                let b = self.coerce(b, &tb, &t, c.alternate.span())?;
                Ok((format!("(if {test} {{ {a} }} else {{ {b} }})"), t))
            }
            Expression::StaticMemberExpression(m) => self.member(m),
            Expression::ComputedMemberExpression(m) => self.index(m),
            Expression::CallExpression(c) => self.call(c, want == Some(&Ty::Task), want),
            Expression::ArrowFunctionExpression(f) => {
                let l = self.arrow_like(f)?;
                self.closure(l, want)
            }
            Expression::FunctionExpression(f) => {
                let l = self.fn_like(f)?;
                self.closure(l, want)
            }
            Expression::ArrayExpression(a) => self.array(a, want),
            Expression::ObjectExpression(o) => self.object(o, want),
            Expression::JSXElement(_) | Expression::JSXFragment(_) => self.element_value(e),
            Expression::NullLiteral(_) if want == Some(&Ty::Element) => Ok(("Rc::new(|_: &mut Cx| {}) as Element".into(), Ty::Element)),
            Expression::NullLiteral(_) => Ok(self.null(Nil::Null, want)),
            Expression::AssignmentExpression(a) => self.assign(a),
            Expression::UpdateExpression(u) => {
                let op = if u.operator == oxc_syntax::operator::UpdateOperator::Increment { "+" } else { "-" };
                let p = match &u.argument {
                    SimpleAssignmentTarget::AssignmentTargetIdentifier(i) => self.name_target(i, span)?,
                    SimpleAssignmentTarget::StaticMemberExpression(m) => self.ref_target(m, span)?,
                    _ => return self.no_change(span),
                };
                let known = self.is_there(&p);
                let (now, t) = self.now(&p, known);
                if t != Ty::Num {
                    return self.fail(span, "++ and -- only work on number");
                }
                self.put(p, format!("({now} {op} 1f64)"), &Ty::Num, known, span)
            }
            Expression::ChainExpression(c) => self.chain(c),
            Expression::AwaitExpression(a) => self.awaited(a),
            Expression::NewExpression(n) => self.new_(n, want),
            // Which text it is exactly does not matter here.
            Expression::TSAsExpression(x) if x.type_annotation.span().source_text(self.source()) == "const" => self.expr(&x.expression, want),
            Expression::TSAsExpression(x) => {
                let w = self.ty(&x.type_annotation)?;
                let (c, t) = self.expr(&x.expression, Some(&w))?;
                if t != w && matches!(&w, Ty::Opt(i, _) if **i == t) {
                    return Ok((self.coerce(c, &t, &w, span)?, w));
                }
                if t != w {
                    let (a, b) = (self.show(&t), self.show(&w));
                    return self.fail_hint(span, format!("as cannot turn {a} into {b}"), "as can only name a type that already fits. Put the type on the variable or on useState<...> instead");
                }
                Ok((c, t))
            }
            Expression::TSNonNullExpression(x) => match self.expr(&x.expression, want)? {
                (c, Ty::Spot) => Ok((c, Ty::Spot)),
                (c, Ty::Opt(t, _)) => Ok((format!("known({c})"), (*t).clone())),
                (c, t) if self.is_known(&x.expression) => Ok((c, t)),
                _ => self.fail_hint(span, "This does not need !", "This value can never be null"),
            },
            Expression::RegExpLiteral(_) => self.fail(span, "Regular expressions are not supported yet"),
            Expression::TSSatisfiesExpression(_) | Expression::TSTypeAssertion(_) => {
                self.fail_hint(span, "satisfies and <type>value are not supported yet", "Put the type on the variable or on useState<...> instead")
            }
            _ => self.fail(span, "This kind of code is not supported yet"),
        }
    }

    fn no_change<T>(&mut self, span: Span) -> R<T> {
        self.fail_hint(span, "This value cannot be changed", "Only variables declared with let and ref.current can change. For lists and objects, make a new one, such as [...items, x] or { ...item, done: true }")
    }
    fn null(&self, n: Nil, want: Option<&Ty>) -> (String, Ty) {
        match want {
            Some(w @ Ty::Opt(t, m)) if n.within(*m) => (self.nothing(t), w.clone()),
            _ => ("Option::<()>::None".into(), Ty::Nil(n)),
        }
    }
    /// A variable that is about to change.
    fn name_target(&mut self, i: &'a IdentifierReference<'a>, span: Span) -> R<Place<'a>> {
        let name = i.name.as_str();
        let Some(l) = self.local(name) else {
            return match self.global(name) {
                Some(_) => self.fail_hint(span, format!("`{name}` cannot be changed, because it is declared outside of a function"), "Keep values that change in useState or useRef in a component"),
                None => self.name(name, span).map(|_| unreachable!()),
            };
        };
        if !l.cell {
            let state = self.frame.scopes.iter().any(|s| s.values().any(|x| matches!(&x.ty, Ty::Setter(t) | Ty::Dispatch(t, _) if **t == l.ty) && l.drawn && x.drawn));
            return self.fail_hint(span, format!("`{name}` cannot be changed, because it is not declared with let"), if state { "If it is state, call its setter, such as setCount(count + 1). If not, declare it with let" } else { "Declare it with let, such as let total = 0" });
        }
        if l.drawn && !self.frame.drawing {
            self.warn(span, format!("Changing `{name}` does not draw the screen again, and it goes back to its first value at every render"), Some("Keep values shown on the screen in useState, and values that only need remembering in useRef"));
        }
        Ok(Place { code: l.rust, ty: l.ty, late: l.late, of: Of::Name(i) })
    }
    fn is_there(&self, p: &Place<'a>) -> bool {
        match p.of { Of::Name(i) => self.is_known_name(i), Of::Current(m) => self.is_known_member(m) }
    }
    /// What is in a place, before it changes.
    fn now(&self, p: &Place, known: bool) -> (String, Ty) {
        let get = format!("{}.get()", p.code);
        match &p.ty {
            Ty::Opt(t, _) if known => (format!("known({get})"), (**t).clone()),
            t if p.late => (format!("known({get})"), t.clone()),
            t => (get, t.clone()),
        }
    }
    fn put(&mut self, p: Place<'a>, code: String, t: &Ty, there: bool, span: Span) -> R<(String, Ty)> {
        let v = self.coerce(code, t, &p.ty, span)?;
        let v = if p.late { format!("Some({v})") } else { v };
        match p.of { Of::Name(i) => self.changed_name(i, there), Of::Current(m) => self.changed_member(m, there) }
        Ok((format!("{{ let v = {v}; {}.put(v) }}", p.code), Ty::Void))
    }
    /// `r` of `r.current = ...`, and what it keeps.
    fn ref_target(&mut self, m: &'a StaticMemberExpression<'a>, span: Span) -> R<Place<'a>> {
        let (o, t) = self.expr(&m.object, None)?;
        match t {
            Ty::Ref(t) if m.property.name == "current" => {
                if self.frame.drawing {
                    return self.fail_hint(span, "A ref cannot be changed while rendering", "Change it in useEffect or in a button");
                }
                Ok(Place { code: o.strip_suffix(".clone()").unwrap_or(&o).into(), ty: (*t).clone(), late: false, of: Of::Current(m) })
            }
            Ty::NodeRef => self.fail_hint(span, "The ref of a tag cannot be changed", "Put ref={...} on the tag, and Recur sets it"),
            Ty::Object(_) => self.fail_hint(span, "A field of an object cannot be changed directly", "Make a new object, such as setItem({ ...item, done: true })"),
            _ => self.no_change(span),
        }
    }
    fn assign(&mut self, a: &'a AssignmentExpression<'a>) -> R<(String, Ty)> {
        use oxc_syntax::operator::AssignmentOperator as A;
        let p = match &a.left {
            AssignmentTarget::AssignmentTargetIdentifier(i) => self.name_target(i, a.span)?,
            AssignmentTarget::StaticMemberExpression(m) => self.ref_target(m, a.span)?,
            AssignmentTarget::ComputedMemberExpression(m) => {
                let (what, hint) = match self.expr(&m.object, None)?.1 {
                    Ty::Dict(_) => ("A Record", "Make a new one, such as { ...counts, [key]: value }"),
                    Ty::Object(_) => ("An object", "Make a new one, such as { ...item, done: true }"),
                    _ => ("A list", "Make a new list, such as items.map((x, i) => (i === n ? value : x))"),
                };
                return self.fail_hint(m.span, format!("{what} cannot be changed directly"), hint);
            }
            _ => return self.no_change(a.span),
        };
        if a.operator == A::Assign {
            let (v, t) = self.expr(&a.right, Some(&p.ty))?;
            let there = !matches!(t, Ty::Opt(..) | Ty::Nil(_));
            return self.put(p, v, &t, there, a.right.span());
        }
        let known = self.is_there(&p);
        let (now, t) = self.now(&p, known);
        let op = match a.operator { A::Addition => "+", A::Subtraction => "-", A::Multiplication => "*", A::Division => "/", A::Remainder => "%", o => return self.fail(a.span, format!("{} is not supported yet", o.as_str())) };
        let v = match (&t, op) {
            (Ty::Str, "+") => {
                let more = self.text_part(&a.right)?;
                join(vec![Part::Str(now), more])
            }
            (Ty::Num, _) => format!("({now} {op} {})", self.expr_as(&a.right, &Ty::Num)?),
            (Ty::Opt(..), _) => return self.perhaps_nothing(a.left.span(), &t),
            _ => {
                let s = self.show(&t);
                return self.fail(a.span, format!("{} cannot be used on {s}", a.operator.as_str()));
            }
        };
        self.put(p, v, &t, known, a.span)
    }

    /// `list[i]`
    pub fn index(&mut self, m: &'a ComputedMemberExpression<'a>) -> R<(String, Ty)> {
        let (o, t) = self.expr(&m.object, None)?;
        match &t {
            Ty::Array(i) => {
                let n = self.expr_as(&m.expression, &Ty::Num)?;
                Ok(self.maybe_item(format!("{{ let a = {o}; let i = {n}; item_at(&a, i) }}"), i))
            }
            Ty::Dict(v) => {
                let k = self.expr_as(&m.expression, &Ty::Str)?;
                Ok(self.maybe_item(format!("{{ let d = {o}; let k = {k}; d.get(&k) }}"), v))
            }
            Ty::Object(id) => {
                let (k, known) = self.computed_key(&m.expression)?;
                if let Some(name) = known {
                    return self.field(&o, &t, &name, m.expression.span());
                }
                // Any text can be the key, also one from a file, so it may not be there, as with a list.
                let all = self.field_type(*id, "[ ]", m.span)?.opt(Nil::Undefined);
                let Ty::Opt(inner, _) = &all else { unreachable!() };
                let mut chain = String::new();
                for (n, ft) in &self.objects[*id].fields {
                    let read = format!("o.f_{}.clone()", ident(n));
                    let v = if matches!(ft, Ty::Opt(..)) { read } else { format!("Some({read})") };
                    chain += &format!("if k == {} {{ {v} }} else ", literal(n));
                }
                Ok((format!("{{ let o = {o}; let k = {k}; {chain}{{ {} }} }}", self.nothing(inner)), all))
            }
            Ty::Opt(..) => self.perhaps_nothing(m.object.span(), &t),
            Ty::Str => self.fail_hint(m.span, "Getting a character with [ ] is not supported yet", "Use text.charAt(i) or text.slice(i, i + 1)"),
            _ => {
                let s = self.show(&t);
                self.fail_hint(m.span, format!("[ ] cannot get a value from {s}"), "[ ] works on lists and on objects")
            }
        }
    }
    /// Something out of a list that may not have it.
    pub(crate) fn maybe_item(&self, code: String, item: &Ty) -> (String, Ty) {
        let t = item.clone().opt(Nil::Undefined);
        (if matches!(item, Ty::Opt(..)) { format!("{code}.flatten()") } else { code }, t)
    }
    /// `inputRef.current?.focus()`
    fn spot(&mut self, o: &str, name: &str, args: &'a [Argument<'a>], span: Span) -> R<(String, Ty)> {
        if name == "getBoundingClientRect" && args.is_empty() {
            if self.frame.drawing {
                return self.fail_hint(span, "getBoundingClientRect cannot be called while rendering", "The page has no sizes yet. Call it in useEffect or in an event");
            }
            const SIDES: [&str; 6] = ["left", "top", "width", "height", "right", "bottom"];
            let t = self.object_type(Some("DOMRect".into()), SIDES.map(|s| (s.to_string(), Ty::Num)).to_vec(), Vec::new());
            let sides: String = SIDES.iter().enumerate().map(|(i, s)| format!("f_{s}: r.side({i}f64), ")).collect();
            return Ok((format!("{{ let r = {o}; {} {{ {sides}}} }}", self.rust(&t)), t));
        }
        let w = match name { "focus" => "Focus", "blur" => "Blur", "select" => "Select", "scrollIntoView" => "Show", _ => return self.fail_hint(span, format!("The ref of a tag has no {name} yet"), "Available: focus(), blur(), select(), scrollIntoView() and getBoundingClientRect()") };
        if !args.is_empty() {
            return self.fail(args[0].span(), format!("{name} takes no values here"));
        }
        if self.frame.drawing {
            return self.fail_hint(span, format!("{name} cannot be called while rendering"), "Call it in useEffect or in a button");
        }
        Ok((format!("{{ let r = {o}; r.wish({}, Wish::{w}) }}", self.frame.st), Ty::Void))
    }

    fn name(&mut self, name: &str, span: Span) -> R<(String, Ty)> {
        if let Some(l) = self.local(name) {
            if l.ty.is_event() && l.depth < self.frame.captures.len() {
                return self.fail_hint(span, format!("{name} can only be used while the event is being handled"), "Keep the value in a const first, such as const text = e.target.value");
            }
            if l.cell {
                let get = format!("{}.get()", l.rust);
                return Ok((if l.late { format!("known({get})") } else { get }, l.ty));
            }
            return Ok((if l.ty.is_copy() { l.rust } else { format!("{}.clone()", l.rust) }, l.ty));
        }
        if let Some(g) = self.global(name) {
            let st = self.frame.st;
            return match self.signature(g)? {
                Sig::Const { rust, ty } => Ok((format!("{rust}({st})"), ty)),
                Sig::Func { rust, params, ret } => {
                    if params.iter().any(|p| p.optional) {
                        return self.fail_hint(span, format!("{name} cannot be passed on as a value, because it has optional parameters"), format!("Wrap it: (x) => {name}(x)"));
                    }
                    let t = Ty::func(params.iter().map(|p| p.ty.clone()).collect(), ret);
                    let ps: String = params.iter().enumerate().map(|(i, p)| format!(", a{i}: {}", self.rust(&p.ty))).collect();
                    let args: String = (0..params.len()).map(|i| format!(", a{i}")).collect();
                    Ok((format!("{{ let f: {} = Rc::new(|st: &mut Store{ps}| {rust}(st{args})); f }}", self.rust(&t)), t))
                }
                Sig::Component { .. } => self.fail_hint(span, format!("{name} is a component"), format!("Write it as <{name} />")),
                Sig::Context { .. } => self.fail_hint(span, format!("{name} is a context"), format!("Read it with useContext({name}) or provide it with <{name}.Provider value={{...}}>")),
                Sig::Hook { .. } => self.fail_hint(span, format!("{name} is a custom hook and cannot be passed on as a value"), format!("Call it directly at the top level of a component or custom hook, such as {name}(...)")),
                Sig::Command(_) => self.fail_hint(span, format!("{name} is a native command and cannot be used as a value"), format!("Start it with startTask({name}, {{ ... }}, {{ onDone, onError }})")),
                Sig::Enum(info) => {
                    let first = info.members.first().map(|m| m.0.as_str()).unwrap_or("Member");
                    self.fail_hint(span, format!("{name} is an enum and cannot be used as a value on its own"), format!("Use one of its members, such as {name}.{first}"))
                }
            };
        }
        if self.is_hook(name, "noFolder") {
            return Ok(("PickedFolder::NONE".into(), Ty::Folder));
        }
        if self.is_hook(name, "noFile") {
            return Ok(("PickedFile::NONE".into(), Ty::File));
        }
        if self.is_hook(name, "appVersion") {
            return self.app_version(span);
        }
        if self.is_hook(name, "noTask") {
            return Ok(("JobRef::NONE".into(), Ty::Task));
        }
        match name {
            "NaN" => Ok(("f64::NAN".into(), Ty::Num)),
            "Infinity" => Ok(("f64::INFINITY".into(), Ty::Num)),
            "localStorage" | "sessionStorage" => self.fail_hint(span, format!("There is no {name}, because the app does not run in a browser"), "Keep data with saveData and read it with loadData from \"recur\""),
            "fetch" => self.fail_hint(span, "There is no fetch, because the app does not run in a browser", "Use fetchJson or fetchText from \"recur\", such as fetchJson<City[]>(\"https://...\", { onDone: (cities) => ..., onError: (e) => ... })"),
            "window" | "document" | "requestAnimationFrame" | "alert" | "JSON" => {
                self.fail(span, format!("There is no {name}, because the app does not run in a browser"))
            }
            "Date" => self.fail_hint(span, "Date cannot be used like this", "Use new Date(...) or Date.now()"),
            _ if crate::native::FUNCTIONS.contains(&name) => {
                let like = if name.ends_with("Window") { format!("Such as onClick={{() => {name}()}}") } else { format!("Such as () => {name}(...)") };
                self.fail_hint(span, format!("{name} can only be called, not passed on as a value"), like)
            }
            _ => {
                let names = self.value_names();
                let near = closest(name, names.iter().map(|s| s.as_str())).map(|k| format!("Did you mean {k}?"));
                self.report(span, format!("Cannot find the name `{name}`"), near);
                Err(())
            }
        }
    }

    fn binary(&mut self, b: &'a BinaryExpression<'a>) -> R<(String, Ty)> {
        let op = match b.operator {
            B::Addition => {
                // `+` is addition or joining text, depending on the sides.
                let (l, tl) = self.expr(&b.left, None)?;
                if tl == Ty::Str && has_text_instead(&b.right).is_some() {
                    let a = self.part(l, tl, b.left.span())?;
                    let c = self.text_part(&b.right)?;
                    return Ok((join(vec![a, c]), Ty::Str));
                }
                let (r, tr) = self.expr(&b.right, None)?;
                if tl == Ty::Num && tr == Ty::Num {
                    return Ok((format!("({l} + {r})"), Ty::Num));
                }
                for (t, x) in [(&tl, &b.left), (&tr, &b.right)] {
                    if let Ty::Opt(..) = t {
                        return self.perhaps_nothing(x.span(), t);
                    }
                }
                if tl == Ty::Str || tr == Ty::Str {
                    let a = self.part(l, tl, b.left.span())?;
                    let c = self.part(r, tr, b.right.span())?;
                    return Ok((join(vec![a, c]), Ty::Str));
                }
                let (x, y) = (self.show(&tl), self.show(&tr));
                return self.fail(b.span, format!("Cannot add {x} and {y}"));
            }
            B::StrictEquality | B::StrictInequality | B::Equality | B::Inequality if is_null(&b.left).or(is_null(&b.right)).is_some() => {
                let (x, n) = match is_null(&b.right) { Some(n) => (&b.left, n), None => (&b.right, is_null(&b.left).unwrap()) };
                let (strict, equal) = (matches!(b.operator, B::StrictEquality | B::StrictInequality), matches!(b.operator, B::StrictEquality | B::Equality));
                let checked = self.is_known(x);
                let (l, t) = self.expr(x, None)?;
                let word = if n == Nil::Null { "null" } else { "undefined" };
                return match t {
                    Ty::Spot => Ok((format!("({}{l}.is_there())", if equal { "!" } else { "" }), Ty::Bool)),
                    Ty::Opt(_, m) if strict && m != n => {
                        let s = self.show(&t);
                        self.fail_hint(b.span, format!("This is {s}, so comparing it only with {word} is not enough"), format!("Write {}, which covers both null and undefined", if equal { "== null" } else { "!= null" }))
                    }
                    Ty::Opt(..) => Ok((format!("{}.{}()", l.strip_suffix(".clone()").unwrap_or(&l), if equal { "is_none" } else { "is_some" }), Ty::Bool)),
                    // It was looked at before.
                    _ if checked => Ok(((!equal).to_string(), Ty::Bool)),
                    _ => {
                        let s = self.show(&t);
                        self.fail_hint(b.span, format!("{s} can never be {word}"), format!("If it can be empty, say so in the type, such as {s} | {word}"))
                    }
                };
            }
            B::StrictEquality | B::StrictInequality => {
                let (l, tl) = self.expr(&b.left, None)?;
                let (r, tr) = self.expr(&b.right, None)?;
                let (l, r, tl, tr) = match (&tl, &tr) {
                    (Ty::Opt(a, _), t) if **a == *t => (l, format!("Some({r})"), t.clone(), t.clone()),
                    (t, Ty::Opt(a, _)) if **a == *t => (format!("Some({l})"), r, t.clone(), t.clone()),
                    (Ty::Opt(a, n), Ty::Opt(b, m)) if a == b && n == m && *n != Nil::Both => (l, r, (**a).clone(), (**a).clone()),
                    _ => (l, r, tl, tr),
                };
                if tl != tr {
                    let (x, y) = (self.show(&tl), self.show(&tr));
                    return self.fail(b.span, format!("Cannot compare {x} with {y}, because they can never be equal"));
                }
                if !matches!(tl, Ty::Num | Ty::Str | Ty::Bool) {
                    let hint = if tl == Ty::Date { "Two dates are never the same one. Compare a.getTime() === b.getTime()" } else { "Compare the fields, such as a.id === b.id" };
                    return self.fail_hint(b.span, format!("{} cannot be compared directly yet", self.show(&tl)), hint);
                }
                let op = if b.operator == B::StrictEquality { "==" } else { "!=" };
                return Ok((format!("({l} {op} {r})"), Ty::Bool));
            }
            B::Equality => return self.fail(b.span, "Use === instead of =="),
            B::Inequality => return self.fail(b.span, "Use !== instead of !="),
            B::Subtraction => "-",
            B::Multiplication => "*",
            B::Division => "/",
            B::Remainder => "%",
            B::LessThan => "<",
            B::LessEqualThan => "<=",
            B::GreaterThan => ">",
            B::GreaterEqualThan => ">=",
            B::Exponential => {
                let (l, r) = (self.expr_as(&b.left, &Ty::Num)?, self.expr_as(&b.right, &Ty::Num)?);
                return Ok((format!("f64::powf({l}, {r})"), Ty::Num));
            }
            _ => return self.fail(b.span, format!("{} is not supported yet", b.operator.as_str())),
        };
        let (l, tl) = self.expr(&b.left, None)?;
        if tl == Ty::Str && op.contains(['<', '>']) {
            let r = self.expr_as(&b.right, &Ty::Str)?;
            return Ok((format!("(text_order(&{l}, &{r}) {op} 0f64)"), Ty::Bool));
        }
        if tl == Ty::Date && op.contains(['<', '>']) {
            let r = self.expr_as(&b.right, &Ty::Date)?;
            return Ok((format!("(date_time(&{l}) {op} date_time(&{r}))"), Ty::Bool));
        }
        let l = self.coerce(l, &tl, &Ty::Num, b.left.span())?;
        let r = self.expr_as(&b.right, &Ty::Num)?;
        Ok((format!("({l} {op} {r})"), if op.contains(['<', '>']) { Ty::Bool } else { Ty::Num }))
    }

    pub fn member(&mut self, m: &'a StaticMemberExpression<'a>) -> R<(String, Ty)> {
        let name = m.property.name.as_str();
        if let Expression::Identifier(i) = &m.object {
            if i.name == "Math" && self.local("Math").is_none() {
                return match name {
                    "PI" => Ok(("std::f64::consts::PI".into(), Ty::Num)),
                    "E" => Ok(("std::f64::consts::E".into(), Ty::Num)),
                    _ => self.fail(m.span, format!("There is no Math.{name} yet")),
                };
            }
            if self.local(&i.name).is_none() {
                if let Some(g) = self.global(&i.name) {
                    if let Some(info) = self.enum_sig(g)? {
                        if let Some((_, val)) = info.members.iter().find(|(k, _)| k == name) {
                            return Ok(match val {
                                crate::ui::EnumVal::Num(n) => (number(*n), Ty::Num),
                                crate::ui::EnumVal::Str(s) => (literal(s), Ty::Str),
                            });
                        }
                        let near = closest(name, info.members.iter().map(|m| m.0.as_str())).map(|k| format!("Did you mean {k}?"));
                        self.report(m.property.span, format!("{} has no {name}", i.name), near);
                        return Err(());
                    }
                }
            }
        }
        if let (Expression::CallExpression(c), "matches") = (&m.object, name) {
            let asks = match &c.callee { Expression::Identifier(i) => i.name == "matchMedia", Expression::StaticMemberExpression(w) => w.property.name == "matchMedia" && matches!(&w.object, Expression::Identifier(i) if i.name == "window"), _ => false };
            if asks {
                let calm = matches!(&c.arguments[..], [Argument::StringLiteral(s)] if s.value.as_str().is_some_and(|s| s.replace(' ', "") == "(prefers-reduced-motion:reduce)"));
                if !calm {
                    return self.fail_hint(c.span, "matchMedia can only ask for less movement here", "Write matchMedia(\"(prefers-reduced-motion: reduce)\").matches, and use @media in CSS for everything else");
                }
                return Ok((format!("{}.window_is(2f64)", self.frame.st), Ty::Bool));
            }
        }
        let (o, t) = self.expr(&m.object, None)?;
        if t.is_event() {
            return self.event_field(&o, &t, name, m.property.span);
        }
        match (&t, name) {
            (Ty::Opt(..), _) => self.perhaps_nothing(m.object.span(), &t),
            (Ty::Array(_) | Ty::EmptyArray, "length") => Ok((format!("({o}.len() as f64)"), Ty::Num)),
            (Ty::Set(_) | Ty::Map(..), "size") => Ok((format!("{o}.size()"), Ty::Num)),
            (Ty::Ref(t), "current") => Ok((format!("{}.get()", o.strip_suffix(".clone()").unwrap_or(&o)), (**t).clone())),
            (Ty::NodeRef, "current") => Ok((o, Ty::Spot)),
            (Ty::Folder, "name") => Ok((format!("{o}.name.clone()"), Ty::Str)),
            (Ty::File, "name") => Ok((format!("{o}.name.clone()"), Ty::Str)),
            (Ty::Str, "length") => Ok((format!("str_len(&{o})"), Ty::Num)),
            (Ty::Dict(v), _) => Ok(self.maybe_item(format!("{o}.get(&{})", literal(name)), v)),
            (Ty::Object(i), _) => {
                if let Some(check) = self.only_if(m.object.span().source_text(self.source()), *i, name, &self.kinds_left(*i, m.object.span())) {
                    self.only_some.insert(self.at(m.span), check);
                }
                self.field(&o, &t, name, m.property.span)
            }
            _ => {
                let s = self.show(&t);
                self.fail(m.property.span, format!("{s} has no .{name}, or it is not supported yet"))
            }
        }
    }

    /// A field of the object `o`, whose type is `t`.
    fn field(&mut self, o: &str, t: &Ty, name: &str, span: Span) -> R<(String, Ty)> {
        let Ty::Object(i) = t else { unreachable!() };
        let Some((_, ft)) = self.objects[*i].fields.iter().find(|f| f.0 == name) else { return self.no_field(*i, name, span) };
        // Read the field in place instead of copying the whole object first.
        let base = o.strip_suffix(".clone()").filter(|b| b.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '.' || !c.is_ascii())).unwrap_or(o);
        let clone = if ft.is_copy() { "" } else { ".clone()" };
        Ok((format!("{base}.f_{}{clone}", ident(name)), ft.clone()))
    }
    pub fn no_field<T>(&mut self, i: usize, name: &str, span: Span) -> R<T> {
        let near = closest(name, self.objects[i].fields.iter().map(|f| f.0.as_str())).map(|k| format!("Did you mean {k}?"));
        let s = self.show(&Ty::Object(i));
        self.report(span, format!("{s} has no {name}"), near);
        Err(())
    }

    /// `e.key`, `e.target.value` and the like.
    pub fn event_field(&mut self, code: &str, t: &Ty, name: &str, span: Span) -> R<(String, Ty)> {
        let (field, ty) = match (t, name) {
            (Ty::Event(k), "target" | "currentTarget") if *k != Ev::Mouse && *k != Ev::Form => return Ok((code.to_string(), Ty::Target(*k))),
            (Ty::Target(Ev::Scroll), "scrollTop") => ("scroll_top", Ty::Num),
            (Ty::Target(Ev::Scroll), "scrollLeft") => ("scroll_left", Ty::Num),
            (Ty::Target(Ev::Scroll), "scrollHeight") => ("scroll_height", Ty::Num),
            (Ty::Target(Ev::Scroll), "scrollWidth") => ("scroll_width", Ty::Num),
            (Ty::Target(Ev::Scroll), "clientHeight") => ("client_height", Ty::Num),
            (Ty::Target(Ev::Scroll), "clientWidth") => ("client_width", Ty::Num),
            (Ty::Target(k), "value") if *k != Ev::Scroll => ("value.clone()", Ty::Str),
            (Ty::Target(Ev::Change), "checked") => ("checked", Ty::Bool),
            (Ty::Event(Ev::Mouse), "clientX") => ("client_x", Ty::Num),
            (Ty::Event(Ev::Mouse), "clientY") => ("client_y", Ty::Num),
            (Ty::Event(Ev::Mouse), "button") => ("button", Ty::Num),
            (Ty::Event(Ev::Key), "key") => ("key.clone()", Ty::Str),
            (Ty::Event(Ev::Key | Ev::Mouse), "shiftKey") => ("shift", Ty::Bool),
            (Ty::Event(Ev::Key | Ev::Mouse), "ctrlKey") => ("ctrl", Ty::Bool),
            (Ty::Event(Ev::Key | Ev::Mouse), "altKey") => ("alt", Ty::Bool),
            (Ty::Event(Ev::Key | Ev::Mouse), "metaKey") => ("meta", Ty::Bool),
            (Ty::Event(Ev::Key), "repeat") => ("repeat", Ty::Bool),
            _ => {
                let has = match t {
                    Ty::Event(Ev::Mouse) => "MouseEvent has clientX, clientY, button, shiftKey, ctrlKey, altKey, metaKey, stopPropagation() and preventDefault()",
                    Ty::Event(Ev::Form) => "FormEvent has preventDefault() and stopPropagation(). Read the values of the fields from state",
                    Ty::Event(Ev::Key) => "KeyboardEvent has key, shiftKey, ctrlKey, altKey, metaKey, repeat and target.value",
                    Ty::Event(Ev::Change) => "ChangeEvent has target.value and target.checked",
                    Ty::Event(Ev::Focus) => "FocusEvent has target.value",
                    Ty::Event(Ev::Scroll) => "UIEvent has target/currentTarget scrollTop, scrollLeft, scrollHeight, scrollWidth, clientHeight and clientWidth",
                    Ty::Target(Ev::Scroll) => "e.currentTarget has scrollTop, scrollLeft, scrollHeight, scrollWidth, clientHeight and clientWidth",
                    _ => "e.target has value and checked",
                };
                return self.fail_hint(span, format!(".{name} of an event is not supported yet"), has);
            }
        };
        Ok((format!("{code}.{field}"), ty))
    }

    // ---- calls ----

    pub fn call(&mut self, c: &'a CallExpression<'a>, keep: bool, want: Option<&Ty>) -> R<(String, Ty)> {
        let mut args: Vec<&'a Expression<'a>> = Vec::new();
        for a in &c.arguments {
            match a.as_expression() {
                Some(x) => args.push(x),
                None => return self.fail(a.span(), "... in a function call is not supported yet"),
            }
        }
        if self.given.iter().any(|g| g.0 == c.callee.span()) {
            let (f, t) = self.expr(&c.callee, None)?;
            return self.call_value(c.span, f, t, &args);
        }
        if let Expression::StaticMemberExpression(m) = c.callee.without_parentheses() {
            return self.method(c, m, &args, want);
        }
        if let Expression::Identifier(i) = c.callee.without_parentheses() {
            let name = i.name.as_str();
            if let Some(l) = self.local(name) {
                if let (Ty::Setter(t), false) = (&l.ty, l.cell) {
                    return self.set(&l.rust, t, &args, c.span, name);
                }
                if let (Ty::Dispatch(_, a), false) = (&l.ty, l.cell) {
                    return self.dispatch(&l.rust, a, &args, c.span, name);
                }
            } else if let Some(g) = self.global(name) {
                match self.signature(g)? {
                    Sig::Func { rust, params, ret } => return self.call_named(c.span, name, &rust, &params, ret, &args),
                    Sig::Hook { rust, params, ret } => return self.call_hook(c.span, name, &rust, &params, ret, &args),
                    _ => {}
                }
            } else {
                if self.is_hook(name, "parseJson") {
                    let [arg] = &args[..] else { return self.fail(c.span, format!("parseJson expects 1 value, but got {}", args.len())) };
                    let Some([t]) = c.type_arguments.as_ref().map(|a| &a.params[..]) else {
                        return self.fail_hint(c.span, "parseJson needs a type", "Such as parseJson<User>(text)");
                    };
                    let t = self.ty(t)?;
                    self.portable(&t, true, c.span)?;
                    let s = self.expr_as(arg, &Ty::Str)?;
                    let rt = self.rust(&t);
                    return Ok((format!("native::try_parse_json::<{rt}>(&{s})"), t.opt(Nil::Null)));
                }
                if name == "parseJson" {
                    return self.fail_hint(c.span, "parseJson is not imported", "Add import { parseJson } from \"recur\" at the top");
                }
                if let Some(f) = self.native_function(name) {
                    return self.native_call(f, c, &args, keep);
                }
                if crate::native::FUNCTIONS.contains(&name) {
                    return self.fail_hint(c.span, format!("{name} is not imported"), format!("Add import {{ {name} }} from \"recur\" at the top"));
                }
                match (name, &args[..]) {
                    ("String", [x]) => {
                        let p = self.text_part(x)?;
                        return Ok((join(vec![p]), Ty::Str));
                    }
                    ("Number", [x]) => {
                        let (c, t) = self.expr(x, None)?;
                        return match t {
                            Ty::Num => Ok((c, Ty::Num)),
                            Ty::Str => Ok((format!("to_number(&{c})"), Ty::Num)),
                            _ => self.fail(x.span(), "Number() works on string and number"),
                        };
                    }
                    ("encodeURIComponent", [x]) => return Ok((format!("encode_part(&{})", self.expr_as(x, &Ty::Str)?), Ty::Str)),
                    ("parseInt", [x]) => return Ok((format!("parse_int(&{}, f64::NAN)", self.expr_as(x, &Ty::Str)?), Ty::Num)),
                    ("parseInt", [x, base]) => return Ok((format!("parse_int(&{}, {})", self.expr_as(x, &Ty::Str)?, self.expr_as(base, &Ty::Num)?), Ty::Num)),
                    ("parseFloat", [x]) => return Ok((format!("parse_float(&{})", self.expr_as(x, &Ty::Str)?), Ty::Num)),
                    ("isNaN", [x]) => return Ok((format!("f64::is_nan({})", self.expr_as(x, &Ty::Num)?), Ty::Bool)),
                    ("setTimeout" | "setInterval", [f, ..]) if args.len() <= 2 => {
                        if self.frame.drawing {
                            return self.fail_hint(c.span, format!("{name} cannot be called while rendering"), "Call it in useEffect or in a button");
                        }
                        let f = self.expr_as(f, &Ty::func(Vec::new(), Ty::Void))?;
                        let ms = match args.get(1) { Some(m) => self.expr_as(m, &Ty::Num)?, None => "0f64".into() };
                        let st = self.frame.st;
                        return Ok((format!("{{ let f = {f}; let ms = {ms}; {st}.timer(f, ms, {}) }}", name == "setInterval"), Ty::Num));
                    }
                    ("clearTimeout" | "clearInterval", [x]) => {
                        let id = self.expr_as(x, &Ty::Num)?;
                        let st = self.frame.st;
                        return Ok((format!("{{ let id = {id}; {st}.clear_timer(id) }}"), Ty::Void));
                    }
                    _ if self.is_hook(name, "useEffect") => return self.fail_hint(c.span, "useEffect must be at the top level of the component", "It cannot be in an if, in an inner function or after a return"),
                    ("useEffect", _) => return self.fail_hint(c.span, "useEffect is not imported", "Add import { useEffect } from \"recur\" at the top"),
                    _ if self.is_use_state(name) => return self.fail_hint(c.span, "useState cannot be used like this", "Write const [value, setValue] = useState(...) at the top level of the component"),
                    ("useState", _) => return self.fail_hint(c.span, "useState is not imported", "Add import { useState } from \"recur\" at the top"),
                    _ if self.is_hook(name, "useMemo") => return self.fail_hint(c.span, "useMemo cannot be used like this", "Write const value = useMemo(() => ..., [...]) at the top level of the component"),
                    ("useMemo", _) => return self.fail_hint(c.span, "useMemo is not imported", "Add import { useMemo } from \"recur\" at the top"),
                    _ if self.is_hook(name, "useCallback") => return self.fail_hint(c.span, "useCallback cannot be used like this", "Write const fn = useCallback((...) => ..., [...]) at the top level of the component"),
                    ("useCallback", _) => return self.fail_hint(c.span, "useCallback is not imported", "Add import { useCallback } from \"recur\" at the top"),
                    _ if self.is_hook(name, "useReducer") => return self.fail_hint(c.span, "useReducer cannot be used like this", "Write const [state, dispatch] = useReducer(reducer, initialState) at the top level of the component"),
                    ("useReducer", _) => return self.fail_hint(c.span, "useReducer is not imported", "Add import { useReducer } from \"recur\" at the top"),
                    _ if self.is_hook(name, "useWindow") => {
                        if !args.is_empty() || !self.hooks_allowed() {
                            return self.fail_hint(c.span, "useWindow must be at the top level of the component, and it takes no values", "Write const { maximized, focused } = useWindow()");
                        }
                        let t = self.object_type(Some("WindowState".into()), vec![("maximized".into(), Ty::Bool), ("focused".into(), Ty::Bool)], Vec::new());
                        return Ok((format!("{} {{ f_maximized: cx.store.window_is(0f64), f_focused: cx.store.window_is(1f64) }}", self.rust(&t)), t));
                    }
                    ("useWindow", _) => return self.fail_hint(c.span, "useWindow is not imported", "Add import { useWindow } from \"recur\" at the top"),
                    _ if self.is_hook(name, "useRef") => return self.fail_hint(c.span, "useRef cannot be used like this", "Write const timer = useRef(0) at the top level of the component"),
                    ("useRef", _) => return self.fail_hint(c.span, "useRef is not imported", "Add import { useRef } from \"recur\" at the top"),
                    _ if self.is_hook(name, "useContext") => {
                        if !self.hooks_allowed() {
                            return self.fail_hint(c.span, "useContext must be at the top level of the component", "It cannot be in an if, in an inner function or after a return");
                        }
                        let [arg] = &args[..] else {
                            return self.fail_hint(c.span, "useContext needs one context", "Such as const theme = useContext(ThemeContext)");
                        };
                        let Expression::Identifier(id_ref) = arg.without_parentheses() else {
                            return self.fail_hint(arg.span(), "useContext needs the name of a context made with createContext", "Such as const theme = useContext(ThemeContext)");
                        };
                        let Some(g) = self.global(id_ref.name.as_str()) else {
                            return self.fail_hint(arg.span(), format!("Cannot find the context {}", id_ref.name), "Create it at the top level with const MyContext = createContext(...)");
                        };
                        let Sig::Context { id, rust, ty } = self.signature(g)? else {
                            return self.fail_hint(arg.span(), format!("{} is not a context", id_ref.name), "Create a context with createContext(...) from \"recur\"");
                        };
                        let rt = self.rust(&ty);
                        return Ok((format!("(match cx.context::<{rt}>({id}u32) {{ Some(v) => v, None => {rust}(cx.store) }})"), ty));
                    }
                    ("useContext", _) => return self.fail_hint(c.span, "useContext is not imported", "Add import { useContext } from \"recur\" at the top"),
                    _ if self.is_hook(name, "createContext") => return self.fail_hint(c.span, "createContext must be at the top level of a file", "Write const ThemeContext = createContext(\"light\") outside of components"),
                    ("createContext", _) => return self.fail_hint(c.span, "createContext is not imported", "Add import { createContext } from \"recur\" at the top"),
                    (n, _) if crate::ui::is_hook_name(n) => return self.fail_hint(c.span, format!("There is no {n} yet"), "Available: useState, useEffect, useRef, useMemo, useCallback, useReducer, useContext and useWindow"),
                    _ => {}
                }
            }
        }
        let (f, t) = self.expr(&c.callee, None)?;
        self.call_value(c.span, f, t, &args)
    }

    fn call_value(&mut self, span: Span, f: String, t: Ty, args: &[&'a Expression<'a>]) -> R<(String, Ty)> {
        let st = self.frame.st;
        if matches!(&t, Ty::Func(f) if self.frame.drawing && matches!(f.ret, Ty::Promise(_))) {
            return self.fail_hint(span, "An async function cannot be called while rendering", "Call it in useEffect or in a button");
        }
        match &t {
            Ty::Func(ft) => {
                if ft.params.len() != args.len() {
                    return self.fail(span, format!("Expected {} values, but got {}", ft.params.len(), args.len()));
                }
                let mut lets = format!("let f = {f}; ");
                for (i, a) in args.iter().enumerate() {
                    lets += &format!("let a{i} = {}; ", self.expr_as(a, &ft.params[i])?);
                }
                let list: String = (0..args.len()).map(|i| format!(", a{i}")).collect();
                self.others_run(span);
                Ok((format!("{{ {lets}f({st}{list}) }}"), ft.ret.clone()))
            }
            Ty::Setter(v) => {
                let v = v.clone();
                self.set(&f, &v, args, span, "The state setter")
            }
            Ty::Dispatch(_, a) => {
                let a = a.clone();
                self.dispatch(&f, &a, args, span, "dispatch")
            }
            Ty::Opt(..) => self.fail_hint(span, "This function may have no value", "Call it with ?.(), such as onPick?.(id)"),
            _ => {
                let s = self.show(&t);
                self.fail(span, format!("{s} is not a function, so it cannot be called"))
            }
        }
    }

    fn call_named(&mut self, span: Span, name: &str, rust: &str, params: &[crate::ui::Param], ret: Ty, args: &[&'a Expression<'a>]) -> R<(String, Ty)> {
        let need = params.iter().filter(|p| !p.optional).count();
        if args.len() < need || args.len() > params.len() {
            let want = if need == params.len() { need.to_string() } else { format!("{need} to {}", params.len()) };
            return self.fail(span, format!("{name} expects {want} values, but got {}", args.len()));
        }
        if self.frame.drawing && matches!(ret, Ty::Promise(_)) {
            return self.fail_hint(span, format!("{name} cannot be called while rendering, because it is an async function"), "Call it in useEffect or in a button");
        }
        let st = self.frame.st;
        let mut lets = String::new();
        let mut list = String::new();
        for (i, p) in params.iter().enumerate() {
            match args.get(i) {
                Some(a) => {
                    lets += &format!("let a{i} = {}; ", self.expr_as(a, &p.ty)?);
                    list += &format!(", a{i}");
                }
                None => list += ", None",
            }
        }
        self.others_run(span);
        Ok((format!("{{ {lets}{rust}({st}{list}) }}"), ret))
    }

    fn call_hook(&mut self, span: Span, name: &str, rust: &str, params: &[crate::ui::Param], ret: Ty, args: &[&'a Expression<'a>]) -> R<(String, Ty)> {
        if !self.hooks_allowed() {
            return self.fail_hint(span, format!("{name} must be at the top level of the component or custom hook"), "It cannot be in an if, in an inner function or after a return");
        }
        let need = params.iter().filter(|p| !p.optional).count();
        if args.len() < need || args.len() > params.len() {
            let want = if need == params.len() { need.to_string() } else { format!("{need} to {}", params.len()) };
            return self.fail(span, format!("{name} expects {want} values, but got {}", args.len()));
        }
        let mut lets = String::new();
        let mut list = String::new();
        for (i, p) in params.iter().enumerate() {
            match args.get(i) {
                Some(a) => {
                    lets += &format!("let a{i} = {}; ", self.expr_as(a, &p.ty)?);
                    list += &format!(", a{i}");
                }
                None => list += ", None",
            }
        }
        let site = self.next();
        Ok((format!("{{ {lets}cx.hook({site}, move |cx| {rust}(cx{list})) }}"), ret))
    }

    fn set(&mut self, setter: &str, t: &Ty, args: &[&'a Expression<'a>], span: Span, name: &str) -> R<(String, Ty)> {
        if self.frame.drawing {
            return self.fail_hint(span, format!("{name} cannot be called while rendering"), format!("Call it from a button instead, such as onClick={{() => {name}(...)}}"));
        }
        let [arg] = args else { return self.fail(span, format!("{name} expects 1 value")) };
        let st = self.frame.st;
        let f = match arg.without_parentheses() {
            Expression::ArrowFunctionExpression(f) => Some(self.arrow_like(f)?),
            Expression::FunctionExpression(f) => Some(self.fn_like(f)?),
            _ => None,
        };
        if let (Some(f), false) = (f, matches!(t, Ty::Func(_))) {
            let (code, _) = self.inline_fn(f, std::slice::from_ref(t), Some(t))?;
            return Ok((format!("{st}.update({setter}, {code})"), Ty::Void));
        }
        let v = self.expr_as(arg, t)?;
        Ok((format!("{{ let v = {v}; {st}.set({setter}, v) }}"), Ty::Void))
    }

    fn dispatch(&mut self, d: &str, a: &Ty, args: &[&'a Expression<'a>], span: Span, name: &str) -> R<(String, Ty)> {
        if self.frame.drawing {
            return self.fail_hint(span, format!("{name} cannot be called while rendering"), format!("Call it from a button instead, such as onClick={{() => {name}(...)}}"));
        }
        let [arg] = args else { return self.fail(span, format!("{name} expects 1 value")) };
        let st = self.frame.st;
        let v = self.expr_as(arg, a)?;
        Ok((format!("{{ let v = {v}; {st}.dispatch({d}, v) }}"), Ty::Void))
    }

    fn method(&mut self, c: &'a CallExpression<'a>, m: &'a StaticMemberExpression<'a>, args: &[&'a Expression<'a>], want: Option<&Ty>) -> R<(String, Ty)> {
        let name = m.property.name.as_str();
        let span = c.span;
        if let Expression::Identifier(i) = &m.object {
            let free = self.local(&i.name).is_none() && self.global(&i.name).is_none();
            match i.name.as_str() {
                "Math" if free => return self.math(span, name, args),
                "Number" if free => {
                    let [x] = args else { return self.fail(span, format!("Number.{name} expects 1 value")) };
                    let f = match name { "isNaN" => "f64::is_nan", "isFinite" => "f64::is_finite", "isInteger" => "is_whole", "parseFloat" => return self.fail_hint(span, "Just use parseFloat(...)", "It does not need Number. in front"), _ => return self.fail(span, format!("There is no Number.{name} yet")) };
                    return Ok((format!("{f}({})", self.expr_as(x, &Ty::Num)?), Ty::Bool));
                }
                "Date" if free && name == "now" && args.is_empty() => return Ok(("date_now()".into(), Ty::Num)),
                "Date" if free => return self.fail_hint(span, format!("There is no Date.{name} yet"), "Available: Date.now() and new Date(...), such as new Date(text).getTime()"),
                "Promise" if free => return self.promise_static(name, args, span, want),
                "Array" if free && name == "from" => return self.array_from(span, args),
                "Object" if free => return self.object_static(span, name, args),
                "JSON" if free => return self.json_static(span, name, args, want),
                "console" if free && matches!(name, "log" | "warn" | "error") => {
                    let mut parts = String::new();
                    for (i, a) in args.iter().enumerate() {
                        if i > 0 {
                            parts += "LogPart::Source(\" \"), ";
                        }
                        self.log_parts(a, &mut parts)?;
                    }
                    let level = match name { "log" => "info", n => n };
                    let st = self.frame.st;
                    return Ok((format!("{{ let p = [{parts}]; {st}.console({level:?}, &p) }}"), Ty::Void));
                }
                _ => {}
            }
        }
        let (o, t) = self.expr(&m.object, None)?;
        let st = self.frame.st;
        let count = |c: &mut Self, n: usize| -> R<()> {
            if args.len() == n { Ok(()) } else { c.fail(span, format!("{name} expects {n} values, but got {}", args.len())) }
        };
        match (&t, name) {
            (Ty::Opt(..), _) => self.perhaps_nothing(m.object.span(), &t),
            (Ty::Promise(t), _) => self.promise_method(name, o, t, args, span),
            (Ty::Spot, _) => self.spot(&o, name, &c.arguments, span),
            (Ty::Task, "cancel") => {
                count(self, 0)?;
                if self.frame.drawing {
                    return self.fail_hint(span, "A task cannot be cancelled while rendering", "Call it in a button or in useEffect");
                }
                Ok((format!("{{ let j = {o}; {st}.cancel(j) }}"), Ty::Void))
            }
            (Ty::Set(item), _) => {
                let item = (**item).clone();
                match name {
                    "has" => { count(self, 1)?; let v = self.expr_as(args[0], &item)?; Ok((format!("{o}.has(&{v})"), Ty::Bool)) }
                    "add" => { count(self, 1)?; let v = self.expr_as(args[0], &item)?; Ok((format!("{o}.add({v})"), t)) }
                    "delete" => { count(self, 1)?; let v = self.expr_as(args[0], &item)?; Ok((format!("{o}.delete(&{v})"), Ty::Bool)) }
                    "clear" => { count(self, 0)?; Ok((format!("{o}.clear()"), Ty::Void)) }
                    "values" | "keys" => { count(self, 0)?; Ok((format!("{o}.to_list()"), Ty::Iter(std::rc::Rc::new(item)))) }
                    "forEach" => {
                        count(self, 1)?;
                        let (f, _) = self.callback(args[0], &[item.clone(), item], Some(&Ty::Void))?;
                        Ok((format!("{{ let a = {o}; let mut f = {f}; let mut at = -1f64; {} {{ let x = a.key_at(at); f({st}, x.clone(), x); }} }}", walk("each", "a")), Ty::Void))
                    }
                    _ => self.fail_hint(m.property.span, format!(".{name}() on a Set is not supported yet"), "Available: has, add, delete, clear, values, keys, forEach and size"),
                }
            }
            (Ty::Map(k, v), _) => {
                let (k, v) = ((**k).clone(), (**v).clone());
                match name {
                    "has" => { count(self, 1)?; let key = self.expr_as(args[0], &k)?; Ok((format!("{o}.has(&{key})"), Ty::Bool)) }
                    "get" => { count(self, 1)?; let key = self.expr_as(args[0], &k)?; Ok(self.maybe_item(format!("{o}.get(&{key})"), &v)) }
                    "set" => { count(self, 2)?; let key = self.expr_as(args[0], &k)?; let val = self.expr_as(args[1], &v)?; Ok((format!("{o}.set({key}, {val})"), t)) }
                    "delete" => { count(self, 1)?; let key = self.expr_as(args[0], &k)?; Ok((format!("{o}.delete(&{key})"), Ty::Bool)) }
                    "clear" => { count(self, 0)?; Ok((format!("{o}.clear()"), Ty::Void)) }
                    "keys" => { count(self, 0)?; Ok((format!("{o}.keys_list()"), Ty::Iter(std::rc::Rc::new(k)))) }
                    "values" => { count(self, 0)?; Ok((format!("{o}.values_list()"), Ty::Iter(std::rc::Rc::new(v)))) }
                    "forEach" => {
                        count(self, 1)?;
                        let (f, _) = self.callback(args[0], &[v, k], Some(&Ty::Void))?;
                        Ok((format!("{{ let a = {o}; let mut f = {f}; let mut at = -1f64; {} {{ f({st}, a.value_at(at), a.key_at(at)); }} }}", walk("each", "a")), Ty::Void))
                    }
                    _ => self.fail_hint(m.property.span, format!(".{name}() on a Map is not supported yet"), "Available: get, set, has, delete, clear, keys, values, forEach and size"),
                }
            }
            (Ty::Date, _) => {
                const PARTS: [&str; 8] = ["FullYear", "Month", "Date", "Hours", "Minutes", "Seconds", "Milliseconds", "Day"];
                let part = |start: &str| name.strip_prefix(start).and_then(|n| PARTS.iter().position(|p| *p == n));
                if let Some(n) = part("get") {
                    count(self, 0)?;
                    return Ok((format!("date_part(&{o}, {n}f64)"), Ty::Num));
                }
                if let Some(n) = part("getUTC") {
                    count(self, 0)?;
                    return Ok((format!("date_part_utc(&{o}, {n}f64)"), Ty::Num));
                }
                if let Some(n) = part("set").filter(|n| *n < 7) {
                    let most = if n < 3 { 3 - n } else { 7 - n };
                    if args.is_empty() || args.len() > most {
                        return self.fail(span, format!("{name} expects 1 to {most} values, but got {}", args.len()));
                    }
                    let v = args.iter().map(|x| self.expr_as(x, &Ty::Num)).collect::<R<Vec<_>>>()?;
                    return Ok((format!("date_set(&{o}, {n}f64, vec![{}])", v.join(", ")), Ty::Num));
                }
                match name {
                    "getTime" | "valueOf" => { count(self, 0)?; Ok((format!("date_time(&{o})"), Ty::Num)) }
                    "getTimezoneOffset" => { count(self, 0)?; Ok((format!("date_part(&{o}, 8f64)"), Ty::Num)) }
                    "setTime" => { count(self, 1)?; let v = self.expr_as(args[0], &Ty::Num)?; Ok((format!("date_put(&{o}, {v})"), Ty::Num)) }
                    "toISOString" => { count(self, 0)?; Ok((format!("date_text(&{o})"), Ty::Str)) }
                    _ => {
                        let hint = if name.starts_with("to") { "Put the text together, such as `${d.getDate()}/${d.getMonth() + 1}/${d.getFullYear()}`, or use toISOString()" } else { "Available: getFullYear, getMonth, getDate, getDay, getHours, getMinutes, getSeconds, getMilliseconds, getTime, the same with set and with getUTC, getTimezoneOffset and toISOString" };
                        self.fail_hint(m.property.span, format!(".{name}() on a Date is not supported yet"), hint)
                    }
                }
            }
            (Ty::Object(i), "header") if self.objects[*i].name.as_deref() == Some("Reply") => {
                count(self, 1)?;
                let k = self.expr_as(args[0], &Ty::Str)?;
                Ok((
                    format!("{{ let r = {o}; let k = Str::from(({k}).to_lowercase()); let mut out = Option::<Str>::None; for (_i, h) in r.f_headers.iter().enumerate() {{ if h.f_name == k {{ out = Some(h.f_value.clone()); break; }} }} out }}"),
                    Ty::Opt(std::rc::Rc::new(Ty::Str), crate::types::Nil::Undefined),
                ))
            }
            (Ty::Array(item), _) => {
                let item = (**item).clone();
                let rt = self.rust(&item);
                match name {
                    "map" => {
                        count(self, 1)?;
                        // `rows={list.map((x) => [x.name, <b>{x.price}</b>])}`: the texts in it are to be drawn. An object can leave fields out.
                        let drawn = want.and_then(|w| match w { Ty::Array(t) if t.is_drawn() || matches!(**t, Ty::Object(_)) => Some(&**t), _ => None });
                        let (f, r) = self.callback(args[0], &[item, Ty::Num], drawn)?;
                        if r == Ty::Void || r.is_vague() {
                            return self.fail(args[0].span(), "The function in map must return a value");
                        }
                        let rr = self.rust(&r);
                        Ok((format!("{{ let a = {o}; let mut f = {f}; let mut out: Vec<{rr}> = Vec::with_capacity(a.len()); for (i, x) in a.iter().enumerate() {{ out.push(f({st}, x.clone(), i as f64)); }} Rc::new(out) }}"), Ty::array(r)))
                    }
                    "filter" => {
                        count(self, 1)?;
                        let (f, _) = self.callback(args[0], &[item, Ty::Num], Some(&Ty::Bool))?;
                        Ok((format!("{{ let a = {o}; let mut f = {f}; let mut out: Vec<{rt}> = Vec::new(); for (i, x) in a.iter().enumerate() {{ if f({st}, x.clone(), i as f64) {{ out.push(x.clone()); }} }} out.shrink_to_fit(); Rc::new(out) }}"), t))
                    }
                    "some" | "every" | "findIndex" => {
                        count(self, 1)?;
                        let (f, _) = self.callback(args[0], &[item, Ty::Num], Some(&Ty::Bool))?;
                        let head = format!("let a = {o}; let mut f = {f}; ");
                        let test = format!("f({st}, x.clone(), i as f64)");
                        Ok(match name {
                            "some" => (format!("{{ {head}let mut r = false; for (i, x) in a.iter().enumerate() {{ if {test} {{ r = true; break; }} }} r }}"), Ty::Bool),
                            "every" => (format!("{{ {head}let mut r = true; for (i, x) in a.iter().enumerate() {{ if !{test} {{ r = false; break; }} }} r }}"), Ty::Bool),
                            _ => (format!("{{ {head}let mut r = -1f64; for (i, x) in a.iter().enumerate() {{ if {test} {{ r = i as f64; break; }} }} r }}"), Ty::Num),
                        })
                    }
                    "reduce" => {
                        count(self, 2)?;
                        // `(sum: T, x) => ...` says what `null` or `[]` at the start is one of.
                        let said = match args[0].without_parentheses() { Expression::ArrowFunctionExpression(f) => f.params.items.first().and_then(|p| p.type_annotation.as_ref()), _ => None };
                        let said = match c.type_arguments.as_ref().map(|a| &a.params[..]) { Some([t]) => Some(self.ty(t)?), _ => said.map(|a| self.annotation(a)).transpose()? };
                        let (mut init, mut ti) = self.expr(args[1], said.as_ref())?;
                        if let Some(t) = said {
                            (init, ti) = (self.coerce(init, &ti, &t, args[1].span())?, t);
                        }
                        if ti.is_vague() {
                            return self.fail_hint(args[1].span(), "This does not say what the initial value holds", "Name the type too, such as [] as string[]");
                        }
                        let (f, _) = self.callback(args[0], &[ti.clone(), item, Ty::Num], Some(&ti))?;
                        Ok((format!("{{ let a = {o}; let mut r = {init}; let mut f = {f}; for (i, x) in a.iter().enumerate() {{ r = f({st}, r, x.clone(), i as f64); }} r }}"), ti))
                    }
                    "forEach" => {
                        count(self, 1)?;
                        let (f, _) = self.callback(args[0], &[item, Ty::Num], Some(&Ty::Void))?;
                        Ok((format!("{{ let a = {o}; let mut f = {f}; for (i, x) in a.iter().enumerate() {{ f({st}, x.clone(), i as f64); }} }}"), Ty::Void))
                    }
                    "find" => {
                        count(self, 1)?;
                        let (f, _) = self.callback(args[0], &[item.clone(), Ty::Num], Some(&Ty::Bool))?;
                        Ok(self.maybe_item(format!("{{ let a = {o}; let mut f = {f}; let mut r = Option::<{rt}>::None; for (i, x) in a.iter().enumerate() {{ if f({st}, x.clone(), i as f64) {{ r = Some(x.clone()); break; }} }} r }}"), &item))
                    }
                    "at" => {
                        count(self, 1)?;
                        let n = self.expr_as(args[0], &Ty::Num)?;
                        Ok(self.maybe_item(format!("{{ let a = {o}; let i = {n}; item_from(&a, i) }}"), &item))
                    }
                    "flatMap" => {
                        count(self, 1)?;
                        let (f, r) = self.callback(args[0], &[item, Ty::Num], None)?;
                        let Ty::Array(inside) = &r else { return self.fail_hint(args[0].span(), "The function in flatMap must return a list", "If it returns an empty list, name the type, such as [] as string[]") };
                        let rr = self.rust(inside);
                        Ok((format!("{{ let a = {o}; let mut f = {f}; let mut out: Vec<{rr}> = Vec::new(); for (i, x) in a.iter().enumerate() {{ out.extend(f({st}, x.clone(), i as f64).iter().cloned()); }} out.shrink_to_fit(); Rc::new(out) }}"), r))
                    }
                    "toReversed" => { count(self, 0)?; Ok((format!("reversed(&{o})"), t)) }
                    "reverse" if fresh(&m.object) => { count(self, 0)?; Ok((format!("reversed(&{o})"), t)) }
                    "toSorted" => self.sort(o, &item, args, span),
                    "sort" if fresh(&m.object) => self.sort(o, &item, args, span),
                    "includes" | "indexOf" => {
                        count(self, 1)?;
                        if !matches!(item, Ty::Num | Ty::Str | Ty::Bool) {
                            return self.fail_hint(span, format!("{name} cannot be used on a list of {} yet", self.show(&item)), "Use some(x => x.id === id)");
                        }
                        let v = self.expr_as(args[0], &item)?;
                        Ok(if name == "includes" {
                            (format!("{{ let a = {o}; let v = {v}; a.iter().any(|x| *x == v) }}"), Ty::Bool)
                        } else {
                            (format!("{{ let a = {o}; let v = {v}; a.iter().position(|x| *x == v).map_or(-1f64, |i| i as f64) }}"), Ty::Num)
                        })
                    }
                    "concat" => {
                        count(self, 1)?;
                        let v = self.expr_as(args[0], &t)?;
                        Ok((format!("{{ let a = {o}; let b = {v}; let mut out: Vec<{rt}> = Vec::with_capacity(a.len() + b.len()); out.extend(a.iter().cloned()); out.extend(b.iter().cloned()); Rc::new(out) }}"), t))
                    }
                    "slice" => {
                        if args.len() > 2 {
                            count(self, 2)?;
                        }
                        let mut b = [String::from("None"), String::from("None")];
                        for (i, a) in args.iter().enumerate() {
                            b[i] = format!("Some({})", self.expr_as(a, &Ty::Num)?);
                        }
                        Ok((format!("{{ let a = {o}; let r = slice_range(a.len(), {}, {}); Rc::new(a[r].to_vec()) }}", b[0], b[1]), t))
                    }
                    "join" => {
                        if !args.is_empty() {
                            count(self, 1)?;
                        }
                        if !matches!(item, Ty::Num | Ty::Str) {
                            return self.fail(span, "join works on string[] and number[]");
                        }
                        let v = match args { [] => literal(","), _ => self.expr_as(args[0], &Ty::Str)? };
                        let each = if item == Ty::Num { "s.push_str(&num(*x));" } else { "s.push_str(x);" };
                        Ok((format!("{{ let a = {o}; let j = {v}; let mut s = String::new(); for (i, x) in a.iter().enumerate() {{ if i > 0 {{ s.push_str(&j); }} {each} }} Str::from(s) }}"), Ty::Str))
                    }
                    "push" | "pop" | "shift" | "unshift" | "splice" | "sort" | "reverse" | "fill" => {
                        let hint = match name {
                            "push" => "Use [...items, x]",
                            "unshift" => "Use [x, ...items]",
                            "splice" | "pop" | "shift" => "Use filter or slice",
                            "sort" => "Use items.toSorted((a, b) => a - b) or [...items].sort((a, b) => a - b)",
                            "reverse" => "Use items.toReversed() or [...items].reverse()",
                            _ => "Use map",
                        };
                        self.fail_hint(m.property.span, format!("{name} changes the list itself, which is not allowed"), hint)
                    }
                    _ => self.fail(m.property.span, format!(".{name}() on a list is not supported yet")),
                }
            }
            (Ty::Str, _) => {
                let one = |c: &mut Self| -> R<String> {
                    count(c, 1)?;
                    c.expr_as(args[0], &Ty::Str)
                };
                match name {
                    "toUpperCase" => { count(self, 0)?; Ok((format!("Str::from({o}.to_uppercase())"), Ty::Str)) }
                    "toLowerCase" => { count(self, 0)?; Ok((format!("Str::from({o}.to_lowercase())"), Ty::Str)) }
                    "trim" => { count(self, 0)?; Ok((format!("Str::from({o}.trim().to_string())"), Ty::Str)) }
                    "includes" => Ok((format!("{{ let v = {}; {o}.contains(&*v) }}", one(self)?), Ty::Bool)),
                    "startsWith" => Ok((format!("{{ let v = {}; {o}.starts_with(&*v) }}", one(self)?), Ty::Bool)),
                    "endsWith" => Ok((format!("{{ let v = {}; {o}.ends_with(&*v) }}", one(self)?), Ty::Bool)),
                    "trimStart" | "trimEnd" => { count(self, 0)?; Ok((format!("Str::from({o}.{}().to_string())", if name == "trimEnd" { "trim_end" } else { "trim_start" }), Ty::Str)) }
                    "indexOf" | "lastIndexOf" => Ok((format!("{{ let v = {}; {}(&{o}, &v) }}", one(self)?, if name == "indexOf" { "text_index" } else { "text_last_index" }), Ty::Num)),
                    "split" => Ok((format!("{{ let v = {}; split(&{o}, &v) }}", one(self)?), Ty::array(Ty::Str))),
                    "replace" | "replaceAll" => {
                        count(self, 2)?;
                        let (a, b) = (self.expr_as(args[0], &Ty::Str)?, self.expr_as(args[1], &Ty::Str)?);
                        Ok((format!("{{ let v = {a}; let w = {b}; replace(&{o}, &v, &w, {}) }}", name == "replaceAll"), Ty::Str))
                    }
                    "repeat" => {
                        count(self, 1)?;
                        Ok((format!("{{ let n = {}; repeat(&{o}, n) }}", self.expr_as(args[0], &Ty::Num)?), Ty::Str))
                    }
                    "charAt" => {
                        count(self, 1)?;
                        Ok((format!("{{ let n = {}; char_at(&{o}, n) }}", self.expr_as(args[0], &Ty::Num)?), Ty::Str))
                    }
                    "slice" | "substring" if matches!(args.len(), 1 | 2) => {
                        let mut b = ["None".to_string(), "None".to_string()];
                        for (i, a) in args.iter().enumerate() {
                            b[i] = format!("Some({})", self.expr_as(a, &Ty::Num)?);
                        }
                        Ok((format!("{{ let s = {o}; let a = {}; let b = {}; {}(&s, a, b) }}", b[0], b[1], if name == "slice" { "text_slice" } else { "substring" }), Ty::Str))
                    }
                    "padStart" | "padEnd" if matches!(args.len(), 1 | 2) => {
                        let n = self.expr_as(args[0], &Ty::Num)?;
                        let with = match args.get(1) { Some(w) => self.expr_as(w, &Ty::Str)?, None => literal(" ") };
                        Ok((format!("{{ let s = {o}; let n = {n}; let w = {with}; pad(&s, n, &w, {}) }}", name == "padStart"), Ty::Str))
                    }
                    "toString" => { count(self, 0)?; Ok((o, Ty::Str)) }
                    _ => self.fail(m.property.span, format!(".{name}() on a string is not supported yet")),
                }
            }
            (Ty::Num, "toFixed") => {
                let d = match args { [] => "0f64".to_string(), [d] => self.expr_as(d, &Ty::Num)?, _ => return self.fail(span, "toFixed takes one value") };
                Ok((format!("to_fixed({o}, {d})"), Ty::Str))
            }
            (Ty::Num, "toString") => { count(self, 0)?; Ok((format!("Str::from(num({o}))"), Ty::Str)) }
            (Ty::Event(_), "stopPropagation") => { count(self, 0)?; Ok((format!("{o}.stop_propagation()"), Ty::Void)) }
            (Ty::Event(_), "preventDefault") => { count(self, 0)?; Ok((format!("{o}.prevent_default()"), Ty::Void)) }
            (Ty::Event(_) | Ty::Target(_), _) => self.event_field(&o, &t, name, m.property.span),
            (Ty::Object(i), _) if self.objects[*i].fields.iter().any(|f| f.0 == name) => {
                let (f, t) = self.expr(&c.callee, None)?;
                self.call_value(span, f, t, args)
            }
            (Ty::Ref(inner), "current") => {
                let f = format!("{}.get()", o.strip_suffix(".clone()").unwrap_or(&o));
                self.call_value(span, f, (**inner).clone(), args)
            }
            _ => {
                let s = self.show(&t);
                self.fail(m.property.span, format!("{s} has no .{name}(), or it is not supported yet"))
            }
        }
    }

    fn math(&mut self, span: Span, name: &str, args: &[&'a Expression<'a>]) -> R<(String, Ty)> {
        let mut a = Vec::new();
        for x in args {
            a.push(self.expr_as(x, &Ty::Num)?);
        }
        let code = match (name, &a[..]) {
            ("random", []) => "random()".into(),
            ("sign", [x]) => format!("sign({x})"),
            ("log", [x]) => format!("f64::ln({x})"),
            ("atan2" | "hypot", [x, y]) => format!("f64::{name}({x}, {y})"),
            ("floor" | "ceil" | "abs" | "sqrt" | "trunc" | "sin" | "cos" | "tan" | "asin" | "acos" | "atan" | "exp" | "log2" | "log10" | "cbrt", [x]) => format!("f64::{name}({x})"),
            ("round", [x]) => format!("round({x})"),
            ("min" | "max", [first, rest @ ..]) => rest.iter().fold(first.clone(), |acc, x| format!("{name}({acc}, {x})")),
            ("pow", [x, y]) => format!("f64::powf({x}, {y})"),
            _ => return self.fail(span, format!("Math.{name} cannot be used like this yet")),
        };
        Ok((code, Ty::Num))
    }

    fn sort(&mut self, o: String, item: &Ty, args: &[&'a Expression<'a>], span: Span) -> R<(String, Ty)> {
        let t = Ty::array(item.clone());
        match args {
            [] if *item == Ty::Str => Ok((format!("sorted(&{o}, |x, y| text_order(&x, &y))"), t)),
            [] => self.fail_hint(span, "This must say how to sort", "Such as (a, b) => a - b. Without it, JavaScript sorts numbers as if they were text"),
            [f] => {
                let (f, _) = self.callback(f, &[item.clone(), item.clone()], Some(&Ty::Num))?;
                let st = self.frame.st;
                Ok((format!("{{ let a = {o}; let mut f = {f}; sorted(&a, |x, y| f({st}, x, y)) }}"), t))
            }
            _ => self.fail(span, "sort takes one value"),
        }
    }

    /// `Array.from({ length: n }, (_, i) => ...)` and `Array.from(iterable)`
    fn array_from(&mut self, span: Span, args: &[&'a Expression<'a>]) -> R<(String, Ty)> {
        if let [arg] = args {
            let (c, t) = self.expr(arg, None)?;
            return match t {
                Ty::Set(item) => Ok((format!("{c}.to_list()"), Ty::array((*item).clone()))),
                Ty::Iter(item) => Ok((c, Ty::array((*item).clone()))),
                Ty::Array(item) => Ok((format!("Rc::new({c}.to_vec())"), Ty::array((*item).clone()))),
                Ty::Str => Ok((format!("chars(&{c})"), Ty::array(Ty::Str))),
                _ => self.fail_hint(arg.span(), format!("Array.from cannot use {}", self.show(&t)), "Pass a Set, Map.keys()/values(), list, string, or { length: n } with a function"),
            };
        }
        let usage = "Write Array.from({ length: 10 }, (_, i) => ...) or Array.from(set)";
        let [Expression::ObjectExpression(o), f] = args else { return self.fail(span, usage) };
        let [ObjectPropertyKind::ObjectProperty(p)] = &o.properties[..] else { return self.fail(span, usage) };
        if key_name(&p.key).as_deref() != Some("length") {
            return self.fail(span, usage);
        }
        let n = self.expr_as(&p.value, &Ty::Num)?;
        // The first argument is `undefined` in JavaScript, so the code cannot sensibly read it.
        let (f, r) = self.callback(f, &[Ty::Num, Ty::Num], None)?;
        if r == Ty::Void || r.is_vague() {
            return self.fail(args[1].span(), "This function must return a value");
        }
        let (st, rr) = (self.frame.st, self.rust(&r));
        Ok((format!("{{ let n = array_len({n}); let mut f = {f}; let mut out: Vec<{rr}> = Vec::with_capacity(n); for i in 0..n {{ out.push(f({st}, f64::NAN, i as f64)); }} Rc::new(out) }}"), Ty::array(r)))
    }

    /// Builds a `List<Str>` of an object's present field names in JS key order.
    pub fn object_keys_code(&mut self, o: String, id: usize) -> String {
        self.listed.push(id);
        let fields = Self::listed_order(self.objects[id].fields.iter().map(|f| f.0.clone()));
        let optional = self.objects[id].optional.clone();
        let mut body = format!("let o = {o}; let mut out: Vec<Str> = Vec::with_capacity({}); ", fields.len());
        for f in &fields {
            let lit = literal(f);
            if optional.contains(f) {
                body += &format!("if {} {{ out.push({lit}); }} ", self.has_field(id, f));
            } else {
                body += &format!("out.push({lit}); ");
            }
        }
        format!("{{ {body}Rc::new(out) }}")
    }

    /// `Object.keys(o)` and `Object.values(o)`.
    fn object_static(&mut self, span: Span, name: &str, args: &[&'a Expression<'a>]) -> R<(String, Ty)> {
        match name {
            "keys" => {
                let [arg] = args else { return self.fail(span, format!("Object.keys expects 1 value, but got {}", args.len())) };
                let (o, t) = self.expr(arg, None)?;
                if let Ty::Dict(_) = t {
                    return Ok((format!("{o}.keys_list()"), Ty::array(Ty::Str)));
                }
                let Ty::Object(id) = t else { return self.fail(arg.span(), format!("Object.keys expects an object, but got {}", self.show(&t))) };
                Ok((self.object_keys_code(o, id), Ty::array(Ty::Str)))
            }
            "values" => {
                let [arg] = args else { return self.fail(span, format!("Object.values expects 1 value, but got {}", args.len())) };
                let (o, t) = self.expr(arg, None)?;
                if let Ty::Dict(v) = t {
                    return Ok((format!("{o}.values_list()"), Ty::array((*v).clone())));
                }
                let Ty::Object(id) = t else { return self.fail(arg.span(), format!("Object.values expects an object, but got {}", self.show(&t))) };
                self.listed.push(id);
                let all = self.objects[id].fields.clone();
                let fields: Vec<(String, Ty)> = Self::listed_order(all.iter().map(|f| f.0.clone())).iter().filter_map(|n| all.iter().find(|f| f.0 == *n).cloned()).collect();
                let optional = self.objects[id].optional.clone();
                let elem = self.field_type(id, "Object.values", arg.span())?;
                let re = self.rust(&elem);
                let mut body = format!("let o = {o}; let mut out: Vec<{re}> = Vec::with_capacity({}); ", fields.len());
                for (f, ft) in &fields {
                    let read = format!("o.f_{}.clone()", ident(f));
                    if optional.contains(f) {
                        body += &format!("if {} {{ out.push({read}); }} ", self.has_field(id, f));
                    } else {
                        let v = self.coerce(read, ft, &elem, arg.span())?;
                        body += &format!("out.push({v}); ");
                    }
                }
                Ok((format!("{{ {body}Rc::new(out) }}"), Ty::array(elem)))
            }
            "assign" => self.fail_hint(span, "Object.assign is not supported", "Use { ...a, ...b } instead"),
            "entries" => self.fail_hint(span, "Object.entries only works in for...of", "Write for (const [key, value] of Object.entries(x)) { ... }, or Object.keys(x).map((key) => ...) with x[key]"),
            _ => self.fail_hint(span, format!("There is no Object.{name} yet"), "Available: Object.keys, Object.values, and Object.entries in for...of"),
        }
    }
    /// The one type that all fields of an object have. It may be nothing if one of them may.
    pub fn field_type(&mut self, id: usize, what: &str, span: Span) -> R<Ty> {
        let fields = self.objects[id].fields.clone();
        if fields.is_empty() {
            return self.fail(span, format!("{what} needs an object with at least one field"));
        }
        let mut elem = fields[0].1.clone();
        for (_, ft) in &fields[1..] {
            elem = match (&elem, ft) {
                (a, b) if a == b => elem,
                (Ty::Opt(a, na), Ty::Opt(b, nb)) if a == b => Ty::Opt(a.clone(), na.and(*nb)),
                (Ty::Opt(a, _), b) if **a == *b => elem,
                (a, Ty::Opt(b, _)) if *a == **b => ft.clone(),
                _ => return self.fail_hint(span, format!("{what} needs all fields of the object to have the same type"), "Read the fields by name instead, such as item.name"),
            };
        }
        Ok(elem)
    }

    /// `JSON.stringify(value)`
    fn json_static(&mut self, span: Span, name: &str, args: &[&'a Expression<'a>], want: Option<&Ty>) -> R<(String, Ty)> {
        match name {
            "stringify" => {
                let [arg] = args else { return self.fail_hint(span, format!("JSON.stringify expects 1 value, but got {}", args.len()), "Write JSON.stringify(value)") };
                let (c, t) = self.expr(arg, None)?;
                match &t {
                    Ty::EmptyArray => Ok((literal("[]"), Ty::Str)),
                    Ty::Nil(Nil::Null) => Ok((literal("null"), Ty::Str)),
                    _ => {
                        self.portable(&t, true, arg.span())?;
                        Ok((format!("native::to_json(&{c})"), Ty::Str))
                    }
                }
            }
            // It throws for text that is wrong, and only errors of `await` can be caught.
            "parse" => {
                let t = want.filter(|t| !t.is_vague()).map_or("MyType".into(), |t| self.show(t));
                self.fail_hint(span, "JSON.parse is not supported, because nothing could catch the error it throws for text that is wrong", format!("Import {{ parseJson }} from \"recur\" and use parseJson<{t}>(text), which is null for such text"))
            }
            _ => self.fail_hint(span, format!("There is no JSON.{name} yet"), "Available: JSON.stringify, and parseJson from \"recur\""),
        }
    }

    // ---- functions as values ----

    /// A function used right here (`map`, `filter`): a plain Rust closure, no allocation.
    pub fn callback(&mut self, e: &'a Expression<'a>, params: &[Ty], ret: Option<&Ty>) -> R<(String, Ty)> {
        let f = match e.without_parentheses() {
            Expression::ArrowFunctionExpression(f) => self.arrow_like(f)?,
            Expression::FunctionExpression(f) => self.fn_like(f)?,
            _ => {
                let (code, t) = self.expr(e, None)?;
                self.others_run(e.span());
                let Ty::Func(ft) = &t else { return self.fail(e.span(), "This must be a function") };
                if !params.starts_with(&ft.params) || ret.map_or(false, |r| *r != ft.ret) {
                    let s = self.show(&t);
                    return self.fail(e.span(), format!("The function {s} cannot be used here, because the types do not match"));
                }
                let ps: String = params.iter().enumerate().map(|(i, p)| format!(", p{i}: {}", self.rust(p))).collect();
                let args: String = (0..ft.params.len()).map(|i| format!(", p{i}")).collect();
                return Ok((format!("{{ let g = {code}; move |st: &mut Store{ps}| g(st{args}) }}"), ft.ret.clone()));
            }
        };
        self.inline_fn(f, params, ret)
    }

    pub fn inline_fn(&mut self, f: FnLike<'a>, params: &[Ty], ret: Option<&Ty>) -> R<(String, Ty)> {
        let ret = match (f.ret, ret) {
            (Some(a), _) => Some(self.annotation(a)?),
            (None, r) => r.cloned(),
        };
        let mode = match ret { Some(t) => Ret::Want(t), None => Ret::Infer(None) };
        let old_ret = std::mem::replace(&mut self.frame.ret, mode);
        let old_st = std::mem::replace(&mut self.frame.st, "st");
        let (task, loops) = (self.frame.task.take(), std::mem::take(&mut self.frame.loops));
        let r = self.apart(|c| c.scoped(|c| {
            let (_, args, start) = c.params(f, Some(params))?;
            let (body, t) = c.fn_body(f)?;
            Ok((format!("|st: &mut Store{args}| -> {} {{ {start}{body} }}", c.rust(&t)), t))
        }));
        self.frame.loops = loops;
        self.frame.ret = old_ret;
        self.frame.st = old_st;
        self.frame.task = task;
        r
    }

    /// Compiles something that will run later and must own what it uses.
    pub fn owning<T>(&mut self, st: &'static str, ret: Ret, drawing: bool, f: impl FnOnce(&mut Self) -> R<T>) -> R<(String, T)> {
        self.frame.captures.push(BTreeMap::new());
        let old = (
            std::mem::replace(&mut self.frame.ret, ret),
            std::mem::replace(&mut self.frame.st, st),
            std::mem::replace(&mut self.frame.drawing, drawing),
            std::mem::replace(&mut self.frame.in_hook, false),
            std::mem::replace(&mut self.frame.conditional, 0),
            self.frame.task.take(),
        );
        let loops = std::mem::take(&mut self.frame.loops);
        let r = self.apart(|c| c.scoped(f));
        self.frame.loops = loops;
        (self.frame.ret, self.frame.st, self.frame.drawing, self.frame.in_hook, self.frame.conditional, self.frame.task) = old;
        let owned = self.frame.captures.pop().unwrap();
        // `clone` first, then `move`: the original stays usable for the next handler.
        let clones = owned.keys().map(|v| format!("let {v} = {v}.clone(); ")).collect();
        Ok((clones, r?))
    }

    pub fn closure(&mut self, f: FnLike<'a>, want: Option<&Ty>) -> R<(String, Ty)> {
        let ft = match want { Some(Ty::Func(f)) => Some(f.clone()), _ => None };
        let ret = match (f.ret, &ft) {
            (Some(a), _) => Some(self.annotation(a)?),
            (None, Some(w)) => Some(w.ret.clone()),
            _ => None,
        };
        let mode = match ret { Some(t) => Ret::Want(t), None => Ret::Infer(None) };
        let (clones, (args, start, body, params, ret)) = self.owning("st", mode, false, |c| {
            let (ps, args, start) = c.params(f, ft.as_ref().map(|f| &f.params[..]))?;
            if let Some(p) = ps.iter().position(|p| p.optional) {
                return c.fail(f.params.items[p].span, "Optional parameters only work in functions declared outside of a component");
            }
            let (body, ret) = c.fn_body(f)?;
            let params = match &ft { Some(f) => f.params.clone(), None => ps.into_iter().map(|p| p.ty).collect() };
            Ok((args, start, body, params, ret))
        })?;
        let t = Ty::func(params, ret.clone());
        let (rt, rr) = (self.rust(&t), self.rust(&ret));
        Ok((format!("{{ {clones}let f: {rt} = Rc::new(move |st: &mut Store{args}| -> {rr} {{ {start}{body} }}); f }}"), t))
    }

    /// Like `closure`, with known parameter types while inferring the return type unless `want_ret` is given.
    pub fn closure_with_params(&mut self, f: FnLike<'a>, known_params: &[Ty], want_ret: Option<&Ty>) -> R<(String, Ty)> {
        let ret = match (f.ret, want_ret) {
            (Some(a), _) => Some(self.annotation(a)?),
            (None, Some(w)) => Some(w.clone()),
            _ => None,
        };
        let mode = match ret { Some(t) => Ret::Want(t), None => Ret::Infer(None) };
        let (clones, (args, start, body, ret)) = self.owning("st", mode, false, |c| {
            let (ps, args, start) = c.params(f, Some(known_params))?;
            if let Some(p) = ps.iter().position(|p| p.optional) {
                return c.fail(f.params.items[p].span, "Optional parameters only work in functions declared outside of a component");
            }
            let (body, ret) = c.fn_body(f)?;
            Ok((args, start, body, ret))
        })?;
        let t = Ty::func(known_params.to_vec(), ret.clone());
        let (rt, rr) = (self.rust(&t), self.rust(&ret));
        Ok((format!("{{ {clones}let f: {rt} = Rc::new(move |st: &mut Store{args}| -> {rr} {{ {start}{body} }}); f }}"), t))
    }

    // ---- lists, objects, text ----

    /// The type of `[{ label: "a" }, { label: "b", off: true }]`. As in TypeScript, what some of them do not have is optional.
    fn mixed_objects(&mut self, a: &'a ArrayExpression<'a>) -> R<Option<Ty>> {
        let names = |e: &ArrayExpressionElement| match e {
            ArrayExpressionElement::ObjectExpression(o) => o.properties.iter().map(|p| match p { ObjectPropertyKind::ObjectProperty(p) => key_name(&p.key), _ => None }).collect::<Option<Vec<_>>>(),
            _ => None,
        };
        let Some(names) = a.elements.iter().map(names).collect::<Option<Vec<_>>>() else { return Ok(None) };
        if names.iter().all(|n| n.len() == names[0].len() && n.iter().all(|k| names[0].contains(k))) {
            return Ok(None);
        }
        let mut fields = Vec::<(String, Ty)>::new();
        for e in &a.elements {
            let (_, Ty::Object(id)) = self.expr(e.to_expression(), None)? else { return Ok(None) };
            for (n, t) in self.objects[id].fields.clone() {
                if !fields.iter().any(|f| f.0 == n) {
                    let everywhere = names.iter().all(|k| k.contains(&n));
                    fields.push((n, if everywhere { t } else { t.opt(crate::types::Nil::Undefined) }));
                }
            }
        }
        let optional = fields.iter().map(|f| f.0.clone()).filter(|n| !names.iter().all(|k| k.contains(n))).collect();
        Ok(Some(self.object_type(None, fields, optional)))
    }

    fn array(&mut self, a: &'a ArrayExpression<'a>, want: Option<&Ty>) -> R<(String, Ty)> {
        let mut item = match want { Some(Ty::Array(t)) => Some((**t).clone()), _ => None };
        if a.elements.is_empty() {
            return Ok(match item {
                Some(t) => (format!("Rc::new(Vec::<{}>::new())", self.rust(&t)), Ty::array(t)),
                None => ("Rc::new(Vec::new())".into(), Ty::EmptyArray),
            });
        }
        if item.is_none() {
            item = self.mixed_objects(a)?;
        }
        let mut code = String::new();
        for e in &a.elements {
            match e {
                ArrayExpressionElement::SpreadElement(s) => {
                    let w = item.clone().map(Ty::array);
                    let (c, t) = self.expr(&s.argument, w.as_ref())?;
                    let (c, t) = match t {
                        Ty::Set(el) => (format!("{c}.to_list()"), Ty::Array(el)),
                        Ty::Iter(el) => (c, Ty::Array(el)),
                        other => (c, other),
                    };
                    let c = match (&w, &t) {
                        (Some(w), _) => self.coerce(c, &t, w, s.span)?,
                        (None, Ty::Array(t)) => {
                            item = Some((**t).clone());
                            c
                        }
                        _ => {
                            let s_ = self.show(&t);
                            return self.fail(s.span, format!("{s_} cannot be spread into a list"));
                        }
                    };
                    code += &format!("out.extend({c}.iter().cloned()); ");
                }
                ArrayExpressionElement::Elision(x) => return self.fail(x.span, "The list has an empty place"),
                _ => {
                    let x = e.to_expression();
                    let (c, t) = self.expr(x, item.as_ref())?;
                    let c = match &item {
                        Some(w) => self.coerce(c, &t, &w.clone(), x.span())?,
                        None if matches!(t, Ty::EmptyArray | Ty::Nil(_) | Ty::Void | Ty::Event(_) | Ty::Target(_)) => return self.fail_hint(x.span(), "The type of this value is not known", "Name the type of the list, such as const list: (string | null)[] = ..."),
                        None => {
                            item = Some(t);
                            c
                        }
                    };
                    code += &format!("out.push({c}); ");
                }
            }
        }
        let item = item.unwrap();
        let rt = self.rust(&item);
        Ok((format!("{{ let mut out: Vec<{rt}> = Vec::with_capacity({}); {code}out.shrink_to_fit(); Rc::new(out) }}", a.elements.len()), Ty::array(item)))
    }

    /// `[key]` in `{ [key]: 1 }` and `x[key]`: its code, and its text if that is known already.
    fn computed_key(&mut self, e: &'a Expression<'a>) -> R<(String, Option<String>)> {
        let code = self.expr_as(e, &Ty::Str)?;
        let known = match e.without_parentheses() {
            Expression::StringLiteral(s) => s.value.as_str().map(String::from),
            _ => parse_literal(&code),
        };
        Ok((code, known))
    }
    /// The name of a field in `{ name: 1 }`, or in `{ [Status.Open]: 1 }`.
    pub fn field_name(&mut self, p: &'a ObjectProperty<'a>) -> R<String> {
        if p.method || p.kind != PropertyKind::Init {
            return self.fail(p.span, "Only name: value can go here");
        }
        let name = if p.computed {
            let Some(name) = self.computed_key(p.key.to_expression())?.1 else {
                return self.fail_hint(p.key.span(), "An object needs names that are known when compiling", "Write the name out, or use a Record, such as const counts: Record<string, number> = { [key]: 1 }");
            };
            Some(name).filter(|n| plain_word(n))
        } else {
            key_name(&p.key)
        };
        let Some(name) = name else { return self.fail(p.key.span(), "The name of a field must be a plain word") };
        Ok(name)
    }

    /// `{ ... }` as a `Record<string, V>`. `first` is the code and type of a `...x` at the start that was read already.
    fn record(&mut self, o: &'a ObjectExpression<'a>, v: &Ty, mut first: Option<(String, Ty)>) -> R<(String, Ty)> {
        let t = Ty::Dict(std::rc::Rc::new(v.clone()));
        let mut code = format!("let m = JsMap::<Str, {}>::new(); ", self.rust(v));
        for (n, p) in o.properties.iter().enumerate() {
            match p {
                ObjectPropertyKind::SpreadProperty(s) => {
                    let (c, from) = match first.take() { Some(f) => f, None => self.expr(&s.argument, Some(&t))? };
                    let (c, from) = match &from {
                        Ty::Dict(x) => (c, (**x).clone()),
                        Ty::Object(_) => (self.coerce(c, &from, &t, s.span)?, v.clone()),
                        Ty::Opt(..) => return self.perhaps_nothing(s.argument.span(), &from),
                        _ => return self.fail(s.span, "An object must follow ..."),
                    };
                    if n == 0 && from == *v {
                        code = format!("let m = JsMap::from_map(&{c}); ");
                        continue;
                    }
                    let label = format!("d{}", self.next());
                    let value = self.coerce("src.value_at(at)".into(), &from, v, s.span)?;
                    code += &format!("{{ let src = {c}; let mut at = -1f64; {} {{ let _ = m.set(src.key_at(at), {value}); }} }} ", walk(&label, "src"));
                }
                ObjectPropertyKind::ObjectProperty(p) => {
                    if p.method || p.kind != PropertyKind::Init {
                        return self.fail(p.span, "Only name: value can go here");
                    }
                    let text = match &p.key { PropertyKey::StaticIdentifier(i) => Some(i.name.as_str()), PropertyKey::StringLiteral(s) => s.value.as_str(), _ => None };
                    // `__proto__: x` is no key in JavaScript, but `["__proto__"]: x` is.
                    let key = match text.filter(|t| *t != "__proto__") {
                        _ if p.computed => self.expr_as(p.key.to_expression(), &Ty::Str)?,
                        Some(t) => literal(t),
                        None => return self.fail_hint(p.key.span(), "This cannot be a key of a Record", "Write a word, text in quotes such as \"10\", or [key]"),
                    };
                    let value = self.expr_as(&p.value, v)?;
                    code += &format!("let _ = m.set({key}, {value}); ");
                }
            }
        }
        Ok((format!("{{ {code}m.as_record() }}"), t))
    }

    /// `{ ...a, ...b, x: 1 }`: the last part that has a field gives it. `first` is the code and type of `a`.
    fn merged(&mut self, o: &'a ObjectExpression<'a>, want: Option<usize>, first: (String, usize)) -> R<(String, Ty)> {
        struct Field { name: String, code: String, ty: Ty, optional: bool, last: bool }
        let (mut lets, mut all) = (String::new(), Vec::<Field>::new());
        let (mut parts, mut written) = (Vec::new(), Vec::new());
        let mut first = Some(first);
        for p in &o.properties {
            let s = format!("s{}", self.next());
            match p {
                ObjectPropertyKind::SpreadProperty(x) => {
                    let (c, i) = match first.take() {
                        Some(f) => f,
                        None => match self.expr(&x.argument, None)? {
                            (c, Ty::Object(i)) => (c, i),
                            (_, t @ Ty::Opt(..)) => return self.perhaps_nothing(x.argument.span(), &t),
                            (_, t) => {
                                let t = self.show(&t);
                                return self.fail(x.span, format!("An object must follow ... here, but this is {t}"));
                            }
                        },
                    };
                    if self.objects[i].union.is_some() {
                        let t = self.show(&Ty::Object(i));
                        return self.fail_hint(x.span, format!("{t} is a union, which cannot be put together with another object yet"), "Check first which one it is, and write out its fields");
                    }
                    lets += &format!("let {s} = {c}; ");
                    parts.push(i);
                    for (name, ty) in self.objects[i].fields.clone() {
                        let code = format!("{s}.f_{}.clone()", ident(&name));
                        let optional = self.objects[i].optional.contains(&name);
                        let Some(f) = all.iter_mut().find(|f| f.name == name) else {
                            all.push(Field { name, code, ty, optional, last: false });
                            continue;
                        };
                        // One that was not there before goes to the end.
                        f.last |= f.optional;
                        if let (Ty::Opt(inner, _), true) = (&ty, optional) {
                            self.told_apart(&name, &ty, x.span)?;
                            let v = self.coerce("v".into(), inner, &f.ty, x.span)?;
                            f.code = format!("(match {code} {{ Some(v) => {v}, None => {} }})", f.code);
                            self.patches.push((i, name));
                        } else {
                            (f.code, f.ty, f.optional) = (code, ty, false);
                        }
                    }
                }
                ObjectPropertyKind::ObjectProperty(p) => {
                    let name = self.field_name(p)?;
                    let before = all.iter().position(|f| f.name == name);
                    let ft = match (want, before) {
                        (Some(w), Some(i)) if self.objects[w].union.is_some() => Some(all[i].ty.clone()),
                        (Some(w), _) => self.wanted(w, &name, &self.variants_made(o, w, None)),
                        (None, _) => before.map(|i| all[i].ty.clone()),
                    };
                    if let (Some(w), None) = (want, &ft) {
                        return self.no_field(w, &name, p.key.span());
                    }
                    let (c, t) = self.expr(&p.value, ft.as_ref())?;
                    let (c, ty) = match ft {
                        Some(w) => (self.coerce(c, &t, &w, p.value.span())?, w),
                        None => (c, t.clone()),
                    };
                    if ty.is_vague() || ty.is_event() || ty == Ty::Void {
                        return self.fail(p.value.span(), format!("The type of {name} is not known"));
                    }
                    lets += &format!("let {s} = {c}; ");
                    written.push((name.clone(), t, p.value.span()));
                    let optional = matches!(ty, Ty::Opt(..)) && (before.is_some_and(|i| all[i].optional) || want.is_some_and(|w| self.objects[w].optional.contains(&name)));
                    let f = Field { name, code: s, ty, optional, last: before.is_some_and(|i| all[i].optional || all[i].last) };
                    match before { Some(i) => all[i] = f, None => all.push(f) }
                }
            }
        }
        if let Some((w, tag)) = want.and_then(|w| Some((w, self.tag_of(o, w)?))) {
            let given: Vec<_> = all.iter().filter(|f| !f.optional).map(|f| (f.name.clone(), o.span)).collect();
            self.check_variant(w, Some(tag), &given, &[], o.span)?;
        }
        let optional = all.iter().filter(|f| f.optional).map(|f| f.name.clone()).collect();
        let t = self.object_type(None, all.iter().map(|f| (f.name.clone(), f.ty.clone())).collect(), optional);
        let Ty::Object(i) = t else { unreachable!() };
        self.note_order(i, all.iter().filter(|f| !f.last).chain(all.iter().filter(|f| f.last)).map(|f| f.name.clone()), o.span);
        self.turned.extend(parts.into_iter().map(|p| (p, i)));
        for (name, t, span) in written {
            self.note_blank(i, &name, &t, span);
        }
        let list: Vec<String> = all.iter().map(|f| format!("f_{}: {}", ident(&f.name), f.code)).collect();
        Ok((format!("{{ {lets}{} }}", self.make(i, &list.join(", "))), t))
    }

    fn object(&mut self, o: &'a ObjectExpression<'a>, want: Option<&Ty>) -> R<(String, Ty)> {
        if let Some(Ty::Dict(v)) = want {
            return self.record(o, v, None);
        }
        let want = match want { Some(Ty::Object(i)) => Some(*i), _ => None };
        let mut base: Option<(String, usize, Span)> = None;
        let mut fields: Vec<(String, String, Ty, Span)> = Vec::new();
        for (n, p) in o.properties.iter().enumerate() {
            match p {
                ObjectPropertyKind::SpreadProperty(s) => {
                    if n > 0 {
                        return self.fail_hint(s.span, "... must come first", "Such as { ...item, done: true }");
                    }
                    let (c, t) = self.expr(&s.argument, None)?;
                    if let Ty::Dict(v) = &t {
                        return self.record(o, v, Some((c, t.clone())));
                    }
                    let Ty::Object(i) = t else { return self.fail(s.span, "An object must follow ...") };
                    let more = o.properties[1..].iter().any(|p| matches!(p, ObjectPropertyKind::SpreadProperty(_)));
                    if more || (self.objects[i].union.is_none() && want.is_some_and(|w| w != i) && o.properties.len() > 1) {
                        return self.merged(o, want, (c, i));
                    }
                    base = Some((c, i, s.argument.span()));
                }
                ObjectPropertyKind::ObjectProperty(p) => {
                    let key = self.field_name(p)?;
                    if fields.iter().any(|f| f.0 == key) {
                        return self.fail(p.span, format!("{key} is here twice"));
                    }
                    // With `...` this is made as what stands there, and turned into what is wanted after that.
                    let shape = base.as_ref().map(|b| b.1).or(want);
                    let from = base.as_ref().map(|b| b.2);
                    let ft = shape.and_then(|i| self.wanted(i, &key, &self.variants_made(o, i, from)));
                    if let (Some(i), None) = (shape, &ft) {
                        let near = closest(&key, self.objects[i].fields.iter().map(|f| f.0.as_str())).map(|k| format!("Did you mean {k}?"));
                        let s = self.show(&Ty::Object(i));
                        self.report(p.key.span(), format!("{s} has no {key}"), near);
                        return Err(());
                    }
                    let (c, t) = self.expr(&p.value, ft.as_ref())?;
                    if let Some(i) = shape {
                        self.note_blank(i, &key, &t, p.value.span());
                    }
                    let (c, t) = match ft {
                        Some(w) => (self.coerce(c, &t, &w, p.value.span())?, w),
                        None => (c, t),
                    };
                    let (c, t) = match shape.and_then(|i| self.wanted(i, &key, &[])) {
                        Some(kept) => (self.coerce(c, &t, &kept, p.value.span())?, kept),
                        None => (c, t),
                    };
                    if t.is_vague() || t.is_event() || t == Ty::Void {
                        return self.fail(p.value.span(), format!("The type of {key} is not known"));
                    }
                    fields.push((key, c, t, p.span));
                }
            }
        }
        if let Some((b, i, from)) = base {
            if self.objects[i].union.is_some() {
                // Another tag makes another variant of it.
                let mut left = self.kinds_left(i, from);
                let tag = self.tag_of(o, i);
                if tag.is_some() {
                    let given = fields.iter().map(|f| (f.0.clone(), f.3)).collect::<Vec<_>>();
                    left = self.check_variant(i, tag, &given, &left, o.span)?;
                }
                self.kinds.insert(self.at(o.span), left.into_iter().map(|v| v.tag).collect());
            }
            // An optional field may not have been there before, and then it goes to the end.
            let last = |n: &String| self.objects[i].optional.contains(n) && fields.iter().any(|f| f.0 == *n);
            let order: Vec<String> = self.objects[i].fields.iter().map(|f| f.0.clone()).filter(|n| !last(n)).chain(fields.iter().map(|f| f.0.clone()).filter(last)).collect();
            self.note_order(i, order.into_iter(), o.span);
            let sets: String = fields.iter().map(|(n, c, ..)| format!("let v = {c}; o.f_{} = v; ", ident(n))).collect();
            return Ok((format!("{{ let mut o = {b}; {sets}o }}"), Ty::Object(i)));
        }
        let t = match want {
            Some(i) => {
                if self.objects[i].union.is_some() {
                    let given = fields.iter().map(|f| (f.0.clone(), f.3)).collect::<Vec<_>>();
                    self.check_variant(i, self.tag_of(o, i), &given, &[], o.span)?;
                }
                self.note_order(i, fields.iter().map(|f| f.0.clone()), o.span);
                let ours = self.objects[i].name.as_deref() == Some("CommandError");
                if ours && !fields.iter().any(|f| f.0 == "status") {
                    fields.push(("status".into(), "0f64".into(), Ty::Num, o.span));
                }
                if ours && !fields.iter().any(|f| f.0 == "body") {
                    fields.push(("body".into(), "Str::EMPTY".into(), Ty::Str, o.span));
                }
                for (n, t) in self.objects[i].fields.clone() {
                    if let (Ty::Opt(inside, _), true, false) = (&t, self.objects[i].optional.contains(&n), fields.iter().any(|f| f.0 == n)) {
                        fields.push((n, self.nothing(inside), t.clone(), o.span));
                    }
                }
                let missing: Vec<String> = self.objects[i].fields.iter().filter(|f| !fields.iter().any(|x| x.0 == f.0)).map(|f| f.0.clone()).collect();
                if !missing.is_empty() {
                    return self.fail(o.span, format!("Missing {}, which {} needs", missing.join(", "), self.show(&Ty::Object(i))));
                }
                Ty::Object(i)
            }
            None => {
                let t = self.object_type(None, fields.iter().map(|f| (f.0.clone(), f.2.clone())).collect(), Vec::new());
                if let Ty::Object(i) = t {
                    self.note_order(i, fields.iter().map(|f| f.0.clone()), o.span);
                }
                t
            }
        };
        let list: Vec<String> = fields.iter().map(|(n, c, ..)| format!("f_{}: {c}", ident(n))).collect();
        let Ty::Object(i) = t else { unreachable!() };
        Ok((self.make(i, &list.join(", ")), t))
    }

    /// The values given to the tag of the union `i` in `{ ... }`, and where.
    fn tag_of(&self, o: &'a ObjectExpression<'a>, i: usize) -> Option<(Option<Vec<TagLit>>, Span)> {
        let tag = &self.objects[i].union.as_ref()?.tag_field;
        o.properties.iter().find_map(|p| match p { ObjectPropertyKind::ObjectProperty(p) if key_name(&p.key).as_ref() == Some(tag) => Some((self.tag_values(&p.value), p.value.span())), _ => None })
    }
    /// The variants of the union `i` that `{ ... }` can make. `from` is where the one after `...` in it stands.
    fn variants_made(&self, o: &'a ObjectExpression<'a>, i: usize, from: Option<Span>) -> Vec<VariantInfo> {
        match (self.tag_of(o, i), from) {
            (Some((tags, _)), _) => self.variants_of(i, &tags.unwrap_or_default()),
            (None, Some(s)) => self.kinds_left(i, s),
            (None, None) => Vec::new(),
        }
    }
    pub fn variants_of(&self, i: usize, tags: &[TagLit]) -> Vec<VariantInfo> {
        self.objects[i].union.iter().flat_map(|u| &u.variants).filter(|v| tags.contains(&v.tag)).cloned().collect()
    }
    pub fn tag_value(&self, e: &Expression<'a>) -> Option<TagLit> {
        self.tag_values(e).filter(|t| t.len() == 1)?.pop()
    }
    /// Every value that a tag can have here, if they are written out.
    pub fn tag_values(&self, e: &Expression<'a>) -> Option<Vec<TagLit>> {
        match e.without_parentheses() {
            Expression::ConditionalExpression(c) => Some([self.tag_values(&c.consequent)?, self.tag_values(&c.alternate)?].concat()),
            Expression::TSAsExpression(x) if x.type_annotation.span().source_text(self.source()) == "const" => self.tag_values(&x.expression),
            Expression::Identifier(i) => match self.frame.scopes.iter().rev().find_map(|s| s.get(i.name.as_str())) {
                Some(l) => l.tag.clone().map(|t| vec![t]),
                None => self.const_in(self.module, &i.name).and_then(|c| expr_tag_lit(c.0)).map(|t| vec![t]),
            },
            e => expr_tag_lit(e).map(|t| vec![t]),
        }
    }
    /// Checks something that is written out as the union `i`, whichever of its tags it has. `base` is what it
    /// is made from with `...`. Returns the variants it can be.
    pub fn check_variant(&mut self, i: usize, tag: Option<(Option<Vec<TagLit>>, Span)>, given: &[(String, Span)], base: &[VariantInfo], span: Span) -> R<Vec<VariantInfo>> {
        let u = self.objects[i].union.clone().expect("a union");
        let (of, field) = (self.show(&Ty::Object(i)), &u.tag_field);
        let valid = format!("Valid values: {}", u.variants.iter().map(|v| v.tag.show()).collect::<Vec<_>>().join(", "));
        let Some((tags, tag)) = tag else { return self.fail_hint(span, format!("Missing {field}, which {of} needs"), valid) };
        let Some(tags) = tags else {
            return self.fail_hint(tag, format!("{field} must be a literal value when creating {of}"), format!("Write the value itself here, and one {{ ... }} for each value if there are several. {valid}"));
        };
        let mut out = Vec::new();
        for t in tags {
            let Some(v) = u.variants.iter().find(|v| v.tag == t) else { return self.fail_hint(tag, format!("{} is not a valid {field} for {of}", t.show()), valid) };
            let has = |n: &String| given.iter().any(|g| g.0 == *n) || (!base.is_empty() && base.iter().all(|b| b.required.contains(n)));
            if let Some(n) = v.required.iter().find(|n| !has(n)) {
                return self.fail(span, format!("Missing {n}, which {of} needs when {field} is {}", t.show()));
            }
            if let Some((n, at)) = given.iter().find(|g| g.0 != *field && !v.required.contains(&g.0) && !v.optional.contains(&g.0)) {
                return self.fail(*at, format!("Field {n} does not exist on {of} when {field} is {}", t.show()));
            }
            out.push(v.clone());
        }
        Ok(out)
    }

    /// What a `console.log` shows, in pieces, so that words from the source can be told from the rest.
    fn log_parts(&mut self, e: &'a Expression<'a>, out: &mut String) -> R<()> {
        if let Expression::TemplateLiteral(t) = e.without_parentheses() {
            for (i, q) in t.quasis.iter().enumerate() {
                if let Some(s) = q.value.cooked.and_then(|c| c.as_str()).filter(|s| !s.is_empty()) {
                    *out += &format!("LogPart::Source({s:?}), ");
                }
                if let Some(x) = t.expressions.get(i) {
                    self.log_parts(x, out)?;
                }
            }
            return Ok(());
        }
        *out += &match self.text_part(e)? {
            Part::Text(t) => format!("LogPart::Source({t:?}), "),
            Part::Str(c) => format!("LogPart::Text({c}), "),
            Part::Num(c) => format!("LogPart::Num({c}), "),
            Part::Bool(c) => format!("LogPart::Bool({c}), "),
        };
        Ok(())
    }

    pub fn text_part(&mut self, e: &'a Expression<'a>) -> R<Part> {
        let (c, t) = match has_text_instead(e) {
            Some(l) => {
                let (a, t) = self.expr(&l.left, None)?;
                match t {
                    // `${age ?? "-"}`: a number or a text, but here both become text.
                    Ty::Opt(i, _) if matches!(*i, Ty::Num | Ty::Bool) => {
                        let v = self.part("v".into(), (*i).clone(), e.span())?;
                        let b = self.expr_as(&l.right, &Ty::Str)?;
                        return Ok(Part::Str(format!("(match {a} {{ Some(v) => {}, None => {b} }})", join(vec![v]))));
                    }
                    t => self.or_else(l, a, t, None)?,
                }
            }
            None => self.expr(e, None)?,
        };
        self.part(c, t, e.span())
    }

    pub fn part(&mut self, code: String, t: Ty, span: Span) -> R<Part> {
        match t {
            Ty::Str => Ok(match code.strip_prefix("Str::Static(\"").and_then(|_| parse_literal(&code)) {
                Some(s) => Part::Text(s),
                None => Part::Str(code),
            }),
            Ty::Num => Ok(Part::Num(code)),
            Ty::Bool => Ok(Part::Bool(code)),
            Ty::Opt(..) => {
                let s = self.show(&t);
                let hint = self.only_some.get(&self.at(span)).cloned().unwrap_or_else(|| "Give another value with ??, such as ${name ?? \"\"}".into());
                self.fail_hint(span, format!("This is {s}, so it may have no value to turn into text"), hint)
            }
            Ty::Date => self.fail_hint(span, "Date cannot be turned into text on its own", "Put the text together, such as ${d.getDate()}/${d.getMonth() + 1}/${d.getFullYear()}, or use d.toISOString()"),
            t => {
                let s = self.show(&t);
                self.fail(span, format!("{s} cannot be turned into text"))
            }
        }
    }

    /// Letters that no built-in font has would show as empty boxes.
    pub fn check_glyphs(&mut self, s: &str, span: Span) {
        // What the app's own fonts lack comes from the fonts of the system. Only the order of letters
        // written from right to left is not dealt with yet.
        let left = |c: char| matches!(c, '\u{0590}'..='\u{08ff}' | '\u{fb1d}'..='\u{fdff}' | '\u{fe70}'..='\u{feff}');
        if s.chars().any(left) {
            self.warn(span, "Languages written from right to left are not supported yet, so the words will be in the wrong order", None);
        }
    }
}

/// Something that is about to change: a variable or what a ref keeps.
struct Place<'a> {
    code: String,
    ty: Ty,
    late: bool,
    of: Of<'a>,
}
#[derive(Clone, Copy)]
enum Of<'a> {
    Name(&'a IdentifierReference<'a>),
    Current(&'a StaticMemberExpression<'a>),
}

/// `a ?? "text"`
pub fn has_text_instead<'b, 'a>(e: &'b Expression<'a>) -> Option<&'b LogicalExpression<'a>> {
    match e.without_parentheses() {
        Expression::LogicalExpression(l) if l.operator == L::Coalesce && matches!(l.right.without_parentheses(), Expression::StringLiteral(_) | Expression::TemplateLiteral(_)) => Some(l),
        _ => None,
    }
}

/// A list that nobody else has, so that changing it in place cannot be noticed.
fn fresh(e: &Expression) -> bool {
    match e.without_parentheses() {
        Expression::ArrayExpression(_) => true,
        Expression::CallExpression(c) => matches!(&c.callee, Expression::StaticMemberExpression(m) if matches!(m.property.name.as_str(), "map" | "filter" | "slice" | "concat" | "flatMap" | "split" | "from" | "toSorted" | "toReversed" | "sort" | "reverse")),
        _ => false,
    }
}

fn parse_literal(code: &str) -> Option<String> {
    // Only simple literals; anything with escapes stays as code.
    let inner = code.strip_prefix("Str::Static(\"")?.strip_suffix("\")")?;
    (!inner.contains(['\\', '"'])).then(|| inner.to_string())
}

/// A piece of text being put together.
pub enum Part {
    Text(String),
    Str(String),
    Num(String),
    Bool(String),
}

/// One `Str` out of many pieces.
pub fn join(parts: Vec<Part>) -> String {
    match &parts[..] {
        [] => return "Str::EMPTY".into(),
        [Part::Text(t)] => return literal(t),
        [Part::Str(c)] => return c.clone(),
        [Part::Num(c)] => return format!("Str::from(num({c}))"),
        _ => {}
    }
    let body: String = parts.iter().map(|p| match p {
        Part::Text(t) => format!("s.push_str({t:?}); "),
        Part::Str(c) => format!("s.push_str(&{c}); "),
        Part::Num(c) => format!("s.push_str(&num({c})); "),
        Part::Bool(c) => format!("s.push_str(if {c} {{ \"true\" }} else {{ \"false\" }}); "),
    }).collect();
    format!("{{ let mut s = String::new(); {body}Str::from(s) }}")
}
