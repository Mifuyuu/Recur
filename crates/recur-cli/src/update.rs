//! `recur key` and `recur update`: what the maker of an app needs so that it can update itself.
//!
//! The private half of a key is a small text file that only the maker has. Whoever has it can put any
//! program on the computers of everyone who uses the app, so it never goes near the app's own folder.
use crate::{fail, installer, Options};
use recur_compiler::full_path;
use recur_native::update::{self, Offer};
use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

const FIRST: &str = "recur-private-key 1";

/// Makes a new key, and says what to put into `recur.json`.
pub fn key(file: &Path) {
    let mut near = full_path(file.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."))).unwrap_or_else(|| fail(format!("Cannot find the folder of {}", file.display())));
    loop {
        if near.join("recur.json").exists() || near.join(".git").exists() {
            fail(format!("Do not keep the secret key in {}, because it could leak along with the code. Keep it somewhere else that only you can open", near.display()));
        }
        if !near.pop() {
            break;
        }
    }
    let secret = random().unwrap_or_else(|e| fail(format!("Cannot get random numbers from the system: {e}")));
    let mut o = OpenOptions::new();
    // Never over a key that is there already: without it, no app that knows it could be updated any more.
    o.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    let mut f = o.open(file).unwrap_or_else(|e| match e.kind() {
        std::io::ErrorKind::AlreadyExists => fail(format!("{} already exists and will not be overwritten. If the old key is lost, apps that use it can never update again", file.display())),
        _ => fail(format!("Cannot write {}: {e}", file.display())),
    });
    writeln!(f, "{FIRST}\n{}", update::hex(&secret)).and_then(|_| f.sync_all()).unwrap_or_else(|e| fail(format!("Cannot write {}: {e}", file.display())));
    println!("Key created: {}\n", file.display());
    println!("This file is a secret. Whoever has it can send any program to the computers of the people who use your app.\nKeep a second copy somewhere too. If it is lost, the apps you have already shared can never update themselves again.\n");
    println!("Put this public key in recur.json (anyone may see it):\n  \"key\": \"{}\"", update::public(&secret));
}

/// 32 bytes from the system, or an error; never something that can be guessed.
#[cfg(unix)]
fn random() -> std::io::Result<[u8; 32]> {
    let mut b = [0; 32];
    std::fs::File::open("/dev/urandom")?.read_exact(&mut b)?;
    Ok(b)
}
#[cfg(windows)]
fn random() -> std::io::Result<[u8; 32]> {
    #[link(name = "bcrypt")]
    extern "system" {
        fn BCryptGenRandom(from: *mut std::ffi::c_void, to: *mut u8, n: u32, flags: u32) -> i32;
    }
    let mut b = [0; 32];
    // SAFETY: writes 32 bytes. 2 stands for the system's own source.
    let r = unsafe { BCryptGenRandom(std::ptr::null_mut(), b.as_mut_ptr(), 32, 2) };
    if r != 0 { Err(std::io::Error::other(format!("BCryptGenRandom {r:#x}"))) } else { Ok(b) }
}

fn read_key(file: &Path) -> [u8; 32] {
    let mut s = String::new();
    let r = std::fs::File::open(file).and_then(|f| f.take(200).read_to_string(&mut s));
    if let Err(e) = r {
        fail(format!("Cannot read the key {}: {e}", file.display()));
    }
    let mut l = s.lines().map(str::trim);
    match (l.next(), l.next().and_then(update::from_hex::<32>)) {
        (Some(FIRST), Some(k)) => k,
        // What the file holds is never shown.
        _ => fail(format!("{} is not a secret key made with recur key", file.display())),
    }
}

/// Makes the setup program and the signed text beside it. Both go to the maker's server as they are.
/// `ready` is a setup program that was made before, for makers who sign those on another computer.
pub fn make(o: Options, keys: Vec<PathBuf>, notes: String, ready: Option<PathBuf>) {
    let config = crate::compile(&o.dir).config;
    let Some(u) = &config.update else { fail("This app has no update in recur.json. It needs an address and a key first. See docs/UPDATE.md") };
    if notes.chars().count() > update::NOTES {
        fail(format!("--notes can have at most {} characters", update::NOTES));
    }
    let keys: Vec<PathBuf> = if keys.is_empty() { std::env::var_os("RECUR_KEY").map(PathBuf::from).into_iter().collect() } else { keys };
    if keys.is_empty() {
        fail("Say which secret key to use too, such as recur update my-app --key C:\\keys\\my-app.key (make a key with recur key)");
    }
    let secrets: Vec<[u8; 32]> = keys.iter().map(|k| read_key(k)).collect();
    let public: Vec<String> = secrets.iter().map(update::public).collect();
    // The new version has to be able to update itself later, with a key that the maker still has.
    if !public.iter().any(|p| u.keys.iter().any(|k| k.eq_ignore_ascii_case(p))) {
        fail(format!("This key does not match the key in recur.json, so the apps you have shared would refuse the update\n  This key is {}", public.join(", ")));
    }
    let name = u.address.rsplit('/').next().filter(|n| !n.is_empty()).unwrap_or_else(|| fail("update.address must end with the name of a file, such as https://example.com/my-app/update.txt")).to_string();
    let made = match ready {
        Some(file) => {
            let bytes = std::fs::read(&file).unwrap_or_else(|e| fail(format!("Cannot read {}: {e}", file.display())));
            installer::Made { size: bytes.len(), signed: crate::pe::signed(&bytes), file }
        }
        None => installer::make(o),
    };
    let file = made.file.file_name().unwrap_or_default().to_string_lossy().to_string();
    if !update::file_ok(&file) {
        fail(format!("The file name {file} cannot be used. Only a-z 0-9 . _ - are allowed, and it must end with .exe"));
    }
    let (size, sha256) = std::fs::File::open(&made.file).and_then(update::sum).unwrap_or_else(|e| fail(format!("Cannot read {}: {e}", made.file.display())));
    if size > update::SETUP {
        fail(format!("The installer is larger than {} MB, so apps would refuse to download it", update::SETUP >> 20));
    }
    let text = update::write(&Offer { id: config.id.clone(), version: config.version.clone(), file, size, sha256, notes }, &secrets);
    let to = made.file.with_file_name(&name);
    std::fs::write(&to, text).unwrap_or_else(|e| fail(format!("Cannot write {}: {e}", to.display())));
    println!("Done\n  {} ({:.1} MB)\n  {}\n", made.file.display(), size as f64 / 1048576.0, to.display());
    println!("To release version {}: put the installer on the server first, then replace the old {name} at\n  {}", config.version, u.address);
    if !made.signed {
        println!("\nThe installer does not have a Windows signature. Some computers may not open it. How to sign it is in docs/INSTALLER.md");
    }
}
