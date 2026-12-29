//! Watches the folder of an app and shows every change in its window.
use crate::link::{Build, Builder};
use crate::run::TROUBLE;
use recur_compiler::diag::{Diag, Level};
use recur_runtime::window::{Door, Live};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

/// How often to look for changes. No system service is asked, so this works the same everywhere, also on
/// folders that are shared over a network.
const LOOK: Duration = Duration::from_millis(40);
/// A file counts as written once it has looked the same for this long. Editors empty a file first.
const SETTLE: Duration = Duration::from_millis(12);

type Seen = Vec<(PathBuf, Option<SystemTime>, u64)>;

/// Every file that can matter. What building leaves behind does not.
fn look(dir: &Path, extra: &[PathBuf]) -> Seen {
    fn go(dir: &Path, deep: usize, out: &mut Seen) {
        let Ok(l) = std::fs::read_dir(dir) else { return };
        for e in l.flatten() {
            let n = e.file_name();
            let n = n.to_string_lossy();
            if n.starts_with('.') || n.ends_with('~') || matches!(&*n, "dist" | "node_modules" | "target") {
                continue;
            }
            match e.metadata() {
                Ok(m) if m.is_dir() && deep < 12 => go(&e.path(), deep + 1, out),
                Ok(m) if m.is_file() => out.push((e.path(), m.modified().ok(), m.len())),
                _ => {}
            }
        }
    }
    let mut out = Vec::new();
    go(dir, 0, &mut out);
    for p in extra {
        if let Ok(m) = std::fs::metadata(p) {
            out.push((p.clone(), m.modified().ok(), m.len()));
        }
    }
    out.sort();
    out.dedup();
    out
}
/// When the newest of the changes was saved.
fn saved(old: &Seen, new: &Seen) -> Option<SystemTime> {
    new.iter().filter(|f| !old.contains(f)).filter_map(|f| f.1).max()
}

/// Shows an app and everything that changes in its folder, until its window closes. `print` writes out
/// mistakes and warnings.
pub fn dev(dir: &Path, print: fn(&[Diag], &Path)) -> Result<(), ()> {
    let mut builder = Builder::default();
    builder.apart = true;
    let mut seen = look(dir, &[]);
    let mut first = None;
    // An app that does not compile yet has no window; it opens as soon as it does.
    while first.is_none() {
        match builder.build(dir) {
            Ok(b) => first = Some(b),
            Err(f) => {
                print(&f.diags, dir);
                eprintln!("รอให้แก้ไฟล์ แล้วจะเปิดแอปให้เอง (หยุดด้วย Ctrl+C)");
                seen = changed(dir, &[], &seen, &mut || true).ok_or(())?;
            }
        }
    }
    let b = first.unwrap();
    print(&b.output.warnings, dir);
    b.start();
    println!("เปิดแล้ว แก้ไฟล์ใน {} แล้วบันทึก หน้าต่างจะเปลี่ยนตาม", dir.display());
    println!("Ctrl+Shift+R ในหน้าต่างของแอป = เริ่มแอปใหม่ (state กลับไปที่ค่าเริ่มต้น)");
    let app = b.app;
    let dir = dir.to_path_buf();
    recur_runtime::window::run_live(app, move |door| {
        std::thread::spawn(move || follow(&dir, builder, b, seen, &door, print));
    });
    Ok(())
}

/// Waits for a change that has settled. None once `go_on` says so.
fn changed(dir: &Path, extra: &[PathBuf], seen: &Seen, go_on: &mut dyn FnMut() -> bool) -> Option<Seen> {
    loop {
        std::thread::sleep(LOOK);
        let mut now = look(dir, extra);
        if now == *seen {
            if !go_on() {
                return None;
            }
            continue;
        }
        loop {
            std::thread::sleep(SETTLE);
            let next = look(dir, extra);
            if next == now {
                return Some(now);
            }
            now = next;
        }
    }
}

fn follow(dir: &Path, mut builder: Builder, first: Build, mut seen: Seen, door: &Door, print: fn(&[Diag], &Path)) {
    // Files that the app uses from other folders.
    let mut extra = outside(dir, &first);
    let mut title = first.app.title;
    let mut broken = false;
    // Things may have changed while the window was opening.
    seen.extend(look(dir, &extra));
    seen.sort();
    seen.dedup();
    while let Some(now) = changed(dir, &extra, &seen, &mut || true) {
        let since = saved(&seen, &now);
        seen = now;
        let start = Instant::now();
        let r = builder.build(dir);
        let took = start.elapsed();
        let alive = match r {
            Ok(b) => {
                print(&b.output.warnings, dir);
                extra = outside(dir, &b);
                title = b.app.title;
                let was_broken = std::mem::replace(&mut broken, false);
                door.send(Box::new(move |l| show(l, &b, since, took, was_broken)))
            }
            Err(f) => {
                print(&f.diags, dir);
                broken = true;
                let n = f.diags.iter().filter(|d| d.level == Level::Error).count();
                let mut lines = vec![format!("พบ {n} จุดที่ต้องแก้ หน้าจอนี้ยังเป็นแบบก่อนแก้")];
                for d in f.diags.iter().filter(|d| d.level == Level::Error).take(3) {
                    lines.push(d.short(dir));
                }
                let t = format!("[มี {n} จุดที่ต้องแก้] {title}");
                door.send(Box::new(move |l| {
                    l.session.tell(lines);
                    l.title = Some(t);
                }))
            }
        };
        if !alive {
            return;
        }
    }
}

fn outside(dir: &Path, b: &Build) -> Vec<PathBuf> {
    let full = recur_compiler::full_path(dir).unwrap_or(dir.into());
    b.output.files.iter().filter(|f| !f.starts_with(&full) && !f.starts_with(dir)).cloned().collect()
}

fn show(l: &mut Live, b: &Build, since: Option<SystemTime>, took: Duration, was_broken: bool) {
    TROUBLE.with_borrow_mut(|t| t.clear());
    let what = if b.start_over {
        // Rights, sizes and the like are settled when an app starts.
        b.start();
        l.restart = Some(b.app);
        "recur.json เปลี่ยน เริ่มแอปใหม่"
    } else {
        b.swap(l.session);
        if b.code_changed { "โค้ดเปลี่ยน" } else { "CSS หรือรูปเปลี่ยน" }
    };
    l.session.tell(TROUBLE.with_borrow_mut(std::mem::take));
    if b.start_over || was_broken {
        l.title = Some(b.app.title.into());
    }
    l.shown = Some(Box::new(move || {
        let all = since.and_then(|s| s.elapsed().ok()).map_or(String::new(), |t| format!(" เห็นผลใน {:.0} ms หลังบันทึก", t.as_secs_f64() * 1e3));
        println!("{what}{all} (แปลโค้ด {:.0} ms)", took.as_secs_f64() * 1e3);
    }));
}
