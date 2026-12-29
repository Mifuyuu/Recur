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
pub mod svg;
mod types;
mod ui;

use diag::{Diag, Level};
use std::path::{Path, PathBuf};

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
    /// `1.2.0`, one to four numbers. Empty if `recur.json` has none, and then no installer can be made.
    pub version: String,
    /// Who made the app, as people read it.
    pub publisher: String,
    /// A square PNG for the program file, the Start menu and the window.
    pub icon: Option<PathBuf>,
    pub update: Option<Update>,
    /// The app draws its own title bar.
    pub own_bar: bool,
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
    /// Whether the app asks servers for something.
    pub network: bool,
    /// Whether it can show pictures from outside, and find newer versions of itself.
    pub outside: bool,
    pub update: bool,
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
    let text = std::fs::read_to_string(&path).map_err(|_| Failure::one(&path, "ไม่พบไฟล์ recur.json ในโฟลเดอร์แอป", Some("สร้างแอปใหม่ด้วย recur new ชื่อแอป".into())))?;
    let v: serde_json::Value = serde_json::from_str(&text).map_err(|e| Failure::one(&path, format!("อ่าน recur.json ไม่ได้: {e}"), None))?;
    let Some(map) = v.as_object() else { return Err(Failure::one(&path, "recur.json ต้องเป็น { ... }", None)) };
    let mut c = Config { title: "Recur".into(), width: 800.0, height: 600.0, entry: dir.join("src/App.tsx"), image_memory: 24.0, screen_reader: true, id: String::new(), permissions: Vec::new(), file_limit: 4.0, network_limit: 4.0, version: String::new(), publisher: String::new(), icon: None, update: None, own_bar: false };
    for (k, v) in map {
        match (k.as_str(), v.as_str(), v.as_f64()) {
            ("title", Some(s), _) => c.title = s.into(),
            ("entry", Some(s), _) => c.entry = dir.join(s),
            ("width", _, Some(n)) if (50.0..=10000.0).contains(&n) => c.width = n as f32,
            ("height", _, Some(n)) if (50.0..=10000.0).contains(&n) => c.height = n as f32,
            ("imageMemory", _, Some(n)) if (1.0..=4096.0).contains(&n) => c.image_memory = n as f32,
            ("screenReader", ..) if v.is_boolean() => c.screen_reader = v == true,
            ("titleBar", Some("system"), _) => c.own_bar = false,
            ("titleBar", Some("custom"), _) => c.own_bar = true,
            ("titleBar", ..) => return Err(Failure::one(&path, "titleBar ใน recur.json ใช้ค่านี้ไม่ได้", Some("ใช้ \"system\" คือแถบของระบบ หรือ \"custom\" คือวาดเองใน TSX และ CSS ดู docs/th/WINDOW.md".into()))),
            ("fileLimit", _, Some(n)) if (0.001..=64.0).contains(&n) => c.file_limit = n as f32,
            ("networkLimit", _, Some(n)) if (0.001..=64.0).contains(&n) => c.network_limit = n as f32,
            ("id", Some(s), _) if recur_native::name::check_id(s) => c.id = s.into(),
            ("id", ..) => {
                return Err(Failure::one(&path, "id ใน recur.json ใช้ไม่ได้", Some("ใช้ตัวเล็ก a-z, 0-9, - และจุด ยาว 3 ถึง 64 ตัว เช่น \"my-notes\" ชื่อนี้คือโฟลเดอร์เก็บข้อมูล จึงไม่ควรเปลี่ยนทีหลัง".into())));
            }
            ("version", Some(s), _) if recur_installer::version::parse(s).is_some() => c.version = s.into(),
            ("version", ..) => return Err(Failure::one(&path, "version ใน recur.json ใช้ไม่ได้", Some("เขียนเป็นข้อความที่มีเลข 1 ถึง 4 ตัว คั่นด้วยจุด เช่น \"1.2.0\" แต่ละตัวไม่เกิน 65535 และไม่ขึ้นต้นด้วย 0".into()))),
            ("publisher", Some(s), _) if s.trim() == s && !s.is_empty() && s.chars().count() <= 100 && !s.chars().any(char::is_control) => c.publisher = s.into(),
            ("icon", Some(s), _) if dir.join(s).is_file() => c.icon = Some(dir.join(s)),
            ("icon", Some(s), _) => return Err(Failure::one(&path, format!("ไม่พบไฟล์ไอคอน {s}"), Some("ที่อยู่นับจากโฟลเดอร์ที่มี recur.json เช่น \"icon.png\"".into()))),
            ("permissions", ..) if v.is_array() => {
                for p in v.as_array().unwrap() {
                    let p = p.as_str().unwrap_or("");
                    if let Some(o) = p.strip_prefix("network:").filter(|o| !recur_native::net::address::can_declare(o)) {
                        return Err(Failure::one(&path, format!("ที่อยู่ {o:?} ใน recur.json ใช้ไม่ได้"), Some("เขียนแค่ชื่อเซิร์ฟเวอร์ ตัวเล็กทั้งหมด ไม่มี / ข้างท้าย และไม่มี * เช่น \"network:https://api.example.com\" ส่วน http:// ใช้ได้กับ localhost และ 127.0.0.1 เท่านั้น".into())));
                    }
                    if !native::known_permission(p) {
                        return Err(Failure::one(&path, format!("ไม่รู้จักสิทธิ์ {p:?} ใน recur.json"), Some("ใช้ได้: \"files:read\", \"files:write\", \"dialog:open\", \"dialog:save\", \"network:https://ชื่อเซิร์ฟเวอร์\" และ \"command:ชื่อคำสั่ง\" ต้องเขียนเต็ม ไม่มี *".into())));
                    }
                    if !c.permissions.iter().any(|x| x == p) {
                        c.permissions.push(p.into());
                    }
                }
            }
            ("update", ..) if v.is_object() => c.update = Some(update(&path, v)?),
            ("update" | "title" | "entry" | "width" | "height" | "imageMemory" | "screenReader" | "fileLimit" | "networkLimit" | "permissions" | "publisher" | "icon", ..) => return Err(Failure::one(&path, format!("ค่าของ {k} ใน recur.json ไม่ถูกต้อง"), None)),
            _ => return Err(Failure::one(&path, format!("ไม่รู้จัก {k} ใน recur.json"), Some("ใช้ได้: title, width, height, entry, imageMemory, screenReader, id, permissions, fileLimit, networkLimit, version, publisher, icon, titleBar และ update".into()))),
        }
    }
    if c.update.is_some() && (c.id.is_empty() || c.version.is_empty()) {
        return Err(Failure::one(&path, "แอปที่อัปเดตตัวเองต้องมี id และ version ใน recur.json", Some("เช่น \"id\": \"com.example.notes\", \"version\": \"1.0.0\"".into())));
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
                    return bad(format!("ที่อยู่ {:?} ใน update ใช้ไม่ได้", a[0]), "เขียนที่อยู่เต็มของไฟล์ เช่น \"https://example.com/my-app/update.txt\" ส่วน http:// ใช้ได้กับ localhost และ 127.0.0.1 เท่านั้น");
                }
                u.address = a[0].clone();
            }
            ("key", Some(a)) if (1..=4).contains(&a.len()) => {
                if let Some(k) = a.iter().find(|k| !recur_native::update::is_key(k)) {
                    return bad(format!("กุญแจ {k:?} ใน update ใช้ไม่ได้"), "ต้องเป็นตัวเลขกับ a-f 64 ตัว ทำกุญแจใหม่ด้วยคำสั่ง recur key ชื่อไฟล์ แล้วคัดลอกบรรทัดที่ได้มาใส่");
                }
                u.keys = a;
            }
            ("also", Some(a)) => {
                if let Some(o) = a.iter().find(|o| !can_declare(o)) {
                    return bad(format!("ที่อยู่ {o:?} ใน update.also ใช้ไม่ได้"), "เขียนแค่ชื่อเซิร์ฟเวอร์ เช่น \"https://files.example.com\"");
                }
                u.also = a;
            }
            ("address" | "key" | "also", _) => return bad(format!("ค่าของ {k} ใน update ไม่ถูกต้อง"), "address เป็นข้อความเดียว key เป็นข้อความหรือรายการไม่เกิน 4 อัน also เป็นรายการ"),
            _ => return bad(format!("ไม่รู้จัก {k} ใน update"), "ใช้ได้: address, key และ also"),
        }
    }
    if u.address.is_empty() || u.keys.is_empty() {
        return bad("update ต้องมี address และ key".into(), "ทำกุญแจด้วยคำสั่ง recur key ชื่อไฟล์ ดู docs/th/UPDATE.md");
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
    c.native.set(dir, &config);
    let body = c.app(&config.entry);
    if config.own_bar && body.is_ok() {
        // The window would be there with no way to move it or to be rid of it.
        let bar = c.css.has_drag();
        let missing = [(!bar, "ที่ลากหน้าต่าง", "ใส่ app-region: drag ใน CSS ของแถบบน"), (!c.closes, "ปุ่มปิด", "ใส่ <button windowButton=\"close\">")];
        for (_, what, hint) in missing.iter().filter(|m| m.0) {
            c.diags.push(Diag { level: Level::Warning, file: dir.join("recur.json"), span: (0, 0), message: format!("titleBar เป็น custom แต่แอปไม่มี{what}"), hint: Some(hint.to_string()) });
        }
    }
    let mut files = c.files();
    files.extend(c.native.file());
    let mut diags = std::mem::take(&mut c.css.diags);
    diags.append(&mut c.diags);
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
        fonts += &format!("text::FontFile {{ family: {i}, weight: {}, data: include_bytes!({:?}) }}, ", f.weight, p.display().to_string());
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
         use recur_runtime::{{style::*, value::*, *}};\nuse std::rc::Rc;\n\n\
         pub static APP: App = App {{ title: {:?}, width: {:?}, height: {:?}, sheet: &SHEET, fonts: &[{fonts}], images: &[{images}], drawings: &[{}], image_memory: {}, root: {root}, id: {:?}, permissions: &{:?}, file_limit: {}, network_limit: {}, own_bar: {}, update: {update} }};\n\n{}\n{shapes}{items}",
        config.title, config.width, config.height, drawn.join(", "), c.image_memory, config.id, config.permissions, (config.file_limit * 1048576.0) as usize, (config.network_limit * 1048576.0) as usize, config.own_bar, c.css.emit(&names)
    );
    Ok(Output { code, config, files, warnings: diags, pictures: c.pictures.len(), outside: c.native.pictures, update: c.native.update, needs_cpu: c.css.needs_cpu() || !c.drawings.is_empty() || c.native.pictures, commands: c.native.has_commands(), network: c.native.network })
}
