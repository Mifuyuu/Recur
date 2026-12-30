//! Parses and validates `native/Cargo.toml` so an app's Rust code in `native/` can use external crates.
use crate::diag::{Diag, Level};
use std::path::{Path, PathBuf};

/// Validated Cargo manifest fragments extracted from `native/Cargo.toml`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NativeDeps {
    /// Key-value entries to append directly under `[dependencies]`.
    pub deps: Vec<String>,
    /// Extra sections such as `[dependencies.foo]`, `[target.'cfg(...)'.dependencies]`, `[patch.crates-io]`.
    pub sections: Vec<String>,
}

impl NativeDeps {
    pub fn is_empty(&self) -> bool {
        self.deps.is_empty() && self.sections.is_empty()
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Section {
    Root,
    Deps,
    DepSub,
    TargetDeps,
    Patch,
    Ignore,
}

/// Reads and validates `app_dir/native/Cargo.toml` if present.
pub fn load(app_dir: &Path, diags: &mut Vec<Diag>) -> NativeDeps {
    let native_dir = app_dir.join("native");
    let manifest = native_dir.join("Cargo.toml");
    if !manifest.exists() {
        return NativeDeps::default();
    }
    let text = match std::fs::read_to_string(&manifest) {
        Ok(t) => t,
        Err(e) => {
            diags.push(Diag { level: Level::Error, file: manifest, span: (0, 0), message: format!("Cannot read native/Cargo.toml: {e}"), hint: None });
            return NativeDeps::default();
        }
    };
    parse(&text, &native_dir, &manifest, diags)
}

pub fn parse(source: &str, native_dir: &Path, manifest: &Path, diags: &mut Vec<Diag>) -> NativeDeps {
    let mut out = NativeDeps::default();
    let mut sec = Section::Root;
    let mut current_section_lines: Vec<String> = Vec::new();
    let mut pending = String::new();
    let mut pending_span: (usize, usize) = (0, 0);
    let mut bracket_depth: i32 = 0;

    let flush_section = |sec: Section, lines: &mut Vec<String>, out: &mut NativeDeps| {
        if matches!(sec, Section::DepSub | Section::TargetDeps | Section::Patch) && !lines.is_empty() {
            out.sections.push(lines.join("\n"));
        }
        lines.clear();
    };

    let mut offset = 0usize;
    for raw_line in source.split_inclusive('\n') {
        let line_start = offset;
        offset += raw_line.len();
        let line = raw_line.trim_end_matches(['\r', '\n']);
        let trimmed = strip_comment(line).trim();

        if bracket_depth > 0 {
            pending.push('\n');
            pending.push_str(line);
            pending_span.1 = line_start + line.len();
            bracket_depth += net_brackets(trimmed);
            if bracket_depth < 0 {
                diags.push(Diag { level: Level::Error, file: manifest.to_path_buf(), span: (line_start, line_start + line.len().max(1)), message: "Unmatched closing bracket in native/Cargo.toml".into(), hint: None });
                bracket_depth = 0;
                pending.clear();
                continue;
            }
            if bracket_depth == 0 {
                handle_entry(&pending, pending_span, sec, native_dir, manifest, &mut out, &mut current_section_lines, diags);
                pending.clear();
            }
            continue;
        }

        if trimmed.is_empty() {
            continue;
        }

        if trimmed.starts_with('[') {
            flush_section(sec, &mut current_section_lines, &mut out);
            let span = (line_start, line_start + line.len());
            if trimmed.starts_with("[[") || !trimmed.ends_with(']') {
                diags.push(Diag {
                    level: Level::Error,
                    file: manifest.to_path_buf(),
                    span,
                    message: format!("Section {trimmed} is not allowed in native/Cargo.toml"),
                    hint: Some("Put crates under [dependencies], [target.'cfg(...)'.dependencies], or [patch.crates-io]".into()),
                });
                sec = Section::Ignore;
                continue;
            }
            let header = trimmed[1..trimmed.len() - 1].trim();
            sec = classify_header(header, span, manifest, diags);
            if matches!(sec, Section::DepSub | Section::TargetDeps | Section::Patch) {
                current_section_lines.push(trimmed.to_string());
            }
            continue;
        }

        if sec == Section::Ignore {
            continue;
        }
        if sec == Section::Root {
            diags.push(Diag {
                level: Level::Error,
                file: manifest.to_path_buf(),
                span: (line_start, line_start + line.len()),
                message: "Entries in native/Cargo.toml must be inside a [dependencies] section".into(),
                hint: Some("Add [dependencies] above your crates".into()),
            });
            continue;
        }

        let delta = net_brackets(trimmed);
        if delta < 0 {
            diags.push(Diag { level: Level::Error, file: manifest.to_path_buf(), span: (line_start, line_start + line.len()), message: "Unmatched closing bracket in native/Cargo.toml".into(), hint: None });
            continue;
        }
        if delta > 0 {
            pending.clear();
            pending.push_str(line);
            pending_span = (line_start, line_start + line.len());
            bracket_depth = delta;
            continue;
        }
        handle_entry(line, (line_start, line_start + line.len()), sec, native_dir, manifest, &mut out, &mut current_section_lines, diags);
    }

    if bracket_depth > 0 {
        diags.push(Diag { level: Level::Error, file: manifest.to_path_buf(), span: pending_span, message: "Unclosed bracket or brace in native/Cargo.toml".into(), hint: None });
    }
    flush_section(sec, &mut current_section_lines, &mut out);
    out
}

fn classify_header(header: &str, span: (usize, usize), manifest: &Path, diags: &mut Vec<Diag>) -> Section {
    let parts = split_toml_path(header);
    match parts.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["dependencies"] => Section::Deps,
        ["dependencies", name] => {
            if *name == "recur-runtime" {
                diags.push(Diag {
                    level: Level::Error,
                    file: manifest.to_path_buf(),
                    span,
                    message: "native/Cargo.toml cannot declare recur-runtime".into(),
                    hint: Some("Recur adds recur-runtime automatically".into()),
                });
                Section::Ignore
            } else {
                Section::DepSub
            }
        }
        ["target", _, "dependencies"] => Section::TargetDeps,
        ["target", _, "dependencies", name] => {
            if *name == "recur-runtime" {
                diags.push(Diag {
                    level: Level::Error,
                    file: manifest.to_path_buf(),
                    span,
                    message: "native/Cargo.toml cannot declare recur-runtime".into(),
                    hint: Some("Recur adds recur-runtime automatically".into()),
                });
                Section::Ignore
            } else {
                Section::TargetDeps
            }
        }
        ["patch", _] | ["patch", _, _] => Section::Patch,
        // Allow `[package]` and `[lib]` so editors like rust-analyzer can inspect `native/` directly.
        ["package"] | ["lib"] => Section::Ignore,
        _ => {
            diags.push(Diag {
                level: Level::Error,
                file: manifest.to_path_buf(),
                span,
                message: format!("Section [{header}] is not allowed in native/Cargo.toml"),
                hint: Some("Put crates under [dependencies], [target.'cfg(...)'.dependencies], or [patch.crates-io]".into()),
            });
            Section::Ignore
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn handle_entry(
    entry: &str,
    span: (usize, usize),
    sec: Section,
    native_dir: &Path,
    manifest: &Path,
    out: &mut NativeDeps,
    current_section_lines: &mut Vec<String>,
    diags: &mut Vec<Diag>,
) {
    let clean = strip_comment_multiline(entry);
    let Some((raw_key, raw_val)) = split_key_value(&clean) else {
        diags.push(Diag { level: Level::Error, file: manifest.to_path_buf(), span, message: "Expected key = value in native/Cargo.toml".into(), hint: None });
        return;
    };
    let key = unquote_key(raw_key.trim());
    if matches!(sec, Section::Deps | Section::TargetDeps) && key == "recur-runtime" {
        diags.push(Diag {
            level: Level::Error,
            file: manifest.to_path_buf(),
            span,
            message: "native/Cargo.toml cannot declare recur-runtime".into(),
            hint: Some("Recur adds recur-runtime automatically".into()),
        });
        return;
    }
    if (sec == Section::DepSub && key == "package" && unquote_str(raw_val.trim()).as_deref() == Some("recur-runtime"))
        || has_package_recur_runtime(raw_val)
    {
        diags.push(Diag {
            level: Level::Error,
            file: manifest.to_path_buf(),
            span,
            message: "native/Cargo.toml cannot declare recur-runtime".into(),
            hint: Some("Recur adds recur-runtime automatically".into()),
        });
        return;
    }

    let rewritten = if matches!(sec, Section::DepSub) && key == "path" {
        match rewrite_path_literal(raw_val.trim(), native_dir, manifest, span, diags) {
            Some(lit) => format!("{} = {lit}", raw_key.trim()),
            None => return,
        }
    } else {
        match rewrite_inline_paths(raw_val, native_dir, manifest, span, diags) {
            Some(v) => format!("{} = {v}", raw_key.trim()),
            None => return,
        }
    };

    match sec {
        Section::Deps => out.deps.push(rewritten),
        Section::DepSub | Section::TargetDeps | Section::Patch => current_section_lines.push(rewritten),
        Section::Root | Section::Ignore => {}
    }
}

fn rewrite_path_literal(val: &str, native_dir: &Path, manifest: &Path, span: (usize, usize), diags: &mut Vec<Diag>) -> Option<String> {
    let Some(rel) = unquote_str(val) else {
        diags.push(Diag { level: Level::Error, file: manifest.to_path_buf(), span, message: "path must be a quoted string in native/Cargo.toml".into(), hint: None });
        return None;
    };
    let resolved = resolve_crate_path(native_dir, &rel);
    if !resolved.exists() {
        diags.push(Diag {
            level: Level::Error,
            file: manifest.to_path_buf(),
            span,
            message: format!("Cannot find crate folder {rel:?} referenced in native/Cargo.toml"),
            hint: Some(format!("Looked at {}", resolved.display())),
        });
        return None;
    }
    let normalized = resolved.display().to_string().replace('\\', "/");
    Some(format!("{normalized:?}"))
}

/// Rewrites `path = "..."` inside an inline table value `{ ... }`.
fn rewrite_inline_paths(val: &str, native_dir: &Path, manifest: &Path, span: (usize, usize), diags: &mut Vec<Diag>) -> Option<String> {
    let trimmed = val.trim();
    if !trimmed.starts_with('{') {
        return Some(trimmed.to_string());
    }
    let mut result = String::with_capacity(trimmed.len() + 32);
    let bytes = trimmed.as_bytes();
    let mut i = 0usize;
    let mut in_quote: Option<u8> = None;
    while i < bytes.len() {
        let b = bytes[i];
        if let Some(q) = in_quote {
            result.push(b as char);
            if b == b'\\' && q == b'"' && i + 1 < bytes.len() {
                i += 1;
                result.push(bytes[i] as char);
            } else if b == q {
                in_quote = None;
            }
            i += 1;
            continue;
        }
        if b == b'"' || b == b'\'' {
            in_quote = Some(b);
            result.push(b as char);
            i += 1;
            continue;
        }
        // Check for standalone key `path` followed by optional spaces and `=`.
        if trimmed[i..].starts_with("path") && (i == 0 || matches!(bytes[i - 1], b'{' | b',' | b' ' | b'\t' | b'\n' | b'\r')) {
            let mut j = i + 4;
            while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b'=' {
                j += 1;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                if let Some((lit_end, lit_str)) = read_string_literal(trimmed, j) {
                    let repl = rewrite_path_literal(lit_str, native_dir, manifest, span, diags)?;
                    result.push_str(&trimmed[i..j]);
                    result.push_str(&repl);
                    i = lit_end;
                    continue;
                }
            }
        }
        let ch = trimmed[i..].chars().next().unwrap();
        result.push(ch);
        i += ch.len_utf8();
    }
    Some(result)
}

fn has_package_recur_runtime(val: &str) -> bool {
    let trimmed = val.trim();
    if !trimmed.starts_with('{') {
        return false;
    }
    let bytes = trimmed.as_bytes();
    let mut i = 0usize;
    let mut in_quote: Option<u8> = None;
    while i < bytes.len() {
        let b = bytes[i];
        if let Some(q) = in_quote {
            if b == b'\\' && q == b'"' && i + 1 < bytes.len() {
                i += 2;
                continue;
            }
            if b == q {
                in_quote = None;
            }
            i += 1;
            continue;
        }
        if b == b'"' || b == b'\'' {
            in_quote = Some(b);
            i += 1;
            continue;
        }
        if trimmed[i..].starts_with("package") && (i == 0 || matches!(bytes[i - 1], b'{' | b',' | b' ' | b'\t' | b'\n' | b'\r')) {
            let mut j = i + 7;
            while j < bytes.len() && bytes[j].is_ascii_whitespace() { j += 1; }
            if j < bytes.len() && bytes[j] == b'=' {
                j += 1;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() { j += 1; }
                if let Some((_, lit)) = read_string_literal(trimmed, j) {
                    if unquote_str(lit).as_deref() == Some("recur-runtime") {
                        return true;
                    }
                }
            }
        }
        i += 1;
    }
    false
}

fn resolve_crate_path(native_dir: &Path, rel: &str) -> PathBuf {
    let p = Path::new(rel);
    let joined = if p.is_absolute() { p.to_path_buf() } else { native_dir.join(p) };
    crate::full_path(&joined).unwrap_or(joined)
}

fn read_string_literal(s: &str, start: usize) -> Option<(usize, &str)> {
    let b = s.as_bytes();
    let q = *b.get(start)?;
    if q != b'"' && q != b'\'' {
        return None;
    }
    let mut i = start + 1;
    while i < b.len() {
        if b[i] == b'\\' && q == b'"' && i + 1 < b.len() {
            i += 2;
            continue;
        }
        if b[i] == q {
            return Some((i + 1, &s[start..=i]));
        }
        i += 1;
    }
    None
}

fn unquote_str(s: &str) -> Option<String> {
    if s.len() < 2 {
        return None;
    }
    if s.starts_with('\'') && s.ends_with('\'') {
        return Some(s[1..s.len() - 1].to_string());
    }
    if s.starts_with('"') && s.ends_with('"') {
        let mut out = String::new();
        let mut chars = s[1..s.len() - 1].chars();
        while let Some(c) = chars.next() {
            if c == '\\' {
                match chars.next()? {
                    '\\' => out.push('\\'),
                    '"' => out.push('"'),
                    'n' => out.push('\n'),
                    'r' => out.push('\r'),
                    't' => out.push('\t'),
                    other => out.push(other),
                }
            } else {
                out.push(c);
            }
        }
        return Some(out);
    }
    None
}

fn unquote_key(k: &str) -> String {
    unquote_str(k).unwrap_or_else(|| k.to_string())
}

fn split_key_value(s: &str) -> Option<(&str, &str)> {
    let b = s.as_bytes();
    let mut in_quote: Option<u8> = None;
    let mut i = 0;
    while i < b.len() {
        if let Some(q) = in_quote {
            if b[i] == b'\\' && q == b'"' && i + 1 < b.len() { i += 2; continue; }
            if b[i] == q { in_quote = None; }
            i += 1;
            continue;
        }
        if b[i] == b'"' || b[i] == b'\'' {
            in_quote = Some(b[i]);
        } else if b[i] == b'=' {
            return Some((&s[..i], &s[i + 1..]));
        }
        i += 1;
    }
    None
}

fn split_toml_path(header: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut cur = String::new();
    let mut in_quote: Option<char> = None;
    let mut chars = header.chars().peekable();
    while let Some(c) = chars.next() {
        if let Some(q) = in_quote {
            if c == '\\' && q == '"' {
                if let Some(n) = chars.next() { cur.push(n); }
            } else if c == q {
                in_quote = None;
            } else {
                cur.push(c);
            }
            continue;
        }
        match c {
            '"' | '\'' => in_quote = Some(c),
            '.' => {
                parts.push(cur.trim().to_string());
                cur.clear();
            }
            _ => cur.push(c),
        }
    }
    parts.push(cur.trim().to_string());
    parts
}

fn strip_comment(line: &str) -> &str {
    let b = line.as_bytes();
    let mut in_quote: Option<u8> = None;
    let mut i = 0;
    while i < b.len() {
        if let Some(q) = in_quote {
            if b[i] == b'\\' && q == b'"' && i + 1 < b.len() { i += 2; continue; }
            if b[i] == q { in_quote = None; }
        } else if b[i] == b'"' || b[i] == b'\'' {
            in_quote = Some(b[i]);
        } else if b[i] == b'#' {
            return &line[..i];
        }
        i += 1;
    }
    line
}

fn strip_comment_multiline(s: &str) -> String {
    s.lines().map(strip_comment).collect::<Vec<_>>().join("\n")
}

fn net_brackets(s: &str) -> i32 {
    let b = s.as_bytes();
    let mut in_quote: Option<u8> = None;
    let mut depth = 0i32;
    let mut i = 0;
    while i < b.len() {
        if let Some(q) = in_quote {
            if b[i] == b'\\' && q == b'"' && i + 1 < b.len() { i += 2; continue; }
            if b[i] == q { in_quote = None; }
            i += 1;
            continue;
        }
        match b[i] {
            b'"' | b'\'' => in_quote = Some(b[i]),
            b'{' | b'[' => depth += 1,
            b'}' | b']' => depth -= 1,
            _ => {}
        }
        i += 1;
    }
    depth
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("recur-native-deps-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn parses_deps_rewrites_relative_paths_and_ignores_package_for_ide() {
        let root = temp_dir("ok");
        let native = root.join("native");
        let helper = root.join("helper");
        std::fs::create_dir_all(&native).unwrap();
        std::fs::create_dir_all(&helper).unwrap();
        let manifest = native.join("Cargo.toml");
        let toml = r#"
[package]
name = "my-native"
edition = "2021"

[dependencies]
serde = { version = "1", features = ["derive"] }
helper = { path = "../helper" }

[dependencies.sub]
path = "../helper"
default-features = false

[target.'cfg(unix)'.dependencies]
libc = "0.2"

[patch.crates-io]
helper = { path = "../helper" }
"#;
        let mut diags = Vec::new();
        let deps = parse(toml, &native, &manifest, &mut diags);
        assert!(diags.is_empty(), "{diags:#?}");
        assert_eq!(deps.deps.len(), 2);
        assert!(deps.deps[0].contains("serde"));
        let expected_helper = crate::full_path(&helper).unwrap().display().to_string().replace('\\', "/");
        assert!(deps.deps[1].contains(&expected_helper), "got: {}", deps.deps[1]);
        assert_eq!(deps.sections.len(), 3);
        assert!(deps.sections[0].contains(&expected_helper));
        assert!(deps.sections[1].contains("libc = \"0.2\""));
        assert!(deps.sections[2].contains(&expected_helper));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_reserved_recur_runtime_and_conflicting_sections() {
        let root = temp_dir("bad");
        let native = root.join("native");
        std::fs::create_dir_all(&native).unwrap();
        let manifest = native.join("Cargo.toml");
        let toml = r#"
[workspace]

[dependencies]
recur-runtime = "0.1"
alias = { package = "recur-runtime", version = "0.1" }
missing = { path = "../does-not-exist" }
"#;
        let mut diags = Vec::new();
        let _ = parse(toml, &native, &manifest, &mut diags);
        assert_eq!(diags.len(), 4, "{diags:#?}");
        assert!(diags[0].message.contains("[workspace]"));
        assert!(diags[1].message.contains("recur-runtime"));
        assert!(diags[2].message.contains("recur-runtime"));
        assert!(diags[3].message.contains("Cannot find crate folder"));
        let _ = std::fs::remove_dir_all(&root);
    }
}
