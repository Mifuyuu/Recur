//! Newer versions of the app itself. What a server says counts only if the one who made the app signed
//! it: the app carries the public half of the maker's key, and the private half never leaves the maker.
//! So a server that somebody took over can hold an update back, but not put another program in its place.
//!
//! An update is described by one small text file:
//!
//! ```text
//! recur-update 1
//! sig <128 hexadecimal digits>
//! {"id":"my-app","version":"1.1.0","file":"my-app-1.1.0-setup.exe","size":1234567,"sha256":"...","notes":"..."}
//! ```
//! The signature covers the first line and everything after the signatures.
#[cfg(feature = "sign")]
use crate::json;
use crate::json::{Bad, Reader};
use crate::{Failure, Update};
use ed25519_dalek::{Signature, VerifyingKey};
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

const FIRST: &str = "recur-update 1\n";
/// Most bytes in the file that describes an update, and in a setup program.
pub const TEXT: usize = 64 * 1024;
pub const SETUP: u64 = 512 << 20;
/// Letters in what the maker says about a version.
pub const NOTES: usize = 4000;
const SIGNATURES: usize = 8;

/// A version that the maker of the app signed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Offer {
    pub id: String,
    pub version: String,
    /// Name of the setup program, in the same folder as this description.
    pub file: String,
    pub size: u64,
    pub sha256: String,
    pub notes: String,
}

/// `1.4` or `1.4.0.2`: one to four numbers. The same rule as in `recur-installer`.
pub fn version(s: &str) -> Option<[u16; 4]> {
    let mut v = [0; 4];
    let parts: Vec<&str> = s.split('.').collect();
    if parts.len() > 4 {
        return None;
    }
    for (i, p) in parts.iter().enumerate() {
        if p.is_empty() || !p.bytes().all(|c| c.is_ascii_digit()) || (p.len() > 1 && p.starts_with('0')) {
            return None;
        }
        v[i] = p.parse().ok()?;
    }
    Some(v)
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|b| format!("{b:02x}")).collect()
}
pub fn from_hex<const N: usize>(s: &str) -> Option<[u8; N]> {
    let mut out = [0; N];
    if s.len() != N * 2 || !s.is_ascii() {
        return None;
    }
    for (o, i) in out.iter_mut().zip((0..).step_by(2)) {
        // `from_str_radix` alone would take "+1".
        *o = u8::from_str_radix(&s[i..i + 2], 16).ok().filter(|_| !s[i..].starts_with('+'))?;
    }
    Some(out)
}
/// Whether this can be the public half of a key.
pub fn is_key(s: &str) -> bool {
    from_hex::<32>(s).is_some_and(|k| VerifyingKey::from_bytes(&k).is_ok_and(|k| !k.is_weak()))
}

/// A name that can stand in an address and on a disk, and leads nowhere else.
pub fn file_ok(n: &str) -> bool {
    n.len() <= 150 && n.ends_with(".exe") && !n.starts_with('.') && !n.contains("..") && n.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

/// Reads a description, and trusts it only with a signature by one of the keys.
pub fn read(u: &Update, text: &[u8]) -> Result<Offer, Failure> {
    let bad = |d: &str| Failure::known("bad_update").detail(d);
    let mut rest = text.strip_prefix(FIRST.as_bytes()).ok_or(bad("not a description of an update"))?;
    let mut signatures = Vec::new();
    while let Some(r) = rest.strip_prefix(b"sig ") {
        let (line, after) = r.split_at_checked(129).filter(|l| l.0[128] == b'\n' && signatures.len() < SIGNATURES).ok_or(bad("signature"))?;
        signatures.push(std::str::from_utf8(&line[..128]).ok().and_then(from_hex::<64>).ok_or(bad("signature"))?);
        rest = after;
    }
    let signed = [FIRST.as_bytes(), rest].concat();
    let keys: Vec<VerifyingKey> = u.keys.iter().filter_map(|k| VerifyingKey::from_bytes(&from_hex(k)?).ok()).collect();
    if !signatures.iter().any(|s| keys.iter().any(|k| k.verify_strict(&signed, &Signature::from_bytes(s)).is_ok())) {
        return Err(Failure::known("bad_signature").detail("description"));
    }
    // From here on the words are the maker's own. They can still be a mistake.
    let mut o = Offer::default();
    let mut r = Reader::new(std::str::from_utf8(rest).map_err(|_| bad("not text"))?);
    let read = r.object(|r, n| {
        match n {
            "id" => o.id = r.string()?,
            "version" => o.version = r.string()?,
            "file" => o.file = r.string()?,
            "size" => o.size = r.number()? as u64,
            "sha256" => o.sha256 = r.string()?,
            "notes" => o.notes = r.string()?,
            _ => return Ok(false),
        }
        Ok(true)
    });
    read.and_then(|_| r.end()).map_err(|e| bad(match e { Bad::Syntax => "not JSON", Bad::Shape(_) => "a field" }))?;
    if o.id != u.id {
        return Err(bad("another app"));
    }
    if version(&o.version).is_none() || !file_ok(&o.file) || !(1..=SETUP).contains(&o.size) || from_hex::<32>(&o.sha256).is_none() || o.notes.chars().count() > NOTES {
        return Err(bad("a field"));
    }
    Ok(o)
}

/// Whether the offer is newer than what runs. Older ones are never installed, whoever signed them.
pub fn is_newer(u: &Update, o: &Offer) -> bool {
    version(&o.version) > version(u.version)
}

/// Writes a description, signed with each key. The private halves are 32 bytes.
#[cfg(feature = "sign")]
pub fn write(o: &Offer, keys: &[[u8; 32]]) -> String {
    use ed25519_dalek::{Signer, SigningKey};
    struct Text<'a>(&'a str);
    impl json::Json for Text<'_> {
        fn write(&self, w: &mut json::Writer) {
            w.text(self.0)
        }
        fn read(_: &mut Reader) -> Result<Self, Bad> {
            Err(Bad::Syntax)
        }
    }
    let t = |s: &str| json::to_text(&Text(s)).unwrap_or_default();
    let body = format!("{{\"id\":{},\"version\":{},\"file\":{},\"size\":{},\"sha256\":{},\"notes\":{}}}\n", t(&o.id), t(&o.version), t(&o.file), o.size, t(&o.sha256), t(&o.notes));
    let signed = format!("{FIRST}{body}");
    let lines: String = keys.iter().map(|k| format!("sig {}\n", hex(&SigningKey::from_bytes(k).sign(signed.as_bytes()).to_bytes()))).collect();
    format!("{FIRST}{lines}{body}")
}
/// The public half of a key.
#[cfg(feature = "sign")]
pub fn public(key: &[u8; 32]) -> String {
    hex(ed25519_dalek::SigningKey::from_bytes(key).verifying_key().as_bytes())
}
pub fn sum(mut f: impl Read) -> std::io::Result<(u64, String)> {
    let (mut h, mut n, mut b) = (Sha256::new(), 0, vec![0; 64 * 1024]);
    loop {
        match f.read(&mut b)? {
            0 => return Ok((n, hex(&h.finalize()))),
            k => {
                h.update(&b[..k]);
                n += k as u64;
            }
        }
    }
}

/// The folder for setup programs on their way, `<data>/<id>/update`.
pub struct Place(PathBuf);
impl Place {
    pub fn new(base: &Path) -> Place {
        Place(base.join("update"))
    }
    /// Removes what an earlier update left. One that still runs cannot be removed, which is fine.
    pub fn clear(&self) {
        if fs::symlink_metadata(&self.0).is_ok_and(|m| m.is_dir()) {
            for e in fs::read_dir(&self.0).into_iter().flatten().flatten() {
                let _ = fs::remove_file(e.path());
            }
            let _ = fs::remove_dir(&self.0);
        }
    }
    /// An empty file for a new one.
    pub(crate) fn start(&self, o: &Offer) -> Result<Coming, Failure> {
        self.clear();
        if let Some(p) = self.0.parent() {
            fs::create_dir_all(p)?;
        }
        match fs::create_dir(&self.0) {
            // Something of an earlier update may still be in use.
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists && fs::symlink_metadata(&self.0)?.is_dir() => {}
            r => r?,
        }
        let salt = std::hash::Hasher::finish(&std::hash::BuildHasher::build_hasher(&std::collections::hash_map::RandomState::new()));
        let path = self.0.join(format!("setup-{}-{salt:016x}.exe", o.version));
        Ok(Coming { f: Some(OpenOptions::new().write(true).create_new(true).open(&path)?), path, size: o.size, got: 0, keep: false })
    }
}

/// A setup program that is still arriving. Goes away again unless it turns out to be the right one.
pub(crate) struct Coming {
    f: Option<File>,
    path: PathBuf,
    size: u64,
    pub got: u64,
    keep: bool,
}
impl Drop for Coming {
    fn drop(&mut self) {
        self.f = None;
        if !self.keep {
            let _ = fs::remove_file(&self.path);
            let _ = self.path.parent().map(fs::remove_dir);
        }
    }
}
impl Coming {
    pub fn take(&mut self, b: &[u8]) -> Result<(), Failure> {
        self.got += b.len() as u64;
        if self.got > self.size {
            return Err(Failure::known("bad_update").detail("longer than announced"));
        }
        Ok(self.f.as_mut().expect("still open").write_all(b)?)
    }
    /// Checks the whole file as it is on the disk. From then on nobody can change it until the file that
    /// comes back is closed.
    pub fn check(mut self, o: &Offer) -> Result<(PathBuf, File), Failure> {
        let f = self.f.take().expect("still open");
        f.sync_all()?;
        drop(f);
        let mut open = OpenOptions::new();
        open.read(true);
        // Others may read it meanwhile, as Windows does to start it, but not write, move or delete it.
        #[cfg(windows)]
        std::os::windows::fs::OpenOptionsExt::share_mode(&mut open, 1);
        // Virus scanners look at new programs first.
        let mut f = None;
        crate::files::patiently(|| open.open(&self.path).map(|o| f = Some(o)))?;
        let f = f.expect("opened");
        let (n, s) = sum(&f)?;
        if n != o.size || !s.eq_ignore_ascii_case(&o.sha256) {
            return Err(Failure::known("bad_update").detail(if n < o.size { "cut off" } else { "damaged" }));
        }
        self.keep = true;
        Ok((self.path.clone(), f))
    }
}

/// Whether this program is where its setup program put it. Only then can that one replace it.
pub fn is_installed(id: &str) -> bool {
    let here = || {
        let me = fs::canonicalize(std::env::current_exe().ok()?).ok()?;
        let home = fs::canonicalize(crate::files::data_folder()?.join("Programs").join(id)).ok()?;
        Some(me.parent()? == home && home.join("uninstall.exe").is_file())
    };
    cfg!(windows) && here().unwrap_or(false)
}

/// Starts the setup program. It closes the app, puts the new version in place and opens it.
pub(crate) fn launch(path: &Path, _held: File) -> Result<std::process::Child, Failure> {
    use std::process::{Command, Stdio};
    Command::new(path).arg("--from-app").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map_err(|e| match e.raw_os_error() {
        // Smart App Control and the like, a virus, and a rule of whoever looks after the computer.
        Some(4551 | 225 | 1260) if cfg!(windows) => Failure::known("blocked").detail(format!("{e:?}").chars().filter(|c| c.is_ascii_digit()).collect::<String>()),
        _ => Failure { message: Failure::known("install_failed").message, ..Failure::from(e) },
    })
}

#[cfg(all(test, feature = "sign"))]
mod tests {
    use super::*;
    fn keys() -> [[u8; 32]; 3] {
        [[1; 32], [2; 32], [3; 32]]
    }
    fn update(keys: &[[u8; 32]]) -> Update {
        let k: Vec<&'static str> = keys.iter().map(|k| &*public(k).leak()).collect();
        Update { id: "my-app", version: "1.2.0", address: "https://a.b/update.txt", keys: k.leak(), places: &[] }
    }
    fn offer() -> Offer {
        Offer { id: "my-app".into(), version: "1.10.0".into(), file: "my-app-1.10.0-setup.exe".into(), size: 5, sha256: sum(&b"hello"[..]).unwrap().1, notes: "ใหม่ \"ดี\"\nบรรทัดสอง".into() }
    }
    fn why(u: &Update, t: &[u8]) -> String {
        read(u, t).map_or_else(|f| format!("{} {}", f.code, f.detail), |_| "ok".into())
    }

    #[test]
    fn signed_by_the_maker() {
        let [a, b, c] = keys();
        let t = write(&offer(), &[a]);
        assert_eq!(read(&update(&[a]), t.as_bytes()).unwrap(), offer());
        assert!(is_newer(&update(&[a]), &offer()), "1.10 comes after 1.2");
        // Changing to another key: old apps know the old one, new apps the new one, and both read it.
        let both = write(&offer(), &[a, b]);
        assert_eq!(why(&update(&[a]), both.as_bytes()), "ok");
        assert_eq!(why(&update(&[b]), both.as_bytes()), "ok");
        assert_eq!(why(&update(&[c, b]), both.as_bytes()), "ok");
        assert_eq!(why(&update(&[c]), both.as_bytes()), "bad_signature description");
        assert_eq!(why(&update(&[]), both.as_bytes()), "bad_signature description");
    }
    #[test]
    fn no_single_change_goes_through() {
        let [a, ..] = keys();
        let (u, t) = (update(&[a]), write(&offer(), &[a]).into_bytes());
        for i in 0..t.len() {
            for bit in [1u8, 32, 128] {
                let mut x = t.clone();
                x[i] ^= bit;
                // Capital letters in the signature mean the same number.
                if x.to_ascii_lowercase() == t && (19..147).contains(&i) {
                    continue;
                }
                assert!(read(&u, &x).is_err(), "byte {i}");
            }
        }
        for cut in 0..t.len() {
            assert!(read(&u, &t[..cut]).is_err(), "{cut}");
        }
        assert_eq!(why(&u, &[&t[..], b" "].concat()), "bad_signature description");
    }
    #[test]
    fn unsigned_and_strange_ones() {
        let [a, b, _] = keys();
        let u = update(&[a]);
        let body = write(&offer(), &[]);
        assert_eq!(why(&u, body.as_bytes()), "bad_signature description");
        assert_eq!(why(&u, write(&offer(), &[b]).as_bytes()), "bad_signature description");
        assert_eq!(why(&u, b"<html>404</html>"), "bad_update not a description of an update");
        assert_eq!(why(&u, b""), "bad_update not a description of an update");
        assert_eq!(why(&u, write(&offer(), &[b; 9]).as_bytes()), "bad_update signature");
        // A signature of nothing but zeros, and a key that takes any signature.
        assert_eq!(why(&u, body.replacen('\n', &format!("\nsig {}\n", "0".repeat(128)), 1).as_bytes()), "bad_signature description");
        assert!(!is_key(&format!("01{}", "0".repeat(62))) && !is_key("x") && is_key(&public(&a)));
    }
    #[test]
    fn mistakes_of_the_maker() {
        let [a, ..] = keys();
        let u = update(&[a]);
        let with = |f: fn(&mut Offer)| {
            let mut o = offer();
            f(&mut o);
            why(&u, write(&o, &[a]).as_bytes())
        };
        assert_eq!(with(|o| o.id = "other-app".into()), "bad_update another app");
        for f in [(|o| o.version = "1.x".into()) as fn(&mut Offer), |o| o.file = "../evil.exe".into(), |o| o.file = "a/b.exe".into(), |o| o.file = "https://evil.example/x.exe".into(), |o| o.file = "x.txt".into(), |o| o.size = 0, |o| o.size = SETUP + 1, |o| o.sha256 = "00".into(), |o| o.notes = "x".repeat(NOTES + 1)] {
            assert_eq!(with(f), "bad_update a field");
        }
        for v in ["1.2.0", "1.2", "1.1.9", "0.9"] {
            let mut o = offer();
            o.version = v.into();
            assert!(!is_newer(&u, &o), "{v}");
        }
    }
    #[test]
    fn a_file_is_kept_only_if_it_is_the_right_one() {
        let base = std::env::temp_dir().join(format!("recur-update-{}", std::process::id()));
        let place = Place::new(&base);
        let names = || fs::read_dir(base.join("update")).map_or(0, |d| d.count());
        let get = |b: &[&[u8]]| -> Result<PathBuf, Failure> {
            let mut c = place.start(&offer())?;
            for b in b {
                c.take(b)?;
            }
            c.check(&offer()).map(|c| c.0)
        };
        assert_eq!(get(&[b"hel", b"lp"]).unwrap_err().detail, "damaged");
        assert_eq!(get(&[b"hel"]).unwrap_err().detail, "cut off");
        assert_eq!(get(&[b"hello", b"!"]).unwrap_err().detail, "longer than announced");
        assert_eq!(names(), 0);
        let p = get(&[b"hel", b"lo"]).unwrap();
        assert_eq!(fs::read(&p).unwrap(), b"hello");
        // The next one takes the place of the last.
        assert_ne!(get(&[b"hello"]).unwrap(), p);
        assert_eq!(names(), 1);
        place.clear();
        assert!(!base.join("update").exists());
        let _ = fs::remove_dir_all(&base);
    }
}
