//! Makes a program out of a folder, and finds the parts of the last version in it again.
use crate::data::{self, Read, Tables, R};
use crate::lower::{lower, Mark, Trace};
use crate::run::{Live, Program};
use crate::value::{intern, V};
use recur_compiler::{Failure, Output};
use recur_runtime::style::{Decl, Keyframes, Rule, Sheet};
use recur_runtime::text::FontFile;
use recur_runtime::vector::Drawing;
use recur_runtime::{App, Cx, ImageFile, Session};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;
use std::time::SystemTime;
use syn::{Expr, Item, Member};

/// What one version of a function was like, in numbers that stay the same from version to version.
#[derive(Clone)]
struct Kept {
    sites: Vec<(Mark, u32)>,
    hooks: Vec<(Mark, u32)>,
    /// Hooks that are gone for good, and the next one that is free.
    gone: Vec<u32>,
    next: u32,
    /// For constants: what its code came to, and where it is among the functions.
    hash: u64,
    at: usize,
}

/// One version of the app, ready to run.
pub struct Build {
    pub app: &'static App,
    program: Arc<Program>,
    /// For every constant that is the same as in the version before, where it was there.
    same: Vec<Option<usize>>,
    /// Whether anything but the CSS is new.
    pub code_changed: bool,
    /// Whether `recur.json` says something that only a new start can bring.
    pub start_over: bool,
    pub output: Output,
}

/// Remembers what the last version was like.
#[derive(Default)]
pub struct Builder {
    functions: HashMap<String, Kept>,
    next_site: u32,
    sheet: Option<(u64, &'static Sheet)>,
    drawings: HashMap<u64, &'static Drawing>,
    files: HashMap<String, (Option<SystemTime>, &'static [u8])>,
    code: u64,
    settings: String,
    /// Keeps the files of the app away from those of the same app when it is installed.
    pub apart: bool,
}

thread_local!(static RUNNING: RefCell<Option<Rc<Live>>> = const { RefCell::new(None) });
fn root(cx: &mut Cx) {
    let live = RUNNING.with_borrow(|r| r.clone()).expect("a program runs");
    live.draw(cx);
}

fn hash(t: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::hash::DefaultHasher::new();
    t.hash(&mut h);
    h.finish()
}

/// Pairs up marks that stand for the same thing: first those that are fully alike, then, between two of
/// those, others that are less and less so. Order never changes.
fn pair(old: &[(Mark, u32)], new: &[(Mark, u32)], alike: &dyn Fn(&Mark, &Mark) -> bool) -> Vec<Option<usize>> {
    let mut out = vec![None; new.len()];
    let start = old.iter().zip(new).take_while(|(a, b)| alike(&a.0, &b.0)).count();
    let end = old[start..].iter().rev().zip(new[start..].iter().rev()).take_while(|(a, b)| alike(&a.0, &b.0)).count();
    (0..start).for_each(|i| out[i] = Some(i));
    (0..end).for_each(|i| out[new.len() - 1 - i] = Some(old.len() - 1 - i));
    let (a, b) = (&old[start..old.len() - end], &new[start..new.len() - end]);
    if a.len().saturating_mul(b.len()) > 4_000_000 {
        return out;
    }
    let w = b.len() + 1;
    let mut best = vec![0u32; (a.len() + 1) * w];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            best[i * w + j] = if alike(&a[i].0, &b[j].0) { best[(i + 1) * w + j + 1] + 1 } else { best[(i + 1) * w + j].max(best[i * w + j + 1]) };
        }
    }
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        if alike(&a[i].0, &b[j].0) && best[i * w + j] == best[(i + 1) * w + j + 1] + 1 {
            out[start + j] = Some(start + i);
            (i, j) = (i + 1, j + 1);
        } else if best[(i + 1) * w + j] >= best[i * w + j + 1] {
            i += 1;
        } else {
            j += 1;
        }
    }
    out
}
fn find_again(old: &[(Mark, u32)], new: &[(Mark, u32)]) -> Vec<Option<usize>> {
    let mut out = pair(old, new, &|a, b| a == b);
    for alike in [(|a, b| a.kind == b.kind && a.detail == b.detail) as fn(&Mark, &Mark) -> bool, |a, b| a.kind == b.kind] {
        let mut from = (0, 0);
        let ends: Vec<(usize, usize)> = out.iter().enumerate().filter_map(|(j, i)| i.map(|i| (i, j))).chain([(old.len(), new.len())]).collect();
        for (i, j) in ends {
            for (k, m) in pair(&old[from.0..i], &new[from.1..j], &alike).into_iter().enumerate() {
                out[from.1 + k] = m.map(|m| from.0 + m);
            }
            from = (i + 1, j + 1);
        }
    }
    out
}

impl Builder {
    /// Compiles the folder. A mistake in the source leaves everything as it was.
    pub fn build(&mut self, dir: &Path) -> Result<Build, Failure> {
        let o = recur_compiler::compile(dir)?;
        self.link(o).map_err(|m| Failure {
            diags: vec![recur_compiler::diag::Diag {
                level: recur_compiler::diag::Level::Error, file: dir.join("recur.json"), span: (0, 0),
                message: format!("recur dev cannot run this code yet ({m})"), hint: Some("This is a problem in Recur, not in your code. Use recur run instead".into()),
            }],
        })
    }

    fn file(&mut self, path: &str) -> R<&'static [u8]> {
        let time = std::fs::metadata(path).and_then(|m| m.modified()).ok();
        if let Some((t, d)) = self.files.get(path) {
            if *t == time && time.is_some() {
                return Ok(d);
            }
        }
        let new = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
        // The same bytes stay in the same place, so that nobody takes them for another file.
        let kept = match self.files.get(path) { Some((_, d)) if **d == *new => *d, _ => Vec::leak(new) };
        self.files.insert(path.into(), (time, kept));
        Ok(kept)
    }

    fn link(&mut self, output: Output) -> R<Build> {
        let code = &output.code;
        // The CSS is the largest part of many apps, and most changes leave it alone.
        let (from, to) = (code.find("static RULES").ok_or("no rules")?, code.find("static SHEET").ok_or("no sheet")?);
        let from = ["static KF0", "const LONG0"].iter().filter_map(|n| code.find(n)).fold(from, usize::min);
        let to = to + code[to..].find('\n').ok_or("no sheet")?;
        let css = hash(&code[from..to]);
        let sheet = match self.sheet {
            Some((h, s)) if h == css => s,
            _ => Box::leak(Box::new(read_sheet(&code[from..to])?)),
        };
        let rest = format!("{}{}", &code[..from], &code[to..]);
        let file = syn::parse_file(&rest).map_err(|e| e.to_string())?;
        let mut drawings: Vec<&'static Drawing> = Vec::new();
        let mut names = HashMap::new();
        let mut kept = HashMap::new();
        let mut app = None;
        for i in &file.items {
            let Item::Static(s) = i else { continue };
            let n = s.ident.to_string();
            if n == "APP" {
                app = Some(&*s.expr);
            } else if n.starts_with('D') {
                let h = hash(&quote::ToTokens::to_token_stream(&s.expr).to_string());
                let d = match self.drawings.get(&h) { Some(d) => *d, None => Box::leak(Box::new(Drawing::read(&s.expr, &Tables::default())?)) };
                kept.insert(h, d);
                names.insert(n, drawings.len() as u32);
                drawings.push(d);
            }
        }
        let Some(Expr::Struct(app)) = app else { return Err("no APP".into()) };
        let get = |n: &str| app.fields.iter().find(|f| matches!(&f.member, Member::Named(x) if x == n)).map(|f| &f.expr).ok_or(format!("no {n}"));
        let mut fonts = Vec::new();
        for f in rows(get("fonts")?)? {
            let weight = number(f, "weight")? as u16;
            // What comes with Recur is in this program already.
            let data = match included(f) { Ok(path) => self.file(&path)?, Err(_) => recur_runtime::text::plex(weight) };
            fonts.push(FontFile { family: number(f, "family")? as u8, weight, data });
        }
        let mut images = Vec::new();
        for f in rows(get("images")?)? {
            let name = <&'static str>::read(field(f, "name")?, &Tables::default())?;
            images.push(ImageFile { name, width: number(f, "width")? as u32, height: number(f, "height")? as u32, turn: number(f, "turn")? as u8, data: self.file(&included(f)?)? });
        }
        let mut drawn = Vec::new();
        for e in rows(get("drawings")?)? {
            let Expr::Tuple(t) = e else { return data::unknown("drawing", e) };
            let Expr::Reference(r) = &t.elems[1] else { return data::unknown("drawing", e) };
            let n = quote::ToTokens::to_token_stream(&r.expr).to_string();
            drawn.push((<&'static str>::read(&t.elems[0], &Tables::default())?, drawings[*names.get(&n).ok_or("no drawing")? as usize]));
        }

        let mut l = lower(&file, sheet.class_names, names, &output.unions)?;
        // Nothing can go wrong from here on, so what is remembered may change.
        self.sheet = Some((css, sheet));
        self.drawings = kept;
        l.program.drawings = drawings;
        let mut functions = HashMap::new();
        let mut same = vec![None; l.traces.len()];
        let mut all = String::new();
        for (at, t) in l.traces.into_iter().enumerate() {
            all += &format!("{} {:x} ", t.name, t.hash);
            let k = self.function(&t, at, &mut l.program);
            if t.once {
                same[at] = self.functions.get(&t.name).filter(|o| o.hash == t.hash).map(|o| o.at);
            }
            functions.insert(t.name, k);
        }
        for (n, k) in std::mem::take(&mut self.functions) {
            // It may come back, when somebody undoes something.
            functions.entry(n).or_insert(k);
        }
        self.functions = functions;

        let c = &output.config;
        let settings = format!("{:?}", (&c.title, c.width, c.height, c.image_memory, &c.id, &c.permissions, c.file_limit, c.network_limit, c.encrypt_files, &c.update, &c.version));
        let permissions: Vec<&'static str> = c.permissions.iter().map(|p| intern(p)).collect();
        let list = |v: &[String]| -> &'static [&'static str] { Vec::leak(v.iter().map(|s| intern(s)).collect()) };
        // The id is the real one: that is what updates are made for.
        let update = c.update.as_ref().filter(|_| output.update).map(|u| &*Box::leak(Box::new(recur_runtime::Update { id: intern(&c.id), version: intern(&c.version), address: intern(&u.address), keys: list(&u.keys), places: list(&u.places()) })));
        let app: &'static App = Box::leak(Box::new(App {
            title: intern(&c.title), width: c.width, height: c.height, sheet, fonts: Vec::leak(fonts), images: Vec::leak(images), drawings: Vec::leak(drawn),
            image_memory: (c.image_memory * 1048576.0) as usize, root, id: if self.apart && !c.id.is_empty() { intern(&format!("{}.dev", c.id)) } else { intern(&c.id) }, permissions: Vec::leak(permissions),
            file_limit: (c.file_limit * 1048576.0) as usize, network_limit: (c.network_limit * 1048576.0) as usize, encrypt_files: c.encrypt_files, own_bar: c.own_bar, update,
        }));
        let code_changed = std::mem::replace(&mut self.code, hash(&all)) != hash(&all);
        let start_over = std::mem::replace(&mut self.settings, settings.clone()) != settings;
        Ok(Build { app, program: Arc::new(l.program), same, code_changed, start_over, output })
    }

    /// Gives everything in a function the numbers it had before.
    fn function(&mut self, t: &Trace, at: usize, p: &mut Program) -> Kept {
        let none = Kept { sites: Vec::new(), hooks: Vec::new(), gone: Vec::new(), next: 0, hash: 0, at: 0 };
        let old = self.functions.get(&t.name).unwrap_or(&none);
        let mut k = Kept { sites: Vec::new(), hooks: Vec::new(), gone: old.gone.clone(), next: old.next, hash: t.hash, at };
        for ((mark, n), was) in t.sites.iter().zip(find_again(&old.sites, &t.sites)) {
            let id = was.map(|i| old.sites[i].1).unwrap_or_else(|| {
                self.next_site += 1;
                self.next_site
            });
            p.sites[*n as usize] = id;
            k.sites.push((mark.clone(), id));
        }
        // State and reducer go by their name and type; an effect or memo by its code, or else by its place (and type for memo).
        let mut left: Vec<Option<&(Mark, u32)>> = old.hooks.iter().map(Some).collect();
        let mut found: Vec<Option<u32>> = vec![None; t.hooks.len()];
        let same_memo = |a: &Mark, b: &Mark| a.kind == "memo" && b.kind == "memo" && a.detail.split_once(':').map(|x| x.1) == b.detail.split_once(':').map(|x| x.1);
        for alike in [(|a, b| a == b) as fn(&Mark, &Mark) -> bool, |a, b| a.kind == "effect" && b.kind == "effect", same_memo] {
            for ((m, _), f) in t.hooks.iter().zip(&mut found).filter(|(_, f)| f.is_none()) {
                if let Some(o) = left.iter_mut().find(|o| o.is_some_and(|o| alike(&o.0, m))) {
                    *f = o.take().map(|o| o.1);
                }
            }
        }
        k.gone.extend(left.into_iter().flatten().map(|o| o.1));
        for ((mark, n), was) in t.hooks.iter().zip(found) {
            let slot = was.unwrap_or_else(|| {
                k.next += 1;
                k.next - 1
            });
            p.hooks[*n as usize] = slot;
            k.hooks.push((mark.clone(), slot));
        }
        p.known[at].gone = k.gone.clone();
        k
    }
}

fn rows(e: &Expr) -> R<Vec<&Expr>> {
    match e { Expr::Reference(r) => rows(&r.expr), Expr::Array(a) => Ok(a.elems.iter().collect()), _ => data::unknown("list", e) }
}
fn field<'a>(e: &'a Expr, n: &str) -> R<&'a Expr> {
    let Expr::Struct(s) = e else { return data::unknown("struct", e) };
    s.fields.iter().find(|f| matches!(&f.member, Member::Named(x) if x == n)).map(|f| &f.expr).ok_or(format!("no {n}"))
}
fn number(e: &Expr, n: &str) -> R<f64> {
    f64::read(field(e, n)?, &Tables::default())
}
/// The path in `data: include_bytes!("...")`.
fn included(e: &Expr) -> R<String> {
    match field(e, "data")? { Expr::Macro(m) => m.mac.parse_body::<syn::LitStr>().map(|l| l.value()).map_err(|e| e.to_string()), e => data::unknown("file", e) }
}

fn read_sheet(text: &str) -> R<Sheet> {
    let file = syn::parse_file(text).map_err(|e| e.to_string())?;
    let mut t = Tables::default();
    let mut sheet = None;
    for i in &file.items {
        if let Item::Const(c) = i {
            t.long.insert(c.ident.to_string(), Decl::read(&c.expr, &t)?);
        }
        let Item::Static(s) = i else { continue };
        match s.ident.to_string() {
            n if n.starts_with("KF") => {
                let k: &'static Keyframes = Box::leak(Box::new(Keyframes::read(&s.expr, &t)?));
                t.keys.insert(n, k);
            }
            n if n == "RULES" => t.rules = <&'static [Rule]>::read(&s.expr, &t)?,
            _ => sheet = Some(data::sheet(&s.expr, &t)?),
        }
    }
    sheet.ok_or("no sheet".into())
}

impl Build {
    /// Makes this the version that runs. Constants that are still the same stay what they are, so that
    /// effects that depend on them do not run again.
    pub fn start(&self) {
        let old = RUNNING.with_borrow(|r| r.clone());
        let constants: Vec<Option<V>> = self.same.iter().map(|s| old.as_ref().and_then(|o| s.and_then(|s| o.constants.borrow().get(s).cloned().flatten()))).collect();
        RUNNING.set(Some(Rc::new(Live { program: self.program.clone(), constants: RefCell::new(constants) })));
    }
    /// Goes on with this version in a window that shows another.
    pub fn swap(&self, s: &mut Session) {
        self.start();
        s.swap(self.app);
    }
}
