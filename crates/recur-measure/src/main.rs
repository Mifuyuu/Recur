//! Opens apps and reports how much memory they use, on Linux and Windows.
//!
//! Double-click it on Windows: it measures every other .exe in its folder, waits while you try each
//! app, and writes `results.txt`.
use std::fmt::Write as _;
use std::io::{BufRead, Write as _};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

#[path = "mem.rs"]
mod mem;
use mem::{sys, Reading};

struct Run {
    name: String,
    idle: Reading,
    used: Reading,
    notes: Vec<String>,
}

fn start(path: &PathBuf, extra: &[String]) -> std::io::Result<Child> {
    Command::new(path).args(extra).env("RECUR_TRACE", "1").stdout(Stdio::null()).stderr(Stdio::piped()).spawn()
}

fn main() {
    sys::prepare();
    let mut interactive = cfg!(windows);
    let mut seconds = 3.0;
    let mut apps: Vec<PathBuf> = Vec::new();
    let mut extra: Vec<String> = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--wait" => seconds = args.next().and_then(|s| s.parse().ok()).unwrap_or(seconds),
            "--auto" => interactive = false,
            "--interactive" => interactive = true,
            "--" => extra = args.by_ref().collect(),
            _ => apps.push(a.into()),
        }
    }
    let me = std::env::current_exe().unwrap_or_default();
    let here = me.parent().map(PathBuf::from).unwrap_or_default();
    if apps.is_empty() {
        apps = std::fs::read_dir(&here).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().map_or(false, |x| x == "exe") && *p != me && !p.file_name().map_or(false, |n| n.to_string_lossy().starts_with("recur-"))).collect();
        apps.sort();
    }
    if apps.is_empty() {
        println!("ใช้แบบนี้: recur-measure [--auto|--interactive] [--wait วินาที] แอป1 แอป2 ... [-- ค่าที่ส่งให้แอป]");
        return;
    }

    let mut runs = Vec::new();
    for app in &apps {
        let name = app.file_stem().unwrap_or_default().to_string_lossy().to_string();
        println!("\nกำลังเปิด {name} ...");
        let mut child = match start(app, &extra) {
            Ok(c) => c,
            Err(e) => {
                println!("เปิดไม่ได้: {e}");
                continue;
            }
        };
        // Read what the app says all along: a full pipe would make it stand still.
        let log = child.stderr.take().map(|e| {
            std::thread::spawn(move || std::io::BufReader::new(e).lines().map_while(Result::ok).filter(|l| ["gpu =", "first frame", "cannot"].iter().any(|k| l.contains(k))).collect::<Vec<_>>())
        });
        std::thread::sleep(Duration::from_secs_f64(seconds));
        let idle = mem::read(child.id());
        show("เปิดเฉย ๆ", &idle);
        let mut used = None;
        if interactive {
            println!("ลองใช้ {name} สักพัก (กด พิมพ์ เลื่อน) แล้วกลับมากด Enter ตรงนี้ (ยังไม่ต้องปิดแอป)");
            let _ = std::io::stdout().flush();
            let _ = std::io::stdin().lock().read_line(&mut String::new());
            used = mem::read(child.id());
            show("หลังใช้งาน", &used);
        }
        let _ = child.kill();
        let _ = child.wait();
        let log = log.and_then(|t| t.join().ok()).unwrap_or_default();
        let notes = log.iter().map(|l| l.trim_start_matches("recur: ").to_string()).collect();
        runs.push(Run { name, idle, used, notes });
    }

    let mut out = format!("ผลวัดแรมของ Recur (หน่วย MB)\nเครื่อง: {}\n\n", sys::system());
    let _ = writeln!(out, "{:<16}{:<8}{:>12}{:>13}{:>10}", "app", "when", sys::COLUMNS[0], sys::COLUMNS[1], sys::COLUMNS[2]);
    for r in &runs {
        for (when, m) in [("idle", &r.idle), ("used", &r.used)] {
            if let Some(v) = m {
                let n = |v: f64| if v > 0.0 { format!("{v:.1}") } else { "-".into() };
                let _ = writeln!(out, "{:<16}{:<8}{:>12}{:>13}{:>10}", r.name, when, n(v[0]), n(v[1]), n(v[2]));
            }
        }
        if r.idle.is_none() {
            let _ = writeln!(out, "{:<16}อ่านค่าไม่ได้ แอปอาจปิดไปก่อน", r.name);
        }
        for n in &r.notes {
            let _ = writeln!(out, "    {n}");
        }
    }
    let _ = write!(out, "\nidle = เปิดเฉย ๆ {seconds} วินาที, used = หลังลองใช้\n{}\n", sys::LEGEND);
    println!("\n{out}");
    if interactive {
        let file = here.join("results.txt");
        // The mark at the start makes old versions of Notepad read Thai correctly.
        match std::fs::write(&file, format!("\u{feff}{}", out.replace('\n', "\r\n"))) {
            Ok(()) => println!("บันทึกไว้ที่ {}", file.display()),
            Err(e) => println!("บันทึกไฟล์ไม่ได้: {e}"),
        }
        println!("กด Enter เพื่อปิด");
        let _ = std::io::stdin().lock().read_line(&mut String::new());
    }
}

fn show(when: &str, r: &Reading) {
    match r {
        Some(v) if v[0] == 0.0 => println!("  {when}: {} {:.1} MB", sys::COLUMNS[1], v[1]),
        Some(v) => println!("  {when}: {} {:.1} MB", sys::COLUMNS[0], v[0]),
        None => println!("  {when}: อ่านค่าไม่ได้ แอปอาจปิดไปแล้ว"),
    }
}
