//! An app that updates itself, tried with a server on this computer that first gives it files of every
//! bad kind, and a good one at the end.
use super::serve::{start, Say};
use super::Check;
use recur_installer::win::{self, Registry};
use recur_installer::code;
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
use std::sync::Arc;
use std::thread::sleep;
use std::time::{Duration, Instant};

const PORTS: [u16; 2] = [47836, 47837];
const ID: &str = "recur-update-check";
const EXE: &str = "self.exe";

/// What the server gives in each round: which description, what is wrong with it, and what the app has to
/// say about it.
const ROUNDS: [(&str, &str, &str, &str); 11] = [
    ("stranger", "", "bad_signature", "เซ็นด้วยกุญแจของคนอื่น: ไม่ติดตั้ง"),
    ("good", "changed", "bad_signature", "ข้อความในไฟล์อัปเดตถูกแก้: ไม่ติดตั้ง"),
    ("other", "", "bad_update", "ไฟล์อัปเดตของแอปอื่น: ไม่ติดตั้ง"),
    ("older", "", "no_update", "รุ่นเก่ากว่าที่ใช้อยู่: ไม่ติดตั้ง"),
    ("good", "elsewhere", "redirected", "เซิร์ฟเวอร์ส่งต่อไปที่ที่ไม่ได้ประกาศ: ไม่ไปตาม"),
    ("good", "damaged", "bad_update", "ตัวติดตั้งเสียหนึ่งไบต์: ไม่ติดตั้ง"),
    ("good", "swapped", "bad_update", "ตัวติดตั้งถูกเปลี่ยนเป็นโปรแกรมอื่น: ไม่ติดตั้ง"),
    ("good", "longer", "bad_update", "ตัวติดตั้งยาวเกินที่บอกไว้: ไม่ติดตั้ง"),
    ("good", "cut", "", "สายหลุดตอนโหลดไปครึ่งเดียว: ไม่ติดตั้ง"),
    ("good", "missing", "http", "ไม่มีตัวติดตั้งที่เซิร์ฟเวอร์: บอกแอป"),
    ("mixed", "", "install_failed", "ตัวติดตั้งข้างในเป็นรุ่นเดิม: ไม่ทำอะไร แอปเดิมยังเปิดอยู่"),
];

pub fn check(c: &mut Check, from: &Path) {
    let from = from.join("update");
    let read = |n: &str| std::fs::read(from.join(n)).unwrap_or_default();
    let (one, two) = (read("self-1.0.0-setup.exe"), read("self-1.1.0-setup.exe"));
    let texts: Vec<(&str, Vec<u8>)> = ["good", "older", "stranger", "other", "mixed"].map(|n| (n, read(&format!("{n}.txt")))).into();
    if one.is_empty() || two.is_empty() || texts.iter().any(|t| t.1.is_empty()) {
        return c.is("มีไฟล์ในโฟลเดอร์ check\\update", false, "แตกไฟล์ zip ทั้งหมดก่อน แล้วเปิดใหม่");
    }
    let (Ok(local), Ok(programs)) = (win::folder(&win::LOCAL_APP_DATA), win::folder(&win::PROGRAMS)) else { return };
    let (folder, data) = (local.join("Programs").join(ID), local.join(ID));
    let (exe, uninstaller, link) = (folder.join(EXE), folder.join(recur_installer::UNINSTALLER), programs.join("ทดสอบอัปเดตตัวเอง Recur.lnk"));
    if Registry::of(ID).exists() {
        let _ = c.run(&uninstaller, &["--close-app", "--delete-data"]);
    }
    let _ = recur_installer::place::delete_data(&data);

    // How many descriptions were asked for. The first one is for `checkUpdate`, the rest for each round.
    let (asked, wrong) = (Arc::new(AtomicU32::new(0)), Arc::new(AtomicU32::new(0)));
    let (a, w) = (asked.clone(), wrong.clone());
    let round = move |n: u32| (n as usize).checked_sub(2).and_then(|i| ROUNDS.get(i).copied()).unwrap_or(("good", "", "", ""));
    let (old, new) = (one.clone(), two);
    let served = start(PORTS[0], move |path| {
        if path == "/update.txt" {
            let (text, fault, ..) = round(a.fetch_add(1, SeqCst) + 1);
            let mut t = texts.iter().find(|t| t.0 == text).unwrap().1.clone();
            match fault {
                "changed" => t = String::from_utf8_lossy(&t).replace("\"1.1.0\"", "\"9.1.0\"").into_bytes(),
                "elsewhere" => return Say::moved(format!("http://127.0.0.1:{}/update.txt", PORTS[1])),
                _ => {}
            }
            return Say::ok(t);
        }
        let mut b = if path.contains("1.0.0") { old.clone() } else { new.clone() };
        match round(a.load(SeqCst)).1 {
            "damaged" => {
                let at = b.len() / 2;
                b[at] ^= 1
            }
            // As long as the right one, so that only what is inside tells.
            "swapped" => {
                b = old.clone();
                b.resize(new.len(), 0)
            }
            "longer" => b.push(0),
            "cut" => return Say { cut: Some(b.len() / 2), ..Say::ok(b) },
            "missing" => return Say::no(),
            _ => {}
        }
        Say::ok(b)
    })
    .and_then(|_| start(PORTS[1], move |_| {
        w.fetch_add(1, SeqCst);
        Say::no()
    }));
    if let Err(e) = served {
        return c.is("เปิดเซิร์ฟเวอร์จำลอง", false, e);
    }

    if !c.ends("ติดตั้งแอปทดสอบรุ่น 1.0.0", &from.join("self-1.0.0-setup.exe"), &[], code::DONE) {
        return;
    }
    let before = std::fs::read(&exe).unwrap_or_default();
    let mut child = match std::process::Command::new(&exe).current_dir(&folder).spawn() {
        Ok(c) => c,
        Err(e) => return c.is("เปิดแอปทดสอบ", false, e),
    };
    let saved = || -> String { std::fs::read_to_string(data.join("files/result.json")).unwrap_or_default().split_whitespace().collect() };
    let version = || Registry::of(ID).text("DisplayVersion").unwrap_or_default();
    let until = Instant::now() + Duration::from_secs(90);
    let mut found = String::new();
    // The new version writes this once it has looked for updates itself.
    while Instant::now() < until && !(saved().contains("\"opens\":2") && !saved().contains("\"found\":\"true")) {
        sleep(Duration::from_millis(100));
        if found.is_empty() {
            found = saved().split("\"found\":\"").nth(1).and_then(|r| r.split('"').next()).unwrap_or("").into();
        }
        // While it still refuses, the program on the disk has to be the old one.
        if (asked.load(SeqCst) as usize) <= ROUNDS.len() + 1 && std::fs::read(&exe).is_ok_and(|b| b != before) {
            c.is("ระหว่างที่ยังไม่มีไฟล์ดี แอปไม่เปลี่ยน", false, format!("รอบที่ {}", asked.load(SeqCst)));
            break;
        }
    }
    let text = saved();
    let tries: Vec<&str> = text.split("\"tries\":[").nth(1).and_then(|t| t.split(']').next()).unwrap_or("").split(',').map(|t| t.trim_matches('"')).collect();
    c.is("แอปเห็นว่ามีรุ่นใหม่", found.starts_with("true1.1.0"), &found);
    for (i, (_, fault, want, what)) in ROUNDS.iter().enumerate() {
        let got = tries.get(i).copied().unwrap_or("");
        // A line that breaks may be noticed in more than one way.
        let ok = if *fault == "cut" { !got.is_empty() } else { got == *want };
        c.is(what, ok, format!("ได้ \"{got}\" ควรเป็น \"{want}\""));
    }
    let wrong = wrong.load(SeqCst);
    c.is("ไม่มีคำขอหลุดไปที่ที่ไม่ได้ประกาศ", wrong == 0 && !text.is_empty(), format!("{wrong} ครั้ง"));
    let old_gone = !matches!(child.try_wait(), Ok(None));
    let pids = win::running(&exe);
    c.is("ไฟล์ดี: แอปปิด ติดตั้งรุ่น 1.1.0 แล้วเปิดใหม่เอง", version() == "1.1.0" && old_gone && !win::windows(&pids).is_empty() && text.contains("\"version\":\"1.1.0\""), format!("รุ่น {} ตัวเก่าปิดแล้ว {old_gone} เปิดอยู่ {} {text}", version(), pids.len()));
    c.is("ข้อมูลที่บันทึกไว้ยังอยู่หลังอัปเดต", text.contains("\"opens\":2") && tries.len() == ROUNDS.len(), &text);
    c.is("รุ่นใหม่บอกว่าไม่มีอะไรใหม่กว่า", text.contains("\"found\":\"false1.1.0"), &text);
    let mut left: Vec<String> = std::fs::read_dir(&folder).into_iter().flatten().flatten().map(|f| f.file_name().to_string_lossy().to_string()).collect();
    left.sort();
    c.is("ไม่มีไฟล์ชั่วคราวค้าง", left == [EXE, recur_installer::UNINSTALLER], format!("{left:?}"));
    let _ = child.kill();
    let _ = child.wait();
    c.ends("ถอนพร้อมลบข้อมูล", &uninstaller, &["--close-app", "--delete-data"], code::DONE);
    c.is("ไม่เหลืออะไรของแอป", !folder.exists() && !data.exists() && !link.exists() && !Registry::of(ID).exists(), format!("โฟลเดอร์ {}, ข้อมูล {}, ทางลัด {}, รายการ {}", folder.exists(), data.exists(), link.exists(), Registry::of(ID).exists()));
}

/// Gives out the files of a folder, for trying an update by hand.
pub fn serve(from: &Path, port: u16) -> std::io::Result<()> {
    let from = from.to_path_buf();
    start(port, move |path| {
        let name = path.trim_start_matches('/');
        let ok = !name.is_empty() && !name.contains(['/', '\\', ':']) && !name.contains("..");
        println!("แอปขอ {path}");
        match std::fs::read(from.join(name)) {
            Ok(b) if ok => Say::ok(b),
            _ => Say::no(),
        }
    })
}
