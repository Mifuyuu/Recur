//! The example that gets its data from the network, with a server on this computer in place of the real one.
use recur_runtime::Session;
use recur_tests::*;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const REAL: &str = "https://api.frankfurter.dev";

fn rates(usd: f64) -> String {
    let row = |q: &str, r: f64| format!("{{\"date\":\"2026-12-24\",\"base\":\"EUR\",\"quote\":\"{q}\",\"rate\":{r}}}");
    format!("[{},{},{}]", row("USD", usd), row("THB", 40.0), row("JPY", 160.0))
}
fn has(s: &Session, line: &str) -> bool {
    s.text().lines().any(|l| l == line)
}
/// Until nothing is under way any more.
fn settle(s: &mut Session) {
    assert!(s.wait_native(10_000));
    s.ui_check();
}

#[test]
fn it_shows_what_the_server_says_and_keeps_it_for_later() {
    let usd = Arc::new(Mutex::new(rates(1.25)));
    let answer = usd.clone();
    let server = Server::new(move |r| {
        assert_eq!((r.method.as_str(), r.path.as_str()), ("GET", "/v2/rates"));
        answer.lock().unwrap().as_str().into()
    });
    let d = folder();
    let open = |at: &str| {
        let mut s = Session::with_data(as_run(&money::APP), (460.0, 680.0), Some(d.clone()));
        s.engine().reroute(REAL, at);
        settle(&mut s);
        s
    };
    let mut s = open(&server.at);
    // 100 USD = 80 EUR = 3,200 THB
    for l in ["80.00", "3,200.00", "12,800.00", "อัตราวันที่ 2026-12-24 ข้อมูลจาก Frankfurter"] {
        assert!(has(&s, l), "no {l} in\n{}", s.text());
    }
    // A field narrower than usual does not make the page scroll sideways.
    s.wheel(500.0, 0.0);
    assert_eq!(s.boxes()[1].1[0], 0.0);
    s.click("THB");
    assert!(has(&s, "2.50") && has(&s, "3.13"), "{}", s.text());
    s.click_field("จำนวนเงิน");
    s.press("ctrl+a");
    s.type_keys("abc");
    assert!(has(&s, "ใส่จำนวนเงินเป็นตัวเลข") && has(&s, "-"));
    s.press("ctrl+a");
    s.type_keys("0.01");
    assert!(has(&s, "0.000250") && has(&s, "0.040000"), "{}", s.text());
    *usd.lock().unwrap() = rates(2.0);
    s.click("อัปเดต");
    settle(&mut s);
    assert!(has(&s, "0.000500"), "{}", s.text());
    s.close();
    drop(s);

    // Without the server: the last rates are still there, and it says why there are no new ones.
    let mut s = open("http://127.0.0.1:9");
    assert!(has(&s, "50.00") && has(&s, "2,000.00"), "{}", s.text());
    assert!(!has(&s, "กดที่สกุลเงินเพื่อแลกจากสกุลนั้น"), "{}", s.text());
    s.engine().reroute(REAL, &server.at);
    s.click("อัปเดต");
    settle(&mut s);
    assert!(has(&s, "กดที่สกุลเงินเพื่อแลกจากสกุลนั้น"));
}

#[test]
fn slow_and_wrong_answers() {
    let slow = Arc::new(AtomicBool::new(true));
    let is_slow = slow.clone();
    let server = Server::new(move |_| if is_slow.load(Ordering::SeqCst) { Answer::later(Duration::from_secs(5)) } else { "{\"message\":\"no\"}".into() });
    let mut s = Session::with_data(as_run(&money::APP), (460.0, 680.0), Some(folder()));
    s.engine().reroute(REAL, &server.at);
    // The window goes on while the answer is on its way.
    let start = std::time::Instant::now();
    while !has(&s, "กำลังดึงอัตราล่าสุด...") || server.count() == 0 {
        s.poll_native();
        assert!(start.elapsed() < Duration::from_secs(3), "{}", s.text());
    }
    s.click("ยกเลิก");
    settle(&mut s);
    assert!(start.elapsed() < Duration::from_secs(3), "waited for the server");
    assert!(has(&s, "ยังไม่มีอัตราแลกเปลี่ยน ต่อเน็ตแล้วกดอัปเดต") && has(&s, "อัปเดต"), "{}", s.text());
    slow.store(false, Ordering::SeqCst);
    s.click("อัปเดต");
    settle(&mut s);
    assert!(has(&s, "The data does not match what this version of the app expects"), "{}", s.text());
}
