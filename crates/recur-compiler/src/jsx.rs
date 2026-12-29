//! JSX to calls that update the node tree.
use crate::css::TAGS;
use crate::diag::closest;
use crate::expr::{has_text_instead, join, literal, number, Part};
use crate::types::{Ev, Ty};
use crate::ui::{contains_return, Body, Compiler, Ret, Sig, R};
use oxc_ast::ast::*;
use oxc_span::{GetSpan, Span};
use std::fmt::Write;

/// Whether this can only make sense as something to draw.
fn draws(e: &Expression) -> bool {
    match e.without_parentheses() {
        Expression::JSXElement(_) | Expression::JSXFragment(_) | Expression::NullLiteral(_) => true,
        Expression::ConditionalExpression(c) => draws(&c.consequent) || draws(&c.alternate),
        Expression::LogicalExpression(l) => draws(&l.right),
        Expression::CallExpression(c) => map_callback(c).map_or(false, |(_, f)| match &f.body {
            ArrowFunctionBody::FunctionBody(b) => b.statements.iter().any(|s| matches!(s, Statement::ReturnStatement(r) if r.argument.as_ref().map_or(false, draws))),
            x => draws(x.to_expression()),
        }),
        _ => false,
    }
}

/// `list.map(item => ...)`
fn map_callback<'a, 'b>(c: &'b CallExpression<'a>) -> Option<(&'b Expression<'a>, &'b ArrowFunctionExpression<'a>)> {
    let Expression::StaticMemberExpression(m) = &c.callee else { return None };
    let [Argument::ArrowFunctionExpression(f)] = &c.arguments[..] else { return None };
    (m.property.name == "map").then_some((&m.object, &**f))
}

fn attribute<'a, 'b>(e: &'b JSXElement<'a>, name: &str) -> Option<&'b JSXAttribute<'a>> {
    e.opening_element.attributes.iter().find_map(|a| match a {
        JSXAttributeItem::Attribute(a) if matches!(&a.name, JSXAttributeName::Identifier(i) if i.name == name) => Some(&**a),
        _ => None,
    })
}

/// Code for one item of a list.
struct Row {
    start: String,
    key: String,
    body: String,
    site: String,
}

impl<'a> Compiler<'a> {
    /// Statements that draw an expression at the current place.
    pub fn child(&mut self, e: &'a Expression<'a>) -> R<String> {
        match e.without_parentheses() {
            Expression::JSXElement(x) => self.node(x, false),
            Expression::JSXFragment(f) => self.children(&f.children),
            Expression::NullLiteral(_) => Ok(String::new()),
            Expression::ConditionalExpression(c) => {
                let test = self.condition(&c.test)?;
                let (yes, no) = self.proves(&c.test);
                let a = self.with(yes, |x| x.child(&c.consequent))?;
                Ok(format!("if {test} {{\n{a}}} else {{\n{}}}\n", self.with(no, |x| x.child(&c.alternate))?))
            }
            Expression::LogicalExpression(l) if l.operator == LogicalOperator::And => {
                let test = self.shown_condition(&l.left)?;
                let yes = self.proves(&l.left).0;
                Ok(format!("if {test} {{\n{}}}\n", self.with(yes, |c| c.child(&l.right))?))
            }
            Expression::CallExpression(c) if draws(e) => {
                let (list, f) = map_callback(c).unwrap();
                self.list(list, f)
            }
            x => {
                let (c, t) = self.expr(x, None)?;
                match &t {
                    Ty::Element => Ok(format!("{{ let e = {c}; e(cx); }}\n")),
                    Ty::Opt(e, _) if **e == Ty::Element => Ok(format!("match {c} {{ Some(e) => {{ e(cx); }} None => {{}} }}\n")),
                    Ty::Opt(i, _) if matches!(**i, Ty::Str | Ty::Num) => {
                        let site = self.next();
                        let p = self.shown(c, t)?;
                        Ok(format!("cx.text({site}, {});\n", join(vec![p])))
                    }
                    Ty::Array(i) if **i == Ty::Element => {
                        let site = self.next();
                        Ok(format!("{{ let a = {c}; for (i, e) in a.iter().enumerate() {{ cx.keyed({site}, i as f64, |cx| e(cx)); }} }}\n"))
                    }
                    Ty::Bool => self.fail_hint(x.span(), "true/false ไม่แสดงอะไรบนหน้าจอ", "ใช้ {เงื่อนไข && <div>...</div>} หรือ {String(ค่า)}"),
                    Ty::Str | Ty::Num => {
                        let site = self.next();
                        let p = self.part(c, t, x.span())?;
                        Ok(format!("cx.text({site}, {});\n", join(vec![p])))
                    }
                    _ => {
                        let s = self.show(&t);
                        self.fail(x.span(), format!("แสดง {s} บนหน้าจอโดยตรงไม่ได้"))
                    }
                }
            }
        }
    }

    /// Text for the screen, where nothing shows as nothing.
    fn shown(&mut self, code: String, t: Ty) -> R<Part> {
        let Ty::Opt(i, _) = t else { return self.part(code, t, Span::new(0, 0)) };
        let p = self.part("v".into(), (*i).clone(), Span::new(0, 0))?;
        Ok(Part::Str(format!("(match {code} {{ Some(v) => {}, None => Str::EMPTY }})", join(vec![p]))))
    }

    fn list(&mut self, list: &'a Expression<'a>, f: &'a ArrowFunctionExpression<'a>) -> R<String> {
        let (l, t) = self.expr(list, None)?;
        let Ty::Array(item) = t else {
            let s = self.show(&t);
            return self.fail(list.span(), format!("{s} ไม่มี .map()"));
        };
        let row = self.scoped(|c| c.row(f, &item, false))?;
        let Row { start, key, body, site } = row;
        Ok(format!(
            "{{ let a = {l}; let mut keys = Vec::with_capacity(a.len()); for (i, x) in a.iter().enumerate() {{\n let p0 = x.clone(); let p1 = i as f64;\n{start} let k = {key}; keys.push(dom::Key::key(&k)); cx.keyed({site}, k, |cx| {{\n{body}}}); }}\n cx.check_keys(&mut keys); }}\n"
        ))
    }

    /// `<VirtualList items={...}>{(item) => <Row key={item.id} />}</VirtualList>`
    fn virtual_list(&mut self, e: &'a JSXElement<'a>, span: Span) -> R<String> {
        let like = "เช่น <VirtualList items={rows}>{(r) => <Row key={r.id} row={r} />}</VirtualList>";
        let Some(JSXAttributeValue::ExpressionContainer(items)) = attribute(e, "items").and_then(|a| a.value.as_ref()) else {
            return self.fail_hint(span, "<VirtualList> ขาด items", like);
        };
        let Some(items) = items.expression.as_expression() else { return self.fail_hint(span, "<VirtualList> ขาด items", like) };
        let (l, t) = self.expr(items, None)?;
        let Ty::Array(item) = t else {
            let s = self.show(&t);
            return self.fail(items.span(), format!("items ต้องเป็นรายการ แต่ได้ {s}"));
        };
        let mut inside = e.children.iter().filter(|c| !blank(c));
        let f = match (inside.next(), inside.next()) {
            (Some(JSXChild::ExpressionContainer(x)), None) => match x.expression.as_expression().map(|x| x.without_parentheses()) {
                Some(Expression::ArrowFunctionExpression(f)) => &**f,
                _ => return self.fail_hint(span, "ข้างใน <VirtualList> ต้องเป็นฟังก์ชันที่วาดหนึ่งแถว", like),
            },
            _ => return self.fail_hint(span, "ข้างใน <VirtualList> ต้องเป็นฟังก์ชันที่วาดหนึ่งแถว", like),
        };
        let (clones, Row { start, key, body, site }) = self.owning("cx.store", Ret::Render, true, |c| c.row(f, &item, true))?;
        // The rows are drawn later as well, so both closures keep what they use.
        let head = "let Some(x) = a.get(i) else";
        Ok(format!(
            "{{ let a = {l}; let (n, data) = (a.len(), Rc::as_ptr(&a) as *const () as usize);\n let key: rows::RowKey = {{ {clones}let a = a.clone(); Rc::new(move |st: &mut Store, i: usize| {{ {head} {{ return 0 }}; let cx = &mut dom::KeyCx {{ store: st }}; let p0 = x.clone(); let p1 = i as f64;\n{start} let k = {key}; dom::Key::key(&k) }}) }};\n let row: rows::RowFn = {{ {clones}Rc::new(move |cx: &mut Cx, i: usize| {{ {head} {{ return }}; let p0 = x.clone(); let p1 = i as f64;\n{start} let k = {key}; cx.keyed({site}, k, |cx| {{\n{body}}}); }}) }};\n cx.list_rows(n, data, key, row); }}\n"
        ))
    }

    /// What `.map()` or a long list does for one item.
    fn row(&mut self, f: &'a ArrowFunctionExpression<'a>, item: &Ty, must_have_key: bool) -> R<Row> {
        let c = self;
        let like = c.arrow_like(f)?;
        {
            let (_, _, start) = c.params(like, Some(&[item.clone(), Ty::Num]))?;
            let mut before = String::new();
            let out = match like.body {
                Body::Expr(x) => x,
                Body::Block(s) => {
                    let Some((Statement::ReturnStatement(r), rest)) = s.split_last() else { return c.fail(f.span, "ฟังก์ชันใน map ต้องจบด้วย return") };
                    for x in rest {
                        if contains_return(x) {
                            return c.fail_hint(x.span(), "ใน map ที่คืน JSX มี return ได้ที่เดียว คือบรรทัดสุดท้าย", "ถ้าซับซ้อนกว่านี้ ให้แยกเป็นคอมโพเนนต์");
                        }
                        before += &c.statement(x)?;
                    }
                    match &r.argument { Some(x) => x, None => return c.fail(r.span, "ฟังก์ชันใน map ต้องคืน JSX") }
                }
            };
            let key = match out.without_parentheses() {
                Expression::JSXElement(e) => attribute(e, "key").map(|k| c.key(k)).transpose()?,
                _ => None,
            };
            let key = match key {
                Some(k) => k,
                None if must_have_key => return c.fail_hint(Span::new(out.span().start, out.span().start + 1), "แถวใน <VirtualList> ต้องมี key", "ใส่ key ที่ไม่ซ้ำกัน เช่น key={item.id}"),
                None => {
                    c.warn(Span::new(out.span().start, out.span().start + 1), "รายการนี้ไม่มี key", Some("ใส่ key ที่ไม่ซ้ำกัน เช่น key={item.id} ไม่อย่างนั้น state ของแต่ละแถวอาจสลับกันเมื่อรายการเปลี่ยน"));
                    "p1".into()
                }
            };
            let body = match out.without_parentheses() {
                Expression::JSXElement(e) => c.node(e, true)?,
                x => c.child(x)?,
            };
            let site = c.next();
            Ok(Row { start: start + &before, key, body, site: site.to_string() })
        }
    }

    fn key(&mut self, a: &'a JSXAttribute<'a>) -> R<String> {
        let (c, t) = self.attribute_value(a, None)?;
        match t {
            Ty::Num | Ty::Str => Ok(c),
            _ => self.fail(a.span, "key ต้องเป็น string หรือ number"),
        }
    }

    fn attribute_value(&mut self, a: &'a JSXAttribute<'a>, want: Option<&Ty>) -> R<(String, Ty)> {
        match &a.value {
            None => Ok(("true".into(), Ty::Bool)),
            Some(JSXAttributeValue::StringLiteral(s)) => {
                let raw = s.value.as_str().unwrap_or("");
                let t = self.entities(raw, s.span)?;
                self.check_glyphs(&t, s.span);
                Ok((literal(&t), Ty::Str))
            }
            Some(JSXAttributeValue::ExpressionContainer(c)) => match c.expression.as_expression() {
                Some(e) => self.expr(e, want),
                None => self.fail(c.span, "ในปีกกายังไม่มีค่า"),
            },
            Some(v) => self.fail_hint(v.span(), "ครอบ JSX ด้วยปีกกา", "เช่น icon={<span>...</span>}"),
        }
    }

    fn entities(&mut self, s: &str, span: Span) -> R<String> {
        if !s.contains('&') {
            return Ok(s.to_string());
        }
        let mut out = String::new();
        let mut rest = s;
        while let Some(i) = rest.find('&') {
            out.push_str(&rest[..i]);
            rest = &rest[i..];
            let name = rest[1..].split(|c: char| !c.is_ascii_alphanumeric() && c != '#').next().unwrap_or("");
            if !rest[1 + name.len()..].starts_with(';') || name.is_empty() {
                out.push('&');
                rest = &rest[1..];
                continue;
            }
            let ch = match name {
                "amp" => Some('&'), "lt" => Some('<'), "gt" => Some('>'), "quot" => Some('"'), "apos" => Some('\''), "nbsp" => Some('\u{a0}'),
                "copy" => Some('©'), "times" => Some('×'), "middot" => Some('·'), "bull" => Some('•'), "hellip" => Some('…'), "mdash" => Some('—'), "ndash" => Some('–'),
                n => n.strip_prefix('#').and_then(|n| match n.strip_prefix(['x', 'X']) { Some(h) => u32::from_str_radix(h, 16).ok(), None => n.parse().ok() }).and_then(char::from_u32),
            };
            match ch {
                Some(c) => out.push(c),
                None => return self.fail_hint(span, format!("ยังไม่รองรับ &{name};"), "พิมพ์ตัวอักษรนั้นลงไปตรง ๆ ได้เลย"),
            }
            rest = &rest[name.len() + 2..];
        }
        out.push_str(rest);
        Ok(out)
    }

    /// JSX kept in a variable or passed to a component.
    pub fn element_value(&mut self, e: &'a Expression<'a>) -> R<(String, Ty)> {
        self.element_closure(|c| c.child(e))
    }

    fn element_closure(&mut self, f: impl FnOnce(&mut Self) -> R<String>) -> R<(String, Ty)> {
        let (clones, body) = self.owning("cx.store", Ret::Render, true, f)?;
        Ok((format!("{{ {clones}let e: Element = Rc::new(move |cx: &mut Cx| {{\n{body}}}); e }}"), Ty::Element))
    }

    fn node(&mut self, e: &'a JSXElement<'a>, key_done: bool) -> R<String> {
        if !key_done {
            if let Some(k) = attribute(e, "key") {
                let k = self.key(k)?;
                let site = self.next();
                return Ok(format!("{{ let k = {k}; cx.keyed({site}, k, |cx| {{\n{}}}); }}\n", self.node(e, true)?));
            }
        }
        for a in &e.opening_element.attributes {
            match a {
                JSXAttributeItem::SpreadAttribute(s) => return self.fail_hint(s.span, "ยังไม่รองรับ {...props}", "ส่งทีละตัว เช่น title={title}"),
                JSXAttributeItem::Attribute(a) if matches!(a.name, JSXAttributeName::NamespacedName(_)) => return self.fail(a.span, "ยังไม่รองรับชื่อที่มี :"),
                _ => {}
            }
        }
        match &e.opening_element.name {
            JSXElementName::Identifier(i) => self.host(e, i.name.as_str(), i.span),
            JSXElementName::IdentifierReference(i) if self.is_hook(&i.name, "VirtualList") => self.host(e, "VirtualList", i.span),
            JSXElementName::IdentifierReference(i) => self.use_component(e, i.name.as_str(), i.span),
            n => self.fail(n.span(), "ยังไม่รองรับชื่อแบบนี้"),
        }
    }

    /// The value of an attribute, turned into the type it must have.
    fn typed(&mut self, a: &'a JSXAttribute<'a>, want: &Ty) -> R<String> {
        let (c, t) = self.attribute_value(a, Some(want))?;
        self.coerce(c, &t, want, a.value.as_ref().map_or(a.span, |v| v.span()))
    }
    /// A number, also when it is written as `"200"`.
    fn number(&mut self, a: &'a JSXAttribute<'a>) -> R<String> {
        if let Some(JSXAttributeValue::StringLiteral(s)) = &a.value {
            if let Some(n) = s.value.as_str().and_then(|s| s.trim().parse::<f64>().ok()) {
                return Ok(number(n));
            }
        }
        self.typed(a, &Ty::Num)
    }

    fn host(&mut self, e: &'a JSXElement<'a>, tag: &'a str, span: Span) -> R<String> {
        let long = tag == "VirtualList";
        let Some((_, variant)) = [("VirtualList", "List")].iter().filter(|_| long).chain(TAGS.iter()).find(|t| t.0 == tag && tag != "body") else {
            let hint = match tag {
                "ul" | "ol" | "li" => "ใช้ div แทน".to_string(),
                "a" => "ใช้ button แทน (ยังเปิดลิงก์ไม่ได้)".to_string(),
                "u" | "s" | "mark" | "kbd" | "sub" | "sup" => "ใช้ span แล้วแต่งด้วย CSS".to_string(),
                "select" | "option" => "ใช้ปุ่มหลายปุ่มแทน".to_string(),
                t if t == "g" || crate::svg::SHAPES.contains(&t) => "ใช้ได้เฉพาะข้างใน <svg>".to_string(),
                "canvas" => "ใช้ <svg> หรือ <img> แทน".to_string(),
                "video" | "picture" => "ใช้ <img> กับไฟล์ .png, .jpg หรือ .svg".to_string(),
                _ => match closest(tag, TAGS.iter().map(|t| t.0)) {
                    Some(k) => format!("หมายถึง {k} หรือเปล่า"),
                    None => "คอมโพเนนต์ของคุณเองต้องขึ้นต้นด้วยตัวใหญ่".to_string(),
                },
            };
            return self.fail_hint(span, format!("ยังไม่รองรับ <{tag}>"), hint);
        };
        let mut variant = *variant;
        let mut rest = String::new();
        let given = |n: &str| attribute(e, n).is_some();

        // The kind of field decides what else it may have, so look at that first.
        if let (Some(a), true) = (attribute(e, "type"), matches!(tag, "input" | "button")) {
            let Some(JSXAttributeValue::StringLiteral(s)) = &a.value else { return self.fail(a.span, "type ต้องเขียนเป็นข้อความตรง ๆ เช่น type=\"text\"") };
            match (tag, s.value.as_str().unwrap_or("")) {
                ("input", "text" | "search" | "email" | "url" | "tel") | ("button", "submit") => {}
                ("input", "password") => rest += "cx.password();\n",
                ("input", "checkbox") => variant = "Checkbox",
                ("button", "button") => rest += "cx.plain_button();\n",
                ("input", t) => {
                    let hint = match t {
                        "number" => "ใช้ type=\"text\" แล้วแปลงด้วย Number(...)",
                        "submit" | "button" | "reset" => "ใช้ <button>",
                        "radio" => "ใช้ checkbox หรือปุ่มหลายปุ่ม",
                        _ => "ใช้ได้: text, search, email, url, tel, password และ checkbox",
                    };
                    return self.fail_hint(a.span, format!("ยังไม่รองรับ type=\"{t}\""), hint);
                }
                (_, t) => return self.fail_hint(a.span, format!("ยังไม่รองรับ type=\"{t}\""), "ปุ่มใช้ได้: submit และ button"),
            }
        }
        let check = variant == "Checkbox";
        let field = matches!(tag, "input" | "textarea") && !check;

        if matches!(tag, "img" | "input" | "textarea" | "br") && e.children.iter().any(|c| !blank(c)) {
            let hint = if tag == "textarea" { "ใส่ข้อความเริ่มต้นด้วย value หรือ defaultValue" } else { "เขียนแบบปิดในตัว เช่น <img ... />" };
            return self.fail_hint(span, format!("<{tag}> มีเนื้อหาข้างในไม่ได้"), hint);
        }
        for (a, b) in [("value", "defaultValue"), ("checked", "defaultChecked")] {
            if (field || check) && given(a) && given(b) {
                return self.fail_hint(span, format!("ใช้ {a} กับ {b} พร้อมกันไม่ได้"), format!("ใช้ {a} ถ้าเก็บค่าใน state หรือ {b} ถ้าให้ช่องเก็บเอง"));
            }
            if (field || check) && given(a) && !given("onChange") {
                self.warn(span, format!("มี {a} แต่ไม่มี onChange ผู้ใช้จะแก้ค่านี้ไม่ได้"), Some(if check { "เติม onChange={(e) => setOk(e.target.checked)}" } else { "เติม onChange={(e) => setText(e.target.value)}" }));
            }
        }

        let site = self.next();
        let mut open = format!("cx.open(Tag::{variant}, {site}, &[]);\n");
        let mut size: [Option<String>; 2] = [None, None];
        let mut src = None;
        for a in &e.opening_element.attributes {
            let JSXAttributeItem::Attribute(a) = a else { continue };
            let JSXAttributeName::Identifier(n) = &a.name else { continue };
            let event = |k: Ev| Ty::func(vec![Ty::Event(k)], Ty::Void);
            match n.name.as_str() {
                "key" => {}
                "items" if long => {}
                "type" if matches!(tag, "input" | "button") => {}
                "className" => {
                    let c = self.typed(a, &Ty::Str)?;
                    match &a.value {
                        Some(JSXAttributeValue::StringLiteral(s)) => {
                            let names = s.value.as_str().unwrap_or("");
                            let mut ids = Vec::new();
                            for n in names.split_ascii_whitespace() {
                                match self.class_names.binary_search_by(|x| x.as_str().cmp(n)) {
                                    Ok(i) => ids.push(i.to_string()),
                                    Err(_) => {
                                        let near = closest(n, self.class_names.iter().map(|s| s.as_str())).map(|k| format!("หมายถึง {k} หรือเปล่า"));
                                        self.warn(s.span, format!("ไม่มี .{n} ใน CSS"), near.as_deref());
                                    }
                                }
                            }
                            ids.dedup();
                            open = format!("cx.open(Tag::{variant}, {site}, &[{}]);\n", ids.join(", "));
                        }
                        _ => open = format!("{{ let c = {c}; cx.open_dynamic(Tag::{variant}, {site}, &c); }}\n"),
                    }
                }
                "onClick" => {
                    let c = self.typed(a, &event(Ev::Mouse))?;
                    let _ = write!(rest, "{{ let h = {c}; cx.on_click(h); }}\n");
                }
                "onChange" if field || check => {
                    let c = self.typed(a, &event(Ev::Change))?;
                    let _ = write!(rest, "{{ let h = {c}; cx.on(On::Change, h); }}\n");
                }
                "onInput" if field => return self.fail(n.span, "ใช้ onChange แทน onInput"),
                "onSubmit" if tag == "form" => {
                    let c = self.typed(a, &event(Ev::Form))?;
                    let _ = write!(rest, "{{ let h = {c}; cx.on(On::Submit, h); }}\n");
                }
"onContextMenu" => {
                    let c = self.typed(a, &event(Ev::Mouse))?;
                    let _ = write!(rest, "{{ let h = {c}; cx.on(On::ContextMenu, h); }}\n");
                }
                x @ ("onKeyDown" | "onFocus" | "onBlur") => {
                    let c = self.typed(a, &event(if x == "onKeyDown" { Ev::Key } else { Ev::Focus }))?;
                    let _ = write!(rest, "{{ let h = {c}; cx.on(On::{}, h); }}\n", &x[2..]);
                }
                "disabled" if field || check || tag == "button" => {
                    let c = self.typed(a, &Ty::Bool)?;
                    let _ = write!(rest, "{{ let d = {c}; cx.disabled(d); }}\n");
                }
                x @ ("value" | "defaultValue" | "placeholder") if field => {
                    let c = self.typed(a, &Ty::Str)?;
                    let f = match x { "value" => "value", "defaultValue" => "default_value", _ => "placeholder" };
                    let _ = write!(rest, "{{ let v = {c}; cx.{f}(v); }}\n");
                }
                x @ ("checked" | "defaultChecked") if check => {
                    let c = self.typed(a, &Ty::Bool)?;
                    let _ = write!(rest, "{{ let v = {c}; cx.{}(v); }}\n", if x == "checked" { "checked" } else { "default_checked" });
                }
                "checked" | "defaultChecked" if field => return self.fail_hint(n.span, format!("ช่องข้อความไม่มี {}", n.name), "เติม type=\"checkbox\" ถ้าต้องการกล่องติ๊ก"),
                "value" | "defaultValue" if check => return self.fail_hint(n.span, format!("กล่องติ๊กไม่มี {}", n.name), "ใช้ checked หรือ defaultChecked"),
                "maxLength" if field => {
                    let c = self.number(a)?;
                    let _ = write!(rest, "{{ let v = {c}; cx.max_length(v); }}\n");
                }
                "rows" if tag == "textarea" => {
                    let c = self.number(a)?;
                    let _ = write!(rest, "{{ let v = {c}; cx.rows(v); }}\n");
                }
                "autoFocus" if field || check || tag == "button" => {
                    let c = self.typed(a, &Ty::Bool)?;
                    let _ = write!(rest, "if {c} {{ cx.auto_focus(); }}\n");
                }
                "windowButton" if tag == "button" => {
                    let like = "ใช้ได้: \"minimize\", \"maximize\" และ \"close\" เช่น <button windowButton=\"close\">";
                    let Some(which) = self.fixed(a).and_then(|v| ["minimize", "maximize", "close"].iter().position(|n| *n == v)) else { return self.fail_hint(a.span, "windowButton ต้องเขียนเป็นข้อความตรง ๆ", like) };
                    self.closes |= which == 2;
                    let _ = write!(rest, "cx.window_button({}f64);\n", which + 1);
                }
                "windowButton" => return self.fail_hint(a.span, format!("ใช้ windowButton กับ <{tag}> ไม่ได้"), "ใช้กับ <button> เท่านั้น"),
                "ref" => {
                    let (c, t) = self.attribute_value(a, None)?;
                    if t != Ty::NodeRef {
                        let s = self.show(&t);
                        return self.fail_hint(a.span, format!("ref ต้องเป็นของที่ได้จาก useRef<HTMLElement>(null) แต่ตรงนี้เป็น {s}"), "เช่น const box = useRef<HTMLInputElement>(null) แล้วเขียน ref={box}");
                    }
                    let _ = write!(rest, "{{ let r = {c}; cx.mark(r); }}\n");
                }
                "tabIndex" => {
                    let c = self.number(a)?;
                    let _ = write!(rest, "{{ let v = {c}; cx.tab_index(v); }}\n");
                }
                "aria-label" => {
                    let c = self.typed(a, &Ty::Str)?;
                    let _ = write!(rest, "{{ let v = {c}; cx.label(v); }}\n");
                }
                "aria-live" => match &a.value {
                    Some(JSXAttributeValue::StringLiteral(s)) if matches!(s.value.as_str(), Some("polite" | "assertive" | "off")) => {
                        let level = match s.value.as_str() { Some("polite") => 1, Some("assertive") => 2, _ => 0 };
                        let _ = write!(rest, "cx.live({level});\n");
                    }
                    _ => return self.fail(a.span, "aria-live ใช้ได้: \"polite\", \"assertive\" และ \"off\""),
                },
                "alt" if tag == "img" => {
                    let c = self.typed(a, &Ty::Str)?;
                    let _ = write!(rest, "{{ let v = {c}; cx.label(v); }}\n");
                }
                "onLoad" if tag == "img" => {
                    self.native.pictures = true;
                    let c = self.typed(a, &Ty::func(Vec::new(), Ty::Void))?;
                    let _ = write!(rest, "{{ let h = {c}; cx.on_load(h); }}\n");
                }
                "onError" if tag == "img" => {
                    self.native.pictures = true;
                    let error = self.error_type();
                    let c = self.typed(a, &Ty::func(vec![error.clone()], Ty::Void))?;
                    let t = self.rust(&error);
                    let _ = write!(rest, "{{ let f = {c}; cx.on_fail(Rc::new(move |st: &mut Store, e: native::Failure| f(st, {t} {{ f_code: Str::Static(e.code), f_message: e.message.into(), f_status: e.status as f64 }}))); }}\n");
                }
                "src" if tag == "img" => {
                    let head = Span::new(e.span.start, a.span.end);
                    match &a.value {
                        Some(JSXAttributeValue::StringLiteral(s)) => self.picture_text(s.value.as_str().unwrap_or(""), a.span)?,
                        Some(JSXAttributeValue::ExpressionContainer(c)) => {
                            if let Some(x) = c.expression.as_expression() {
                                self.picture_source("<img>", x, Span::new(head.start, head.start + 4))?;
                            }
                        }
                        _ => {}
                    }
                    src = Some(self.typed(a, &Ty::Str)?);
                }
                x if tag == "svg" && !matches!(x, "width" | "height") && (matches!(x, "viewBox" | "preserveAspectRatio" | "xmlns" | "version" | "focusable") || svg_paint(x).is_some()) => {}
                "aria-hidden" if tag == "svg" => {
                    if !matches!(self.fixed(a), Some(v) if v == "true") {
                        return self.fail_hint(a.span, "aria-hidden บน <svg> ใช้ได้แค่ true", "ลบออก รูปที่ไม่มี aria-label ถูกข้ามอยู่แล้ว");
                    }
                    if given("aria-label") {
                        self.warn(a.span, "มีทั้ง aria-hidden และ aria-label โปรแกรมอ่านหน้าจอจะอ่าน aria-label", None);
                    }
                }
                "role" if tag == "svg" => {
                    if !matches!(self.fixed(a), Some(v) if v == "img") {
                        return self.fail(a.span, "role บน <svg> ใช้ได้แค่ \"img\"");
                    }
                }
                "width" if matches!(tag, "img" | "svg") => size[0] = Some(self.number(a)?),
                "height" if matches!(tag, "img" | "svg") => size[1] = Some(self.number(a)?),
                "class" => return self.fail(n.span, "ใช้ className แทน class"),
                "style" => return self.fail_hint(n.span, "ยังไม่รองรับ style={{...}}", "เขียนเป็น class ในไฟล์ .css แล้วเลือกด้วย className"),
                "htmlFor" => return self.fail_hint(n.span, "ยังไม่รองรับ htmlFor", "ครอบช่องไว้ใน <label> แทน เช่น <label>ชื่อ <input /></label>"),
                "autoComplete" | "spellCheck" | "name" => return self.fail_hint(n.span, format!("{} ไม่มีผลใน Recur", n.name), "ลบออกได้เลย"),
                x if x.starts_with("on") => return self.fail_hint(n.span, format!("ยังไม่รองรับ {x} บน <{tag}>"), "ใช้ได้ทุกแท็ก: onClick, onContextMenu, onKeyDown, onFocus, onBlur ส่วน onChange ใช้กับช่องกรอก และ onSubmit ใช้กับ form"),
                x => {
                    let has = match tag {
                        "img" => "<img> มี src, alt, width, height, onLoad และ onError",
                        "svg" => "<svg> มี viewBox, width, height, fill, stroke, strokeWidth, className และ aria-label",
                        "input" if check => "กล่องติ๊กมี checked, defaultChecked, onChange, disabled และ autoFocus",
                        "input" => "<input> มี type, value, defaultValue, onChange, placeholder, maxLength, disabled และ autoFocus",
                        "textarea" => "<textarea> มี value, defaultValue, onChange, placeholder, rows, maxLength, disabled และ autoFocus",
                        "VirtualList" => "<VirtualList> มี items, className, tabIndex, aria-label และเหตุการณ์แบบเดียวกับ div",
                        "button" => "<button> มี type, disabled และ autoFocus",
                        _ => "ใช้ได้ทุกแท็ก: className, key, tabIndex, aria-label และ aria-live",
                    };
                    return self.fail_hint(n.span, format!("ยังไม่รองรับ {x} บน <{tag}>"), has);
                }
            }
        }
        let [w, h] = size.map(|v| v.map_or("None".to_string(), |v| format!("Some({v})")));
        if tag == "img" {
            let Some(src) = src else { return self.fail_hint(span, "<img> ต้องมี src", "เช่น <img src={photo} alt=\"...\" />") };
            if !given("alt") {
                self.warn(span, "<img> นี้ไม่มี alt", Some("บอกว่าในรูปมีอะไร เพื่อให้โปรแกรมอ่านหน้าจออ่านได้ ถ้าเป็นรูปตกแต่งใช้ alt=\"\""));
            }
            let _ = write!(rest, "{{ let s = {src}; let (w, h) = ({w}, {h}); cx.image(s, w, h); }}\n");
        }
        if tag == "svg" {
            if let Some(label) = self.drawn_title(e).filter(|_| !given("aria-label")) {
                let _ = write!(rest, "cx.label({});\n", literal(&label));
            }
            let n = self.shapes(e)?;
            return Ok(format!("{open}{rest}{{ let (w, h) = ({w}, {h}); cx.svg(&D{n}, w, h); }}\ncx.close();\n"));
        }
        let children = if long { self.virtual_list(e, span)? } else { self.children(&e.children)? };
        Ok(format!("{open}{rest}{children}cx.close();\n"))
    }

    /// What an attribute says, if that is known now.
    fn fixed(&self, a: &JSXAttribute) -> Option<String> {
        fn of(e: &Expression) -> Option<String> {
            match e.without_parentheses() {
                Expression::StringLiteral(s) => s.value.as_str().map(String::from),
                Expression::NumericLiteral(n) => Some(n.value.to_string()),
                Expression::BooleanLiteral(b) => Some(b.value.to_string()),
                Expression::UnaryExpression(u) if u.operator == UnaryOperator::UnaryNegation => of(&u.argument).map(|v| format!("-{v}")),
                Expression::TemplateLiteral(t) if t.expressions.is_empty() => t.quasis.first()?.value.cooked.as_ref()?.as_str().map(String::from),
                _ => None,
            }
        }
        match a.value.as_ref()? {
            JSXAttributeValue::StringLiteral(s) => s.value.as_str().map(String::from),
            JSXAttributeValue::ExpressionContainer(x) => of(x.expression.as_expression()?),
            _ => None,
        }
    }

    /// `<title>` right inside `<svg>` names the picture.
    fn drawn_title(&self, e: &JSXElement) -> Option<String> {
        let t = e.children.iter().find_map(|c| match c { JSXChild::Element(k) if tag_of(k) == Some("title") => Some(k), _ => None })?;
        let text = t.children.iter().filter_map(|c| match c { JSXChild::Text(t) => Some(tidy(&t.value)), _ => None }).collect::<String>();
        (!text.is_empty()).then_some(text)
    }

    /// Turns the tags inside `<svg>` into shapes. Returns the number of the drawing.
    fn shapes(&mut self, e: &'a JSXElement<'a>) -> R<usize> {
        let mut ok = true;
        let root = self.shape(e, "svg", &mut ok);
        if !ok {
            return Err(());
        }
        match crate::svg::draw(&root) {
            Ok(d) => Ok(self.drawing(d.code)),
            Err(problems) => {
                for (p, message, hint) in problems {
                    self.report(Span::new(p.0 as u32, p.1 as u32), message, hint);
                }
                Err(())
            }
        }
    }

    fn shape(&mut self, e: &'a JSXElement<'a>, tag: &str, ok: &mut bool) -> crate::svg::El {
        let place = |s: Span| (s.start as usize, s.end as usize);
        let mut attrs = Vec::new();
        for a in &e.opening_element.attributes {
            let a = match a {
                JSXAttributeItem::Attribute(a) => a,
                JSXAttributeItem::SpreadAttribute(s) => {
                    self.report(s.span, "ยังไม่รองรับ {...} ใน <svg>", None);
                    *ok = false;
                    continue;
                }
            };
            let name = match &a.name { JSXAttributeName::Identifier(n) => n.name.as_str(), JSXAttributeName::NamespacedName(_) => continue };
            let svg = svg_paint(name);
            // What belongs to the whole picture was looked at with the other tags.
            if tag == "svg" && svg.is_none() && !matches!(name, "viewBox" | "preserveAspectRatio" | "width" | "height") {
                continue;
            }
            if tag != "svg" && (matches!(name, "className" | "class" | "style" | "key" | "ref") || name.starts_with("on")) {
                self.report(a.span, format!("ใช้ {name} กับแท็กข้างใน <svg> ไม่ได้"), Some("ใส่ที่ <svg> ทั้งรูปแทน ส่วนสีใช้ fill หรือ stroke เป็น currentColor แล้วตั้ง color ใน CSS".into()));
                *ok = false;
                continue;
            }
            match self.fixed(a) {
                Some(v) => attrs.push((svg.unwrap_or(name).to_string(), v, place(a.span))),
                // The size of the whole picture may change while the app runs.
                None if tag == "svg" && matches!(name, "width" | "height") => {}
                None => {
                    self.report(a.span, format!("{name} ใน <svg> ต้องเป็นค่าที่เขียนไว้ตรง ๆ"), Some("ถ้าสีต้องเปลี่ยนได้ ใช้ currentColor แล้วเปลี่ยน className ของ <svg> ถ้ารูปทรงต้องเปลี่ยน ใช้ <svg> คนละรูปแล้วเลือกด้วยเงื่อนไข".into()));
                    *ok = false;
                }
            }
        }
        let mut kids = Vec::new();
        // Words in `<title>` are not drawn.
        for c in e.children.iter().filter(|c| !matches!(tag, "title" | "desc") && !blank(c)) {
            match c {
                JSXChild::Element(k) => {
                    let Some(t) = tag_of(k).filter(|t| t.starts_with(|c: char| c.is_lowercase())) else {
                        self.report(k.opening_element.span, "ใน <svg> ใช้คอมโพเนนต์ไม่ได้", Some("เขียนรูปทรงไว้ใน <svg> ตรง ๆ".into()));
                        *ok = false;
                        continue;
                    };
                    let el = self.shape(k, t, ok);
                    kids.push(el);
                }
                JSXChild::Text(t) => {
                    self.report(t.span, "ยังไม่รองรับข้อความใน <svg>", Some("วางข้อความนอก <svg>".into()));
                    *ok = false;
                }
                c => {
                    self.report(c.span(), "ข้างใน <svg> เปลี่ยนไปตามค่าตอนแอปทำงานไม่ได้", Some("ใช้ <svg> คนละรูปแล้วเลือกด้วยเงื่อนไข เช่น {open ? <Up /> : <Down />}".into()));
                    *ok = false;
                }
            }
        }
        crate::svg::El { tag: tag.to_string(), pos: place(e.opening_element.name.span()), attrs, kids }
    }

    fn use_component(&mut self, e: &'a JSXElement<'a>, name: &'a str, span: Span) -> R<String> {
        let Some(g) = self.global(name) else {
            let names = self.value_names();
            let near = closest(name, names.iter().map(|s| s.as_str()).filter(|n| n.starts_with(|c: char| c.is_uppercase()))).map(|k| format!("หมายถึง {k} หรือเปล่า"));
            self.report(span, format!("ไม่พบคอมโพเนนต์ {name}"), near.or(Some("import เข้ามาก่อน หรือประกาศไว้นอกคอมโพเนนต์อื่น".into())));
            return Err(());
        };
        let Sig::Component { rust, props } = self.signature(g)? else { return self.fail(span, format!("{name} ไม่ใช่คอมโพเนนต์")) };
        let mut values: Vec<Option<String>> = vec![None; props.len()];
        for a in &e.opening_element.attributes {
            let JSXAttributeItem::Attribute(a) = a else { continue };
            let JSXAttributeName::Identifier(n) = &a.name else { continue };
            if n.name == "key" {
                continue;
            }
            let Some(i) = props.iter().position(|p| p.name == n.name.as_str()) else {
                let near = closest(&n.name, props.iter().map(|p| p.name.as_str())).map(|k| format!("หมายถึง {k} หรือเปล่า"));
                self.report(n.span, format!("{name} ไม่มี prop ชื่อ {}", n.name), near);
                return Err(());
            };
            let ty = props[i].ty.clone();
            let (c, t) = self.attribute_value(a, Some(&ty))?;
            values[i] = Some(self.coerce(c, &t, &ty, a.value.as_ref().map_or(a.span, |v| v.span()))?);
        }
        if e.children.iter().any(|c| !blank(c)) {
            match props.iter().position(|p| p.name == "children") {
                Some(i) if matches!(&props[i].ty, Ty::Opt(t, _) if **t == Ty::Element) => values[i] = Some(format!("Some({})", self.element_closure(|c| c.children(&e.children))?.0)),
                Some(i) if props[i].ty == Ty::Element => values[i] = Some(self.element_closure(|c| c.children(&e.children))?.0),
                Some(_) => return self.fail(span, format!("children ของ {name} ต้องมีชนิด ReactNode")),
                None => return self.fail_hint(span, format!("{name} ไม่รับเนื้อหาข้างใน"), "เพิ่ม children: ReactNode ใน props"),
            }
        }
        let missing: Vec<&str> = props.iter().zip(&values).filter(|(p, v)| v.is_none() && !p.optional).map(|(p, _)| p.name.as_str()).collect();
        if !missing.is_empty() {
            return self.fail(span, format!("<{name}> ขาด {}", missing.join(", ")));
        }
        let (mut lets, mut args) = (String::new(), String::new());
        for (i, (p, v)) in props.iter().zip(values).enumerate() {
            let v = match (v, &p.ty) { (Some(v), _) => v, (None, Ty::Opt(t, _)) => self.nothing(t), _ => unreachable!() };
            let _ = write!(lets, "let a{i} = {v}; ");
            let _ = write!(args, ", a{i}");
        }
        let site = self.next();
        Ok(format!("{{ {lets}cx.component({site}, move |cx| {rust}(cx{args})); }}\n"))
    }

    fn children(&mut self, list: &'a [JSXChild<'a>]) -> R<String> {
        let mut out = String::new();
        let mut ok = true;
        // Text and values next to each other become one run, so they wrap together.
        let mut run: Vec<Part> = Vec::new();
        for c in list {
            let code = match c {
                JSXChild::Text(t) => {
                    let s = tidy(&t.value);
                    if !s.is_empty() {
                        let s = self.entities(&s, t.span)?;
                        self.check_glyphs(&s, t.span);
                        run.push(Part::Text(s));
                    }
                    continue;
                }
                JSXChild::ExpressionContainer(x) => {
                    let Some(e) = x.expression.as_expression() else { continue };
                    if draws(e) {
                        self.child(e)
                    } else if let Some(l) = match e.without_parentheses() { Expression::LogicalExpression(l) if l.operator == LogicalOperator::And => Some(l), _ => None } {
                        // {ok && "text"}: empty when false.
                        let yes = self.proves(&l.left).0;
                        let r = self.shown_condition(&l.left).and_then(|t| Ok((t, self.with(yes, |c| c.text_part(&l.right))?)));
                        match r {
                            Ok((_, Part::Bool(_))) => self.fail_hint(e.span(), "true/false ไม่แสดงอะไรบนหน้าจอ", "ใช้ {เงื่อนไข && <div>...</div>} หรือ {String(ค่า)}"),
                            Ok((t, p)) => {
                                run.push(Part::Str(format!("(if {t} {{ {} }} else {{ Str::EMPTY }})", join(vec![p]))));
                                continue;
                            }
                            Err(()) => Err(()),
                        }
                    } else if has_text_instead(e).is_some() {
                        run.push(self.text_part(e)?);
                        continue;
                    } else {
                        match self.expr(e, None) {
                            Ok((c, t @ (Ty::Str | Ty::Num))) => {
                                run.push(self.part(c, t, e.span())?);
                                continue;
                            }
                            Ok((c, t @ Ty::Opt(..))) if matches!(&t, Ty::Opt(i, _) if matches!(**i, Ty::Str | Ty::Num)) => {
                                run.push(self.shown(c, t)?);
                                continue;
                            }
                            // Not text: let `child` handle or explain it.
                            Ok(_) => self.child(e),
                            Err(()) => Err(()),
                        }
                    }
                }
                JSXChild::Element(e) => self.node(e, false),
                JSXChild::Fragment(f) => self.children(&f.children),
                JSXChild::Spread(s) => self.fail(s.span, "ยังไม่รองรับ {...}"),
            };
            self.flush(&mut run, &mut out);
            match code {
                Ok(c) => out += &c,
                Err(()) => ok = false,
            }
        }
        self.flush(&mut run, &mut out);
        if ok { Ok(out) } else { Err(()) }
    }

    fn flush(&mut self, run: &mut Vec<Part>, out: &mut String) {
        if !run.is_empty() {
            let site = self.next();
            let _ = write!(out, "{{ let t = {}; cx.text({site}, t); }}\n", join(std::mem::take(run)));
        }
    }
}

/// React's rule for text spread over lines: line breaks and the indentation around them vanish.
fn tidy(s: &str) -> String {
    let lines: Vec<&str> = s.split('\n').map(|l| l.trim_end_matches('\r')).collect();
    let last = lines.len() - 1;
    let ws = |c: char| c == ' ' || c == '\t';
    let mut out: Vec<&str> = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        let mut l = *l;
        if i > 0 {
            l = l.trim_start_matches(ws);
        }
        if i < last {
            l = l.trim_end_matches(ws);
        }
        if !l.is_empty() {
            out.push(l);
        }
    }
    out.join(" ")
}

fn tag_of<'b>(e: &'b JSXElement) -> Option<&'b str> {
    match &e.opening_element.name {
        JSXElementName::Identifier(n) => Some(n.name.as_str()),
        JSXElementName::IdentifierReference(n) => Some(n.name.as_str()),
        _ => None,
    }
}

/// `strokeWidth` as SVG calls it, if it is an attribute that shapes take over.
fn svg_paint(name: &str) -> Option<&'static str> {
    crate::svg::PAINT.iter().find(|p| **p == name || crate::svg::jsx_name(p) == name).copied()
}

fn blank(c: &JSXChild) -> bool {
    match c {
        JSXChild::Text(t) => tidy(&t.value).is_empty(),
        JSXChild::ExpressionContainer(x) => x.expression.as_expression().is_none(),
        _ => false,
    }
}
