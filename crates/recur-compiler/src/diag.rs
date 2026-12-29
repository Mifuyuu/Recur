//! Error messages. They always name the file, the line and what to do instead.
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Level {
    Error,
    Warning,
}

#[derive(Clone, Debug)]
pub struct Diag {
    pub level: Level,
    pub file: PathBuf,
    /// Byte range in the file.
    pub span: (usize, usize),
    pub message: String,
    pub hint: Option<String>,
}

impl Diag {
    /// Line and column, both from 1. Columns count characters.
    pub fn position(&self, source: &str) -> (usize, usize) {
        let at = self.span.0.min(source.len());
        let before = &source[..at];
        let line_start = before.rfind('\n').map_or(0, |i| i + 1);
        (before.matches('\n').count() + 1, before[line_start..].chars().count() + 1)
    }

    /// In one line: the place, and what is wrong there.
    pub fn short(&self, base: &Path) -> String {
        let source = std::fs::read_to_string(&self.file).unwrap_or_default();
        let (line, _) = self.position(source.trim_start_matches('\u{feff}'));
        let full = crate::full_path(base).unwrap_or(base.to_path_buf());
        format!("{} บรรทัด {line}: {}", self.file.strip_prefix(&full).or(self.file.strip_prefix(base)).unwrap_or(&self.file).display(), self.message)
    }

    pub fn render(&self, source: &str, base: &Path) -> String {
        let (line, col) = self.position(source);
        let text = source.lines().nth(line - 1).unwrap_or("");
        let name = self.file.strip_prefix(base).unwrap_or(&self.file).display();
        let kind = if self.level == Level::Error { "ผิดพลาด" } else { "คำเตือน" };
        let mut out = format!("{kind}: {}\n  --> {name}:{line}:{col}\n", self.message);
        if !text.trim().is_empty() {
            let gutter = line.to_string();
            let pad = " ".repeat(gutter.len());
            // Thai marks take no width of their own, so they must not push the arrow away.
            let lead: String = text.chars().take(col - 1).filter(|c| !zero_width(*c)).map(|c| if c == '\t' { '\t' } else { ' ' }).collect();
            let rest_of_line = text.chars().skip(col - 1).filter(|c| !zero_width(*c)).count();
            let len = source.get(self.span.0..self.span.1.min(source.len())).map_or(1, |s| s.lines().next().unwrap_or("").chars().filter(|c| !zero_width(*c)).count());
            let marks = "^".repeat(len.clamp(1, rest_of_line.max(1)));
            out += &format!(" {pad} |\n {gutter} | {text}\n {pad} | {lead}{marks}\n");
        }
        if let Some(h) = &self.hint {
            out += &format!("  แนะนำ: {h}\n");
        }
        out
    }
}

fn zero_width(c: char) -> bool {
    matches!(c, '\u{0e31}' | '\u{0e34}'..='\u{0e3a}' | '\u{0e47}'..='\u{0e4e}')
}

/// The closest known word, for "did you mean" hints.
pub fn closest<'a>(word: &str, known: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    // Two swapped letters count as two changes, so short words need room for that.
    let limit = match word.chars().count() { 0..=3 => 1, 4..=8 => 2, _ => 3 };
    known.into_iter().map(|k| (distance(word, k), k)).filter(|(d, _)| *d <= limit).min().map(|(_, k)| k)
}

fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for j in 0..b.len() {
            let next = (diagonal + (ca != b[j]) as usize).min(row[j] + 1).min(row[j + 1] + 1);
            diagonal = std::mem::replace(&mut row[j + 1], next);
        }
    }
    row[b.len()]
}
