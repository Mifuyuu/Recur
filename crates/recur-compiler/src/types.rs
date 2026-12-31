//! The types Recur knows, and reading them from TypeScript annotations.
use crate::expr::{literal, number};
use crate::ui::{Compiler, R};
use oxc_ast::ast::*;
use oxc_span::{GetSpan, Span};
use std::rc::Rc;

/// Kinds of events. Each has its own fields.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ev { Mouse, Change, Key, Focus, Form, Scroll }
impl Ev {
    pub fn name(self) -> &'static str {
        match self { Ev::Mouse => "MouseEvent", Ev::Change => "ChangeEvent", Ev::Key => "KeyboardEvent", Ev::Focus => "FocusEvent", Ev::Form => "FormEvent", Ev::Scroll => "UIEvent" }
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
    /// What `useReducer` returns second: state type and action type.
    Dispatch(Rc<Ty>, Rc<Ty>),
    /// What `startTask` and the file functions return.
    Task,
    /// A file that somebody chose.
    File,
    Folder,
    /// What an `async` function gives back.
    Promise(Rc<Ty>),
    /// What `useRef` gives back: for a value, and for an element.
    Ref(Rc<Ty>),
    NodeRef,
    /// `ref.current` of an element.
    Spot,
    /// `[]` before anything says what it holds.
    EmptyArray,
    Set(Rc<Ty>),
    Map(Rc<Ty>, Rc<Ty>),
    /// `Record<string, V>` — dynamic string-keyed dictionary backed by `JsMap<Str, V>`.
    Dict(Rc<Ty>),
    Date,
    /// Iterable returned by `set.values()`, `map.keys()`, `map.values()`.
    Iter(Rc<Ty>),
    /// `T | null` and the like.
    Opt(Rc<Ty>, Nil),
    /// `null` or `undefined` before anything says what else could be there.
    Nil(Nil),
}

/// Which kinds of nothing a value can be.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Nil { Null, Undefined, Both }
impl Nil {
    pub fn and(self, o: Nil) -> Nil {
        if self == o { self } else { Nil::Both }
    }
    pub fn within(self, o: Nil) -> bool {
        self == o || o == Nil::Both
    }
    fn name(self) -> &'static str {
        match self { Nil::Null => "null", Nil::Undefined => "undefined", Nil::Both => "null | undefined" }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct FnTy {
    pub params: Vec<Ty>,
    pub ret: Ty,
}

/// Discriminant literal value for a discriminated union variant.
#[derive(Clone, PartialEq, Debug)]
pub enum TagLit {
    Str(String),
    Bool(bool),
    Num(f64),
}

impl TagLit {
    pub fn ty(&self) -> Ty {
        match self {
            TagLit::Str(_) => Ty::Str,
            TagLit::Bool(_) => Ty::Bool,
            TagLit::Num(_) => Ty::Num,
        }
    }
    pub fn show(&self) -> String {
        match self {
            TagLit::Str(s) => format!("\"{s}\""),
            TagLit::Bool(b) => b.to_string(),
            TagLit::Num(n) => n.to_string(),
        }
    }
    /// Its value in Rust.
    pub fn code(&self) -> String {
        match self {
            TagLit::Str(s) => literal(s),
            TagLit::Bool(b) => b.to_string(),
            TagLit::Num(n) => number(*n),
        }
    }
    pub fn truthy(&self) -> bool {
        match self {
            TagLit::Str(s) => !s.is_empty(),
            TagLit::Bool(b) => *b,
            TagLit::Num(n) => *n != 0.0,
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct VariantInfo {
    pub tag: TagLit,
    /// Fields that are always there in this variant (excluding the tag field itself).
    pub required: Vec<String>,
    /// Fields of this variant that can be `undefined`.
    pub optional: Vec<String>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct UnionInfo {
    pub tag_field: String,
    pub variants: Vec<VariantInfo>,
    /// Fields that can be `null` in the variants that have them.
    pub nulls: Vec<String>,
}
impl UnionInfo {
    /// Code for whether the tag, which `tag` reads, is one of a variant that must have this field.
    pub fn needs(&self, tag: &str, field: &str) -> String {
        let t: Vec<String> = self.variants.iter().filter(|v| v.required.iter().any(|r| r == field)).map(|v| format!("({tag} == {})", v.tag.code())).collect();
        t.join(" || ")
    }
}

pub struct ObjTy {
    pub name: Option<String>,
    pub fields: Vec<(String, Ty)>,
    /// Fields that may be left out. Their types are `Opt`.
    pub optional: Vec<String>,
    /// Present when this struct represents a TypeScript discriminated union.
    pub union: Option<UnionInfo>,
}

/// How a function that takes `want` is given a `have`, if it can take one.
fn takes(want: &Ty, have: &Ty) -> Option<fn(&str) -> String> {
    match want {
        _ if want == have => Some(|v| v.into()),
        Ty::Opt(t, _) if **t == *have => Some(|v| format!("Some({v})")),
        _ => None,
    }
}

impl Ty {
    pub fn array(t: Ty) -> Ty {
        Ty::Array(Rc::new(t))
    }
    pub fn func(params: Vec<Ty>, ret: Ty) -> Ty {
        Ty::Func(Rc::new(FnTy { params, ret }))
    }
    /// The same value or nothing.
    pub fn opt(self, n: Nil) -> Ty {
        match self {
            Ty::Opt(t, m) => Ty::Opt(t, m.and(n)),
            Ty::Nil(m) => Ty::Nil(m.and(n)),
            t => Ty::Opt(Rc::new(t), n),
        }
    }
    /// Says too little about what is in it for a variable or a field.
    pub fn is_vague(&self) -> bool {
        matches!(self, Ty::EmptyArray | Ty::Nil(_))
    }
    pub fn may_be_undefined(&self) -> bool {
        matches!(self, Ty::Nil(n) | Ty::Opt(_, n) if Nil::Undefined.within(*n))
    }
    pub fn is_drawn(&self) -> bool {
        match self { Ty::Element => true, Ty::Array(t) => t.is_drawn(), _ => false }
    }
    pub fn is_copy(&self) -> bool {
        if let Ty::Opt(t, _) = self {
            return t.is_copy();
        }
        matches!(self, Ty::Num | Ty::Bool | Ty::Void | Ty::Event(_) | Ty::Target(_) | Ty::Setter(_) | Ty::Dispatch(..) | Ty::Task)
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
        PropertyKey::StringLiteral(s) => s.value.as_str().filter(|s| plain_word(s)).map(String::from),
        _ => None,
    }
}

/// Whether text in quotes can be the name of a field. Vowels and tone marks that stand on a letter count too, as in Thai.
pub fn plain_word(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| oxc_syntax::identifier::is_identifier_part(c) && !matches!(c, '\u{200c}' | '\u{200d}'))
}

/// A name that is safe in Rust. Thai names stay readable.
pub fn ident(name: &str) -> String {
    name.replace('$', "_d_")
}

pub fn extract_tag_lit(t: &TSType) -> Option<TagLit> {
    match t {
        TSType::TSParenthesizedType(p) => extract_tag_lit(&p.type_annotation),
        TSType::TSLiteralType(l) => match &l.literal {
            TSLiteral::StringLiteral(s) => s.value.as_str().map(|x| TagLit::Str(x.to_string())),
            TSLiteral::BooleanLiteral(b) => Some(TagLit::Bool(b.value)),
            TSLiteral::NumericLiteral(n) => Some(TagLit::Num(n.value)),
            TSLiteral::UnaryExpression(u) if u.operator == oxc_syntax::operator::UnaryOperator::UnaryNegation => {
                match &u.argument {
                    Expression::NumericLiteral(n) => Some(TagLit::Num(-n.value)),
                    _ => None,
                }
            }
            _ => None,
        },
        _ => None,
    }
}

pub fn expr_tag_lit(e: &Expression) -> Option<TagLit> {
    match e.without_parentheses() {
        Expression::StringLiteral(s) => s.value.as_str().map(|x| TagLit::Str(x.to_string())),
        Expression::BooleanLiteral(b) => Some(TagLit::Bool(b.value)),
        Expression::NumericLiteral(n) => Some(TagLit::Num(n.value)),
        Expression::UnaryExpression(u) if u.operator == oxc_syntax::operator::UnaryOperator::UnaryNegation => {
            match u.argument.without_parentheses() {
                Expression::NumericLiteral(n) => Some(TagLit::Num(-n.value)),
                _ => None,
            }
        }
        _ => None,
    }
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
            Ty::Folder => "PickedFolder".into(),
            Ty::Promise(t) => format!("Later<{}>", self.rust(t)),
            Ty::Ref(t) => format!("Ref<{}>", self.rust(t)),
            Ty::NodeRef | Ty::Spot => "NodeRef".into(),
            Ty::Array(t) => format!("List<{}>", self.rust(t)),
            Ty::EmptyArray => "List<()>".into(),
            Ty::Set(t) => format!("JsSet<{}>", self.rust(t)),
            Ty::Map(k, v) => format!("JsMap<{}, {}>", self.rust(k), self.rust(v)),
            Ty::Dict(v) => format!("JsMap<Str, {}>", self.rust(v)),
            Ty::Date => "JsDate".into(),
            Ty::Iter(t) => format!("List<{}>", self.rust(t)),
            Ty::Opt(t, _) => format!("Option<{}>", self.rust(t)),
            Ty::Nil(_) => "Option<()>".into(),
            Ty::Object(i) => format!("T{i}"),
            Ty::Setter(t) => format!("Setter<{}>", self.rust(t)),
            Ty::Dispatch(s, a) => format!("Dispatch<{}, {}>", self.rust(s), self.rust(a)),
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
            Ty::Folder => "PickedFolder".into(),
            Ty::Promise(t) => format!("Promise<{}>", self.show(t)),
            Ty::Ref(t) => format!("RefObject<{}>", self.show(t)),
            Ty::NodeRef => "RefObject<HTMLElement>".into(),
            Ty::Spot => "HTMLElement | null".into(),
            Ty::Opt(t, n) if matches!(**t, Ty::Func(_) | Ty::Setter(_) | Ty::Dispatch(..)) => format!("({}) | {}", self.show(t), n.name()),
            Ty::Opt(t, n) => format!("{} | {}", self.show(t), n.name()),
            Ty::Nil(n) => n.name().into(),
            Ty::Array(t) if matches!(**t, Ty::Func(_) | Ty::Setter(_) | Ty::Dispatch(..) | Ty::Opt(..)) => format!("({})[]", self.show(t)),
            Ty::Array(t) => format!("{}[]", self.show(t)),
            Ty::EmptyArray => "[]".into(),
            Ty::Set(t) => format!("Set<{}>", self.show(t)),
            Ty::Map(k, v) => format!("Map<{}, {}>", self.show(k), self.show(v)),
            Ty::Dict(v) => format!("Record<string, {}>", self.show(v)),
            Ty::Date => "Date".into(),
            Ty::Iter(t) => format!("Iterable<{}>", self.show(t)),
            Ty::Object(i) => match &self.objects[*i].name {
                Some(n) => n.clone(),
                None => format!("{{ {} }}", self.objects[*i].fields.iter().map(|(n, t)| format!("{n}: {}", self.show(t))).collect::<Vec<_>>().join("; ")),
            },
            Ty::Setter(t) => format!("(value: {}) => void", self.show(t)),
            Ty::Dispatch(_, a) => format!("(action: {}) => void", self.show(a)),
            Ty::Func(f) => {
                let p: Vec<String> = f.params.iter().enumerate().map(|(i, p)| format!("a{i}: {}", self.show(p))).collect();
                format!("({}) => {}", p.join(", "), self.show(&f.ret))
            }
        }
    }

    pub fn object_type(&mut self, name: Option<String>, fields: Vec<(String, Ty)>, optional: Vec<String>) -> Ty {
        // Two shapes with the same fields are one type, as in TypeScript.
        let same = self.objects.iter().position(|o| {
            o.union.is_none() && o.fields.len() == fields.len() && o.optional == optional && fields.iter().all(|f| o.fields.contains(f))
        });
        if let Some(i) = same {
            if self.objects[i].name.is_none() {
                self.objects[i].name = name;
            }
            return Ty::Object(i);
        }
        self.objects.push(ObjTy { name, fields, optional, union: None });
        Ty::Object(self.objects.len() - 1)
    }

    pub fn union_object_type(&mut self, name: Option<String>, fields: Vec<(String, Ty)>, optional: Vec<String>, union: UnionInfo) -> Ty {
        let same = self.objects.iter().position(|o| {
            o.union.as_ref() == Some(&union) && o.fields.len() == fields.len() && o.optional == optional && fields.iter().all(|f| o.fields.contains(f))
        });
        if let Some(i) = same {
            if self.objects[i].name.is_none() {
                self.objects[i].name = name;
            }
            return Ty::Object(i);
        }
        self.objects.push(ObjTy { name, fields, optional, union: Some(union) });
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

    /// Extracts a finite list of string literal keys from `t` (string literals, unions, `keyof T`, aliases, or string enums).
    fn key_literals(&mut self, t: &'a TSType<'a>, depth: usize) -> R<Option<Vec<String>>> {
        if depth > 12 {
            return Ok(None);
        }
        match t {
            TSType::TSParenthesizedType(p) => self.key_literals(&p.type_annotation, depth + 1),
            TSType::TSLiteralType(l) => match &l.literal {
                TSLiteral::StringLiteral(s) => match s.value.as_str() {
                    Some(k) => Ok(Some(vec![k.to_string()])),
                    None => Ok(None),
                },
                _ => Ok(None),
            },
            TSType::TSUnionType(u) => {
                let mut out = Vec::new();
                for x in &u.types {
                    let Some(keys) = self.key_literals(x, depth + 1)? else {
                        return Ok(None);
                    };
                    for k in keys {
                        if !out.contains(&k) {
                            out.push(k);
                        }
                    }
                }
                Ok(if out.is_empty() { None } else { Some(out) })
            }
            TSType::TSTypeOperatorType(o) if o.operator == TSTypeOperatorOperator::Keyof => {
                let target = self.ty(&o.type_annotation)?;
                if let Ty::Dict(_) = target {
                    return Ok(None);
                }
                let id = self.whole_object(target, "keyof", o.span)?;
                Ok(Some(self.objects[id].fields.iter().map(|f| f.0.clone()).collect()))
            }
            TSType::TSTypeReference(r) if r.type_arguments.is_none() => {
                let name = r.type_name.span().source_text(self.source()).to_string();
                let Some(idx) = self.type_named(&name) else { return Ok(None) };
                if let Some((m, inner)) = self.alias_type(idx) {
                    let back = std::mem::replace(&mut self.module, m);
                    let res = self.key_literals(inner, depth + 1);
                    self.module = back;
                    return res;
                }
                self.string_enum_keys(idx)
            }
            _ => Ok(None),
        }
    }

    /// The object that `Partial` and the like are made from.
    fn whole_object(&mut self, t: Ty, what: &str, span: Span) -> R<usize> {
        let Ty::Object(id) = t else {
            return self.fail(span, format!("{what} expects an object type, but got {}", self.show(&t)));
        };
        // Its fields are not known before the end of the type that this is written in.
        if self.objects[id].fields.first().is_some_and(|f| f.0.starts_with('\0')) {
            return self.fail_hint(span, format!("{what} cannot be used on {} inside of {0} itself", self.show(&t)), "Write out the fields that are needed there");
        }
        if self.objects[id].union.is_some() {
            return self.fail_hint(span, format!("{what} cannot be used on {} yet, because it is a union", self.show(&t)), "Use it on the type of one of its variants");
        }
        Ok(id)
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
            TSType::TSTypeOperatorType(o) if o.operator == TSTypeOperatorOperator::Keyof => {
                self.key_literals(t, 0)?;
                Ok(Ty::Str)
            }
            TSType::TSLiteralType(l) => match &l.literal {
                TSLiteral::StringLiteral(_) | TSLiteral::TemplateLiteral(_) => Ok(Ty::Str),
                TSLiteral::NumericLiteral(_) | TSLiteral::UnaryExpression(_) => Ok(Ty::Num),
                TSLiteral::BooleanLiteral(_) => Ok(Ty::Bool),
                _ => self.fail(span, "This type is not supported yet"),
            },
            TSType::TSUnionType(u) => {
                let mut nil: Option<Nil> = None;
                let mut non_nil: Vec<&'a TSType<'a>> = Vec::new();
                for x in &u.types {
                    let n = match x { TSType::TSNullKeyword(_) => Some(Nil::Null), TSType::TSUndefinedKeyword(_) => Some(Nil::Undefined), _ => None };
                    if let Some(n) = n {
                        nil = Some(nil.map_or(n, |m| m.and(n)));
                    } else {
                        non_nil.push(x);
                    }
                }
                if let Some(union_ty) = self.try_discriminated_union(&non_nil, span)? {
                    return Ok(match nil { Some(n) => union_ty.opt(n), None => union_ty });
                }
                let mut found: Option<Ty> = None;
                for x in non_nil {
                    let mut t = self.ty(x)?;
                    // `Name | null` where the name says so already.
                    if let Ty::Opt(inside, n) = &t {
                        nil = Some(nil.map_or(*n, |m| m.and(*n)));
                        t = (**inside).clone();
                    }
                    if found.as_ref().map_or(false, |f| *f != t) {
                        return self.fail_hint(
                            span,
                            "A union of different types is not supported yet",
                            "Use a union of literals (such as \"all\" | \"done\") or a discriminated union of objects with a shared tag that is one literal in each of them (such as { type: \"add\"; value: number } | { type: \"reset\" })",
                        );
                    }
                    found = Some(t);
                }
                let Some(t) = found else { return self.fail(span, "This does not say what the value can be when it is not empty. Write something like string | null") };
                if nil.is_some() && (t.is_event() || t == Ty::Void) {
                    return self.fail(span, format!("{} cannot be combined with null or undefined", self.show(&t)));
                }
                // Drawing nothing is something that every element can do.
                Ok(match nil { Some(n) if t != Ty::Element => t.opt(n), _ => t })
            }
            TSType::TSFunctionType(f) => {
                if f.type_parameters.is_some() || f.params.rest.is_some() {
                    return self.fail(span, "Generics and ...rest in function types are not supported yet");
                }
                let mut params = Vec::new();
                for p in &f.params.items {
                    if p.optional {
                        return self.fail(p.span, "Optional parameters (?) in function types are not supported yet");
                    }
                    let Some(a) = &p.type_annotation else { return self.fail(p.span, "This parameter needs a type") };
                    params.push(self.annotation(a)?);
                }
                let ret = self.annotation(&f.return_type)?;
                Ok(Ty::func(params, ret))
            }
            TSType::TSTypeLiteral(l) => self.members(None, None, &l.members),
            // `Props & { size: number }`
            TSType::TSIntersectionType(x) => {
                let (mut fields, mut optional) = (Vec::<(String, Ty)>::new(), Vec::new());
                for part in &x.types {
                    let t = self.ty(part)?;
                    let id = self.whole_object(t, "&", part.span())?;
                    for (n, t) in self.objects[id].fields.clone() {
                        if fields.iter().any(|f| f.0 == n) {
                            return self.fail(part.span(), format!("Both sides of & have the field {n}, which is not supported yet"));
                        }
                        fields.push((n, t));
                    }
                    optional.extend(self.objects[id].optional.clone());
                }
                Ok(self.object_type(None, fields, optional))
            }
            TSType::TSTypeReference(r) => {
                let name = r.type_name.span().source_text(self.source()).to_string();
                // The element in ChangeEvent<HTMLInputElement> adds nothing here.
                if self.type_named(&name).is_none() {
                    let kinds = [Ev::Mouse, Ev::Change, Ev::Key, Ev::Focus, Ev::Form, Ev::Scroll];
                    if let Some(k) = kinds.into_iter().find(|k| name.trim_start_matches("React.") == k.name()) {
                        return Ok(Ty::Event(k));
                    }
                }
                let args: Vec<&'a TSType<'a>> = r.type_arguments.iter().flat_map(|a| a.params.iter()).collect();
                match (name.as_str(), &args[..]) {
                    ("Array" | "ReadonlyArray", [t]) => Ok(Ty::array(self.ty(t)?)),
                    ("Readonly", [t]) => self.ty(t),
                    ("NonNullable", [t]) => match self.ty(t)? {
                        Ty::Opt(inner, _) => Ok((*inner).clone()),
                        Ty::Nil(_) => self.fail(span, "NonNullable cannot be used on null or undefined alone"),
                        other => Ok(other),
                    },
                    ("Partial", [t]) => {
                        let base = self.ty(t)?;
                        let id = self.whole_object(base, "Partial", span)?;
                        let src = self.objects[id].fields.clone();
                        let fields: Vec<(String, Ty)> = src.iter().map(|(n, ft)| (n.clone(), ft.clone().opt(Nil::Undefined))).collect();
                        let optional: Vec<String> = src.iter().map(|(n, _)| n.clone()).collect();
                        Ok(self.object_type(None, fields, optional))
                    }
                    ("Required", [t]) => {
                        let base = self.ty(t)?;
                        let id = self.whole_object(base, "Required", span)?;
                        let src = self.objects[id].fields.clone();
                        let opt_names = self.objects[id].optional.clone();
                        let fields: Vec<(String, Ty)> = src.into_iter().map(|(n, ft)| {
                            let ft = if opt_names.contains(&n) {
                                match ft {
                                    Ty::Opt(inner, Nil::Undefined) => (*inner).clone(),
                                    Ty::Opt(inner, Nil::Both) => Ty::Opt(inner, Nil::Null),
                                    other => other,
                                }
                            } else {
                                ft
                            };
                            (n, ft)
                        }).collect();
                        Ok(self.object_type(None, fields, Vec::new()))
                    }
                    ("Pick", [t, k]) => {
                        let base = self.ty(t)?;
                        let id = self.whole_object(base, "Pick", span)?;
                        let Some(keys) = self.key_literals(k, 0)? else {
                            return self.fail_hint(k.span(), "Pick keys must be string literals", "Such as Pick<User, \"id\" | \"name\">");
                        };
                        let src = self.objects[id].fields.clone();
                        let opt_names = self.objects[id].optional.clone();
                        if let Some(key) = keys.iter().find(|k| !src.iter().any(|f| f.0 == **k)) {
                            return self.no_field(id, key, k.span());
                        }
                        let fields: Vec<(String, Ty)> = src.into_iter().filter(|(n, _)| keys.contains(n)).collect();
                        let optional: Vec<String> = opt_names.into_iter().filter(|n| keys.contains(n)).collect();
                        Ok(self.object_type(None, fields, optional))
                    }
                    ("Omit", [t, k]) => {
                        let base = self.ty(t)?;
                        let id = self.whole_object(base, "Omit", span)?;
                        let Some(keys) = self.key_literals(k, 0)? else {
                            return self.fail_hint(k.span(), "Omit keys must be string literals", "Such as Omit<User, \"password\">");
                        };
                        let src = self.objects[id].fields.clone();
                        let opt_names = self.objects[id].optional.clone();
                        let fields: Vec<(String, Ty)> = src.into_iter().filter(|(n, _)| !keys.contains(n)).collect();
                        let optional: Vec<String> = opt_names.into_iter().filter(|n| !keys.contains(n)).collect();
                        Ok(self.object_type(None, fields, optional))
                    }
                    ("Record", [k, v]) => {
                        let v_ty = self.ty(v)?;
                        if v_ty.is_event() || v_ty == Ty::Void {
                            return self.fail(v.span(), format!("{} cannot be kept in a Record", self.show(&v_ty)));
                        }
                        if let Some(keys) = self.key_literals(k, 0)? {
                            if let Some(bad) = keys.iter().find(|s| !plain_word(s)) {
                                return self.fail_hint(k.span(), format!("The key \"{bad}\" must be a plain word"), "Use Record<string, ...> for keys with other characters");
                            }
                            // JSON goes by the order of the fields in the type.
                            let fields: Vec<(String, Ty)> = Self::listed_order(keys.into_iter()).into_iter().map(|n| (n, v_ty.clone())).collect();
                            return Ok(self.object_type(None, fields, Vec::new()));
                        }
                        let k_ty = self.ty(k)?;
                        if k_ty == Ty::Str {
                            return Ok(Ty::Dict(Rc::new(v_ty)));
                        }
                        self.fail_hint(k.span(), format!("Record<{}, ...> is not supported yet", self.show(&k_ty)), "Use string or a union of string literals for Record keys, such as Record<string, number> or Record<\"a\" | \"b\", string>")
                    }
                    ("Set" | "ReadonlySet", [t]) => {
                        let k = self.ty(t)?;
                        if !matches!(k, Ty::Num | Ty::Str | Ty::Bool) {
                            return self.fail_hint(span, format!("Set<{}> is not supported yet", self.show(&k)), "Set values must be string, number or boolean");
                        }
                        Ok(Ty::Set(Rc::new(k)))
                    }
                    ("Map" | "ReadonlyMap", [k, v]) => {
                        let k = self.ty(k)?;
                        if !matches!(k, Ty::Num | Ty::Str | Ty::Bool) {
                            return self.fail_hint(span, format!("Map key {} is not supported yet", self.show(&k)), "Map keys must be string, number or boolean");
                        }
                        let v = self.ty(v)?;
                        if v.is_event() || v == Ty::Void {
                            return self.fail(span, format!("{} cannot be kept in a Map", self.show(&v)));
                        }
                        Ok(Ty::Map(Rc::new(k), Rc::new(v)))
                    }
                    ("Promise", [t]) => {
                        let t = self.ty(t)?;
                        if t.is_event() || matches!(t, Ty::Promise(_)) {
                            return self.fail(span, format!("A Promise of {} cannot be used", self.show(&t)));
                        }
                        Ok(Ty::Promise(Rc::new(t)))
                    }
                    ("RefObject" | "MutableRefObject" | "React.RefObject" | "React.MutableRefObject", [t]) => {
                        if self.is_element(t) { Ok(Ty::NodeRef) } else { Ok(Ty::Ref(Rc::new(self.ty(t)?))) }
                    }
                    ("Ref" | "React.Ref", [t]) => {
                        let inner = if self.is_element(t) { Ty::NodeRef } else { Ty::Ref(Rc::new(self.ty(t)?)) };
                        Ok(inner.opt(Nil::Both))
                    }
                    _ => {
                        if let Some(i) = self.type_named(&name) {
                            return self.named_type(i, span);
                        }
                        match name.trim_start_matches("React.") {
                            "ReactNode" | "JSX.Element" | "ReactElement" => Ok(Ty::Element),
                            "Date" => Ok(Ty::Date),
                            "Task" => Ok(Ty::Task),
                            "PickedFile" => Ok(Ty::File),
                            "PickedFolder" => Ok(Ty::Folder),
                            "CommandError" | "Error" => Ok(self.error_type()),
                            "FileInfo" => Ok(self.info_type()),
                            "Reply" => Ok(self.reply_type()),
                            "Header" => Ok(self.header_type()),
                            n => match self.type_of_ours(n) {
                                Some(t) => Ok(t),
                                None => self.fail(span, format!("Cannot find the type `{name}`")),
                            },
                        }
                    }
                }
            }
            TSType::TSAnyKeyword(_) | TSType::TSUnknownKeyword(_) => self.fail_hint(span, "any and unknown cannot be used", "Recur has to know the real type to turn it into Rust, such as number, string or { id: number }"),
            TSType::TSNullKeyword(_) | TSType::TSUndefinedKeyword(_) => self.fail_hint(span, "null and undefined must be combined with another type", "Such as string | null"),
            _ => self.fail(span, "This kind of type is not supported yet"),
        }
    }

    /// Fields of `{ ... }`. `slot` is the number reserved for a named type that may refer to itself.
    pub fn members(&mut self, name: Option<String>, slot: Option<usize>, members: &'a [TSSignature<'a>]) -> R<Ty> {
        let mut fields: Vec<(String, Ty)> = Vec::new();
        let mut optional = Vec::new();
        for m in members {
            let TSSignature::TSPropertySignature(p) = m else {
                return self.fail_hint(m.span(), "Only name: type can go here", "Write functions like onPick: (id: number) => void");
            };
            let Some(key) = key_name(&p.key) else { return self.fail(p.key.span(), "The name of a field must be a plain word") };
            if fields.iter().any(|f| f.0 == key) {
                return self.fail(p.span, format!("{key} is here twice"));
            }
            let Some(a) = &p.type_annotation else { return self.fail(p.span, format!("{key} needs a type")) };
            let mut t = self.annotation(a)?;
            if t.is_event() || t == Ty::Void {
                return self.fail(a.span, format!("{} cannot be kept in a field", self.show(&t)));
            }
            if p.optional {
                optional.push(key.clone());
                t = t.opt(Nil::Undefined);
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

    /// The names of the fields the way JavaScript lists them: those that look like numbers come first.
    pub fn listed_order(names: impl Iterator<Item = String>) -> Vec<String> {
        let mut v: Vec<String> = names.collect();
        v.sort_by_key(|n| n.parse::<u32>().ok().filter(|i| *i < u32::MAX && i.to_string() == *n).map_or((1, 0), |i| (0, i)));
        v
    }

    /// Remembers a place that makes an object of type `i` with its fields in another order than the type,
    /// or with more of them. It is only wrong if something lists them, which `check_order` knows.
    pub fn note_order(&mut self, i: usize, written: impl Iterator<Item = String>, span: Span) {
        let written = Self::listed_order(written);
        let ours = Self::listed_order(self.objects[i].fields.iter().map(|f| f.0.clone()).filter(|n| written.contains(n)));
        if written != ours {
            self.reordered.push((i, self.module, span));
        }
    }

    /// `Object.keys` goes by the type, so every object of that type must be written that way.
    pub fn check_order(&mut self) {
        let mut wrong = std::mem::take(&mut self.reordered);
        wrong.retain(|w| self.listed.contains(&w.0));
        wrong.dedup();
        for (i, module, span) in wrong {
            self.module = module;
            let order = Self::listed_order(self.objects[i].fields.iter().map(|f| f.0.clone())).join(", ");
            let of = self.show(&Ty::Object(i));
            self.report(span, format!("The fields of {of} are listed, as with Object.keys, and JavaScript would list the fields of this one differently"), Some(format!("Give it these fields in this order: {order}. In the type, put fields that are added later last")));
        }
    }

    /// Remembers a place that may put `undefined` into an optional field, where it looks like one that was left out.
    /// That is only wrong where it matters which it is, as in `{ ...a, ...b }`, which `check_patches` knows.
    pub fn note_blank(&mut self, i: usize, field: &str, t: &Ty, span: Span) {
        if t.may_be_undefined() && self.objects[i].optional.iter().any(|n| n == field) {
            self.blank.push((i, field.into(), self.module, span));
        }
    }
    pub fn check_patches(&mut self) {
        // What is turned into one of these counts too.
        let mut n = 0;
        while let Some((to, field)) = self.patches.get(n).cloned() {
            let more = self.turned.iter().filter(|t| t.1 == to).map(|t| (t.0, field.clone())).filter(|p| !self.patches.contains(p)).collect::<Vec<_>>();
            self.patches.extend(more);
            n += 1;
        }
        let mut wrong = std::mem::take(&mut self.blank);
        wrong.retain(|w| self.patches.iter().any(|p| p.0 == w.0 && p.1 == w.1));
        wrong.dedup();
        for (_, field, module, span) in wrong {
            self.module = module;
            self.report(span, format!("{field} may be undefined here, and later this object is spread over another one with ... or its fields are listed. Recur cannot tell there whether {field} was left out"), Some(format!("Leave {field} out when it has no value, or write the fields one by one there")));
        }
    }
    /// Refuses an optional field that can be `null` where it matters whether it was left out.
    pub fn told_apart(&mut self, field: &str, t: &Ty, span: Span) -> R<()> {
        match t {
            Ty::Opt(_, Nil::Both) => self.fail_hint(span, format!("{field} can be left out or null, and Recur cannot tell here which it is"), "Take ? or | null away from it in the type, or write the fields one by one"),
            _ => Ok(()),
        }
    }

    /// Checks whether a list of non-nullish union branches forms a discriminated union of objects.
    /// Returns `Ok(Some(Ty::Object(idx)))` if so, `Ok(None)` if not an object union or no shared tag literal.
    fn try_discriminated_union(&mut self, branches: &[&'a TSType<'a>], span: Span) -> R<Option<Ty>> {
        if branches.len() < 2 {
            return Ok(None);
        }
        let mut expanded: Vec<(usize, &'a [TSSignature<'a>])> = Vec::new();
        for b in branches {
            if !self.union_branch_members(b, self.module, 0, &mut expanded) {
                return Ok(None);
            }
        }
        if expanded.len() < 2 {
            return Ok(None);
        }
        // Parse every branch's properties and tag literal candidates.
        struct BranchField {
            name: String,
            ty: Ty,
            null: bool,
            optional: bool,
            tag: Option<TagLit>,
            span: Span,
        }
        let mut parsed: Vec<Vec<BranchField>> = Vec::with_capacity(expanded.len());
        let saved_mod = self.module;
        for (b_mod, members) in expanded {
            self.module = b_mod;
            let mut bfields: Vec<BranchField> = Vec::new();
            for m in members {
                let TSSignature::TSPropertySignature(p) = m else {
                    self.module = saved_mod;
                    return Ok(None);
                };
                let Some(key) = key_name(&p.key) else {
                    self.module = saved_mod;
                    return Ok(None);
                };
                let Some(a) = &p.type_annotation else {
                    self.module = saved_mod;
                    return Ok(None);
                };
                let tag = if p.optional { None } else { extract_tag_lit(&a.type_annotation) };
                let t = match self.annotation(a) {
                    Ok(t) => t,
                    Err(()) => {
                        self.module = saved_mod;
                        return Err(());
                    }
                };
                if t.is_event() || t == Ty::Void {
                    self.module = saved_mod;
                    return self.fail(a.span, format!("{} cannot be kept in a field", self.show(&t)));
                }
                if bfields.iter().any(|f| f.name == key) {
                    self.module = saved_mod;
                    return self.fail(p.span, format!("{key} is here twice"));
                }
                let nil = match &t { Ty::Opt(_, n) => Some(*n), _ => None };
                let null = nil.is_some_and(|n| n != Nil::Undefined);
                let ty = match t { Ty::Opt(t, _) => (*t).clone(), t => t };
                bfields.push(BranchField { name: key, ty, null, optional: p.optional || nil.is_some_and(|n| n != Nil::Null), tag, span: p.span });
            }
            parsed.push(bfields);
        }
        self.module = saved_mod;

        // Find the first field present as a distinct same-kind literal in every branch.
        let mut chosen: Option<(String, Vec<TagLit>)> = None;
        for cand in &parsed[0] {
            let Some(first_tag) = &cand.tag else { continue };
            let mut tags = Vec::with_capacity(parsed.len());
            let mut ok = true;
            for branch in &parsed {
                let Some(f) = branch.iter().find(|f| f.name == cand.name) else { ok = false; break };
                let Some(t) = &f.tag else { ok = false; break };
                if t.ty() != first_tag.ty() || tags.contains(t) {
                    ok = false;
                    break;
                }
                tags.push(t.clone());
            }
            if ok {
                chosen = Some((cand.name.clone(), tags));
                break;
            }
        }
        let Some((tag_field, tags)) = chosen else {
            return Ok(None);
        };

        // Merge fields across all variants.
        let mut field_order: Vec<String> = Vec::new();
        for branch in &parsed {
            for f in branch {
                if !field_order.contains(&f.name) {
                    field_order.push(f.name.clone());
                }
            }
        }

        let mut merged_fields: Vec<(String, Ty)> = Vec::with_capacity(field_order.len());
        let mut merged_optional: Vec<String> = Vec::new();
        let mut nulls: Vec<String> = Vec::new();
        for fname in &field_order {
            let mut base_ty: Option<Ty> = None;
            let mut count = 0usize;
            let mut any_opt = false;
            for branch in &parsed {
                if let Some(f) = branch.iter().find(|f| &f.name == fname) {
                    count += 1;
                    any_opt |= f.optional;
                    let ft = if f.null { f.ty.clone().opt(Nil::Null) } else { f.ty.clone() };
                    if let Some(prev) = &base_ty {
                        if *prev != ft {
                            return self.fail_hint(
                                f.span,
                                format!("Field {fname} has different types ({} and {}) in this discriminated union", self.show(prev), self.show(&ft)),
                                "Give fields with different types different names across variants",
                            );
                        }
                    } else {
                        base_ty = Some(ft);
                    }
                }
            }
            let Some(bt) = base_ty else {
                return self.fail(span, format!("Cannot determine type of field {fname}"));
            };
            if matches!(bt, Ty::Opt(..)) {
                nulls.push(fname.clone());
            }
            if count == parsed.len() && !any_opt {
                merged_fields.push((fname.clone(), bt));
            } else {
                merged_optional.push(fname.clone());
                merged_fields.push((fname.clone(), bt.opt(Nil::Undefined)));
            }
        }

        let variants: Vec<VariantInfo> = parsed
            .iter()
            .zip(tags)
            .map(|(branch, tag)| {
                let mut required = Vec::new();
                let mut optional = Vec::new();
                for f in branch {
                    if f.name == tag_field {
                        continue;
                    }
                    if f.optional {
                        optional.push(f.name.clone());
                    } else {
                        required.push(f.name.clone());
                    }
                }
                VariantInfo { tag, required, optional }
            })
            .collect();

        let info = UnionInfo { tag_field, variants, nulls };
        Ok(Some(self.union_object_type(None, merged_fields, merged_optional, info)))
    }

    /// Makes a value of one type usable as another, or reports why it cannot be.
    pub fn coerce(&mut self, code: String, from: &Ty, to: &Ty, span: Span) -> R<String> {
        if from == to {
            return Ok(code);
        }
        match (from, to) {
            (Ty::Spot, Ty::Bool) => return Ok(format!("{code}.is_there()")),
            (Ty::EmptyArray, Ty::Array(t)) => return Ok(format!("Rc::new(Vec::<{}>::new())", self.rust(t))),
            (Ty::Nil(_), Ty::Element) => return Ok("Rc::new(|_: &mut Cx| {}) as Element".into()),
            (Ty::Opt(t, _), Ty::Element) if **t == Ty::Element => return Ok(format!("(match {code} {{ Some(v) => v, None => Rc::new(|_: &mut Cx| {{}}) as Element }})")),
            (Ty::Str | Ty::Num, Ty::Element) => {
                let text = match from { Ty::Num => format!("Str::from(num({code}))"), _ => code };
                let site = self.next();
                return Ok(format!("{{ let t: Str = {text}; Rc::new(move |cx: &mut Cx| {{ let v = t.clone(); cx.text({site}, v); }}) as Element }}"));
            }
            (Ty::Opt(t, _), Ty::Element) if matches!(**t, Ty::Str | Ty::Num) => {
                let some = self.coerce("v".into(), t, to, span)?;
                return Ok(format!("(match {code} {{ Some(v) => {some}, None => Rc::new(|_: &mut Cx| {{}}) as Element }})"));
            }
            (Ty::Nil(n), Ty::Opt(t, m)) if n.within(*m) => return Ok(self.nothing(t)),
            (Ty::Opt(a, n), Ty::Opt(b, m)) if n.within(*m) => {
                if a == b {
                    return Ok(code);
                }
                let inside = self.coerce("v".into(), a, b, span)?;
                return Ok(format!("(match {code} {{ Some(v) => Some({inside}), None => {} }})", self.nothing(b)));
            }
            (Ty::Nil(_) | Ty::Opt(..), Ty::Opt(..)) => {}
            (_, Ty::Opt(t, _)) => return Ok(format!("Some({})", self.coerce(code, from, t, span)?)),
            (Ty::Setter(t), Ty::Func(f)) if f.ret == Ty::Void && f.params.len() == 1 && takes(t, &f.params[0]).is_some() => {
                let (rp, rf, v) = (self.rust(&f.params[0]), self.rust(to), takes(t, &f.params[0]).unwrap()("v"));
                return Ok(format!("{{ let s = {code}; let f: {rf} = Rc::new(move |st: &mut Store, v: {rp}| st.set(s, {v})); f }}"));
            }
            (Ty::Dispatch(_, a), Ty::Func(f)) if f.ret == Ty::Void && f.params == [(**a).clone()] => {
                let (ra, rf) = (self.rust(a), self.rust(to));
                return Ok(format!("{{ let d = {code}; let f: {rf} = Rc::new(move |st: &mut Store, a: {ra}| st.dispatch(d, a)); f }}"));
            }
            (Ty::Func(a), Ty::Func(b)) if a.params.len() <= b.params.len() && a.params.iter().zip(&b.params).all(|(a, b)| takes(a, b).is_some()) && (a.ret == b.ret || b.ret == Ty::Void) => {
                let rt = self.rust(to);
                let params: String = b.params.iter().enumerate().map(|(i, p)| format!(", a{i}: {}", self.rust(p))).collect();
                let args: String = a.params.iter().zip(&b.params).enumerate().map(|(i, (p, q))| format!(", {}", takes(p, q).unwrap()(&format!("a{i}")))).collect();
                let end = if b.ret == Ty::Void { ";" } else { "" };
                return Ok(format!("{{ let g = {code}; let f: {rt} = Rc::new(move |st: &mut Store{params}| {{ g(st{args}){end} }}); f }}"));
            }
            // Lists whose objects only differ in what they can leave out, and texts among elements.
            (Ty::Array(a), Ty::Array(b)) if matches!((&**a, &**b), (Ty::Object(_), Ty::Object(_))) || b.is_drawn() => {
                let one = self.coerce("v.clone()".into(), a, b, span)?;
                return Ok(format!("Rc::new({code}.iter().map(|v| {one}).collect::<Vec<{}>>())", self.rust(b)));
            }
            (Ty::Object(a), Ty::Object(b)) => {
                let want = self.objects[*b].fields.clone();
                let have = self.objects[*a].fields.clone();
                let left = self.kinds_left(*a, span);
                if let Some(info) = self.objects[*b].union.clone() {
                    if let Some(from_info) = self.objects[*a].union.clone() {
                        let subset = from_info.tag_field == info.tag_field
                            && left.iter().all(|fv| {
                                info.variants.iter().any(|tv| {
                                    tv.tag == fv.tag
                                        && tv.required.iter().all(|req| fv.required.contains(req))
                                        && fv.required.iter().all(|f| tv.required.contains(f) || tv.optional.contains(f))
                                        && fv.optional.iter().all(|f| tv.required.contains(f) || tv.optional.contains(f))
                                })
                            });
                        if !subset {
                            return self.fail(span, format!("{} does not match {}", self.show(from), self.show(to)));
                        }
                    } else {
                        let has_tag = have.iter().any(|(n, _)| n == &info.tag_field);
                        let matches_variant = has_tag
                            && info.variants.iter().any(|v| {
                                v.required.iter().all(|req| have.iter().any(|(n, t)| n == req && !t.may_be_undefined()))
                                    && have.iter().all(|(n, _)| n == &info.tag_field || v.required.contains(n) || v.optional.contains(n))
                            });
                        if !matches_variant {
                            return self.fail(span, format!("This object does not match any variant of {}", self.show(to)));
                        }
                    }
                }
                self.note_order(*b, have.iter().map(|f| f.0.clone()), span);
                self.turned.push((*a, *b));
                let mut out = Vec::new();
                for (n, t) in &want {
                    let Some((read, h)) = self.field_of("o", *a, n, &left) else {
                        if let (Ty::Opt(t, _), true) = (t, self.objects[*b].optional.contains(n)) {
                            out.push(format!("f_{}: {}", ident(n), self.nothing(t)));
                            continue;
                        }
                        return self.fail(span, format!("This value is missing the field {n}, which {} needs", self.show(to)));
                    };
                    if !self.objects[*a].optional.contains(n) {
                        self.note_blank(*b, n, &h, span);
                    }
                    if let (false, false, Ty::Opt(_, Nil::Undefined | Nil::Both)) = (left.is_empty(), matches!(t, Ty::Opt(..)), &h) {
                        let check = self.only_if("value", *a, n, &left);
                        self.report(span, format!("This is {}, which may not have the {n} that {} needs", self.show(from), self.show(to)), check);
                        return Err(());
                    }
                    out.push(format!("f_{}: {}", ident(n), self.coerce(read, &h, t, span)?));
                }
                return Ok(format!("{{ let o = {code}; {} }}", self.make(*b, &out.join(", "))));
            }
            (Ty::Object(a), Ty::Dict(v)) => {
                self.listed.push(*a);
                let mut sets = String::new();
                for (n, h) in self.objects[*a].fields.clone() {
                    let (key, read) = (literal(&n), format!("o.f_{}.clone()", ident(&n)));
                    if let (Ty::Opt(inner, _), true) = (&h, self.objects[*a].optional.contains(&n)) {
                        self.told_apart(&n, &h, span)?;
                        self.patches.push((*a, n));
                        let val = self.coerce("v".into(), inner, v, span)?;
                        sets += &format!("match {read} {{ Some(v) => {{ let _ = m.set({key}, {val}); }}, None => {{}} }} ");
                    } else {
                        let val = self.coerce(read, &h, v, span)?;
                        sets += &format!("let _ = m.set({key}, {val}); ");
                    }
                }
                return Ok(format!("{{ let o = {code}; let m = JsMap::<Str, {}>::new(); {sets}m.as_record() }}", self.rust(v)));
            }
            _ => {}
        }
        if let (Ty::Opt(..), false) = (from, matches!(to, Ty::Opt(..))) {
            return self.perhaps_nothing(span, from);
        }
        let (f, t) = (self.show(from), self.show(to));
        let hint = match (from, to) {
            (Ty::Nil(Nil::Undefined) | Ty::Opt(_, Nil::Undefined | Nil::Both), Ty::Opt(_, Nil::Null)) => Some("Use null instead of undefined, such as value ?? null"),
            (Ty::Nil(Nil::Null) | Ty::Opt(_, Nil::Null | Nil::Both), Ty::Opt(_, Nil::Undefined)) => Some("Use undefined instead of null, such as value ?? undefined"),
            (Ty::Nil(Nil::Null), _) => Some("If it can be empty, add | null to the type, such as string | null"),
            (Ty::Nil(_), _) => Some("If it can be empty, add | undefined to the type, or ? after the name of the field"),
            (Ty::Num, Ty::Str) => Some("Convert it with String(...)"),
            (Ty::Date, Ty::Num) => Some("Use date.getTime(), which is a number of milliseconds"),
            (Ty::Str | Ty::Num, Ty::Date) => Some("Make one with new Date(...)"),
            (Ty::Num | Ty::Str, Ty::Bool) => Some("Write the condition out, such as n > 0 or text !== \"\""),
            (Ty::Promise(t), x) if **t == *x => Some("Add await before this call, in an async function"),
            (x, Ty::Promise(t)) if **t == *x => Some("Add async before the function that returns this value"),
            (Ty::Void, Ty::Func(_)) => Some("This calls the function right away. To run it on a click, wrap it in () => ..."),
            _ => None,
        };
        self.report(span, format!("This must be {t}, but it is {f}"), hint.map(String::from));
        Err(())
    }

    /// `null` for a value that could have been a `t`.
    pub fn nothing(&self, t: &Ty) -> String {
        format!("Option::<{}>::None", self.rust(t))
    }
    pub fn perhaps_nothing<T>(&mut self, span: Span, t: &Ty) -> R<T> {
        let Ty::Opt(_, n) = t else { unreachable!() };
        let test = match n { Nil::Null => "!== null", Nil::Undefined => "!== undefined", Nil::Both => "!= null" };
        let s = self.show(t);
        let hint = self.only_some.get(&self.at(span)).cloned().unwrap_or_else(|| format!("Check it first with if (value {test}), give another value with value ?? ..., or use value?.name. If you already check it and still see this, keep the value in a const before the check"));
        self.fail_hint(span, format!("This is {s}, so it may have no value"), hint)
    }

    // ---- unions ----

    /// A place in the app, to look up what is known of it.
    pub fn at(&self, s: Span) -> (usize, u32, u32) {
        (self.module, s.start, s.end)
    }
    /// The variants that a value of type `i`, read at `span`, can still be there. None for what is not a union.
    pub fn kinds_left(&self, i: usize, span: Span) -> Vec<VariantInfo> {
        let left = self.kinds.get(&self.at(span));
        self.objects[i].union.iter().flat_map(|u| &u.variants).filter(|v| left.is_none_or(|l| l.contains(&v.tag))).cloned().collect()
    }
    /// Code and type of a field of `o`, a value of type `i` that is one of the variants in `left`.
    pub fn field_of(&self, o: &str, i: usize, n: &str, left: &[VariantInfo]) -> Option<(String, Ty)> {
        let t = self.objects[i].fields.iter().find(|f| f.0 == n)?.1.clone();
        let code = format!("{o}.f_{}.clone()", ident(n));
        let sure = !left.is_empty() && left.iter().all(|v| v.required.iter().any(|r| r == n));
        Some(match (t, &self.objects[i].union) {
            (Ty::Opt(t, _), Some(u)) if sure && u.nulls.iter().any(|x| x == n) => (code, Ty::Opt(t, Nil::Null)),
            (Ty::Opt(t, _), Some(_)) if sure => (format!("known({code})"), (*t).clone()),
            (t, _) => (code, t),
        })
    }
    /// What can be put into a field of `i`, if that makes one of the variants in `left` of a union: a field that they
    /// must have cannot be `undefined`, even if other variants do not have it.
    pub fn wanted(&self, i: usize, n: &str, left: &[VariantInfo]) -> Option<Ty> {
        self.field_of("", i, n, left).map(|f| f.1)
    }
    /// How to find out that the union `o` has this field, if only some of the variants in `left` do.
    pub fn only_if(&self, o: &str, i: usize, n: &str, left: &[VariantInfo]) -> Option<String> {
        let u = self.objects[i].union.as_ref()?;
        let tags: Vec<String> = left.iter().filter(|v| v.required.iter().any(|r| r == n)).map(|v| format!("{o}.{} === {}", u.tag_field, v.tag.show())).collect();
        (!tags.is_empty() && tags.len() < left.len()).then(|| format!("Check first which one it is, such as if ({}). If you already do, keep the value in a const before the check", tags.join(" || ")))
    }
    /// Code for whether the object `o` of type `i` has an optional field, as `Object.keys` sees it.
    pub fn has_field(&self, i: usize, n: &str) -> String {
        let there = format!("o.f_{}.is_some()", ident(n));
        match &self.objects[i].union {
            Some(u) if u.nulls.iter().any(|x| x == n) => format!("({there} || {})", u.needs(&format!("o.f_{}", ident(&u.tag_field)), n)),
            _ => there,
        }
    }

    /// Whether a type holds itself, so that it needs a place of its own.
    pub fn holds_itself(&self, i: usize) -> bool {
        fn within(c: &Compiler, t: &Ty, i: usize, seen: &mut Vec<usize>) -> bool {
            match t {
                Ty::Opt(t, _) => within(c, t, i, seen),
                Ty::Object(j) if *j == i => true,
                Ty::Object(j) if !seen.contains(j) => {
                    seen.push(*j);
                    c.objects[*j].fields.iter().any(|f| within(c, &f.1, i, seen))
                }
                _ => false,
            }
        }
        self.objects[i].fields.iter().any(|f| within(self, &f.1, i, &mut Vec::new()))
    }
    /// Code that makes an object. `fields` is what stands between the braces.
    pub fn make(&self, i: usize, fields: &str) -> String {
        if self.holds_itself(i) { format!("T{i}(Rc::new(T{i}In {{ {fields} }}))") } else { format!("T{i} {{ {fields} }}") }
    }

    /// Code for one entry of a dependency list. `code` owns the value.
    pub fn dep(&self, code: &str, t: &Ty) -> String {
        match t {
            Ty::Num => format!("Dep::num({code})"),
            Ty::Str => format!("Dep::text({code})"),
            Ty::Bool => format!("Dep::bool({code})"),
            Ty::Setter(_) => format!("Dep::setter({code})"),
            Ty::Dispatch(..) => format!("Dep::dispatch({code})"),
            Ty::Task => format!("Dep::num({code}.0 as f64)"),
            Ty::File | Ty::Folder => format!("Dep::num({code}.number())"),
            // It is the same one for as long as the component is there.
            Ty::Ref(_) | Ty::NodeRef => "Dep::bool(true)".into(),
            Ty::Set(_) | Ty::Map(..) | Ty::Dict(_) | Ty::Date => format!("{code}.dep()"),
            // One that can hold itself is the same as long as it is the same one, as in React.
            Ty::Object(i) if self.holds_itself(*i) => format!("Dep::held({code}.0)"),
            Ty::Object(i) => {
                let f: Vec<String> = self.objects[*i].fields.iter().map(|(n, t)| self.dep(&format!("o.f_{}.clone()", ident(n)), t)).collect();
                format!("{{ let o = {code}; Dep::Fields(vec![{}]) }}", f.join(", "))
            }
            Ty::Opt(t, _) => format!("(match {code} {{ Some(v) => Dep::Fields(vec![{}]), None => Dep::Fields(Vec::new()) }})", self.dep("v", t)),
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
            s += &if self.holds_itself(i) {
                format!(
                    "#[derive(Clone)]\npub struct T{i}In {{{f} }}\n#[derive(Clone)]\npub struct T{i}(Rc<T{i}In>);\n\
                     impl std::ops::Deref for T{i} {{ type Target = T{i}In; fn deref(&self) -> &T{i}In {{ &self.0 }} }}\n\
                     impl std::ops::DerefMut for T{i} {{ fn deref_mut(&mut self) -> &mut T{i}In {{ Rc::make_mut(&mut self.0) }} }}\n"
                )
            } else {
                format!("#[derive(Clone)]\npub struct T{i} {{{f} }}\n")
            };
        }
        s
    }
}
