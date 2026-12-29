//! The types Recur knows, and reading them from TypeScript annotations.
use crate::ui::{Compiler, R};
use oxc_ast::ast::*;
use oxc_span::{GetSpan, Span};
use std::rc::Rc;

/// Kinds of events. Each has its own fields.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ev { Mouse, Change, Key, Focus, Form }
impl Ev {
    pub fn name(self) -> &'static str {
        match self { Ev::Mouse => "MouseEvent", Ev::Change => "ChangeEvent", Ev::Key => "KeyboardEvent", Ev::Focus => "FocusEvent", Ev::Form => "FormEvent" }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum Ty {
    Num,
    Str,
    Bool,
    Void,
    Event(Ev),
    /// `e.target`
    Target(Ev),
    Element,
    Array(Rc<Ty>),
    Object(usize),
    Func(Rc<FnTy>),
    /// What `useState` returns second.
    Setter(Rc<Ty>),
    /// What `startTask` and the file functions return.
    Task,
    /// A file that somebody chose.
    File,
    /// What an `async` function gives back.
    Promise(Rc<Ty>),
    /// What `useRef` gives back: for a value, and for an element.
    Ref(Rc<Ty>),
    NodeRef,
    /// `ref.current` of an element.
    Spot,
    /// `[]` before anything says what it holds.
    EmptyArray,
}

#[derive(Clone, PartialEq, Debug)]
pub struct FnTy {
    pub params: Vec<Ty>,
    pub ret: Ty,
}

pub struct ObjTy {
    pub name: Option<String>,
    pub fields: Vec<(String, Ty)>,
    /// Optional fields only make sense for component props.
    pub optional: Vec<String>,
}

impl Ty {
    pub fn array(t: Ty) -> Ty {
        Ty::Array(Rc::new(t))
    }
    pub fn func(params: Vec<Ty>, ret: Ty) -> Ty {
        Ty::Func(Rc::new(FnTy { params, ret }))
    }
    pub fn is_copy(&self) -> bool {
        matches!(self, Ty::Num | Ty::Bool | Ty::Void | Ty::Event(_) | Ty::Target(_) | Ty::Setter(_) | Ty::Task)
    }
    /// Only lives while an event is being handled.
    pub fn is_event(&self) -> bool {
        matches!(self, Ty::Event(_) | Ty::Target(_))
    }
}

/// The name in `{ name: ... }`, if it is written out.
pub fn key_name(k: &PropertyKey) -> Option<String> {
    match k {
        PropertyKey::StaticIdentifier(i) => Some(i.name.to_string()),
        PropertyKey::StringLiteral(s) => s.value.as_str().filter(|s| !s.is_empty() && s.chars().all(|c| c.is_alphanumeric() || c == '_')).map(String::from),
        _ => None,
    }
}

/// A name that is safe in Rust. Thai names stay readable.
pub fn ident(name: &str) -> String {
    name.replace('$', "_d_")
}

impl<'a> Compiler<'a> {
    pub fn rust(&self, t: &Ty) -> String {
        match t {
            Ty::Num => "f64".into(),
            Ty::Str => "Str".into(),
            Ty::Bool => "bool".into(),
            Ty::Void => "()".into(),
            Ty::Event(_) | Ty::Target(_) => "&Event".into(),
            Ty::Element => "Element".into(),
            Ty::Task => "JobRef".into(),
            Ty::File => "PickedFile".into(),
            Ty::Promise(t) => format!("Later<{}>", self.rust(t)),
            Ty::Ref(t) => format!("Ref<{}>", self.rust(t)),
            Ty::NodeRef | Ty::Spot => "NodeRef".into(),
            Ty::Array(t) => format!("List<{}>", self.rust(t)),
            Ty::EmptyArray => "List<()>".into(),
            Ty::Object(i) => format!("T{i}"),
            Ty::Setter(t) => format!("Setter<{}>", self.rust(t)),
            Ty::Func(f) => {
                let p: String = f.params.iter().map(|p| format!(", {}", self.rust(p))).collect();
                let r = if f.ret == Ty::Void { String::new() } else { format!(" -> {}", self.rust(&f.ret)) };
                format!("Rc<dyn Fn(&mut Store{p}){r}>")
            }
        }
    }

    /// The type as the user would write it.
    pub fn show(&self, t: &Ty) -> String {
        match t {
            Ty::Num => "number".into(),
            Ty::Str => "string".into(),
            Ty::Bool => "boolean".into(),
            Ty::Void => "void".into(),
            Ty::Event(e) => e.name().into(),
            Ty::Target(_) => "e.target".into(),
            Ty::Element => "ReactNode".into(),
            Ty::Task => "Task".into(),
            Ty::File => "PickedFile".into(),
            Ty::Promise(t) => format!("Promise<{}>", self.show(t)),
            Ty::Ref(t) => format!("RefObject<{}>", self.show(t)),
            Ty::NodeRef => "RefObject<HTMLElement>".into(),
            Ty::Spot => "HTMLElement | null".into(),
            Ty::Array(t) if matches!(**t, Ty::Func(_) | Ty::Setter(_)) => format!("({})[]", self.show(t)),
            Ty::Array(t) => format!("{}[]", self.show(t)),
            Ty::EmptyArray => "[]".into(),
            Ty::Object(i) => match &self.objects[*i].name {
                Some(n) => n.clone(),
                None => format!("{{ {} }}", self.objects[*i].fields.iter().map(|(n, t)| format!("{n}: {}", self.show(t))).collect::<Vec<_>>().join("; ")),
            },
            Ty::Setter(t) => format!("(value: {}) => void", self.show(t)),
            Ty::Func(f) => {
                let p: Vec<String> = f.params.iter().enumerate().map(|(i, p)| format!("a{i}: {}", self.show(p))).collect();
                format!("({}) => {}", p.join(", "), self.show(&f.ret))
            }
        }
    }

    pub fn object_type(&mut self, name: Option<String>, fields: Vec<(String, Ty)>, optional: Vec<String>) -> Ty {
        // Two shapes with the same fields are one type, as in TypeScript.
        let same = self.objects.iter().position(|o| {
            o.fields.len() == fields.len() && o.optional == optional && fields.iter().all(|f| o.fields.contains(f))
        });
        if let Some(i) = same {
            if self.objects[i].name.is_none() {
                self.objects[i].name = name;
            }
            return Ty::Object(i);
        }
        self.objects.push(ObjTy { name, fields, optional });
        Ty::Object(self.objects.len() - 1)
    }

    /// `HTMLInputElement` and the like, also with `| null`.
    pub fn is_element(&self, t: &TSType) -> bool {
        match t {
            TSType::TSTypeReference(r) => {
                let n = r.type_name.span().source_text(self.source());
                self.type_named(n).is_none() && (n.starts_with("HTML") || n.starts_with("SVG")) && n.ends_with("Element")
            }
            TSType::TSUnionType(u) => u.types.iter().any(|t| self.is_element(t)) && u.types.iter().all(|t| matches!(t, TSType::TSNullKeyword(_)) || self.is_element(t)),
            _ => false,
        }
    }

    pub fn annotation(&mut self, t: &'a TSTypeAnnotation<'a>) -> R<Ty> {
        self.ty(&t.type_annotation)
    }

    pub fn ty(&mut self, t: &'a TSType<'a>) -> R<Ty> {
        let span = t.span();
        match t {
            TSType::TSNumberKeyword(_) => Ok(Ty::Num),
            TSType::TSStringKeyword(_) => Ok(Ty::Str),
            TSType::TSBooleanKeyword(_) => Ok(Ty::Bool),
            TSType::TSVoidKeyword(_) => Ok(Ty::Void),
            TSType::TSParenthesizedType(p) => self.ty(&p.type_annotation),
            TSType::TSArrayType(a) => Ok(Ty::array(self.ty(&a.element_type)?)),
            TSType::TSTypeOperatorType(o) if o.operator == TSTypeOperatorOperator::Readonly => self.ty(&o.type_annotation),
            TSType::TSLiteralType(l) => match &l.literal {
                TSLiteral::StringLiteral(_) | TSLiteral::TemplateLiteral(_) => Ok(Ty::Str),
                TSLiteral::NumericLiteral(_) | TSLiteral::UnaryExpression(_) => Ok(Ty::Num),
                TSLiteral::BooleanLiteral(_) => Ok(Ty::Bool),
                _ => self.fail(span, "ยังไม่รองรับชนิดข้อมูลนี้"),
            },
            TSType::TSUnionType(u) => {
                let mut found: Option<Ty> = None;
                for x in &u.types {
                    if matches!(x, TSType::TSNullKeyword(_) | TSType::TSUndefinedKeyword(_)) {
                        return self.fail_hint(x.span(), "ยังไม่รองรับ null และ undefined", "ใช้ค่าที่แปลว่า \"ไม่มี\" แทน เช่น -1, \"\" หรือ boolean แยกอีกตัว");
                    }
                    let t = self.ty(x)?;
                    if found.as_ref().map_or(false, |f| *f != t) {
                        return self.fail_hint(span, "ยังไม่รองรับ union ที่ผสมหลายชนิด", "ใช้ได้เมื่อทุกตัวเป็นชนิดเดียวกัน เช่น \"all\" | \"done\"");
                    }
                    found = Some(t);
                }
                Ok(found.unwrap())
            }
            TSType::TSFunctionType(f) => {
                if f.type_parameters.is_some() || f.params.rest.is_some() {
                    return self.fail(span, "ยังไม่รองรับ generic และ ...rest ในชนิดฟังก์ชัน");
                }
                let mut params = Vec::new();
                for p in &f.params.items {
                    if p.optional {
                        return self.fail(p.span, "ยังไม่รองรับพารามิเตอร์แบบไม่บังคับ (?) ในชนิดฟังก์ชัน");
                    }
                    let Some(a) = &p.type_annotation else { return self.fail(p.span, "พารามิเตอร์นี้ต้องบอกชนิด") };
                    params.push(self.annotation(a)?);
                }
                let ret = self.annotation(&f.return_type)?;
                Ok(Ty::func(params, ret))
            }
            TSType::TSTypeLiteral(l) => self.members(None, None, &l.members),
            TSType::TSTypeReference(r) => {
                let name = r.type_name.span().source_text(self.source()).to_string();
                // The element in ChangeEvent<HTMLInputElement> adds nothing here.
                if self.type_named(&name).is_none() {
                    let kinds = [Ev::Mouse, Ev::Change, Ev::Key, Ev::Focus, Ev::Form];
                    if let Some(k) = kinds.into_iter().find(|k| name.trim_start_matches("React.") == k.name()) {
                        return Ok(Ty::Event(k));
                    }
                }
                let args: Vec<&'a TSType<'a>> = r.type_arguments.iter().flat_map(|a| a.params.iter()).collect();
                match (name.as_str(), &args[..]) {
                    ("Array" | "ReadonlyArray", [t]) => Ok(Ty::array(self.ty(t)?)),
                    ("Promise", [t]) => {
                        let t = self.ty(t)?;
                        if t.is_event() || matches!(t, Ty::Promise(_)) {
                            return self.fail(span, format!("ใช้ Promise ของ {} ไม่ได้", self.show(&t)));
                        }
                        Ok(Ty::Promise(Rc::new(t)))
                    }
                    ("RefObject" | "MutableRefObject" | "React.RefObject" | "React.MutableRefObject", [t]) => {
                        if self.is_element(t) { Ok(Ty::NodeRef) } else { Ok(Ty::Ref(Rc::new(self.ty(t)?))) }
                    }
                    _ => {
                        if let Some(i) = self.type_named(&name) {
                            return self.named_type(i, span);
                        }
                        match name.trim_start_matches("React.") {
                            "ReactNode" | "JSX.Element" | "ReactElement" => Ok(Ty::Element),
                            "Task" => Ok(Ty::Task),
                            "PickedFile" => Ok(Ty::File),
                            "CommandError" | "Error" => Ok(self.error_type()),
                            "FileInfo" => Ok(self.info_type()),
                            "Reply" => Ok(self.reply_type()),
                            n => match self.type_of_ours(n) {
                                Some(t) => Ok(t),
                                None => self.fail(span, format!("ไม่รู้จักชนิด {name}")),
                            },
                        }
                    }
                }
            }
            TSType::TSAnyKeyword(_) | TSType::TSUnknownKeyword(_) => self.fail_hint(span, "ใช้ any และ unknown ไม่ได้", "Recur ต้องรู้ชนิดจริงเพื่อแปลงเป็น Rust เช่น number, string หรือ { id: number }"),
            TSType::TSNullKeyword(_) | TSType::TSUndefinedKeyword(_) => self.fail(span, "ยังไม่รองรับ null และ undefined"),
            _ => self.fail(span, "ยังไม่รองรับชนิดข้อมูลแบบนี้"),
        }
    }

    /// Fields of `{ ... }`. `slot` is the number reserved for a named type that may refer to itself.
    pub fn members(&mut self, name: Option<String>, slot: Option<usize>, members: &'a [TSSignature<'a>]) -> R<Ty> {
        let mut fields: Vec<(String, Ty)> = Vec::new();
        let mut optional = Vec::new();
        for m in members {
            let TSSignature::TSPropertySignature(p) = m else {
                return self.fail_hint(m.span(), "ตรงนี้ใส่ได้เฉพาะ ชื่อ: ชนิด", "ฟังก์ชันเขียนแบบ onPick: (id: number) => void");
            };
            let Some(key) = key_name(&p.key) else { return self.fail(p.key.span(), "ชื่อฟิลด์ต้องเป็นคำธรรมดา") };
            let Some(a) = &p.type_annotation else { return self.fail(p.span, format!("{key} ต้องบอกชนิด")) };
            let t = self.annotation(a)?;
            if t.is_event() || t == Ty::Void {
                return self.fail(a.span, format!("เก็บ {} ไว้ในฟิลด์ไม่ได้", self.show(&t)));
            }
            if p.optional {
                optional.push(key.clone());
            }
            fields.push((key, t));
        }
        if let Some(i) = slot {
            self.objects[i].fields = fields;
            self.objects[i].optional = optional;
            return Ok(Ty::Object(i));
        }
        Ok(self.object_type(name, fields, optional))
    }

    /// Makes a value of one type usable as another, or reports why it cannot be.
    pub fn coerce(&mut self, code: String, from: &Ty, to: &Ty, span: Span) -> R<String> {
        if from == to {
            return Ok(code);
        }
        match (from, to) {
            (Ty::Spot, Ty::Bool) => return Ok(format!("{code}.is_there()")),
            (Ty::EmptyArray, Ty::Array(_)) => return Ok("Rc::new(Vec::new())".into()),
            (Ty::Setter(t), Ty::Func(f)) if f.ret == Ty::Void && f.params == [(**t).clone()] => {
                let (rt, rf) = (self.rust(t), self.rust(to));
                return Ok(format!("{{ let s = {code}; let f: {rf} = Rc::new(move |st: &mut Store, v: {rt}| st.set(s, v)); f }}"));
            }
            (Ty::Func(a), Ty::Func(b)) if b.params.starts_with(&a.params) && (a.ret == b.ret || b.ret == Ty::Void) => {
                let rt = self.rust(to);
                let params: String = b.params.iter().enumerate().map(|(i, p)| format!(", a{i}: {}", self.rust(p))).collect();
                let args: String = (0..a.params.len()).map(|i| format!(", a{i}")).collect();
                let end = if b.ret == Ty::Void { ";" } else { "" };
                return Ok(format!("{{ let g = {code}; let f: {rt} = Rc::new(move |st: &mut Store{params}| {{ g(st{args}){end} }}); f }}"));
            }
            (Ty::Object(a), Ty::Object(b)) => {
                let want = self.objects[*b].fields.clone();
                let have = self.objects[*a].fields.clone();
                let mut out = Vec::new();
                for (n, t) in &want {
                    let Some((_, h)) = have.iter().find(|h| h.0 == *n) else {
                        return self.fail(span, format!("ค่านี้ขาดฟิลด์ {n} ที่ {} ต้องมี", self.show(to)));
                    };
                    out.push(format!("f_{0}: {1}", ident(n), self.coerce(format!("o.f_{}.clone()", ident(n)), h, t, span)?));
                }
                return Ok(format!("{{ let o = {code}; {} {{ {} }} }}", self.rust(to), out.join(", ")));
            }
            _ => {}
        }
        let (f, t) = (self.show(from), self.show(to));
        let hint = match (from, to) {
            (Ty::Num, Ty::Str) => Some("แปลงด้วย String(...)"),
            (Ty::Num | Ty::Str, Ty::Bool) => Some("เขียนเงื่อนไขให้ชัด เช่น n > 0 หรือ text !== \"\""),
            (Ty::Promise(t), x) if **t == *x => Some("เติม await หน้าคำสั่งนี้ ในฟังก์ชัน async"),
            (x, Ty::Promise(t)) if **t == *x => Some("เติม async หน้าฟังก์ชันที่คืนค่านี้"),
            (Ty::Void, Ty::Func(_)) => Some("ตรงนี้เรียกฟังก์ชันทันที ถ้าจะให้ทำตอนกด ให้ครอบด้วย () => ..."),
            _ => None,
        };
        self.report(span, format!("ตรงนี้ต้องเป็น {t} แต่ได้ {f}"), hint.map(String::from));
        Err(())
    }

    /// Code for one entry of a dependency list. `code` owns the value.
    pub fn dep(&self, code: &str, t: &Ty) -> String {
        match t {
            Ty::Num => format!("Dep::num({code})"),
            Ty::Str => format!("Dep::text({code})"),
            Ty::Bool => format!("Dep::bool({code})"),
            Ty::Setter(_) => format!("Dep::setter({code})"),
            Ty::Task => format!("Dep::num({code}.0 as f64)"),
            Ty::File => format!("Dep::num({code}.number())"),
            // It is the same one for as long as the component is there.
            Ty::Ref(_) | Ty::NodeRef => "Dep::bool(true)".into(),
            Ty::Object(i) => {
                let f: Vec<String> = self.objects[*i].fields.iter().map(|(n, t)| self.dep(&format!("o.f_{}.clone()", ident(n)), t)).collect();
                format!("{{ let o = {code}; Dep::Fields(vec![{}]) }}", f.join(", "))
            }
            _ => format!("Dep::held({code})"),
        }
    }

    pub fn struct_code(&self) -> String {
        let mut s = String::new();
        for (i, o) in self.objects.iter().enumerate() {
            let f: String = o.fields.iter().map(|(n, t)| format!(" pub f_{}: {},", ident(n), self.rust(t))).collect();
            if let Some(n) = &o.name {
                s += &format!("/// {n}\n");
            }
            s += &format!("#[derive(Clone)]\npub struct T{i} {{{f} }}\n");
        }
        s
    }
}
