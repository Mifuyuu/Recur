//! Local Recur packages declared in `recur.json` under `"packages"`.
//!
//! A package is a folder containing TSX components, CSS, assets, and optionally `native/mod.rs`
//! Rust commands, described by an optional `recur-package.json` manifest.
use crate::{full_path, native, Failure};
use std::path::{Component, Path, PathBuf};

/// A resolved local package declared in `recur.json`.
#[derive(Clone, Debug, PartialEq)]
pub struct Package {
    /// Import specifier name (e.g. `"ui-kit"` or `"@acme/ui"`).
    pub name: String,
    /// Canonical path to the package root directory.
    pub dir: PathBuf,
    /// Path to `recur-package.json`, if present.
    pub manifest: Option<PathBuf>,
    /// Version declared in `recur-package.json` (empty if omitted).
    pub version: String,
    /// Main TSX/TS entry file for `import { ... } from "<name>"`.
    pub entry: PathBuf,
    /// Optional default CSS file auto-loaded when the package entry is imported.
    pub css: Option<PathBuf>,
    /// Optional `native/mod.rs` file for package Rust commands.
    pub native: Option<PathBuf>,
    /// Permissions requested in `recur-package.json`.
    pub permissions: Vec<String>,
}

/// Checks whether `name` is a valid package specifier (`name` or `@scope/name`).
pub fn valid_package_name(name: &str) -> bool {
    if name.is_empty() || name == "recur" || name == "react" {
        return false;
    }
    let seg_ok = |s: &str| {
        (1..=64).contains(&s.len())
            && s.starts_with(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit())
            && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
    };
    if let Some(rest) = name.strip_prefix('@') {
        let Some((scope, pkg)) = rest.split_once('/') else { return false };
        !pkg.contains('/') && seg_ok(scope) && seg_ok(pkg)
    } else {
        !name.contains('/') && seg_ok(name)
    }
}

/// Ensures `rel` is a clean relative path that resolves inside `root` (preventing `..` escape).
fn inside_dir(root: &Path, rel: &str) -> Option<PathBuf> {
    let p = Path::new(rel);
    if p.is_absolute() {
        return None;
    }
    for comp in p.components() {
        if matches!(comp, Component::ParentDir | Component::RootDir | Component::Prefix(_)) {
            return None;
        }
    }
    let full = full_path(&root.join(p))?;
    full.starts_with(root).then_some(full)
}

/// Parses `"packages": { "name": "./path" | { "path": "./path", "version": "1.0.0" } }` from `recur.json`.
pub fn load_packages(app_dir: &Path, config_path: &Path, val: &serde_json::Value, app_permissions: &[String], app_entry: &Path) -> Result<Vec<Package>, Failure> {
    let Some(map) = val.as_object() else {
        return Err(Failure::one(
            config_path,
            "packages in recur.json must be { \"name\": \"./folder\" }",
            Some("Such as \"packages\": { \"ui-kit\": \"./packages/ui-kit\" }".into()),
        ));
    };
    let app_entry = full_path(app_entry);
    let mut out: Vec<Package> = Vec::with_capacity(map.len());
    for (name, spec) in map {
        if !valid_package_name(name) {
            return Err(Failure::one(
                config_path,
                format!("The package name {name:?} in recur.json cannot be used"),
                Some("Use lowercase a-z, 0-9, - and _ (or @scope/name), and do not use \"recur\" or \"react\"".into()),
            ));
        }
        let (rel_path, want_version): (String, Option<String>) = match spec {
            serde_json::Value::String(s) => (s.clone(), None),
            serde_json::Value::Object(obj) => {
                let mut p = None;
                let mut ver = None;
                for (k, v) in obj {
                    match (k.as_str(), v.as_str()) {
                        ("path", Some(s)) => p = Some(s.to_string()),
                        ("version", Some(s)) => ver = Some(s.to_string()),
                        ("path" | "version", _) => {
                            return Err(Failure::one(config_path, format!("The {k} of package {name:?} in recur.json must be text"), None));
                        }
                        _ => {
                            return Err(Failure::one(
                                config_path,
                                format!("Unknown setting {k} in package {name:?}"),
                                Some("Available: path and version".into()),
                            ));
                        }
                    }
                }
                let Some(p) = p else {
                    return Err(Failure::one(
                        config_path,
                        format!("Package {name:?} in recur.json needs a path"),
                        Some(format!("Write \"{name}\": {{ \"path\": \"./packages/{name}\" }}")),
                    ));
                };
                (p, ver)
            }
            _ => {
                return Err(Failure::one(
                    config_path,
                    format!("Package {name:?} in recur.json must be a folder path or {{ \"path\": \"...\" }}"),
                    None,
                ));
            }
        };
        let raw_dir = app_dir.join(&rel_path);
        let Some(pkg_dir) = full_path(&raw_dir).filter(|p| p.is_dir()) else {
            return Err(Failure::one(
                config_path,
                format!("Cannot find the folder {rel_path:?} for package {name:?}"),
                Some("The path starts at the folder that has recur.json, such as \"./packages/ui-kit\"".into()),
            ));
        };
        // Which package a file is part of, and with it what the file may do, goes by its folder.
        if app_entry.as_ref().is_some_and(|e| e.starts_with(&pkg_dir)) {
            return Err(Failure::one(config_path, format!("The folder {rel_path:?} of package {name:?} has the app itself in it"), Some(format!("Give the package a folder of its own, such as \"./packages/{name}\""))));
        }
        if let Some(p) = out.iter().find(|p| p.dir == pkg_dir) {
            return Err(Failure::one(config_path, format!("The packages {:?} and {name:?} are the same folder", p.name), Some("Keep one of the two names in recur.json".into())));
        }
        let pkg = load_one(name, pkg_dir, want_version.as_deref(), config_path, app_permissions)?;
        out.push(pkg);
    }
    Ok(out)
}

fn load_one(name: &str, dir: PathBuf, want_version: Option<&str>, config_path: &Path, app_permissions: &[String]) -> Result<Package, Failure> {
    let manifest_path = dir.join("recur-package.json");
    let mut version = String::new();
    let mut entry_rel: Option<String> = None;
    let mut css_rel: Option<String> = None;
    let mut permissions = Vec::new();
    let mut manifest = None;

    if manifest_path.is_file() {
        let text = std::fs::read_to_string(&manifest_path)
            .map_err(|e| Failure::one(&manifest_path, format!("Cannot read recur-package.json: {e}"), None))?;
        let v: serde_json::Value = serde_json::from_str(&text)
            .map_err(|e| Failure::one(&manifest_path, format!("Cannot read recur-package.json: {e}"), None))?;
        let Some(obj) = v.as_object() else {
            return Err(Failure::one(&manifest_path, "recur-package.json must be { ... }", None));
        };
        for (k, v) in obj {
            match (k.as_str(), v.as_str()) {
                ("name", Some(s)) if valid_package_name(s) => {}
                ("name", _) => {
                    return Err(Failure::one(&manifest_path, "The name in recur-package.json cannot be used", None));
                }
                ("version", Some(s)) if recur_installer::version::parse(s).is_some() => version = s.to_string(),
                ("version", _) => {
                    return Err(Failure::one(
                        &manifest_path,
                        "The version in recur-package.json cannot be used",
                        Some("Write it as 1 to 4 numbers separated by dots, such as \"0.1.0\"".into()),
                    ));
                }
                ("entry", Some(s)) => entry_rel = Some(s.to_string()),
                ("css", Some(s)) => css_rel = Some(s.to_string()),
                ("permissions", _) if v.is_array() => {
                    for p in v.as_array().unwrap() {
                        let p = p.as_str().unwrap_or("");
                        if !native::known_permission(p) {
                            return Err(Failure::one(
                                &manifest_path,
                                format!("Unknown permission {p:?} in recur-package.json"),
                                Some("These are the same as in recur.json, such as \"files:read\", \"network:https://api.example.com\" or \"command:kit.count\". Write each one in full, without *".into()),
                            ));
                        }
                        if !permissions.iter().any(|x| x == p) {
                            permissions.push(p.to_string());
                        }
                    }
                }
                ("entry" | "css" | "permissions", _) => {
                    return Err(Failure::one(&manifest_path, format!("The value of {k} in recur-package.json is not valid"), None));
                }
                _ => {
                    return Err(Failure::one(
                        &manifest_path,
                        format!("Unknown setting {k} in recur-package.json"),
                        Some("Available: name, version, entry, css and permissions".into()),
                    ));
                }
            }
        }
        manifest = full_path(&manifest_path);
    }

    if let Some(expected) = want_version {
        if version.is_empty() {
            return Err(Failure::one(
                config_path,
                format!("Package {name:?} has no version in recur-package.json, but recur.json requires {expected:?}"),
                Some("Add \"version\" to recur-package.json or remove \"version\" from recur.json".into()),
            ));
        }
        if version != expected {
            return Err(Failure::one(
                config_path,
                format!("Package {name:?} is version {version:?}, but recur.json requires {expected:?}"),
                Some("Update the package folder or change \"version\" in recur.json".into()),
            ));
        }
    }

    // The app must explicitly agree to every permission declared by the package.
    for p in &permissions {
        if !app_permissions.iter().any(|x| x == p) {
            return Err(Failure::one(
                config_path,
                format!("Package {name:?} needs the permission {p}"),
                Some(format!("Add \"{p}\" to permissions in recur.json to allow this package to use it")),
            ));
        }
    }

    let entry = if let Some(rel) = entry_rel {
        let Some(p) = inside_dir(&dir, &rel).filter(|p| p.is_file()) else {
            return Err(Failure::one(
                manifest.as_deref().unwrap_or(config_path),
                format!("Cannot find the entry file {rel:?} inside package {name:?}"),
                None,
            ));
        };
        p
    } else {
        let defaults = ["src/index.tsx", "index.tsx", "src/index.ts", "index.ts"];
        let Some(p) = defaults.iter().find_map(|rel| inside_dir(&dir, rel).filter(|p| p.is_file())) else {
            return Err(Failure::one(
                config_path,
                format!("Package {name:?} has no entry file"),
                Some("Create src/index.tsx in the package folder, or set \"entry\" in recur-package.json".into()),
            ));
        };
        p
    };

    let css = if let Some(rel) = css_rel {
        let Some(p) = inside_dir(&dir, &rel).filter(|p| p.is_file()) else {
            return Err(Failure::one(
                manifest.as_deref().unwrap_or(config_path),
                format!("Cannot find the CSS file {rel:?} inside package {name:?}"),
                None,
            ));
        };
        Some(p)
    } else {
        None
    };

    let native = inside_dir(&dir, "native/mod.rs").filter(|p| p.is_file());
    let crates = dir.join("native/Cargo.toml");
    if crates.is_file() {
        return Err(Failure::one(&crates, format!("The package {name:?} has native/Cargo.toml, but packages cannot bring Rust crates yet"), Some("Remove the file, and list the crates in native/Cargo.toml of the app".into())));
    }

    Ok(Package { name: name.to_string(), dir, manifest, version, entry, css, native, permissions })
}

/// The package that a file is part of: the one with the nearest folder around it.
pub fn owner(packages: &[Package], file: &Path) -> Option<usize> {
    (0..packages.len()).filter(|&i| file.starts_with(&packages[i].dir)).max_by_key(|&i| packages[i].dir.components().count())
}

/// The file that `"ui-kit"`, `"ui-kit/styles.css"` or `"ui-kit/Badge"` stands for, and the CSS that comes with it.
/// `None` if no package has this name.
pub fn resolve(packages: &[Package], from: &str) -> Option<Result<(PathBuf, Option<PathBuf>), String>> {
    let (pkg, sub) = packages.iter().find_map(|p| Some((p, from.strip_prefix(&p.name)?)).filter(|(_, sub)| sub.is_empty() || sub.starts_with('/')))?;
    if sub.is_empty() {
        return Some(Ok((pkg.entry.clone(), pkg.css.clone())));
    }
    let sub = &sub[1..];
    let mut tries = ["", "src/"].iter().flat_map(|f| ["", ".tsx", ".ts", "/index.tsx"].map(|end| format!("{f}{sub}{end}")));
    let file = tries.find_map(|t| inside_dir(&pkg.dir, &t).filter(|p| !sub.is_empty() && p.is_file()));
    Some(file.map(|f| (f, None)).ok_or(format!("Looked in the folder of the package {:?} and in its src folder. The ending can be left out for .tsx and .ts", pkg.name)))
}
