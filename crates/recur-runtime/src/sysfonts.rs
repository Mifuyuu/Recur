//! Fonts of the system, for letters that the fonts of the app do not have: other scripts, rare signs
//! and emoji. A file is only looked for when such a letter turns up, and it is mapped rather than
//! read, so that only the parts in use take memory, and these are shared with other programs.
use std::path::{Path, PathBuf};

/// What to look for first. File names without their ending, in lower case.
struct Script {
    from: u32,
    to: u32,
    windows: &'static [&'static str],
    macos: &'static [&'static str],
    others: &'static [&'static str],
}
const fn s(from: u32, to: u32, windows: &'static [&'static str], macos: &'static [&'static str], others: &'static [&'static str]) -> Script {
    Script { from, to, windows, macos, others }
}
const HAN: &[&str] = &["msyh", "msjh", "yugothm", "simsun", "malgun", "meiryo"];
const MAC_CJK: &[&str] = &["pingfang", "hiragino sans gb", "hiragino sans", "applesdgothicneo", "songti", "stheiti", "arial unicode"];
const NOTO_CJK: &[&str] = &["notosanscjk-regular", "notosanscjk", "notosanssc-regular", "wqy-microhei", "wqy-zenhei", "droidsansfallback"];
const SCRIPTS: &[Script] = &[
    s(0x0590, 0x08ff, &["segoeui", "tahoma", "arial"], &["geezapro", "sfarabic", "arialhb", "sfhebrew"], &["notosansarabic-regular", "notosanshebrew-regular", "dejavusans"]),
    s(0x0900, 0x0dff, &["nirmala"], &["kohinoor", "devanagarimt", "bangla mn", "tamil mn", "gujaratimt"], &["notosansdevanagari-regular", "notosansbengali-regular", "notosanstamil-regular", "lohit"]),
    s(0x0e00, 0x0e7f, &["leelawui", "leelaui", "tahoma"], &["thonburi", "ayuthaya", "sathu", "krungthep", "silom", "sukhumvitset"], &["notosansthai-regular", "loma", "garuda", "waree"]),
    s(0x0e80, 0x0eff, &["leelawui", "leelaui"], &["lao mn", "lao sangam mn"], &["notosanslao-regular", "dejavusans"]),
    s(0x0f00, 0x0fff, &["himalaya"], &["kailasa"], &["notoseriftibetan-regular"]),
    s(0x1000, 0x109f, &["mmrtext"], &["myanmar mn", "myanmar sangam mn"], &["notosansmyanmar-regular"]),
    s(0x10a0, 0x10ff, &["segoeui", "sylfaen"], &["sfgeorgian", "menlo", "arial unicode"], &["notosansgeorgian-regular", "dejavusans"]),
    s(0x1100, 0x11ff, &["malgun"], &["applesdgothicneo"], NOTO_CJK),
    s(0x1200, 0x139f, &["ebrima"], &["kefa"], &["notosansethiopic-regular"]),
    s(0x1780, 0x17ff, &["leelawui", "leelaui"], &["khmer mn", "khmer sangam mn"], &["notosanskhmer-regular"]),
    s(0x2190, 0x2bff, &["segoeui", "seguisym", "cambria"], &["apple symbols", "stixtwomath-regular", "stixgeneral", "symbol", "lucidagrande"], &["dejavusans", "notosanssymbols2-regular", "notosanssymbols-regular", "notosansmath-regular"]),
    s(0x3040, 0x30ff, &["yugothm", "meiryo", "msgothic"], &["hiragino sans", "hiragino maru gothic", "aquakana", "pingfang"], NOTO_CJK),
    s(0x3130, 0x318f, &["malgun"], &["applesdgothicneo"], NOTO_CJK),
    s(0x2e80, 0x9fff, HAN, MAC_CJK, NOTO_CJK),
    s(0xac00, 0xd7ff, &["malgun"], &["applesdgothicneo"], NOTO_CJK),
    s(0xf900, 0xfaff, HAN, MAC_CJK, NOTO_CJK),
    s(0xff00, 0xffef, &["yugothm", "msyh"], MAC_CJK, NOTO_CJK),
    s(0x1d400, 0x1d7ff, &["cambria", "seguisym"], &["stixtwomath-regular", "stixgeneral", "apple symbols"], &["dejavusans", "notosansmath-regular"]),
    s(0x20000, 0x323af, &["simsunb", "msyh", "mingliub"], MAC_CJK, NOTO_CJK),
];
/// Tried for everything, after the above.
const WINDOWS: &[&str] = &["segoeui", "seguisym", "seguiemj", "leelawui", "nirmala", "msyh", "malgun", "yugothm", "tahoma", "arial", "ebrima", "gadugi", "javatext", "mmrtext"];
const MACOS: &[&str] = &["sfns", "helveticaneue", "helvetica", "lucidagrande", "thonburi", "apple symbols", "pingfang", "hiragino sans", "applesdgothicneo", "arial unicode", "apple color emoji", "menlo"];
const OTHERS: &[&str] = &["dejavusans", "notosans-regular", "liberationsans-regular", "freesans", "notosanssymbols2-regular", "notosanscjk-regular", "unifont"];

/// The font files of this computer, found once.
#[derive(Default)]
pub struct Library {
    files: Option<Vec<(String, PathBuf)>>,
    tried: Vec<PathBuf>,
}

fn folders() -> Vec<PathBuf> {
    let env = |k: &str| std::env::var_os(k).map(PathBuf::from);
    if cfg!(windows) {
        let mut v = vec![env("WINDIR").unwrap_or(PathBuf::from("C:\\Windows")).join("Fonts")];
        v.extend(env("LOCALAPPDATA").map(|p| p.join("Microsoft\\Windows\\Fonts")));
        v
    } else if cfg!(target_os = "macos") {
        let mut v: Vec<PathBuf> = ["/System/Library/Fonts", "/Library/Fonts"].map(PathBuf::from).into();
        v.extend(env("HOME").map(|h| h.join("Library/Fonts")));
        v
    } else {
        let mut v: Vec<PathBuf> = ["/usr/share/fonts", "/usr/local/share/fonts"].map(PathBuf::from).into();
        v.extend(env("HOME").into_iter().flat_map(|h| [h.join(".fonts"), h.join(".local/share/fonts")]));
        v
    }
}

fn list(dir: &Path, deep: u32, out: &mut Vec<(String, PathBuf)>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let p = e.path();
        if e.file_type().is_ok_and(|t| t.is_dir()) {
            if deep > 0 {
                list(&p, deep - 1, out);
            }
            continue;
        }
        let ending = p.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase());
        if matches!(ending.as_deref(), Some("ttf" | "otf" | "ttc")) && out.len() < 5000 {
            if let Some(n) = p.file_stem().and_then(|n| n.to_str()) {
                out.push((n.to_ascii_lowercase(), p));
            }
        }
    }
}

/// Signs that show in colour unless the text says otherwise, and those that only exist as emoji.
pub fn is_emoji(c: char) -> bool {
    matches!(c as u32, 0x1f300..=0x1f64f | 0x1f680..=0x1f6ff | 0x1f7e0..=0x1f7eb | 0x1f900..=0x1f9ff | 0x1fa70..=0x1faff | 0x1f1e6..=0x1f1ff | 0x1f0cf | 0x1f18e | 0x1f191..=0x1f19a
        | 0x231a | 0x231b | 0x23e9..=0x23ec | 0x23f0 | 0x23f3 | 0x25fd | 0x25fe | 0x2614 | 0x2615 | 0x2648..=0x2653 | 0x267f | 0x2693 | 0x26a1 | 0x26aa | 0x26ab | 0x26bd | 0x26be
        | 0x26c4 | 0x26c5 | 0x26ce | 0x26d4 | 0x26ea | 0x26f2 | 0x26f3 | 0x26f5 | 0x26fa | 0x26fd | 0x2705 | 0x270a | 0x270b | 0x2728 | 0x274c | 0x274e | 0x2753..=0x2755 | 0x2757
        | 0x2795..=0x2797 | 0x27b0 | 0x27bf | 0x2b1b | 0x2b1c | 0x2b50 | 0x2b55)
}

impl Library {
    /// Calls `fits` with files that may have the letter, best first, until it says yes.
    pub fn search(&mut self, c: char, emoji: bool, mut fits: impl FnMut(&Path) -> bool) {
        let files = self.files.get_or_insert_with(|| {
            let mut v = Vec::new();
            folders().iter().for_each(|d| list(d, 4, &mut v));
            v.sort();
            v
        });
        let pick = |s: &Script| if cfg!(windows) { s.windows } else if cfg!(target_os = "macos") { s.macos } else { s.others };
        let mut names: Vec<&str> = Vec::new();
        if emoji {
            names.extend(["seguiemj", "notocoloremoji", "apple color emoji", "twemoji"]);
        }
        names.extend(SCRIPTS.iter().filter(|s| (s.from..=s.to).contains(&(c as u32))).flat_map(pick));
        names.extend(if cfg!(windows) { WINDOWS } else if cfg!(target_os = "macos") { MACOS } else { OTHERS });
        self.tried.clear();
        for n in names {
            // An exact name is better than one that goes on, such as the bold file of a family.
            let at = files.binary_search_by(|f| f.0.as_str().cmp(n)).ok().or_else(|| files.iter().position(|f| f.0.starts_with(n) && !f.0.contains("bold") && !f.0.contains("italic")));
            let Some((_, path)) = at.map(|i| &files[i]) else { continue };
            if self.tried.contains(path) {
                continue;
            }
            self.tried.push(path.clone());
            if fits(path) {
                return;
            }
        }
    }
}

/// Maps a font file for as long as the program runs.
pub fn map(path: &Path) -> Option<&'static [u8]> {
    let f = std::fs::File::open(path).ok()?;
    // SAFETY: fonts of the system are not changed in place while they are in use: Windows does not
    // allow it, and package managers elsewhere put a new file in place of the old one.
    let m = unsafe { memmap2::Mmap::map(&f) }.ok()?;
    Some(&Box::leak(Box::new(m))[..])
}
