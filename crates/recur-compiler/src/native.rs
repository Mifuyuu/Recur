//! Files and native commands: `loadData`, `startTask`, `command<...>` and the permissions they need.
use crate::diag::{closest, Diag, Level};
use crate::types::{ident, Nil, Ty};
use crate::ui::{Compiler, Sig, R};
use crate::Config;
use oxc_ast::ast::*;
use oxc_span::{GetSpan, Span};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Everything besides hooks and types that can be imported from "recur".
pub const FUNCTIONS: [&str; 33] = ["minimizeWindow", "maximizeWindow", "closeWindow", "setTheme", "openImage", "keepImage", "checkUpdate", "installUpdate", "appVersion", "fetchJson", "fetchText", "loadData", "saveData", "readText", "writeText", "deleteFile", "listFiles", "command", "startTask", "noTask", "showMenu", "openFile", "openFiles", "openFolder", "listFolder", "readFolderFile", "noFolder", "saveFile", "saveFileAs", "noFile", "readClipboard", "writeClipboard", "openUrl"];

struct Command {
    name: String,
    input: Ty,
    output: Ty,
    event: Ty,
    /// `None` for the app's own `native/mod.rs`, `Some(idx)` for a local package's `native/mod.rs`.
    source: Option<usize>,
}

#[derive(Default)]
pub struct Native {
    permissions: Vec<String>,
    used: BTreeSet<String>,
    has_id: bool,
    /// `fetchJson` or `fetchText` is used somewhere.
    pub network: bool,
    /// The app can show pictures that did not come with it.
    pub pictures: bool,
    /// Some `<img>` gets its `src` from data, and nobody can tell what that will be.
    unknown_picture: bool,
    /// `checkUpdate` or `installUpdate` is used somewhere.
    pub update: bool,
    has_update: bool,
    version: String,
    config: PathBuf,
    /// `native/mod.rs` of the app.
    code: PathBuf,
    /// `(package_name, optional native/mod.rs)` for each configured local package.
    pkg_codes: Vec<(String, Option<PathBuf>)>,
    commands: Vec<Command>,
    /// The caller wants a `Task`, not something to wait for.
    keep: bool,
    /// The `Later` that the call being read gives back, and what it brings.
    promised: Option<(String, Ty)>,
    /// Object types that go to and from files.
    json: BTreeSet<usize>,
    /// Object types that native commands see, for the app (`None`) and for each package apart.
    plain: BTreeSet<(Option<usize>, usize)>,
}

impl Native {
    pub fn set(&mut self, dir: &Path, c: &Config) {
        self.permissions = c.permissions.clone();
        self.has_id = !c.id.is_empty();
        self.has_update = c.update.is_some();
        self.version = c.version.clone();
        self.config = dir.join("recur.json");
        self.code = dir.join("native").join("mod.rs");
        self.pkg_codes = c.packages.iter().map(|p| (p.name.clone(), p.native.clone())).collect();
    }
    pub fn has_commands(&self) -> bool {
        !self.commands.is_empty()
    }
    /// Every `native/mod.rs` file (app and packages) used by commands.
    pub fn files(&self) -> Vec<PathBuf> {
        let mut out = Vec::new();
        if self.commands.iter().any(|c| c.source.is_none()) {
            out.push(self.code.clone());
        }
        for c in &self.commands {
            if let Some(pkg) = c.source {
                if let Some(p) = self.pkg_codes.get(pkg).and_then(|(_, p)| p.as_ref()) {
                    if !out.contains(p) {
                        out.push(p.clone());
                    }
                }
            }
        }
        out
    }
}

/// `words.count`
fn command_name(n: &str) -> bool {
    n.len() <= 64 && n.split('.').all(|p| p.starts_with(|c: char| c.is_ascii_lowercase()) && p.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()))
}
pub fn known_permission(p: &str) -> bool {
    matches!(p, "files:read" | "files:write" | "dialog:open" | "dialog:save" | "clipboard:read" | "clipboard:write")
        || p.strip_prefix("command:").is_some_and(command_name)
        || p.strip_prefix("network:").is_some_and(recur_native::net::address::can_declare)
        || p.strip_prefix("open:").is_some_and(recur_native::open::can_declare)
}
/// `words.count` is `words_count` in Rust, and its types start with `WordsCount`.
fn rust_name(n: &str) -> String {
    n.replace('.', "_")
}
fn type_name(n: &str) -> String {
    n.split('.').map(|p| p[..1].to_uppercase() + &p[1..]).collect()
}
/// A field of a native type. Words that Rust keeps for itself need a mark in front.
fn field(n: &str) -> String {
    const KEPT: [&str; 48] = [
        "as", "break", "const", "continue", "else", "enum", "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "static", "struct", "trait", "true",
        "type", "unsafe", "use", "where", "while", "async", "await", "dyn", "abstract", "become", "box", "do", "final", "macro", "override", "priv", "typeof", "unsized", "virtual", "yield", "try", "gen",
    ];
    // These four cannot be marked.
    if matches!(n, "self" | "Self" | "super" | "crate") {
        return format!("{n}_");
    }
    if KEPT.contains(&n) { format!("r#{n}") } else { ident(n) }
}

impl<'a> Compiler<'a> {
    pub fn error_type(&mut self) -> Ty {
        self.object_type(Some("CommandError".into()), vec![("code".into(), Ty::Str), ("message".into(), Ty::Str), ("status".into(), Ty::Num), ("body".into(), Ty::Str)], Vec::new())
    }
    pub fn info_type(&mut self) -> Ty {
        self.object_type(Some("FileInfo".into()), vec![("recovered".into(), Ty::Bool), ("readOnly".into(), Ty::Bool)], Vec::new())
    }

    pub fn header_type(&mut self) -> Ty {
        self.object_type(Some("Header".into()), vec![("name".into(), Ty::Str), ("value".into(), Ty::Str)], Vec::new())
    }

    pub fn reply_type(&mut self) -> Ty {
        let h = self.header_type();
        self.object_type(Some("Reply".into()), vec![("status".into(), Ty::Num), ("url".into(), Ty::Str), ("headers".into(), Ty::array(h))], Vec::new())
    }

    /// What `await openFile()` brings.
    fn opened_type(&mut self) -> Ty {
        self.object_type(Some("OpenedFile".into()), vec![("file".into(), Ty::File), ("text".into(), Ty::Str)], Vec::new())
    }
    fn image_type(&mut self) -> Ty {
        self.object_type(Some("PickedImage".into()), vec![("src".into(), Ty::Str), ("name".into(), Ty::Str), ("width".into(), Ty::Num), ("height".into(), Ty::Num)], Vec::new())
    }
    fn update_type(&mut self) -> Ty {
        self.object_type(Some("Update".into()), vec![("available".into(), Ty::Bool), ("version".into(), Ty::Str), ("notes".into(), Ty::Str), ("size".into(), Ty::Num)], Vec::new())
    }
    /// Types of "recur" by their names, besides the ones that every app has.
    pub fn type_of_ours(&mut self, name: &str) -> Option<Ty> {
        match name { "OpenedFile" => Some(self.opened_type()), "PickedImage" => Some(self.image_type()), "Update" => Some(self.update_type()), _ => None }
    }

    /// The function from "recur" that this name stands for here.
    pub fn native_function(&self, name: &str) -> Option<&'static str> {
        FUNCTIONS.into_iter().find(|f| self.is_hook(name, f))
    }

    /// Reports a permission that the code of a package uses without listing it. What the app may do does not count for it.
    fn unlisted(&mut self, permission: &str, what: &str, hint: Option<&str>, span: Span) -> bool {
        let Some(p) = self.current_package().map(|i| &self.packages[i]).filter(|p| !p.permissions.iter().any(|x| x == permission)) else { return false };
        let message = format!("{what} needs the permission {permission}, but the package {:?} does not list it", p.name);
        let add = format!("dd \"{permission}\" to permissions in the recur-package.json of the package");
        self.report(span, message, Some(hint.map_or(format!("A{add}"), |h| format!("{h}, or a{add}"))));
        true
    }

    fn need(&mut self, permission: &str, what: &str, span: Span) {
        self.native.used.insert(permission.into());
        if self.unlisted(permission, what, None, span) {
            return;
        }
        if !self.native.permissions.iter().any(|p| p == permission) {
            self.report(span, format!("{what} needs the permission {permission}"), Some(format!("Add \"permissions\": [\"{permission}\"] to recur.json if the app should be able to do this")));
        } else if permission.starts_with("files:") && !self.native.has_id {
            self.report(span, "An app that keeps files needs an id in recur.json", Some("Such as \"id\": \"my-notes\". It names the folder that holds the app's data, so do not change it later".into()));
        }
    }

    /// Marks the types inside `t` for going through JSON or to native code, or says why they cannot.
    pub(crate) fn portable(&mut self, t: &Ty, json: bool, span: Span) -> R<()> {
        match t {
            Ty::Num | Ty::Str | Ty::Bool => Ok(()),
            Ty::Array(t) | Ty::Opt(t, _) => self.portable(t, json, span),
            Ty::Dict(t) if json => match **t {
                Ty::Opt(_, Nil::Undefined | Nil::Both) => self.fail_hint(span, format!("{} cannot be used here, because JSON has no undefined", self.show(t)), "Leave the key out, or use null"),
                _ => self.portable(t, json, span),
            },
            Ty::Object(i) => {
                let package = self.current_package();
                if !(if json { self.native.json.insert(*i) } else { self.native.plain.insert((package, *i)) }) {
                    return Ok(());
                }
                if !json && self.holds_itself(*i) {
                    return self.fail_hint(span, "A type that contains itself cannot be sent to a Rust command", "Use a list instead, such as children: Node[]");
                }
                for (_, t) in self.objects[*i].fields.clone() {
                    self.portable(&t, json, span)?;
                }
                Ok(())
            }
            Ty::Date => self.fail_hint(span, "Date cannot be used here", "Use a string with date.toISOString(), and read it back with new Date(text)"),
            _ => {
                let s = self.show(t);
                self.fail_hint(span, format!("{s} cannot be used here"), "Available: number, string, boolean, and lists and { ... } of these")
            }
        }
    }

    // ---- calls ----

    /// The last argument, `{ onDone: ..., onError: ... }`: code for each callback, as `Option<Rc<dyn Fn>>`.
    fn callbacks(&mut self, name: &str, call: Span, arg: Option<&&'a Expression<'a>>, known: &[(&str, Vec<Ty>)]) -> R<Vec<String>> {
        self.options(name, call, arg, known, &[]).map(|o| o.0)
    }
    /// The same with other settings beside the callbacks. Returns those as they are written.
    #[allow(clippy::type_complexity)]
    fn options(&mut self, name: &str, call: Span, arg: Option<&&'a Expression<'a>>, known: &[(&str, Vec<Ty>)], extra: &[&'static str]) -> R<(Vec<String>, Vec<(&'static str, &'a Expression<'a>)>)> {
        let mut settings = Vec::new();
        let mut out = vec!["None".to_string(); known.len()];
        let mut has_error = false;
        let mut has_done = false;
        if let Some(e) = arg {
            let names: Vec<&str> = extra.iter().copied().chain(known.iter().map(|k| k.0)).collect();
            let Expression::ObjectExpression(o) = e.without_parentheses() else {
                return self.fail_hint(e.span(), format!("The last value of {name} must be {{ ... }}"), format!("It can have: {}", names.join(", ")));
            };
            for p in &o.properties {
                let ObjectPropertyKind::ObjectProperty(p) = p else { return self.fail(p.span(), "... is not supported here yet") };
                if p.computed || p.method || p.kind != PropertyKind::Init {
                    return self.fail_hint(p.span, "Write it as name: function", "Such as onDone: () => setSaved(true)");
                }
                let key = crate::types::key_name(&p.key).unwrap_or_default();
                let Some(i) = names.iter().position(|n| *n == key) else {
                    let near = closest(&key, names.iter().copied()).map(|k| format!("Did you mean {k}?")).unwrap_or(format!("It can have: {}", names.join(", ")));
                    return self.fail_hint(p.key.span(), format!("{name} has no {key}"), near);
                };
                let Some(i) = i.checked_sub(extra.len()) else {
                    settings.push((extra[i], &p.value));
                    continue;
                };
                has_error |= key == "onError";
                has_done |= key == "onDone";
                let t = Ty::func(known[i].1.clone(), Ty::Void);
                let (c, rt) = (self.expr_as(&p.value, &t)?, self.rust(&t));
                out[i] = format!("{{ let f: {rt} = {c}; Some(f) }}");
            }
        }
        if let (false, false, false, Some(i)) = (has_error, has_done, self.native.keep, known.iter().position(|k| k.0 == "onDone")) {
            // Nobody is told by a callback, so it can be waited for.
            let l = format!("p{}", self.next());
            let given = known[i].1.clone();
            let (value, t) = match &given[..] {
                [] => ("()".to_string(), Ty::Void),
                [Ty::File, Ty::Str] => {
                    let t = self.opened_type();
                    (format!("{} {{ f_file: a0, f_text: a1 }}", self.rust(&t)), t)
                }
                [t, ..] => ("a0".to_string(), t.clone()),
            };
            for (k, value, how) in [("onDone", value, "resolve"), ("onError", "Trouble { code: a0.f_code, message: a0.f_message, status: a0.f_status, body: a0.f_body }".into(), "reject")] {
                let Some(i) = known.iter().position(|x| x.0 == k) else { continue };
                let rt = self.rust(&Ty::func(known[i].1.clone(), Ty::Void));
                let args: String = known[i].1.iter().enumerate().map(|(i, t)| format!(", a{i}: {}", self.rust(t))).collect();
                out[i] = format!("{{ let l = {l}.clone(); let f: {rt} = Rc::new(move |st: &mut Store{args}| {{ l.{how}(st, {value}); }}); Some(f) }}");
            }
            self.native.promised = Some((l, t));
        } else if !has_error {
            self.warn(call, format!("This {name} has no onError, so people using the app will not know if it fails"), Some("Add onError: (e) => ... and show e.message"));
        }
        Ok((out, settings))
    }

    /// `openFile`, `saveFile` and `saveFileAs`: files that somebody chooses in the system's window.
    fn chosen_file(&mut self, name: &'static str, c: &'a CallExpression<'a>, args: &[&'a Expression<'a>]) -> R<(String, Ty)> {
        let head = Span::new(c.span.start, c.callee.span().end);
        self.need(if matches!(name, "openFile" | "openFiles") { "dialog:open" } else { "dialog:save" }, name, head);
        let (need, usage) = match name {
            "openFiles" => (0, "openFiles({ types: [\".txt\"], onDone: (files) => ..., onError: (e) => ... })"),
            "openFile" => (0, "openFile({ types: [\".txt\"], onDone: (file, text) => ..., onError: (e) => ... })"),
            "saveFile" => (2, "saveFile(file, text, { onDone: () => ..., onError: (e) => ... })"),
            _ => (2, "saveFileAs(\"suggested-name.txt\", text, { onDone: (file) => ..., onError: (e) => ... })"),
        };
        if args.len() < need || args.len() > need + 1 {
            return self.fail_hint(c.span, format!("{name} expects {need} to {} values, but got {}", need + 1, args.len()), format!("Write {usage}"));
        }
        let mut lets = String::new();
        if need > 0 {
            if let (Expression::StringLiteral(s), "saveFileAs") = (args[0].without_parentheses(), name) {
                if s.value.as_str().map_or(true, |s| !recur_native::name::check(s).is_ok_and(|p| p.len() == 1)) {
                    return self.fail_hint(args[0].span(), "This file name cannot be used", "Give only a name, such as \"note.txt\". The person using the app chooses the folder");
                }
            }
            let first = self.expr_as(args[0], &if name == "saveFile" { Ty::File } else { Ty::Str })?;
            let text = self.expr_as(args[1], &Ty::Str)?;
            lets = format!("let n = {first}; let d = {text}; ");
        }
        let opened = self.opened_type();
        let done = match name { "openFile" => vec![Ty::File, Ty::Str], "openFiles" => vec![Ty::array(opened.clone())], "saveFile" => vec![], _ => vec![Ty::File] };
        let extra: &[&'static str] = if name == "saveFile" { &["overwrite"] } else { &["types"] };
        let error = self.error_type();
        let (f, settings) = self.options(name, head, args.get(need), &[("onDone", done.clone()), ("onError", vec![error])], extra)?;
        let (mut types, mut overwrite) = (Vec::new(), "false".to_string());
        for (k, v) in settings {
            if k == "overwrite" {
                overwrite = self.expr_as(v, &Ty::Bool)?;
                continue;
            }
            let like = "Such as types: [\".txt\", \".md\"]";
            let Expression::ArrayExpression(a) = v.without_parentheses() else { return self.fail_hint(v.span(), "types must be a list of file extensions", like) };
            for x in &a.elements {
                match x.as_expression().map(|x| x.without_parentheses()) {
                    Some(Expression::StringLiteral(s)) if s.value.as_str().is_some_and(recur_native::dialog::is_type) => types.push(s.value.as_str().unwrap().to_string()),
                    _ => return self.fail_hint(x.span(), "A file extension must be written right here and start with a dot", like),
                }
            }
        }
        let (st, fail) = (self.frame.st, self.fail_code("fail"));
        let (call, on_done) = match name {
            "openFile" => (format!("open_file(&{types:?}, "), "done.map(|f| Box::new(move |st: &mut Store, p: PickedFile, t: Str| f(st, p, t)) as Box<dyn FnOnce(&mut Store, PickedFile, Str)>)".into()),
            "openFiles" => {
                let o = self.rust(&opened);
                (format!("open_files(&{types:?}, "), format!("done.map(|f| Box::new(move |st: &mut Store, v: Vec<native::Opened>| f(st, Rc::new(v.into_iter().map(|x| {o} {{ f_file: x.file, f_text: x.text }}).collect()))) as native::Done<Vec<native::Opened>>)"))
            }
            "saveFile" => (format!("save_file(n, d, {overwrite}, "), "done.map(|f| Box::new(move |st: &mut Store, _: ()| f(st)) as native::Done<()>)".into()),
            _ => (format!("save_file_as(n, d, &{types:?}, "), "done.map(|f| Box::new(move |st: &mut Store, p: PickedFile| f(st, p)) as native::Done<PickedFile>)".into()),
        };
        Ok((format!("{{ {lets}let done = {}; let fail = {}; {st}.{call}{on_done}, {fail}) }}", typed(&f[0], &self.rust(&Ty::func(done, Ty::Void))), typed_fail(self, &f[1])), Ty::Task))
    }

    /// `openFolder`, `listFolder` and `readFolderFile`: a folder that somebody chose in the system's window.
    fn chosen_folder(&mut self, name: &'static str, c: &'a CallExpression<'a>, args: &[&'a Expression<'a>]) -> R<(String, Ty)> {
        let head = Span::new(c.span.start, c.callee.span().end);
        self.need("dialog:open", name, head);
        let (need, usage) = match name {
            "openFolder" => (0, "openFolder({ onDone: (folder) => ..., onError: (e) => ... })"),
            "listFolder" => (1, "listFolder(folder, { onDone: (names) => ..., onError: (e) => ... })"),
            _ => (2, "readFolderFile(folder, \"notes/today.txt\", { onDone: (file, text) => ..., onError: (e) => ... })"),
        };
        if args.len() < need || args.len() > need + 1 {
            return self.fail_hint(c.span, format!("{name} expects {need} to {} values, but got {}", need + 1, args.len()), format!("Write {usage}"));
        }
        let mut lets = String::new();
        let mut list = String::new();
        if need > 0 {
            let f = self.expr_as(args[0], &Ty::Folder)?;
            lets += &format!("let n = {f}; ");
            list += "n, ";
        }
        if need > 1 {
            if let Expression::StringLiteral(s) = args[1].without_parentheses() {
                if s.value.as_str().map_or(true, |s| recur_native::name::check_there(s).is_err()) {
                    return self.fail_hint(args[1].span(), "This file name cannot be used", "Use a name inside the folder, such as \"notes/today.txt\", without .., not starting with / and without \\ : * ? \" < > |");
                }
            }
            let t = self.expr_as(args[1], &Ty::Str)?;
            lets += &format!("let d = {t}; ");
            list += "d, ";
        }
        let done = match name { "openFolder" => vec![Ty::Folder], "listFolder" => vec![Ty::array(Ty::Str)], _ => vec![Ty::File, Ty::Str] };
        let error = self.error_type();
        let f = self.callbacks(name, head, args.get(need), &[("onDone", done.clone()), ("onError", vec![error])])?;
        let (call, on_done) = match name {
            "openFolder" => ("open_folder", "done.map(|f| Box::new(move |st: &mut Store, p: PickedFolder| f(st, p)) as native::Done<PickedFolder>)"),
            "listFolder" => ("list_folder", "done.map(|f| Box::new(move |st: &mut Store, v: List<Str>| f(st, v)) as native::Done<List<Str>>)"),
            _ => ("read_folder_file", "done.map(|f| Box::new(move |st: &mut Store, p: PickedFile, t: Str| f(st, p, t)) as Box<dyn FnOnce(&mut Store, PickedFile, Str)>)"),
        };
        let (st, fail) = (self.frame.st, self.fail_code("fail"));
        Ok((format!("{{ {lets}let done = {}; let fail = {}; {st}.{call}({list}{on_done}, {fail}) }}", typed(&f[0], &self.rust(&Ty::func(done, Ty::Void))), typed_fail(self, &f[1])), Ty::Task))
    }

    // ---- pictures from outside ----

    /// Whether an expression can only be a picture that was imported.
    fn built_in(&mut self, e: &'a Expression<'a>) -> bool {
        match e.without_parentheses() {
            Expression::Identifier(i) => self.local(&i.name).is_none() && self.is_picture(&i.name),
            Expression::ConditionalExpression(c) => self.built_in(&c.consequent) && self.built_in(&c.alternate),
            _ => false,
        }
    }

    /// Looks at where a picture comes from, as far as the source tells, and what the app needs for that.
    pub fn picture_source(&mut self, name: &str, e: &'a Expression<'a>, head: Span) -> R<()> {
        if self.built_in(e) {
            return Ok(());
        }
        let (start, all) = self.known_start(e, self.module, 0);
        if let Some(n) = start.strip_prefix(recur_native::pictures::OWN) {
            if all && recur_native::name::check(n).is_err() {
                return self.fail_hint(e.span(), "This file name cannot be used", "After app: comes the name of a file in the app's folder, such as \"app:photos/cat.jpg\"");
            }
            self.native.pictures = true;
            self.need("files:read", name, head);
            return Ok(());
        }
        if start.contains("://") {
            self.native.pictures = true;
            self.native.network = true;
            return self.place(name, e, head);
        }
        if all {
            return self.fail_hint(e.span(), "src must be an imported image or a full web address", "For a file in the app folder, write import photo from \"./photo.png\" and use src={photo}. An image from the web starts with https://");
        }
        self.native.unknown_picture = true;
        if self.current_package().is_some() {
            for p in self.native.permissions.clone().iter().filter(|p| p.starts_with("network:") || *p == "files:read") {
                self.unlisted(p, name, Some("Where this image comes from is only known in the running app. Let the app hand over the whole <img> as children"), head);
            }
        }
        Ok(())
    }

    /// The same for `src="..."`.
    pub fn picture_text(&mut self, text: &str, span: Span) -> R<()> {
        use recur_native::net::address::{can_declare, Address};
        if let Some(n) = text.strip_prefix(recur_native::pictures::OWN) {
            if recur_native::name::check(n).is_err() {
                return self.fail_hint(span, "This file name cannot be used", "After app: comes the name of a file in the app's folder, such as \"app:photos/cat.jpg\"");
            }
            self.native.pictures = true;
            self.need("files:read", "<img>", span);
            return Ok(());
        }
        if !text.contains("://") {
            return self.fail_hint(span, "src must be an imported image or a full web address", "For a file in the app folder, write import photo from \"./photo.png\" and use src={photo}. An image from the web starts with https://");
        }
        let o = Address::parse(text).map(|a| a.origin()).filter(|o| can_declare(o));
        let Some(o) = o else { return self.fail_hint(span, "This image address cannot be used", "It must start with https://. http:// works only with localhost and 127.0.0.1") };
        (self.native.pictures, self.native.network) = (true, true);
        self.need(&format!("network:{o}"), "<img>", span);
        Ok(())
    }

    /// `openImage({ onDone, onError })` and `keepImage(src, name, { onDone, onError })`
    fn image(&mut self, name: &'static str, c: &'a CallExpression<'a>, args: &[&'a Expression<'a>]) -> R<(String, Ty)> {
        self.native.pictures = true;
        let head = Span::new(c.span.start, c.callee.span().end);
        let open = name == "openImage";
        let (need, usage) = if open { (0, "openImage({ onDone: (image) => setPhoto(image.src), onError: (e) => ... })") } else { (2, "keepImage(image.src, \"photos/1.jpg\", { onDone: (src) => ..., onError: (e) => ... })") };
        if args.len() < need || args.len() > need + 1 {
            return self.fail_hint(c.span, format!("{name} expects {need} to {} values, but got {}", need + 1, args.len()), format!("Write {usage}"));
        }
        let error = self.error_type();
        let (st, fail) = (self.frame.st, self.fail_code("fail"));
        if open {
            self.need("dialog:open", name, head);
            let image = self.image_type();
            let f = self.callbacks(name, head, args.first(), &[("onDone", vec![image.clone()]), ("onError", vec![error])])?;
            let (t, done_t) = (self.rust(&image), self.rust(&Ty::func(vec![image], Ty::Void)));
            return Ok((
                format!(
                    "{{ let done = {}; let fail = {}; {st}.open_image(done.map(|f| Box::new(move |st: &mut Store, p: outside::PickedImage| f(st, {t} {{ f_src: p.src, f_name: p.name, f_width: p.width, f_height: p.height }})) as native::Done<outside::PickedImage>), {fail}) }}",
                    typed(&f[0], &done_t), typed_fail(self, &f[1])
                ),
                Ty::Task,
            ));
        }
        self.need("files:write", name, head);
        self.need("files:read", name, head);
        if self.built_in(args[0]) {
            return self.fail_hint(args[0].span(), "This image is already part of the app and does not need to be kept", "keepImage is for images that people pick or that come from the web");
        }
        self.picture_source(name, args[0], head)?;
        if let Expression::StringLiteral(s) = args[1].without_parentheses() {
            if s.value.as_str().map_or(true, |s| recur_native::name::check(s).is_err()) {
                return self.fail_hint(args[1].span(), "This file name cannot be used", "Use a name in the app's folder, such as \"photos/1.jpg\", without .. and not starting with /");
            }
        }
        let (src, file) = (self.expr_as(args[0], &Ty::Str)?, self.expr_as(args[1], &Ty::Str)?);
        let f = self.callbacks(name, head, args.get(2), &[("onDone", vec![Ty::Str]), ("onError", vec![error])])?;
        let done_t = self.rust(&Ty::func(vec![Ty::Str], Ty::Void));
        Ok((
            format!("{{ let n = {src}; let d = {file}; let done = {}; let fail = {}; {st}.keep_image(n, d, done.map(|f| Box::new(move |st: &mut Store, t: Str| f(st, t)) as native::Done<Str>), {fail}) }}", typed(&f[0], &done_t), typed_fail(self, &f[1])),
            Ty::Task,
        ))
    }

    // ---- newer versions ----

    /// `checkUpdate({ onDone, onError })` and `installUpdate({ onProgress, onError })`
    fn update(&mut self, name: &'static str, c: &'a CallExpression<'a>, args: &[&'a Expression<'a>]) -> R<(String, Ty)> {
        (self.native.update, self.native.network) = (true, true);
        let head = Span::new(c.span.start, c.callee.span().end);
        if !self.native.has_update {
            self.report(head, format!("{name} needs update in recur.json"), Some("Such as \"update\": { \"address\": \"https://example.com/my-app/update.txt\", \"key\": \"...\" }. How to make a key is in docs/UPDATE.md".into()));
        }
        let check = name == "checkUpdate";
        let usage = if check { "checkUpdate({ onDone: (update) => ..., onError: (e) => ... })" } else { "installUpdate({ onProgress: (part) => ..., onError: (e) => ... })" };
        if args.len() > 1 {
            return self.fail_hint(c.span, format!("{name} expects 0 to 1 values, but got {}", args.len()), format!("Write {usage}"));
        }
        let error = self.error_type();
        let (st, fail) = (self.frame.st, self.fail_code("fail"));
        if check {
            let update = self.update_type();
            let f = self.callbacks(name, head, args.first(), &[("onDone", vec![update.clone()]), ("onError", vec![error])])?;
            let (t, done_t) = (self.rust(&update), self.rust(&Ty::func(vec![update], Ty::Void)));
            return Ok((
                format!(
                    "{{ let done = {}; let fail = {}; {st}.check_update(done.map(|f| Box::new(move |st: &mut Store, u: native::Offered| f(st, {t} {{ f_available: u.available, f_version: u.version, f_notes: u.notes, f_size: u.size }})) as native::Done<native::Offered>), {fail}) }}",
                    typed(&f[0], &done_t), typed_fail(self, &f[1])
                ),
                Ty::Task,
            ));
        }
        let f = self.callbacks(name, head, args.first(), &[("onProgress", vec![Ty::Num]), ("onError", vec![error])])?;
        let part_t = self.rust(&Ty::func(vec![Ty::Num], Ty::Void));
        Ok((format!("{{ let part = {}; let fail = {}; {st}.install_update(part, {fail}) }}", typed(&f[0], &part_t), typed_fail(self, &f[1])), Ty::Task))
    }
    pub fn app_version(&mut self, span: Span) -> R<(String, Ty)> {
        if self.native.version.is_empty() {
            return self.fail_hint(span, "appVersion needs version in recur.json", "Such as \"version\": \"1.0.0\"");
        }
        Ok((format!("Str::Static({:?})", self.native.version), Ty::Str))
    }

    // ---- network ----

    /// What an address starts with as far as the source tells, and whether that is all of it.
    fn known_start(&self, e: &'a Expression<'a>, module: usize, depth: usize) -> (String, bool) {
        match e.without_parentheses() {
            Expression::StringLiteral(s) => (s.value.as_str().unwrap_or("").into(), true),
            Expression::TemplateLiteral(t) => {
                let mut out = String::new();
                for (i, q) in t.quasis.iter().enumerate() {
                    out += q.value.cooked.and_then(|c| c.as_str()).unwrap_or("");
                    if let Some(x) = t.expressions.get(i) {
                        let (s, all) = self.known_start(x, module, depth);
                        out += &s;
                        if !all {
                            return (out, false);
                        }
                    }
                }
                (out, true)
            }
            Expression::BinaryExpression(b) if b.operator == oxc_syntax::operator::BinaryOperator::Addition => {
                let (l, all) = self.known_start(&b.left, module, depth);
                if !all {
                    return (l, false);
                }
                let (r, all) = self.known_start(&b.right, module, depth);
                (l + &r, all)
            }
            Expression::Identifier(i) if depth < 8 && (module != self.module || depth > 0 || !self.frame.scopes.iter().any(|s| s.contains_key(i.name.as_str()))) => match self.const_in(module, &i.name) {
                Some((v, m)) => self.known_start(v, m, depth + 1),
                None => (String::new(), false),
            },
            _ => (String::new(), false),
        }
    }

    /// Checks an address as far as it is known now. The running app checks all of it, every time.
    fn place(&mut self, name: &str, e: &'a Expression<'a>, head: Span) -> R<()> {
        self.place_for("network:", name, e, head)
    }

    fn place_for(&mut self, prefix: &str, name: &str, e: &'a Expression<'a>, head: Span) -> R<()> {
        use recur_native::net::address::{can_declare, Address};
        let (start, all) = self.known_start(e, self.module, 0);
        let like = if prefix == "open:" { "such as \"https://example.com/docs\"" } else { "such as \"https://api.example.com/v1/cities\"" };
        let server = start.split_once("://").map(|(_, r)| r);
        let known = all || server.is_some_and(|r| r.contains(['/', '?', '#']));
        if known {
            let Some(a) = Address::parse(&start) else { return self.fail_hint(e.span(), "This address cannot be used", format!("It must start with https://, {like}, with no user name before an @, and the server name must be in English letters")) };
            let o = a.origin();
            if !can_declare(&o) {
                return self.fail_hint(e.span(), format!("http:// cannot be used with {}, because others could read and change the data on its way", a.host), "Use https://. http:// works only with localhost and 127.0.0.1");
            }
            self.need(&format!("{prefix}{o}"), name, head);
            return Ok(());
        }
        if server.is_some_and(|r| !r.is_empty()) {
            return self.fail_hint(e.span(), "The server name must be complete and followed by / before any value that can change", "Such as `https://api.example.com/${path}`. Without the /, the value after it could change which server is used");
        }
        // Nothing is known, so any declared place may be meant.
        let places: Vec<String> = self.native.permissions.iter().filter(|p| p.starts_with(prefix)).cloned().collect();
        if places.is_empty() {
            let sample = if prefix == "open:" { "open:https://example.com" } else { "network:https://api.example.com" };
            self.report(head, format!("{name} needs the permission {prefix} followed by the address of the server"), Some(format!("Add \"permissions\": [\"{sample}\"] to recur.json")));
        }
        for p in &places {
            self.unlisted(p, name, Some("This address is only known in the running app, so it could be any that the app may use. Start it with the server, such as `https://api.example.com/${path}`"), head);
        }
        self.native.used.extend(places);
        Ok(())
    }

    /// `fetchJson<T>(address, { method, headers, json, text, timeout, onDone, onError })` and `fetchText`
    fn fetch(&mut self, name: &'static str, c: &'a CallExpression<'a>, args: &[&'a Expression<'a>]) -> R<(String, Ty)> {
        self.native.network = true;
        let head = Span::new(c.span.start, c.callee.span().end);
        let usage = if name == "fetchJson" { "fetchJson<Type>(\"https://...\", { onDone: (data) => ..., onError: (e) => ... })" } else { "fetchText(\"https://...\", { onDone: (text) => ..., onError: (e) => ... })" };
        if args.is_empty() || args.len() > 2 {
            return self.fail_hint(c.span, format!("{name} expects 1 to 2 values, but got {}", args.len()), format!("Write {usage}"));
        }
        self.place(name, args[0], head)?;
        let address = self.expr_as(args[0], &Ty::Str)?;
        let data = match (name, c.type_arguments.as_ref().map(|t| &t.params[..])) {
            ("fetchJson", Some([t])) => {
                let (ty, span) = (self.ty(t)?, t.span());
                self.portable(&ty, true, span)?;
                ty
            }
            ("fetchJson", _) => return self.fail_hint(head, "fetchJson needs the type of the data it will get", "Such as fetchJson<City[]>(\"https://...\", ...). Only the fields you use are needed"),
            _ => Ty::Str,
        };
        let (error, header, reply) = (self.error_type(), self.header_type(), self.reply_type());
        let done = vec![data.clone(), reply.clone()];
        let (f, settings) = self.options(name, head, args.get(1), &[("onDone", done.clone()), ("onError", vec![error, Ty::Num])], &["method", "headers", "json", "text", "timeout"])?;
        let (mut method, mut headers, mut body, mut time) = (None, String::new(), None, "None".to_string());
        for (k, v) in settings {
            match k {
                "method" => {
                    let known = match v.without_parentheses() { Expression::StringLiteral(s) => recur_native::net::METHODS.into_iter().find(|m| s.value == **m), _ => None };
                    method = Some(known);
                    if known.is_none() {
                        return self.fail_hint(v.span(), "method must be written right here in capital letters", format!("Available: {}", recur_native::net::METHODS.join(", ")));
                    }
                }
                "headers" => {
                    let like = "Such as headers: { \"X-Api-Key\": key }";
                    let Expression::ObjectExpression(o) = v.without_parentheses() else { return self.fail_hint(v.span(), "headers must be { ... } written right here", like) };
                    for p in &o.properties {
                        let ObjectPropertyKind::ObjectProperty(p) = p else { return self.fail_hint(p.span(), "... in headers is not supported yet", like) };
                        let n = match &p.key {
                            PropertyKey::StaticIdentifier(i) if !p.computed => i.name.to_string(),
                            PropertyKey::StringLiteral(s) => s.value.as_str().unwrap_or("").to_string(),
                            _ => return self.fail_hint(p.key.span(), "The names in headers must be written right here", like),
                        };
                        if !recur_native::net::header_ok(&n) {
                            return self.fail_hint(p.key.span(), format!("{n:?} cannot be set in headers"), "Names can have a-z, 0-9 and -. Recur sets the ones about the connection itself, such as Host and Content-Length");
                        }
                        headers += &format!("({n:?}, {}), ", self.expr_as(&p.value, &Ty::Str)?);
                    }
                }
                "json" | "text" if body.is_some() => return self.fail(v.span(), "Only one of these can be used: json or text"),
                "json" => {
                    let (code, t) = self.expr(v, None)?;
                    let code = if t == Ty::EmptyArray { "Rc::new(Vec::<f64>::new())".into() } else { self.portable(&t, true, v.span())?; code };
                    body = Some(format!("(native::Fetch::JSON, native::body(&{code}))"));
                }
                "text" => body = Some(format!("(native::Fetch::TEXT, {}.to_string())", self.expr_as(v, &Ty::Str)?)),
                _ => time = format!("Some({})", self.expr_as(v, &Ty::Num)?),
            }
        }
        if body.is_some() && matches!(method, None | Some(Some("GET"))) {
            return self.fail_hint(head, "A request that sends data needs a method other than GET", "Such as method: \"POST\"");
        }
        let method = method.flatten().unwrap_or("GET");
        let body = body.map_or("None".into(), |b| format!("Some({b})"));
        let (dt, ht, rt) = (self.rust(&data), self.rust(&header), self.rust(&reply));
        let call = if name == "fetchJson" { format!("fetch_json::<{dt}>") } else { "fetch_text".into() };
        let done_t = self.rust(&Ty::func(done, Ty::Void));
        let error = self.error_type();
        let et = self.rust(&error);
        let fail_t = self.rust(&Ty::func(vec![error, Ty::Num], Ty::Void));
        let st = self.frame.st;
        Ok((
            format!(
                "{{ let n = {address}; let s = native::Fetch {{ method: {method:?}, headers: vec![{headers}], body: {body}, timeout: {time} }}; let done = {}; let fail = {}; \
                 {st}.{call}(n, s, done.map(|f| Box::new(move |st: &mut Store, v: {dt}, r: native::Reply| f(st, v, {rt} {{ f_status: r.status as f64, f_url: r.address.into(), f_headers: Rc::new(r.headers.into_iter().map(|h| {ht} {{ f_name: h.name.into(), f_value: h.value.into() }}).collect()) }})) as Box<dyn FnOnce(&mut Store, {dt}, native::Reply)>), \
                 fail.map(|f| Box::new(move |st: &mut Store, e: native::Failure| f(st, {et} {{ f_code: Str::Static(e.code), f_message: e.message.into(), f_status: e.status as f64, f_body: e.body.into() }}, e.status as f64)) as native::Fail)) }}",
                typed(&f[0], &done_t), typed(&f[1], &fail_t)
            ),
            Ty::Task,
        ))
    }

    /// `readClipboard({ onDone, onError })` and `writeClipboard(text, { onDone, onError })`
    fn clipboard(&mut self, name: &'static str, c: &'a CallExpression<'a>, args: &[&'a Expression<'a>]) -> R<(String, Ty)> {
        let head = Span::new(c.span.start, c.callee.span().end);
        let read = name == "readClipboard";
        self.need(if read { "clipboard:read" } else { "clipboard:write" }, name, head);
        let (need, usage) = if read {
            (0, "readClipboard({ onDone: (text) => ..., onError: (e) => ... })")
        } else {
            (1, "writeClipboard(text, { onDone: () => ..., onError: (e) => ... })")
        };
        if args.len() < need || args.len() > need + 1 {
            return self.fail_hint(c.span, format!("{name} expects {need} to {} values, but got {}", need + 1, args.len()), format!("Write {usage}"));
        }
        let text = if read { String::new() } else { self.expr_as(args[0], &Ty::Str)? };
        let error = self.error_type();
        let done = if read { vec![Ty::Str] } else { Vec::new() };
        let f = self.callbacks(name, head, args.get(need), &[("onDone", done.clone()), ("onError", vec![error])])?;
        let (st, fail) = (self.frame.st, self.fail_code("fail"));
        let done_t = self.rust(&Ty::func(done, Ty::Void));
        if read {
            Ok((
                format!(
                    "{{ let done = {}; let fail = {}; {st}.read_clipboard(done.map(|f| Box::new(move |st: &mut Store, v: Str| f(st, v)) as native::Done<Str>), {fail}) }}",
                    typed(&f[0], &done_t), typed_fail(self, &f[1])
                ),
                Ty::Task,
            ))
        } else {
            Ok((
                format!(
                    "{{ let t = {text}; let done = {}; let fail = {}; {st}.write_clipboard(t, done.map(|f| Box::new(move |st: &mut Store, _: ()| f(st)) as native::Done<()>), {fail}) }}",
                    typed(&f[0], &done_t), typed_fail(self, &f[1])
                ),
                Ty::Task,
            ))
        }
    }

    /// `openUrl(url, { onDone, onError })`
    fn open_url(&mut self, c: &'a CallExpression<'a>, args: &[&'a Expression<'a>]) -> R<(String, Ty)> {
        let head = Span::new(c.span.start, c.callee.span().end);
        if args.is_empty() || args.len() > 2 {
            return self.fail_hint(c.span, format!("openUrl expects 1 to 2 values, but got {}", args.len()), "Write openUrl(\"https://example.com\", { onDone: () => ..., onError: (e) => ... })");
        }
        self.place_for("open:", "openUrl", args[0], head)?;
        let url = self.expr_as(args[0], &Ty::Str)?;
        let error = self.error_type();
        let f = self.callbacks("openUrl", head, args.get(1), &[("onDone", Vec::new()), ("onError", vec![error])])?;
        let (st, fail) = (self.frame.st, self.fail_code("fail"));
        let done_t = self.rust(&Ty::func(Vec::new(), Ty::Void));
        Ok((
            format!(
                "{{ let u = {url}; let done = {}; let fail = {}; {st}.open_url(u, done.map(|f| Box::new(move |st: &mut Store, _: ()| f(st)) as native::Done<()>), {fail}) }}",
                typed(&f[0], &done_t), typed_fail(self, &f[1])
            ),
            Ty::Task,
        ))
    }

    /// `onError` as the runtime takes it.
    fn fail_code(&mut self, f: &str) -> String {
        let t = self.error_type();
        let t = self.rust(&t);
        format!("{f}.map(|f| Box::new(move |st: &mut Store, e: native::Failure| f(st, {t} {{ f_code: Str::Static(e.code), f_message: e.message.into(), f_status: e.status as f64, f_body: e.body.into() }})) as native::Fail)")
    }

    pub fn native_call(&mut self, name: &'static str, c: &'a CallExpression<'a>, args: &[&'a Expression<'a>], keep: bool) -> R<(String, Ty)> {
        let was = (std::mem::replace(&mut self.native.keep, keep), self.native.promised.take());
        let r = self.native_job(name, c, args);
        self.native.keep = was.0;
        let promised = std::mem::replace(&mut self.native.promised, was.1);
        let (code, t) = r?;
        Ok(match promised {
            Some((l, t)) => (format!("{{ let {l}: Later<{}> = Later::new(); let _ = {code}; {l} }}", self.rust(&t)), Ty::Promise(std::rc::Rc::new(t))),
            None => (code, t),
        })
    }
    fn native_job(&mut self, name: &'static str, c: &'a CallExpression<'a>, args: &[&'a Expression<'a>]) -> R<(String, Ty)> {
        if name == "command" {
            return self.fail_hint(c.span, "Native commands can only be declared outside of functions", "Such as export const countWords = command<{ text: string }, number>(\"words.count\")");
        }
        if matches!(name, "noTask" | "noFile" | "noFolder" | "appVersion") {
            return self.fail(c.span, format!("{name} is a value, not a function"));
        }
        if self.frame.drawing {
            return self.fail_hint(c.span, format!("{name} cannot be called while rendering"), "Call it in useEffect or in a button");
        }
        if name == "startTask" {
            return self.start_task(c, args);
        }
        if let Some(which) = ["minimizeWindow", "maximizeWindow", "closeWindow"].iter().position(|n| *n == name) {
            if !args.is_empty() {
                return self.fail(c.span, format!("{name} takes no values"));
            }
            self.closes |= which == 2;
            return Ok((format!("{}.ask_window({}f64)", self.frame.st, which + 1), Ty::Void));
        }
        if name == "setTheme" {
            let like = "Write setTheme(\"dark\"), setTheme(\"light\") or setTheme(\"system\")";
            let [t] = args else { return self.fail(c.span, like) };
            if let Expression::StringLiteral(s) = t.without_parentheses() {
                if !matches!(s.value.as_str(), Some("dark" | "light" | "system")) {
                    return self.fail(t.span(), like);
                }
            }
            let v = self.expr_as(t, &Ty::Str)?;
            return Ok((format!("{{ let t = {v}; {}.set_theme(t) }}", self.frame.st), Ty::Void));
        }
        if name == "showMenu" {
            return self.show_menu(c, args);
        }
        if matches!(name, "fetchJson" | "fetchText") {
            return self.fetch(name, c, args);
        }
        if matches!(name, "readClipboard" | "writeClipboard") {
            return self.clipboard(name, c, args);
        }
        if name == "openUrl" {
            return self.open_url(c, args);
        }
        if matches!(name, "openImage" | "keepImage") {
            return self.image(name, c, args);
        }
        if matches!(name, "checkUpdate" | "installUpdate") {
            return self.update(name, c, args);
        }
        if matches!(name, "openFile" | "openFiles" | "saveFile" | "saveFileAs") {
            return self.chosen_file(name, c, args);
        }
        if matches!(name, "openFolder" | "listFolder" | "readFolderFile") {
            return self.chosen_folder(name, c, args);
        }
        let head = Span::new(c.span.start, c.callee.span().end);
        self.need(if matches!(name, "loadData" | "readText" | "listFiles") { "files:read" } else { "files:write" }, name, head);
        let (need, usage) = match name {
            "loadData" => (1, "loadData<Type>(\"file-name.json\", { onDone: (data) => ..., onError: (e) => ... })"),
            "saveData" => (2, "saveData(\"file-name.json\", data, { onDone: () => ..., onError: (e) => ... })"),
            "readText" => (1, "readText(\"file-name.txt\", { onDone: (text) => ..., onError: (e) => ... })"),
            "writeText" => (2, "writeText(\"file-name.txt\", text, { onDone: () => ..., onError: (e) => ... })"),
            "deleteFile" => (1, "deleteFile(\"file-name\", { onDone: () => ..., onError: (e) => ... })"),
            _ => (0, "listFiles({ onDone: (names) => ..., onError: (e) => ... })"),
        };
        if args.len() < need || args.len() > need + 1 {
            return self.fail_hint(c.span, format!("{name} expects {need} to {} values, but got {}", need + 1, args.len()), format!("Write {usage}"));
        }
        let file = match args.first().filter(|_| need > 0) {
            Some(a) => {
                // A name that can never work is better said now than when somebody runs the app.
                if let Expression::StringLiteral(s) = a.without_parentheses() {
                    if s.value.as_str().map_or(true, |s| recur_native::name::check(s).is_err()) {
                        return self.fail_hint(a.span(), "This file name cannot be used", "Use a name in the app's folder, such as \"notes/today.txt\", without .., not starting with / and without \\ : * ? \" < > |");
                    }
                }
                self.expr_as(a, &Ty::Str)?
            }
            None => String::new(),
        };
        let (error, info) = (self.error_type(), self.info_type());
        let mut data = String::new();
        let mut done = Vec::new();
        match name {
            "loadData" => {
                let t = match c.type_arguments.as_ref().map(|t| &t.params[..]) {
                    Some([t]) => {
                        let (ty, span) = (self.ty(t)?, t.span());
                        self.portable(&ty, true, span)?;
                        ty
                    }
                    _ => return self.fail_hint(head, "loadData needs the type of the data", "Such as loadData<Todo[]>(\"todos.json\", ...)"),
                };
                done = vec![t, info.clone()];
            }
            "saveData" => {
                let (code, t) = self.expr(args[1], None)?;
                if t == Ty::EmptyArray {
                    data = "Rc::new(Vec::<f64>::new())".into();
                } else {
                    self.portable(&t, true, args[1].span())?;
                    data = code;
                }
            }
            "writeText" => data = self.expr_as(args[1], &Ty::Str)?,
            "readText" => done = vec![Ty::Str, info.clone()],
            "listFiles" => done = vec![Ty::array(Ty::Str)],
            _ => {}
        }
        let f = self.callbacks(name, head, args.get(need), &[("onDone", done.clone()), ("onError", vec![error])])?;
        let info = self.rust(&info);
        let (call, on_done) = match name {
            "loadData" | "readText" => {
                let t = self.rust(&done[0]);
                let call = if name == "loadData" { format!("load_data::<{t}>") } else { "read_text".into() };
                (call, format!("done.map(|f| Box::new(move |st: &mut Store, v: {t}, i: FileInfo| f(st, v, {info} {{ f_recovered: i.recovered, f_readOnly: i.read_only }})) as Box<dyn FnOnce(&mut Store, {t}, FileInfo)>)"))
            }
            "listFiles" => ("list_files".into(), "done.map(|f| Box::new(move |st: &mut Store, v: List<Str>| f(st, v)) as native::Done<List<Str>>)".into()),
            n => (match n { "saveData" => "save_data", "writeText" => "write_text", _ => "delete_file" }.to_string(), "done.map(|f| Box::new(move |st: &mut Store, _: ()| f(st)) as native::Done<()>)".into()),
        };
        let (st, fail) = (self.frame.st, self.fail_code("fail"));
        let (mut lets, mut list) = (String::new(), String::new());
        if need > 0 {
            lets += &format!("let n = {file}; ");
            list += "n, ";
        }
        if need > 1 {
            lets += &format!("let d = {data}; ");
            list += "d, ";
        }
        Ok((format!("{{ {lets}let done = {}; let fail = {}; {st}.{call}({list}{on_done}, {fail}) }}", typed(&f[0], &self.rust(&Ty::func(done, Ty::Void))), typed_fail(self, &f[1])), Ty::Task))
    }

    /// `showMenu([{ label, onSelect, disabled }, "line", ...])`
    fn show_menu(&mut self, c: &'a CallExpression<'a>, args: &[&'a Expression<'a>]) -> R<(String, Ty)> {
        let usage = "Write showMenu([{ label: \"Delete\", onSelect: () => remove(id) }, \"line\", { label: \"Edit\", onSelect: ..., disabled: locked }])";
        let [Expression::ArrayExpression(a)] = args.iter().map(|a| a.without_parentheses()).collect::<Vec<_>>()[..] else {
            return self.fail_hint(c.span, "showMenu needs one list, written right here", usage);
        };
        let mut items = Vec::new();
        for x in &a.elements {
            let Some(x) = x.as_expression() else { return self.fail_hint(x.span(), "... in showMenu is not supported yet", usage) };
            match x.without_parentheses() {
                Expression::StringLiteral(s) if s.value == "line" => items.push("MenuItem::LINE".to_string()),
                Expression::ObjectExpression(o) => {
                    let (mut label, mut run, mut off) = (None, "None".to_string(), "false".to_string());
                    for p in &o.properties {
                        let ObjectPropertyKind::ObjectProperty(p) = p else { return self.fail(p.span(), "... is not supported here yet") };
                        if p.computed || p.method || p.kind != PropertyKind::Init {
                            return self.fail_hint(p.span, "Write it as name: value", usage);
                        }
                        match crate::types::key_name(&p.key).unwrap_or_default().as_str() {
                            "label" => label = Some(self.expr_as(&p.value, &Ty::Str)?),
                            "disabled" => off = self.expr_as(&p.value, &Ty::Bool)?,
                            "onSelect" => {
                                let t = Ty::func(Vec::new(), Ty::Void);
                                let (f, rt) = (self.expr_as(&p.value, &t)?, self.rust(&t));
                                run = format!("{{ let f: {rt} = {f}; Some(f) }}");
                            }
                            k => return self.fail_hint(p.key.span(), format!("An item in a menu has no {k}"), "It can have: label, onSelect and disabled"),
                        }
                    }
                    let Some(label) = label else { return self.fail_hint(o.span, "An item in a menu needs a label", usage) };
                    if run == "None" {
                        self.warn(o.span, "This item has no onSelect, so it cannot be chosen", None);
                    }
                    items.push(format!("MenuItem {{ label: {label}, disabled: {off}, run: {run} }}"));
                }
                x => return self.fail_hint(x.span(), "Each item must be { ... } or \"line\"", usage),
            }
        }
        Ok((format!("{{ let items = vec![{}]; {}.show_menu(items) }}", items.join(", "), self.frame.st), Ty::Void))
    }

    // ---- native commands ----

    /// `const x = command<In, Out, Event>("name")`
    pub fn command(&mut self, _name: &str, c: &'a CallExpression<'a>) -> R<Sig> {
        let usage = "Such as command<{ text: string }, { words: number }>(\"words.count\"). The first type is what goes in, the second is the result, and the third is the event, if there is one";
        let [Argument::StringLiteral(n)] = &c.arguments[..] else { return self.fail_hint(c.span, "command needs the name of one command", usage) };
        let name = n.value.as_str().unwrap_or("").to_string();
        if !command_name(&name) {
            return self.fail_hint(n.span, format!("The command name {name:?} cannot be used"), "Use lowercase a-z and 0-9 separated by dots, such as \"words.count\"");
        }
        let Some(types) = c.type_arguments.as_ref().map(|t| &t.params[..]).filter(|t| matches!(t.len(), 2 | 3)) else {
            return self.fail_hint(c.span, "command needs the types of what goes in and of the result", usage);
        };
        let mut t = Vec::new();
        for (i, x) in types.iter().enumerate() {
            let ty = self.ty(x)?;
            if !(i > 0 && ty == Ty::Void) {
                self.portable(&ty, false, x.span())?;
            }
            if let (true, Some(u)) = (i > 0, self.union_in(&ty, &mut Vec::new())) {
                let s = self.show(&Ty::Object(u));
                return self.fail_hint(x.span(), format!("{s} is a union, which a Rust command cannot give back yet, because nothing would check that the fields fit the tag"), "Give back one type where fields that may be missing have ?, such as { kind: string; value?: number }, and make the union from it in TypeScript");
            }
            t.push(ty);
        }
        if self.native.commands.iter().any(|x| rust_name(&x.name) == rust_name(&name)) {
            let other = self.native.commands.iter().find(|x| rust_name(&x.name) == rust_name(&name)).and_then(|x| x.source);
            let place = other.map_or("the app".to_string(), |p| format!("the package {:?}", self.packages[p].name));
            return self.fail_hint(n.span, format!("There is already a command {name} in {place}"), "The app and its packages share the names of commands. Start it with a word of your own, such as \"kit.count\"");
        }
        self.need(&format!("command:{name}"), &format!("The command {name}"), n.span);
        // Say what the Rust side has to look like, before Rust itself does.
        let source = self.current_package();
        let f = rust_name(&name);
        let (code_path, where_desc) = match source {
            None => (Some(self.native.code.clone()), "native/mod.rs of the app".to_string()),
            Some(idx) => {
                let (pkg_name, pkg_path) = &self.native.pkg_codes[idx];
                (pkg_path.clone(), format!("native/mod.rs of package {pkg_name:?}"))
            }
        };
        let code = code_path.as_deref().and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
        if !code.contains(&format!("pub fn {f}(")) {
            let p = type_name(&name);
            return self.fail_hint(
                n.span,
                format!("There is no pub fn {f} in {where_desc}"),
                format!("Add this to the file:\n    use super::commands::*;\n    pub fn {f}(input: {p}Input, job: &Job<{p}Event>) -> Result<{p}Output, Failure> {{ ... }}"),
            );
        }
        let event = if t.len() == 3 { t.pop().unwrap() } else { Ty::Void };
        let output = t.pop().unwrap();
        self.native.commands.push(Command { name, input: t.pop().unwrap(), output, event, source });
        Ok(Sig::Command(self.native.commands.len() - 1))
    }

    /// The first union inside a type.
    fn union_in(&self, t: &Ty, seen: &mut Vec<usize>) -> Option<usize> {
        match t {
            Ty::Array(t) | Ty::Opt(t, _) => self.union_in(t, seen),
            Ty::Object(i) if self.objects[*i].union.is_some() => Some(*i),
            Ty::Object(i) if !seen.contains(i) => {
                seen.push(*i);
                self.objects[*i].fields.iter().find_map(|f| self.union_in(&f.1, seen))
            }
            _ => None,
        }
    }

    fn start_task(&mut self, c: &'a CallExpression<'a>, args: &[&'a Expression<'a>]) -> R<(String, Ty)> {
        let usage = "Write startTask(command, { input }, { onEvent, onDone, onError })";
        let (cmd, input, rest) = match args {
            [a, b] => (*a, *b, None),
            [a, b, c] => (*a, *b, Some(c)),
            _ => return self.fail_hint(c.span, format!("startTask expects 2 to 3 values, but got {}", args.len()), usage),
        };
        let g = match cmd.without_parentheses() {
            Expression::Identifier(i) if self.local(&i.name).is_none() => self.global(&i.name),
            _ => None,
        };
        let Some(Sig::Command(n)) = g.map(|g| self.signature(g)).transpose()? else {
            return self.fail_hint(cmd.span(), "The first value of startTask must be a command declared with command", usage);
        };
        let x = &self.native.commands[n];
        let (name, ti, to, te, source) = (x.name.clone(), x.input.clone(), x.output.clone(), x.event.clone(), x.source);
        let input = self.expr_as(input, &ti)?;
        let one = |t: &Ty| if *t == Ty::Void { Vec::new() } else { vec![t.clone()] };
        let error = self.error_type();
        let mut known = vec![("onDone", one(&to)), ("onError", vec![error])];
        if te != Ty::Void {
            known.push(("onEvent", one(&te)));
        }
        let head = Span::new(c.span.start, c.callee.span().end);
        let f = self.callbacks("startTask", head, rest, &known)?;
        let (rti, rto, rte) = (self.rust(&ti), self.rust(&to), self.rust(&te));
        let own = place(source);
        let [ni, no, ne] = ["Input", "Output", "Event"].map(|end| format!("{own}commands::{}{end}", type_name(&name)));
        let (given, made, seen) = (self.to_plain(source, "v", &ti), self.from_plain(source, "v", &to), self.from_plain(source, "v", &te));
        let done_t = self.rust(&Ty::func(one(&to), Ty::Void));
        let event_t = self.rust(&Ty::func(one(&te), Ty::Void));
        let pass = |t: &Ty| if *t == Ty::Void { "f(st)" } else { "f(st, v)" };
        let event = match f.get(2) {
            Some(e) => format!("{}.map(|f| {{ let g: Rc<dyn Fn(&mut Store, {rte})> = Rc::new(move |st: &mut Store, v: {rte}| {}); g }})", typed(e, &event_t), pass(&te)),
            None => format!("None::<Rc<dyn Fn(&mut Store, {rte})>>"),
        };
        let (st, fail) = (self.frame.st, self.fail_code("fail"));
        let run = rust_name(&name);
        Ok((
            format!(
                "{{ let v: {rti} = {input}; let i: {ni} = {given}; let event = {event}; let done = {}; let fail = {}; \
                 {st}.start_task::<{ni}, {ne}, {no}, {rte}, {rto}>({name:?}, i, {own}app_native::{run}, \
                 |v: {ne}| {{ let v: {rte} = {seen}; unsafe {{ recur_runtime::native::fresh(v) }} }}, |v: {no}| {{ let v: {rto} = {made}; unsafe {{ recur_runtime::native::fresh(v) }} }}, \
                 event, done.map(|f| Box::new(move |st: &mut Store, v: {rto}| {}) as native::Done<{rto}>), {fail}) }}",
                typed(&f[0], &done_t), typed_fail(self, &f[1]), pass(&to)
            ),
            Ty::Task,
        ))
    }

    /// A type as the native code of the app or of a package sees it.
    fn plain_type(&self, source: Option<usize>, t: &Ty) -> String {
        match t {
            Ty::Str => "String".into(),
            Ty::Array(t) => format!("Vec<{}>", self.plain_type(source, t)),
            Ty::Opt(t, _) => format!("Option<{}>", self.plain_type(source, t)),
            Ty::Object(i) => self.plain_name(source, *i),
            t => self.rust(t),
        }
    }
    fn plain_name(&self, source: Option<usize>, i: usize) -> String {
        let named = |j: usize| self.name_in(source, j).filter(|n| n.is_ascii() && !matches!(n.as_str(), "String" | "Vec" | "Option" | "Result" | "Job" | "Failure" | "Plain"));
        match named(i) {
            // Two files may each have a type of this name.
            Some(n) if self.native.plain.iter().take_while(|j| **j != (source, i)).any(|j| j.0 == source && named(j.1) == Some(n)) => format!("{n}{i}"),
            Some(n) => n.clone(),
            None => format!("Type{i}"),
        }
    }
    fn to_plain(&self, source: Option<usize>, v: &str, t: &Ty) -> String {
        match t {
            Ty::Str => format!("{v}.to_string()"),
            Ty::Array(t) => format!("{v}.iter().cloned().map(|v| {}).collect()", self.to_plain(source, "v", t)),
            Ty::Opt(t, _) => format!("{v}.map(|v| {})", self.to_plain(source, "v", t)),
            Ty::Object(i) => format!("to_plain_{i}{}({v})", mark(source)),
            _ => v.into(),
        }
    }
    fn from_plain(&self, source: Option<usize>, v: &str, t: &Ty) -> String {
        match t {
            Ty::Str => format!("Str::from({v})"),
            Ty::Array(t) => format!("Rc::new({v}.into_iter().map(|v| {}).collect())", self.from_plain(source, "v", t)),
            Ty::Opt(t, _) => format!("{v}.map(|v| {})", self.from_plain(source, "v", t)),
            Ty::Object(i) => format!("from_plain_{i}{}({v})", mark(source)),
            _ => v.into(),
        }
    }

    /// Code for all types that leave the window, and the app's own Rust file. Also the last checks.
    pub fn native_code(&mut self, at: Span) -> R<String> {
        if self.native.unknown_picture {
            // Any of the declared places may be meant. Without one, only pictures that are there anyway.
            let places: Vec<String> = self.native.permissions.iter().filter(|p| p.starts_with("network:")).cloned().collect();
            if !places.is_empty() {
                (self.native.pictures, self.native.network) = (true, true);
                self.native.used.extend(places);
            }
        }
        if self.native.has_update && !self.native.update {
            let file = self.native.config.clone();
            self.diags.push(Diag { level: Level::Warning, file, span: (0, 0), message: "There is update in recur.json, but the app never calls checkUpdate or installUpdate".into(), hint: Some("People will not get new versions by themselves. There is an example in docs/UPDATE.md".into()) });
        }
        for p in self.native.permissions.clone() {
            if !self.native.used.contains(&p) {
                // Without it in recur.json, a package that lists it cannot be used at all.
                let hint = match self.packages.iter().find(|x| x.permissions.contains(&p)) {
                    Some(x) => format!("The package {:?} lists it. Remove it from the recur-package.json of the package and from recur.json, or remove the package from recur.json if nothing imports it", x.name),
                    None => "Remove it from recur.json, so that the app can do only what it needs to".into(),
                };
                let file = self.native.config.clone();
                self.diags.push(Diag { level: Level::Warning, file, span: (0, 0), message: format!("The app asks for the permission {p} but does not use it"), hint: Some(hint) });
            }
        }
        let mut out = String::new();
        for &i in &self.native.json {
            let o = &self.objects[i];
            let writes: String = o.fields.iter().map(|(n, t)| {
                // `undefined` is left out, `null` is written.
                let field = if matches!(t, Ty::Opt(_, Nil::Undefined | Nil::Both)) { "field_if" } else { "field" };
                let write = format!("w.{field}(&mut first, {n:?}, &self.f_{}); ", ident(n));
                match &o.union {
                    // Nothing in a field that this variant must have is a `null`.
                    Some(u) if field == "field_if" && u.nulls.contains(n) => format!("if self.f_{0}.is_none() && ({1}) {{ w.field::<Option<bool>>(&mut first, {n:?}, &None); }} {write}", ident(n), u.needs(&format!("self.f_{}", ident(&u.tag_field)), n)),
                    _ => write,
                }
            }).collect();
            let slots: String = o.fields.iter().enumerate().map(|(k, (_, t))| format!("let mut r{k}: Option<{}> = None; ", self.rust(t))).collect();
            let arms: String = o.fields.iter().enumerate().map(|(k, (n, _))| format!("{n:?} => r{k} = Some(native::Json::read(r)?), ")).collect();
            let fields: String = o.fields.iter().enumerate().map(|(k, (n, t))| {
                let none = if matches!(t, Ty::Opt(..)) { "None".into() } else { format!("return r.missing({n:?})") };
                format!("f_{}: match r{k} {{ Some(v) => v, None => {none} }}, ", ident(n))
            }).collect();
            let place = |n: &String| o.fields.iter().position(|f| f.0 == *n).unwrap();
            let fits = o.union.as_ref().map_or(String::new(), |u| {
                let (tag, k) = (&u.tag_field, place(&u.tag_field));
                let kinds: String = u.variants.iter().map(|v| {
                    let must: String = v.required.iter().filter(|n| !u.nulls.contains(n) && o.optional.contains(n)).map(|n| format!("if !matches!(r{}, Some(Some(_))) {{ return r.missing({n:?}); }} ", place(n))).collect();
                    format!("Some(t) if *t == {} => {{ {must}}} ", v.tag.code())
                }).collect();
                format!("match &r{k} {{ {kinds}Some(_) => return r.unknown({tag:?}), None => return r.missing({tag:?}) }} ")
            });
            out += &format!(
                "impl native::Json for T{i} {{\n    fn write(&self, w: &mut native::Writer) {{ let mut first = true; w.open('{{'); if !w.too_deep() {{ {writes}}} w.close('}}'); }}\n    \
                 fn read(r: &mut native::Reader) -> Result<T{i}, native::Bad> {{ {slots}r.object(|r, name| {{ match name {{ {arms}_ => return Ok(false) }}; Ok(true) }})?; {fits}Ok({}) }}\n}}\n", self.make(i, &fields)
            );
        }
        if self.native.commands.is_empty() {
            return Ok(out);
        }
        let sources: BTreeSet<Option<usize>> = self.native.commands.iter().map(|c| c.source).collect();
        for source in sources {
            let (own, mark) = (place(source), mark(source));
            let mut types = String::new();
            for &(_, i) in self.native.plain.iter().filter(|p| p.0 == source) {
                let (o, n) = (&self.objects[i], self.plain_name(source, i));
                let fields: String = o.fields.iter().map(|(f, t)| format!("pub {}: {}, ", field(f), self.plain_type(source, t))).collect();
                let weight: String = o.fields.iter().map(|(f, _)| format!(" + self.{}.weight()", field(f))).collect();
                types += &format!("    #[derive(Clone, Debug, PartialEq)]\n    pub struct {n} {{ {fields}}}\n    impl Plain for {n} {{ fn weight(&self) -> usize {{ 0{weight} }} }}\n");
                let to: String = o.fields.iter().map(|(f, t)| format!("{}: {}, ", field(f), self.to_plain(source, &format!("v.f_{}", ident(f)), t))).collect();
                let from: String = o.fields.iter().map(|(f, t)| format!("f_{}: {}, ", ident(f), self.from_plain(source, &format!("v.{}", field(f)), t))).collect();
                out += &format!("fn to_plain_{i}{mark}(v: T{i}) -> {own}commands::{n} {{ {own}commands::{n} {{ {to}}} }}\nfn from_plain_{i}{mark}(v: {own}commands::{n}) -> T{i} {{ T{i} {{ {from}}} }}\n");
            }
            for c in self.native.commands.iter().filter(|c| c.source == source) {
                let p = type_name(&c.name);
                for (end, t) in [("Input", &c.input), ("Output", &c.output), ("Event", &c.event)] {
                    let (n, t) = (format!("{p}{end}"), self.plain_type(source, t));
                    if n != t {
                        types += &format!("    pub type {n} = {t};\n");
                    }
                }
            }
            let code = source.map_or(Some(&self.native.code), |p| self.native.pkg_codes[p].1.as_ref()).and_then(|p| crate::full_path(p));
            let Some(code) = code else { return self.fail(at, "There is no native/mod.rs") };
            let module = format!("/// Types of the native commands, from their declarations in TypeScript.\npub mod commands {{\n    pub use recur_runtime::native::{{Failure, Job, Plain}};\n{types}}}\n#[path = {:?}]\npub mod app_native;\n", code.display().to_string());
            // Each package has its own names, so that nothing in the app or in another package can change what its Rust code sees.
            out += &source.map_or(module.clone(), |p| format!("mod pkg_{p} {{\n{module}}}\n"));
        }
        Ok(out)
    }
}

/// Where the Rust code of a command and its types are: at the front for the app, in a module of its own for a package.
fn place(source: Option<usize>) -> String {
    source.map_or(String::new(), |p| format!("pkg_{p}::"))
}
/// What sets the conversions for a package apart from those for the app.
fn mark(source: Option<usize>) -> String {
    source.map_or(String::new(), |p| format!("_{p}"))
}

fn typed(code: &str, rust: &str) -> String {
    if code == "None" { format!("None::<{rust}>") } else { code.to_string() }
}
fn typed_fail(c: &mut Compiler, code: &str) -> String {
    let t = c.error_type();
    let t = c.rust(&Ty::func(vec![t], Ty::Void));
    typed(code, &t)
}
