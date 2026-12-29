//! `checkUpdate` and `installUpdate` from the side of an app, with a server on this computer in place of
//! the maker's. Putting a new version in place is tried on Windows only, by `recur-check.exe`.
use recur_native::update::{self, Offer};
use recur_runtime::Session;
use recur_tests::*;
use std::sync::{Arc, Mutex};

const UP: &str = "https://up.example.com";
const KEY: [u8; 32] = [1; 32];

fn offer(version: &str) -> Offer {
    Offer { id: "recur-test-updates".into(), version: version.into(), file: format!("app-{version}-setup.exe"), size: 5, sha256: update::sum(&b"hello"[..]).unwrap().1, notes: "เร็วขึ้น".into() }
}
fn start() -> (Session, Arc<Mutex<Vec<u8>>>, Server) {
    let say = Arc::new(Mutex::new(Vec::new()));
    let t = say.clone();
    let server = Server::new(move |r| match r.path.as_str() {
        "/app/update.txt" => match &t.lock().unwrap()[..] {
            b"404" => Answer::status(404),
            b"away" => Answer::moved("https://evil.example/update.txt"),
            b => b.to_vec().into(),
        },
        _ => Answer::status(500),
    });
    (open_routed(&updates::APP, &[(UP, &server.at)]), say, server)
}
#[track_caller]
fn after(s: &mut Session, button: &str) -> String {
    s.click(button);
    assert!(s.wait_native(10_000));
    let t = s.text();
    t.lines().find_map(|l| l.strip_prefix("log")).unwrap().trim().to_string()
}

#[test]
fn finds_what_the_maker_signed() {
    let (mut s, say, _server) = start();
    assert!(s.text().contains("this is 1.2.0"));
    let put = |b: String| *say.lock().unwrap() = b.into_bytes();
    put(update::write(&offer("1.10.0"), &[KEY]));
    assert_eq!(after(&mut s, "check"), "true 1.10.0 5 เร็วขึ้น");
    // The second key that the app knows.
    put(update::write(&offer("1.10.0"), &[[9; 32], [2; 32]]));
    assert_eq!(after(&mut s, "check"), "true 1.10.0 5 เร็วขึ้น");
    for same_or_older in ["1.2.0", "1.1.9", "0.1"] {
        put(update::write(&offer(same_or_older), &[KEY]));
        assert_eq!(after(&mut s, "check"), format!("false {same_or_older} 5 เร็วขึ้น"));
    }
}

#[test]
fn takes_nothing_from_anyone_else() {
    let (mut s, say, _server) = start();
    let put = |b: String| *say.lock().unwrap() = b.into_bytes();
    let stranger = "bad_signature: ไฟล์อัปเดตนี้ไม่ได้มาจากผู้ทำแอป จึงไม่ติดตั้ง";
    let bad = "bad_update: ไฟล์อัปเดตเสีย หรือไม่ใช่ของแอปนี้ จึงไม่ติดตั้ง";
    put(update::write(&offer("9.0"), &[[7; 32]]));
    assert_eq!(after(&mut s, "check"), stranger);
    put(update::write(&offer("1.10.0"), &[KEY]).replace("1.10.0", "9.10.0"));
    assert_eq!(after(&mut s, "check"), stranger);
    put(update::write(&Offer { id: "another-app".into(), ..offer("9.0") }, &[KEY]));
    assert_eq!(after(&mut s, "check"), bad);
    put("<html>hello</html>".into());
    assert_eq!(after(&mut s, "check"), bad);
    put("x".repeat(100_000));
    assert_eq!(after(&mut s, "check"), "too_large: ข้อมูลใหญ่เกินเพดานที่แอปตั้งไว้");
    put("404".into());
    assert_eq!(after(&mut s, "check"), "http: เซิร์ฟเวอร์ตอบว่าทำให้ไม่ได้");
    put("away".into());
    assert_eq!(after(&mut s, "check"), "redirected: เซิร์ฟเวอร์ส่งต่อไปยังที่อยู่ที่แอปไม่ได้ประกาศไว้");
}

#[test]
fn only_an_installed_app_replaces_itself() {
    let (mut s, say, server) = start();
    *say.lock().unwrap() = update::write(&offer("9.0"), &[KEY]).into_bytes();
    assert_eq!(after(&mut s, "install"), "not_installed: แอปตัวนี้ไม่ได้ติดตั้งด้วยตัวติดตั้ง จึงอัปเดตเองไม่ได้");
    assert_eq!(server.count(), 0);
}
