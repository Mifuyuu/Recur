//! The network, tried with a small app and servers on this computer. Nothing leaves the computer.
use super::Check;
use recur_installer::win;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
use std::sync::Arc;
use std::thread::{sleep, spawn};
use std::time::{Duration, Instant};

/// The app may talk to the first two. The third is one that it was not allowed.
const PORTS: [u16; 3] = [47831, 47832, 47833];
const ID: &str = "recur-net-check";

fn talk(mut c: TcpStream, freed: &AtomicU32) {
    let _ = c.set_read_timeout(Some(Duration::from_secs(15)));
    let (mut head, mut buf) = (Vec::new(), [0u8; 1024]);
    while !head.windows(4).any(|w| w == b"\r\n\r\n") {
        match c.read(&mut buf) {
            Ok(n) if n > 0 && head.len() < 65536 => head.extend(&buf[..n]),
            _ => return,
        }
    }
    let head = String::from_utf8_lossy(&head).to_string();
    let path = head.split(' ').nth(1).unwrap_or("").to_string();
    let mut say = |status: &str, more: &str, body: &[u8]| {
        let _ = c.write_all(format!("HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n{more}\r\n", body.len()).as_bytes());
        let _ = c.write_all(body);
    };
    match path.as_str() {
        "/data" => say("200 OK", "Content-Type: application/json\r\n", "{\"hello\":\"สวัสดี\"}".as_bytes()),
        "/moved" => say("302 Found", &format!("Location: http://127.0.0.1:{}/\r\n", PORTS[2]), b""),
        "/big" => say("200 OK", "", &vec![b'x'; 3 << 20]),
        // Never answers. Reading ends when the app lets go of the line.
        "/slow" | "/cancel" => {
            while matches!(c.read(&mut buf), Ok(n) if n > 0) {}
            freed.fetch_add(1, SeqCst);
        }
        _ => say("404 Not Found", "", b""),
    }
}

/// A server that nobody has vouched for.
#[cfg(feature = "certificate")]
#[allow(deprecated)]
fn unknown(l: TcpListener) {
    let k = rcgen::generate_simple_self_signed(vec!["localhost".to_string()]).unwrap();
    let key = rustls::pki_types::PrivateKeyDer::Pkcs8(k.signing_key.serialize_der().into());
    let b = rustls::ServerConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider())).with_safe_default_protocol_versions().unwrap();
    let config = Arc::new(b.with_no_client_auth().with_single_cert(vec![k.cert.der().clone()], key).unwrap());
    for c in l.incoming().flatten() {
        let config = config.clone();
        spawn(move || {
            let _ = c.set_read_timeout(Some(Duration::from_secs(5)));
            let mut t = rustls::StreamOwned::new(rustls::ServerConnection::new(config).unwrap(), c);
            let _ = t.read(&mut [0u8; 1024]);
            let _ = t.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nhi");
        });
    }
}

/// `"name":"slow","code":"timeout","status":0,"ms":1003` out of what the app saved, without spaces.
fn line(saved: &str, name: &str) -> (String, u32, u32) {
    let Some(rest) = saved.split(&format!("{{\"name\":\"{name}\",\"code\":\"")).nth(1) else { return Default::default() };
    let number = |k: &str| rest.split(&format!("\"{k}\":")).nth(1).and_then(|r| r.split([',', '}']).next()?.parse().ok()).unwrap_or(0);
    (rest.split('"').next().unwrap_or("").into(), number("status"), number("ms"))
}

pub fn check(c: &mut Check, exe: &Path) {
    if !exe.exists() {
        return c.is("มีไฟล์ net.exe ในโฟลเดอร์ check", false, "แตกไฟล์ zip ทั้งหมดก่อน แล้วเปิดใหม่");
    }
    let Ok(home) = win::folder(&win::LOCAL_APP_DATA).map(|l| l.join(ID)) else { return };
    let _ = recur_installer::place::delete_data(&home);
    // Only this computer can reach them, so the firewall has nothing to ask.
    let mut lines = Vec::new();
    for p in PORTS {
        match TcpListener::bind(("127.0.0.1", p)) {
            Ok(l) => lines.push(l),
            Err(e) => return c.is(&format!("เปิดเซิร์ฟเวอร์จำลองที่พอร์ต {p}"), false, e),
        }
    }
    let (wrong, freed) = (Arc::new(AtomicU32::new(0)), Arc::new(AtomicU32::new(0)));
    let (third, second, first) = (lines.pop().unwrap(), lines.pop().unwrap(), lines.pop().unwrap());
    let (w, f) = (wrong.clone(), freed.clone());
    spawn(move || third.incoming().for_each(|_| { w.fetch_add(1, SeqCst); }));
    spawn(move || {
        for c in first.incoming().flatten() {
            let f = f.clone();
            spawn(move || talk(c, &f));
        }
    });
    #[cfg(feature = "certificate")]
    spawn(move || unknown(second));
    #[cfg(not(feature = "certificate"))]
    drop(second);

    let mut child = match Command::new(exe).spawn() {
        Ok(c) => c,
        Err(e) => return c.is("เปิดแอปทดสอบเน็ต", false, e),
    };
    let file = home.join("files/result.json");
    let until = Instant::now() + Duration::from_secs(30);
    let mut saved = String::new();
    while Instant::now() < until && !saved.ends_with("]}") {
        sleep(Duration::from_millis(100));
        saved = std::fs::read_to_string(&file).unwrap_or_default().split_whitespace().collect();
    }
    sleep(Duration::from_millis(200));
    let freed = freed.load(SeqCst);
    win::ask_to_close(&[child.id()], &mut Vec::new());
    let until = Instant::now() + Duration::from_secs(8);
    while matches!(child.try_wait(), Ok(None)) && Instant::now() < until {
        sleep(Duration::from_millis(50));
    }
    let _ = child.kill();
    let _ = child.wait();

    let mut one = |name: &str, what: &str, want: &str, within: std::ops::Range<u32>| {
        let (code, status, ms) = line(&saved, name);
        c.is(what, code == want && within.contains(&ms), format!("ได้ \"{code}\" สถานะ {status} ใน {ms} ms ควรเป็น \"{want}\" ใน {within:?} ms"));
    };
    one("data", "ดึงข้อมูล JSON ภาษาไทยได้", "okสวัสดี", 0..5000);
    one("moved", "เซิร์ฟเวอร์ส่งต่อไปที่อื่น: ไม่ไปตาม", "redirected", 0..5000);
    one("big", "คำตอบใหญ่เกินเพดาน: หยุดรับ", "too_large", 0..5000);
    one("slow", "เซิร์ฟเวอร์ไม่ตอบ: เลิกรอตามเวลาที่ตั้ง (1 วินาที)", "timeout", 900..2500);
    one("cancel", "ยกเลิกกลางคันได้ทันที", "cancelled", 200..1000);
    if cfg!(feature = "certificate") {
        one("unknown", "ใบรับรอง https ที่ไม่มีใครรับรอง: ไม่คุยด้วย", "certificate", 0..5000);
    }
    let wrong = wrong.load(SeqCst);
    c.is("ไม่มีคำขอหลุดไปที่ที่ไม่ได้ประกาศ", wrong == 0 && !saved.is_empty(), format!("{wrong} ครั้ง"));
    if super::wine() {
        // Wine only lets go of a connection when the time is up, so there it says nothing.
        c.note("ข้าม    เลิกรอแล้วปล่อยสายจริง (ดูได้บน Windows จริงเท่านั้น)");
    } else {
        c.is("เลิกรอแล้วปล่อยสายจริง", freed == 2, format!("{freed} จาก 2"));
    }
    // The app counts to itself every 50 ms and notes where it was when each answer came.
    let marks: Vec<i64> = saved.split("\"marks\":[").nth(1).unwrap_or("").trim_end_matches("]}").split(',').filter_map(|n| n.parse().ok()).collect();
    let during = marks.get(4).zip(marks.get(3)).map_or(0, |(b, a)| b - a);
    c.is("หน้าต่างไม่ค้างระหว่างรอเซิร์ฟเวอร์", during >= 12, format!("นับได้ {during} ครั้งใน 1 วินาที ควรได้ราว 20"));
    let _ = recur_installer::place::delete_data(&home);
}
