//! `recur doctor [folder]`: check the local toolchain, Recur runtime files, and optionally an app.
use crate::resource::{About, Resources};
use crate::{app_name, home, print};
use recur_compiler::diag::Level;
use std::path::Path;
use std::process::{exit, Command};

/// Runs environment and (when available or explicitly requested) app diagnostics.
pub fn run(dir: &Path, explicit_dir: bool, target: Option<&str>) {
    let mut problems = 0usize;
    println!("Recur v{}", env!("CARGO_PKG_VERSION"));
    check_home(&mut problems);
    check_toolchain(target, &mut problems);
    check_platform(&mut problems);
    check_app(dir, explicit_dir, &mut problems);
    if problems == 0 {
        println!("Doctor: all checks passed");
    } else {
        eprintln!("Doctor: {problems} problem(s) found");
        exit(1);
    }
}

fn ok(msg: impl std::fmt::Display) {
    println!("  [ok]   {msg}");
}

fn warn(msg: impl std::fmt::Display) {
    println!("  [warn] {msg}");
}

fn fail_check(problems: &mut usize, msg: impl std::fmt::Display) {
    *problems += 1;
    eprintln!("  [fail] {msg}");
}

fn check_home(problems: &mut usize) {
    let root = home();
    let has_runtime = root.join("crates/recur-runtime").is_dir();
    let has_installer = root.join("crates/recur-installer").is_dir();
    if has_runtime && has_installer {
        ok(format!("Recur runtime found at {}", root.display()));
    } else {
        fail_check(
            problems,
            format!("Cannot find Recur runtime crates under {}. Set RECUR_HOME to the Recur folder", root.display()),
        );
    }
}

fn check_toolchain(target: Option<&str>, problems: &mut usize) {
    let min = parse_version(env!("CARGO_PKG_RUST_VERSION")).unwrap_or((1, 97, 0));
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    match Command::new(&rustc).arg("--version").output() {
        Ok(out) if out.status.success() => {
            let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
            match parse_version(&text) {
                Some(v) if v >= min => ok(format!("Rust toolchain: {text}")),
                Some(_) => fail_check(
                    problems,
                    format!("Rust {text} is older than required {}.{}. Run: rustup update", min.0, min.1),
                ),
                None => warn(format!("Rust toolchain detected ({text}), could not parse version")),
            }
        }
        _ => fail_check(
            problems,
            "rustc not found (needed for recur build/run; recur dev works without Rust). Install from https://rustup.rs",
        ),
    }

    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    match Command::new(&cargo).arg("--version").output() {
        Ok(out) if out.status.success() => {
            let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
            ok(format!("Cargo: {text}"));
        }
        _ => fail_check(problems, "cargo not found. Install Rust from https://rustup.rs"),
    }

    if let Some(t) = target {
        check_target(t, problems);
    }
}

fn check_target(target: &str, problems: &mut usize) {
    match Command::new("rustup").args(["target", "list", "--installed"]).output() {
        Ok(out) if out.status.success() => {
            let installed = String::from_utf8_lossy(&out.stdout);
            if installed.lines().any(|l| l.trim() == target) {
                ok(format!("Rust target {target} is installed"));
            } else {
                fail_check(problems, format!("Rust target {target} is not installed. Run: rustup target add {target}"));
            }
        }
        _ => warn(format!("Could not query rustup for target {target}")),
    }
    if cfg!(unix) && target.contains("windows-gnu") {
        if command_on_path("x86_64-w64-mingw32-gcc") {
            ok("MinGW linker (x86_64-w64-mingw32-gcc) found");
        } else {
            let install = if cfg!(target_os = "macos") {
                "brew install mingw-w64"
            } else {
                "sudo apt install gcc-mingw-w64-x86-64"
            };
            fail_check(problems, format!("MinGW linker x86_64-w64-mingw32-gcc not found ({install})"));
        }
    }
}

fn check_platform(problems: &mut usize) {
    let _ = problems;
    #[cfg(target_os = "linux")]
    {
        if command_on_path("zenity") {
            ok("File dialog helper: zenity");
        } else if command_on_path("kdialog") {
            ok("File dialog helper: kdialog");
        } else {
            warn("Neither zenity nor kdialog found on PATH (needed if an app opens file dialogs on Linux)");
        }
    }
    #[cfg(target_os = "macos")]
    {
        if command_on_path("osascript") {
            ok("File dialog helper: osascript");
        } else {
            warn("osascript not found on PATH (needed if an app opens file dialogs on macOS)");
        }
        if command_on_path("cc") {
            ok("C linker (cc / Xcode Command Line Tools) found");
        } else {
            fail_check(problems, "C linker (cc) not found. Install Xcode Command Line Tools with: xcode-select --install");
        }
    }
}

fn check_app(dir: &Path, explicit_dir: bool, problems: &mut usize) {
    if !dir.is_dir() {
        if explicit_dir {
            fail_check(problems, format!("Cannot find the folder {}", dir.display()));
        }
        return;
    }
    if !dir.join("recur.json").exists() {
        if explicit_dir {
            fail_check(problems, format!("Cannot find recur.json in {}", dir.display()));
        } else {
            ok("No recur.json in current folder (checked environment only)");
        }
        return;
    }

    match recur_compiler::compile(dir) {
        Ok(out) => {
            if out.warnings.is_empty() {
                ok(format!("App \"{}\" compiles cleanly", out.config.title));
            } else {
                print(&out.warnings, dir);
                warn(format!("App \"{}\" compiles with {} warning(s)", out.config.title, out.warnings.len()));
            }
            let name = app_name(dir);
            let about = About {
                title: &out.config.title,
                publisher: &out.config.publisher,
                version: &out.config.version,
                file: &format!("{name}.exe"),
                dialogs: false,
            };
            match Resources::new(out.config.icon.as_deref(), &about) {
                Ok(_) => ok("App icon and metadata are valid"),
                Err(e) => fail_check(problems, format!("App icon/metadata error: {e}")),
            }
            let missing: Vec<&str> = [("id", out.config.id.is_empty()), ("version", out.config.version.is_empty())]
                .iter()
                .filter(|m| m.1)
                .map(|m| m.0)
                .collect();
            if missing.is_empty() {
                ok(format!("Installer config ready ({} v{})", out.config.id, out.config.version));
            } else {
                warn(format!("Missing {} in recur.json (only needed for recur installer / recur update)", missing.join(" and ")));
            }
            if !out.config.packages.is_empty() {
                let names: Vec<String> = out.config.packages.iter().map(|p| {
                    if p.version.is_empty() { p.name.clone() } else { format!("{}@{}", p.name, p.version) }
                }).collect();
                ok(format!("Packages: {}", names.join(", ")));
            }
            let dts = dir.join("recur.d.ts");
            if let Ok(existing) = std::fs::read_to_string(&dts) {
                if existing != include_str!("new/recur.d.ts") {
                    warn("recur.d.ts differs from this version of Recur");
                }
            }
        }
        Err(f) => {
            print(&f.diags, dir);
            let n = f.diags.iter().filter(|d| d.level == Level::Error).count();
            fail_check(problems, format!("App failed to compile ({n} error(s))"));
        }
    }
}

fn command_on_path(name: &str) -> bool {
    let Some(paths) = std::env::var_os("PATH") else { return false };
    std::env::split_paths(&paths).any(|dir| {
        let candidate = dir.join(name);
        candidate.is_file()
    })
}

/// Extracts the first `major.minor[.patch]` semantic version from a string like `rustc 1.100.0 (...)`.
pub(crate) fn parse_version(text: &str) -> Option<(u32, u32, u32)> {
    for token in text.split_whitespace() {
        let clean = token.split(['-', '+']).next().unwrap_or(token);
        let mut parts = clean.split('.');
        let Ok(major) = parts.next()?.parse::<u32>() else { continue };
        let Ok(minor) = parts.next()?.parse::<u32>() else { continue };
        let patch = parts.next().and_then(|p| p.parse::<u32>().ok()).unwrap_or(0);
        return Some((major, minor, patch));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::parse_version;

    #[test]
    fn parses_rustc_and_msrv_versions() {
        assert_eq!(parse_version("1.97"), Some((1, 97, 0)));
        assert_eq!(parse_version("rustc 1.97.0 (abc123 2026-05-01)"), Some((1, 97, 0)));
        assert_eq!(parse_version("rustc 1.100.2-nightly (xyz)"), Some((1, 100, 2)));
        assert!(parse_version("rustc 1.100.0 (abc)").unwrap() >= parse_version("1.97").unwrap());
        assert!(parse_version("rustc 1.96.5 (abc)").unwrap() < parse_version("1.97").unwrap());
        assert_eq!(parse_version("no version here"), None);
    }
}
