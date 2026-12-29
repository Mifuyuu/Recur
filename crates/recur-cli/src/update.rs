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
    let mut near = full_path(file.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."))).unwrap_or_else(|| fail(format!("ไม่พบโฟลเดอร์ของ {}", file.display())));
    loop {
        if near.join("recur.json").exists() || near.join(".git").exists() {
            fail(format!("อย่าเก็บกุญแจลับไว้ใน {} เพราะอาจหลุดไปกับโค้ด ให้เก็บไว้ที่อื่นที่มีแต่คุณเปิดได้", near.display()));
        }
        if !near.pop() {
            break;
        }
    }
    let secret = random().unwrap_or_else(|e| fail(format!("ขอเลขสุ่มจากระบบไม่ได้: {e}")));
    let mut o = OpenOptions::new();
    // Never over a key that is there already: without it, no app that knows it could be updated any more.
    o.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    let mut f = o.open(file).unwrap_or_else(|e| match e.kind() {
        std::io::ErrorKind::AlreadyExists => fail(format!("มีไฟล์ {} อยู่แล้ว ไม่เขียนทับ เพราะถ้ากุญแจเดิมหาย แอปที่ใช้กุญแจนั้นจะอัปเดตไม่ได้อีก", file.display())),
        _ => fail(format!("เขียน {} ไม่ได้: {e}", file.display())),
    });
    writeln!(f, "{FIRST}\n{}", update::hex(&secret)).and_then(|_| f.sync_all()).unwrap_or_else(|e| fail(format!("เขียน {} ไม่ได้: {e}", file.display())));
    println!("สร้างกุญแจแล้ว: {}\n", file.display());
    println!("ไฟล์นี้เป็นความลับ ใครได้ไปจะส่งโปรแกรมอะไรก็ได้เข้าเครื่องของผู้ใช้แอปคุณ\nเก็บสำรองไว้อีกที่ด้วย ถ้าหาย แอปที่แจกไปแล้วจะอัปเดตเองไม่ได้อีก\n");
    println!("ใส่กุญแจฝั่งเปิดเผยนี้ใน recur.json (บอกใครก็ได้):\n  \"key\": \"{}\"", update::public(&secret));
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
        fail(format!("อ่านกุญแจ {} ไม่ได้: {e}", file.display()));
    }
    let mut l = s.lines().map(str::trim);
    match (l.next(), l.next().and_then(update::from_hex::<32>)) {
        (Some(FIRST), Some(k)) => k,
        // What the file holds is never shown.
        _ => fail(format!("{} ไม่ใช่กุญแจลับที่ทำด้วย recur key", file.display())),
    }
}

/// Makes the setup program and the signed text beside it. Both go to the maker's server as they are.
/// `ready` is a setup program that was made before, for makers who sign those on another computer.
pub fn make(o: Options, keys: Vec<PathBuf>, notes: String, ready: Option<PathBuf>) {
    let config = crate::compile(&o.dir).config;
    let Some(u) = &config.update else { fail("แอปนี้ยังไม่มี update ใน recur.json ต้องบอกที่อยู่และกุญแจก่อน ดู docs/th/UPDATE.md") };
    if notes.chars().count() > update::NOTES {
        fail(format!("--notes ยาวได้ไม่เกิน {} ตัวอักษร", update::NOTES));
    }
    let keys: Vec<PathBuf> = if keys.is_empty() { std::env::var_os("RECUR_KEY").map(PathBuf::from).into_iter().collect() } else { keys };
    if keys.is_empty() {
        fail("ต้องบอกกุญแจลับด้วย เช่น recur update my-app --key C:\\keys\\my-app.key (ทำกุญแจด้วย recur key)");
    }
    let secrets: Vec<[u8; 32]> = keys.iter().map(|k| read_key(k)).collect();
    let public: Vec<String> = secrets.iter().map(update::public).collect();
    // The new version has to be able to update itself later, with a key that the maker still has.
    if !public.iter().any(|p| u.keys.iter().any(|k| k.eq_ignore_ascii_case(p))) {
        fail(format!("กุญแจนี้ไม่ตรงกับ key ใน recur.json แอปที่แจกไปจะไม่ยอมรับไฟล์อัปเดต\n  กุญแจนี้คือ {}", public.join(", ")));
    }
    let name = u.address.rsplit('/').next().filter(|n| !n.is_empty()).unwrap_or_else(|| fail("update.address ต้องลงท้ายด้วยชื่อไฟล์ เช่น https://example.com/my-app/update.txt")).to_string();
    let made = match ready {
        Some(file) => {
            let bytes = std::fs::read(&file).unwrap_or_else(|e| fail(format!("อ่าน {} ไม่ได้: {e}", file.display())));
            installer::Made { size: bytes.len(), signed: crate::pe::signed(&bytes), file }
        }
        None => installer::make(o),
    };
    let file = made.file.file_name().unwrap_or_default().to_string_lossy().to_string();
    if !update::file_ok(&file) {
        fail(format!("ใช้ชื่อไฟล์ {file} ไม่ได้ ใช้ได้เฉพาะ a-z 0-9 . _ - และต้องลงท้ายด้วย .exe"));
    }
    let (size, sha256) = std::fs::File::open(&made.file).and_then(update::sum).unwrap_or_else(|e| fail(format!("อ่าน {} ไม่ได้: {e}", made.file.display())));
    if size > update::SETUP {
        fail(format!("ตัวติดตั้งใหญ่เกิน {} MB แอปจะไม่ยอมโหลด", update::SETUP >> 20));
    }
    let text = update::write(&Offer { id: config.id.clone(), version: config.version.clone(), file, size, sha256, notes }, &secrets);
    let to = made.file.with_file_name(&name);
    std::fs::write(&to, text).unwrap_or_else(|e| fail(format!("เขียน {} ไม่ได้: {e}", to.display())));
    println!("เสร็จแล้ว\n  {} ({:.1} MB)\n  {}\n", made.file.display(), size as f64 / 1048576.0, to.display());
    println!("วิธีปล่อยรุ่น {}: เอาตัวติดตั้งขึ้นเซิร์ฟเวอร์ก่อน แล้วค่อยเอา {name} ขึ้นทับไฟล์เดิมที่\n  {}", config.version, u.address);
    if !made.signed {
        println!("\nตัวติดตั้งยังไม่ได้เซ็นชื่อแบบ Windows บางเครื่องอาจไม่ยอมให้เปิด วิธีเซ็นอยู่ใน docs/th/INSTALLER.md");
    }
}
