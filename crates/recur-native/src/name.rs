//! Which file names an app may use. The same rules hold on every system, so that an app tried on
//! Linux does not fail, or reach somewhere else, on Windows.
use crate::Failure;

/// Folders deep, and bytes in one part and in the whole name.
const DEPTH: usize = 8;
const PART: usize = 180;
const WHOLE: usize = 600;

/// In the names of files that Recur itself keeps beside the app's: copies and unfinished writes.
pub const OWN: &str = ".recur-";

/// Splits `notes/today.txt` into its parts, or refuses. No part can lead out of the folder.
pub fn check(name: &str) -> Result<Vec<&str>, Failure> {
    check_length(name, PART, WHOLE)
}
/// The same for a file that is there already, whose name is as long as the system lets it be: 255 letters of up to 3 bytes.
pub fn check_there(name: &str) -> Result<Vec<&str>, Failure> {
    check_length(name, 3 * 255, 3 * 255 * DEPTH)
}
fn check_length(name: &str, part: usize, whole: usize) -> Result<Vec<&str>, Failure> {
    let no = |why: &str| Err(Failure::known("bad_name").detail(why));
    if name.is_empty() || name.len() > whole {
        return no("length");
    }
    // `:` covers drives (C:x) and hidden streams (a.txt:b), `\` covers \\server and \\?\ and \.. .
    if name.chars().any(|c| c.is_control() || matches!(c, '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')) {
        return no("character");
    }
    let parts: Vec<&str> = name.split('/').collect();
    if parts.len() > DEPTH {
        return no("depth");
    }
    for p in &parts {
        // An empty part is a leading, trailing or double slash.
        if p.is_empty() || p.len() > part {
            return no("length");
        }
        // Also `.` and `..`. Windows drops dots and spaces at the end, so two names would be one file.
        if p.ends_with(['.', ' ']) || p.starts_with(' ') {
            return no("dots or spaces");
        }
        if p.to_ascii_lowercase().contains(OWN) {
            return no("reserved");
        }
        if is_device(p) {
            return no("device");
        }
    }
    Ok(parts)
}

/// `CON`, `nul.txt`, `COM1 .log`: on Windows these open a device wherever they stand.
fn is_device(part: &str) -> bool {
    let stem = part.split('.').next().unwrap().trim_end().to_uppercase();
    if matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$" | "CLOCK$") {
        return true;
    }
    let digit = stem.strip_prefix("COM").or(stem.strip_prefix("LPT"));
    digit.is_some_and(|d| d.chars().count() == 1 && d.chars().all(|c| c.is_ascii_digit() || matches!(c, '¹' | '²' | '³')))
}

/// The app's own name, which becomes a folder: `recur-todo`, `com.example.notes`.
pub fn check_id(id: &str) -> bool {
    (3..=64).contains(&id.len())
        && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '-' | '.'))
        && id.starts_with(|c: char| c.is_ascii_lowercase())
        && id.ends_with(|c: char| c.is_ascii_alphanumeric())
        && !id.contains("..")
        && !is_device(id)
}
