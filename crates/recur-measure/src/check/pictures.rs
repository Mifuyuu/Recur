//! Pictures from the web and from the app's own folder, tried with a small app and a server on this
//! computer. What it shows is looked up in its window.
use super::serve::{start, Say};
use super::{mem, Check};
use recur_installer::win;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
use std::sync::Arc;
use std::thread::sleep;
use std::time::{Duration, Instant};

/// The app may talk to the first one only.
const PORTS: [u16; 2] = [47834, 47835];
const ID: &str = "recur-picture-check";

#[link(name = "user32")]
extern "system" {
    fn GetDC(w: isize) -> isize;
    fn ReleaseDC(w: isize, dc: isize) -> i32;
}
#[link(name = "gdi32")]
extern "system" {
    fn GetPixel(dc: isize, x: i32, y: i32) -> u32;
}

#[link(name = "kernel32")]
extern "system" {
    fn IsProcessInJob(process: isize, job: isize, is: *mut i32) -> i32;
    fn GetProcessMitigationPolicy(process: isize, what: i32, info: *mut u32, size: usize) -> i32;
}
#[link(name = "advapi32")]
extern "system" {
    fn OpenProcessToken(process: isize, access: u32, token: *mut isize) -> i32;
    fn GetTokenInformation(token: isize, what: i32, info: *mut u8, size: u32, need: *mut u32) -> i32;
}

/// Stops the helper in the middle of its work, by not taking what it made, and asks Windows what it may
/// still do: how much Windows trusts it (0 is the least), whether it has limits, whether it may make code.
fn helper(exe: &Path, picture: &Path) -> Option<(u32, bool, bool)> {
    use std::os::windows::io::AsRawHandle;
    let f = std::fs::File::open(picture).ok()?;
    let mut c = Command::new(exe).args(["--recur-unpack-picture", "40", "20", "1", "2000", "1000"]).stdin(f).stdout(std::process::Stdio::piped()).spawn().ok()?;
    sleep(Duration::from_millis(1500));
    let h = c.as_raw_handle() as isize;
    let running = matches!(c.try_wait(), Ok(None));
    let (mut token, mut job, mut code, mut level) = (0isize, 0i32, 0u32, None);
    let (mut b, mut need) = ([0u8; 128], 0u32);
    // SAFETY: the sizes are those of the buffers, and the program is still there.
    unsafe {
        IsProcessInJob(h, 0, &mut job);
        GetProcessMitigationPolicy(h, 2, &mut code, 4);
        if OpenProcessToken(h, 8, &mut token) != 0 && GetTokenInformation(token, 25, b.as_mut_ptr(), 128, &mut need) != 0 {
            // A pointer to the identifier, whose last number is the level. It lies in the same buffer.
            let at = usize::from_le_bytes(b[..8].try_into().unwrap()).wrapping_sub(b.as_ptr() as usize);
            level = b.get(at.wrapping_add(8)..at.wrapping_add(12)).map(|l| u32::from_le_bytes(l.try_into().unwrap()));
        }
    }
    let _ = c.kill();
    let _ = c.wait();
    running.then_some((level?, job != 0, code & 1 != 0))
}

/// Red, green and blue of a point inside a window, as somebody sees it.
pub fn colour(w: isize, x: i32, y: i32) -> [u8; 3] {
    // SAFETY: a wrong window gives no colour, and what is taken is given back.
    let c = unsafe {
        let dc = GetDC(w);
        let c = GetPixel(dc, x, y);
        ReleaseDC(w, dc);
        c
    };
    [c as u8, (c >> 8) as u8, (c >> 16) as u8]
}

/// Whether a red, a green and a blue part stand where they should in the large picture at the end.
fn right(w: isize, scale: f32) -> bool {
    let near = |at: (f32, f32), want: [u8; 3]| colour(w, (at.0 * scale) as i32, (at.1 * scale) as i32).iter().zip(want).all(|(a, b)| a.abs_diff(b) < 40);
    near((50.0, 100.0), [255, 0, 0]) && near((150.0, 50.0), [0, 255, 0]) && near((150.0, 150.0), [0, 0, 255])
}

pub fn check(c: &mut Check, from: &Path) {
    let exe = from.join("pictures.exe");
    let read = |n: &str| std::fs::read(from.join(n)).unwrap_or_default();
    let (jpg, png, webp, gif) = (read("a.jpg"), read("a.png"), read("a.webp"), read("a.gif"));
    if !exe.exists() || [&jpg, &png, &webp, &gif].iter().any(|b| b.is_empty()) {
        return c.is("มีไฟล์ในโฟลเดอร์ check", false, "แตกไฟล์ zip ทั้งหมดก่อน แล้วเปิดใหม่");
    }
    let Ok(home) = win::folder(&win::LOCAL_APP_DATA).map(|l| l.join(ID)) else { return };
    let _ = recur_installer::place::delete_data(&home);
    // It says that it is 65,536 points wide and high, which would take 17 GB.
    let mut bomb = png.clone();
    bomb[16..24].copy_from_slice(&[0, 1, 0, 0, 0, 1, 0, 0]);
    let wrong = Arc::new(AtomicU32::new(0));
    let (w, spare) = (wrong.clone(), jpg.clone());
    let served = start(PORTS[0], move |path| match path {
        "/jpg" | "/last" => Say::ok(jpg.clone()),
        "/png" => Say::ok(png.clone()),
        "/webp" => Say::ok(webp.clone()),
        "/gif" => Say::ok(gif.clone()),
        "/text" => Say::ok(b"<html>not a picture</html>".to_vec()),
        "/bomb" => Say::ok(bomb.clone()),
        "/cut" => Say { cut: Some(300), ..Say::ok(jpg.clone()) },
        "/moved" => Say::moved(format!("http://127.0.0.1:{}/jpg", PORTS[1])),
        _ => Say::no(),
    })
    .and_then(|_| {
        start(PORTS[1], move |_| {
            w.fetch_add(1, SeqCst);
            Say::ok(spare.clone())
        })
    });
    if let Err(e) = served {
        return c.is("เปิดเซิร์ฟเวอร์จำลอง", false, e);
    }

    let mut child = match Command::new(&exe).spawn() {
        Ok(c) => c,
        Err(e) => return c.is("เปิดแอปทดสอบรูป", false, e),
    };
    let until = Instant::now() + Duration::from_secs(40);
    let mut saved = String::new();
    while Instant::now() < until && !saved.ends_with("]}") {
        sleep(Duration::from_millis(100));
        saved = std::fs::read_to_string(home.join("files/result.json")).unwrap_or_default().split_whitespace().collect();
    }
    let window = win::windows(&[child.id()]).first().copied().unwrap_or(0);
    let until = Instant::now() + Duration::from_secs(5);
    let mut seen = false;
    while !seen && Instant::now() < until {
        sleep(Duration::from_millis(100));
        // Windows may show everything larger. The picture is 200 wide in the app's own measure.
        seen = [1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0].iter().any(|s| right(window, *s));
    }
    let colours = [colour(window, 50, 100), colour(window, 150, 50), colour(window, 150, 150)];
    let ram = mem::read(child.id());
    // The helpers are the same program. None of them may be left.
    let alone = {
        let until = Instant::now() + Duration::from_secs(3);
        while win::running(&exe).len() > 1 && Instant::now() < until {
            sleep(Duration::from_millis(50));
        }
        win::running(&exe).len()
    };
    let alive = matches!(child.try_wait(), Ok(None));
    win::ask_to_close(&[child.id()], &mut Vec::new());
    let until = Instant::now() + Duration::from_secs(8);
    while matches!(child.try_wait(), Ok(None)) && Instant::now() < until {
        sleep(Duration::from_millis(50));
    }
    let closed = !matches!(child.try_wait(), Ok(None));
    let _ = child.kill();
    let _ = child.wait();

    let h = helper(&exe, &from.join("a.png"));
    let limited = h == Some((0, true, true));
    if super::wine() {
        c.note(&format!("ข้าม    ตัวช่วยคลี่รูปถูกจำกัดสิทธิ์ (ดูได้บน Windows จริงเท่านั้น ที่นี่ได้ {h:?})"));
    } else {
        c.is("ตัวช่วยคลี่รูปถูกจำกัดสิทธิ์และแรม", limited, format!("ระดับความเชื่อถือ มีเพดาน ห้ามสร้างโค้ด: {h:?} ควรเป็น (0, true, true)"));
    }
    let code = |name: &str| saved.split(&format!("{{\"name\":\"{name}\",\"code\":\"")).nth(1).and_then(|r| r.split('"').next()).unwrap_or("").to_string();
    let one = |c: &mut Check, names: &[&str], what: &str, want: &str| {
        let got: Vec<String> = names.iter().map(|n| code(n)).collect();
        c.is(what, got.iter().all(|g| g == want), format!("ได้ {got:?} ควรเป็น \"{want}\""));
    };
    one(c, &["jpg", "png", "webp"], "แสดงรูป JPEG, PNG และ WebP จากเซิร์ฟเวอร์ได้", "ok");
    c.is("สีของรูปบนหน้าต่างถูกต้อง", seen, format!("{colours:?}"));
    one(c, &["gif", "text"], "ไฟล์ gif และไฟล์ที่ไม่ใช่รูป: บอกแอปว่าเปิดไม่ได้", "not_image");
    one(c, &["bomb"], "รูปที่อ้างว่าใหญ่มากเพื่อให้แรมเต็ม: ไม่เปิด", "too_large");
    let cut = code("cut");
    c.is("สายหลุดกลางรูป: บอกแอปว่าโหลดไม่ได้", !cut.is_empty() && cut != "ok", &cut);
    one(c, &["missing"], "ไม่มีรูปที่เซิร์ฟเวอร์: บอกแอป", "http");
    one(c, &["moved"], "เซิร์ฟเวอร์ส่งต่อไปที่อื่น: ไม่ไปตาม", "redirected");
    one(c, &["elsewhere"], "ที่อยู่ที่ไม่ได้ประกาศ: ไม่โหลด", "denied");
    let wrong = wrong.load(SeqCst);
    c.is("ไม่มีคำขอหลุดไปที่ที่ไม่ได้ประกาศ", wrong == 0 && !saved.is_empty(), format!("{wrong} ครั้ง"));
    let one = |c: &mut Check, names: &[&str], what: &str, want: [&str; 4]| {
        let got: Vec<String> = names.iter().map(|n| code(n)).collect();
        c.is(what, got == want, format!("ได้ {got:?} ควรเป็น {want:?}"));
    };
    one(c, &["keep", "kept", "delete", "gone"], "เก็บรูปไว้ในแอป เปิดซ้ำ และลบได้", ["ok", "ok", "ok", "not_found"]);
    c.is("แอปยังเปิดอยู่ ไม่มีตัวช่วยค้าง และปิดได้", alive && alone == 1 && closed, format!("เปิดอยู่ {alive}, โปรเซส {alone}, ปิด {closed}"));
    if let Some(v) = ram.filter(|v| v[0] > 0.0) {
        c.note(&format!("        แรมของแอปทดสอบหลังโหลดรูปทั้งหมด: {:.1} MB (Private WS)", v[0]));
    }
    let _ = recur_installer::place::delete_data(&home);
}
