//! Pictures that do not come with the app: from the web, chosen by somebody, or kept in the app's own
//! folder. This part only looks at the first few bytes of a file, to learn its kind and size. Unpacking
//! is left to a program of its own, see `apart.rs`.
use crate::Failure;
use std::collections::BTreeMap;
use std::fs::{File, OpenOptions};
use std::io::{ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

/// Largest file, packed as it is. It stays on the disk, so this protects the disk and the line.
pub const LARGEST: u64 = 32 << 20;
/// Longest side, and most pixels.
const SIDE: u32 = 30_000;
const PIXELS: u64 = 120_000_000;
/// Pictures remembered at once, all kinds together. The runtime gives numbers back that it no longer needs.
const MOST: usize = 1000;
/// Of these from the web.
const OPEN: usize = 200;
/// How a chosen file and one of the app's own are written in `src`.
pub const PICKED: &str = "picked:";
pub const OWN: &str = "app:";
/// What people can choose, for the system's window.
pub const TYPES: [&str; 4] = [".jpg", ".jpeg", ".png", ".webp"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind { Png, Jpeg, Webp }

/// What the first bytes say. The program that unpacks the file checks that it is true.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub kind: Kind,
    /// As stored, before turning.
    pub width: u32,
    pub height: u32,
    /// EXIF orientation, 1 to 8.
    pub turn: u8,
}
impl Look {
    pub fn shown(&self) -> (u32, u32) {
        if self.turn >= 5 { (self.height, self.width) } else { (self.width, self.height) }
    }
}

/// A picture that can be opened again and again, by its number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Found {
    pub id: u64,
    pub look: Look,
}

/// Looks at a file from its start. Reads little, whatever the file says about itself.
pub fn look(f: &mut (impl Read + Seek)) -> Result<Look, Failure> {
    let bad = |d: &str| Failure::known("not_image").detail(d);
    f.seek(SeekFrom::Start(0))?;
    let mut b = [0u8; 30];
    let n = fill(f, &mut b)?;
    let h = &b[..n];
    let be = |i: usize| h.get(i..i + 4).map(|b| u32::from_be_bytes(b.try_into().unwrap()));
    let l = if h.starts_with(b"\x89PNG\r\n\x1a\n") && h.get(12..16) == Some(b"IHDR") {
        be(16).zip(be(20)).map(|(width, height)| Look { kind: Kind::Png, width, height, turn: 1 })
    } else if h.starts_with(b"\xff\xd8") {
        f.seek(SeekFrom::Start(2))?;
        jpeg(f)?
    } else if h.starts_with(b"RIFF") && h.get(8..12) == Some(b"WEBP") {
        webp(h)
    } else {
        return Err(bad(if h.starts_with(b"GIF8") { "gif" } else if h.get(4..8) == Some(b"ftyp") { "heic or avif" } else { "unknown kind" }));
    };
    let l = l.ok_or(bad("damaged at the start"))?;
    if l.width == 0 || l.height == 0 || l.width > SIDE || l.height > SIDE || l.width as u64 * l.height as u64 > PIXELS {
        return Err(Failure::known("too_large").detail("picture"));
    }
    Ok(l)
}

fn fill(f: &mut impl Read, b: &mut [u8]) -> std::io::Result<usize> {
    let mut n = 0;
    while n < b.len() {
        match f.read(&mut b[n..]) {
            Ok(0) => break,
            Ok(k) => n += k,
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(n)
}

/// Walks from part to part until the one with the size.
fn jpeg(f: &mut (impl Read + Seek)) -> Result<Option<Look>, Failure> {
    let mut turn = 1;
    // Files have a few dozen parts. One with thousands is up to something.
    for _ in 0..500 {
        let mut m = [0u8; 4];
        if fill(f, &mut m)? < 4 || m[0] != 0xff {
            return Ok(None);
        }
        if m[1] == 0xff {
            // Any number of these may stand in front.
            f.seek(SeekFrom::Current(-3))?;
            continue;
        }
        let len = u16::from_be_bytes([m[2], m[3]]) as i64 - 2;
        if len < 0 || m[1] == 0xda || m[1] == 0xd9 {
            return Ok(None);
        }
        match m[1] {
            0xc0..=0xc3 | 0xc5..=0xc7 | 0xc9..=0xcb | 0xcd..=0xcf => {
                let mut s = [0u8; 5];
                if fill(f, &mut s)? < 5 {
                    return Ok(None);
                }
                return Ok(Some(Look { kind: Kind::Jpeg, width: u16::from_be_bytes([s[3], s[4]]) as u32, height: u16::from_be_bytes([s[1], s[2]]) as u32, turn }));
            }
            0xe1 => {
                let mut e = vec![0; len as usize];
                let n = fill(f, &mut e)?;
                if let Some(t) = e[..n].starts_with(b"Exif\0\0").then(|| crate::exif::turn(&e[..n])).flatten() {
                    turn = t;
                }
            }
            _ => {
                f.seek(SeekFrom::Current(len))?;
            }
        }
    }
    Ok(None)
}

fn webp(h: &[u8]) -> Option<Look> {
    let two = |i: usize| h.get(i..i + 2).map(|b| u16::from_le_bytes([b[0], b[1]]) as u32);
    let three = |i: usize| h.get(i..i + 3).map(|b| u32::from_le_bytes([b[0], b[1], b[2], 0]));
    let (width, height) = match h.get(12..16)? {
        b"VP8 " if h.get(23..26)? == [0x9d, 0x01, 0x2a] => (two(26)? & 0x3fff, two(28)? & 0x3fff),
        b"VP8L" if *h.get(20)? == 0x2f => {
            let v = two(21)? | two(23)? << 16;
            ((v & 0x3fff) + 1, (v >> 14 & 0x3fff) + 1)
        }
        b"VP8X" => (three(24)? + 1, three(27)? + 1),
        _ => return None,
    };
    Some(Look { kind: Kind::Webp, width, height, turn: 1 })
}

/// A file of our own among the temporary ones, that is gone when the last one who has it open closes it,
/// also when the app crashes. So what comes from the web takes no memory and leaves nothing behind.
pub struct Spool {
    f: File,
    #[cfg(windows)]
    path: PathBuf,
}
impl Spool {
    pub fn new() -> std::io::Result<Spool> {
        let mut n = 0;
        loop {
            let salt = std::hash::Hasher::finish(&std::hash::BuildHasher::build_hasher(&std::collections::hash_map::RandomState::new()));
            let path = std::env::temp_dir().join(format!("recur-{salt:016x}.tmp"));
            let mut o = OpenOptions::new();
            o.read(true).write(true).create_new(true);
            #[cfg(unix)]
            std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
            #[cfg(windows)]
            {
                use std::os::windows::fs::OpenOptionsExt;
                // Read, write and delete; deleted when closed; kept off the disk while there is memory to spare.
                o.access_mode(0x8000_0000 | 0x4000_0000 | 0x1_0000).custom_flags(0x0400_0000).attributes(0x100);
            }
            match o.open(&path) {
                Ok(f) => {
                    #[cfg(unix)]
                    std::fs::remove_file(&path)?;
                    return Ok(Spool { f, #[cfg(windows)] path });
                }
                Err(e) if e.kind() == ErrorKind::AlreadyExists && n < 5 => n += 1,
                Err(e) => return Err(e),
            }
        }
    }
    pub fn write(&mut self, b: &[u8]) -> std::io::Result<()> {
        self.f.write_all(b)
    }
    /// The same file, opened once more, with a place of its own to read from.
    fn again(&self) -> std::io::Result<File> {
        #[cfg(windows)]
        return File::open(&self.path);
        #[cfg(target_os = "linux")]
        {
            use std::os::fd::AsRawFd;
            if let Ok(f) = File::open(format!("/proc/self/fd/{}", self.f.as_raw_fd())) {
                return Ok(f);
            }
        }
        // Without /proc, whatever opens this file again shares the place to read from. Only a copy has its own.
        #[cfg(unix)]
        {
            use std::os::unix::fs::FileExt;
            let (mut copy, mut b, mut at) = (Spool::new()?, vec![0; 1 << 16], 0);
            loop {
                match self.f.read_at(&mut b, at)? {
                    0 => break,
                    n => {
                        copy.write(&b[..n])?;
                        at += n as u64;
                    }
                }
            }
            copy.f.seek(SeekFrom::Start(0))?;
            Ok(copy.f)
        }
    }
}

enum Place {
    /// With its address, and how many want to keep it.
    Web(Spool, String, u32),
    /// Chosen by somebody. The app never learns this.
    Picked(PathBuf),
    /// In the app's own folder. Looked up anew each time, with all checks.
    Own(String),
}

/// All pictures from outside that the app knows, by number.
#[derive(Default)]
pub struct Shelf {
    list: BTreeMap<u64, Place>,
    last: u64,
}

/// Where a picture can be read from.
pub enum Source {
    File(File),
    /// A file of the app; the one who knows its folder opens it.
    Own(String),
}

/// Opens an ordinary file that somebody chose. Links that came later are not followed.
fn open_picked(path: &Path) -> Result<File, Failure> {
    let m = std::fs::symlink_metadata(path)?;
    if m.file_type().is_symlink() {
        return Err(Failure::known("changed").detail("a link now"));
    }
    if !m.is_file() {
        return Err(Failure::known("not_file"));
    }
    let mut o = OpenOptions::new();
    o.read(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::custom_flags(&mut o, libc::O_NOFOLLOW | libc::O_NONBLOCK);
    let f = o.open(path)?;
    check_size(&f)?;
    Ok(f)
}
pub(crate) fn check_size(f: &File) -> Result<(), Failure> {
    let m = f.metadata()?;
    if !m.is_file() {
        return Err(Failure::known("not_file"));
    }
    if m.len() > LARGEST { Err(Failure::known("too_large").detail("file")) } else { Ok(()) }
}

impl Shelf {
    fn add(&mut self, p: Place) -> u64 {
        if self.list.len() >= MOST {
            // Chosen files stay longest: nobody can fetch them again without asking.
            let old = self.list.iter().find(|(_, p)| !matches!(p, Place::Picked(_))).map(|p| *p.0).or(self.list.keys().next().copied());
            old.map(|o| self.list.remove(&o));
        }
        self.last += 1;
        self.list.insert(self.last, p);
        self.last
    }
    pub fn add_web(&mut self, address: &str, mut s: Spool) -> Result<Found, Failure> {
        let look = look(&mut s.f)?;
        // Every one of them is an open file.
        let web: Vec<u64> = self.list.iter().filter(|(_, p)| matches!(p, Place::Web(..))).map(|p| *p.0).collect();
        if web.len() >= OPEN {
            self.list.remove(&web[0]);
        }
        Ok(Found { id: self.add(Place::Web(s, address.into(), 1)), look })
    }
    /// One that came before, so that nobody has to fetch it twice.
    pub fn find_web(&mut self, address: &str) -> Option<Result<Found, Failure>> {
        let (id, p) = self.list.iter_mut().find(|(_, p)| matches!(p, Place::Web(_, a, _) if a == address))?;
        let Place::Web(s, _, uses) = p else { return None };
        *uses += 1;
        Some(s.again().map_err(Failure::from).and_then(|mut f| look(&mut f)).map(|look| Found { id: *id, look }))
    }
    pub fn add_own(&mut self, name: &str, mut f: File) -> Result<Found, Failure> {
        let look = look(&mut f)?;
        Ok(Found { id: self.add(Place::Own(name.into())), look })
    }
    /// A file that was chosen just now. Also gives its name without the folder.
    pub fn add_picked(&mut self, path: &Path) -> Result<(Found, String), Failure> {
        let path = std::fs::canonicalize(path)?;
        let look = look(&mut open_picked(&path)?)?;
        let name = path.file_name().map_or(String::new(), |n| n.to_string_lossy().chars().map(|c| if c.is_control() { '\u{fffd}' } else { c }).collect());
        Ok((Found { id: self.add(Place::Picked(path)), look }, name))
    }
    /// `picked:12`, if somebody did choose that.
    pub fn find_picked(&self, src: &str) -> Result<Found, Failure> {
        let id = src.strip_prefix(PICKED).and_then(|n| n.parse::<u64>().ok()).filter(|i| matches!(self.list.get(i), Some(Place::Picked(_)))).ok_or(Failure::known("no_file"))?;
        let Some(Place::Picked(p)) = self.list.get(&id) else { unreachable!() };
        Ok(Found { id, look: look(&mut open_picked(p)?)? })
    }
    pub fn open(&self, id: u64) -> Result<Source, Failure> {
        Ok(match self.list.get(&id).ok_or(Failure::known("no_file"))? {
            Place::Web(s, ..) => Source::File(s.again()?),
            Place::Picked(p) => Source::File(open_picked(p)?),
            Place::Own(n) => Source::Own(n.clone()),
        })
    }
    /// The app shows it no more. A chosen one stays, because its `src` may be used again.
    pub fn forget(&mut self, id: u64) {
        match self.list.get_mut(&id) {
            Some(Place::Picked(_)) | None => {}
            Some(Place::Web(_, _, uses)) if *uses > 1 => *uses -= 1,
            _ => drop(self.list.remove(&id)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;
    fn code(b: &[u8]) -> String {
        match look(&mut Cursor::new(b)) { Ok(l) => format!("{:?} {}x{} {}", l.kind, l.width, l.height, l.turn), Err(f) => format!("{} {}", f.code, f.detail).trim().into() }
    }
    fn png(w: u32, h: u32) -> Vec<u8> {
        [&b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR"[..], &w.to_be_bytes(), &h.to_be_bytes(), &[8, 6, 0, 0, 0]].concat()
    }

    #[test]
    fn knows_kinds_and_sizes() {
        assert_eq!(code(&png(640, 480)), "Png 640x480 1");
        let exif = b"\xff\xe1\0\x22Exif\0\0MM\0\x2a\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0";
        let size = b"\xff\xc2\0\x11\x08\x01\x02\x03\x04\x03\0\0\0\0\0\0\0\0\0";
        assert_eq!(code(&[&b"\xff\xd8\xff\xe0\0\x04ab"[..], exif, b"\xff\xff\xff\xdb\0\x03x", size].concat()), "Jpeg 772x258 6");
        assert_eq!(code(b"RIFF\0\0\0\0WEBPVP8X\x0a\0\0\0\0\0\0\0\x7f\x02\0\xdf\x01\0"), "Webp 640x480 1");
        assert_eq!(code(b"RIFF\0\0\0\0WEBPVP8 \0\0\0\0\0\0\0\x9d\x01\x2a\x80\x02\xe0\x01"), "Webp 640x480 1");
        assert_eq!(code(b"RIFF\0\0\0\0WEBPVP8L\0\0\0\0\x2f\x7f\xc2\x77\0\0\0\0\0\0"), "Webp 640x480 1");
    }
    #[test]
    fn refuses_the_rest() {
        for (b, want) in [
            (&b""[..], "not_image unknown kind"), (b"GIF89a", "not_image gif"), (b"\0\0\0\x18ftypheic", "not_image heic or avif"), (b"<html>", "not_image unknown kind"), (b"\x89PNG\r\n\x1a\n", "not_image unknown kind"),
            (b"\xff\xd8", "not_image damaged at the start"), (b"\xff\xd8\xff\xda\0\x04ab", "not_image damaged at the start"), (b"\xff\xd8\xff\xe0\0\0", "not_image damaged at the start"), (b"RIFF\0\0\0\0WEBPVP8 ", "not_image damaged at the start"),
        ] {
            assert_eq!(code(b), want);
        }
        for (w, h) in [(0, 5), (5, 0), (30_001, 1), (20_000, 20_000), (u32::MAX, u32::MAX)] {
            assert_eq!(code(&png(w, h)), "too_large picture", "{w}x{h}");
        }
        // Parts without end.
        let mut long = b"\xff\xd8".to_vec();
        (0..5000).for_each(|_| long.extend(b"\xff\xe0\0\x02"));
        assert_eq!(code(&long), "not_image damaged at the start");
        assert_eq!(code(&[&b"\xff\xd8"[..], &[0xff; 9000]].concat()), "not_image damaged at the start");
    }
    #[test]
    fn a_spool_leaves_nothing() {
        let mut s = Spool::new().unwrap();
        s.write(&png(3, 4)).unwrap();
        let mut shelf = Shelf::default();
        let f = shelf.add_web("https://a.b/c", s).unwrap();
        assert_eq!(f.look.shown(), (3, 4));
        // Two at once do not get in each other's way.
        let (Ok(Source::File(mut a)), Ok(Source::File(mut b))) = (shelf.open(f.id), shelf.open(f.id)) else { panic!() };
        let mut x = [0; 4];
        a.read_exact(&mut x).unwrap();
        a.read_exact(&mut x).unwrap();
        b.read_exact(&mut x).unwrap();
        assert_eq!(&x, b"\x89PNG");
        assert_eq!(shelf.find_web("https://a.b/c").unwrap().unwrap(), f);
        assert!(shelf.find_web("https://a.b/d").is_none());
        shelf.forget(f.id);
        assert!(shelf.open(f.id).is_ok(), "somebody else still wants it");
        shelf.forget(f.id);
        assert!(shelf.open(f.id).is_err());
    }
    #[test]
    fn only_chosen_files_have_numbers() {
        let mut shelf = Shelf::default();
        let d = std::env::temp_dir().join(format!("recur-shelf-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("a.png"), png(3, 4)).unwrap();
        std::fs::write(d.join("a.txt"), "secret").unwrap();
        let (f, name) = shelf.add_picked(&d.join("a.png")).unwrap();
        assert_eq!((f.id, &*name), (1, "a.png"));
        assert_eq!(shelf.add_picked(&d.join("a.txt")).unwrap_err().code, "not_image");
        assert_eq!(shelf.add_picked(&d).unwrap_err().code, "not_file");
        assert_eq!(shelf.find_picked("picked:1").unwrap(), f);
        for no in ["picked:2", "picked:-1", "picked:", "picked:1x", "picked:/etc/passwd", "app:x", ""] {
            assert_eq!(shelf.find_picked(no).unwrap_err().code, "no_file", "{no}");
        }
        let own = shelf.add_own("x.png", File::open(d.join("a.png")).unwrap()).unwrap();
        assert_eq!(shelf.find_picked(&format!("picked:{}", own.id)).unwrap_err().code, "no_file");
        // Somebody puts a link in its place.
        #[cfg(unix)]
        {
            std::fs::rename(d.join("a.png"), d.join("b.png")).unwrap();
            std::os::unix::fs::symlink(d.join("b.png"), d.join("a.png")).unwrap();
            assert_eq!(shelf.find_picked("picked:1").unwrap_err().code, "changed");
        }
        let _ = std::fs::remove_dir_all(&d);
    }
}
