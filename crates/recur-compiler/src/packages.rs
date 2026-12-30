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

/// Result of resolving an import specifier against the app's configured packages.
pub enum PackageTarget {
    /// Main entry module (with optional auto-loaded default CSS).
    Entry { pkg: usize, file: PathBuf, css: Option<PathBuf> },
    /// Subpath TSX/TS module inside a package.
    Module { pkg: usize, file: PathBuf },
    /// Subpath CSS file inside a package.
    Css { file: PathBuf },
    /// Subpath raster image inside a package.
    Image { file: PathBuf },
    /// Subpath SVG file inside a package.
    Svg { file: PathBuf },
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
pub fn load_packages(app_dir: &Path, config_path: &Path, val: &serde_json::Value, app_permissions: &[String]) -> Result<Vec<Package>, Failure> {
    let Some(map) = val.as_object() else {
        return Err(Failure::one(
            config_path,
            "packages in recur.json must be { \"name\": \"./folder\" }",
            Some("Such as \"packages\": { \"ui-kit\": \"./packages/ui-kit\" }".into()),
        ));
    };
    let mut out = Vec::with_capacity(map.len());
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
                                None,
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

    Ok(Package { name: name.to_string(), dir, manifest, version, entry, css, native, permissions })
}

/// Resolves an import specifier like `"ui-kit"`, `"ui-kit/styles.css"`, or `"ui-kit/Badge"` against `packages`.
pub fn resolve(packages: &[Package], from: &str) -> Option<Result<PackageTarget, String>> {
    for (idx, pkg) in packages.iter().enumerate() {
        if from == pkg.name {
            return Some(Ok(PackageTarget::Entry { pkg: idx, file: pkg.entry.clone(), css: pkg.css.clone() }));
        }
        let Some(sub) = from.strip_prefix(&pkg.name).and_then(|s| s.strip_prefix('/')) else {
            continue;
        };
        if sub.is_empty() || sub.starts_with('/') || sub.contains("..") {
            return Some(Err(format!("Invalid path in package import {from:?}")));
        }
        let ending = sub.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
        if sub.ends_with(".css") {
            let candidates = [sub.to_string(), format!("src/{sub}")];
            if let Some(file) = candidates.iter().find_map(|c| inside_dir(&pkg.dir, c).filter(|p| p.is_file())) {
                return Some(Ok(PackageTarget::Css { file }));
            }
            return Some(Err(format!("Cannot find {from:?} in package {:?}", pkg.name)));
        }
        if matches!(ending.as_str(), "png" | "jpg" | "jpeg") {
            let candidates = [sub.to_string(), format!("src/{sub}")];
            if let Some(file) = candidates.iter().find_map(|c| inside_dir(&pkg.dir, c).filter(|p| p.is_file())) {
                return Some(Ok(PackageTarget::Image { file }));
            }
            return Some(Err(format!("Cannot find {from:?} in package {:?}", pkg.name)));
        }
        if ending == "svg" {
            let candidates = [sub.to_string(), format!("src/{sub}")];
            if let Some(file) = candidates.iter().find_map(|c| inside_dir(&pkg.dir, c).filter(|p| p.is_file())) {
                return Some(Ok(PackageTarget::Svg { file }));
            }
            return Some(Err(format!("Cannot find {from:?} in package {:?}", pkg.name)));
        }
        let candidates = [
            sub.to_string(),
            format!("{sub}.tsx"),
            format!("{sub}.ts"),
            format!("{sub}/index.tsx"),
            format!("src/{sub}"),
            format!("src/{sub}.tsx"),
            format!("src/{sub}.ts"),
            format!("src/{sub}/index.tsx"),
        ];
        if let Some(file) = candidates.iter().find_map(|c| inside_dir(&pkg.dir, c).filter(|p| p.is_file())) {
            if matches!(file.extension().and_then(|e| e.to_str()), Some("tsx" | "ts")) {
                return Some(Ok(PackageTarget::Module { pkg: idx, file }));
            }
        }
        return Some(Err(format!("Cannot find {from:?} in package {:?}", pkg.name)));
    }
    None
}
