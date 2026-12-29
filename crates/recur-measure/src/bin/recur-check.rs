//! Tries the network, pictures and updates with servers on this computer, changes the source of an open app, installs, updates
//! and removes a small test app, looks at what each step left on the computer, then measures the memory
//! of the apps beside it. Windows only.
//!
//! Double-click it: it writes `results-check.txt` after about five minutes. The test apps have names of
//! their own, so nothing that belongs to other apps is touched.
#[path = "../mem.rs"]
mod mem;

#[cfg(not(windows))]
fn main() {
    println!("recur-check ใช้ได้เฉพาะบน Windows");
    let _ = (mem::read(std::process::id()), mem::sys::system(), mem::sys::prepare);
}

#[cfg(windows)]
#[path = "../check/bar.rs"]
mod bar;
#[cfg(windows)]
#[path = "../check/live.rs"]
mod live;
#[cfg(windows)]
#[path = "../check/moving.rs"]
mod moving;
#[cfg(windows)]
#[path = "../check/net.rs"]
mod net;
#[cfg(windows)]
#[path = "../check/pictures.rs"]
mod pictures;
#[cfg(windows)]
#[path = "../check/serve.rs"]
mod serve;
#[cfg(windows)]
#[path = "../check/update.rs"]
mod update;
#[cfg(windows)]
use run::Check;

/// Whether this is Wine, a stand-in for Windows on Linux.
#[cfg(windows)]
fn wine() -> bool {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleA(name: *const u8) -> isize;
        fn GetProcAddress(module: isize, name: *const u8) -> *const std::ffi::c_void;
    }
    // SAFETY: both names end in 0, and this library is always there.
    unsafe { !GetProcAddress(GetModuleHandleA(c"ntdll.dll".as_ptr().cast()), c"wine_get_version".as_ptr().cast()).is_null() }
}

/// Whether Windows is set to light colours for apps. None if it says nothing, which means light.
#[cfg(windows)]
fn light_apps() -> Option<bool> {
    #[link(name = "advapi32")]
    extern "system" {
        fn RegGetValueW(key: isize, path: *const u16, name: *const u16, flags: u32, kind: *mut u32, data: *mut u8, size: *mut u32) -> i32;
    }
    use recur_installer::win::wide;
    let (mut v, mut size) = (0u32, 4u32);
    // SAFETY: one number to write to, and both texts end in 0.
    let r = unsafe { RegGetValueW(0x8000_0001u32 as i32 as isize, wide("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize").as_ptr(), wide("AppsUseLightTheme").as_ptr(), 0x10, std::ptr::null_mut(), (&mut v as *mut u32).cast(), &mut size) };
    (r == 0).then_some(v != 0)
}

#[cfg(windows)]
fn main() {
    run::main()
}

#[cfg(windows)]
mod run {
    use super::mem::{self, sys};
    use recur_installer::code;
    use recur_installer::win::{self, wide, Registry};
    use std::fmt::Write as _;
    use std::io::{BufRead, Write as _};
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};
    use std::thread::sleep;
    use std::time::{Duration, Instant};

    const ID: &str = "recur-install-check";
    const NAME: &str = "ทดสอบตัวติดตั้ง Recur";
    const EXE: &str = "check.exe";

    #[link(name = "shell32")]
    extern "system" {
        fn ShellExecuteW(w: isize, verb: *const u16, file: *const u16, args: *const u16, at: *const u16, show: i32) -> isize;
    }
    #[link(name = "advapi32")]
    extern "system" {
        fn RegGetValueW(key: isize, path: *const u16, name: *const u16, flags: u32, kind: *mut u32, data: *mut u8, size: *mut u32) -> i32;
    }

    /// A value under HKEY_LOCAL_MACHINE, as text.
    fn machine(path: &str, name: &str) -> Option<String> {
        let (mut buf, mut size, mut kind) = (vec![0u8; 1024], 1024u32, 0u32);
        // SAFETY: the size is that of the buffer. Texts and numbers only.
        let r = unsafe { RegGetValueW(0x8000_0002u32 as i32 as isize, wide(path).as_ptr(), wide(name).as_ptr(), 0x12, &mut kind, buf.as_mut_ptr(), &mut size) };
        match (r, kind) {
            (0, 4) => Some(u32::from_le_bytes(buf[..4].try_into().unwrap()).to_string()),
            (0, _) => Some(String::from_utf16_lossy(&buf[..size as usize].chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect::<Vec<_>>()).trim_end_matches('\0').to_string()),
            _ => None,
        }
    }

    fn windows_version() -> String {
        const AT: &str = "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion";
        let get = |n| machine(AT, n).unwrap_or("?".into());
        format!("build {}.{} ({} {})", get("CurrentBuild"), get("UBR"), get("DisplayVersion"), get("EditionID"))
    }
    fn smart_app_control() -> &'static str {
        match machine("SYSTEM\\CurrentControlSet\\Control\\CI\\Policy", "VerifiedAndReputablePolicyState").as_deref() {
            Some("0") => "ปิด",
            Some("1") => "เปิด",
            Some("2") => "กำลังประเมิน",
            _ => "ไม่พบ",
        }
    }

    pub struct Check {
        out: String,
        good: u32,
        bad: u32,
        folder: PathBuf,
        data: PathBuf,
        programs: PathBuf,
        logs: PathBuf,
    }

    impl Check {
        pub fn is(&mut self, what: &str, ok: bool, more: impl std::fmt::Display) {
            if ok {
                self.good += 1;
            } else {
                self.bad += 1;
            }
            let more = more.to_string();
            let l = format!("{} {what}{}", if ok { "ผ่าน   " } else { "ไม่ผ่าน" }, if ok || more.is_empty() { String::new() } else { format!("  [{more}]") });
            self.note(&l);
        }
        pub fn note(&mut self, l: &str) {
            println!("{l}");
            let _ = writeln!(self.out, "{l}");
        }
        /// Runs a setup or uninstall program and waits for it. The code, or why it did not start.
        pub fn run(&self, exe: &Path, args: &[&str]) -> Result<i32, String> {
            let mut c = Command::new(exe).arg("--silent").args(args).arg("--log").arg(&self.logs).spawn().map_err(|e| e.to_string())?;
            let until = Instant::now() + Duration::from_secs(60);
            loop {
                match c.try_wait() {
                    Ok(Some(s)) => return Ok(s.code().unwrap_or(-1)),
                    Ok(None) if Instant::now() > until => {
                        let _ = c.kill();
                        return Err("ใช้เวลาเกิน 1 นาที".into());
                    }
                    Ok(None) => sleep(Duration::from_millis(50)),
                    Err(e) => return Err(e.to_string()),
                }
            }
        }
        pub fn ends(&mut self, what: &str, exe: &Path, args: &[&str], want: i32) -> bool {
            let r = self.run(exe, args);
            let ok = r == Ok(want);
            let log = std::fs::read_to_string(&self.logs).unwrap_or_default().trim().replace(['\r', '\n'], " / ");
            self.is(what, ok, format!("ได้ {r:?} แต่ควรเป็น {want}: {log}"));
            ok
        }
        fn exe(&self) -> PathBuf {
            self.folder.join(EXE)
        }
        fn link(&self) -> PathBuf {
            self.programs.join(format!("{NAME}.lnk"))
        }
        fn version(&self) -> String {
            Registry::of(ID).text("DisplayVersion").unwrap_or_default()
        }
        fn saved(&self) -> String {
            std::fs::read_to_string(self.data.join("files/opens.json")).unwrap_or_default().split_whitespace().collect()
        }
        /// Opens the app from the Start menu, and waits until it has saved.
        fn open(&mut self, what: &str, opens: u32, version: &str) {
            // SAFETY: every text ends in 0. Windows treats this like a click on the shortcut.
            let r = unsafe { ShellExecuteW(0, std::ptr::null(), wide(self.link()).as_ptr(), std::ptr::null(), std::ptr::null(), 1) };
            let until = Instant::now() + Duration::from_secs(15);
            let want = format!("{{\"opens\":{opens},\"last\":\"{version}\"}}");
            let mut ok = false;
            while r > 32 && !ok && Instant::now() < until {
                sleep(Duration::from_millis(100));
                ok = self.saved() == want && !win::windows(&win::running(&self.exe())).is_empty();
            }
            self.is(what, ok, format!("ShellExecute {r}, ข้อมูล {} ควรเป็น {want}", self.saved()));
        }
        fn close(&mut self) -> bool {
            let mut asked = Vec::new();
            let until = Instant::now() + Duration::from_secs(12);
            while Instant::now() < until {
                let p = win::running(&self.exe());
                if p.is_empty() {
                    return true;
                }
                win::ask_to_close(&p, &mut asked);
                sleep(Duration::from_millis(100));
            }
            false
        }
    }

    pub fn main() {
        sys::prepare();
        let here = std::env::current_exe().ok().and_then(|p| p.parent().map(PathBuf::from)).unwrap_or_default();
        // `--auto` asks nothing. `--bar`, `--installer`, `--network`, `--live`, `--pictures`, `--update` and `--moving` do
        // only that part. `--serve <folder>` gives out files for trying an update by hand.
        let has = |a: &str| std::env::args().any(|x| x == a);
        let auto = has("--auto");
        if let Some(folder) = std::env::args().skip_while(|a| a != "--serve").nth(1) {
            match super::update::serve(Path::new(&folder), 47850) {
                Ok(()) => println!("เซิร์ฟเวอร์จำลองเปิดอยู่ มีแค่เครื่องนี้ที่เห็น\nเปิดหน้าต่างนี้ค้างไว้ระหว่างลองอัปเดต กด Enter เมื่อลองเสร็จ"),
                Err(e) => println!("เปิดเซิร์ฟเวอร์จำลองไม่ได้: {e}\nกด Enter เพื่อปิด"),
            }
            let _ = std::io::stdin().lock().read_line(&mut String::new());
            return;
        }
        println!("Recur v0.9: ตรวจแถบหัวหน้าต่างที่แอปวาดเอง รูป การอัปเดตตัวเอง การต่อเน็ต การแก้โค้ดแล้วเห็นผลทันที ตัวติดตั้ง แล้ววัดแรมและ CPU ใช้ราว 5 นาที");
        println!("- แถบหัวหน้าต่าง: เปิดแอปทดสอบ แล้วถามหน้าต่าง กดปุ่มย่อ ขยาย ปิดผ่านข้อความของ Windows ไม่ได้ขยับเมาส์");
        println!("- รูปและอัปเดต: ลองกับเซิร์ฟเวอร์จำลองในเครื่องนี้เอง แอปทดสอบชื่อ \"ทดสอบอัปเดตตัวเอง Recur\" จะเปิด ปิด และถูกลบออกให้เอง");
        println!("- เน็ต: ลองกับเซิร์ฟเวอร์จำลองในเครื่องนี้เอง");
        println!("- แก้โค้ด: แก้สำเนาของแอปใน live แล้วลบสำเนาทิ้ง");
        println!("- ตัวติดตั้ง: ติดตั้งแอปทดสอบชื่อ \"{NAME}\" แล้วลบออกให้เอง");
        println!("- แรม: เปิดแอปตัวอย่างทีละตัว แอปแลกเงิน (money) จะดึงอัตราจริงจากเว็บ Frankfurter หนึ่งครั้ง");
        println!("- CPU: เปิดแอปอากาศของ v0.8 สลับกับของ v0.9 ในหน้าต่างขนาดเท่ากัน ช่วงนี้ราว 80 วินาที อย่าเพิ่งใช้งานอื่นหนัก ๆ และอย่าบังหน้าต่างแอป");
        println!("ไม่แตะแอปอื่นและข้อมูลอื่นในเครื่อง ระหว่างนี้ไม่ต้องกดอะไร");
        if !auto {
            println!("\nกด Enter เพื่อเริ่ม หรือปิดหน้าต่างนี้เพื่อยกเลิก");
            let _ = std::io::stdout().flush();
            let _ = std::io::stdin().lock().read_line(&mut String::new());
        }
        let (Ok(local), Ok(programs)) = (win::folder(&win::LOCAL_APP_DATA), win::folder(&win::PROGRAMS)) else {
            println!("หาโฟลเดอร์ของบัญชีนี้ไม่พบ");
            std::process::exit(1);
        };
        let mut c = Check { out: String::new(), good: 0, bad: 0, folder: local.join("Programs").join(ID), data: local.join(ID), programs, logs: std::env::temp_dir().join("recur-check-log.txt") };
        let one = ["--bar", "--pictures", "--update", "--network", "--live", "--installer", "--moving"].into_iter().find(|a| has(a));
        let mut parts = String::new();
        let mut sum = Vec::new();
        for (flag, name) in [("--bar", "แถบหัวหน้าต่างที่แอปวาดเอง และโหมดมืด"), ("--pictures", "รูปจากเน็ตและรูปที่เก็บในแอป"), ("--update", "แอปอัปเดตตัวเอง"), ("--network", "การต่อเน็ต"), ("--live", "แก้โค้ดแล้วเห็นผลทันที"), ("--installer", "ตัวติดตั้ง")] {
            if one.is_some_and(|o| o != flag) {
                continue;
            }
            println!("\n{name}");
            let had = (c.good, c.bad);
            match flag {
                "--bar" => super::bar::check(&mut c, &here.join("check")),
                "--pictures" => super::pictures::check(&mut c, &here.join("check")),
                "--update" => super::update::check(&mut c, &here.join("check")),
                "--network" => super::net::check(&mut c, &here.join("check").join("net.exe")),
                "--live" => super::live::check(&mut c, &here.join("live")),
                _ => installer(&mut c, &here.join("check")),
            }
            let (good, bad) = (c.good - had.0, c.bad - had.1);
            sum.push(format!("{name}: ผ่าน {good} จาก {} ข้อ", good + bad));
            let _ = write!(parts, "{}\n\n{}\n", sum.last().unwrap(), std::mem::take(&mut c.out));
        }
        let memory = if one.is_some() { String::new() } else { memory(&here) };
        let moving = if one.is_none_or(|o| o == "--moving") { super::moving::measure(&here) } else { String::new() };

        let text = format!(
            "ผลตรวจ Recur v0.9{}\nWindows {}, Smart App Control: {}, ภาษา{}, {}\n\n{parts}{memory}{moving}",
            if super::wine() { " (ใน Wine ไม่ใช่ Windows จริง)" } else { "" }, windows_version(), smart_app_control(), if win::thai() { "ไทย" } else { "อื่น" }, std::env::var("PROCESSOR_IDENTIFIER").unwrap_or_default()
        );
        let file = here.join("results-check.txt");
        println!("\n{}", sum.join("\n"));
        // The mark at the start makes old versions of Notepad read Thai correctly.
        match std::fs::write(&file, format!("\u{feff}{}", text.replace('\n', "\r\n"))) {
            Ok(()) => println!("บันทึกไว้ที่ {}", file.display()),
            Err(e) => println!("บันทึกไฟล์ไม่ได้: {e}"),
        }
        if !auto {
            println!("กด Enter เพื่อปิด");
            let _ = std::io::stdin().lock().read_line(&mut String::new());
        }
        std::process::exit((c.bad > 0) as i32);
    }

    fn installer(c: &mut Check, from: &Path) {
        let (one, two) = (from.join("check-1.0.0-setup.exe"), from.join("check-1.1.0-setup.exe"));
        if !one.exists() || !two.exists() {
            return c.is("มีไฟล์ในโฟลเดอร์ check", false, "แตกไฟล์ zip ทั้งหมดก่อน แล้วเปิดใหม่");
        }
        let uninstaller = c.folder.join(recur_installer::UNINSTALLER);
        // Left over if this program was closed half way last time.
        if Registry::of(ID).exists() {
            c.close();
            let _ = c.run(&uninstaller, &["--delete-data"]);
        } else if c.data.exists() {
            let _ = recur_installer::place::delete_data(&c.data);
        }

        if !c.ends("ติดตั้งรุ่น 1.0.0", &one, &[], code::DONE) {
            return;
        }
        let e = Registry::of(ID);
        let texts: Vec<String> = ["DisplayName", "DisplayVersion", "Publisher"].iter().map(|n| e.text(n).unwrap_or_default()).collect();
        c.is("อยู่ในรายการแอปที่ติดตั้ง", texts == [NAME, "1.0.0", "Recur"], format!("{texts:?}"));
        c.is("มีไฟล์แอปและทางลัดในเมนู Start", c.exe().is_file() && uninstaller.is_file() && c.link().is_file(), "");
        c.open("เปิดจากทางลัดแล้วบันทึกข้อมูลได้", 1, "1.0.0");

        c.ends("แอปเปิดอยู่: ไม่อัปเดตทับ", &two, &[], code::APP_OPEN);
        c.is("แอปยังเปิดอยู่และยังเป็นรุ่นเดิม", !win::running(&c.exe()).is_empty() && c.version() == "1.0.0", c.version());
        c.ends("ปิดแอปให้แล้วอัปเดตเป็น 1.1.0", &two, &["--close-app"], code::DONE);
        c.is("รายการแอปบอกรุ่น 1.1.0", c.version() == "1.1.0", c.version());
        c.open("หลังอัปเดต ข้อมูลเดิมยังอยู่", 2, "1.1.0");
        let closed = c.close();
        c.is("ปิดแอปได้", closed, "");

        c.ends("มีรุ่นใหม่กว่า: ไม่ย้อนกลับเอง", &one, &[], code::NEWER_THERE);
        c.ends("ย้อนเป็นรุ่นเก่าเมื่อสั่ง", &one, &["--allow-older"], code::DONE);
        c.is("รายการแอปบอกรุ่น 1.0.0", c.version() == "1.0.0", c.version());
        c.ends("ติดตั้งซ้ำรุ่นเดิม", &one, &[], code::DONE);
        let mut left: Vec<String> = std::fs::read_dir(&c.folder).into_iter().flatten().flatten().map(|f| f.file_name().to_string_lossy().to_string()).collect();
        left.sort();
        c.is("ไม่มีไฟล์ชั่วคราวค้าง", left == [EXE, recur_installer::UNINSTALLER], format!("{left:?}"));

        c.ends("ถอนการติดตั้ง", &uninstaller, &[], code::DONE);
        c.is("ไฟล์ โฟลเดอร์ ทางลัด และรายการแอปหายไป", !c.folder.exists() && !c.link().exists() && !Registry::of(ID).exists(), format!("โฟลเดอร์ {}, ทางลัด {}, รายการ {}", c.folder.exists(), c.link().exists(), Registry::of(ID).exists()));
        c.is("ข้อมูลของแอปยังอยู่", c.saved().contains("\"opens\":2"), c.saved());
        c.ends("ติดตั้งใหม่", &two, &[], code::DONE);
        c.open("ใช้ข้อมูลเดิมต่อได้", 3, "1.1.0");
        c.ends("ถอนพร้อมลบข้อมูล", &uninstaller, &["--close-app", "--delete-data"], code::DONE);
        c.is("ไม่เหลืออะไรของแอป", !c.folder.exists() && !c.data.exists() && !c.link().exists() && !Registry::of(ID).exists(), "");
        let _ = std::fs::remove_file(&c.logs);
    }

    fn memory(here: &Path) -> String {
        let me = std::env::current_exe().unwrap_or_default();
        let mut apps: Vec<PathBuf> = std::fs::read_dir(here).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "exe") && *p != me).collect();
        apps.retain(|p| !p.file_name().unwrap_or_default().to_string_lossy().starts_with("recur-") && !p.to_string_lossy().ends_with("-setup.exe"));
        apps.sort();
        let mut out = format!("\nแรมตอนเปิดเฉย ๆ 5 วินาที หน่วย MB และ CPU ใน 3 วินาทีหลังจากนิ่งแล้ว\n{:<12}{:>12}{:>14}{:>10}{:>10}\n", "app", sys::COLUMNS[0], sys::COLUMNS[1], sys::COLUMNS[2], "CPU ms/s");
        for a in apps {
            let name = a.file_stem().unwrap_or_default().to_string_lossy().to_string();
            let mut child = match Command::new(&a).stdout(Stdio::null()).stderr(Stdio::null()).spawn() {
                Ok(c) => c,
                Err(e) => {
                    let _ = writeln!(out, "{name:<12}เปิดไม่ได้: {e}");
                    continue;
                }
            };
            sleep(Duration::from_secs(5));
            let l = match mem::read(child.id()) {
                Some(v) => {
                    let used = |pid: u32| sys::times(pid).map_or(0, |t| t.1);
                    let cpu = || {
                        let (from, start) = (used(child.id()), Instant::now());
                        sleep(Duration::from_secs(3));
                        used(child.id()).saturating_sub(from) as f64 / 1e4 / start.elapsed().as_secs_f64()
                    };
                    let mut now = cpu();
                    // The line in a text field blinks for 10.6 seconds after the last key. Look again later.
                    if now > 0.0 && name != "weather" {
                        sleep(Duration::from_secs(5));
                        now = cpu();
                    }
                    format!("{name:<12}{:>12.1}{:>14.1}{:>10.1}{now:>10.1}", v[0], v[1], v[2])
                }
                None => format!("{name:<12}อ่านค่าไม่ได้"),
            };
            println!("{l}");
            let _ = writeln!(out, "{l}");
            win::ask_to_close(&[child.id()], &mut Vec::new());
            for _ in 0..70 {
                if !matches!(child.try_wait(), Ok(None)) {
                    break;
                }
                sleep(Duration::from_millis(100));
            }
            let _ = child.kill();
            let _ = child.wait();
        }
        // It keeps the rates it got, so the file tells whether the real service answered.
        let kept = win::folder(&win::LOCAL_APP_DATA).ok().and_then(|l| std::fs::metadata(l.join("recur-money/files/rates.json")).ok()?.modified().ok()?.elapsed().ok());
        if here.join("money.exe").exists() {
            let ok = kept.is_some_and(|t| t < Duration::from_secs(300));
            let l = format!("money ดึงอัตราจริงจากเว็บ Frankfurter: {}", if ok { "ได้" } else { "ไม่ได้ (เครื่องนี้อาจไม่ได้ต่อเน็ต หรือเว็บไม่ตอบ)" });
            println!("{l}");
            let _ = writeln!(out, "\n{l}\n");
        }
        out + sys::LEGEND + "\nCPU ms/s = เวลาที่ใช้หนึ่งคอร์ใน 1 วินาที แอปที่ไม่มีอะไรขยับต้องเป็น 0 ส่วน weather มีภาพเคลื่อนไหวตลอด\n"
    }
}
