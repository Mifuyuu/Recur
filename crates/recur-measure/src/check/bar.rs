//! A title bar that an app draws itself: asks its window what each place is, as Windows does while the
//! mouse moves, presses its buttons, and looks at what became of the window. The mouse itself stays
//! where it is.
use super::{mem, Check};
use recur_installer::win;
use std::path::Path;
use std::process::Command;
use std::thread::sleep;
use std::time::{Duration, Instant};

const ID: &str = "recur-bar-check";

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct Area { l: i32, t: i32, r: i32, b: i32 }
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Point { x: i32, y: i32 }
#[repr(C)]
struct Monitor { size: u32, all: Area, work: Area, flags: u32 }

#[link(name = "user32")]
extern "system" {
    fn SendMessageTimeoutW(w: isize, m: u32, wp: usize, lp: isize, flags: u32, ms: u32, out: *mut usize) -> isize;
    fn PostMessageW(w: isize, m: u32, wp: usize, lp: isize) -> i32;
    fn GetClientRect(w: isize, r: *mut Area) -> i32;
    fn GetWindowRect(w: isize, r: *mut Area) -> i32;
    fn ClientToScreen(w: isize, p: *mut Point) -> i32;
    fn IsZoomed(w: isize) -> i32;
    fn IsIconic(w: isize) -> i32;
    fn GetWindowLongW(w: isize, i: i32) -> i32;
    fn MonitorFromWindow(w: isize, flags: u32) -> isize;
    fn GetMonitorInfoW(m: isize, i: *mut Monitor) -> i32;
    fn SetWindowPos(w: isize, after: isize, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
    fn FindWindowExW(parent: isize, after: isize, class: *const u16, name: *const u16) -> isize;
    fn GetWindowThreadProcessId(w: isize, pid: *mut u32) -> u32;
    fn IsWindowVisible(w: isize) -> i32;
    fn SetThreadDpiAwarenessContext(c: isize) -> isize;
}

/// Meanwhile this program sees real pixels, on every screen, whatever Windows makes larger.
struct RealPixels(isize);
impl RealPixels {
    fn new() -> RealPixels {
        // SAFETY: only changes how sizes are told to this thread.
        RealPixels(unsafe { SetThreadDpiAwarenessContext(-4) })
    }
}
impl Drop for RealPixels {
    fn drop(&mut self) {
        // SAFETY: as above.
        unsafe { SetThreadDpiAwarenessContext(self.0) };
    }
}

const HIT_TEST: u32 = 0x84;
const SYSTEM: u32 = 0x112;
const NC_MOVE: u32 = 0xa0;
const NC_DOWN: u32 = 0xa1;
const NC_UP: u32 = 0xa2;
const NC_DOUBLE: u32 = 0xa3;
const NC_RIGHT_DOWN: u32 = 0xa4;
const NC_RIGHT_UP: u32 = 0xa5;
const MOVE: u32 = 0x200;
const DOWN: u32 = 0x201;
const UP: u32 = 0x202;
const CLIENT: i32 = 1;
const CAPTION: i32 = 2;
const MAX_BUTTON: i32 = 9;

fn packed(x: i32, y: i32) -> isize {
    (((y as u16 as u32) << 16) | x as u16 as u32) as isize
}
/// Waits for an answer, but not for ever: the program may hang.
fn ask(w: isize, m: u32, wp: usize, lp: isize) -> Option<i32> {
    let mut out = 0;
    // SAFETY: no pointer goes along.
    (unsafe { SendMessageTimeoutW(w, m, wp, lp, 2, 3000, &mut out) } != 0).then_some(out as i32)
}
fn wait(ready: impl Fn() -> bool) -> bool {
    let until = Instant::now() + Duration::from_secs(5);
    while !ready() && Instant::now() < until {
        sleep(Duration::from_millis(30));
    }
    ready()
}

/// The size of the page in a window, in pixels.
pub fn page_size(w: isize) -> (i32, i32) {
    let _real = RealPixels::new();
    let c = Window(w).client();
    (c.r - c.l, c.b - c.t)
}

struct Window(isize);
impl Window {
    fn client(&self) -> Area {
        let (mut r, mut p) = (Area::default(), Point::default());
        // SAFETY: both only write what they are given.
        unsafe {
            GetClientRect(self.0, &mut r);
            ClientToScreen(self.0, &mut p);
        }
        Area { l: p.x, t: p.y, r: p.x + r.r, b: p.y + r.b }
    }
    fn whole(&self) -> Area {
        let mut r = Area::default();
        // SAFETY: as above.
        unsafe { GetWindowRect(self.0, &mut r) };
        r
    }
    fn zoomed(&self) -> bool {
        // SAFETY: a question.
        unsafe { IsZoomed(self.0) != 0 }
    }
    /// What Windows is told about a point of the page, in pixels.
    fn is_at(&self, x: i32, y: i32) -> i32 {
        let c = self.client();
        ask(self.0, HIT_TEST, 0, packed(c.l + x, c.t + y)).unwrap_or(-99)
    }
    fn post(&self, m: u32, wp: usize, lp: isize) {
        // SAFETY: no pointer goes along.
        unsafe { PostMessageW(self.0, m, wp, lp) };
    }
    /// A click on the page. All of it at once: the real mouse is elsewhere, and Windows says so soon.
    fn click(&self, x: i32, y: i32) {
        for (m, keys) in [(MOVE, 0), (DOWN, 1), (UP, 0)] {
            self.post(m, keys, packed(x, y));
        }
    }
    /// A click on what Windows takes for its own.
    fn click_frame(&self, what: i32, x: i32, y: i32) {
        let c = self.client();
        for m in [NC_MOVE, NC_DOWN, NC_UP] {
            self.post(m, what as usize, packed(c.l + x, c.t + y));
        }
    }
}

/// A menu of the system that belongs to this program.
fn menu(pid: u32) -> bool {
    let class = win::wide("#32768");
    let mut w = 0;
    loop {
        let mut p = 0;
        // SAFETY: the name ends in 0; the rest are questions.
        unsafe {
            w = FindWindowExW(0, w, class.as_ptr(), std::ptr::null());
            if w == 0 {
                return false;
            }
            GetWindowThreadProcessId(w, &mut p);
            if p == pid && IsWindowVisible(w) != 0 {
                return true;
            }
        }
    }
}

pub fn check(c: &mut Check, from: &Path) {
    let exe = from.join("bar.exe");
    if !exe.exists() {
        return c.is("มีไฟล์ในโฟลเดอร์ check", false, "แตกไฟล์ zip ทั้งหมดก่อน แล้วเปิดใหม่");
    }
    let Ok(home) = win::folder(&win::LOCAL_APP_DATA).map(|l| l.join(ID)) else { return };
    let _ = recur_installer::place::delete_data(&home);
    let _real = RealPixels::new();
    let mut child = match Command::new(&exe).spawn() {
        Ok(c) => c,
        Err(e) => return c.is("เปิดแอปที่วาดแถบหัวหน้าต่างเอง", false, e),
    };
    let pid = child.id();
    let told = |n: &str| std::fs::read_to_string(home.join("files").join(n)).unwrap_or_default().split_whitespace().collect::<String>();
    let opened = wait(|| !win::windows(&[pid]).is_empty() && !told("window.json").is_empty());
    c.is("เปิดแอปที่วาดแถบหัวหน้าต่างเอง", opened, "ไม่มีหน้าต่าง");
    let w = Window(win::windows(&[pid]).first().copied().unwrap_or(0));
    sleep(Duration::from_millis(300));
    let page = w.client();
    // Windows may show everything larger. The page is 600 by 400 in the app's own measure.
    let s = (page.r - page.l) as f32 / 600.0;
    let px = |v: f32| (v * s).round() as i32;
    let (wide, high) = (page.r - page.l, page.b - page.t);
    c.note(&format!("        Windows แสดงผลที่ {:.0}%", s * 100.0));

    c.is("ไม่มีแถบของระบบ หน้าแอปเริ่มที่ขอบบนของหน้าต่าง", w.whole().t == page.t && (high - px(400.0)).abs() <= 1, format!("หน้าต่าง {:?} หน้าแอป {page:?}", w.whole()));
    // SAFETY: a question.
    let style = unsafe { GetWindowLongW(w.0, -16) } as u32;
    // Title bar, system menu, frame, and both buttons: what snapping, Win+arrows and Alt+Space go by.
    const NEEDED: u32 = 0x00c0_0000 | 0x0008_0000 | 0x0004_0000 | 0x0002_0000 | 0x0001_0000;
    c.is("ระบบยังเห็นเป็นหน้าต่างปกติ (จัดหน้าต่างชิดขอบและปุ่มลัดของระบบยังใช้ได้)", style & NEEDED == NEEDED, format!("{style:x}"));

    let top = px(20.0);
    let mut places = Vec::new();
    for (name, x, y, want) in [
        ("แถบ", wide / 2, top, CAPTION),
        ("ปุ่มในแถบ", px(30.0), top, CLIENT),
        ("ปุ่มย่อ", wide - px(125.0), top, CLIENT),
        ("ปุ่มขยาย", wide - px(75.0), top, MAX_BUTTON),
        ("ปุ่มปิด", wide - px(25.0), top, CLIENT),
        ("ใต้แถบ", wide / 2, px(200.0), CLIENT),
    ] {
        let got = w.is_at(x, y);
        if got != want {
            places.push(format!("{name} ได้ {got} ควรเป็น {want}"));
        }
    }
    c.is("ลากได้จากแถบ ส่วนปุ่มในแถบยังเป็นปุ่ม และระบบรู้จักปุ่มขยาย", places.is_empty(), places.join(", "));
    let mut edges = Vec::new();
    for (name, x, y, want) in [
        ("บน", wide / 2, 1, 12), ("บนซ้าย", 1, 1, 13), ("บนขวา", wide - 2, 1, 14),
        ("ซ้าย", -3, high / 2, 10), ("ขวา", wide + 2, high / 2, 11), ("ล่าง", wide / 2, high + 2, 15), ("ล่างซ้าย", -3, high + 2, 16), ("ล่างขวา", wide + 2, high + 2, 17),
    ] {
        let got = w.is_at(x, y);
        if got != want {
            edges.push(format!("{name} ได้ {got} ควรเป็น {want}"));
        }
    }
    c.is("ปรับขนาดได้จากขอบและมุมทั้ง 8", edges.is_empty(), edges.join(", "));

    w.click(px(30.0), top);
    c.is("กดปุ่มอื่นที่อยู่ในแถบได้", wait(|| told("window.json").contains("\"clicks\":1")), told("window.json"));

    let fills = |w: &Window| {
        let mut m = Monitor { size: std::mem::size_of::<Monitor>() as u32, all: Area::default(), work: Area::default(), flags: 0 };
        // SAFETY: the size is that of the structure.
        unsafe { GetMonitorInfoW(MonitorFromWindow(w.0, 2), &mut m) };
        (w.client(), m.work)
    };
    w.click_frame(MAX_BUTTON, wide - px(75.0), top);
    let large = wait(|| w.zoomed() && told("window.json").contains("\"maximized\":true"));
    sleep(Duration::from_millis(300));
    c.is("ปุ่มขยาย: หน้าต่างเต็มจอและแอปรู้", large, told("window.json"));
    let (a, b) = fills(&w);
    c.is("ตอนเต็มจอ หน้าแอปพอดีกับจอ ไม่ล้นและไม่ทับแถบงาน", a == b, format!("หน้าแอป {a:?} จอ {b:?} หน้าต่าง {:?}", w.whole()));
    let wide_now = a.r - a.l;
    let corner = [w.is_at(wide_now - 1, 0), w.is_at(wide_now / 2, 0)];
    c.is("ตอนเต็มจอ มุมบนขวาสุดคือปุ่มปิด และแถบยังลากได้", corner == [CLIENT, CAPTION], format!("{corner:?}"));
    w.click_frame(MAX_BUTTON, wide_now - px(75.0), top);
    let small = wait(|| !w.zoomed() && told("window.json").contains("\"maximized\":false") && w.client() == page);
    c.is("กดอีกครั้ง: กลับขนาดเดิม", small, format!("{:?} ควรเป็น {page:?} เต็มจอ {} {} จุดนั้นคือ {}", w.client(), w.zoomed(), told("window.json"), w.is_at(wide_now - px(75.0), top)));

    let at = packed(page.l + wide / 2, page.t + top);
    w.post(NC_DOUBLE, CAPTION as usize, at);
    let twice = wait(|| w.zoomed());
    w.post(SYSTEM, 0xf120, 0);
    let back = wait(|| !w.zoomed());
    c.is("ดับเบิลคลิกที่แถบแล้วขยาย คำสั่งคืนขนาดของระบบใช้ได้", twice && back && w.client() == page, format!("ขยาย {twice} คืน {back} {:?}", w.client()));

    w.click(wide - px(125.0), top);
    // SAFETY: a question.
    let away = wait(|| unsafe { IsIconic(w.0) != 0 });
    w.post(SYSTEM, 0xf120, 0);
    // SAFETY: a question.
    let back = wait(|| unsafe { IsIconic(w.0) == 0 });
    sleep(Duration::from_millis(200));
    c.is("ปุ่มย่อ แล้วเปิดกลับมาขนาดเดิม", away && back && w.client() == page, format!("ย่อ {away} กลับ {back} {:?}", w.client()));

    w.post(NC_RIGHT_DOWN, CAPTION as usize, at);
    w.post(NC_RIGHT_UP, CAPTION as usize, at);
    let shown = wait(|| menu(pid));
    w.post(0x1f, 0, 0);
    c.is("คลิกขวาที่แถบ: ได้เมนูของหน้าต่าง", shown && wait(|| !menu(pid)), format!("ขึ้น {shown}"));

    // Alt and the space bar.
    w.post(SYSTEM, 0xf100, 0x20);
    let shown = wait(|| menu(pid));
    w.post(0x1f, 0, 0);
    c.is("Alt+Space: ได้เมนูของหน้าต่างจากคีย์บอร์ด", shown && wait(|| !menu(pid)), format!("ขึ้น {shown}"));

    let r = w.whole();
    // SAFETY: only this window changes its size.
    unsafe { SetWindowPos(w.0, 0, 0, 0, r.r - r.l + 80, r.b - r.t + 60, 0x2 | 0x4 | 0x10) };
    sleep(Duration::from_millis(300));
    let n = w.client();
    let moved = [w.is_at(n.r - n.l - px(75.0), top), w.is_at(n.r - n.l - px(25.0), top)];
    c.is("เปลี่ยนขนาดแล้วปุ่มตามไปอยู่ที่ใหม่", n == Area { r: page.r + 80, b: page.b + 60, ..page } && moved == [MAX_BUTTON, CLIENT], format!("{n:?} {moved:?}"));

    // The colours on the screen, first as Windows is set and then as the app asks.
    let paper = |w: &Window| super::pictures::colour(w.0, px(300.0), px(300.0))[0];
    let system = super::light_apps().map_or(255, |l| if l { 255 } else { 0x20 });
    let seen = wait(|| paper(&w) == system);
    c.is(&format!("สีตามที่ตั้งใน Windows ({})", if system == 255 { "สว่าง" } else { "มืด" }), seen, format!("ได้ {} ควรเป็น {system}", paper(&w)));
    w.click(px(70.0), px(80.0));
    let dark = wait(|| paper(&w) == 0x20);
    w.click(px(70.0), px(140.0));
    let light = wait(|| paper(&w) == 255);
    c.is("แอปสั่งสลับมืดและสว่างเองได้", dark && light, format!("มืด {dark} สว่าง {light}"));

    let ram = mem::read(pid);
    w.click(n.r - n.l - px(25.0), top);
    let ended = {
        let until = Instant::now() + Duration::from_secs(8);
        let mut code = None;
        while code.is_none() && Instant::now() < until {
            sleep(Duration::from_millis(50));
            code = child.try_wait().ok().flatten();
        }
        code.map(|c| c.code().unwrap_or(-1))
    };
    c.is("ปุ่มปิด: เก็บข้อมูลที่ค้างให้เสร็จก่อน แล้วแอปจบ", ended == Some(0) && told("closed.json") == "{\"clicks\":1}", format!("รหัส {ended:?} ข้อมูล {}", told("closed.json")));
    let _ = child.kill();
    let _ = child.wait();
    if let Some(v) = ram.filter(|v| v[0] > 0.0) {
        c.note(&format!("        แรมของแอปทดสอบ: {:.1} MB (Private WS)", v[0]));
    }
    let _ = recur_installer::place::delete_data(&home);
}
