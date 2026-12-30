//! Reads `native/Cargo.toml`, which gives the app's own Rust code its crates, and `native/Cargo.lock` next to it.
use crate::diag::{Diag, Level};
use std::ops::Range;
use std::path::{Path, PathBuf};
use toml_edit::{Document, Item, Key, Table, TomlError, Value};

/// What `native/Cargo.toml` adds to the program.
#[derive(Default)]
pub struct NativeDeps {
    /// For the Cargo.toml of the program: lines that belong under `[dependencies]`, then tables of their own.
    pub toml: String,
    /// Folders of the crates that are on this computer.
    pub folders: Vec<PathBuf>,
}

struct Reader<'a> {
    folder: PathBuf,
    diags: &'a mut Vec<Diag>,
    out: NativeDeps,
}

/// `used` is whether the app has native commands. Nothing else can reach a crate.
pub fn load(app: &Path, used: bool, diags: &mut Vec<Diag>) -> NativeDeps {
    let mut r = Reader { folder: app.join("native"), diags, out: NativeDeps::default() };
    let file = r.folder.join("Cargo.toml");
    if !file.exists() {
        return r.out;
    }
    let text = match std::fs::read_to_string(file) {
        Ok(t) => t,
        Err(e) => {
            r.error(None, format!("Cannot read native/Cargo.toml: {e}"), None);
            return r.out;
        }
    };
    let doc = match Document::parse(text.trim_start_matches('\u{feff}')) {
        Ok(d) => d,
        Err(e) => {
            r.error(e.span(), format!("Cannot read native/Cargo.toml: {}", e.message()), None);
            return r.out;
        }
    };
    let (mut first, mut rest) = (String::new(), String::new());
    for (name, item, at) in r.entries("native/Cargo.toml", doc.as_item()) {
        match name {
            "dependencies" => first = r.crates(name, item),
            "target" => {
                for (system, item, _) in r.entries(name, item) {
                    for (kind, item, at) in r.entries(&format!("{name}.{system}"), item) {
                        if kind == "dependencies" {
                            rest += &format!("\n[target.{}.dependencies]\n{}", quoted(system), r.crates(kind, item));
                        } else {
                            r.not_allowed(at, &format!("{name}.{system}.{kind}"));
                        }
                    }
                }
            }
            "patch" => {
                for (from, item, _) in r.entries(name, item) {
                    rest += &format!("\n[patch.{}]\n{}", quoted(from), r.crates(&format!("{name}.{from}"), item));
                }
            }
            // Editors need these to look into the folder.
            "package" | "lib" => {
                for (key, value, at) in r.entries(name, item) {
                    if !matches!((name, key, value.as_str()), ("package", "name" | "version" | "publish", _) | ("package", "edition", Some("2021")) | ("lib", "name" | "path", _)) {
                        r.error(at, format!("{key} in [{name}] does nothing in native/Cargo.toml"), Some("This part is only for your editor. [package] can have name, version, publish and edition = \"2021\", and [lib] can have name and path".into()));
                    }
                }
            }
            _ if item.is_value() => r.error(at, "Entries in native/Cargo.toml must be inside a [dependencies] section".into(), Some("Add [dependencies] above your crates".into())),
            _ => r.not_allowed(at, name),
        }
    }
    r.out.toml = first + &rest;
    if !used && !r.out.toml.is_empty() {
        r.diags.push(Diag {
            level: Level::Warning,
            file: r.folder.join("Cargo.toml"),
            span: (0, 0),
            message: "native/Cargo.toml lists crates, but the app has no native commands that could use them".into(),
            hint: Some("Declare a command with command(...) in TypeScript, or remove native/Cargo.toml".into()),
        });
        return NativeDeps::default();
    }
    r.out
}

type Place = Option<Range<usize>>;

impl Reader<'_> {
    fn error(&mut self, at: Place, message: String, hint: Option<String>) {
        let at = at.unwrap_or_default();
        self.diags.push(Diag { level: Level::Error, file: self.folder.join("Cargo.toml"), span: (at.start, at.end), message, hint });
    }

    fn not_allowed(&mut self, at: Place, name: &str) {
        self.error(at, format!("Section [{name}] is not allowed in native/Cargo.toml"), Some("Put crates under [dependencies], [target.'cfg(...)'.dependencies], or [patch.crates-io]".into()));
    }

    /// What is in a table, with the places of the names.
    fn entries<'i>(&mut self, name: &str, item: &'i Item) -> Vec<(&'i str, &'i Item, Place)> {
        let Some(t) = item.as_table_like() else {
            self.error(item.span(), format!("{name} must be a section in native/Cargo.toml"), Some(format!("Write [{name}], and what belongs to it on the lines below")));
            return Vec::new();
        };
        t.iter().map(|(k, v)| (k, v, t.key(k).and_then(Key::span))).collect()
    }

    /// A table of crates, each on one line.
    fn crates(&mut self, name: &str, item: &Item) -> String {
        let mut out = String::new();
        for (name, item, at) in self.entries(name, item) {
            let get = |key| item.as_table_like().and_then(|t| t.get(key));
            if [Some(name), get("package").and_then(Item::as_str)].iter().flatten().any(|n| n.replace('_', "-") == "recur-runtime") {
                self.error(at, "native/Cargo.toml cannot declare recur-runtime".into(), Some("Recur adds recur-runtime automatically".into()));
                continue;
            }
            let mut value = item.clone().into_value().ok();
            if let (Some(path), Some(Value::InlineTable(t))) = (get("path"), &mut value) {
                let text = path.as_str().unwrap_or_default();
                let Some(full) = crate::full_path(&self.folder.join(text)).filter(|f| f.join("Cargo.toml").is_file()) else {
                    self.error(path.span(), format!("Cannot find a crate in the folder {text}"), Some("The path starts at the native folder, and leads to a folder with a Cargo.toml in it".into()));
                    continue;
                };
                t.insert("path", full.display().to_string().into());
                self.out.folders.push(full);
            }
            match value.filter(|v| v.is_str() || v.is_inline_table()).and_then(|v| line(&v)) {
                Some(v) => out += &format!("{} = {v}\n", quoted(name)),
                None => self.error(at, format!("The entry for {name} is not one that Cargo knows"), Some(format!("Versions are texts in quotes, such as {name} = \"1.0\""))),
            }
        }
        out
    }
}

/// JSON writes a text the way TOML does.
fn quoted(s: &str) -> String {
    serde_json::Value::from(s).to_string()
}

/// The value on one line. None if there is a number or a date in it, which nothing about a crate can be.
fn line(v: &Value) -> Option<String> {
    Some(match v {
        Value::String(s) => quoted(s.value()),
        Value::Boolean(b) => b.value().to_string(),
        Value::Array(a) => format!("[{}]", a.iter().map(line).collect::<Option<Vec<_>>>()?.join(", ")),
        Value::InlineTable(t) => format!("{{ {} }}", t.iter().map(|(k, v)| Some(format!("{} = {}", quoted(k), line(v)?))).collect::<Option<Vec<_>>>()?.join(", ")),
        _ => return None,
    })
}

/// The lock file that a build starts from: `app`, the one of an earlier build, with the versions that Recur was
/// tested with for everything it does not have. Cargo then adds what is missing, and removes what is not used.
/// If the app was last built with another version of Recur, the versions of this one count first.
pub fn lock(recur: &str, app: &str) -> Result<String, TomlError> {
    let (recur, app) = (Document::parse(recur)?, Document::parse(app)?);
    let packages = |d: &Document<&str>| -> Vec<Table> { d.get("package").and_then(Item::as_array_of_tables).into_iter().flatten().cloned().collect() };
    let mut lists = [packages(&app), packages(&recur)];
    let made_with = |list: &[Table]| list.iter().find(|p| text(p, "name") == "recur-runtime").map(|p| text(p, "version").to_string());
    if made_with(&lists[0]) != made_with(&lists[1]) {
        lists.reverse();
    }
    let mut out = format!("version = {}\n", recur.get("version").and_then(Item::as_integer).unwrap_or(4));
    let mut taken = Vec::new();
    for list in &lists {
        for p in list.iter().filter(|p| !taken.contains(&series(p))) {
            out += "\n[[package]]\n";
            for (key, value) in p.iter() {
                let mut value = value.clone();
                // A name without a version means the only one in the file, and there may be more of them now.
                for d in value.as_array_mut().into_iter().flat_map(|a| a.iter_mut()) {
                    let found = list.iter().find(|p| d.as_str() == Some(text(p, "name")));
                    if let Some(p) = found {
                        *d = format!("{} {}", text(p, "name"), text(p, "version")).into();
                    }
                }
                if let Some(v) = value.as_value().and_then(line) {
                    out += &format!("{key} = {v}\n");
                }
            }
        }
        taken.extend(list.iter().map(series));
    }
    Ok(out)
}

fn text<'t>(package: &'t Table, key: &str) -> &'t str {
    package.get(key).and_then(Item::as_str).unwrap_or_default()
}

/// Name and version up to its first number above 0. Cargo puts only one of each into a program: one 1.x, one 0.4.x.
fn series(package: &Table) -> (String, String) {
    let version = text(package, "version");
    let zeros = version.split('.').take_while(|n| *n == "0").count();
    (text(package, "name").into(), version.split('.').take(zeros + 1).collect::<Vec<_>>().join("."))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What `native/Cargo.toml` gives, and the mistakes in it with their lines. There is a crate in `คลัง/ตัวช่วย`, next to `native`.
    fn read(name: &str, toml: &str) -> (NativeDeps, Vec<(usize, String)>, PathBuf) {
        let app = std::env::temp_dir().join(format!("recur-native-deps-{}-{name}", std::process::id()));
        let helper = app.join("คลัง/ตัวช่วย");
        std::fs::create_dir_all(app.join("native")).unwrap();
        std::fs::create_dir_all(&helper).unwrap();
        std::fs::write(helper.join("Cargo.toml"), "").unwrap();
        std::fs::write(app.join("native/Cargo.toml"), toml).unwrap();
        let mut diags = Vec::new();
        let deps = load(&app, true, &mut diags);
        let helper = crate::full_path(&helper).unwrap();
        std::fs::remove_dir_all(&app).unwrap();
        (deps, diags.iter().map(|d| (d.position(toml).0, d.render(toml, &app))).collect(), helper)
    }

    #[test]
    fn every_way_to_write_a_crate_gets_its_full_path() {
        let toml = "# ความเห็น
[package]
name = \"mine\"
[dependencies]
serde = { version = \"1\", features = [
  \"derive\", # หนึ่ง
] }
a = { path = \"../คลัง/ตัวช่วย\" }
b.path = '../คลัง/ตัวช่วย'
[dependencies.c]
path = \"\"\"../คลัง/ตัวช่วย\"\"\"
default-features = false
[target.'cfg(windows)'.dependencies]
d = \"0.2\"
[target.'cfg(unix)'.dependencies.e]
path = \"../คลัง/ตัวช่วย\"
[patch.crates-io.f]
path = \"../คลัง/ตัวช่วย\"
";
        let (deps, errors, helper) = read("ways", toml);
        assert!(errors.is_empty(), "{errors:#?}");
        let p = quoted(&helper.display().to_string());
        assert_eq!(
            deps.toml,
            format!("\"serde\" = {{ \"version\" = \"1\", \"features\" = [\"derive\"] }}\n\"a\" = {{ \"path\" = {p} }}\n\"b\" = {{ \"path\" = {p} }}\n\"c\" = {{ \"path\" = {p}, \"default-features\" = false }}\n\n\
                     [target.\"cfg(windows)\".dependencies]\n\"d\" = \"0.2\"\n\n[target.\"cfg(unix)\".dependencies]\n\"e\" = {{ \"path\" = {p} }}\n\n[patch.\"crates-io\"]\n\"f\" = {{ \"path\" = {p} }}\n")
        );
        assert!(Document::parse(deps.toml.as_str()).is_ok());
        assert_eq!(deps.folders, vec![helper; 5]);
    }

    #[test]
    fn what_does_not_work_is_an_error() {
        for (n, (toml, line, words)) in [
            ("[dependencies]\nfoo = { ก = 1 }", 2, "Cannot read native/Cargo.toml: invalid unquoted key"),
            ("[dependencies]\nfoo = \"1\" bar = \"2\"", 2, "Cannot read native/Cargo.toml"),
            ("foo = \"1\"", 1, "must be inside a [dependencies] section"),
            ("[dependencies]\nfoo = 1.0", 2, "Versions are texts in quotes, such as foo = \"1.0\""),
            ("[dependencies]\nfoo = { version = 1 }", 2, "Versions are texts in quotes"),
            ("[dependencies]\nfoo = { path = \"../คลัง\" }", 2, "Cannot find a crate in the folder ../คลัง\n"),
            ("[dependencies]\nfoo.path = \"../x\"", 2, "Cannot find a crate in the folder ../x"),
            ("[target.'cfg(unix)'.dependencies.foo]\npath = \"../x\"", 2, "Cannot find a crate in the folder ../x"),
            ("[patch.crates-io.foo]\npath = \"../x\"", 2, "Cannot find a crate in the folder ../x"),
            ("[dependencies]\nrecur-runtime = \"1\"", 2, "cannot declare recur-runtime"),
            ("[dependencies]\nfoo.package = \"recur-runtime\"", 2, "cannot declare recur-runtime"),
            ("[target.x.dependencies.foo]\npackage = \"recur-runtime\"", 1, "cannot declare recur-runtime"),
            ("[features]\nx = []", 1, "Section [features] is not allowed"),
            ("[build-dependencies]\ncc = \"1\"", 1, "Section [build-dependencies] is not allowed"),
            ("[target.x.dev-dependencies]\ncc = \"1\"", 1, "Section [target.x.dev-dependencies] is not allowed"),
            ("[profile.release]\nlto = false", 1, "Section [profile] is not allowed"),
            ("[[bin]]\nname = \"x\"", 1, "Section [bin] is not allowed"),
            ("[package]\nname = \"x\"\nbuild = \"build.rs\"", 3, "build in [package] does nothing"),
            ("[package]\nedition = \"2024\"", 2, "edition in [package] does nothing"),
        ].into_iter().enumerate() {
            let errors = read(&n.to_string(), toml).1;
            assert!(errors.iter().any(|(l, m)| *l == line && m.contains(words)), "wanted {words:?} on line {line} of {toml:?}, got {errors:#?}");
        }
    }

    #[test]
    fn versions_of_recur_and_of_earlier_builds_are_kept() {
        let file = |list: &[(&str, &str, &str)]| -> String {
            list.iter().map(|(n, v, d)| format!("[[package]]\r\nname = \"{n}\"\r\nversion = \"{v}\"\r\ndependencies = [{d}]\r\n\r\n")).collect()
        };
        let recur = file(&[("recur-runtime", "0.11.0", "\"zip\""), ("zip", "1.5.0", ""), ("tls", "0.4.2", "\"zip\""), ("old", "0.3.1", "")]);
        let all = |app: &str| {
            let text = lock(&recur, app).unwrap();
            let d = Document::parse(text.as_str()).unwrap();
            let l = d["package"].as_array_of_tables().unwrap();
            l.iter().map(|p| format!("{} {} [{}]", super::text(p, "name"), super::text(p, "version"), p["dependencies"].as_array().unwrap().iter().map(|d| d.as_str().unwrap()).collect::<Vec<_>>().join(", "))).collect::<Vec<_>>()
        };
        // The app needed a newer zip. What it does not use yet still has the version of Recur.
        let app = [("recur-runtime", "0.11.0", "\"zip\""), ("zip", "1.6.0", ""), ("old", "0.2.9", "\"zip\"")];
        assert_eq!(all(&file(&app)), ["recur-runtime 0.11.0 [zip 1.6.0]", "zip 1.6.0 []", "old 0.2.9 [zip 1.6.0]", "tls 0.4.2 [zip 1.5.0]", "old 0.3.1 []"]);
        // Built with an older Recur before: now the versions of this one count.
        let app = [("recur-runtime", "0.10.0", "\"zip\""), ("zip", "1.4.0", ""), ("mine", "1.0.0", "\"zip\"")];
        assert_eq!(all(&file(&app)), ["recur-runtime 0.11.0 [zip 1.5.0]", "zip 1.5.0 []", "tls 0.4.2 [zip 1.5.0]", "old 0.3.1 []", "recur-runtime 0.10.0 [zip 1.4.0]", "mine 1.0.0 [zip 1.4.0]"]);
        assert!(lock(&recur, "<<<<<<< HEAD\n").is_err());
    }
}
