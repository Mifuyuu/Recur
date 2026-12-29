//! `recur dev`, tried on a copy of the app in `live`: how long from saving a file to seeing it.
use super::mem;
use super::Check;
use recur_installer::win;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread::sleep;
use std::time::{Duration, Instant};

const TIMES: usize = 20;

pub fn check(c: &mut Check, from: &Path) {
    let (recur, app) = (from.join("recur.exe"), from.join("my-app"));
    if !recur.exists() || !app.exists() {
        return c.is("มีไฟล์ในโฟลเดอร์ live", false, "แตกไฟล์ zip ทั้งหมดก่อน แล้วเปิดใหม่");
    }
    let to = std::env::temp_dir().join(format!("recur-live-check-{}", std::process::id()));
    let copied = (|| {
        std::fs::create_dir_all(to.join("src"))?;
        std::fs::copy(app.join("recur.json"), to.join("recur.json"))?;
        for f in std::fs::read_dir(app.join("src"))?.flatten() {
            std::fs::copy(f.path(), to.join("src").join(f.file_name()))?;
        }
        std::io::Result::Ok(())
    })();
    if let Err(e) = copied {
        return c.is("คัดลอกแอปมาลองแก้", false, e);
    }
    let mut child = match Command::new(&recur).arg("dev").arg(&to).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() {
        Ok(c) => c,
        Err(e) => return c.is("เปิด recur.exe", false, e),
    };
    let said = Arc::new(Mutex::new(Vec::<String>::new()));
    let (out, s) = (child.stdout.take().unwrap(), said.clone());
    std::thread::spawn(move || BufReader::new(out).lines().map_while(Result::ok).for_each(|l| s.lock().unwrap().push(l)));
    let lines = || said.lock().unwrap().clone();
    let wait = |ready: &dyn Fn() -> bool, long: u64| {
        let until = Instant::now() + Duration::from_secs(long);
        while !ready() && Instant::now() < until {
            sleep(Duration::from_millis(5));
        }
        ready()
    };
    let opened = wait(&|| !win::windows(&[child.id()]).is_empty(), 20);
    c.is("recur dev เปิดแอปจากซอร์สโดยไม่ต้องมี Rust", opened, "ไม่มีหน้าต่าง");
    sleep(Duration::from_millis(800));
    let ram = mem::read(child.id());

    let save = |file: &str, starts: &str, change: &dyn Fn(&str, usize) -> String| -> Vec<u32> {
        let path = to.join("src").join(file);
        let Ok(old) = std::fs::read_to_string(&path) else { return Vec::new() };
        let mut took = Vec::new();
        for i in 0..TIMES {
            let before = lines().len();
            let _ = std::fs::write(&path, change(&old, i));
            // The line says how long ago the file was saved when the new picture was on the screen.
            wait(&|| lines().len() > before, 5);
            let l = lines().get(before).cloned().unwrap_or_default();
            if l.starts_with(starts) {
                took.extend(l.split("on screen ").nth(1).and_then(|r| r.split(' ').next()?.parse::<u32>().ok()));
            }
            // Not in step with the program's own rhythm.
            sleep(Duration::from_millis(60 + (i as u64 * 37) % 50));
        }
        took.sort();
        took
    };
    let css = save("app.css", "CSS", &|old, i| format!("{old}\n.title {{ letter-spacing: {}px; }}\n", (i + 1) as f32 / 10.0));
    let code = save("App.tsx", "Code", &|old, i| old.replace("เริ่มใหม่", &format!("เริ่มใหม่ {}", i + 1)));
    for (name, t) in [(" CSS ", &css), ("โค้ด", &code)] {
        c.is(&format!("แก้{name}แล้วแอปที่เปิดอยู่เปลี่ยนตาม"), t.len() == TIMES, format!("{} จาก {TIMES} ครั้ง: {:?}", t.len(), lines().last()));
        if !t.is_empty() {
            c.note(&format!("        จากบันทึกไฟล์จนเห็นผล ({}, {} ครั้ง): ปกติ {} ms เร็วสุด {} ช้าสุด {}", name.trim(), t.len(), t[t.len() / 2], t[0], t[t.len() - 1]));
        }
    }
    if let Some(v) = ram.filter(|v| v[0] > 0.0) {
        c.note(&format!("        แรมของ recur dev ตอนเปิดแล้ว: {:.1} MB (Private WS) เฉพาะตอนพัฒนา", v[0]));
    }
    win::ask_to_close(&[child.id()], &mut Vec::new());
    let closed = {
        let until = Instant::now() + Duration::from_secs(8);
        while matches!(child.try_wait(), Ok(None)) && Instant::now() < until {
            sleep(Duration::from_millis(50));
        }
        !matches!(child.try_wait(), Ok(None))
    };
    c.is("ปิดหน้าต่างแล้ว recur dev จบเอง", closed, "");
    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&to);
}
