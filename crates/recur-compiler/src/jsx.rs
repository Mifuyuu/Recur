//! JSX to calls that update the node tree.
use crate::css::TAGS;
use crate::diag::closest;
use crate::expr::{has_text_instead, join, literal, number, Part};
use recur_runtime::dom::ROLES;
use crate::types::{Ev, TagLit, Ty};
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

fn role_number(name: &str) -> Option<String> {
    ROLES.iter().position(|r| *r == name).map(|i| format!("{}f64", i + 1))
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
                let a = self.branched(|x| x.with(yes, |x| x.child(&c.consequent)))?;
                Ok(format!("if {test} {{\n{a}}} else {{\n{}}}\n", self.branched(|x| x.with(no, |x| x.child(&c.alternate)))?))
            }
            Expression::LogicalExpression(l) if l.operator == LogicalOperator::And => {
                let test = self.shown_condition(&l.left)?;
                let yes = self.proves(&l.left).0;
                Ok(format!("if {test} {{\n{}}}\n", self.branched(|c| c.with(yes, |c| c.child(&l.right)))?))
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
                    Ty::Bool => self.fail_hint(x.span(), "true/false shows nothing on the screen", "Use {condition && <div>...</div>} or {String(value)}"),
                    Ty::Str | Ty::Num => {
                        let site = self.next();
                        let p = self.part(c, t, x.span())?;
                        Ok(format!("cx.text({site}, {});\n", join(vec![p])))
                    }
                    _ => {
                        let s = self.show(&t);
                        self.fail(x.span(), format!("{s} cannot be shown on the screen directly"))
                    }
                }
            }
        }
    }

    /// `{open && children}`: an element from elsewhere, and not a text.
    fn is_node_if(&mut self, e: &'a Expression<'a>) -> bool {
        let Expression::LogicalExpression(l) = e.without_parentheses() else { return false };
        if l.operator != LogicalOperator::And || !matches!(l.right.without_parentheses(), Expression::Identifier(_) | Expression::StaticMemberExpression(_)) {
            return false;
        }
        let (yes, said) = (self.proves(&l.left).0, self.diags.len());
        let found = self.with(yes, |c| c.expr(&l.right, None));
        self.diags.truncate(said);
        match found {
            Ok((_, Ty::Opt(t, _))) => t.is_drawn(),
            Ok((_, t)) => t.is_drawn(),
            Err(()) => false,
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
            return self.fail(list.span(), format!("{s} has no .map()"));
        };
        let row = self.scoped(|c| c.row(f, &item, false))?;
        let Row { start, key, body, site } = row;
        Ok(format!(
            "{{ let a = {l}; let mut keys = Vec::with_capacity(a.len()); for (i, x) in a.iter().enumerate() {{\n let p0 = x.clone(); let p1 = i as f64;\n{start} let k = {key}; keys.push(dom::Key::key(&k)); cx.keyed({site}, k, |cx| {{\n{body}}}); }}\n cx.check_keys(&mut keys); }}\n"
        ))
    }

    /// `<VirtualList items={...}>{(item) => <Row key={item.id} />}</VirtualList>`
    fn virtual_list(&mut self, e: &'a JSXElement<'a>, span: Span) -> R<String> {
        let like = "Such as <VirtualList items={rows}>{(r) => <Row key={r.id} row={r} />}</VirtualList>";
        let Some(JSXAttributeValue::ExpressionContainer(items)) = attribute(e, "items").and_then(|a| a.value.as_ref()) else {
            return self.fail_hint(span, "<VirtualList> is missing items", like);
        };
        let Some(items) = items.expression.as_expression() else { return self.fail_hint(span, "<VirtualList> is missing items", like) };
        let (l, t) = self.expr(items, None)?;
        let Ty::Array(item) = t else {
            let s = self.show(&t);
            return self.fail(items.span(), format!("items must be a list, but it is {s}"));
        };
        let mut inside = e.children.iter().filter(|c| !blank(c));
        let f = match (inside.next(), inside.next()) {
            (Some(JSXChild::ExpressionContainer(x)), None) => match x.expression.as_expression().map(|x| x.without_parentheses()) {
                Some(Expression::ArrowFunctionExpression(f)) => &**f,
                _ => return self.fail_hint(span, "What is inside <VirtualList> must be a function that draws one row", like),
            },
            _ => return self.fail_hint(span, "What is inside <VirtualList> must be a function that draws one row", like),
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
                    let Some((Statement::ReturnStatement(r), rest)) = s.split_last() else { return c.fail(f.span, "The function in map must end with return") };
                    for x in rest {
                        if contains_return(x) {
                            return c.fail_hint(x.span(), "A map that returns JSX can only have one return, on its last line", "If it needs more than this, move it into a component");
                        }
                        before += &c.statement(x)?;
                    }
                    match &r.argument { Some(x) => x, None => return c.fail(r.span, "The function in map must return JSX") }
                }
            };
            let key = match out.without_parentheses() {
                Expression::JSXElement(e) => attribute(e, "key").map(|k| c.key(k)).transpose()?,
                _ => None,
            };
            let key = match key {
                Some(k) => k,
                None if must_have_key => return c.fail_hint(Span::new(out.span().start, out.span().start + 1), "Rows in <VirtualList> need a key", "Add a key that is different for each one, such as key={item.id}"),
                None => {
                    c.warn(Span::new(out.span().start, out.span().start + 1), "This list has no key", Some("Add a key that is different for each one, such as key={item.id}. Without it, rows may swap their state when the list changes"));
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
            _ => self.fail(a.span, "key must be a string or a number"),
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
                None => self.fail(c.span, "There is no value in the braces"),
            },
            Some(v) => self.fail_hint(v.span(), "Wrap JSX in braces", "Such as icon={<span>...</span>}"),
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
                None => return self.fail_hint(span, format!("&{name}; is not supported yet"), "Just type the character itself"),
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
                JSXAttributeItem::SpreadAttribute(s) => return self.fail_hint(s.span, "{...props} is not supported yet", "Pass them one by one, such as title={title}"),
                JSXAttributeItem::Attribute(a) if matches!(a.name, JSXAttributeName::NamespacedName(_)) => return self.fail(a.span, "Names with a : are not supported yet"),
                _ => {}
            }
        }
        match &e.opening_element.name {
            JSXElementName::Identifier(i) => self.host(e, i.name.as_str(), i.span),
            JSXElementName::IdentifierReference(i) if self.is_hook(&i.name, "VirtualList") => self.host(e, "VirtualList", i.span),
            JSXElementName::IdentifierReference(i) => self.use_component(e, i.name.as_str(), i.span),
            JSXElementName::MemberExpression(m) => self.use_provider(e, m),
            n => self.fail(n.span(), "This kind of name is not supported yet"),
        }
    }

    /// The value of an attribute, turned into the type it must have.
    fn typed(&mut self, a: &'a JSXAttribute<'a>, want: &Ty) -> R<String> {
        let (c, t) = self.attribute_value(a, Some(want))?;
        self.coerce(c, &t, want, value_span(a))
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
                "a" => "Use button instead (links cannot be opened yet)".to_string(),
                "u" | "s" | "mark" | "kbd" | "sub" | "sup" => "Use span and style it with CSS".to_string(),
                "select" | "option" => "Use Select from recur/ui".to_string(),
                t if t == "g" || crate::svg::SHAPES.contains(&t) => "It only works inside an <svg>".to_string(),
                "canvas" => "Use <svg> or <img> instead".to_string(),
                "video" | "picture" => "Use <img> with a .png, .jpg or .svg file".to_string(),
                _ => match closest(tag, TAGS.iter().map(|t| t.0)) {
                    Some(k) => format!("Did you mean {k}?"),
                    None => "The name of your own component must start with a capital letter".to_string(),
                },
            };
            return self.fail_hint(span, format!("<{tag}> is not supported yet"), hint);
        };
        let mut variant = *variant;
        let mut rest = String::new();
        let given = |n: &str| attribute(e, n).is_some();

        // The kind of field decides what else it may have, so look at that first.
        if let (Some(a), true) = (attribute(e, "type"), matches!(tag, "input" | "button")) {
            let Some(JSXAttributeValue::StringLiteral(s)) = &a.value else { return self.fail(a.span, "type must be written as plain text, such as type=\"text\"") };
            match (tag, s.value.as_str().unwrap_or("")) {
                ("input", "text" | "search" | "email" | "url" | "tel") | ("button", "submit") => {}
                ("input", "password") => rest += "cx.password();\n",
                ("input", "checkbox") => variant = "Checkbox",
                ("input", "radio") => variant = "Radio",
                ("input", "range") => variant = "Range",
                ("button", "button") => rest += "cx.plain_button();\n",
                ("input", t) => {
                    let hint = match t {
                        "number" => "Use type=\"text\" and convert it with Number(...)",
                        "submit" | "button" | "reset" => "Use <button>",
                        _ => "Available: text, search, email, url, tel, password, checkbox, radio and range",
                    };
                    return self.fail_hint(a.span, format!("type=\"{t}\" is not supported yet"), hint);
                }
                (_, t) => return self.fail_hint(a.span, format!("type=\"{t}\" is not supported yet"), "A button can be submit or button"),
            }
        }
        let check = variant == "Checkbox";
        let radio = variant == "Radio";
        let range = variant == "Range";
        let toggle = check || radio;
        let field = matches!(tag, "input" | "textarea") && !toggle && !range;

        if matches!(tag, "img" | "input" | "textarea" | "br" | "hr") && e.children.iter().any(|c| !blank(c)) {
            let hint = if tag == "textarea" { "Set the first text with value or defaultValue" } else { "Write it closed, such as <img ... />" };
            return self.fail_hint(span, format!("<{tag}> cannot have anything in it"), hint);
        }
        if (field || range) && given("value") && given("defaultValue") {
            return self.fail_hint(span, "value and defaultValue cannot be used together", "Use value if the value is kept in state, or defaultValue if the field keeps it");
        }
        if (field || range) && given("value") && !given("onChange") && !given("readOnly") {
            self.warn(span, "There is value but no onChange, so people cannot change this value", Some("Add onChange={(e) => setText(e.target.value)}"));
        }
        if toggle && given("checked") && given("defaultChecked") {
            return self.fail_hint(span, "checked and defaultChecked cannot be used together", "Use checked if the value is kept in state, or defaultChecked if the field keeps it");
        }
        if toggle && given("checked") && !given("onChange") {
            self.warn(span, "There is checked but no onChange, so people cannot change this value", Some("Add onChange={(e) => setOk(e.target.checked)}"));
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
                "id" => {
                    let c = self.typed(a, &Ty::Str)?;
                    let _ = write!(rest, "{{ let v = {c}; cx.id(v); }}\n");
                }
                "htmlFor" if tag == "label" => {
                    let c = self.typed(a, &Ty::Str)?;
                    let _ = write!(rest, "{{ let v = {c}; cx.html_for(v); }}\n");
                }
                "htmlFor" => return self.fail_hint(n.span, format!("htmlFor cannot be used on <{tag}>"), "It only works on <label>"),
                "className" => {
                    let c = self.typed(a, &Ty::Str)?;
                    match &a.value {
                        Some(JSXAttributeValue::StringLiteral(s)) => {
                            let names = s.value.as_str().unwrap_or("");
                            self.worn.iter_mut().for_each(|w| w.extend(names.split_ascii_whitespace().map(String::from)));
                            let mut ids = Vec::new();
                            for n in names.split_ascii_whitespace() {
                                match self.class_names.binary_search_by(|x| x.as_str().cmp(n)) {
                                    Ok(i) => ids.push(i.to_string()),
                                    Err(_) => {
                                        let near = closest(n, self.class_names.iter().map(|s| s.as_str())).map(|k| format!("Did you mean {k}?"));
                                        self.warn(s.span, format!("There is no .{n} in the CSS"), near.as_deref());
                                    }
                                }
                            }
                            ids.dedup();
                            open = format!("cx.open(Tag::{variant}, {site}, &[{}]);\n", ids.join(", "));
                        }
                        v => {
                            let texts = match v {
                                Some(JSXAttributeValue::ExpressionContainer(x)) => x.expression.as_expression().and_then(|x| self.texts(x, self.module, 0)),
                                _ => None,
                            };
                            self.worn = self.worn.take().zip(texts).map(|(mut w, t)| { w.extend(t.iter().flat_map(|t| t.split_ascii_whitespace()).map(String::from)); w });
                            open = format!("{{ let c = {c}; cx.open_dynamic(Tag::{variant}, {site}, &c); }}\n");
                        }
                    }
                }
                "onClick" => {
                    let c = self.typed(a, &event(Ev::Mouse))?;
                    let _ = write!(rest, "{{ let h = {c}; cx.on_click(h); }}\n");
                }
                "onChange" if field || toggle || range => {
                    let c = self.typed(a, &event(Ev::Change))?;
                    let _ = write!(rest, "{{ let h = {c}; cx.on(On::Change, h); }}\n");
                }
                "onInput" if field => return self.fail(n.span, "Use onChange instead of onInput"),
                "onSubmit" if tag == "form" => {
                    let c = self.typed(a, &event(Ev::Form))?;
                    let _ = write!(rest, "{{ let h = {c}; cx.on(On::Submit, h); }}\n");
                }
                x @ ("onContextMenu" | "onDoubleClick" | "onMouseDown" | "onMouseUp" | "onMouseMove" | "onMouseEnter" | "onMouseLeave") => {
                    let c = self.typed(a, &event(Ev::Mouse))?;
                    let _ = write!(rest, "{{ let h = {c}; cx.on(On::{}, h); }}\n", &x[2..]);
                }
                x @ ("onKeyDown" | "onKeyUp" | "onFocus" | "onBlur") => {
                    let c = self.typed(a, &event(if matches!(x, "onKeyDown" | "onKeyUp") { Ev::Key } else { Ev::Focus }))?;
                    let _ = write!(rest, "{{ let h = {c}; cx.on(On::{}, h); }}\n", &x[2..]);
                }
                "onScroll" => {
                    let c = self.typed(a, &event(Ev::Scroll))?;
                    let _ = write!(rest, "{{ let h = {c}; cx.on(On::Scroll, h); }}\n");
                }
                "disabled" if field || toggle || range || tag == "button" => {
                    let c = self.typed(a, &Ty::Bool)?;
                    let _ = write!(rest, "{{ let d = {c}; cx.disabled(d); }}\n");
                }
                "readOnly" if field => {
                    let c = self.typed(a, &Ty::Bool)?;
                    let _ = write!(rest, "{{ let r = {c}; cx.read_only(r); }}\n");
                }
                "name" if radio => {
                    let c = self.typed(a, &Ty::Str)?;
                    let _ = write!(rest, "{{ let v = {c}; cx.name(v); }}\n");
                }
                "value" if radio => {
                    let c = self.typed(a, &Ty::Str)?;
                    let _ = write!(rest, "{{ let v = {c}; cx.radio_value(v); }}\n");
                }
                x @ ("min" | "max" | "step") if range => {
                    let c = self.number(a)?;
                    let _ = write!(rest, "{{ let v = {c}; cx.{x}(v); }}\n");
                }
                x @ ("value" | "defaultValue") if range => {
                    let (c, t) = self.attribute_value(a, Some(&Ty::Num))?;
                    let num_code = match t {
                        Ty::Num => c,
                        Ty::Str => format!("value::to_number(&{c})"),
                        _ => self.coerce(c, &t, &Ty::Num, a.value.as_ref().map_or(a.span, |v| v.span()))?,
                    };
                    let f = if x == "value" { "range_value" } else { "default_range_value" };
                    let _ = write!(rest, "{{ let v = {num_code}; cx.{f}(v); }}\n");
                }
                x @ ("value" | "defaultValue" | "placeholder") if field => {
                    let c = self.typed(a, &Ty::Str)?;
                    let f = match x { "value" => "value", "defaultValue" => "default_value", _ => "placeholder" };
                    let _ = write!(rest, "{{ let v = {c}; cx.{f}(v); }}\n");
                }
                x @ ("checked" | "defaultChecked") if toggle => {
                    let c = self.typed(a, &Ty::Bool)?;
                    let _ = write!(rest, "{{ let v = {c}; cx.{}(v); }}\n", if x == "checked" { "checked" } else { "default_checked" });
                }
                "checked" | "defaultChecked" if field || range => return self.fail_hint(n.span, format!("A text field has no {}", n.name), "Add type=\"checkbox\" or type=\"radio\" to make it checkable"),
                "value" | "defaultValue" if check => return self.fail_hint(n.span, format!("A checkbox has no {}", n.name), "Use checked or defaultChecked"),
                "defaultValue" if radio => return self.fail_hint(n.span, "A radio button has no defaultValue", "Use checked or defaultChecked"),
                "maxLength" if field => {
                    let c = self.number(a)?;
                    let _ = write!(rest, "{{ let v = {c}; cx.max_length(v); }}\n");
                }
                "rows" if tag == "textarea" => {
                    let c = self.number(a)?;
                    let _ = write!(rest, "{{ let v = {c}; cx.rows(v); }}\n");
                }
                "autoFocus" if field || toggle || range || tag == "button" => {
                    let c = self.typed(a, &Ty::Bool)?;
                    let _ = write!(rest, "if {c} {{ cx.auto_focus(); }}\n");
                }
                "windowButton" if tag == "button" => {
                    let like = "Available: \"minimize\", \"maximize\" and \"close\", such as <button windowButton=\"close\">";
                    let Some(which) = self.fixed(a).and_then(|v| ["minimize", "maximize", "close"].iter().position(|n| *n == v)) else { return self.fail_hint(a.span, "windowButton must be written as plain text", like) };
                    self.closes |= which == 2;
                    let _ = write!(rest, "cx.window_button({}f64);\n", which + 1);
                }
                "windowButton" => return self.fail_hint(a.span, format!("windowButton cannot be used on <{tag}>"), "It only works on <button>"),
                "ref" => {
                    let (c, t) = self.attribute_value(a, None)?;
                    match &t {
                        Ty::NodeRef => {
                            let _ = write!(rest, "{{ let r = {c}; cx.mark(r); }}\n");
                        }
                        Ty::Opt(inner, _) if **inner == Ty::NodeRef => {
                            let _ = write!(rest, "match {c} {{ Some(r) => {{ cx.mark(r); }} None => {{}} }}\n");
                        }
                        Ty::Nil(_) => {}
                        _ => {
                            let s = self.show(&t);
                            return self.fail_hint(a.span, format!("ref must come from useRef<HTMLElement>(null), but this is {s}"), "Such as const box = useRef<HTMLInputElement>(null), then ref={box}");
                        }
                    }
                }
                "tabIndex" => {
                    let c = self.number(a)?;
                    let _ = write!(rest, "{{ let v = {c}; cx.tab_index(v); }}\n");
                }
                "aria-label" => {
                    let c = self.typed(a, &Ty::Str)?;
                    let _ = write!(rest, "{{ let v = {c}; cx.label(v); }}\n");
                }
                "role" if tag != "svg" => {
                    let v = match &a.value {
                        Some(JSXAttributeValue::ExpressionContainer(x)) => x.expression.as_expression().map(|e| self.role(e)).transpose()?.flatten(),
                        _ => self.fixed(a).and_then(|v| role_number(&v)),
                    };
                    let Some(v) = v else {
                        return self.fail_hint(a.span, "This role is not supported yet, or it is not written right there", format!("Available: {}", ROLES.join(", ")));
                    };
                    let _ = write!(rest, "{{ let v = {v}; cx.say(0f64, v); }}\n");
                }
                x @ ("aria-checked" | "aria-pressed" | "aria-selected" | "aria-expanded") => {
                    let c = self.typed(a, &Ty::Bool)?;
                    let i = match x { "aria-checked" | "aria-pressed" => 1, "aria-selected" => 2, _ => 3 };
                    let _ = write!(rest, "{{ let v = if {c} {{ 1f64 }} else {{ 0f64 }}; cx.say({i}f64, v); }}\n");
                }
                x @ ("aria-valuenow" | "aria-valuemin" | "aria-valuemax") => {
                    let c = self.number(a)?;
                    let i = match x { "aria-valuenow" => 4, "aria-valuemin" => 5, _ => 6 };
                    let _ = write!(rest, "{{ let v = {c}; cx.say({i}f64, v); }}\n");
                }
                "style" => {
                    let c = self.own_style(a)?;
                    let _ = write!(rest, "{{ let v = {c}; cx.style(v); }}\n");
                }
                "aria-live" => match &a.value {
                    Some(JSXAttributeValue::StringLiteral(s)) if matches!(s.value.as_str(), Some("polite" | "assertive" | "off")) => {
                        let level = match s.value.as_str() { Some("polite") => 1, Some("assertive") => 2, _ => 0 };
                        let _ = write!(rest, "cx.live({level});\n");
                    }
                    _ => return self.fail(a.span, "aria-live can be \"polite\", \"assertive\" or \"off\""),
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
                    let _ = write!(rest, "{{ let f = {c}; cx.on_fail(Rc::new(move |st: &mut Store, e: native::Failure| f(st, {t} {{ f_code: Str::Static(e.code), f_message: e.message.into(), f_status: e.status as f64, f_body: e.body.into() }}))); }}\n");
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
                        return self.fail_hint(a.span, "aria-hidden on an <svg> can only be true", "Remove it. An image without aria-label is already skipped");
                    }
                    if given("aria-label") {
                        self.warn(a.span, "There is both aria-hidden and aria-label. Screen readers will read the aria-label", None);
                    }
                }
                "role" if tag == "svg" => {
                    if !matches!(self.fixed(a), Some(v) if v == "img") {
                        return self.fail(a.span, "role on an <svg> can only be \"img\"");
                    }
                }
                "width" if matches!(tag, "img" | "svg") => size[0] = Some(self.number(a)?),
                "height" if matches!(tag, "img" | "svg") => size[1] = Some(self.number(a)?),
                "class" => return self.fail(n.span, "Use className instead of class"),
                "autoComplete" | "spellCheck" | "name" => return self.fail_hint(n.span, format!("{} has no effect in Recur", n.name), "You can remove it"),
                x if x.starts_with("on") => return self.fail_hint(n.span, format!("{x} on <{tag}> is not supported yet"), "Every tag has: onClick, onContextMenu, onKeyDown, onFocus and onBlur. Fields also have onChange, and form has onSubmit"),
                x => {
                    let has = match tag {
                        "img" => "<img> has src, alt, width, height, onLoad and onError",
                        "svg" => "<svg> has viewBox, width, height, fill, stroke, strokeWidth, className and aria-label",
                        "label" => "<label> has htmlFor, className, key, id, tabIndex, aria-label and aria-live",
                        "input" if check => "A checkbox has checked, defaultChecked, onChange, disabled and autoFocus",
                        "input" if radio => "A radio button has name, value, checked, defaultChecked, onChange, disabled and autoFocus",
                        "input" if range => "A range slider has min, max, step, value, defaultValue, onChange, disabled and autoFocus",
                        "input" => "<input> has type, value, defaultValue, onChange, placeholder, maxLength, readOnly, disabled and autoFocus",
                        "textarea" => "<textarea> has value, defaultValue, onChange, placeholder, rows, maxLength, readOnly, disabled and autoFocus",
                        "VirtualList" => "<VirtualList> has items, className, tabIndex, aria-label and the same events as div",
                        "button" => "<button> has type, disabled and autoFocus",
                        _ => "Every tag has: id, className, style, key, tabIndex, role, aria-label, aria-live, aria-checked, aria-pressed, aria-selected, aria-expanded and aria-valuenow",
                    };
                    return self.fail_hint(n.span, format!("{x} on <{tag}> is not supported yet"), has);
                }
            }
        }
        let [w, h] = size.map(|v| v.map_or("None".to_string(), |v| format!("Some({v})")));
        if tag == "img" {
            let Some(src) = src else { return self.fail_hint(span, "<img> needs src", "Such as <img src={photo} alt=\"...\" />") };
            if !given("alt") {
                self.warn(span, "This <img> has no alt", Some("Say what the image shows, so that screen readers can read it. For decoration, use alt=\"\""));
            }
            let _ = write!(rest, "{{ let s = {src}; let (w, h) = ({w}, {h}); cx.image(s, w, h); }}\n");
        }
        if tag == "svg" {
            if let Some(label) = self.drawn_title(e).filter(|_| !given("aria-label")) {
                let _ = write!(rest, "cx.label({});\n", literal(&label));
            }
            let n = self.shapes(e, &mut rest)?;
            return Ok(format!("{open}{rest}{{ let (w, h) = ({w}, {h}); cx.svg(&D{n}, w, h); }}\ncx.close();\n"));
        }
        let children = if long { self.virtual_list(e, span)? } else { self.children(&e.children)? };
        Ok(format!("{open}{rest}{children}cx.close();\n"))
    }

    /// `style={{ width: `${part}%` }}` as CSS, for what is only known while the app runs.
    fn own_style(&mut self, a: &'a JSXAttribute<'a>) -> R<String> {
        const LENGTHS: [&str; 10] = ["width", "height", "minWidth", "minHeight", "maxWidth", "maxHeight", "top", "right", "bottom", "left"];
        const NUMBERS: [&str; 3] = ["opacity", "flexGrow", "aspectRatio"];
        const COLORS: [&str; 2] = ["color", "backgroundColor"];
        let x = match &a.value { Some(JSXAttributeValue::ExpressionContainer(x)) => x.expression.as_expression().map(|x| x.without_parentheses()), _ => None };
        let Some(Expression::ObjectExpression(o)) = x else { return self.fail_hint(a.span, "style must be an object that is written right there", "Such as style={{ width: `${part}%` }}") };
        let mut parts = Vec::new();
        for p in &o.properties {
            let ObjectPropertyKind::ObjectProperty(p) = p else { return self.fail_hint(p.span(), "... in style is not supported yet", "Write every part out") };
            let name = self.field_name(p)?;
            let known = [&LENGTHS[..], &NUMBERS, &COLORS].concat();
            if !known.contains(&name.as_str()) {
                let hint = match closest(&name, known.iter().copied()) { Some(k) => format!("Did you mean {k}?"), None => format!("Write a class in a .css file and choose it with className. style has {}", known.join(", ")) };
                return self.fail_hint(p.key.span(), format!("{name} in style is not supported yet"), hint);
            }
            let kind = (LENGTHS.contains(&name.as_str()), COLORS.contains(&name.as_str()));
            let said = self.style_value(&name, kind, &p.value)?;
            // Neighbouring texts are written as one.
            for q in std::iter::once(Part::Text(format!("{name}:"))).chain(said).chain([Part::Text(";".into())]) {
                match (parts.last_mut(), q) { (Some(Part::Text(a)), Part::Text(b)) => a.push_str(&b), (_, q) => parts.push(q) }
            }
        }
        self.see_through |= o.properties.iter().any(|p| matches!(p, ObjectPropertyKind::ObjectProperty(p) if crate::types::key_name(&p.key).is_some_and(|k| k == "opacity")));
        Ok(join(parts))
    }

    /// One value of `style={{ ... }}`, as CSS. `open ? "auto" : 0` can mix texts and numbers.
    fn style_value(&mut self, name: &str, (length, color): (bool, bool), e: &'a Expression<'a>) -> R<Vec<Part>> {
        if let Expression::ConditionalExpression(c) = e.without_parentheses() {
            let test = self.condition(&c.test)?;
            let (yes, no) = self.proves(&c.test);
            let a = self.with(yes, |x| x.style_value(name, (length, color), &c.consequent))?;
            let b = self.with(no, |x| x.style_value(name, (length, color), &c.alternate))?;
            return Ok(vec![Part::Str(format!("(if {test} {{ {} }} else {{ {} }})", join(a), join(b)))]);
        }
        let (at, (c, t)) = (e.span(), self.expr(e, None)?);
        if matches!(t, Ty::Nil(_)) {
            return Ok(Vec::new());
        }
        let is_number = t == Ty::Num;
        if !is_number && t != Ty::Str && !matches!(t, Ty::Opt(..)) || is_number && color || !is_number && !length && !color {
            let like = if color { "Use a text, such as \"#0ea5e9\"" } else if length { "Use a number for pixels, or a text such as `${part}%`" } else { "Use a number" };
            return self.fail_hint(at, format!("{} cannot be the {name} of something", self.show(&t)), like);
        }
        let mut v = self.part(c, t, at)?;
        if let Part::Text(s) = &v {
            let s = if color {
                match crate::css::color_of(s) { Ok(Some(c)) => format!("#{:08x}", c.rotate_left(8)), _ => return self.fail_hint(at, format!("\"{s}\" is not a color"), "Such as \"#0ea5e9\" or \"white\"") }
            } else {
                s.trim().to_string()
            };
            if recur_runtime::style::worn(&format!("{name}:{s}")).is_empty() {
                return self.fail_hint(at, format!("{name} cannot be \"{s}\" here"), "Use px, %, vw or vh, such as \"40%\". Anything else goes into a class in a .css file");
            }
            v = Part::Text(s);
        }
        Ok(if is_number && length { vec![v, Part::Text("px".into())] } else { vec![v] })
    }

    /// `role={several ? "listbox" : "menu"}`, as the number of the role.
    fn role(&mut self, e: &'a Expression<'a>) -> R<Option<String>> {
        Ok(match e.without_parentheses() {
            Expression::StringLiteral(s) => s.value.as_str().and_then(role_number),
            Expression::ConditionalExpression(c) => {
                let test = self.condition(&c.test)?;
                let (Some(a), Some(b)) = (self.role(&c.consequent)?, self.role(&c.alternate)?) else { return Ok(None) };
                Some(format!("(if {test} {{ {a} }} else {{ {b} }})"))
            }
            _ => None,
        })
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

    /// Turns the tags inside `<svg>` into shapes. Returns the number of the drawing. `rest` gets the outlines that
    /// are only known while the app runs.
    fn shapes(&mut self, e: &'a JSXElement<'a>, rest: &mut String) -> R<usize> {
        let (mut ok, mut later) = (true, Vec::new());
        let root = self.shape(e, "svg", &mut later, &mut ok);
        if !ok {
            return Err(());
        }
        match crate::svg::draw(&root) {
            Ok(d) => {
                for (shape, n) in d.later {
                    let _ = write!(rest, "{{ let v = {}; cx.trace({shape}f64, v); }}\n", later[n]);
                }
                Ok(self.drawing(d.code))
            }
            Err(problems) => {
                for (p, message, hint) in problems {
                    self.report(Span::new(p.0 as u32, p.1 as u32), message, hint);
                }
                Err(())
            }
        }
    }

    fn shape(&mut self, e: &'a JSXElement<'a>, tag: &str, later: &mut Vec<String>, ok: &mut bool) -> crate::svg::El {
        let place = |s: Span| (s.start as usize, s.end as usize);
        let mut attrs = Vec::new();
        for a in &e.opening_element.attributes {
            let a = match a {
                JSXAttributeItem::Attribute(a) => a,
                JSXAttributeItem::SpreadAttribute(s) => {
                    self.report(s.span, "{...} in an <svg> is not supported yet", None);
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
                self.report(a.span, format!("{name} cannot be used on the tags inside an <svg>"), Some("Put it on the <svg> instead. For color, set fill or stroke to currentColor and set color in CSS".into()));
                *ok = false;
                continue;
            }
            match self.fixed(a) {
                Some(v) => attrs.push((svg.unwrap_or(name).to_string(), v, place(a.span))),
                // The size of the whole picture may change while the app runs.
                None if tag == "svg" && matches!(name, "width" | "height") => {}
                None if tag == "path" && name == "d" => match self.typed(a, &Ty::Str) {
                    Ok(c) => {
                        attrs.push(("d".into(), format!("{}{}", crate::svg::LATER, later.len()), place(a.span)));
                        later.push(c);
                    }
                    Err(()) => *ok = false,
                },
                None => {
                    self.report(a.span, format!("{name} in an <svg> must be a value written right there"), Some("For a color that changes, use currentColor and change the className of the <svg>. For a shape that changes, use a <path> and change its d".into()));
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
                        self.report(k.opening_element.span, "Components cannot be used in an <svg>", Some("Write the shapes in the <svg> directly".into()));
                        *ok = false;
                        continue;
                    };
                    let el = self.shape(k, t, later, ok);
                    kids.push(el);
                }
                JSXChild::Text(t) => {
                    self.report(t.span, "Text in an <svg> is not supported yet", Some("Put the text outside the <svg>".into()));
                    *ok = false;
                }
                c => {
                    self.report(c.span(), "What is inside an <svg> cannot change while the app runs", Some("Use different <svg>s and choose with a condition, such as {open ? <Up /> : <Down />}, or a <path> whose d changes".into()));
                    *ok = false;
                }
            }
        }
        crate::svg::El { tag: tag.to_string(), pos: place(e.opening_element.name.span()), attrs, kids }
    }

    fn use_provider(&mut self, e: &'a JSXElement<'a>, m: &'a JSXMemberExpression<'a>) -> R<String> {
        let JSXMemberExpressionObject::IdentifierReference(obj) = &m.object else {
            return self.fail(m.span, "This kind of name is not supported yet");
        };
        if m.property.name != "Provider" {
            return self.fail_hint(m.span, format!("<{}.{}> is not supported", obj.name, m.property.name), format!("Only <{}.Provider value={{...}}> is supported", obj.name));
        }
        let Some(g) = self.global(&obj.name) else {
            return self.fail_hint(obj.span, format!("Cannot find the context {}", obj.name), "Create it at the top level with const MyContext = createContext(...)");
        };
        let Sig::Context { id, ty, .. } = self.signature(g)? else {
            return self.fail_hint(obj.span, format!("{} is not a context", obj.name), "Create a context with createContext(...) from \"recur\"");
        };
        self.render_provider(e, &format!("{}.Provider", obj.name), id, &ty, m.span)
    }

    fn render_provider(&mut self, e: &'a JSXElement<'a>, label: &str, id: u32, ty: &Ty, span: Span) -> R<String> {
        let mut value = None;
        for a in &e.opening_element.attributes {
            let JSXAttributeItem::Attribute(a) = a else { continue };
            let JSXAttributeName::Identifier(n) = &a.name else { continue };
            match n.name.as_str() {
                "key" => {}
                "value" => value = Some(self.typed(a, ty)?),
                other => return self.fail_hint(n.span, format!("<{label}> has no prop named {other}"), format!("<{label}> only takes value")),
            }
        }
        let Some(val) = value else {
            return self.fail_hint(span, format!("<{label}> is missing value"), format!("Write <{label} value={{...}}>...</{label}>"));
        };
        let kids = self.children(&e.children)?;
        Ok(format!("{{ let v = {val}; cx.provide({id}u32, v, |cx| {{\n{kids}}}); }}\n"))
    }

    fn use_component(&mut self, e: &'a JSXElement<'a>, name: &'a str, span: Span) -> R<String> {
        let Some(g) = self.global(name) else {
            let names = self.value_names();
            let near = closest(name, names.iter().map(|s| s.as_str()).filter(|n| n.starts_with(|c: char| c.is_uppercase()))).map(|k| format!("Did you mean {k}?"));
            self.report(span, format!("Cannot find the component {name}"), near.or(Some("Import it first, or declare it outside of other components".into())));
            return Err(());
        };
        let (rust, props, union) = match self.signature(g)? {
            Sig::Component { rust, props, union } => (rust, props, union),
            Sig::Context { id, ty, .. } => return self.render_provider(e, name, id, &ty, span),
            _ => return self.fail(span, format!("{name} is not a component")),
        };
        let mut values: Vec<Option<String>> = vec![None; props.len()];
        let (mut given, mut tag, mut made) = (Vec::new(), None, Vec::new());
        // The tag first: it says what the others must be.
        let tag_name = union.and_then(|u| self.objects[u].union.as_ref()).map(|u| u.tag_field.clone());
        for a in &e.opening_element.attributes {
            let JSXAttributeItem::Attribute(a) = a else { continue };
            if let (JSXAttributeName::Identifier(n), Some(u)) = (&a.name, union) {
                if Some(n.name.as_str()) == tag_name.as_deref() {
                    let tags = match &a.value {
                        None => Some(vec![TagLit::Bool(true)]),
                        Some(JSXAttributeValue::StringLiteral(s)) => s.value.as_str().map(|s| vec![TagLit::Str(s.into())]),
                        Some(JSXAttributeValue::ExpressionContainer(c)) => c.expression.as_expression().and_then(|e| self.tag_values(e)),
                        Some(_) => None,
                    };
                    made = self.variants_of(u, tags.as_deref().unwrap_or_default());
                    tag = Some((tags, value_span(a)));
                }
            }
        }
        for a in &e.opening_element.attributes {
            let JSXAttributeItem::Attribute(a) = a else { continue };
            let JSXAttributeName::Identifier(n) = &a.name else { continue };
            if n.name == "key" {
                continue;
            }
            let Some(i) = props.iter().position(|p| p.name == n.name.as_str()) else {
                let near = closest(&n.name, props.iter().map(|p| p.name.as_str())).map(|k| format!("Did you mean {k}?"));
                self.report(n.span, format!("{name} has no prop named {}", n.name), near);
                return Err(());
            };
            let ty = props[i].ty.clone();
            let must = union.and_then(|u| self.wanted(u, &props[i].name, &made)).unwrap_or_else(|| ty.clone());
            let (c, t) = self.attribute_value(a, Some(&must))?;
            if props[i].optional && t.may_be_undefined() {
                let fields = props.iter().map(|p| (p.name.clone(), p.ty.clone())).collect();
                let optional = props.iter().filter(|p| p.optional).map(|p| p.name.clone()).collect();
                if let Ty::Object(o) = self.object_type(None, fields, optional) {
                    self.note_blank(o, &n.name, &t, a.span);
                }
            }
            let c = self.coerce(c, &t, &must, value_span(a))?;
            values[i] = Some(self.coerce(c, &must, &ty, value_span(a))?);
            given.push((props[i].name.clone(), n.span));
        }
        if e.children.iter().any(|c| !blank(c)) {
            given.push(("children".into(), span));
            match props.iter().position(|p| p.name == "children") {
                Some(i) if matches!(&props[i].ty, Ty::Opt(t, _) if **t == Ty::Element) => values[i] = Some(format!("Some({})", self.element_closure(|c| c.children(&e.children))?.0)),
                Some(i) if props[i].ty == Ty::Element => values[i] = Some(self.element_closure(|c| c.children(&e.children))?.0),
                Some(_) => return self.fail(span, format!("The children of {name} must have the type ReactNode")),
                None => return self.fail_hint(span, format!("{name} does not take anything inside it"), "Add children: ReactNode to its props"),
            }
        }
        let missing: Vec<&str> = props.iter().zip(&values).filter(|(p, v)| v.is_none() && !p.optional).map(|(p, _)| p.name.as_str()).collect();
        if !missing.is_empty() {
            return self.fail(span, format!("<{name}> is missing {}", missing.join(", ")));
        }
        if let Some(u) = union {
            self.check_variant(u, tag, &given, &[], span)?;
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
                    if draws(e) || self.is_node_if(e) {
                        self.child(e)
                    } else if let Some(l) = match e.without_parentheses() { Expression::LogicalExpression(l) if l.operator == LogicalOperator::And => Some(l), _ => None } {
                        // {ok && "text"}: empty when false.
                        let r = self.shown_condition(&l.left).and_then(|t| {
                            let yes = self.proves(&l.left).0;
                            Ok((t, self.with(yes, |c| c.text_part(&l.right))?))
                        });
                        match r {
                            Ok((_, Part::Bool(_))) => self.fail_hint(e.span(), "true/false shows nothing on the screen", "Use {condition && <div>...</div>} or {String(value)}"),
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
                JSXChild::Spread(s) => self.fail(s.span, "{...} is not supported yet"),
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

/// Where the value of an attribute is written.
fn value_span(a: &JSXAttribute) -> Span {
    match &a.value {
        Some(JSXAttributeValue::ExpressionContainer(c)) => c.expression.span(),
        Some(v) => v.span(),
        None => a.span,
    }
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
