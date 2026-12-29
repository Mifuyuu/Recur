//! The app's log file: what went wrong and when, without what people typed.
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

/// One file, and one older file beside it.
const SIZE: u64 = 256 * 1024;

/// `2026-12-24T07:25:23Z`
pub fn stamp(secs: u64) -> String {
    let (days, s) = ((secs / 86400) as i64, secs % 86400);
    // Civil date from days since 1970, by Howard Hinnant's method.
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let y = yoe + era * 400 + (m <= 2) as i64;
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", s / 3600, s / 60 % 60, s % 60)
}

/// Adds lines. A log that cannot be written is not worth stopping for.
pub fn append(folder: &Path, lines: &[String]) {
    let go = || -> std::io::Result<()> {
        fs::create_dir_all(folder)?;
        let path = folder.join("app.log");
        // Never follow a link out of the folder.
        if let Ok(m) = fs::symlink_metadata(&path) {
            if !m.is_file() {
                return Ok(());
            }
            if m.len() > SIZE {
                fs::rename(&path, folder.join("app.1.log"))?;
            }
        }
        let mut o = OpenOptions::new();
        o.append(true).create(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            o.mode(0o600).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
        }
        let mut text = lines.join("\n");
        text.push('\n');
        o.open(&path)?.write_all(text.as_bytes())
    };
    let _ = go();
}

#[cfg(test)]
#[test]
fn dates() {
    assert_eq!(stamp(0), "1970-01-01T00:00:00Z");
    assert_eq!(stamp(951782400), "2000-02-29T00:00:00Z");
    assert_eq!(stamp(1798097123), "2026-12-24T07:25:23Z");
    assert_eq!(stamp(4107542399), "2100-02-28T23:59:59Z");
}
