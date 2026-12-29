//! Opens the same app made with Recur and made with Tauri, does the same work in both with a real
//! mouse, and writes down what each one used. Windows only, because Tauri uses WebView2 there.
//!
//! Double-click it and leave the mouse alone until it says that it is done.
#[path = "../mem.rs"]
mod mem;

#[cfg(not(windows))]
fn main() {
    println!("recur-compare ใช้ได้เฉพาะบน Windows เพราะต้องวัด WebView2 จริง");
    let _ = (mem::read(std::process::id()), mem::sys::system(), mem::sys::prepare);
}

#[cfg(windows)]
fn main() {
    run::main()
}

#[cfg(windows)]
mod run {
    use super::mem::{self, sys};
    use super::win::{self, Window};
    use std::fmt::Write as _;
    use std::io::{BufRead, Write as _};
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command, Stdio};
    use std::thread::sleep;
    use std::time::{Duration, Instant};

    /// One thing to do. Places are in CSS pixels, so they are the same in both programs.
    enum Do {
        /// Clicks some times, with a pause in milliseconds after each.
        Click(f32, f32, u32, u64),
        /// Clicks and measures until the picture in a box changes: left, top, right, bottom.
        Watch(f32, f32, u32, [f32; 4]),
        /// Turns the wheel some notches down, or up if negative.
        Wheel(f32, f32, i32),
        /// Moves the mouse through some places, with a pause at each.
        Move(&'static [(f32, f32)], u64),
        Wait(u64),
    }
    struct App {
        name: &'static str,
        what: &'static str,
        work: &'static [Do],
    }
    const APPS: [App; 3] = [
        App {
            name: "counter",
            what: "ตัวนับเลข: กด + 40 ครั้ง กด - 10 ครั้ง",
            work: &[Do::Watch(293.0, 288.0, 40, [150.0, 135.0, 270.0, 207.0]), Do::Click(127.0, 288.0, 10, 60)],
        },
        App {
            name: "list",
            what: "รายการ 1,000 แถว: เพิ่ม 10 งาน เลื่อนไปกลับ ติ๊ก 5 งาน กรองแล้วกลับ",
            work: &[
                Do::Watch(654.0, 52.0, 10, [24.0, 60.0, 210.0, 81.0]),
                Do::Wheel(360.0, 380.0, 60),
                Do::Wheel(360.0, 380.0, -60),
                Do::Click(53.0, 166.0, 1, 150),
                Do::Click(53.0, 214.0, 1, 150),
                Do::Click(53.0, 262.0, 1, 150),
                Do::Click(53.0, 310.0, 1, 150),
                Do::Click(53.0, 358.0, 1, 150),
                Do::Click(245.0, 111.0, 1, 500),
                Do::Click(61.0, 111.0, 1, 500),
            ],
        },
        App {
            name: "board",
            what: "กระดานงาน: ชี้การ์ดไปมาให้ขยับ 24 ครั้ง ย้ายการ์ด 4 ครั้ง (เงาและ transition)",
            work: &[
                Do::Move(&[(200.0, 180.0), (500.0, 180.0), (800.0, 160.0), (500.0, 280.0), (200.0, 280.0), (330.0, 500.0)], 180),
                Do::Move(&[(200.0, 180.0), (500.0, 180.0), (800.0, 160.0), (500.0, 280.0), (200.0, 280.0), (330.0, 500.0)], 180),
                Do::Click(107.0, 197.0, 1, 700),
                Do::Click(107.0, 197.0, 1, 700),
                Do::Move(&[(200.0, 180.0), (500.0, 180.0), (800.0, 160.0), (500.0, 280.0), (200.0, 280.0), (330.0, 500.0)], 180),
                Do::Click(415.0, 197.0, 1, 700),
                Do::Click(415.0, 197.0, 1, 700),
                Do::Move(&[(200.0, 180.0), (500.0, 180.0), (800.0, 160.0), (500.0, 280.0), (200.0, 280.0), (330.0, 500.0)], 180),
                // Until the message at the bottom has gone.
                Do::Wait(2600),
            ],
        },
    ];

    /// What one opening gave.
    #[derive(Clone, Default)]
    struct Got {
        first: f64,
        idle: [f64; 3],
        used: [f64; 3],
        processes: f64,
        idle_cpu: f64,
        work_cpu: f64,
        answers: Vec<f64>,
        trouble: Vec<String>,
        picture: Option<win::Picture>,
    }

    fn cpu(pids: &[u32]) -> f64 {
        pids.iter().filter_map(|p| sys::times(*p)).map(|t| t.1 as f64 / 1e4).sum()
    }
    fn webviews() -> Vec<u32> {
        sys::processes().into_iter().filter(|p| p.2.eq_ignore_ascii_case("msedgewebview2.exe")).map(|p| p.0).collect()
    }
    fn pause(ms: u64) {
        sleep(Duration::from_millis(ms));
    }

    fn end(mut child: Child, w: Option<&Window>) {
        let all = sys::family(child.id());
        if let Some(w) = w {
            w.close();
        }
        let t = Instant::now();
        while t.elapsed().as_secs() < 5 && !matches!(child.try_wait(), Ok(Some(_))) {
            pause(50);
        }
        let _ = child.kill();
        let _ = child.wait();
        // The browser of Tauri ends a little later. The next opening must not meet it.
        while t.elapsed().as_secs() < 10 && all.iter().skip(1).any(|p| sys::processes().iter().any(|q| q.0 == *p)) {
            pause(100);
        }
        pause(300);
    }

    fn open(exe: &Path) -> Result<(Child, Window, f64), String> {
        let t = Instant::now();
        let child = Command::new(exe).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map_err(|e| format!("เปิด {} ไม่ได้: {e}", exe.display()))?;
        let mut seen: Option<Instant> = None;
        loop {
            // A picture has come when the inside of the window is no longer of one colour.
            if let Some(w) = win::window_of(child.id()) {
                if w.picture().is_some_and(|p| p.has_content()) {
                    return Ok((child, w, t.elapsed().as_secs_f64() * 1000.0));
                }
                // Where the system cannot give a window's own picture, look at the screen, but only after
                // the window has faded in: until then the screen shows what is behind it.
                if seen.get_or_insert_with(Instant::now).elapsed().as_millis() > 600 && w.shown().is_some_and(|p| p.has_content()) {
                    return Ok((child, w, f64::NAN));
                }
            }
            if t.elapsed().as_secs() > 30 {
                let had = win::window_of(child.id()).is_some();
                end(child, None);
                return Err(if had { "หน้าต่างเปิดแล้วแต่ไม่มีภาพใน 30 วินาที".into() } else { "ไม่มีหน้าต่างใน 30 วินาที (เครื่องนี้มี WebView2 หรือยัง)".into() });
            }
            pause(4);
        }
    }

    fn once(app: &App, exe: &Path, tauri: bool) -> Result<Got, String> {
        let before = webviews();
        let (child, w, first) = open(exe)?;
        let mut g = Got { first, ..Default::default() };
        w.place();
        win::pointer(w.at(3.0, 3.0));
        pause(1000);
        let pids = sys::family(child.id());
        let c0 = cpu(&pids);
        pause(4000);
        let pids = sys::family(child.id());
        g.idle_cpu = (cpu(&pids) - c0) / 4.0;
        g.idle = mem::read(child.id()).unwrap_or_default();
        g.processes = pids.len() as f64;
        let strangers = webviews().into_iter().filter(|p| !before.contains(p) && !pids.contains(p)).count();
        if strangers > 0 && tauri {
            g.trouble.push(format!("มี WebView2 อีก {strangers} โปรเซสที่เกิดพร้อมกันแต่ไม่ได้นับ"));
        }
        let c1 = cpu(&pids);
        let mut touched = false;
        for d in app.work {
            if !w.front() {
                touched = true;
            }
            match *d {
                Do::Click(x, y, n, ms) => {
                    for _ in 0..n {
                        win::click(w.at(x, y));
                        pause(ms);
                    }
                }
                Do::Watch(x, y, n, r) => {
                    let (a, b) = (w.at(r[0], r[1]), w.at(r[2], r[3]));
                    // The first one also brings the pointer there, which changes the button's look.
                    win::pointer(w.at(x, y));
                    pause(300);
                    for _ in 0..n {
                        let was = win::screen(a, b);
                        win::click(w.at(x, y));
                        let t = Instant::now();
                        while win::screen(a, b) == was && t.elapsed().as_millis() < 1000 {}
                        g.answers.push(t.elapsed().as_secs_f64() * 1000.0);
                        pause(60);
                    }
                }
                Do::Wheel(x, y, n) => {
                    win::pointer(w.at(x, y));
                    for _ in 0..n.abs() {
                        win::wheel(-n.signum());
                        pause(16);
                    }
                    pause(400);
                }
                Do::Move(places, ms) => {
                    for (x, y) in places {
                        win::pointer(w.at(*x, *y));
                        pause(ms);
                    }
                }
                Do::Wait(ms) => pause(ms),
            }
        }
        win::pointer(w.at(3.0, 3.0));
        win::let_go();
        if win::touched() || touched {
            g.trouble.push("มีคนขยับเมาส์หรือเปลี่ยนหน้าต่างระหว่างวัด".into());
        }
        let late = g.answers.iter().filter(|a| **a >= 1000.0).count();
        if late > 0 {
            g.trouble.push(format!("กดแล้วไม่เห็นภาพเปลี่ยน {late} ครั้ง"));
        }
        let pids = sys::family(child.id());
        g.work_cpu = cpu(&pids) - c1;
        pause(1500);
        g.used = mem::read(child.id()).unwrap_or_default();
        g.picture = w.picture().filter(|p| p.has_content()).or_else(|| w.shown());
        end(child, Some(&w));
        Ok(g)
    }

    fn time(ms: f64) -> String {
        if ms.is_nan() { "วัดไม่ได้".into() } else { format!("{ms:.0} ms") }
    }
    /// Nothing runs in no memory: a zero means that this system did not tell.
    fn known(mb: f64) -> f64 {
        if mb > 0.0 { mb } else { f64::NAN }
    }
    fn middle(mut v: Vec<f64>) -> f64 {
        v.sort_by(f64::total_cmp);
        if v.is_empty() { f64::NAN } else { v[v.len() / 2] }
    }
    /// Size of a program with the library files that belong to it.
    fn size(exe: &Path, tauri: bool) -> f64 {
        let len = |p: &Path| std::fs::metadata(p).map_or(0, |m| m.len());
        (len(exe) + if tauri { len(&exe.with_file_name("WebView2Loader.dll")) } else { 0 }) as f64 / 1048576.0
    }

    pub fn main() {
        sys::prepare();
        win::prepare();
        let args: Vec<String> = std::env::args().skip(1).collect();
        let rounds = if args.iter().any(|a| a == "--quick") { 1 } else { 3 };
        let ask = !args.iter().any(|a| a == "--auto");
        let me = std::env::current_exe().unwrap_or_default();
        let here = me.parent().map(PathBuf::from).unwrap_or_default();
        println!("เทียบ Recur กับ Tauri ด้วยหน้าจอเดียวกันและงานเดียวกัน\n");
        println!("ใช้เวลาราว {} นาที ระหว่างนี้โปรแกรมจะขยับเมาส์เอง", if rounds == 1 { 2 } else { 5 });
        println!("อย่าขยับเมาส์ อย่ากดคีย์บอร์ด และปิดโปรแกรมอื่นที่ไม่ใช้ก่อน");
        if ask {
            println!("\nพร้อมแล้วกด Enter");
            let _ = std::io::stdout().flush();
            let _ = std::io::stdin().lock().read_line(&mut String::new());
        }
        let pictures = here.join("pictures");
        let _ = std::fs::create_dir_all(&pictures);
        let mut table = String::new();
        let mut raw = String::from("app,kind,round,first_ms,idle_private_mb,idle_ws_mb,idle_commit_mb,used_private_mb,used_ws_mb,used_commit_mb,processes,idle_cpu_ms_per_s,work_cpu_ms,answer_median_ms\r\n");
        let mut notes = Vec::new();
        for app in &APPS {
            let both = [("Recur", here.join("..").join(format!("{}.exe", app.name)), false), ("Tauri", here.join(format!("tauri-{}.exe", app.name)), true)];
            let mut all: [Vec<Got>; 2] = Default::default();
            println!("\n{}", app.what);
            // The very first opening fills caches of the system, so it does not count.
            for (kind, exe, _) in &both {
                match open(exe) {
                    Ok((c, w, ms)) => {
                        println!("  อุ่นเครื่อง {kind}: ภาพแรก {}", time(ms));
                        pause(1000);
                        end(c, Some(&w));
                    }
                    Err(e) => {
                        println!("  {kind}: {e}");
                        notes.push(format!("{} ({kind}): {e}", app.name));
                    }
                }
            }
            for round in 0..rounds {
                // Take turns at going first.
                for k in if round % 2 == 0 { [0, 1] } else { [1, 0] } {
                    let (kind, exe, tauri) = &both[k];
                    match once(app, exe, *tauri) {
                        Ok(g) => {
                            println!("  รอบ {} {kind}: แรม {:.1} แล้ว {:.1} MB, ภาพแรก {}", round + 1, g.idle[0], g.used[0], time(g.first));
                            let _ = write!(raw, "{},{kind},{},{:.1},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{},{:.2},{:.1},{:.1}\r\n", app.name, round + 1, g.first, g.idle[0], g.idle[1], g.idle[2], g.used[0], g.used[1], g.used[2], g.processes, g.idle_cpu, g.work_cpu, middle(g.answers.clone()));
                            g.trouble.iter().for_each(|t| notes.push(format!("{} ({kind}) รอบ {}: {t}", app.name, round + 1)));
                            all[k].push(g);
                        }
                        Err(e) => {
                            println!("  รอบ {} {kind}: {e}", round + 1);
                            notes.push(format!("{} ({kind}) รอบ {}: {e}", app.name, round + 1));
                        }
                    }
                }
            }
            let _ = writeln!(table, "{}", app.what);
            let _ = writeln!(table, "  {:<34}{:>10}{:>10}", "", "Recur", "Tauri");
            let mut line = |what: &str, digits: usize, f: &dyn Fn(&Got) -> f64| {
                let v = all.each_ref().map(|a| middle(a.iter().map(f).filter(|v| !v.is_nan()).collect()));
                if v.iter().any(|v| !v.is_nan()) || what.starts_with("แรม") {
                    // Thai vowels above and below take no room of their own.
                    let marks = what.chars().filter(|c| matches!(*c as u32, 0xe31 | 0xe34..=0xe3a | 0xe47..=0xe4e)).count();
                    let n = |v: f64| if v.is_nan() { "ไม่รู้".into() } else { format!("{v:.digits$}") };
                    let _ = writeln!(table, "  {what:<w$}{:>10}{:>10}", n(v[0]), n(v[1]), w = 34 + marks);
                }
            };
            line("แรมเปิดเฉย ๆ (MB)", 1, &|g| known(g.idle[0]));
            line("แรมหลังทำงาน (MB)", 1, &|g| known(g.used[0]));
            line("จำนวนโปรเซส", 0, &|g| g.processes);
            line("เห็นภาพแรก (ms)", 0, &|g| g.first);
            line("กดแล้วภาพเปลี่ยน ค่ากลาง (ms)", 0, &|g| middle(g.answers.clone()));
            line("เวลา CPU ตอนทำงาน (ms)", 0, &|g| g.work_cpu);
            line("CPU ตอนเปิดทิ้งไว้ (ms ต่อวินาที)", 1, &|g| g.idle_cpu);
            line("ขนาดโปรแกรม (MB)", 1, &|_| 0.0);
            // The size does not depend on the round.
            if let Some(i) = table.rfind("  ขนาดโปรแกรม") {
                table.truncate(i);
            }
            let _ = writeln!(table, "  {:<37}{:>10.1}{:>10.1}", "ขนาดโปรแกรม (MB)", size(&both[0].1, false), size(&both[1].1, true));
            let last = all.each_ref().map(|a| a.last().and_then(|g| g.picture.as_ref()));
            for (p, (kind, ..)) in last.iter().zip(&both) {
                if let Some(p) = p {
                    let _ = std::fs::write(pictures.join(format!("{}-{}.bmp", app.name, kind.to_lowercase())), p.bmp());
                }
            }
            if let [Some(a), Some(b)] = last {
                match a.differs(b) {
                    Some(d) => {
                        let _ = writeln!(table, "  ภาพตอนจบต่างกัน {:.1}% ของจุดบนจอ", d * 100.0);
                    }
                    None => notes.push(format!("{}: หน้าต่างสองฝั่งขนาดไม่เท่ากัน", app.name)),
                }
            }
            table.push('\n');
        }

        let mut out = format!("ผลเทียบ Recur กับ Tauri\nเครื่อง: {}\nวัด {rounds} รอบ ใช้ค่ากลาง\n\n{table}", sys::system());
        out += "แรม = Private Working Set รวมทุกโปรเซสที่โปรแกรมเปิด (ฝั่ง Tauri รวม msedgewebview2.exe)\nตัวเลขเดียวกับช่อง Memory ใน Task Manager\nขนาดโปรแกรมของ Tauri ไม่รวม WebView2 ที่มากับ Windows\nภาพตอนจบอยู่ในโฟลเดอร์ pictures ตัวเลขทุกรอบอยู่ใน results-compare.csv\n";
        if !notes.is_empty() {
            out += "\nข้อควรรู้ของรอบนี้\n";
            notes.iter().for_each(|n| out += &format!("- {n}\n"));
        }
        println!("\n{out}");
        let file = here.join("results-compare.txt");
        let ok = std::fs::write(&file, format!("\u{feff}{}", out.replace('\n', "\r\n"))).and_then(|_| std::fs::write(here.join("results-compare.csv"), raw));
        match ok {
            Ok(()) => println!("เสร็จแล้ว บันทึกไว้ที่ {}", file.display()),
            Err(e) => println!("บันทึกไฟล์ไม่ได้: {e}"),
        }
        if ask {
            println!("กด Enter เพื่อปิด");
            let _ = std::io::stdin().lock().read_line(&mut String::new());
        }
    }
}

#[cfg(windows)]
mod win {
    //! Windows, the mouse and the screen, through Win32.
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
    use std::sync::Mutex;
    type Handle = *mut c_void;

    #[repr(C)]
    #[derive(Clone, Copy, Default, PartialEq, Debug)]
    pub struct Point {
        x: i32,
        y: i32,
    }
    #[repr(C)]
    #[derive(Default)]
    struct Rect {
        l: i32,
        t: i32,
        r: i32,
        b: i32,
    }
    #[repr(C)]
    struct Mouse {
        kind: u32,
        /// The rest begins at a multiple of 8.
        gap: u32,
        dx: i32,
        dy: i32,
        data: i32,
        flags: u32,
        time: u32,
        extra: usize,
    }
    #[repr(C)]
    struct BitmapHeader {
        size: u32,
        w: i32,
        h: i32,
        planes: u16,
        bits: u16,
        rest: [u32; 6],
    }
    /// Which window to look for, and where it is once found.
    #[repr(C)]
    struct Search {
        pid: u32,
        found: Handle,
    }
    #[link(name = "user32")]
    extern "system" {
        fn EnumWindows(f: extern "system" fn(Handle, *mut Search) -> i32, p: *mut Search) -> i32;
        fn GetWindowThreadProcessId(w: Handle, pid: *mut u32) -> u32;
        fn IsWindowVisible(w: Handle) -> i32;
        fn GetWindow(w: Handle, what: u32) -> Handle;
        fn GetClientRect(w: Handle, r: *mut Rect) -> i32;
        fn ClientToScreen(w: Handle, p: *mut Point) -> i32;
        fn GetDpiForWindow(w: Handle) -> u32;
        fn SetWindowPos(w: Handle, after: Handle, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
        fn SetForegroundWindow(w: Handle) -> i32;
        fn GetForegroundWindow() -> Handle;
        fn PostMessageW(w: Handle, m: u32, a: usize, b: isize) -> i32;
        fn PrintWindow(w: Handle, dc: Handle, flags: u32) -> i32;
        fn GetDC(w: Handle) -> Handle;
        fn ReleaseDC(w: Handle, dc: Handle) -> i32;
        fn SetCursorPos(x: i32, y: i32) -> i32;
        fn GetCursorPos(p: *mut Point) -> i32;
        fn SendInput(n: u32, i: *const Mouse, size: i32) -> u32;
        fn SetProcessDpiAwarenessContext(c: isize) -> i32;
    }
    #[link(name = "gdi32")]
    extern "system" {
        fn CreateCompatibleDC(dc: Handle) -> Handle;
        fn CreateDIBSection(dc: Handle, h: *const BitmapHeader, usage: u32, bits: *mut *mut u32, section: Handle, at: u32) -> Handle;
        fn SelectObject(dc: Handle, o: Handle) -> Handle;
        fn BitBlt(to: Handle, x: i32, y: i32, w: i32, h: i32, from: Handle, fx: i32, fy: i32, how: u32) -> i32;
        fn DeleteObject(o: Handle) -> i32;
        fn DeleteDC(dc: Handle) -> i32;
        fn GdiFlush() -> i32;
    }

    pub fn prepare() {
        // SAFETY: only says that we count in real pixels.
        unsafe { SetProcessDpiAwarenessContext(-4) };
    }

    #[derive(Clone, PartialEq)]
    pub struct Picture {
        w: i32,
        h: i32,
        px: Vec<u32>,
    }
    fn draw(w: i32, h: i32, f: impl FnOnce(Handle) -> bool) -> Option<Picture> {
        if w <= 0 || h <= 0 {
            return None;
        }
        // SAFETY: the bitmap lives until its pixels have been copied, and everything made is given back.
        unsafe {
            let dc = CreateCompatibleDC(std::ptr::null_mut());
            let head = BitmapHeader { size: 40, w, h: -h, planes: 1, bits: 32, rest: [0; 6] };
            let mut bits = std::ptr::null_mut();
            let bmp = CreateDIBSection(dc, &head, 0, &mut bits, std::ptr::null_mut(), 0);
            if bmp.is_null() {
                DeleteDC(dc);
                return None;
            }
            let old = SelectObject(dc, bmp);
            let ok = f(dc);
            GdiFlush();
            let px = std::slice::from_raw_parts(bits, (w * h) as usize).iter().map(|p| p & 0xffffff).collect();
            SelectObject(dc, old);
            DeleteObject(bmp);
            DeleteDC(dc);
            ok.then_some(Picture { w, h, px })
        }
    }
    /// What the screen shows between two places.
    pub fn screen(a: Point, b: Point) -> Option<Picture> {
        draw(b.x - a.x, b.y - a.y, |dc| unsafe {
            let s = GetDC(std::ptr::null_mut());
            let ok = BitBlt(dc, 0, 0, b.x - a.x, b.y - a.y, s, a.x, a.y, 0x00CC0020) != 0;
            ReleaseDC(std::ptr::null_mut(), s);
            ok
        })
    }
    impl Picture {
        /// More than an empty page of one colour.
        pub fn has_content(&self) -> bool {
            let first = self.px[(self.w * (self.h - 3) + 2).max(0) as usize % self.px.len()];
            self.px.iter().filter(|p| **p != first).count() * 300 > self.px.len()
        }
        /// Share of pixels that look clearly different.
        pub fn differs(&self, o: &Picture) -> Option<f64> {
            if (self.w, self.h) != (o.w, o.h) {
                return None;
            }
            let far = |a: u32, b: u32| (0..3).any(|i| ((a >> (8 * i) & 255) as i32 - (b >> (8 * i) & 255) as i32).abs() > 48);
            Some(self.px.iter().zip(&o.px).filter(|(a, b)| far(**a, **b)).count() as f64 / self.px.len() as f64)
        }
        pub fn bmp(&self) -> Vec<u8> {
            let size = self.px.len() * 4;
            let mut b = b"BM".to_vec();
            for n in [54 + size as u32, 0, 54, 40, self.w as u32, (-self.h) as u32, 1 | 32 << 16, 0, size as u32, 0, 0, 0, 0] {
                b.extend(n.to_le_bytes());
            }
            self.px.iter().for_each(|p| b.extend(p.to_le_bytes()));
            b
        }
    }

    pub struct Window(Handle);
    /// The main window of a process that can be seen.
    pub fn window_of(pid: u32) -> Option<Window> {
        extern "system" fn each(w: Handle, p: *mut Search) -> i32 {
            let mut pid = 0;
            // SAFETY: `p` is the pair below, which lives until the call has returned.
            unsafe {
                GetWindowThreadProcessId(w, &mut pid);
                let mut r = Rect::default();
                GetClientRect(w, &mut r);
                if pid == (*p).pid && IsWindowVisible(w) != 0 && GetWindow(w, 4).is_null() && r.r > 200 && r.b > 200 {
                    (*p).found = w;
                    return 0;
                }
            }
            1
        }
        let mut p = Search { pid, found: std::ptr::null_mut() };
        // SAFETY: see above.
        unsafe { EnumWindows(each, &mut p) };
        (!p.found.is_null()).then_some(Window(p.found))
    }
    impl Window {
        fn size(&self) -> (i32, i32) {
            let mut r = Rect::default();
            // SAFETY: fills the four numbers.
            unsafe { GetClientRect(self.0, &mut r) };
            (r.r, r.b)
        }
        /// The window's own picture, whatever lies above it.
        pub fn picture(&self) -> Option<Picture> {
            let (w, h) = self.size();
            // SAFETY: draws into the bitmap that `draw` made. 1 = only the inside, 2 = also what the
            // graphics card drew.
            draw(w, h, |dc| unsafe { PrintWindow(self.0, dc, 3) != 0 })
        }
        /// What the screen shows where the window is.
        pub fn shown(&self) -> Option<Picture> {
            let mut a = Point::default();
            // SAFETY: changes the two numbers.
            unsafe { ClientToScreen(self.0, &mut a) };
            let (w, h) = self.size();
            screen(a, Point { x: a.x + w, y: a.y + h })
        }
        /// Near the corner of the first screen, in front.
        pub fn place(&self) {
            // SAFETY: plain calls with a window's handle.
            unsafe {
                SetWindowPos(self.0, std::ptr::null_mut(), 60, 40, 0, 0, 0x1);
                SetForegroundWindow(self.0);
            }
        }
        /// Whether it still is the one that gets the keyboard.
        pub fn front(&self) -> bool {
            // SAFETY: as above.
            unsafe { GetForegroundWindow() == self.0 || { SetForegroundWindow(self.0); GetForegroundWindow() == self.0 } }
        }
        /// A place inside, given in CSS pixels, on the screen.
        pub fn at(&self, x: f32, y: f32) -> Point {
            // SAFETY: as above.
            unsafe {
                let k = GetDpiForWindow(self.0).max(96) as f32 / 96.0;
                let mut p = Point { x: (x * k) as i32, y: (y * k) as i32 };
                ClientToScreen(self.0, &mut p);
                p
            }
        }
        pub fn close(&self) {
            // SAFETY: WM_CLOSE, like pressing the X.
            unsafe { PostMessageW(self.0, 0x10, 0, 0) };
        }
    }

    /// Where we put the mouse last. If it is somewhere else, somebody else has moved it.
    static LAST: Mutex<Option<Point>> = Mutex::new(None);
    static TOUCHED: AtomicBool = AtomicBool::new(false);
    fn look() {
        let mut now = Point::default();
        // SAFETY: fills two numbers.
        unsafe { GetCursorPos(&mut now) };
        if LAST.lock().unwrap().is_some_and(|l| (l.x - now.x).abs() > 2 || (l.y - now.y).abs() > 2) {
            TOUCHED.store(true, Relaxed);
        }
    }
    /// Whether somebody moved the mouse since the last time we asked.
    pub fn touched() -> bool {
        TOUCHED.swap(false, Relaxed)
    }
    /// Lets people move the mouse again.
    pub fn let_go() {
        *LAST.lock().unwrap() = None;
    }
    pub fn pointer(p: Point) {
        look();
        // SAFETY: moves the mouse. The input makes programs notice that it was a real move.
        unsafe { SetCursorPos(p.x, p.y) };
        send(0x1, 0);
        *LAST.lock().unwrap() = Some(p);
    }
    fn send(flags: u32, data: i32) {
        let m = Mouse { kind: 0, gap: 0, dx: 0, dy: 0, data, flags, time: 0, extra: 0 };
        // SAFETY: one structure of the size that is given.
        unsafe { SendInput(1, &m, std::mem::size_of::<Mouse>() as i32) };
    }
    pub fn click(p: Point) {
        if *LAST.lock().unwrap() != Some(p) {
            pointer(p);
            std::thread::sleep(std::time::Duration::from_millis(30));
        }
        look();
        send(0x2, 0);
        send(0x4, 0);
    }
    pub fn wheel(notches: i32) {
        send(0x800, notches * 120);
    }
}
