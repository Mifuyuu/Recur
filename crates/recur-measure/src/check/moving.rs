//! What an app costs whose picture moves all the time: the weather app of v0.8 and of v0.9 in turn.
//!
//! Windows counts the time of a program in steps of 15.6 ms, by looking at who is running when its clock
//! ticks. A program that wakes up with that clock and works for less than a millisecond is counted wrongly
//! by a lot, in either direction. The cycles that a program used are counted exactly, so both are shown.
use recur_installer::win;
use std::fmt::Write as _;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread::sleep;
use std::time::{Duration, Instant};

#[repr(C)]
#[derive(Default)]
struct Power { plugged: u8, rest: [u8; 3], left: [u32; 2] }

#[link(name = "kernel32")]
extern "system" {
    fn QueryProcessCycleTime(p: isize, n: *mut u64) -> i32;
    fn QueryThreadCycleTime(t: isize, n: *mut u64) -> i32;
    fn GetCurrentThread() -> isize;
    fn GetProcessTimes(h: *mut std::ffi::c_void, made: *mut u64, gone: *mut u64, kernel: *mut u64, user: *mut u64) -> i32;
    fn GetSystemPowerStatus(p: *mut Power) -> i32;
}
#[link(name = "user32")]
extern "system" {
    fn GetDC(w: isize) -> isize;
    fn ReleaseDC(w: isize, dc: isize) -> i32;
}
#[link(name = "gdi32")]
extern "system" {
    fn GetDeviceCaps(dc: isize, i: i32) -> i32;
}

const LONG: Duration = Duration::from_secs(7);
const ROUNDS: usize = 3;

/// Work that takes the same number of the processor's own steps each time: every one needs the last.
#[inline(never)]
fn steps(n: u64) -> u64 {
    let mut x = std::hint::black_box(1u64);
    for i in 0..n {
        x = std::hint::black_box(x.wrapping_mul(3) ^ i);
    }
    x
}
/// How long that takes in ms if this program does nothing else, and if it works for a moment 60 times a
/// second, as an app with a moving picture does. If the second is much longer, the processor saves power
/// by running slowly, and the same work costs more time.
fn speed() -> (f64, f64) {
    const N: u64 = 200_000;
    let once = || {
        let t = Instant::now();
        steps(N);
        t.elapsed().as_secs_f64() * 1e3
    };
    let middle = |mut v: Vec<f64>| {
        v.sort_by(f64::total_cmp);
        v[v.len() / 2]
    };
    let light = middle((0..120).map(|_| { sleep(Duration::from_millis(16)); once() }).collect());
    let warm = Instant::now();
    while warm.elapsed() < Duration::from_millis(300) {
        once();
    }
    (middle((0..200).map(|_| once()).collect()), light)
}
/// A number for the table. Wine does not count cycles.
fn one(v: f64) -> String {
    if v.is_nan() { "ไม่มี".into() } else { format!("{v:.1}") }
}
/// How many of the cycles that Windows counts there are in a millisecond.
fn cycles_per_ms() -> f64 {
    let count = || {
        let mut n = 0;
        // SAFETY: one number to write to.
        unsafe { QueryThreadCycleTime(GetCurrentThread(), &mut n) };
        n
    };
    // The most of several, because being interrupted only makes it less.
    (0..8)
        .map(|_| {
            let (a, t) = (count(), Instant::now());
            while t.elapsed() < Duration::from_millis(20) {
                std::hint::spin_loop();
            }
            (count() - a) as f64 / (t.elapsed().as_secs_f64() * 1e3)
        })
        .fold(0.0, f64::max)
}

#[derive(Default, Clone, Copy)]
struct Cost {
    /// Per second: ms as Windows counts them, in the kernel and in the program; ms by cycles.
    kernel: f64,
    user: f64,
    exact: f64,
    /// Only if the app says what it does: frames per second, ms per second for drawing and for showing.
    frames: f64,
    drawing: f64,
    showing: f64,
}

fn run(exe: &Path, says: bool, per_ms: f64, size: &mut String) -> Result<Cost, String> {
    use std::os::windows::io::AsRawHandle;
    let mut c = Command::new(exe);
    c.stdout(Stdio::null()).stderr(if says { Stdio::piped() } else { Stdio::null() });
    if says {
        c.env("RECUR_TRACE", "1");
    }
    let mut child = c.spawn().map_err(|e| e.to_string())?;
    let lines = Arc::new(Mutex::new(Vec::<String>::new()));
    if let Some(e) = child.stderr.take() {
        let l = lines.clone();
        std::thread::spawn(move || BufReader::new(e).lines().map_while(Result::ok).for_each(|x| l.lock().unwrap().push(x)));
    }
    // Everything that opening costs is over by then.
    sleep(Duration::from_millis(2500));
    let h = child.as_raw_handle() as isize;
    let used = || {
        let (mut t, mut n) = ([0u64; 4], 0u64);
        let p = t.as_mut_ptr();
        // SAFETY: room for all the numbers, and the program is still ours.
        unsafe {
            GetProcessTimes(h as *mut _, p, p.add(1), p.add(2), p.add(3));
            QueryProcessCycleTime(h, &mut n);
        }
        (t[2], t[3], n)
    };
    let (a, from, start) = (used(), lines.lock().unwrap().len(), Instant::now());
    sleep(LONG);
    let (b, to, long) = (used(), lines.lock().unwrap().len(), start.elapsed().as_secs_f64());
    if let Some(w) = win::windows(&[child.id()]).first() {
        let (w, h) = super::bar::page_size(*w);
        *size = format!("{w}x{h}");
    }
    let gone = !matches!(child.try_wait(), Ok(None));
    win::ask_to_close(&[child.id()], &mut Vec::new());
    let until = Instant::now() + Duration::from_secs(6);
    while matches!(child.try_wait(), Ok(None)) && Instant::now() < until {
        sleep(Duration::from_millis(50));
    }
    let _ = child.kill();
    let _ = child.wait();
    if gone {
        return Err("แอปปิดไปเอง".into());
    }
    let mut cost = Cost { kernel: (b.0 - a.0) as f64 / 1e4 / long, user: (b.1 - a.1) as f64 / 1e4 / long, exact: if per_ms > 0.0 { (b.2 - a.2) as f64 / per_ms / long } else { f64::NAN }, ..Cost::default() };
    for l in &lines.lock().unwrap()[from..to] {
        // "recur: frame 880x620 (only 90x90) in 0.21 ms (0.05 to show), pictures 0 bytes"
        let Some(all) = l.split(" in ").nth(1).filter(|_| l.starts_with("recur: frame")) else { continue };
        let number = |s: &str| s.split(' ').next().and_then(|n| n.parse::<f64>().ok()).unwrap_or(0.0);
        let show = all.split('(').nth(1).map_or(0.0, number);
        cost.frames += 1.0 / long;
        cost.drawing += (number(all) - show) / long;
        cost.showing += show / long;
    }
    Ok(cost)
}

pub fn measure(here: &Path) -> String {
    println!("\nCPU ของแอปที่ขยับตลอด (v0.8 เทียบ v0.9) ราว 80 วินาที");
    let apps = [("v0.8", here.join("check").join("weather-0.8.exe")), ("v0.9", here.join("weather.exe"))];
    if apps.iter().any(|a| !a.1.exists()) {
        return "\nไม่ได้วัด CPU ของแอปที่ขยับตลอด: ไม่มี weather.exe หรือ check\\weather-0.8.exe\n".into();
    }
    let mut out = String::from("\nCPU ของแอปอากาศซึ่งขยับตลอด v0.8 สลับกับ v0.9 หน่วย ms ต่อวินาทีของหนึ่งคอร์\n");
    let mut say = |l: String| {
        println!("{l}");
        let _ = writeln!(out, "{l}");
    };
    let per_ms = cycles_per_ms();
    let (full, light) = speed();
    let mut power = Power::default();
    // SAFETY: the structure has the size that Windows writes, and the screen is given back.
    let (hz, dots) = unsafe {
        GetSystemPowerStatus(&mut power);
        let dc = GetDC(0);
        let v = (GetDeviceCaps(dc, 116), GetDeviceCaps(dc, 118));
        ReleaseDC(0, dc);
        v
    };
    say(format!("จอ {hz} Hz กว้าง {dots} จุด, {}, ความเร็วซีพียู: งานเท่ากันใช้ {full:.3} ms ตอนทำต่อเนื่อง และ {light:.3} ms ตอนทำทีละนิด 60 ครั้งต่อวินาที", match power.plugged { 0 => "ใช้แบตเตอรี่", 1 => "เสียบปลั๊ก", _ => "ไม่รู้แหล่งไฟ" }));
    say(format!("{:<8}{:>6}{:>12}{:>10}{:>10}{:>12}", "app", "รอบ", "Windows นับ", "ในระบบ", "ในแอป", "นับละเอียด"));
    let mut exact = [Vec::new(), Vec::new()];
    let mut size = String::new();
    for round in 1..=ROUNDS {
        // The other one first every second time, so that neither has the better place.
        for i in if round % 2 == 1 { [0, 1] } else { [1, 0] } {
            match run(&apps[i].1, false, per_ms, &mut size) {
                Ok(c) => {
                    exact[i].push(c.exact);
                    say(format!("{:<8}{round:>4}{:>12.1}{:>10.1}{:>10.1}{:>12}", apps[i].0, c.kernel + c.user, c.kernel, c.user, one(c.exact)));
                }
                Err(e) => say(format!("{:<8}{round:>4} วัดไม่ได้: {e}", apps[i].0)),
            }
        }
    }
    say(format!("หนึ่งรอบที่แอปบอกเวลาของแต่ละขั้น หน้าแอป {size} จุด\n{:<8}{:>10}{:>14}{:>10}{:>12}", "app", "ภาพ/วินาที", "วาด", "ส่งขึ้นจอ", "นับละเอียด"));
    for (name, exe) in &apps {
        match run(exe, true, per_ms, &mut size) {
            // The old one does not tell how much of it is showing.
            Ok(c) if c.showing == 0.0 => say(format!("{name:<8}{:>8.1}{:>22}{:>12}", c.frames, format!("วาดและส่งรวมกัน {:.1}", c.drawing), one(c.exact))),
            Ok(c) => say(format!("{name:<8}{:>8.1}{:>12.1}{:>10.1}{:>12}", c.frames, c.drawing, c.showing, one(c.exact))),
            Err(e) => say(format!("{name:<8} วัดไม่ได้: {e}")),
        }
    }
    let mid = |v: &mut Vec<f64>| {
        v.sort_by(f64::total_cmp);
        v.get(v.len() / 2).copied().unwrap_or(0.0)
    };
    let (a, b) = (mid(&mut exact[0]), mid(&mut exact[1]));
    say(format!("สรุป (ค่ากลางของ {ROUNDS} รอบ นับละเอียด): v0.8 {} v0.9 {} ms ต่อวินาที", one(a), one(b)));
    say("Windows นับ = วิธีเดิมที่ใช้ใน v0.6 ถึง v0.8 นับทีละ 15.6 ms จึงแกว่งได้มาก, นับละเอียด = เวลาที่ใช้จริง, ส่วนที่เหลือจากวาดและส่งขึ้นจอคือการตื่นและรอของหน้าต่าง".into());
    out
}
