//! Expressions. Each becomes a Rust expression that owns its value.
use crate::diag::closest;
use crate::types::{ident, key_name, Ev, Ty};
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
        self.expr_as(e, &Ty::Bool)
    }

    pub fn expr(&mut self, e: &'a Expression<'a>, want: Option<&Ty>) -> R<(String, Ty)> {
        let span = e.span();
        match e {
            Expression::ParenthesizedExpression(p) => self.expr(&p.expression, want),
            Expression::NumericLiteral(n) => Ok((number(n.value), Ty::Num)),
            Expression::BooleanLiteral(b) => Ok((b.value.to_string(), Ty::Bool)),
            Expression::StringLiteral(s) => {
                let Some(t) = s.value.as_str() else { return self.fail(span, "ข้อความนี้มีรหัสตัวอักษรที่ไม่สมบูรณ์") };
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
            Expression::Identifier(i) => self.name(&i.name, span),
            Expression::UnaryExpression(u) => match u.operator {
                U::LogicalNot => Ok((format!("(!{})", self.condition(&u.argument)?), Ty::Bool)),
                U::UnaryNegation => Ok((format!("(-{})", self.expr_as(&u.argument, &Ty::Num)?), Ty::Num)),
                U::UnaryPlus => Ok((self.expr_as(&u.argument, &Ty::Num)?, Ty::Num)),
                _ => self.fail(span, format!("ยังไม่รองรับ {}", u.operator.as_str())),
            },
            Expression::BinaryExpression(b) => self.binary(b),
            Expression::LogicalExpression(l) => {
                let op = match l.operator {
                    L::And => "&&",
                    L::Or => "||",
                    L::Coalesce => return self.fail(span, "ยังไม่รองรับ ??"),
                };
                let a = self.condition(&l.left)?;
                let b = self.condition(&l.right)?;
                Ok((format!("({a} {op} {b})"), Ty::Bool))
            }
            Expression::ConditionalExpression(c) => {
                let test = self.condition(&c.test)?;
                let (a, ta) = self.expr(&c.consequent, want)?;
                let (b, tb) = self.expr(&c.alternate, want.or(Some(&ta).filter(|t| **t != Ty::EmptyArray)))?;
                let t = match (want, &ta) {
                    (Some(w), _) => w.clone(),
                    (None, Ty::EmptyArray) => tb.clone(),
                    _ => ta.clone(),
                };
                let a = self.coerce(a, &ta, &t, c.consequent.span())?;
                let b = self.coerce(b, &tb, &t, c.alternate.span())?;
                Ok((format!("(if {test} {{ {a} }} else {{ {b} }})"), t))
            }
            Expression::StaticMemberExpression(m) => self.member(m),
            Expression::ComputedMemberExpression(_) => self.fail_hint(span, "ยังไม่รองรับการหยิบค่าด้วย [ ]", "ใช้ map, filter หรือ slice แทน"),
            Expression::CallExpression(c) => self.call(c, want == Some(&Ty::Task)),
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
            Expression::NullLiteral(_) => self.fail_hint(span, "ยังไม่รองรับ null ตรงนี้", "ใช้ค่าที่แปลว่า \"ไม่มี\" แทน เช่น -1 หรือ \"\""),
            Expression::AssignmentExpression(a) => self.assign(a),
            Expression::UpdateExpression(u) => {
                let SimpleAssignmentTarget::StaticMemberExpression(m) = &u.argument else { return self.no_change(span) };
                let op = if u.operator == oxc_syntax::operator::UpdateOperator::Increment { "+" } else { "-" };
                let (r, t) = self.ref_target(m, span)?;
                if t != Ty::Num {
                    return self.fail(span, "++ และ -- ใช้ได้กับ number");
                }
                Ok((format!("{{ let r = {r}; let v = (r.get() {op} 1f64); r.put(v) }}"), Ty::Void))
            }
            Expression::ChainExpression(c) => {
                if let ChainElement::CallExpression(c) = &c.expression {
                    if let Expression::StaticMemberExpression(m) = &c.callee {
                        if let (o, Ty::Spot) = self.expr(&m.object, None)? {
                            return self.spot(&o, m.property.name.as_str(), &c.arguments, c.span);
                        }
                    }
                }
                self.fail_hint(span, "?. ใช้ได้กับ ref ของแท็กเท่านั้น", "เช่น inputRef.current?.focus()")
            }
            Expression::AwaitExpression(a) => self.awaited(a),
            Expression::NewExpression(n) => self.new_(n, want),
            Expression::TSAsExpression(x) => {
                let w = self.ty(&x.type_annotation)?;
                let (c, t) = self.expr(&x.expression, Some(&w))?;
                if t != w {
                    let (a, b) = (self.show(&t), self.show(&w));
                    return self.fail_hint(span, format!("ใช้ as เปลี่ยน {a} เป็น {b} ไม่ได้"), "as บอกได้แค่ชนิดที่ตรงอยู่แล้ว บอกชนิดที่ตัวแปรหรือที่ useState<...> แทน");
                }
                Ok((c, t))
            }
            Expression::TSNonNullExpression(x) => match self.expr(&x.expression, want)? {
                (c, Ty::Spot) => Ok((c, Ty::Spot)),
                _ => self.fail_hint(span, "ไม่ต้องใส่ !", "ค่านี้ไม่มีทางเป็น null อยู่แล้ว"),
            },
            Expression::RegExpLiteral(_) => self.fail(span, "ยังไม่รองรับ regular expression"),
            Expression::TSSatisfiesExpression(_) | Expression::TSTypeAssertion(_) => {
                self.fail_hint(span, "ยังไม่รองรับ satisfies และ <ชนิด>ค่า", "บอกชนิดที่ตัวแปรหรือที่ useState<...> แทน")
            }
            _ => self.fail(span, "ยังไม่รองรับโค้ดแบบนี้"),
        }
    }

    fn no_change<T>(&mut self, span: Span) -> R<T> {
        self.fail_hint(span, "ยังไม่รองรับการเปลี่ยนค่าตัวแปร", "ค่าที่เปลี่ยนได้ให้เก็บด้วย useState แล้วเรียกตัวตั้งค่า เช่น setCount(count + 1) หรือเก็บใน useRef แล้วเขียน ref.current = ... ถ้าหน้าจอไม่ต้องวาดใหม่")
    }
    /// `r` of `r.current = ...`, and what it keeps.
    fn ref_target(&mut self, m: &'a StaticMemberExpression<'a>, span: Span) -> R<(String, Ty)> {
        let (o, t) = self.expr(&m.object, None)?;
        match t {
            Ty::Ref(t) if m.property.name == "current" => {
                if self.frame.drawing {
                    return self.fail_hint(span, "เปลี่ยน ref ระหว่างวาดหน้าจอไม่ได้", "เปลี่ยนใน useEffect หรือในปุ่ม");
                }
                Ok((o, (*t).clone()))
            }
            Ty::NodeRef => self.fail_hint(span, "ref ของแท็กเปลี่ยนเองไม่ได้", "ใส่ ref={...} ที่แท็ก แล้ว Recur จะตั้งให้"),
            Ty::Object(_) => self.fail_hint(span, "แก้ฟิลด์ของ object โดยตรงไม่ได้", "สร้างอันใหม่ เช่น setItem({ ...item, done: true })"),
            _ => self.no_change(span),
        }
    }
    fn assign(&mut self, a: &'a AssignmentExpression<'a>) -> R<(String, Ty)> {
        use oxc_syntax::operator::AssignmentOperator as A;
        let AssignmentTarget::StaticMemberExpression(m) = &a.left else { return self.no_change(a.span) };
        let (r, t) = self.ref_target(m, a.span)?;
        if a.operator == A::Assign {
            let v = self.expr_as(&a.right, &t)?;
            return Ok((format!("{{ let r = {r}; let v = {v}; r.put(v) }}"), Ty::Void));
        }
        let op = match a.operator { A::Addition => "+", A::Subtraction => "-", A::Multiplication => "*", A::Division => "/", A::Remainder => "%", o => return self.fail(a.span, format!("ยังไม่รองรับ {}", o.as_str())) };
        let v = match (&t, op) {
            (Ty::Str, "+") => {
                let more = self.text_part(&a.right)?;
                join(vec![Part::Str("r.get()".into()), more])
            }
            (Ty::Num, _) => format!("(r.get() {op} {})", self.expr_as(&a.right, &Ty::Num)?),
            _ => {
                let s = self.show(&t);
                return self.fail(a.span, format!("ใช้ {} กับ {s} ไม่ได้", a.operator.as_str()));
            }
        };
        Ok((format!("{{ let r = {r}; let v = {v}; r.put(v) }}"), Ty::Void))
    }
    /// `inputRef.current?.focus()`
    fn spot(&mut self, o: &str, name: &str, args: &'a [Argument<'a>], span: Span) -> R<(String, Ty)> {
        let w = match name { "focus" => "Focus", "blur" => "Blur", "select" => "Select", "scrollIntoView" => "Show", _ => return self.fail_hint(span, format!("ref ของแท็กยังไม่มี {name}"), "ใช้ได้: focus(), blur(), select() และ scrollIntoView()") };
        if !args.is_empty() {
            return self.fail(args[0].span(), format!("{name} ตรงนี้ไม่รับค่า"));
        }
        if self.frame.drawing {
            return self.fail_hint(span, format!("เรียก {name} ระหว่างวาดหน้าจอไม่ได้"), "เรียกใน useEffect หรือในปุ่ม");
        }
        Ok((format!("{{ let r = {o}; r.wish({}, Wish::{w}) }}", self.frame.st), Ty::Void))
    }

    fn name(&mut self, name: &str, span: Span) -> R<(String, Ty)> {
        if let Some(l) = self.local(name) {
            if l.ty.is_event() && l.depth < self.frame.captures.len() {
                return self.fail_hint(span, format!("ใช้ {name} ได้เฉพาะระหว่างที่จัดการเหตุการณ์เท่านั้น"), "เก็บค่าที่ต้องใช้ไว้ใน const ก่อน เช่น const text = e.target.value");
            }
            return Ok((if l.ty.is_copy() { l.rust } else { format!("{}.clone()", l.rust) }, l.ty));
        }
        if let Some(g) = self.global(name) {
            let st = self.frame.st;
            return match self.signature(g)? {
                Sig::Const { rust, ty } => Ok((format!("{rust}({st})"), ty)),
                Sig::Func { rust, params, ret } => {
                    if params.iter().any(|p| p.optional) {
                        return self.fail_hint(span, format!("ส่ง {name} ต่อเป็นค่าไม่ได้ เพราะมีพารามิเตอร์ที่ไม่บังคับ"), format!("ครอบด้วย (x) => {name}(x)"));
                    }
                    let t = Ty::func(params.iter().map(|p| p.ty.clone()).collect(), ret);
                    let ps: String = params.iter().enumerate().map(|(i, p)| format!(", a{i}: {}", self.rust(&p.ty))).collect();
                    let args: String = (0..params.len()).map(|i| format!(", a{i}")).collect();
                    Ok((format!("{{ let f: {} = Rc::new(|st: &mut Store{ps}| {rust}(st{args})); f }}", self.rust(&t)), t))
                }
                Sig::Component { .. } => self.fail_hint(span, format!("{name} เป็นคอมโพเนนต์"), format!("เขียนเป็น <{name} />")),
                Sig::Command(_) => self.fail_hint(span, format!("{name} เป็นคำสั่ง native ใช้เป็นค่าไม่ได้"), format!("เริ่มงานด้วย startTask({name}, {{ ... }}, {{ onDone, onError }})")),
            };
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
            "undefined" => self.fail_hint(span, "ยังไม่รองรับ undefined", "ใช้ค่าที่แปลว่า \"ไม่มี\" แทน เช่น -1 หรือ \"\""),
            "NaN" => Ok(("f64::NAN".into(), Ty::Num)),
            "Infinity" => Ok(("f64::INFINITY".into(), Ty::Num)),
            "localStorage" | "sessionStorage" => self.fail_hint(span, format!("ไม่มี {name} เพราะแอปไม่ได้รันในเบราว์เซอร์"), "เก็บข้อมูลด้วย saveData และอ่านด้วย loadData จาก \"recur\""),
            "fetch" => self.fail_hint(span, "ไม่มี fetch เพราะแอปไม่ได้รันในเบราว์เซอร์", "ใช้ fetchJson หรือ fetchText จาก \"recur\" เช่น fetchJson<City[]>(\"https://...\", { onDone: (cities) => ..., onError: (e) => ... })"),
            "window" | "document" | "requestAnimationFrame" | "alert" | "Date" | "JSON" => {
                self.fail(span, format!("ไม่มี {name} เพราะแอปไม่ได้รันในเบราว์เซอร์"))
            }
            _ if crate::native::FUNCTIONS.contains(&name) => {
                let like = if name.ends_with("Window") { format!("เช่น onClick={{() => {name}()}}") } else { format!("เช่น () => {name}(...)") };
                self.fail_hint(span, format!("ใช้ {name} ได้แบบเรียกเท่านั้น ส่งต่อเป็นค่าไม่ได้"), like)
            }
            _ => {
                let names = self.value_names();
                let near = closest(name, names.iter().map(|s| s.as_str())).map(|k| format!("หมายถึง {k} หรือเปล่า"));
                self.report(span, format!("ไม่พบชื่อ {name}"), near);
                Err(())
            }
        }
    }

    fn binary(&mut self, b: &'a BinaryExpression<'a>) -> R<(String, Ty)> {
        let op = match b.operator {
            B::Addition => {
                // `+` is addition or joining text, depending on the sides.
                let (l, tl) = self.expr(&b.left, None)?;
                let (r, tr) = self.expr(&b.right, None)?;
                if tl == Ty::Num && tr == Ty::Num {
                    return Ok((format!("({l} + {r})"), Ty::Num));
                }
                if tl == Ty::Str || tr == Ty::Str {
                    let a = self.part(l, tl, b.left.span())?;
                    let c = self.part(r, tr, b.right.span())?;
                    return Ok((join(vec![a, c]), Ty::Str));
                }
                let (x, y) = (self.show(&tl), self.show(&tr));
                return self.fail(b.span, format!("บวก {x} กับ {y} ไม่ได้"));
            }
            B::StrictEquality | B::StrictInequality if matches!(b.right.without_parentheses(), Expression::NullLiteral(_)) => {
                let (l, t) = self.expr(&b.left, None)?;
                if t != Ty::Spot {
                    return self.fail_hint(b.span, format!("{} ไม่มีทางเป็น null", self.show(&t)), "ค่าใน Recur ไม่มี null นอกจาก current ของ ref ของแท็ก");
                }
                return Ok((format!("({}{l}.is_there())", if b.operator == B::StrictEquality { "!" } else { "" }), Ty::Bool));
            }
            B::StrictEquality | B::StrictInequality => {
                let (l, tl) = self.expr(&b.left, None)?;
                let (r, tr) = self.expr(&b.right, None)?;
                if tl != tr {
                    let (x, y) = (self.show(&tl), self.show(&tr));
                    return self.fail(b.span, format!("เทียบ {x} กับ {y} ไม่ได้ เพราะไม่มีทางเท่ากัน"));
                }
                if !matches!(tl, Ty::Num | Ty::Str | Ty::Bool) {
                    return self.fail_hint(b.span, format!("ยังเทียบ {} ตรง ๆ ไม่ได้", self.show(&tl)), "เทียบทีละฟิลด์ เช่น a.id === b.id");
                }
                let op = if b.operator == B::StrictEquality { "==" } else { "!=" };
                return Ok((format!("({l} {op} {r})"), Ty::Bool));
            }
            B::Equality => return self.fail(b.span, "ใช้ === แทน =="),
            B::Inequality => return self.fail(b.span, "ใช้ !== แทน !="),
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
            _ => return self.fail(b.span, format!("ยังไม่รองรับ {}", b.operator.as_str())),
        };
        let l = self.expr_as(&b.left, &Ty::Num)?;
        let r = self.expr_as(&b.right, &Ty::Num)?;
        Ok((format!("({l} {op} {r})"), if op.contains(['<', '>']) { Ty::Bool } else { Ty::Num }))
    }

    fn member(&mut self, m: &'a StaticMemberExpression<'a>) -> R<(String, Ty)> {
        let name = m.property.name.as_str();
        if let Expression::Identifier(i) = &m.object {
            if i.name == "Math" && self.local("Math").is_none() {
                return match name {
                    "PI" => Ok(("std::f64::consts::PI".into(), Ty::Num)),
                    "E" => Ok(("std::f64::consts::E".into(), Ty::Num)),
                    _ => self.fail(m.span, format!("ยังไม่มี Math.{name}")),
                };
            }
        }
        let (o, t) = self.expr(&m.object, None)?;
        if t.is_event() {
            return self.event_field(&o, &t, name, m.property.span);
        }
        match (&t, name) {
            (Ty::Array(_) | Ty::EmptyArray, "length") => Ok((format!("({o}.len() as f64)"), Ty::Num)),
            (Ty::Ref(t), "current") => Ok((format!("{}.get()", o.strip_suffix(".clone()").unwrap_or(&o)), (**t).clone())),
            (Ty::NodeRef, "current") => Ok((o, Ty::Spot)),
            (Ty::File, "name") => Ok((format!("{o}.name.clone()"), Ty::Str)),
            (Ty::Str, "length") => Ok((format!("str_len(&{o})"), Ty::Num)),
            (Ty::Object(i), _) => {
                let fields = &self.objects[*i].fields;
                if let Some((_, ft)) = fields.iter().find(|f| f.0 == name) {
                    // Read the field in place instead of copying the whole object first.
                    let base = o.strip_suffix(".clone()").filter(|b| b.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '.' || !c.is_ascii())).unwrap_or(&o);
                    let clone = if ft.is_copy() { "" } else { ".clone()" };
                    return Ok((format!("{base}.f_{}{clone}", ident(name)), ft.clone()));
                }
                let near = closest(name, fields.iter().map(|f| f.0.as_str())).map(|k| format!("หมายถึง {k} หรือเปล่า"));
                let s = self.show(&t);
                self.report(m.property.span, format!("{s} ไม่มี {name}"), near);
                Err(())
            }
            _ => {
                let s = self.show(&t);
                self.fail(m.property.span, format!("{s} ไม่มี .{name} หรือยังไม่รองรับ"))
            }
        }
    }

    /// `e.key`, `e.target.value` and the like.
    pub fn event_field(&mut self, code: &str, t: &Ty, name: &str, span: Span) -> R<(String, Ty)> {
        let (field, ty) = match (t, name) {
            (Ty::Event(k), "target" | "currentTarget") if *k != Ev::Mouse && *k != Ev::Form => return Ok((code.to_string(), Ty::Target(*k))),
            (Ty::Target(_), "value") => ("value.clone()", Ty::Str),
            (Ty::Target(Ev::Change), "checked") => ("checked", Ty::Bool),
            (Ty::Event(Ev::Key), "key") => ("key.clone()", Ty::Str),
            (Ty::Event(Ev::Key), "shiftKey") => ("shift", Ty::Bool),
            (Ty::Event(Ev::Key), "ctrlKey") => ("ctrl", Ty::Bool),
            (Ty::Event(Ev::Key), "altKey") => ("alt", Ty::Bool),
            (Ty::Event(Ev::Key), "metaKey") => ("meta", Ty::Bool),
            (Ty::Event(Ev::Key), "repeat") => ("repeat", Ty::Bool),
            _ => {
                let has = match t {
                    Ty::Event(Ev::Mouse) => "MouseEvent มี stopPropagation() และ preventDefault()",
                    Ty::Event(Ev::Form) => "FormEvent มี preventDefault() และ stopPropagation() ค่าในช่องให้อ่านจาก state",
                    Ty::Event(Ev::Key) => "KeyboardEvent มี key, shiftKey, ctrlKey, altKey, metaKey, repeat และ target.value",
                    Ty::Event(Ev::Change) => "ChangeEvent มี target.value และ target.checked",
                    Ty::Event(Ev::Focus) => "FocusEvent มี target.value",
                    _ => "e.target มี value และ checked",
                };
                return self.fail_hint(span, format!("ยังไม่รองรับ .{name} ของเหตุการณ์"), has);
            }
        };
        Ok((format!("{code}.{field}"), ty))
    }

    // ---- calls ----

    fn call(&mut self, c: &'a CallExpression<'a>, keep: bool) -> R<(String, Ty)> {
        let mut args: Vec<&'a Expression<'a>> = Vec::new();
        for a in &c.arguments {
            match a.as_expression() {
                Some(x) => args.push(x),
                None => return self.fail(a.span(), "ยังไม่รองรับ ... ในการเรียกฟังก์ชัน"),
            }
        }
        if let Expression::StaticMemberExpression(m) = c.callee.without_parentheses() {
            return self.method(c, m, &args);
        }
        if let Expression::Identifier(i) = c.callee.without_parentheses() {
            let name = i.name.as_str();
            if let Some(l) = self.local(name) {
                if let Ty::Setter(t) = &l.ty {
                    return self.set(&l.rust, t, &args, c.span, name);
                }
            } else if let Some(g) = self.global(name) {
                if let Sig::Func { rust, params, ret } = self.signature(g)? {
                    return self.call_named(c.span, name, &rust, &params, ret, &args);
                }
            } else {
                if let Some(f) = self.native_function(name) {
                    return self.native_call(f, c, &args, keep);
                }
                if crate::native::FUNCTIONS.contains(&name) {
                    return self.fail_hint(c.span, format!("ยังไม่ได้ import {name}"), format!("เติม import {{ {name} }} from \"recur\" ด้านบน"));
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
                            _ => self.fail(x.span(), "Number() ใช้ได้กับ string และ number"),
                        };
                    }
                    ("encodeURIComponent", [x]) => return Ok((format!("encode_part(&{})", self.expr_as(x, &Ty::Str)?), Ty::Str)),
                    ("isNaN", [x]) => return Ok((format!("f64::is_nan({})", self.expr_as(x, &Ty::Num)?), Ty::Bool)),
                    ("setTimeout" | "setInterval", [f, ..]) if args.len() <= 2 => {
                        if self.frame.drawing {
                            return self.fail_hint(c.span, format!("เรียก {name} ระหว่างวาดหน้าจอไม่ได้"), "เรียกใน useEffect หรือในปุ่ม");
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
                    _ if self.is_hook(name, "useEffect") => return self.fail_hint(c.span, "useEffect ต้องอยู่บนสุดของคอมโพเนนต์", "ห้ามอยู่ใน if, ในฟังก์ชันย่อย หรือหลัง return"),
                    ("useEffect", _) => return self.fail_hint(c.span, "ยังไม่ได้ import useEffect", "เติม import { useEffect } from \"recur\" ด้านบน"),
                    _ if self.is_use_state(name) => return self.fail_hint(c.span, "ใช้ useState แบบนี้ไม่ได้", "เขียนเป็น const [value, setValue] = useState(...) ที่บนสุดของคอมโพเนนต์"),
                    ("useState", _) => return self.fail_hint(c.span, "ยังไม่ได้ import useState", "เติม import { useState } from \"recur\" ด้านบน"),
                    _ if self.is_hook(name, "useWindow") => {
                        if !args.is_empty() || !self.hooks_allowed() {
                            return self.fail_hint(c.span, "useWindow ต้องอยู่บนสุดของคอมโพเนนต์ และไม่รับค่า", "เขียนแบบ const { maximized, focused } = useWindow()");
                        }
                        let t = self.object_type(Some("WindowState".into()), vec![("maximized".into(), Ty::Bool), ("focused".into(), Ty::Bool)], Vec::new());
                        return Ok((format!("{} {{ f_maximized: cx.store.window_is(0f64), f_focused: cx.store.window_is(1f64) }}", self.rust(&t)), t));
                    }
                    ("useWindow", _) => return self.fail_hint(c.span, "ยังไม่ได้ import useWindow", "เติม import { useWindow } from \"recur\" ด้านบน"),
                    _ if self.is_hook(name, "useRef") => return self.fail_hint(c.span, "ใช้ useRef แบบนี้ไม่ได้", "เขียนเป็น const timer = useRef(0) ที่บนสุดของคอมโพเนนต์"),
                    ("useRef", _) => return self.fail_hint(c.span, "ยังไม่ได้ import useRef", "เติม import { useRef } from \"recur\" ด้านบน"),
                    (n, _) if n.starts_with("use") && n[3..].starts_with(|c: char| c.is_uppercase()) => return self.fail_hint(c.span, format!("ยังไม่มี {n}"), "ใช้ได้: useState, useEffect, useRef และ useWindow"),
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
            return self.fail_hint(span, "เรียกฟังก์ชัน async ระหว่างวาดหน้าจอไม่ได้", "เรียกใน useEffect หรือในปุ่ม");
        }
        match &t {
            Ty::Func(ft) => {
                if ft.params.len() != args.len() {
                    return self.fail(span, format!("ต้องส่ง {} ค่า แต่ส่งมา {}", ft.params.len(), args.len()));
                }
                let mut lets = format!("let f = {f}; ");
                for (i, a) in args.iter().enumerate() {
                    lets += &format!("let a{i} = {}; ", self.expr_as(a, &ft.params[i])?);
                }
                let list: String = (0..args.len()).map(|i| format!(", a{i}")).collect();
                Ok((format!("{{ {lets}f({st}{list}) }}"), ft.ret.clone()))
            }
            Ty::Setter(v) => {
                let v = v.clone();
                self.set(&f, &v, args, span, "ตัวตั้งค่า state")
            }
            _ => {
                let s = self.show(&t);
                self.fail(span, format!("{s} ไม่ใช่ฟังก์ชัน จึงเรียกไม่ได้"))
            }
        }
    }

    fn call_named(&mut self, span: Span, name: &str, rust: &str, params: &[crate::ui::Param], ret: Ty, args: &[&'a Expression<'a>]) -> R<(String, Ty)> {
        let need = params.iter().filter(|p| !p.optional).count();
        if args.len() < need || args.len() > params.len() {
            let want = if need == params.len() { need.to_string() } else { format!("{need} ถึง {}", params.len()) };
            return self.fail(span, format!("{name} ต้องการ {want} ค่า แต่ส่งมา {}", args.len()));
        }
        if self.frame.drawing && matches!(ret, Ty::Promise(_)) {
            return self.fail_hint(span, format!("เรียก {name} ระหว่างวาดหน้าจอไม่ได้ เพราะเป็นฟังก์ชัน async"), "เรียกใน useEffect หรือในปุ่ม");
        }
        let st = self.frame.st;
        let mut lets = String::new();
        let mut list = String::new();
        for (i, p) in params.iter().enumerate() {
            match args.get(i) {
                Some(a) => {
                    let v = self.expr_as(a, &p.ty)?;
                    lets += &if p.optional { format!("let a{i} = Some({v}); ") } else { format!("let a{i} = {v}; ") };
                    list += &format!(", a{i}");
                }
                None => list += ", None",
            }
        }
        Ok((format!("{{ {lets}{rust}({st}{list}) }}"), ret))
    }

    fn set(&mut self, setter: &str, t: &Ty, args: &[&'a Expression<'a>], span: Span, name: &str) -> R<(String, Ty)> {
        if self.frame.drawing {
            return self.fail_hint(span, format!("เรียก {name} ระหว่างวาดหน้าจอไม่ได้"), format!("เรียกจากปุ่มแทน เช่น onClick={{() => {name}(...)}}"));
        }
        let [arg] = args else { return self.fail(span, format!("{name} ต้องการ 1 ค่า")) };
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

    fn method(&mut self, c: &'a CallExpression<'a>, m: &'a StaticMemberExpression<'a>, args: &[&'a Expression<'a>]) -> R<(String, Ty)> {
        let name = m.property.name.as_str();
        let span = c.span;
        if let Expression::Identifier(i) = &m.object {
            let free = self.local(&i.name).is_none() && self.global(&i.name).is_none();
            match i.name.as_str() {
                "Math" if free => return self.math(span, name, args),
                "Date" if free && name == "now" && args.is_empty() => return Ok(("date_now()".into(), Ty::Num)),
                "Promise" if free => return self.promise_static(name, args, span),
                "Array" if free && name == "from" => return self.array_from(span, args),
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
            if args.len() == n { Ok(()) } else { c.fail(span, format!("{name} ต้องการ {n} ค่า แต่ส่งมา {}", args.len())) }
        };
        match (&t, name) {
            (Ty::Promise(t), _) => self.promise_method(name, o, t, args, span),
            (Ty::Spot, _) => self.spot(&o, name, &c.arguments, span),
            (Ty::Task, "cancel") => {
                count(self, 0)?;
                if self.frame.drawing {
                    return self.fail_hint(span, "ยกเลิกงานระหว่างวาดหน้าจอไม่ได้", "เรียกในปุ่มหรือใน useEffect");
                }
                Ok((format!("{{ let j = {o}; {st}.cancel(j) }}"), Ty::Void))
            }
            (Ty::Array(item), _) => {
                let item = (**item).clone();
                let rt = self.rust(&item);
                match name {
                    "map" => {
                        count(self, 1)?;
                        let (f, r) = self.callback(args[0], &[item, Ty::Num], None)?;
                        if r == Ty::Void || r == Ty::EmptyArray {
                            return self.fail(args[0].span(), "ฟังก์ชันใน map ต้องคืนค่า");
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
                        let (init, ti) = self.expr(args[1], None)?;
                        if ti == Ty::EmptyArray {
                            return self.fail(args[1].span(), "ไม่รู้ว่ารายการว่างนี้เก็บอะไร");
                        }
                        let (f, _) = self.callback(args[0], &[ti.clone(), item, Ty::Num], Some(&ti))?;
                        Ok((format!("{{ let a = {o}; let mut r = {init}; let mut f = {f}; for (i, x) in a.iter().enumerate() {{ r = f({st}, r, x.clone(), i as f64); }} r }}"), ti))
                    }
                    "includes" | "indexOf" => {
                        count(self, 1)?;
                        if !matches!(item, Ty::Num | Ty::Str | Ty::Bool) {
                            return self.fail_hint(span, format!("ยังใช้ {name} กับรายการของ {} ไม่ได้", self.show(&item)), "ใช้ some(x => x.id === id)");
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
                        count(self, 1)?;
                        if !matches!(item, Ty::Num | Ty::Str) {
                            return self.fail(span, "join ใช้ได้กับ string[] และ number[]");
                        }
                        let v = self.expr_as(args[0], &Ty::Str)?;
                        let each = if item == Ty::Num { "s.push_str(&num(*x));" } else { "s.push_str(x);" };
                        Ok((format!("{{ let a = {o}; let j = {v}; let mut s = String::new(); for (i, x) in a.iter().enumerate() {{ if i > 0 {{ s.push_str(&j); }} {each} }} Str::from(s) }}"), Ty::Str))
                    }
                    "push" | "pop" | "shift" | "unshift" | "splice" | "sort" | "reverse" | "fill" => {
                        let hint = match name {
                            "push" => "ใช้ [...items, x]",
                            "unshift" => "ใช้ [x, ...items]",
                            "splice" | "pop" | "shift" => "ใช้ filter หรือ slice",
                            _ => "รุ่นนี้ยังไม่มีตัวเรียงลำดับ",
                        };
                        self.fail_hint(m.property.span, format!("{name} แก้รายการเดิมโดยตรง ซึ่งใช้ไม่ได้"), hint)
                    }
                    "find" | "at" => self.fail_hint(m.property.span, format!("ยังไม่รองรับ {name} เพราะอาจได้ undefined"), "ใช้ filter แล้วดู length หรือใช้ findIndex"),
                    _ => self.fail(m.property.span, format!("ยังไม่รองรับ .{name}() ของรายการ")),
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
                    _ => self.fail(m.property.span, format!("ยังไม่รองรับ .{name}() ของข้อความ")),
                }
            }
            (Ty::Num, "toFixed") => {
                let d = match args { [] => "0f64".to_string(), [d] => self.expr_as(d, &Ty::Num)?, _ => return self.fail(span, "toFixed รับได้ค่าเดียว") };
                Ok((format!("to_fixed({o}, {d})"), Ty::Str))
            }
            (Ty::Num, "toString") => { count(self, 0)?; Ok((format!("Str::from(num({o}))"), Ty::Str)) }
            (Ty::Event(_), "stopPropagation") => { count(self, 0)?; Ok((format!("{o}.stop_propagation()"), Ty::Void)) }
            (Ty::Event(_), "preventDefault") => { count(self, 0)?; Ok((format!("{o}.prevent_default()"), Ty::Void)) }
            (Ty::Event(_) | Ty::Target(_), _) => self.event_field(&o, &t, name, m.property.span),
            (Ty::Object(i), _) if self.objects[*i].fields.iter().any(|f| f.0 == name) => {
                let (f, t) = self.member(m)?;
                self.call_value(span, f, t, args)
            }
            _ => {
                let s = self.show(&t);
                self.fail(m.property.span, format!("{s} ไม่มี .{name}() หรือยังไม่รองรับ"))
            }
        }
    }

    fn math(&mut self, span: Span, name: &str, args: &[&'a Expression<'a>]) -> R<(String, Ty)> {
        let mut a = Vec::new();
        for x in args {
            a.push(self.expr_as(x, &Ty::Num)?);
        }
        let code = match (name, &a[..]) {
            ("floor" | "ceil" | "abs" | "sqrt" | "trunc", [x]) => format!("f64::{name}({x})"),
            ("round", [x]) => format!("round({x})"),
            ("min" | "max", [first, rest @ ..]) => rest.iter().fold(first.clone(), |acc, x| format!("{name}({acc}, {x})")),
            ("pow", [x, y]) => format!("f64::powf({x}, {y})"),
            _ => return self.fail(span, format!("ยังไม่รองรับ Math.{name} แบบนี้")),
        };
        Ok((code, Ty::Num))
    }

    /// `Array.from({ length: n }, (_, i) => ...)`
    fn array_from(&mut self, span: Span, args: &[&'a Expression<'a>]) -> R<(String, Ty)> {
        let usage = "เขียนแบบ Array.from({ length: 10 }, (_, i) => ...)";
        let [Expression::ObjectExpression(o), f] = args else { return self.fail(span, usage) };
        let [ObjectPropertyKind::ObjectProperty(p)] = &o.properties[..] else { return self.fail(span, usage) };
        if key_name(&p.key).as_deref() != Some("length") {
            return self.fail(span, usage);
        }
        let n = self.expr_as(&p.value, &Ty::Num)?;
        // The first argument is `undefined` in JavaScript, so the code cannot sensibly read it.
        let (f, r) = self.callback(f, &[Ty::Num, Ty::Num], None)?;
        if r == Ty::Void || r == Ty::EmptyArray {
            return self.fail(args[1].span(), "ฟังก์ชันนี้ต้องคืนค่า");
        }
        let (st, rr) = (self.frame.st, self.rust(&r));
        Ok((format!("{{ let n = array_len({n}); let mut f = {f}; let mut out: Vec<{rr}> = Vec::with_capacity(n); for i in 0..n {{ out.push(f({st}, f64::NAN, i as f64)); }} Rc::new(out) }}"), Ty::array(r)))
    }

    // ---- functions as values ----

    /// A function used right here (`map`, `filter`): a plain Rust closure, no allocation.
    pub fn callback(&mut self, e: &'a Expression<'a>, params: &[Ty], ret: Option<&Ty>) -> R<(String, Ty)> {
        let f = match e.without_parentheses() {
            Expression::ArrowFunctionExpression(f) => self.arrow_like(f)?,
            Expression::FunctionExpression(f) => self.fn_like(f)?,
            _ => {
                let (code, t) = self.expr(e, None)?;
                let Ty::Func(ft) = &t else { return self.fail(e.span(), "ตรงนี้ต้องเป็นฟังก์ชัน") };
                if !params.starts_with(&ft.params) || ret.map_or(false, |r| *r != ft.ret) {
                    let s = self.show(&t);
                    return self.fail(e.span(), format!("ใช้ฟังก์ชัน {s} ตรงนี้ไม่ได้ เพราะชนิดไม่ตรง"));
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
        let task = self.frame.task.take();
        let r = self.scoped(|c| {
            let (_, args, start) = c.params(f, Some(params))?;
            let (body, t) = c.fn_body(f)?;
            Ok((format!("|st: &mut Store{args}| -> {} {{ {start}{body} }}", c.rust(&t)), t))
        });
        self.frame.ret = old_ret;
        self.frame.st = old_st;
        self.frame.task = task;
        r
    }

    /// Compiles something that will run later and must own what it uses.
    pub fn owning<T>(&mut self, st: &'static str, ret: Ret, drawing: bool, f: impl FnOnce(&mut Self) -> R<T>) -> R<(String, T)> {
        self.frame.captures.push(BTreeMap::new());
        let old = (std::mem::replace(&mut self.frame.ret, ret), std::mem::replace(&mut self.frame.st, st), std::mem::replace(&mut self.frame.drawing, drawing), self.frame.task.take());
        let r = self.scoped(f);
        (self.frame.ret, self.frame.st, self.frame.drawing, self.frame.task) = old;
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
                return c.fail(f.params.items[p].span, "ค่าเริ่มต้นของพารามิเตอร์ใช้ได้เฉพาะฟังก์ชันที่ประกาศนอกคอมโพเนนต์");
            }
            let (body, ret) = c.fn_body(f)?;
            let params = match &ft { Some(f) => f.params.clone(), None => ps.into_iter().map(|p| p.ty).collect() };
            Ok((args, start, body, params, ret))
        })?;
        let t = Ty::func(params, ret.clone());
        let (rt, rr) = (self.rust(&t), self.rust(&ret));
        Ok((format!("{{ {clones}let f: {rt} = Rc::new(move |st: &mut Store{args}| -> {rr} {{ {start}{body} }}); f }}"), t))
    }

    // ---- lists, objects, text ----

    fn array(&mut self, a: &'a ArrayExpression<'a>, want: Option<&Ty>) -> R<(String, Ty)> {
        let mut item = match want { Some(Ty::Array(t)) => Some((**t).clone()), _ => None };
        if a.elements.is_empty() {
            return Ok(("Rc::new(Vec::new())".into(), item.map_or(Ty::EmptyArray, Ty::array)));
        }
        let mut code = String::new();
        for e in &a.elements {
            match e {
                ArrayExpressionElement::SpreadElement(s) => {
                    let w = item.clone().map(Ty::array);
                    let (c, t) = self.expr(&s.argument, w.as_ref())?;
                    let c = match (&w, &t) {
                        (Some(w), _) => self.coerce(c, &t, w, s.span)?,
                        (None, Ty::Array(t)) => {
                            item = Some((**t).clone());
                            c
                        }
                        _ => {
                            let s_ = self.show(&t);
                            return self.fail(s.span, format!("กระจาย {s_} ลงในรายการไม่ได้"));
                        }
                    };
                    code += &format!("out.extend({c}.iter().cloned()); ");
                }
                ArrayExpressionElement::Elision(x) => return self.fail(x.span, "มีช่องว่างในรายการ"),
                _ => {
                    let x = e.to_expression();
                    let (c, t) = self.expr(x, item.as_ref())?;
                    let c = match &item {
                        Some(w) => self.coerce(c, &t, &w.clone(), x.span())?,
                        None if matches!(t, Ty::EmptyArray | Ty::Void | Ty::Event(_) | Ty::Target(_)) => return self.fail(x.span(), "ไม่รู้ชนิดของค่านี้"),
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

    fn object(&mut self, o: &'a ObjectExpression<'a>, want: Option<&Ty>) -> R<(String, Ty)> {
        let want = match want { Some(Ty::Object(i)) => Some(*i), _ => None };
        let mut base: Option<(String, usize)> = None;
        let mut fields: Vec<(String, String, Ty, Span)> = Vec::new();
        for (n, p) in o.properties.iter().enumerate() {
            match p {
                ObjectPropertyKind::SpreadProperty(s) => {
                    if n > 0 {
                        return self.fail_hint(s.span, "... ต้องอยู่เป็นตัวแรก", "เช่น { ...item, done: true }");
                    }
                    let (c, t) = self.expr(&s.argument, None)?;
                    let Ty::Object(i) = t else { return self.fail(s.span, "หลัง ... ต้องเป็น object") };
                    base = Some((c, i));
                }
                ObjectPropertyKind::ObjectProperty(p) => {
                    if p.computed || p.method || p.kind != PropertyKind::Init {
                        return self.fail(p.span, "ตรงนี้ใส่ได้เฉพาะ ชื่อ: ค่า");
                    }
                    let Some(key) = key_name(&p.key) else { return self.fail(p.key.span(), "ชื่อฟิลด์ต้องเป็นคำธรรมดา") };
                    if fields.iter().any(|f| f.0 == key) {
                        return self.fail(p.span, format!("มี {key} ซ้ำ"));
                    }
                    let shape = want.or(base.as_ref().map(|b| b.1));
                    let ft = shape.and_then(|i| self.objects[i].fields.iter().find(|f| f.0 == key).map(|f| f.1.clone()));
                    if let (Some(i), None) = (shape, &ft) {
                        let near = closest(&key, self.objects[i].fields.iter().map(|f| f.0.as_str())).map(|k| format!("หมายถึง {k} หรือเปล่า"));
                        let s = self.show(&Ty::Object(i));
                        self.report(p.key.span(), format!("{s} ไม่มี {key}"), near);
                        return Err(());
                    }
                    let (c, t) = self.expr(&p.value, ft.as_ref())?;
                    let (c, t) = match ft {
                        Some(w) => (self.coerce(c, &t, &w, p.value.span())?, w),
                        None => (c, t),
                    };
                    if matches!(t, Ty::EmptyArray | Ty::Void | Ty::Event(_) | Ty::Target(_)) {
                        return self.fail(p.value.span(), format!("ไม่รู้ชนิดของ {key}"));
                    }
                    fields.push((key, c, t, p.span));
                }
            }
        }
        if let Some((b, i)) = base {
            let sets: String = fields.iter().map(|(n, c, ..)| format!("let v = {c}; o.f_{} = v; ", ident(n))).collect();
            return Ok((format!("{{ let mut o = {b}; {sets}o }}"), Ty::Object(i)));
        }
        let t = match want {
            Some(i) => {
                let ours = self.objects[i].name.as_deref() == Some("CommandError");
                if ours && !fields.iter().any(|f| f.0 == "status") {
                    fields.push(("status".into(), "0f64".into(), Ty::Num, o.span));
                }
                let missing: Vec<String> = self.objects[i].fields.iter().filter(|f| !fields.iter().any(|x| x.0 == f.0)).map(|f| f.0.clone()).collect();
                if !missing.is_empty() {
                    return self.fail(o.span, format!("ขาด {} ที่ {} ต้องมี", missing.join(", "), self.show(&Ty::Object(i))));
                }
                Ty::Object(i)
            }
            None => self.object_type(None, fields.iter().map(|f| (f.0.clone(), f.2.clone())).collect(), Vec::new()),
        };
        let list: Vec<String> = fields.iter().map(|(n, c, ..)| format!("f_{}: {c}", ident(n))).collect();
        Ok((format!("{} {{ {} }}", self.rust(&t), list.join(", ")), t))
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
        let (c, t) = self.expr(e, None)?;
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
            t => {
                let s = self.show(&t);
                self.fail(span, format!("แปลง {s} เป็นข้อความไม่ได้"))
            }
        }
    }

    /// Letters that no built-in font has would show as empty boxes.
    pub fn check_glyphs(&mut self, s: &str, span: Span) {
        // What the app's own fonts lack comes from the fonts of the system. Only the order of letters
        // written from right to left is not dealt with yet.
        let left = |c: char| matches!(c, '\u{0590}'..='\u{08ff}' | '\u{fb1d}'..='\u{fdff}' | '\u{fe70}'..='\u{feff}');
        if s.chars().any(left) {
            self.warn(span, "ยังไม่รองรับภาษาที่เขียนจากขวาไปซ้าย ลำดับคำจะผิด", None);
        }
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
