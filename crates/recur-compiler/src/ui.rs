//! Files, names, functions and statements.
use crate::css::Css;
use crate::diag::{closest, Diag, Level};
use crate::flow::{Around, Fact};
use crate::types::{ident, key_name, Nil, ObjTy, TagLit, Ty};
use oxc_allocator::Allocator;
use oxc_ast::ast::*;
use oxc_parser::Parser;
use oxc_span::{GetSpan, SourceType, Span};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

/// The error itself is already in `diags`.
pub type R<T> = Result<T, ()>;

/// A function, whichever way it was written.
#[derive(Clone, Copy)]
pub struct FnLike<'a> {
    pub params: &'a FormalParameters<'a>,
    pub ret: Option<&'a TSTypeAnnotation<'a>>,
    pub body: Body<'a>,
    pub span: Span,
    pub is_async: bool,
}
#[derive(Clone, Copy)]
pub enum Body<'a> {
    Block(&'a [Statement<'a>]),
    Expr(&'a Expression<'a>),
}

#[derive(Clone, Debug)]
pub enum EnumVal {
    Num(f64),
    Str(String),
}

#[derive(Clone)]
pub struct EnumInfo {
    pub ty: Ty,
    pub members: Vec<(String, EnumVal)>,
}

#[derive(Clone, Copy)]
enum Item<'a> {
    Func(FnLike<'a>),
    Const(&'a Expression<'a>, Option<&'a TSTypeAnnotation<'a>>),
    /// An imported picture, by its number.
    Picture(usize),
    /// An imported `.svg` file, by its number.
    Drawn(usize),
    /// `command<In, Out, Event>("name")`
    Command(&'a CallExpression<'a>),
    Enum(&'a TSEnumDeclaration<'a>),
    /// `createContext<T>(defaultValue)`
    Context(&'a CallExpression<'a>),
}

/// A picture file that goes into the app.
pub struct PictureFile {
    pub path: PathBuf,
    /// What `src` holds at run time.
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub turn: u8,
}

/// A `.svg` file whose shapes go into the app.
pub struct DrawnFile {
    pub path: PathBuf,
    /// What `src` holds at run time.
    pub name: String,
    /// Which of the drawings it became.
    pub drawing: usize,
}

#[derive(Clone)]
pub struct Param {
    pub name: String,
    /// `Opt` when it may be left out.
    pub ty: Ty,
    pub optional: bool,
}

/// What callers need to know about a top-level item.
#[derive(Clone)]
pub enum Sig {
    /// `union` is the type of its props if that is a union.
    Component { rust: String, props: Vec<Param>, union: Option<usize> },
    /// A custom hook (`useXxx`) that takes `cx: &mut Cx` and may call hooks.
    Hook { rust: String, params: Vec<Param>, ret: Ty },
    Func { rust: String, params: Vec<Param>, ret: Ty },
    Const { rust: String, ty: Ty },
    /// `createContext<T>(defaultValue)` with unique context id and default-value function.
    Context { id: u32, rust: String, ty: Ty },
    /// A native command, by its number.
    Command(usize),
    Enum(EnumInfo),
}

struct Global<'a> {
    module: usize,
    name: String,
    span: Span,
    item: Item<'a>,
    busy: bool,
    sig: Option<R<Sig>>,
}

enum TypeItem<'a> {
    Alias(&'a TSType<'a>),
    Interface(&'a TSInterfaceDeclaration<'a>),
    Enum(&'a TSEnumDeclaration<'a>),
}
struct NamedType<'a> {
    module: usize,
    name: String,
    item: TypeItem<'a>,
    busy: bool,
    done: Option<R<Ty>>,
    slot: Option<usize>,
}

#[derive(Default)]
struct Module<'a> {
    path: PathBuf,
    source: &'a str,
    values: HashMap<String, usize>,
    types: HashMap<String, usize>,
    /// Exported name to the name inside the file.
    exports: HashMap<String, String>,
    /// Local names for `useState`, `loadData` and everything else that comes from "recur".
    hooks: BTreeMap<String, &'static str>,
    loading: bool,
    /// Index into `Compiler::packages` if this module belongs to a local package.
    package: Option<usize>,
}

#[derive(Clone)]
pub struct Local {
    pub rust: String,
    pub ty: Ty,
    pub depth: usize,
    /// Made with `let`: kept in a `Ref`, so that every function that uses it sees it change.
    /// shortcut: also when nothing changes it, look for changes first if loops prove too slow
    pub cell: bool,
    /// `let x: T;` without a value.
    pub late: bool,
    /// Made anew each time the component draws.
    pub drawn: bool,
    /// `Frame::deep` where it was made.
    pub deep: usize,
    /// What it is, if that is written out: it can be the tag of a union.
    pub tag: Option<TagLit>,
}

pub enum Ret {
    /// Component: `return <jsx>` draws and leaves.
    Render,
    Want(Ty),
    Infer(Option<Ty>),
    /// Body of `useEffect`, which may return a function.
    Cleanup,
}

/// Everything that belongs to the function being compiled.
pub struct Frame {
    pub scopes: Vec<BTreeMap<String, Local>>,
    /// One entry per closure we are inside; collects what each must own.
    pub captures: Vec<BTreeMap<String, Ty>>,
    /// How to reach the state store from here.
    pub st: &'static str,
    pub ret: Ret,
    pub hooks: u32,
    /// Set while the code runs as part of drawing, where state must not change.
    pub drawing: bool,
    /// Set while compiling the top-level body of a custom hook (`useXxx`).
    pub in_hook: bool,
    /// Non-zero inside conditional expressions (`? :`, RHS of `&&`/`||`/`??`) where hooks are forbidden.
    pub conditional: u32,
    pub after_return: bool,
    pub facts: Vec<Fact>,
    /// Everything that changed so far, by its path.
    pub killed: Vec<String>,
    /// What functions made in here change, by its path.
    pub shared: Vec<String>,
    /// How many functions that may run later we are inside.
    pub deep: usize,
    /// How many times this has waited.
    pub waits: usize,
    /// Loops and `switch` around this place.
    pub loops: Vec<Around>,
    /// Set inside of an `async` function.
    pub task: Option<crate::later::Task>,
}

pub struct Compiler<'a> {
    arena: &'a Allocator,
    modules: Vec<Module<'a>>,
    pub(crate) module: usize,
    globals: Vec<Global<'a>>,
    types: Vec<NamedType<'a>>,
    pub(crate) objects: Vec<ObjTy>,
    /// Objects whose fields JavaScript would list in another order than their type: the type, the file and the place.
    pub(crate) reordered: Vec<(usize, usize, Span)>,
    /// The types that `Object.keys` or `Object.values` is used on.
    pub(crate) listed: Vec<usize>,
    /// Places that may put `undefined` into an optional field: the type, the field, the file and the place.
    pub(crate) blank: Vec<(usize, String, usize, Span)>,
    /// Types made into other types, and optional fields that must tell whether they were left out.
    pub(crate) turned: Vec<(usize, usize)>,
    pub(crate) patches: Vec<(usize, String)>,
    pub(crate) frame: Frame,
    out: String,
    pub(crate) counter: u32,
    pub css: Css,
    pub class_names: Vec<String>,
    /// The class names of all elements. None once one of them can be anything.
    pub(crate) worn: Option<BTreeSet<String>>,
    pub diags: Vec<Diag>,
    css_files: Vec<PathBuf>,
    /// CSS of the app itself, until everything is loaded.
    own_css: Vec<(PathBuf, String)>,
    pub pictures: Vec<PictureFile>,
    /// Shapes of every `<svg>`, as Rust, each once.
    pub drawings: Vec<String>,
    /// Some `style` sets `opacity`.
    pub see_through: bool,
    pub drawn: Vec<DrawnFile>,
    /// Most memory pictures may use, in bytes, and the folder of the app.
    pub image_memory: usize,
    pub root: PathBuf,
    pub packages: Vec<crate::packages::Package>,
    pub native: crate::native::Native,
    /// Values that `?.` has looked at, by where they are written.
    pub given: Vec<(Span, String)>,
    /// Whether the `async` function read last can fail, and all that can.
    /// Something in the app closes its window.
    pub closes: bool,
    pub risky: bool,
    pub failing: std::collections::HashSet<String>,
    /// By place: which tags a union that was read there can still have.
    pub(crate) kinds: HashMap<(usize, u32, u32), Vec<TagLit>>,
    /// By place: how to check for a field that only some variants of a union have.
    pub(crate) only_some: HashMap<(usize, u32, u32), String>,
    /// By place: whether a `switch` has a case for every variant of a union.
    pub(crate) covered: HashMap<(usize, u32, u32), bool>,
    /// Where functions of the app are called.
    pub(crate) ran: std::collections::BTreeSet<(usize, u32, u32)>,
}

impl Frame {
    fn new(ret: Ret) -> Frame {
        let render = matches!(ret, Ret::Render);
        Frame { scopes: vec![BTreeMap::new()], captures: Vec::new(), st: if render { "cx.store" } else { "st" }, ret, hooks: 0, drawing: render, in_hook: false, conditional: 0, after_return: false, facts: Vec::new(), killed: Vec::new(), shared: Vec::new(), deep: 0, waits: 0, loops: Vec::new(), task: None }
    }
}

impl<'a> Compiler<'a> {
    pub fn new(arena: &'a Allocator) -> Self {
        Compiler {
            arena, modules: Vec::new(), module: 0, globals: Vec::new(), types: Vec::new(), objects: Vec::new(), reordered: Vec::new(), listed: Vec::new(), blank: Vec::new(), turned: Vec::new(), patches: Vec::new(), frame: Frame::new(Ret::Infer(None)),
            out: String::new(), counter: 0, css: Css::default(), class_names: Vec::new(), worn: Some(BTreeSet::new()), diags: Vec::new(),
            css_files: Vec::new(), own_css: Vec::new(), pictures: Vec::new(), drawings: Vec::new(), see_through: false, drawn: Vec::new(), image_memory: 0, root: PathBuf::new(), packages: Vec::new(), native: Default::default(), closes: false, given: Vec::new(), risky: false, failing: Default::default(), kinds: Default::default(), only_some: Default::default(), covered: Default::default(), ran: Default::default(),
        }
    }

    pub fn files(&self) -> Vec<PathBuf> {
        self.modules.iter().map(|m| m.path.clone()).chain(self.css_files.iter().cloned()).chain(self.css.fonts.iter().map(|f| f.path.clone())).chain(self.pictures.iter().map(|p| p.path.clone())).chain(self.drawn.iter().map(|p| p.path.clone())).filter(|p| p.is_absolute()).collect()
    }

    pub(crate) fn current_package(&self) -> Option<usize> {
        self.modules.get(self.module).and_then(|m| m.package)
    }

    // ---- messages ----

    pub fn source(&self) -> &'a str {
        self.modules[self.module].source
    }
    pub fn report(&mut self, span: Span, message: impl Into<String>, hint: Option<String>) {
        let file = self.modules[self.module].path.clone();
        self.diags.push(Diag { level: Level::Error, file, span: (span.start as usize, span.end as usize), message: message.into(), hint });
    }
    pub fn warn(&mut self, span: Span, message: impl Into<String>, hint: Option<&str>) {
        self.report(span, message, hint.map(String::from));
        self.diags.last_mut().unwrap().level = Level::Warning;
    }
    pub fn fail<T>(&mut self, span: Span, message: impl Into<String>) -> R<T> {
        self.report(span, message, None);
        Err(())
    }
    pub fn fail_hint<T>(&mut self, span: Span, message: impl Into<String>, hint: impl Into<String>) -> R<T> {
        self.report(span, message, Some(hint.into()));
        Err(())
    }

    pub fn next(&mut self) -> u32 {
        self.counter += 1;
        self.counter
    }

    // ---- files ----

    pub fn app(&mut self, entry: &Path) -> R<(String, String)> {
        let m = match self.load(entry) {
            Some(m) => m,
            None => {
                self.diags.push(Diag { level: Level::Error, file: entry.to_path_buf(), span: (0, 0), message: format!("Cannot find the file {}", entry.display()), hint: None });
                return Err(());
            }
        };
        for (p, text) in std::mem::take(&mut self.own_css) {
            self.css.add_file(&p, &text);
        }
        self.css.finish();
        self.class_names = self.css.class_names();
        if self.diags.iter().any(|d| d.level == Level::Error) {
            // Missing files and syntax errors make everything after them noise.
            return Err(());
        }
        self.module = m;
        let root = match self.modules[m].exports.get("default").and_then(|n| self.modules[m].values.get(n)) {
            Some(&g) => g,
            None => return self.fail_hint(Span::new(0, 0), "The main file needs an export default", "Such as export default function App() { ... }"),
        };
        let root_sig = self.signature(root);
        // Check everything, used or not, so that mistakes show up early.
        let (spare, mine): (Vec<usize>, Vec<usize>) = (0..self.globals.len()).partition(|&g| {
            let m = &self.modules[self.globals[g].module];
            m.package.is_some() || m.path == Path::new("recur/ui")
        });
        for g in mine {
            let _ = self.signature(g);
        }
        // What the app does not take from recur/ui or a package is on no page, and neither are its classes.
        let worn = self.worn.clone();
        for g in spare {
            let _ = self.signature(g);
        }
        if let Some(worn) = worn.filter(|_| !self.diags.iter().any(|d| d.level == Level::Error)) {
            self.css.prune(worn);
        }
        for t in 0..self.types.len() {
            self.module = self.types[t].module;
            let _ = self.named_type(t, Span::new(0, 0));
        }
        self.check_order();
        self.check_patches();
        self.module = m;
        let span = self.globals[root].span;
        match root_sig? {
            Sig::Component { rust, props, .. } if props.is_empty() => {
                let native = self.native_code(span)?;
                let code = format!("{}\n{native}\n{}", self.struct_code(), self.out);
                Ok((code, rust))
            }
            Sig::Component { .. } => self.fail(span, "The main component cannot have props"),
            _ => self.fail_hint(span, "The export default of the main file must be a component", "Its name must start with a capital letter, and it must return JSX"),
        }
    }

    fn load(&mut self, path: &Path) -> Option<usize> {
        let path = crate::full_path(path)?;
        if let Some(i) = self.modules.iter().position(|m| m.path == path) {
            return Some(i);
        }
        let text = std::fs::read_to_string(&path).ok()?;
        Some(self.read(path, &text))
    }

    fn read(&mut self, path: PathBuf, text: &str) -> usize {
        let source: &'a str = self.arena.alloc_str(text.trim_start_matches('\u{feff}'));
        let package = crate::packages::owner(&self.packages, &path);
        self.modules.push(Module { path: path.clone(), source, loading: true, package, ..Default::default() });
        let me = self.modules.len() - 1;
        self.module = me;
        let parsed = Parser::new(self.arena, source, SourceType::tsx()).parse();
        let errors: Vec<_> = parsed.diagnostics.errors().map(|d| (d.labels.first().map(|l| (l.offset(), l.len())), d.message.to_string(), d.help.as_ref().map(|h| h.to_string()))).collect();
        for (at, m, h) in errors {
            let (o, l) = at.unwrap_or((0, 0));
            self.report(Span::new(o, o + l), format!("Syntax error: {m}"), h);
        }
        let program: &'a Program<'a> = self.arena.alloc(parsed.program);
        for s in &program.body {
            self.module = me;
            self.top_level(me, s, &path);
        }
        self.modules[me].loading = false;
        me
    }

    /// CSS of packages counts from here on. That of the app waits, so that it comes last and can override the packages.
    fn style(&mut self, base: &Path, from: &str, span: Span) {
        let (Some(p), Ok(text)) = (crate::full_path(base), std::fs::read_to_string(base)) else {
            return self.report(span, format!("Cannot find the file {from}"), None);
        };
        if self.css_files.contains(&p) {
            return;
        }
        self.css_files.push(p.clone());
        let Some(package) = crate::packages::owner(&self.packages, &p) else { return self.own_css.push((p, text)) };
        let fonts = self.css.fonts.len();
        self.css.add_file(&p, &text);
        self.css.packages.push(p.clone());
        let dir = &self.packages[package].dir;
        if self.css.fonts[fonts..].iter().any(|f| !crate::full_path(&f.path).is_some_and(|f| f.starts_with(dir))) {
            self.report(span, format!("{from} uses a font file outside of the package {:?}", self.packages[package].name), Some("Put a copy of the font into the folder of the package".into()));
        }
    }

    fn top_level(&mut self, me: usize, s: &'a Statement<'a>, path: &Path) {
        match s {
            Statement::ImportDeclaration(i) => self.import(me, i, path),
            Statement::ExportDefaultDeclaration(e) => {
                let name = match &e.declaration {
                    ExportDefaultDeclarationKind::FunctionDeclaration(f) => {
                        let name = f.id.as_ref().map_or("Default".to_string(), |i| i.name.to_string());
                        self.function(me, &name, f);
                        name
                    }
                    ExportDefaultDeclarationKind::Identifier(i) => i.name.to_string(),
                    d => match d.as_expression() {
                        Some(x) => {
                            self.value(me, "Default", x, None, e.span);
                            "Default".to_string()
                        }
                        None => return self.report(e.span, "This kind of export default is not supported yet", None),
                    },
                };
                self.modules[me].exports.insert("default".into(), name);
            }
            Statement::ExportDeclaration(e) => {
                for n in self.declare(me, &e.declaration) {
                    self.modules[me].exports.insert(n.clone(), n);
                }
            }
            Statement::ExportNamedDeclaration(e) => {
                for x in &e.specifiers {
                    self.modules[me].exports.insert(x.exported.name().to_string(), x.local.name().to_string());
                }
            }
            Statement::EmptyStatement(_) => {}
            Statement::ExportFromDeclaration(_) | Statement::ExportAllDeclaration(_) => self.report(s.span(), "export ... from is not supported yet", Some("Write import { Badge } from \"./badge\" and then export { Badge }".into())),
            _ => match s.as_declaration() {
                Some(d) => {
                    self.declare(me, d);
                }
                None => self.report(s.span(), "Outside of functions there can only be import, export, type, function and const", None),
            },
        }
    }

    fn import(&mut self, me: usize, i: &'a ImportDeclaration<'a>, path: &Path) {
        let Some(from) = i.source.value.as_str() else { return };
        let specs: &[_] = i.specifiers.as_ref().map_or(&[], |s| &s[..]);
        if from == "recur" {
            for s in specs {
                match s {
                    ImportDeclarationSpecifier::ImportSpecifier(x) => match x.imported.name().as_str() {
                        "useState" => {
                            self.modules[me].hooks.insert(x.local.name.to_string(), "useState");
                        }
                        "useEffect" => {
                            self.modules[me].hooks.insert(x.local.name.to_string(), "useEffect");
                        }
                        "useWindow" => {
                            self.modules[me].hooks.insert(x.local.name.to_string(), "useWindow");
                        }
                        "useRef" => {
                            self.modules[me].hooks.insert(x.local.name.to_string(), "useRef");
                        }
                        "useMemo" => {
                            self.modules[me].hooks.insert(x.local.name.to_string(), "useMemo");
                        }
                        "useCallback" => {
                            self.modules[me].hooks.insert(x.local.name.to_string(), "useCallback");
                        }
                        "useReducer" => {
                            self.modules[me].hooks.insert(x.local.name.to_string(), "useReducer");
                        }
                        "useContext" => {
                            self.modules[me].hooks.insert(x.local.name.to_string(), "useContext");
                        }
                        "createContext" => {
                            self.modules[me].hooks.insert(x.local.name.to_string(), "createContext");
                        }
                        "VirtualList" => {
                            self.modules[me].hooks.insert(x.local.name.to_string(), "VirtualList");
                        }
                        "parseJson" => {
                            self.modules[me].hooks.insert(x.local.name.to_string(), "parseJson");
                        }
                        n if crate::native::FUNCTIONS.contains(&n) => {
                            let n = crate::native::FUNCTIONS.iter().find(|f| **f == n).unwrap();
                            self.modules[me].hooks.insert(x.local.name.to_string(), n);
                        }
                        "Task" | "CommandError" | "FileInfo" | "PickedFile" | "PickedFolder" | "Reply" | "Header" | "PickedImage" | "Update" | "OpenedFile" | "RefObject" | "MutableRefObject" | "Ref" | "Context" => {}
                        "ReactNode" | "ReactElement" | "MouseEvent" | "ChangeEvent" | "KeyboardEvent" | "FocusEvent" | "FormEvent" | "UIEvent" => {}
                        "forwardRef" => self.report(x.span, "forwardRef is not needed in Recur", Some("Pass ref as a regular prop instead, such as function Input({ ref }: { ref?: Ref<HTMLInputElement> })".into())),
                        n if n.starts_with("use") => self.report(x.span, format!("There is no {n} yet"), Some("Available: useState, useEffect, useRef, useMemo, useCallback, useReducer, useContext and useWindow".into())),
                        n => {
                            let near = closest(n, crate::native::FUNCTIONS.into_iter().chain(["VirtualList", "parseJson", "useState", "useEffect", "useRef", "useMemo", "useCallback", "useReducer", "useContext", "createContext", "useWindow"])).map(|k| format!("Did you mean {k}?"));
                            self.report(x.span, format!("recur has no {n}"), near)
                        }
                    },
                    _ => self.report(s.span(), "Imports from recur need braces", Some("Such as import { useState } from \"recur\"".into())),
                }
            }
            return;
        }
        // These are inside the compiler and have no place on the disk.
        if from == "recur/ui.css" {
            if !self.css_files.iter().any(|p| p == Path::new(from)) {
                self.css_files.push(from.into());
                self.css.add_first(Path::new(from), include_str!("../lib/ui.css"));
            }
            return;
        }
        if from == "recur/ui" {
            let other = self.modules.iter().position(|m| m.path == Path::new(from)).unwrap_or_else(|| self.read(from.into(), include_str!("../lib/ui.tsx")));
            self.module = me;
            return self.take(me, from, other, specs);
        }
        let mut css = None;
        let base = if from.starts_with('.') {
            path.parent().unwrap().join(from)
        } else {
            match crate::packages::resolve(&self.packages, from) {
                Some(Ok((file, style))) => {
                    css = style;
                    file
                }
                Some(Err(hint)) => return self.report(i.source.span, format!("Cannot find the file {from}"), Some(hint)),
                None => {
                    let hint = if from == "react" || from.starts_with("react/") { "Change \"react\" to \"recur\"" } else { "Recur does not run JavaScript, so packages from npm cannot be used. For a local Recur package, add it under \"packages\" in recur.json" };
                    return self.report(i.source.span, format!("{from} cannot be used"), Some(hint.into()));
                }
            }
        };
        let tries = [base.clone(), PathBuf::from(format!("{}.tsx", base.display())), PathBuf::from(format!("{}.ts", base.display())), base.join("index.tsx")];
        let file = tries.iter().find(|p| p.is_file());
        if let (true, Some(p), Some(f)) = (from.starts_with('.'), self.modules[me].package, file.and_then(|f| crate::full_path(f))) {
            if crate::packages::owner(&self.packages, &f) != Some(p) {
                return self.report(i.source.span, format!("{from} is outside of the package {:?}", self.packages[p].name), Some("A package can import only its own files this way. Import another package by its name, and let the app hand over anything else in props".into()));
            }
        }
        if from.ends_with(".css") {
            if !specs.is_empty() {
                return self.report(i.span, "CSS modules are not supported yet", Some(format!("Write just import \"{from}\" and use the name of the class in className")));
            }
            return self.style(&base, from, i.source.span);
        }
        let ending = base.extension().unwrap_or_default().to_string_lossy().to_ascii_lowercase();
        if matches!(ending.as_str(), "png" | "jpg" | "jpeg") {
            return self.picture(me, i, from, &base, specs);
        }
        if ending == "svg" {
            return self.svg_file(me, i, from, &base, specs);
        }
        if matches!(ending.as_str(), "gif" | "webp" | "bmp" | "ico" | "avif") {
            return self.report(i.source.span, format!(".{ending} images are not supported yet"), Some("Convert it to .png or .jpg first".into()));
        }
        let Some(file) = file else {
            return self.report(i.source.span, format!("Cannot find the file {from}"), None);
        };
        if !matches!(file.extension().and_then(|e| e.to_str()), Some("tsx" | "ts")) {
            return self.report(i.source.span, format!("This kind of file cannot be imported yet: {from}"), Some("Available: .tsx, .ts, .css, .png, .jpg and .svg".into()));
        }
        if let Some(p) = css {
            self.style(&p, from, i.source.span);
        }
        let Some(other) = self.load(file) else { return self.report(i.source.span, format!("Cannot read the file {from}"), None) };
        self.module = me;
        if self.modules[other].loading {
            return self.report(i.source.span, "These two files import each other in a circle", Some("Move what they share into a third file".into()));
        }
        self.take(me, from, other, specs);
    }

    /// Gives a file the names that it imports from another one.
    fn take(&mut self, me: usize, from: &str, other: usize, specs: &[ImportDeclarationSpecifier<'a>]) {
        for s in specs {
            let (name, local, span) = match s {
                ImportDeclarationSpecifier::ImportSpecifier(x) => (x.imported.name().to_string(), x.local.name.to_string(), x.span),
                ImportDeclarationSpecifier::ImportDefaultSpecifier(x) => ("default".to_string(), x.local.name.to_string(), x.span),
                ImportDeclarationSpecifier::ImportNamespaceSpecifier(x) => {
                    self.report(x.span, "import * as is not supported yet", None);
                    continue;
                }
            };
            let o = &self.modules[other];
            let inner = o.exports.get(&name).cloned();
            let value = inner.as_ref().and_then(|n| o.values.get(n)).copied();
            let ty = inner.as_ref().and_then(|n| o.types.get(n)).copied();
            if value.is_none() && ty.is_none() {
                let near = closest(&name, o.exports.keys().map(|k| k.as_str())).map(|k| format!("Did you mean {k}?"));
                self.report(span, format!("{from} does not export {}", if name == "default" { "default".into() } else { name }), near);
                continue;
            }
            if let Some(v) = value {
                self.bind_global(me, &local, v, span);
            }
            if let Some(t) = ty {
                self.modules[me].types.insert(local, t);
            }
        }
    }

    /// What `src` holds for a picture. This is in the finished program, so it never says where a folder is on this computer.
    fn picture_name(&self, path: &Path) -> String {
        match path.strip_prefix(&self.root) {
            Ok(p) => p.display().to_string().replace('\\', "/"),
            Err(_) => format!("../{}/{}", self.pictures.len() + self.drawn.len(), path.file_name().unwrap_or_default().to_string_lossy()),
        }
    }

    /// `import photo from "./photo.jpg"`
    fn picture(&mut self, me: usize, i: &'a ImportDeclaration<'a>, from: &str, base: &Path, specs: &[ImportDeclarationSpecifier<'a>]) {
        let [ImportDeclarationSpecifier::ImportDefaultSpecifier(x)] = specs else {
            return self.report(i.span, "An imported image needs one name", Some(format!("Such as import photo from \"{from}\"")));
        };
        let (Some(path), Ok(data)) = (crate::full_path(base), std::fs::read(base)) else {
            return self.report(i.source.span, format!("Cannot find the file {from}"), None);
        };
        let n = match self.pictures.iter().position(|p| p.path == path) {
            Some(n) => n,
            None => {
                let p = match recur_runtime::images::probe(&data) {
                    Ok(p) => p,
                    Err(_) => return self.report(i.source.span, format!("Cannot open the image {from}"), Some("The file may be damaged, or it is not really a PNG or JPEG. Try saving it again from an image editor".into())),
                };
                if p.needs > self.image_memory / 2 {
                    let mb = |b: usize| b.div_ceil(1 << 20);
                    return self.report(
                        i.source.span,
                        format!("The image {from} ({} x {}) needs {} MB of memory to open, which is over the limit for images", p.width, p.height, mb(p.needs)),
                        Some(format!("Make it smaller, save it as a plain JPEG (not progressive), or set \"imageMemory\": {} in recur.json", mb(p.needs * 2))),
                    );
                }
                let name = self.picture_name(&path);
                self.pictures.push(PictureFile { path, name, width: p.width, height: p.height, turn: p.turn });
                self.pictures.len() - 1
            }
        };
        self.add(me, &x.local.name, Item::Picture(n), x.span);
    }

    /// `import logo from "./logo.svg"`
    fn svg_file(&mut self, me: usize, i: &'a ImportDeclaration<'a>, from: &str, base: &Path, specs: &[ImportDeclarationSpecifier<'a>]) {
        let [ImportDeclarationSpecifier::ImportDefaultSpecifier(x)] = specs else {
            return self.report(i.span, "An imported image needs one name", Some(format!("Such as import logo from \"{from}\"")));
        };
        let (Some(path), Ok(text)) = (crate::full_path(base), std::fs::read_to_string(base)) else {
            return self.report(i.source.span, format!("Cannot find the file {from}, or it is not UTF-8 text"), None);
        };
        let n = match self.drawn.iter().position(|p| p.path == path) {
            Some(n) => n,
            None => {
                let done = match crate::svg::file(&text) {
                    Ok(d) => d,
                    Err(problems) => {
                        for (span, message, hint) in problems {
                            self.diags.push(Diag { level: Level::Error, file: path.clone(), span, message, hint });
                        }
                        return;
                    }
                };
                if done.no_size {
                    self.diags.push(Diag { level: Level::Warning, file: path.clone(), span: (0, 0), message: "This file does not say its width and height, so the size comes from viewBox".into(), hint: Some("Set width or height on the <img> or in CSS to get another size".into()) });
                }
                let drawing = self.drawing(done.code);
                let name = self.picture_name(&path);
                self.drawn.push(DrawnFile { path, name, drawing });
                self.drawn.len() - 1
            }
        };
        self.add(me, &x.local.name, Item::Drawn(n), x.span);
    }

    /// The number of these shapes. The same icon in two places is in the program once.
    pub fn drawing(&mut self, code: String) -> usize {
        self.drawings.iter().position(|d| *d == code).unwrap_or_else(|| {
            self.drawings.push(code);
            self.drawings.len() - 1
        })
    }

    fn bind_global(&mut self, me: usize, name: &str, g: usize, span: Span) {
        if self.modules[me].values.insert(name.to_string(), g).is_some() {
            self.report(span, format!("The name {name} is already used in this file"), None);
        }
    }

    fn add(&mut self, me: usize, name: &str, item: Item<'a>, span: Span) {
        self.globals.push(Global { module: me, name: name.to_string(), span, item, busy: false, sig: None });
        self.bind_global(me, name, self.globals.len() - 1, span);
    }

    fn function(&mut self, me: usize, name: &str, f: &'a Function<'a>) {
        if let Ok(l) = self.fn_like(f) {
            self.add(me, name, Item::Func(l), f.id.as_ref().map_or(f.span, |i| i.span));
        }
    }

    pub fn fn_like(&mut self, f: &'a Function<'a>) -> R<FnLike<'a>> {
        if f.generator {
            return self.fail(f.span, "Generators are not supported yet");
        }
        if let Some(t) = &f.type_parameters {
            return self.fail(t.span, "Generic functions are not supported yet");
        }
        let Some(body) = &f.body else { return self.fail(f.span, "This function has no body") };
        Ok(FnLike { params: &f.params, ret: f.return_type.as_deref(), body: Body::Block(&body.statements), span: f.span, is_async: f.r#async })
    }

    pub fn arrow_like(&mut self, f: &'a ArrowFunctionExpression<'a>) -> R<FnLike<'a>> {
        if let Some(t) = &f.type_parameters {
            return self.fail(t.span, "Generic functions are not supported yet");
        }
        let body = match &f.body {
            ArrowFunctionBody::FunctionBody(b) => Body::Block(&b.statements),
            b => Body::Expr(b.to_expression()),
        };
        Ok(FnLike { params: &f.params, ret: f.return_type.as_deref(), body, span: f.span, is_async: f.r#async })
    }

    fn value(&mut self, me: usize, name: &str, x: &'a Expression<'a>, ann: Option<&'a TSTypeAnnotation<'a>>, span: Span) {
        let item = match x.without_parentheses() {
            Expression::ArrowFunctionExpression(f) => match self.arrow_like(f) { Ok(l) => Item::Func(l), Err(()) => return },
            Expression::FunctionExpression(f) => match self.fn_like(f) { Ok(l) => Item::Func(l), Err(()) => return },
            Expression::CallExpression(c) if matches!(&c.callee, Expression::Identifier(i) if self.modules[me].hooks.get(i.name.as_str()) == Some(&"command")) => Item::Command(c),
            Expression::CallExpression(c) if matches!(&c.callee, Expression::Identifier(i) if self.modules[me].hooks.get(i.name.as_str()) == Some(&"createContext")) => Item::Context(c),
            _ => Item::Const(x, ann),
        };
        if let (Item::Func(_), Some(a)) = (item, ann) {
            self.report(a.span, "Put the types on the parameters of the function instead of on the variable", Some("Such as const Row = ({ name }: { name: string }) => ...".into()));
        }
        if let (Item::Context(_), Some(a)) = (item, ann) {
            self.report(a.span, "Put the type on createContext instead of on the variable", Some("Such as const ThemeContext = createContext<string>(\"light\")".into()));
        }
        self.add(me, name, item, span);
    }

    /// Returns the names it introduced.
    fn declare(&mut self, me: usize, d: &'a Declaration<'a>) -> Vec<String> {
        let mut names = Vec::new();
        match d {
            Declaration::FunctionDeclaration(f) => {
                // Without a name the parser has reported it already, and gone on.
                let Some(id) = &f.id else { return names };
                let name = id.name.to_string();
                self.function(me, &name, f);
                names.push(name);
            }
            Declaration::VariableDeclaration(v) => {
                if v.kind != VariableDeclarationKind::Const {
                    self.report(v.span, "Variables outside of functions must be const", Some("Keep values that change in useState".into()));
                    return names;
                }
                for x in &v.declarations {
                    match (&x.id, &x.init) {
                        (BindingPattern::BindingIdentifier(i), Some(init)) => {
                            self.value(me, &i.name, init, x.type_annotation.as_deref(), i.span);
                            names.push(i.name.to_string());
                        }
                        _ => self.report(x.span, "A const here must be name = value", None),
                    }
                }
            }
            Declaration::TSTypeAliasDeclaration(t) => {
                if let Some(p) = &t.type_parameters {
                    self.report(p.span, "Generic types are not supported yet", None);
                }
                self.add_type(me, &t.id, TypeItem::Alias(&t.type_annotation));
                names.push(t.id.name.to_string());
            }
            Declaration::TSInterfaceDeclaration(t) => {
                if t.type_parameters.is_some() || !t.extends.is_empty() {
                    self.report(t.span, "A generic interface or one with extends is not supported yet", None);
                }
                self.add_type(me, &t.id, TypeItem::Interface(t));
                names.push(t.id.name.to_string());
            }
            Declaration::TSEnumDeclaration(e) => {
                if e.declare {
                    self.report(e.span, "declare enum is not supported yet", None);
                    return names;
                }
                let name = e.id.name.to_string();
                self.add(me, &name, Item::Enum(e), e.id.span);
                self.add_type(me, &e.id, TypeItem::Enum(e));
                names.push(name);
            }
            Declaration::ClassDeclaration(c) => self.report(Span::new(c.span.start, c.span.start + 5), "class is not supported", Some("Write it as a function component".into())),
            _ => self.report(d.span(), "This kind of declaration is not supported yet", None),
        }
        names
    }

    fn add_type(&mut self, me: usize, id: &BindingIdentifier<'a>, item: TypeItem<'a>) {
        self.types.push(NamedType { module: me, name: id.name.to_string(), item, busy: false, done: None, slot: None });
        if self.modules[me].types.insert(id.name.to_string(), self.types.len() - 1).is_some() {
            self.report(id.span, format!("The type {} is already declared in this file", id.name), None);
        }
    }

    /// What a package, or the app, calls a type. Types with the same fields are one, and its name may come from elsewhere.
    pub fn name_in(&self, package: Option<usize>, object: usize) -> Option<&String> {
        let known = self.objects[object].name.as_ref();
        let own = || self.types.iter().filter(|t| self.modules[t.module].package == package && t.done == Some(Ok(Ty::Object(object)))).map(|t| &t.name);
        own().find(|n| Some(*n) == known).or_else(|| own().next()).or(known)
    }

    pub fn type_named(&self, name: &str) -> Option<usize> {
        self.modules[self.module].types.get(name).copied()
    }

    pub fn named_type(&mut self, i: usize, at: Span) -> R<Ty> {
        if let Some(t) = &self.types[i].done {
            return t.clone();
        }
        if self.types[i].busy {
            // A type that contains itself: give it a number now and fill it in when done.
            if !matches!(self.types[i].item, TypeItem::Interface(_) | TypeItem::Alias(TSType::TSTypeLiteral(_) | TSType::TSUnionType(_))) {
                return self.fail(at, "This type refers to itself in a circle");
            }
            let slot = match self.types[i].slot {
                Some(s) => s,
                None => {
                    self.objects.push(ObjTy { name: Some(self.types[i].name.clone()), fields: vec![(format!("\u{0}{i}"), Ty::Void)], optional: Vec::new(), union: None });
                    self.objects.len() - 1
                }
            };
            self.types[i].slot = Some(slot);
            return Ok(Ty::Object(slot));
        }
        self.types[i].busy = true;
        let back = std::mem::replace(&mut self.module, self.types[i].module);
        let name = Some(self.types[i].name.clone());
        let members = match self.types[i].item {
            TypeItem::Interface(t) => Some(&t.body.body[..]),
            TypeItem::Alias(TSType::TSTypeLiteral(l)) => Some(&l.members[..]),
            TypeItem::Alias(_) | TypeItem::Enum(_) => None,
        };
        let fill_slot = |c: &mut Self, t: Ty| match (c.types[i].slot, &t) {
            (Some(slot), Ty::Object(made)) => {
                let unused = ObjTy { name: None, fields: vec![(format!("unused{made}"), Ty::Bool)], optional: Vec::new(), union: None };
                let made = std::mem::replace(&mut c.objects[*made], unused);
                c.objects[slot] = ObjTy { name: c.objects[slot].name.take(), ..made };
                Ok(Ty::Object(slot))
            }
            // What was given out as an object while this was read is something else, such as one or null.
            (Some(_), _) => {
                let place = match c.types[i].item { TypeItem::Alias(t) => t.span(), _ => at };
                c.fail_hint(place, "This type refers to itself in a circle", "If it ends in | null, write that where the type is used, such as next: Item | null")
            }
            (None, _) => Ok(t),
        };
        let r = match (members, &self.types[i].item) {
            (Some(m), _) => self.members(name, None, m).and_then(|t| fill_slot(self, t)),
            (None, TypeItem::Alias(t)) => {
                let t: &'a TSType<'a> = t;
                self.ty(t).and_then(|t| fill_slot(self, t)).map(|ty| {
                    if let Ty::Object(idx) = ty {
                        if self.objects[idx].name.is_none() {
                            self.objects[idx].name = name;
                        }
                    }
                    ty
                })
            }
            (None, TypeItem::Enum(e)) => {
                let e: &'a TSEnumDeclaration<'a> = e;
                self.enum_info(e).map(|info| info.ty)
            }
            _ => unreachable!(),
        };
        self.module = back;
        self.types[i].done = Some(r.clone());
        r
    }

    /// Returns `(module, aliased_type)` if `types[i]` is a `type Name = ...` alias.
    pub(crate) fn alias_type(&self, i: usize) -> Option<(usize, &'a TSType<'a>)> {
        match self.types[i].item {
            TypeItem::Alias(t) => Some((self.types[i].module, t)),
            _ => None,
        }
    }

    /// Returns all string member values if `types[i]` is a string enum.
    pub(crate) fn string_enum_keys(&mut self, i: usize) -> R<Option<Vec<String>>> {
        let TypeItem::Enum(e) = self.types[i].item else { return Ok(None) };
        let back = std::mem::replace(&mut self.module, self.types[i].module);
        let info = self.enum_info(e);
        self.module = back;
        let info = info?;
        if info.ty != Ty::Str {
            return Ok(None);
        }
        let mut keys = Vec::new();
        for (_, v) in info.members {
            if let EnumVal::Str(s) = v {
                if !keys.contains(&s) {
                    keys.push(s);
                }
            }
        }
        Ok(Some(keys))
    }

    /// Collects object property member lists from a union branch (following parentheses, named interfaces/aliases, and nested unions).
    pub(crate) fn union_branch_members(&self, t: &'a TSType<'a>, module: usize, depth: usize, out: &mut Vec<(usize, &'a [TSSignature<'a>])>) -> bool {
        if depth > 8 {
            return false;
        }
        match t {
            TSType::TSParenthesizedType(p) => self.union_branch_members(&p.type_annotation, module, depth + 1, out),
            TSType::TSTypeLiteral(lit) => {
                out.push((module, &lit.members));
                true
            }
            TSType::TSUnionType(u) => {
                for x in &u.types {
                    if matches!(x, TSType::TSNullKeyword(_) | TSType::TSUndefinedKeyword(_)) {
                        return false;
                    }
                    if !self.union_branch_members(x, module, depth + 1, out) {
                        return false;
                    }
                }
                true
            }
            TSType::TSTypeReference(r) if r.type_arguments.is_none() => {
                let name = r.type_name.span().source_text(self.modules[module].source);
                let Some(&idx) = self.modules[module].types.get(name) else { return false };
                let target_mod = self.types[idx].module;
                match self.types[idx].item {
                    TypeItem::Interface(iface) => {
                        out.push((target_mod, &iface.body.body));
                        true
                    }
                    TypeItem::Alias(inner) => self.union_branch_members(inner, target_mod, depth + 1, out),
                    TypeItem::Enum(_) => false,
                }
            }
            _ => false,
        }
    }

    fn enum_info(&mut self, e: &'a TSEnumDeclaration<'a>) -> R<EnumInfo> {
        if e.body.members.is_empty() {
            return self.fail(e.span, "An enum must have at least one member");
        }
        let mut members: Vec<(String, EnumVal)> = Vec::new();
        let mut next_num: Option<f64> = Some(0.0);
        let mut kind: Option<Ty> = None;
        for m in &e.body.members {
            let name = match &m.id {
                TSEnumMemberName::Identifier(i) => i.name.to_string(),
                TSEnumMemberName::String(s) => s.value.as_str().unwrap_or("").to_string(),
                _ => return self.fail(m.span, "Enum member name must be a plain word or string"),
            };
            if members.iter().any(|x| x.0 == name) {
                return self.fail(m.span, format!("Enum member {name} is declared twice"));
            }
            let val = match &m.initializer {
                None => match next_num {
                    Some(n) => {
                        next_num = Some(n + 1.0);
                        EnumVal::Num(n)
                    }
                    None => return self.fail_hint(m.span, format!("Enum member {name} needs a value after a string member"), format!("Write {name} = \"...\"")),
                },
                Some(init) => match init.without_parentheses() {
                    Expression::NumericLiteral(n) => {
                        next_num = Some(n.value + 1.0);
                        EnumVal::Num(n.value)
                    }
                    Expression::UnaryExpression(u) if matches!(u.operator, UnaryOperator::UnaryNegation | UnaryOperator::UnaryPlus) => match u.argument.without_parentheses() {
                        Expression::NumericLiteral(n) => {
                            let v = if u.operator == UnaryOperator::UnaryNegation { -n.value } else { n.value };
                            next_num = Some(v + 1.0);
                            EnumVal::Num(v)
                        }
                        _ => return self.fail(init.span(), "Enum values must be plain string or number literals"),
                    },
                    Expression::StringLiteral(s) => {
                        next_num = None;
                        EnumVal::Str(s.value.as_str().unwrap_or("").to_string())
                    }
                    Expression::TemplateLiteral(t) if t.expressions.is_empty() => {
                        next_num = None;
                        let text = t.quasis.first().and_then(|q| q.value.cooked.as_ref().and_then(|c| c.as_str())).unwrap_or("");
                        EnumVal::Str(text.to_string())
                    }
                    _ => return self.fail(init.span(), "Enum values must be plain string or number literals"),
                },
            };
            let this = match val { EnumVal::Num(_) => Ty::Num, EnumVal::Str(_) => Ty::Str };
            if kind.as_ref().is_some_and(|k| *k != this) {
                return self.fail_hint(m.span, "An enum cannot mix strings and numbers", "Make every member either a string or a number");
            }
            kind = Some(this);
            members.push((name, val));
        }
        Ok(EnumInfo { ty: kind.unwrap_or(Ty::Num), members })
    }

    pub fn enum_sig(&mut self, g: usize) -> R<Option<EnumInfo>> {
        if !matches!(self.globals[g].item, Item::Enum(_)) {
            return Ok(None);
        }
        match self.signature(g)? {
            Sig::Enum(info) => Ok(Some(info)),
            _ => Ok(None),
        }
    }

    // ---- top-level items ----

    pub fn global(&self, name: &str) -> Option<usize> {
        self.modules[self.module].values.get(name).copied()
    }
    /// What a `const` outside functions is made of, by its name in a file, and the file that it is in.
    pub fn const_in(&self, module: usize, name: &str) -> Option<(&'a Expression<'a>, usize)> {
        let g = &self.globals[*self.modules[module].values.get(name)?];
        match g.item { Item::Const(e, _) => Some((e, g.module)), _ => None }
    }
    /// Every text that a value can be. None if the source alone does not say it.
    pub(crate) fn texts(&self, e: &'a Expression<'a>, module: usize, depth: usize) -> Option<Vec<String>> {
        let either = |a: &'a Expression<'a>, b: &'a Expression<'a>| Some([self.texts(a, module, depth)?, self.texts(b, module, depth)?].concat());
        let joined = |a: Vec<String>, b: Vec<String>| (a.len() * b.len() <= 1000).then(|| a.iter().flat_map(|a| b.iter().map(move |b| format!("{a}{b}"))).collect::<Vec<_>>());
        match e.without_parentheses() {
            Expression::StringLiteral(s) => Some(vec![s.value.as_str()?.into()]),
            Expression::TemplateLiteral(t) => {
                let mut all = vec![String::new()];
                for (i, q) in t.quasis.iter().enumerate() {
                    all = joined(all, vec![q.value.cooked?.as_str()?.into()])?;
                    if let Some(x) = t.expressions.get(i) {
                        all = joined(all, self.texts(x, module, depth)?)?;
                    }
                }
                Some(all)
            }
            Expression::BinaryExpression(b) if b.operator == oxc_syntax::operator::BinaryOperator::Addition => joined(self.texts(&b.left, module, depth)?, self.texts(&b.right, module, depth)?),
            Expression::ConditionalExpression(c) => either(&c.consequent, &c.alternate),
            Expression::LogicalExpression(l) => either(&l.left, &l.right),
            Expression::TSNonNullExpression(x) => self.texts(&x.expression, module, depth),
            // `COLORS[i]`, one of a list that is written in the file.
            Expression::ComputedMemberExpression(m) => {
                let Expression::Identifier(i) = m.object.without_parentheses() else { return None };
                if depth == 0 && self.frame.scopes.iter().any(|s| s.contains_key(i.name.as_str())) {
                    return None;
                }
                let (Expression::ArrayExpression(a), m) = self.const_in(module, &i.name)? else { return None };
                Some(a.elements.iter().map(|x| self.texts(x.as_expression()?, m, depth + 1)).collect::<Option<Vec<_>>>()?.concat())
            }
            // A name inside a function can be another than the one of the file.
            Expression::Identifier(i) if depth < 8 && (depth > 0 || !self.frame.scopes.iter().any(|s| s.contains_key(i.name.as_str()))) => {
                let (x, m) = self.const_in(module, &i.name)?;
                self.texts(x, m, depth + 1)
            }
            _ => None,
        }
    }
    /// Whether this global name is an imported picture.
    pub fn is_picture(&self, name: &str) -> bool {
        self.global(name).is_some_and(|g| matches!(self.globals[g].item, Item::Picture(_) | Item::Drawn(_)))
    }
    pub fn is_hook(&self, name: &str, hook: &str) -> bool {
        self.modules[self.module].hooks.get(name).map_or(false, |h| *h == hook)
    }
    pub fn is_use_state(&self, name: &str) -> bool {
        self.is_hook(name, "useState")
    }
    pub fn value_names(&self) -> Vec<String> {
        let mut v: Vec<String> = self.modules[self.module].values.keys().cloned().collect();
        v.extend(self.frame.scopes.iter().flat_map(|s| s.keys().cloned()));
        v
    }

    /// Compiles an item the first time it is needed.
    pub fn signature(&mut self, g: usize) -> R<Sig> {
        if let Some(s) = &self.globals[g].sig {
            return s.clone();
        }
        let (name, item, span) = (self.globals[g].name.clone(), self.globals[g].item, self.globals[g].span);
        if self.globals[g].busy {
            return self.fail_hint(span, format!("{name} calls itself in a circle without saying what type it returns"), "Add the type after the parentheses, such as function f(n: number): number");
        }
        self.globals[g].busy = true;
        let back = std::mem::replace(&mut self.module, self.globals[g].module);
        let frame = std::mem::replace(&mut self.frame, Frame::new(Ret::Infer(None)));
        let r = match item {
            Item::Const(x, ann) => self.constant(g, &name, x, ann),
            Item::Picture(_) | Item::Drawn(_) => {
                let file = match item { Item::Picture(n) => &self.pictures[n].name, Item::Drawn(n) => &self.drawn[n].name, _ => unreachable!() };
                let rust = format!("k{g}_{}", ident(&name));
                self.out += &format!("fn {rust}(_: &mut Store) -> Str {{ {} }}\n", crate::expr::literal(file));
                Ok(Sig::Const { rust, ty: Ty::Str })
            }
            Item::Command(c) => self.command(&name, c),
            Item::Enum(e) => self.enum_info(e).map(Sig::Enum),
            Item::Context(c) => self.context(g, &name, c),
            Item::Func(f) if name.starts_with(|c: char| c.is_uppercase()) => self.component(g, &name, f),
            Item::Func(f) if is_hook_name(&name) => self.custom_hook(g, &name, f),
            Item::Func(f) => self.plain_function(g, &name, f),
        };
        self.frame = frame;
        self.module = back;
        self.globals[g].sig = Some(r.clone());
        r
    }

    fn context(&mut self, g: usize, name: &str, c: &'a CallExpression<'a>) -> R<Sig> {
        let [arg] = &c.arguments[..] else {
            return self.fail_hint(c.span, "createContext needs one default value", "Such as const ThemeContext = createContext(\"light\")");
        };
        let Some(arg) = arg.as_expression() else {
            return self.fail(c.span, "... cannot be used here");
        };
        let want = match c.type_arguments.as_ref().map(|t| &t.params[..]) {
            Some([t]) => Some(self.ty(t)?),
            Some(_) => return self.fail(c.span, "createContext takes one type"),
            None => None,
        };
        let (code, ty) = self.expr(arg, want.as_ref())?;
        let (code, ty) = match want {
            Some(w) => (self.coerce(code, &ty, &w, arg.span())?, w),
            None => (code, ty),
        };
        if ty.is_vague() {
            let s = self.show(&ty);
            return if ty == Ty::EmptyArray {
                self.fail_hint(arg.span(), "This does not say what the empty list holds", "Name the type too, such as createContext<string[]>([])")
            } else {
                self.fail_hint(arg.span(), format!("This does not say what the context holds other than {s}"), format!("Name the type too, such as createContext<User | {s}>({s})"))
            };
        }
        if ty.is_event() || ty == Ty::Void {
            return self.fail(arg.span(), "This value cannot be kept in a context");
        }
        let rust = format!("k{g}_{}", ident(name));
        let t = self.rust(&ty);
        let literal = matches!(arg.without_parentheses(), Expression::NumericLiteral(_) | Expression::StringLiteral(_) | Expression::BooleanLiteral(_));
        self.out += &if literal {
            format!("fn {rust}(st: &mut Store) -> {t} {{ {code} }}\n")
        } else {
            format!(
                "fn {rust}(st: &mut Store) -> {t} {{\n    thread_local!(static V: std::cell::OnceCell<{t}> = const {{ std::cell::OnceCell::new() }});\n    \
                 if let Some(v) = V.with(|v| v.get().cloned()) {{ return v; }}\n    let v: {t} = {code};\n    V.with(|c| {{ let _ = c.set(v.clone()); }});\n    v\n}}\n"
            )
        };
        Ok(Sig::Context { id: g as u32, rust, ty })
    }

    fn constant(&mut self, g: usize, name: &str, x: &'a Expression<'a>, ann: Option<&'a TSTypeAnnotation<'a>>) -> R<Sig> {
        let want = ann.map(|a| self.annotation(a)).transpose()?;
        let (code, ty) = self.expr(x, want.as_ref())?;
        let (code, ty) = match want {
            Some(w) => (self.coerce(code, &ty, &w, x.span())?, w),
            None => (code, ty),
        };
        self.clear_type(&ty, x.span(), &format!("const {name}"))?;
        let rust = format!("k{g}_{}", ident(name));
        let t = self.rust(&ty);
        if ty.is_event() || ty == Ty::Void {
            return self.fail(x.span(), "This value cannot be kept in a const");
        }
        let literal = matches!(x.without_parentheses(), Expression::NumericLiteral(_) | Expression::StringLiteral(_) | Expression::BooleanLiteral(_));
        self.out += &if literal {
            format!("fn {rust}(st: &mut Store) -> {t} {{ {code} }}\n")
        } else {
            // Built once, on first use.
            format!(
                "fn {rust}(st: &mut Store) -> {t} {{\n    thread_local!(static V: std::cell::OnceCell<{t}> = const {{ std::cell::OnceCell::new() }});\n    \
                 if let Some(v) = V.with(|v| v.get().cloned()) {{ return v; }}\n    let v: {t} = {code};\n    V.with(|c| {{ let _ = c.set(v.clone()); }});\n    v\n}}\n"
            )
        };
        Ok(Sig::Const { rust, ty })
    }

    fn component(&mut self, g: usize, name: &str, f: FnLike<'a>) -> R<Sig> {
        self.frame = Frame::new(Ret::Render);
        let rust = format!("c{g}_{}", ident(name));
        if f.is_async {
            return self.fail_hint(self.globals[g].span, "A component cannot be async", "Load the data in an async function, call it in useEffect, and keep the result in useState");
        }
        if f.params.items.len() > 1 || f.params.rest.is_some() {
            return self.fail_hint(f.params.span, "A component takes one value, its props", format!("Such as function {name}({{ title }}: {{ title: string }})"));
        }
        let mut props = Vec::new();
        let mut union = None;
        let mut args = String::new();
        let mut start = String::new();
        if let Some(p) = f.params.items.first() {
            let Some(a) = &p.type_annotation else {
                return self.fail_hint(p.span, "props needs a type", format!("Such as function {name}({{ title }}: {{ title: string }})"));
            };
            let Ty::Object(o) = self.annotation(a)? else { return self.fail(a.span, "The type of props must be { ... }") };
            let (fields, optional) = (self.objects[o].fields.clone(), self.objects[o].optional.clone());
            union = self.objects[o].union.as_ref().map(|_| o);
            // Which props the pattern picks, under which name, with which default.
            let mut picked: HashMap<String, (&'a BindingIdentifier<'a>, Option<&'a Expression<'a>>)> = HashMap::new();
            let mut whole = None;
            match &p.pattern {
                BindingPattern::BindingIdentifier(i) => whole = Some(i),
                BindingPattern::ObjectPattern(pat) => {
                    if let Some(r) = &pat.rest {
                        return self.fail(r.span, "...rest in props is not supported yet");
                    }
                    for x in &pat.properties {
                        let key = key_name(&x.key).unwrap_or_default();
                        if !fields.iter().any(|f| f.0 == key) {
                            let near = closest(&key, fields.iter().map(|f| f.0.as_str())).map(|k| format!("Did you mean {k}?"));
                            self.report(x.span, format!("The type of props has no {key}"), near);
                            continue;
                        }
                        let (id, default) = match &x.value {
                            BindingPattern::BindingIdentifier(i) => (&**i, None),
                            BindingPattern::AssignmentPattern(a) => match &a.left {
                                BindingPattern::BindingIdentifier(i) => (&**i, Some(&a.right)),
                                _ => return self.fail(x.span, "Taking apart nested values is not supported yet"),
                            },
                            _ => return self.fail(x.span, "Taking apart nested values is not supported yet"),
                        };
                        picked.insert(key, (id, default));
                    }
                }
                _ => return self.fail(p.span, "props must be a name or { ... }"),
            }
            for (i, (field, ty)) in fields.iter().enumerate() {
                let pick = picked.get(field).copied();
                let is_optional = optional.contains(field);
                args += &format!(", p{i}: {}", self.rust(ty));
                if let Some((id, default)) = pick {
                    let mut ty = ty.clone();
                    let value = match default {
                        Some(d) if matches!(ty, Ty::Opt(..)) => {
                            let (code, t) = self.or_default(format!("p{i}"), &ty, d)?;
                            ty = t;
                            code
                        }
                        Some(d) => {
                            self.warn(d.span(), format!("{field} is required, so this default value is never used"), Some("Add ? after the name in the type of props if it can be left out"));
                            format!("p{i}")
                        }
                        None => format!("p{i}"),
                    };
                    let l = self.bind(&id.name, ty);
                    start += &format!("    let {l} = {value};\n");
                }
                props.push(Param { name: field.clone(), ty: ty.clone(), optional: is_optional });
            }
            if let Some(i) = whole {
                let l = self.bind(&i.name, Ty::Object(o));
                let f: Vec<String> = fields.iter().enumerate().map(|(i, (n, _))| format!("f_{}: p{i}", ident(n))).collect();
                start += &format!("    let {l} = {};\n", self.make(o, &f.join(", ")));
            }
        }
        let sig = Sig::Component { rust: rust.clone(), props, union };
        // Known before the body, so a component may contain itself.
        self.globals[g].sig = Some(Ok(sig.clone()));
        let body = match f.body {
            Body::Block(s) => {
                let code = self.block(s)?;
                if !self.returns_all(s) {
                    self.report(self.globals[g].span, format!("{name} must return JSX on every path"), Some("A name that starts with a capital letter is a component. If it is not one, start it with a lowercase letter".into()));
                }
                code
            }
            Body::Expr(x) => self.child(x)?,
        };
        self.out += &format!("fn {rust}(cx: &mut Cx{args}) {{\n{start}{body}}}\n");
        Ok(sig)
    }

    fn custom_hook(&mut self, g: usize, name: &str, f: FnLike<'a>) -> R<Sig> {
        if f.is_async {
            return self.fail_hint(
                self.globals[g].span,
                "A custom hook cannot be async",
                "Call an async function inside useEffect and keep the result in useState",
            );
        }
        self.frame.st = "cx.store";
        self.frame.drawing = true;
        self.frame.in_hook = true;
        let rust = format!("f{g}_{}", ident(name));
        let (params, args, start) = self.params(f, None)?;
        let ret = f.ret.map(|r| self.annotation(r)).transpose()?;
        if let Some(t) = &ret {
            self.globals[g].sig = Some(Ok(Sig::Hook { rust: rust.clone(), params: params.clone(), ret: t.clone() }));
        }
        self.frame.ret = match &ret { Some(t) => Ret::Want(t.clone()), None => Ret::Infer(None) };
        let (body, ret) = match f.body {
            Body::Expr(_) => self.scoped(|c| c.fn_body(f))?,
            Body::Block(_) => self.fn_body(f)?,
        };
        let t = self.rust(&ret);
        self.out += &format!("fn {rust}(cx: &mut Cx{args}) -> {t} {{\n{start}{body}}}\n");
        Ok(Sig::Hook { rust, params, ret })
    }

    fn plain_function(&mut self, g: usize, name: &str, f: FnLike<'a>) -> R<Sig> {
        let rust = format!("f{g}_{}", ident(name));
        let (params, args, start) = self.params(f, None)?;
        let ret = f.ret.map(|r| self.annotation(r)).transpose()?;
        if let Some(t) = &ret {
            self.globals[g].sig = Some(Ok(Sig::Func { rust: rust.clone(), params: params.clone(), ret: t.clone() }));
        }
        self.frame.ret = match &ret { Some(t) => Ret::Want(t.clone()), None => Ret::Infer(None) };
        let (body, ret) = self.fn_body(f)?;
        if f.is_async && self.risky {
            self.failing.insert(rust.clone());
        }
        let t = self.rust(&ret);
        self.out += &format!("fn {rust}(st: &mut Store{args}) -> {t} {{\n{start}{body}}}\n");
        Ok(Sig::Func { rust, params, ret })
    }

    /// Declares parameters in the current scope. Types come from annotations or from `want`.
    pub fn params(&mut self, f: FnLike<'a>, want: Option<&[Ty]>) -> R<(Vec<Param>, String, String)> {
        let (mut out, mut args, mut start) = (Vec::new(), String::new(), String::new());
        if let Some(r) = &f.params.rest {
            return self.fail(r.span, "...rest is not supported yet");
        }
        if let Some(w) = want {
            if f.params.items.len() > w.len() {
                return self.fail(f.params.span, format!("The function here can take at most {} parameters", w.len()));
            }
        }
        for (i, p) in f.params.items.iter().enumerate() {
            let ty = match (&p.type_annotation, want) {
                (Some(a), w) => {
                    let t = self.annotation(a)?;
                    if let Some(w) = w {
                        if w[i] != t {
                            let (a_, b) = (self.show(&w[i]), self.show(&t));
                            return self.fail(a.span, format!("This gets {a_}, but the parameter is {b}"));
                        }
                    }
                    t
                }
                (None, Some(w)) => w[i].clone(),
                (None, None) => {
                    let n = p.pattern.span().source_text(self.source());
                    return self.fail_hint(p.span, "This parameter needs a type", format!("Such as {}: number", n.split(['{', ':']).next().unwrap().trim()));
                }
            };
            let mut value = format!("p{i}");
            let optional = p.optional || p.initializer.is_some();
            if optional && want.is_some() {
                return self.fail(p.span, "Optional parameters are not supported here yet");
            }
            let given = if optional { ty.opt(Nil::Undefined) } else { ty };
            args += &format!(", p{i}: {}", self.rust(&given));
            let mut inside = given.clone();
            if let Some(d) = &p.initializer {
                (value, inside) = self.or_default(value, &given, d)?;
            }
            start += &self.pattern(&p.pattern, value, &inside)?;
            out.push(Param { name: String::new(), ty: given, optional });
        }
        // Handlers may ignore arguments they are given.
        for (i, t) in want.unwrap_or(&[]).iter().enumerate().skip(f.params.items.len()) {
            args += &format!(", _p{i}: {}", self.rust(t));
        }
        Ok((out, args, start))
    }

    /// The body of a non-component function, and what it returns.
    pub fn fn_body(&mut self, f: FnLike<'a>) -> R<(String, Ty)> {
        if f.is_async {
            return self.async_body(f);
        }
        match f.body {
            Body::Expr(x) => {
                let want = match &self.frame.ret { Ret::Want(t) => Some(t.clone()), _ => None };
                match want {
                    Some(Ty::Void) => {
                        let (c, _) = self.expr(x, None)?;
                        Ok((format!("let _ = {c};\n"), Ty::Void))
                    }
                    Some(t) => Ok((self.expr_as(x, &t)? + "\n", t)),
                    None => {
                        let (c, t) = self.expr(x, None)?;
                        self.clear_return(&t, x.span())?;
                        Ok((c + "\n", t))
                    }
                }
            }
            Body::Block(s) => {
                let code = self.block(s)?;
                let ret = match &self.frame.ret {
                    Ret::Want(t) => t.clone(),
                    Ret::Infer(t) => t.clone().unwrap_or(Ty::Void),
                    Ret::Render | Ret::Cleanup => unreachable!(),
                };
                if ret != Ty::Void && !self.returns_all(s) {
                    return self.fail(Span::new(f.span.start, f.span.start + 1), format!("This function must return {} on every path", self.show(&ret)));
                }
                // Rust cannot see that an if/else chain covers everything.
                Ok((if ret == Ty::Void { code } else { code + "    unreachable!()\n" }, ret))
            }
        }
    }

    // ---- names ----

    pub fn bind(&mut self, name: &str, ty: Ty) -> String {
        let rust = format!("v{}_{}", self.next(), ident(name));
        let depth = self.frame.captures.len();
        let drawn = self.frame.drawing;
        self.frame.scopes.last_mut().unwrap().insert(name.to_string(), Local { rust: rust.clone(), ty, depth, cell: false, late: false, drawn, deep: self.frame.deep, tag: None });
        rust
    }

    /// `value`, or what `d` says when there is none.
    fn or_default(&mut self, value: String, t: &Ty, d: &'a Expression<'a>) -> R<(String, Ty)> {
        let Ty::Opt(inside, n) = t else { unreachable!() };
        if *n != Nil::Undefined {
            return self.fail_hint(d.span(), "A default value only replaces undefined, but this value can also be null", "Remove | null from the type, or use ?? where the value is used");
        }
        let c = self.expr_as(d, inside)?;
        Ok((format!("match {value} {{ Some(v) => v, None => {c} }}"), (**inside).clone()))
    }
    /// `[]` and `null` alone do not say enough for a name.
    pub fn clear_type(&mut self, t: &Ty, span: Span, name: &str) -> R<()> {
        match t {
            Ty::EmptyArray => self.fail_hint(span, "This does not say what the empty list holds", format!("Name the type too, such as {name}: string[] = []")),
            Ty::Nil(_) => {
                let s = self.show(t);
                self.fail_hint(span, format!("This does not say what it holds other than {s}"), format!("Name the type too, such as {name}: string | {s} = {s}"))
            }
            _ => Ok(()),
        }
    }
    pub fn clear_return(&mut self, t: &Ty, span: Span) -> R<()> {
        match t {
            Ty::EmptyArray => self.fail(span, "This does not say what the empty list holds. Name the type that the function returns"),
            Ty::Nil(_) => {
                let s = self.show(t);
                self.fail_hint(span, format!("This does not say what the function returns other than {s}"), format!("Name the type that the function returns, such as function find(id: number): string | {s}"))
            }
            _ => Ok(()),
        }
    }

    pub fn local(&mut self, name: &str) -> Option<Local> {
        let l = self.frame.scopes.iter().rev().find_map(|s| s.get(name))?.clone();
        for c in self.frame.captures.iter_mut().skip(l.depth) {
            c.insert(l.rust.clone(), l.ty.clone());
        }
        Some(l)
    }

    pub fn scoped<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        self.frame.scopes.push(BTreeMap::new());
        let r = f(self);
        self.frame.scopes.pop();
        r
    }

    /// `let` lines for a name, `{ a, b }`, or `[a, b]` pattern.
    pub fn pattern(&mut self, p: &'a BindingPattern<'a>, value: String, ty: &Ty) -> R<String> {
        self.pattern_with(p, value, ty, false)
    }

    /// The same, for names that may be made to change.
    pub fn declared(&mut self, p: &'a BindingPattern<'a>, kind: VariableDeclarationKind, value: String, ty: &Ty) -> R<String> {
        self.pattern_with(p, value, ty, kind == VariableDeclarationKind::Let)
    }

    fn pattern_with(&mut self, p: &'a BindingPattern<'a>, value: String, ty: &Ty, mutable: bool) -> R<String> {
        match p {
            BindingPattern::BindingIdentifier(i) if mutable && !ty.is_event() => {
                let l = self.bind(&i.name, ty.clone());
                self.frame.scopes.last_mut().unwrap().get_mut(i.name.as_str()).unwrap().cell = true;
                Ok(format!("    let mut {l} = Ref::new({value});\n"))
            }
            BindingPattern::BindingIdentifier(i) => {
                let l = self.bind(&i.name, ty.clone());
                Ok(format!("    let {l} = {value};\n"))
            }
            BindingPattern::ObjectPattern(o) if ty.is_event() => {
                let tmp = format!("o{}", self.next());
                let mut out = format!("    let {tmp} = {value};\n");
                for x in &o.properties {
                    let key = key_name(&x.key).unwrap_or_default();
                    let BindingPattern::BindingIdentifier(_) = &x.value else { return self.fail(x.span, "Taking values apart like this is not supported yet") };
                    let (code, t) = self.event_field(&tmp, ty, &key, x.span)?;
                    out += &self.pattern_with(&x.value, code, &t, mutable)?;
                }
                Ok(out)
            }
            BindingPattern::ObjectPattern(o) => {
                let Ty::Object(id) = ty else { return self.fail(o.span, format!("{{ }} cannot take {} apart", self.show(ty))) };
                if let Some(r) = &o.rest {
                    return self.fail(r.span, "...rest in object destructuring is not supported yet");
                }
                let tmp = format!("o{}", self.next());
                let mut out = format!("    let {tmp} = {value};\n");
                for x in &o.properties {
                    let key = key_name(&x.key).unwrap_or_default();
                    let Some((code, t)) = self.field_of(&tmp, *id, &key, &self.kinds_left(*id, o.span)) else {
                        return self.fail(x.span, format!("{} has no {key}", self.show(ty)));
                    };
                    match &x.value {
                        BindingPattern::AssignmentPattern(a) => {
                            if !matches!(t, Ty::Opt(..)) {
                                return self.fail(x.span, "A default value only works on an optional field (?)");
                            }
                            let (c, t) = self.or_default(code, &t, &a.right)?;
                            out += &self.pattern_with(&a.left, c, &t, mutable)?;
                        }
                        other => out += &self.pattern_with(other, code, &t, mutable)?,
                    }
                }
                Ok(out)
            }
            BindingPattern::ArrayPattern(a) => {
                let item = match ty {
                    Ty::Array(item) => (**item).clone(),
                    Ty::EmptyArray => return self.fail_hint(a.span, "This does not say what the empty list holds", "Name the type too, such as const [a] = [] as string[]"),
                    _ => return self.fail(a.span, format!("[ ] cannot take {} apart", self.show(ty))),
                };
                let tmp = format!("a{}", self.next());
                let mut out = format!("    let {tmp} = {value};\n");
                for (idx, el) in a.elements.iter().enumerate() {
                    let Some(el) = el else { continue };
                    let (raw, raw_ty) = self.maybe_item(format!("item_from(&{tmp}, {idx}f64)"), &item);
                    match el {
                        BindingPattern::AssignmentPattern(ap) => {
                            let (c, t) = self.or_default(raw, &raw_ty, &ap.right)?;
                            out += &self.pattern_with(&ap.left, c, &t, mutable)?;
                        }
                        other => out += &self.pattern_with(other, raw, &raw_ty, mutable)?,
                    }
                }
                if let Some(rest) = &a.rest {
                    let n = a.elements.len();
                    let code = format!("{{ let r = slice_range({tmp}.len(), Some({n}f64), None); Rc::new({tmp}[r].to_vec()) }}");
                    out += &self.pattern_with(&rest.argument, code, ty, mutable)?;
                }
                Ok(out)
            }
            _ => self.fail(p.span(), "Taking values apart like this is not supported yet"),
        }
    }

    // ---- statements ----

    pub fn block(&mut self, s: &'a [Statement<'a>]) -> R<String> {
        self.scoped(|c| {
            let mut out = String::new();
            let mut ok = true;
            for x in s {
                match c.statement(x) {
                    Ok(code) => out += &code,
                    // Keep going to find more mistakes, unless names would now be missing.
                    Err(()) => {
                        ok = false;
                        if matches!(x, Statement::VariableDeclaration(_)) {
                            return Err(());
                        }
                    }
                }
            }
            if ok { Ok(out) } else { Err(()) }
        })
    }

    pub fn statement(&mut self, s: &'a Statement<'a>) -> R<String> {
        match s {
            Statement::EmptyStatement(_) => Ok(String::new()),
            Statement::BlockStatement(b) => Ok(format!("    {{\n{}    }}\n", self.block(&b.body)?)),
            Statement::ExpressionStatement(e) => {
                if let Expression::CallExpression(c) = e.expression.without_parentheses() {
                    if let Expression::Identifier(i) = &c.callee {
                        if self.is_hook(&i.name, "useEffect") && self.local_name_free(&i.name) {
                            return self.use_effect(c);
                        }
                    }
                }
                let (c, t) = self.expr(&e.expression, None)?;
                if matches!(t, Ty::Promise(_)) && self.may_fail(&e.expression) {
                    let x = e.expression.span();
                    let (at, what) = match e.expression.without_parentheses() { Expression::CallExpression(c) => (Span::new(x.start, c.callee.span().end), c.callee.span().source_text(self.source())), _ => (x, "This call") };
                    let own = self.native_function(what).is_some();
                    self.warn(at, if own { format!("{what} has no onError, so people using the app will not know if it fails") } else { format!("{what} may fail, but nothing handles that, so people using the app will not know") }, Some(if own { "Add onError: (e) => ... and show e.message, or use await in try { ... } catch (e) { ... }" } else { "Use try { ... } catch (e) { ... } inside that function, or add .catch((e) => ...) here" }));
                }
                Ok(format!("    let _ = {c};\n"))
            }
            Statement::IfStatement(_) | Statement::ForStatement(_) | Statement::ForOfStatement(_) | Statement::ForInStatement(_) | Statement::WhileStatement(_) | Statement::DoWhileStatement(_) | Statement::SwitchStatement(_) => {
                let was = self.frame.after_return;
                let out = match s {
                    Statement::IfStatement(i) => self.if_(i),
                    Statement::SwitchStatement(x) => self.switch(x),
                    _ => self.loop_(s),
                };
                // From here on, hooks might be skipped on some renders.
                self.frame.after_return = was || contains_return(s);
                out
            }
            Statement::BreakStatement(_) | Statement::ContinueStatement(_) => self.jump(s),
            Statement::ReturnStatement(r) => self.return_(r),
            Statement::VariableDeclaration(v) => {
                if v.kind == VariableDeclarationKind::Var {
                    return self.fail(Span::new(v.span.start, v.span.start + 3), "Use const instead of var");
                }
                self.variables(v)
            }
            Statement::FunctionDeclaration(f) => {
                let l = self.fn_like(f)?;
                let Some(name) = &f.id else { return Err(()) };
                let (c, t) = self.closure(l, None)?;
                let v = self.bind(&name.name, t);
                if l.is_async && self.risky {
                    self.failing.insert(v.clone());
                }
                Ok(format!("    let {v} = {c};\n"))
            }
            Statement::ThrowStatement(t) => self.throw(t),
            // Inside of an `async` function these are dealt with before it comes to this.
            Statement::TryStatement(t) => self.fail_hint(Span::new(t.span.start, t.span.start + 3), "try/catch only works in an async function", "Nothing in a plain Recur function throws an error. For files and the network, use onError or await"),
            _ => self.fail(s.span(), "This kind of statement is not supported yet"),
        }
    }

    pub fn nested(&mut self, s: &'a Statement<'a>) -> R<String> {
        match s {
            Statement::BlockStatement(b) => self.block(&b.body),
            _ => self.scoped(|c| {
                // `scopes.len() > 1` is how hooks know they are not at the top.
                c.statement(s)
            }),
        }
    }

    fn return_(&mut self, r: &'a ReturnStatement<'a>) -> R<String> {
        if let Ret::Cleanup = self.frame.ret {
            return Ok(match &r.argument {
                None => "    return None;\n".into(),
                Some(x) => format!("    return {};\n", self.cleanup(x)?),
            });
        }
        if self.frame.task.is_some() {
            return match &r.argument {
                None => self.return_nothing(r.span),
                Some(x) => {
                    let want = match &self.frame.ret { Ret::Want(t) | Ret::Infer(Some(t)) if *t != Ty::Void => Some(t.clone()), _ => None };
                    let (c, t) = self.expr(x, want.as_ref())?;
                    self.give_back(c, t, x.span())
                }
            };
        }
        let mode = match &self.frame.ret {
            Ret::Cleanup => unreachable!(),
            Ret::Render => None,
            Ret::Want(t) => Some(Some(t.clone())),
            Ret::Infer(t) => Some(t.clone()),
        };
        match (mode, &r.argument) {
            (None, Some(x)) => Ok(format!("{}    return;\n", self.child(x)?)),
            (None, None) => self.fail_hint(r.span, "A component must return JSX", "To show nothing, use return null"),
            (Some(Some(Ty::Void)), Some(x)) => {
                let (c, _) = self.expr(x, None)?;
                Ok(format!("    let _ = {c};\n    return;\n"))
            }
            (Some(Some(Ty::Void)), None) => Ok("    return;\n".into()),
            (Some(Some(t)), Some(x)) => Ok(format!("    return {};\n", self.expr_as(x, &t)?)),
            (Some(Some(t)), None) => self.fail(r.span, format!("This must return {}", self.show(&t))),
            (Some(None), Some(x)) => {
                let (c, t) = self.expr(x, None)?;
                self.clear_return(&t, x.span())?;
                self.frame.ret = Ret::Infer(Some(t));
                Ok(format!("    return {c};\n"))
            }
            (Some(None), None) => {
                self.frame.ret = Ret::Infer(Some(Ty::Void));
                Ok("    return;\n".into())
            }
        }
    }

    pub fn variables(&mut self, v: &'a VariableDeclaration<'a>) -> R<String> {
        v.declarations.iter().map(|d| self.variable(d, v.kind)).collect()
    }
    fn variable(&mut self, d: &'a VariableDeclarator<'a>, kind: VariableDeclarationKind) -> R<String> {
        let Some(init) = &d.init else {
            let (VariableDeclarationKind::Let, Some(a)) = (kind, &d.type_annotation) else { return self.fail_hint(d.span, "A variable without a value needs a type", "Such as let label: string") };
            let t = self.annotation(a)?;
            // Without a way to be `undefined` it must be given a value before it is used.
            let (late, inside) = match &t { Ty::Opt(t, n) if Nil::Undefined.within(*n) => (false, (**t).clone()), t => (true, t.clone()) };
            let value = self.nothing(&inside);
            let BindingPattern::BindingIdentifier(i) = &d.id else { return self.fail(d.span, "This needs a value") };
            let code = self.declared(&d.id, kind, value, &t)?;
            self.frame.scopes.last_mut().unwrap().get_mut(i.name.as_str()).unwrap().late = late;
            return Ok(code);
        };
        if let Expression::CallExpression(c) = init.without_parentheses() {
            if let Expression::Identifier(i) = &c.callee {
                if self.is_use_state(&i.name) && self.local_name_free(&i.name) {
                    return self.use_state(d, c);
                }
                if self.is_hook(&i.name, "useRef") && self.local_name_free(&i.name) {
                    return self.use_ref(d, c);
                }
                if self.is_hook(&i.name, "useMemo") && self.local_name_free(&i.name) {
                    return self.use_memo(d, kind, c);
                }
                if self.is_hook(&i.name, "useCallback") && self.local_name_free(&i.name) {
                    return self.use_callback(d, kind, c);
                }
                if self.is_hook(&i.name, "useReducer") && self.local_name_free(&i.name) {
                    return self.use_reducer(d, c);
                }
            }
        }
        let want = d.type_annotation.as_ref().map(|a| self.annotation(a)).transpose()?;
        let (code, ty) = self.expr(init, want.as_ref())?;
        let (code, ty) = match want {
            Some(w) => (self.coerce(code, &ty, &w, init.span())?, w),
            None => (code, ty),
        };
        let name = d.id.span().source_text(self.source());
        self.clear_type(&ty, init.span(), &format!("{} {name}", kind.as_str()))?;
        if ty == Ty::Void {
            return self.fail(init.span(), "There is no value to keep here");
        }
        let risky = self.risky && matches!(init.without_parentheses(), Expression::ArrowFunctionExpression(f) if f.r#async);
        if let Some(left) = self.kinds.get(&self.at(init.span())).cloned() {
            self.kinds.insert(self.at(d.id.span()), left);
        }
        let tag = self.tag_value(init);
        let out = self.declared(&d.id, kind, code, &ty)?;
        if let (VariableDeclarationKind::Const, None, BindingPattern::BindingIdentifier(i)) = (kind, &d.type_annotation, &d.id) {
            self.frame.scopes.last_mut().unwrap().get_mut(i.name.as_str()).unwrap().tag = tag;
        }
        if let (true, BindingPattern::BindingIdentifier(i)) = (risky, &d.id) {
            let l = self.frame.scopes.last().unwrap()[i.name.as_str()].rust.clone();
            self.failing.insert(l);
        }
        Ok(out)
    }

    fn local_name_free(&self, name: &str) -> bool {
        !self.frame.scopes.iter().any(|s| s.contains_key(name))
    }

    pub fn hooks_allowed(&self) -> bool {
        (matches!(self.frame.ret, Ret::Render) || self.frame.in_hook)
            && self.frame.scopes.len() == 2
            && self.frame.captures.is_empty()
            && !self.frame.after_return
            && self.frame.conditional == 0
    }

    /// Runs `f` inside a conditional branch (`? :`, RHS of `&&`/`||`/`??`) where hooks cannot be called.
    pub fn branched<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        self.frame.conditional += 1;
        let r = f(self);
        self.frame.conditional -= 1;
        r
    }

    /// Compiles a `[a, b]` dependency list for `useEffect`, `useMemo` or `useCallback`.
    fn dep_list(&mut self, arg: &'a Argument<'a>, hook: &str, usage: &str) -> R<String> {
        let Some(Expression::ArrayExpression(a)) = arg.as_expression().map(|d| d.without_parentheses()) else {
            return self.fail_hint(arg.span(), format!("The second value of {hook} must be a [ ] list"), usage);
        };
        let mut out = Vec::new();
        for e in &a.elements {
            let Some(x) = e.as_expression() else { return self.fail(e.span(), "Only values can go here") };
            let (code, t) = self.expr(x, None)?;
            if t == Ty::Void || t.is_vague() || t.is_event() {
                return self.fail(x.span(), format!("This value cannot be used in the list of {hook}"));
            }
            out.push(self.dep(&code, &t));
        }
        Ok(format!("vec![{}]", out.join(", ")))
    }

    /// What an effect returns: a function to run before the next time, or nothing.
    fn cleanup(&mut self, x: &'a Expression<'a>) -> R<String> {
        let want = Ty::func(Vec::new(), Ty::Void);
        let (c, t) = self.expr(x, Some(&want))?;
        match &t {
            Ty::Void => Ok(format!("{{ let _ = {c}; None }}")),
            Ty::Func(_) => Ok(format!("Some({})", self.coerce(c, &t, &want, x.span())?)),
            Ty::Promise(_) => self.fail_hint(x.span(), "useEffect cannot return a Promise", "Add braces around it, such as useEffect(() => { load() }, [])"),
            _ => {
                let s = self.show(&t);
                self.fail_hint(x.span(), format!("useEffect can only return a cleanup function, but this returns {s}"), "Add braces around the code in useEffect, such as useEffect(() => { ... }, [])")
            }
        }
    }

    fn use_effect(&mut self, c: &'a CallExpression<'a>) -> R<String> {
        if !self.hooks_allowed() {
            return self.fail_hint(c.span, "useEffect must be at the top level of the component", "It cannot be in an if, in an inner function or after a return");
        }
        let usage = "Write useEffect(() => { ... }, [values it uses])";
        let (f, deps) = match &c.arguments[..] {
            [f] => (f, None),
            [f, d] => (f, Some(d)),
            _ => return self.fail(c.span, usage),
        };
        let like = match f.as_expression().map(|f| f.without_parentheses()) {
            Some(Expression::ArrowFunctionExpression(f)) => self.arrow_like(f)?,
            Some(Expression::FunctionExpression(f)) => self.fn_like(f)?,
            _ => return self.fail(f.span(), usage),
        };
        if like.is_async {
            return self.fail_hint(Span::new(like.span.start, like.span.start + 5), "The function of useEffect cannot be async, because what it returns is the cleanup", "Declare async function load() { ... }, then write useEffect(() => { load() }, [])");
        }
        if !like.params.items.is_empty() {
            return self.fail(like.params.span, "The function in useEffect takes no parameters");
        }
        let deps = match deps {
            None => {
                self.warn(Span::new(c.span.start, c.span.start + 9), "This useEffect has no [ ] list, so it runs again every time the screen changes", Some("Add [] to run it once at the start, or [a, b] to run it again when those values change"));
                "None".to_string()
            }
            Some(d) => format!("Some({})", self.dep_list(d, "useEffect", usage)?),
        };
        let slot = self.frame.hooks;
        self.frame.hooks += 1;
        let (clones, body) = self.owning("st", Ret::Cleanup, false, |c| match like.body {
            Body::Block(s) => Ok(format!("{}    #[allow(unreachable_code)] None\n", c.block(s)?)),
            Body::Expr(x) => c.cleanup(x),
        })?;
        Ok(format!("    {{ let d = {deps}; {clones}let f: EffectFn = Rc::new(move |st: &mut Store| -> Option<Task> {{\n{body}}}); cx.use_effect({slot}, d, f); }}\n"))
    }

    fn use_state(&mut self, d: &'a VariableDeclarator<'a>, c: &'a CallExpression<'a>) -> R<String> {
        if !self.hooks_allowed() {
            return self.fail_hint(c.span, "useState must be at the top level of the component", "It cannot be in an if, in an inner function or after a return");
        }
        let names = match &d.id {
            BindingPattern::ArrayPattern(a) if a.rest.is_none() && (1..=2).contains(&a.elements.len()) => {
                let mut v = Vec::new();
                for e in &a.elements {
                    match e {
                        Some(BindingPattern::BindingIdentifier(i)) => v.push(Some(i.name.to_string())),
                        None => v.push(None),
                        _ => return self.fail(a.span, "Write const [value, setValue] = useState(...)"),
                    }
                }
                v
            }
            _ => return self.fail(d.id.span(), "Write const [value, setValue] = useState(...)"),
        };
        let [arg] = &c.arguments[..] else { return self.fail_hint(c.span, "useState needs one initial value", "Such as useState(0)") };
        let Some(arg) = arg.as_expression() else { return self.fail(c.span, "... cannot be used here") };
        let want = match c.type_arguments.as_ref().map(|t| &t.params[..]) {
            Some([t]) => Some(self.ty(t)?),
            Some(_) => return self.fail(c.span, "useState takes one type"),
            None => None,
        };
        // Both useState(value) and useState(() => value) only run once.
        let st = std::mem::replace(&mut self.frame.st, "st");
        let r = match arg.without_parentheses() {
            Expression::ArrowFunctionExpression(f) if f.params.items.is_empty() => {
                let l = self.arrow_like(f)?;
                self.inline_fn(l, &[], want.as_ref()).map(|(c, t)| (format!("({c})(st)"), t))
            }
            x => self.expr(x, want.as_ref()),
        };
        self.frame.st = st;
        let (code, ty) = r?;
        let (code, ty) = match want {
            Some(w) => (self.coerce(code, &ty, &w, arg.span())?, w),
            None => (code, ty),
        };
        if ty.is_vague() {
            let s = self.show(&ty);
            return if ty == Ty::EmptyArray {
                self.fail_hint(arg.span(), "This does not say what the empty list holds", "Name the type too, such as useState<string[]>([])")
            } else {
                self.fail_hint(arg.span(), format!("This does not say what it holds other than {s}"), format!("Name the type too, such as useState<string | {s}>({s})"))
            };
        }
        if ty.is_event() || ty == Ty::Void {
            return self.fail(arg.span(), "This value cannot be kept in state");
        }
        let slot = self.frame.hooks;
        self.frame.hooks += 1;
        let rt = self.rust(&ty);
        let value = names[0].as_ref().map_or("_".into(), |n| self.bind(n, ty.clone()));
        let setter = names.get(1).cloned().flatten().map_or("_".into(), |n| self.bind(&n, Ty::Setter(std::rc::Rc::new(ty))));
        Ok(format!("    let ({value}, {setter}) = cx.use_state::<{rt}>({slot}, |st| {code});\n"))
    }

    /// `const x = useMemo(() => compute(), [deps])`
    fn use_memo(&mut self, d: &'a VariableDeclarator<'a>, kind: VariableDeclarationKind, c: &'a CallExpression<'a>) -> R<String> {
        if !self.hooks_allowed() {
            return self.fail_hint(c.span, "useMemo must be at the top level of the component", "It cannot be in an if, in an inner function or after a return");
        }
        let usage = "Write const value = useMemo(() => ..., [values it uses])";
        let [f, deps_arg] = &c.arguments[..] else { return self.fail_hint(c.span, "useMemo needs a function and a [ ] list", usage) };
        let like = match f.as_expression().map(|f| f.without_parentheses()) {
            Some(Expression::ArrowFunctionExpression(f)) => self.arrow_like(f)?,
            Some(Expression::FunctionExpression(f)) => self.fn_like(f)?,
            _ => return self.fail_hint(f.span(), "The first value of useMemo must be a function", usage),
        };
        if like.is_async {
            return self.fail_hint(Span::new(like.span.start, like.span.start + 5), "The function of useMemo cannot be async", "Run async work in useEffect and store its result with useState");
        }
        if !like.params.items.is_empty() {
            return self.fail(like.params.span, "The function in useMemo takes no parameters");
        }
        let want = match (c.type_arguments.as_ref().map(|t| &t.params[..]), &d.type_annotation) {
            (Some([t]), _) => Some(self.ty(t)?),
            (Some(_), _) => return self.fail(c.span, "useMemo takes one type"),
            (None, Some(a)) => Some(self.annotation(a)?),
            (None, None) => None,
        };
        let deps = self.dep_list(deps_arg, "useMemo", usage)?;
        let st = std::mem::replace(&mut self.frame.st, "st");
        let r = self.inline_fn(like, &[], want.as_ref());
        self.frame.st = st;
        let (fn_code, ty) = r?;
        let (call_code, ty) = match want {
            Some(w) => (self.coerce(format!("({fn_code})(st)"), &ty, &w, f.span())?, w),
            None => (format!("({fn_code})(st)"), ty),
        };
        if ty.is_vague() {
            let s = self.show(&ty);
            return if ty == Ty::EmptyArray {
                self.fail_hint(f.span(), "This does not say what the empty list holds", "Name the type too, such as useMemo<string[]>(() => [], [])")
            } else {
                self.fail_hint(f.span(), format!("This does not say what it holds other than {s}"), format!("Name the type too, such as useMemo<string | {s}>(() => {s}, [])"))
            };
        }
        if ty.is_event() || ty == Ty::Void {
            return self.fail(f.span(), "This value cannot be kept in useMemo");
        }
        let slot = self.frame.hooks;
        self.frame.hooks += 1;
        let rt = self.rust(&ty);
        self.declared(&d.id, kind, format!("cx.use_memo::<{rt}>({slot}, {deps}, |st| {call_code})"), &ty)
    }

    /// `const fn = useCallback((...) => ..., [deps])`
    fn use_callback(&mut self, d: &'a VariableDeclarator<'a>, kind: VariableDeclarationKind, c: &'a CallExpression<'a>) -> R<String> {
        if !self.hooks_allowed() {
            return self.fail_hint(c.span, "useCallback must be at the top level of the component", "It cannot be in an if, in an inner function or after a return");
        }
        let usage = "Write const fn = useCallback((...) => ..., [values it uses])";
        let [f_arg, deps_arg] = &c.arguments[..] else { return self.fail_hint(c.span, "useCallback needs a function and a [ ] list", usage) };
        let Some(f_expr) = f_arg.as_expression() else { return self.fail(f_arg.span(), "... cannot be used here") };
        let want = match (c.type_arguments.as_ref().map(|t| &t.params[..]), &d.type_annotation) {
            (Some([t]), _) => Some(self.ty(t)?),
            (Some(_), _) => return self.fail(c.span, "useCallback takes one type"),
            (None, Some(a)) => Some(self.annotation(a)?),
            (None, None) => None,
        };
        let deps = self.dep_list(deps_arg, "useCallback", usage)?;
        let (code, ty) = self.expr(f_expr, want.as_ref())?;
        let (code, ty) = match want {
            Some(w) => (self.coerce(code, &ty, &w, f_expr.span())?, w),
            None => (code, ty),
        };
        if !matches!(ty, Ty::Func(_)) {
            return self.fail_hint(f_expr.span(), "The first value of useCallback must be a function", usage);
        }
        let risky = self.risky && matches!(f_expr.without_parentheses(), Expression::ArrowFunctionExpression(f) if f.r#async);
        let slot = self.frame.hooks;
        self.frame.hooks += 1;
        let rt = self.rust(&ty);
        let out = self.declared(&d.id, kind, format!("cx.use_memo::<{rt}>({slot}, {deps}, |_st| {code})"), &ty)?;
        if let (true, BindingPattern::BindingIdentifier(i)) = (risky, &d.id) {
            let l = self.frame.scopes.last().unwrap()[i.name.as_str()].rust.clone();
            self.failing.insert(l);
        }
        Ok(out)
    }

    /// `const [state, dispatch] = useReducer(reducer, initial)` and `useReducer(reducer, arg, init)`
    fn use_reducer(&mut self, d: &'a VariableDeclarator<'a>, c: &'a CallExpression<'a>) -> R<String> {
        if !self.hooks_allowed() {
            return self.fail_hint(c.span, "useReducer must be at the top level of the component", "It cannot be in an if, in an inner function or after a return");
        }
        let usage = "Write const [state, dispatch] = useReducer(reducer, initialState)";
        let names = match &d.id {
            BindingPattern::ArrayPattern(a) if a.rest.is_none() && (1..=2).contains(&a.elements.len()) => {
                let mut v = Vec::new();
                for e in &a.elements {
                    match e {
                        Some(BindingPattern::BindingIdentifier(i)) => v.push(Some(i.name.to_string())),
                        None => v.push(None),
                        _ => return self.fail(a.span, usage),
                    }
                }
                v
            }
            _ => return self.fail(d.id.span(), usage),
        };
        let (red_arg, init_arg, init_fn_arg) = match &c.arguments[..] {
            [r, i] => (r, i, None),
            [r, i, f] => (r, i, Some(f)),
            _ => return self.fail_hint(c.span, "useReducer needs a reducer and an initial value", usage),
        };
        let Some(red_expr) = red_arg.as_expression() else { return self.fail(red_arg.span(), "... cannot be used here") };
        let Some(init_expr) = init_arg.as_expression() else { return self.fail(init_arg.span(), "... cannot be used here") };
        let init_fn_expr = match init_fn_arg {
            Some(a) => Some(a.as_expression().ok_or_else(|| self.report(a.span(), "... cannot be used here", None))?),
            None => None,
        };
        let (want_state, want_action) = match c.type_arguments.as_ref().map(|t| &t.params[..]) {
            Some([s]) => (Some(self.ty(s)?), None),
            Some([s, a]) => (Some(self.ty(s)?), Some(self.ty(a)?)),
            Some(_) => return self.fail(c.span, "useReducer takes one or two types"),
            None => (None, None),
        };

        // Compile initial state helper.
        let compile_init = |this: &mut Self, want_s: Option<&Ty>| -> R<(String, Ty)> {
            let st = std::mem::replace(&mut this.frame.st, "st");
            let res = match init_fn_expr {
                None => this.expr(init_expr, want_s),
                Some(init_f) => {
                    let (a_code, a_ty) = this.expr(init_expr, None)?;
                    match init_f.without_parentheses() {
                        Expression::ArrowFunctionExpression(f) => {
                            let l = this.arrow_like(f)?;
                            this.inline_fn(l, &[a_ty], want_s).map(|(c, t)| (format!("{{ let a = {a_code}; ({c})(st, a) }}"), t))
                        }
                        Expression::FunctionExpression(f) => {
                            let l = this.fn_like(f)?;
                            this.inline_fn(l, &[a_ty], want_s).map(|(c, t)| (format!("{{ let a = {a_code}; ({c})(st, a) }}"), t))
                        }
                        _ => {
                            let want_f = want_s.map(|s| Ty::func(vec![a_ty.clone()], s.clone()));
                            let (f_code, f_ty) = this.expr(init_f, want_f.as_ref())?;
                            match f_ty {
                                Ty::Func(ft) if ft.params.len() == 1 => {
                                    let a_code = this.coerce(a_code, &a_ty, &ft.params[0], init_expr.span())?;
                                    Ok((format!("{{ let f = {f_code}; let a = {a_code}; f(st, a) }}"), ft.ret.clone()))
                                }
                                _ => this.fail(init_f.span(), "The third value of useReducer must be a function taking one value"),
                            }
                        }
                    }
                }
            };
            this.frame.st = st;
            res
        };

        // If an inline reducer omits its state parameter type, infer state from the initial value first.
        let inline_missing_first = match red_expr.without_parentheses() {
            Expression::ArrowFunctionExpression(f) => f.params.items.first().is_some_and(|p| p.type_annotation.is_none()),
            Expression::FunctionExpression(f) => f.params.items.first().is_some_and(|p| p.type_annotation.is_none()),
            _ => false,
        };
        let (init_code, init_ty, red_code, red_ty) = if let (Some(s), Some(a)) = (&want_state, &want_action) {
            let want_red = Ty::func(vec![s.clone(), a.clone()], s.clone());
            let (rc, rt) = self.expr(red_expr, Some(&want_red))?;
            let rc = self.coerce(rc, &rt, &want_red, red_expr.span())?;
            let (ic, it) = compile_init(self, Some(s))?;
            (ic, it, rc, want_red)
        } else if inline_missing_first {
            let (ic, it) = compile_init(self, want_state.as_ref())?;
            let (ic, s_ty) = match &want_state {
                Some(w) => (self.coerce(ic, &it, w, init_expr.span())?, w.clone()),
                None => (ic, it),
            };
            let second_ty = match red_expr.without_parentheses() {
                Expression::ArrowFunctionExpression(f) => f.params.items.get(1).and_then(|p| p.type_annotation.as_ref()).map(|a| self.annotation(a)).transpose()?,
                Expression::FunctionExpression(f) => f.params.items.get(1).and_then(|p| p.type_annotation.as_ref()).map(|a| self.annotation(a)).transpose()?,
                _ => None,
            };
            let want_red = second_ty.map(|a_ty| Ty::func(vec![s_ty.clone(), a_ty], s_ty.clone()));
            let (rc, rt) = self.expr(red_expr, want_red.as_ref())?;
            (ic, s_ty, rc, rt)
        } else {
            let (rc, rt) = self.expr(red_expr, None)?;
            let want_s = match (&want_state, &rt) {
                (Some(s), _) => Some(s.clone()),
                (None, Ty::Func(ft)) if ft.params.len() == 2 => Some(ft.params[0].clone()),
                _ => None,
            };
            let (ic, it) = compile_init(self, want_s.as_ref())?;
            (ic, it, rc, rt)
        };

        let Ty::Func(ft) = &red_ty else {
            return self.fail_hint(red_expr.span(), "The first value of useReducer must be a function", "Write (state, action) => newState");
        };
        if ft.params.len() != 2 {
            return self.fail_hint(red_expr.span(), format!("A reducer takes 2 values (state and action), but this takes {}", ft.params.len()), "Write (state, action) => newState");
        }
        let state_ty = want_state.unwrap_or_else(|| ft.params[0].clone());
        let action_ty = want_action.unwrap_or_else(|| ft.params[1].clone());
        let want_red = Ty::func(vec![state_ty.clone(), action_ty.clone()], state_ty.clone());
        let red_code = self.coerce(red_code, &red_ty, &want_red, red_expr.span())?;
        let init_code = self.coerce(init_code, &init_ty, &state_ty, init_expr.span())?;
        if state_ty.is_vague() {
            let s = self.show(&state_ty);
            return self.fail_hint(init_expr.span(), format!("This does not say what the state holds other than {s}"), "Give the reducer or useReducer a type, such as useReducer<string[], Action>(...)");
        }
        if state_ty.is_event() || state_ty == Ty::Void {
            return self.fail(init_expr.span(), "This value cannot be kept in state");
        }
        let slot = self.frame.hooks;
        self.frame.hooks += 1;
        let (rs, ra) = (self.rust(&state_ty), self.rust(&action_ty));
        let state = names[0].as_ref().map_or("_".into(), |n| self.bind(n, state_ty.clone()));
        let dispatch = names.get(1).cloned().flatten().map_or("_".into(), |n| self.bind(&n, Ty::Dispatch(std::rc::Rc::new(state_ty), std::rc::Rc::new(action_ty))));
        Ok(format!("    let ({state}, {dispatch}) = cx.use_reducer::<{rs}, {ra}>({slot}, |st| {init_code}, {red_code});\n"))
    }

    /// `const r = useRef(value)` and `const r = useRef<HTMLInputElement>(null)`
    fn use_ref(&mut self, d: &'a VariableDeclarator<'a>, c: &'a CallExpression<'a>) -> R<String> {
        if !self.hooks_allowed() {
            return self.fail_hint(c.span, "useRef must be at the top level of the component", "It cannot be in an if, in an inner function or after a return");
        }
        let BindingPattern::BindingIdentifier(id) = &d.id else { return self.fail(d.id.span(), "Write const timer = useRef(0)") };
        let arg = match &c.arguments[..] { [] => None, [a] => a.as_expression(), _ => return self.fail(c.span, "useRef needs one initial value") };
        let empty = arg.map_or(true, |a| matches!(a.without_parentheses(), Expression::NullLiteral(_)));
        let slot = self.frame.hooks;
        let want = match c.type_arguments.as_ref().map(|t| &t.params[..]) {
            Some([t]) if self.is_element(t) => {
                if !empty {
                    return self.fail_hint(arg.unwrap().span(), "The ref of a tag must start as null", "Such as useRef<HTMLInputElement>(null)");
                }
                self.frame.hooks += 1;
                let v = self.bind(&id.name, Ty::NodeRef);
                return Ok(format!("    let ({v}, _) = cx.use_state::<NodeRef>({slot}, |st| NodeRef::new());\n"));
            }
            Some([t]) => Some(self.ty(t)?),
            Some(_) => return self.fail(c.span, "useRef takes one type"),
            None => None,
        };
        let Some(arg) = arg.filter(|_| !empty || matches!(want, Some(Ty::Opt(..)))) else {
            return self.fail_hint(c.span, "This ref must say which tag it is for, or have an initial value", "For a tag, write useRef<HTMLInputElement>(null). To keep a value, write useRef(0) or useRef<number | null>(null)");
        };
        let st = std::mem::replace(&mut self.frame.st, "st");
        let r = self.expr(arg, want.as_ref());
        self.frame.st = st;
        let (code, ty) = r?;
        let (code, ty) = match want { Some(w) => (self.coerce(code, &ty, &w, arg.span())?, w), None => (code, ty) };
        if ty.is_vague() {
            return self.fail_hint(arg.span(), "This does not say what the ref holds", "Name the type too, such as useRef<string[]>([]) or useRef<string | null>(null)");
        }
        if ty.is_event() || ty == Ty::Void {
            return self.fail(arg.span(), "This value cannot be kept in a ref");
        }
        self.frame.hooks += 1;
        let rt = self.rust(&ty);
        let v = self.bind(&id.name, Ty::Ref(std::rc::Rc::new(ty)));
        Ok(format!("    let ({v}, _) = cx.use_state::<Ref<{rt}>>({slot}, |st| Ref::new({code}));\n"))
    }
}

/// Whether a function name follows React's custom hook naming convention (`useXxx`).
pub fn is_hook_name(name: &str) -> bool {
    name.starts_with("use") && name[3..].starts_with(|c: char| c.is_uppercase())
}

pub fn contains_return(s: &Statement) -> bool {
    match s {
        Statement::ReturnStatement(_) => true,
        Statement::BlockStatement(b) => b.body.iter().any(contains_return),
        Statement::TryStatement(t) => t.block.body.iter().any(contains_return) || t.handler.as_ref().is_some_and(|h| h.body.body.iter().any(contains_return)),
        Statement::IfStatement(i) => contains_return(&i.consequent) || i.alternate.as_ref().map_or(false, contains_return),
        Statement::ForStatement(f) => contains_return(&f.body),
        Statement::ForOfStatement(f) => contains_return(&f.body),
        Statement::ForInStatement(f) => contains_return(&f.body),
        Statement::WhileStatement(w) => contains_return(&w.body),
        Statement::DoWhileStatement(w) => contains_return(&w.body),
        Statement::SwitchStatement(x) => x.cases.iter().any(|c| c.consequent.iter().any(contains_return)),
        _ => false,
    }
}
