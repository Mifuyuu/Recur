//! The Recur compiler: a folder of `.tsx` and `.css` files in, one Rust module out.
//!
//! The parser accepts all of TypeScript; `ui.rs` then accepts the part Recur can turn into Rust and
//! reports everything else with its position.
pub mod css;
pub mod diag;
mod expr;
mod flow;
mod jsx;
mod later;
mod native;
pub mod native_deps;
pub mod packages;
pub mod svg;
mod types;
mod ui;

use diag::{Diag, Level};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
pub use types::{TagLit, UnionInfo, VariantInfo};

pub struct Config {
    pub title: String,
    pub width: f32,
    pub height: f32,
    pub entry: PathBuf,
    /// Most memory pictures may use, in MB.
    pub image_memory: f32,
    /// Whether screen readers can read the app. Leaving this out makes the program smaller.
    pub screen_reader: bool,
    /// The app's own name, for its folder. Empty if it keeps no files.
    pub id: String,
    pub permissions: Vec<String>,
    /// Most bytes in one file, in MB.
    pub file_limit: f32,
    /// Most bytes in one answer from the network, in MB.
    pub network_limit: f32,
    /// Encrypt the app's own files. Only Windows can.
    pub encrypt_files: bool,
    /// `1.2.0`, one to four numbers. Empty if `recur.json` has none, and then no installer can be made.
    pub version: String,
    /// Who made the app, as people read it.
    pub publisher: String,
    /// A square PNG for the program file, the Start menu and the window.
    pub icon: Option<PathBuf>,
    pub update: Option<Update>,
    /// The app draws its own title bar.
    pub own_bar: bool,
    /// Local packages declared under `"packages"` in `recur.json`.
    pub packages: Vec<packages::Package>,
}

/// Where newer versions of the app are, and who may have made them.
#[derive(Clone, Debug, PartialEq)]
pub struct Update {
    pub address: String,
    /// Public halves of the maker's keys.
    pub keys: Vec<String>,
    /// Other places that the server may send on to.
    pub also: Vec<String>,
}
impl Update {
    /// As permissions, the way the network checks them.
    pub fn places(&self) -> Vec<String> {
        let own = recur_native::net::address::Address::parse(&self.address).map(|a| a.origin());
        own.into_iter().chain(self.also.iter().cloned()).map(|o| format!("network:{o}")).collect()
    }
}

pub struct Output {
    /// Rust source of the whole app, with a public `APP`.
    pub code: String,
    pub config: Config,
    /// Every file that was read, for rebuild checks.
    pub files: Vec<PathBuf>,
    pub warnings: Vec<Diag>,
    /// How many pictures are built in.
    pub pictures: usize,
    /// Shadows, see-through boxes, gradients and drawings, which `--painter gpu` cannot draw.
    pub needs_cpu: bool,
    /// Whether the app has native commands of its own.
    pub commands: bool,
    /// The crates of these commands.
    pub native_deps: native_deps::NativeDeps,
    /// Whether the app asks servers for something.
    pub network: bool,
    /// Whether it can show pictures from outside, and find newer versions of itself.
    pub outside: bool,
    pub update: bool,
    /// The structs in the code that are unions, by their number.
    pub unions: HashMap<usize, UnionInfo>,
}

pub struct Failure {
    pub diags: Vec<Diag>,
}

impl Failure {
    fn one(file: &Path, message: impl Into<String>, hint: Option<String>) -> Failure {
        Failure { diags: vec![Diag { level: Level::Error, file: file.to_path_buf(), span: (0, 0), message: message.into(), hint }] }
    }
}

/// Absolute path without the `\\\\?\\` that Windows puts in front, which linkers do not accept.
pub fn full_path(p: &Path) -> Option<PathBuf> {
    let p = std::fs::canonicalize(p).ok()?;
    match p.to_str().and_then(|s| s.strip_prefix(r"\\?\")) {
        Some(s) if !s.starts_with("UNC") => Some(PathBuf::from(s)),
        _ => Some(p),
    }
}

fn config(dir: &Path) -> Result<Config, Failure> {
    let path = dir.join("recur.json");
    let text = std::fs::read_to_string(&path).map_err(|_| Failure::one(&path, "There is no recur.json in the app folder", Some("Create a new app with recur new my-app".into())))?;
    let v: serde_json::Value = serde_json::from_str(&text).map_err(|e| Failure::one(&path, format!("Cannot read recur.json: {e}"), None))?;
    let Some(map) = v.as_object() else { return Err(Failure::one(&path, "recur.json must be { ... }", None)) };
    let mut c = Config { title: "Recur".into(), width: 800.0, height: 600.0, entry: dir.join("src/App.tsx"), image_memory: 24.0, screen_reader: true, id: String::new(), permissions: Vec::new(), file_limit: 4.0, network_limit: 4.0, encrypt_files: false, version: String::new(), publisher: String::new(), icon: None, update: None, own_bar: false, packages: Vec::new() };
    let mut raw_packages: Option<&serde_json::Value> = None;
    for (k, v) in map {
        match (k.as_str(), v.as_str(), v.as_f64()) {
            ("title", Some(s), _) => c.title = s.into(),
            ("entry", Some(s), _) => c.entry = dir.join(s),
            ("width", _, Some(n)) if (50.0..=10000.0).contains(&n) => c.width = n as f32,
            ("height", _, Some(n)) if (50.0..=10000.0).contains(&n) => c.height = n as f32,
            ("imageMemory", _, Some(n)) if (1.0..=4096.0).contains(&n) => c.image_memory = n as f32,
            ("screenReader", ..) if v.is_boolean() => c.screen_reader = v == true,
            ("encryptFiles", ..) if v.is_boolean() => c.encrypt_files = v == true,
            ("titleBar", Some("system"), _) => c.own_bar = false,
            ("titleBar", Some("custom"), _) => c.own_bar = true,
            ("titleBar", ..) => return Err(Failure::one(&path, "titleBar in recur.json cannot have this value", Some("Use \"system\" for the title bar of the system, or \"custom\" to draw your own in TSX and CSS. See docs/WINDOW.md".into()))),
            ("fileLimit", _, Some(n)) if (0.001..=64.0).contains(&n) => c.file_limit = n as f32,
            ("networkLimit", _, Some(n)) if (0.001..=64.0).contains(&n) => c.network_limit = n as f32,
            ("id", Some(s), _) if recur_native::name::check_id(s) => c.id = s.into(),
            ("id", ..) => {
                return Err(Failure::one(&path, "The id in recur.json cannot be used", Some("Use lowercase a-z, 0-9, - and dots, 3 to 64 characters, such as \"my-notes\". It names the folder that holds the app's data, so do not change it later".into())));
            }
            ("version", Some(s), _) if recur_installer::version::parse(s).is_some() => c.version = s.into(),
            ("version", ..) => return Err(Failure::one(&path, "The version in recur.json cannot be used", Some("Write it as text with 1 to 4 numbers separated by dots, such as \"1.2.0\". Each number can be up to 65535 and cannot start with 0".into()))),
            ("publisher", Some(s), _) if s.trim() == s && !s.is_empty() && s.chars().count() <= 100 && !s.chars().any(char::is_control) => c.publisher = s.into(),
            ("icon", Some(s), _) if dir.join(s).is_file() => c.icon = Some(dir.join(s)),
            ("icon", Some(s), _) => return Err(Failure::one(&path, format!("Cannot find the icon file {s}"), Some("The path starts at the folder that has recur.json, such as \"icon.png\"".into()))),
            ("permissions", ..) if v.is_array() => {
                for p in v.as_array().unwrap() {
                    let p = p.as_str().unwrap_or("");
                    if let Some(o) = p.strip_prefix("network:").filter(|o| !recur_native::net::address::can_declare(o)) {
                        return Err(Failure::one(&path, format!("The address {o:?} in recur.json cannot be used"), Some("Write only the server, all in lowercase, with no / at the end and no *, such as \"network:https://api.example.com\". http:// works only with localhost and 127.0.0.1".into())));
                    }
                    if let Some(o) = p.strip_prefix("open:").filter(|o| !recur_native::open::can_declare(o)) {
                        return Err(Failure::one(&path, format!("The address {o:?} in recur.json cannot be used"), Some("Write only the server, all in lowercase, with no / at the end and no *, such as \"open:https://example.com\". http:// works only with localhost and 127.0.0.1".into())));
                    }
                    if !native::known_permission(p) {
                        return Err(Failure::one(&path, format!("Unknown permission {p:?} in recur.json"), Some("Available: \"files:read\", \"files:write\", \"dialog:open\", \"dialog:save\", \"clipboard:read\", \"clipboard:write\", \"open:https://server-name\", \"network:https://server-name\" and \"command:command-name\". Write each one in full, without *".into())));
                    }
                    if !c.permissions.iter().any(|x| x == p) {
                        c.permissions.push(p.into());
                    }
                }
            }
            ("packages", ..) => raw_packages = Some(v),
            ("update", ..) if v.is_object() => c.update = Some(update(&path, v)?),
            ("update" | "title" | "entry" | "width" | "height" | "imageMemory" | "screenReader" | "fileLimit" | "networkLimit" | "encryptFiles" | "permissions" | "publisher" | "icon", ..) => return Err(Failure::one(&path, format!("The value of {k} in recur.json is not valid"), None)),
            _ => return Err(Failure::one(&path, format!("Unknown setting {k} in recur.json"), Some("Available: title, width, height, entry, imageMemory, screenReader, id, permissions, packages, fileLimit, networkLimit, encryptFiles, version, publisher, icon, titleBar and update".into()))),
        }
    }
    if let Some(raw) = raw_packages {
        c.packages = packages::load_packages(dir, &path, raw, &c.permissions, &c.entry)?;
    }
    if c.update.is_some() && (c.id.is_empty() || c.version.is_empty()) {
        return Err(Failure::one(&path, "An app that updates itself needs id and version in recur.json", Some("Such as \"id\": \"com.example.notes\", \"version\": \"1.0.0\"".into())));
    }
    Ok(c)
}

/// `"update": { "address": "https://...", "key": "...", "also": ["https://..."] }`
fn update(path: &Path, v: &serde_json::Value) -> Result<Update, Failure> {
    use recur_native::net::address::{can_declare, Address};
    let bad = |m: String, h: &str| Err(Failure::one(path, m, Some(h.into())));
    let mut u = Update { address: String::new(), keys: Vec::new(), also: Vec::new() };
    let texts = |v: &serde_json::Value| -> Option<Vec<String>> {
        match v {
            serde_json::Value::String(s) => Some(vec![s.clone()]),
            serde_json::Value::Array(a) => a.iter().map(|s| s.as_str().map(String::from)).collect(),
            _ => None,
        }
    };
    for (k, v) in v.as_object().unwrap() {
        match (k.as_str(), texts(v)) {
            ("address", Some(a)) if a.len() == 1 => {
                let ok = Address::parse(&a[0]).is_some_and(|x| can_declare(&x.origin()) && !x.path.ends_with('/') && !a[0].contains(['#', '?']));
                if !ok {
                    return bad(format!("The address {:?} in update cannot be used", a[0]), "Write the full address of the file, such as \"https://example.com/my-app/update.txt\". http:// works only with localhost and 127.0.0.1");
                }
                u.address = a[0].clone();
            }
            ("key", Some(a)) if (1..=4).contains(&a.len()) => {
                if let Some(k) = a.iter().find(|k| !recur_native::update::is_key(k)) {
                    return bad(format!("The key {k:?} in update cannot be used"), "It must be 64 characters of 0-9 and a-f. Make a new key with recur key and a file name, then copy in the line it prints");
                }
                u.keys = a;
            }
            ("also", Some(a)) => {
                if let Some(o) = a.iter().find(|o| !can_declare(o)) {
                    return bad(format!("The address {o:?} in update.also cannot be used"), "Write only the server, such as \"https://files.example.com\"");
                }
                u.also = a;
            }
            ("address" | "key" | "also", _) => return bad(format!("The value of {k} in update is not valid"), "address is one text, key is a text or a list of up to 4, and also is a list"),
            _ => return bad(format!("Unknown setting {k} in update"), "Available: address, key and also"),
        }
    }
    if u.address.is_empty() || u.keys.is_empty() {
        return bad("update needs address and key".into(), "Make a key with recur key and a file name. See docs/UPDATE.md");
    }
    Ok(u)
}

/// Compiles the app in `dir`.
pub fn compile(dir: &Path) -> Result<Output, Failure> {
    let config = config(dir)?;
    let arena = oxc_allocator::Allocator::default();
    let mut c = ui::Compiler::new(&arena);
    c.image_memory = (config.image_memory * 1048576.0) as usize;
    c.root = full_path(config.entry.parent().unwrap_or(dir)).unwrap_or(dir.to_path_buf());
    c.packages = config.packages.clone();
    c.native.set(dir, &config);
    let body = c.app(&config.entry);
    if config.own_bar && body.is_ok() {
        // The window would be there with no way to move it or to be rid of it.
        let bar = c.css.has_drag();
        let missing = [(!bar, "area to drag the window by", "Add app-region: drag to the CSS of the bar at the top"), (!c.closes, "close button", "Add <button windowButton=\"close\">")];
        for (_, what, hint) in missing.iter().filter(|m| m.0) {
            c.diags.push(Diag { level: Level::Warning, file: dir.join("recur.json"), span: (0, 0), message: format!("titleBar is custom, but the app has no {what}"), hint: Some(hint.to_string()) });
        }
    }
    let mut files = c.files();
    files.extend(c.native.files());
    for pkg in &config.packages {
        if let Some(m) = &pkg.manifest {
            files.push(m.clone());
        }
    }
    let mut diags = std::mem::take(&mut c.css.diags);
    diags.append(&mut c.diags);
    let native_deps = native_deps::load(dir, c.native.has_commands(), &mut diags);
    // The same mistake can be reached twice when a function is used from two places.
    let mut seen = Vec::new();
    diags.retain(|d| {
        let k = (d.file.clone(), d.span, d.message.clone());
        let new = !seen.contains(&k);
        seen.push(k);
        new
    });
    if diags.iter().any(|d| d.level == Level::Error) || body.is_err() {
        diags.sort_by_key(|d| d.level == Level::Warning);
        return Err(Failure { diags });
    }
    let (items, root) = body.unwrap();
    let names = c.class_names.clone();
    let mut fonts = String::new();
    let families = c.css.families();
    for f in &c.css.fonts {
        let i = families.iter().position(|x| x.eq_ignore_ascii_case(&f.family)).unwrap() + 1;
        let p = full_path(&f.path).unwrap_or(f.path.clone());
        let data = if f.path == Path::new("plex") { format!("text::plex({})", f.weight) } else { format!("include_bytes!({:?})", p.display().to_string()) };
        fonts += &format!("text::FontFile {{ family: {i}, weight: {}, data: {data} }}, ", f.weight);
    }
    let mut images = String::new();
    for p in &c.pictures {
        images += &format!("images::ImageFile {{ name: {:?}, width: {}, height: {}, turn: {}, data: include_bytes!({:?}) }}, ", p.name, p.width, p.height, p.turn, p.path.display().to_string());
    }
    let mut shapes = String::new();
    for (i, d) in c.drawings.iter().enumerate() {
        shapes += &format!("static D{i}: vector::Drawing = {d};\n");
    }
    let drawn: Vec<String> = c.drawn.iter().map(|d| format!("({:?}, &D{})", d.name, d.drawing)).collect();
    let update = match &config.update {
        Some(u) if c.native.update => format!("Some(&Update {{ id: {:?}, version: {:?}, address: {:?}, keys: &{:?}, places: &{:?} }})", config.id, config.version, u.address, u.keys, u.places()),
        _ => "None".into(),
    };
    let code = format!(
        "// Generated by the Recur compiler. Changes here are lost on the next build.\n\
         use recur_runtime::{{date::*, style::*, value::*, *}};\nuse std::rc::Rc;\n\n\
         pub static APP: App = App {{ title: {:?}, width: {:?}, height: {:?}, sheet: &SHEET, fonts: &[{fonts}], images: &[{images}], drawings: &[{}], image_memory: {}, root: {root}, id: {:?}, permissions: &{:?}, file_limit: {}, network_limit: {}, encrypt_files: {}, own_bar: {}, update: {update} }};\n\n{}\n{shapes}{items}",
        config.title, config.width, config.height, drawn.join(", "), c.image_memory, config.id, config.permissions, (config.file_limit * 1048576.0) as usize, (config.network_limit * 1048576.0) as usize, config.encrypt_files, config.own_bar, c.css.emit(&names)
    );
    Ok(Output { code, config, files, warnings: diags, pictures: c.pictures.len(), outside: c.native.pictures, update: c.native.update, needs_cpu: c.css.needs_cpu() || !c.drawings.is_empty() || c.see_through || c.native.pictures, commands: c.native.has_commands(), native_deps, network: c.native.network, unions: c.objects.into_iter().enumerate().filter_map(|(i, o)| Some((i, o.union?))).collect() })
}
