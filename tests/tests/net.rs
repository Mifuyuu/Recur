//! `fetchJson` and `fetchText` from the side of an app. A server on this computer stands in for the
//! one that the app declares.
use recur_runtime::{App, Session};
use recur_tests::*;
use std::time::{Duration, Instant};

#[track_caller]
fn after(s: &mut Session, button: &str) -> String {
    s.click("clear");
    s.click(button);
    assert!(s.wait_native(10_000));
    log(s)
}
fn log(s: &Session) -> String {
    let t = s.text();
    t.lines().find_map(|l| l.strip_prefix("log:")).unwrap().trim().trim_end_matches('|').trim().to_string()
}
fn at(s: &mut Session, words: &str) {
    s.click_field("where");
    s.press("ctrl+a");
    s.set_clipboard(words);
    s.press("ctrl+v");
}
const API: &str = "https://api.example.com";

fn server() -> Server {
    Server::new(|r| match (r.method.as_str(), r.path.as_str()) {
        (_, "/") => "hello".into(),
        ("GET", "/items") => r#"[{"id":1,"ชื่อ":"หนึ่ง","tags":["x"],"more":null},{"tags":[],"ชื่อ":"สอง","id":2.5}]"#.into(),
        ("GET", "/items/bad?q=%E0%B8%81%26%E0%B8%82") => r#"{"id":"one","ชื่อ":"","tags":[]}"#.into(),
        ("GET", "/items/cut?q=%E0%B8%81%26%E0%B8%82") => r#"{"id":1,"#.into(),
        ("GET", "/items/a%2F..%20b?q=%E0%B8%81%26%E0%B8%82") => r#"{"id":3,"ชื่อ":"สาม","tags":["y","z"]}"#.into(),
        ("GET", p) if p.starts_with("/items/") => Answer::status(404),
        ("GET", "/slow") => Answer::later(Duration::from_secs(5)),
        _ => format!("{} {} [{}] [{}] {}", r.method, r.path, r.header("x-api-key"), r.header("content-type"), r.body).into(),
    })
}

#[test]
fn an_app_asks_and_shows() {
    let server = server();
    let mut s = open_routed(&net::APP, &[(API, &server.at)]);
    assert!(s.text().contains("first:hello"), "{}", s.text());
    assert_eq!(after(&mut s, "items"), "1/หนึ่ง/x,;2.5/สอง/; 200 https://api.example.com/items");
    at(&mut s, "a/.. b");
    assert_eq!(after(&mut s, "one"), "3/สาม/y,z,");
    assert_eq!(after(&mut s, "send"), "POST /items/new [a/.. b] [application/json] {\"id\":7,\"ชื่อ\":\"a/.. b\",\"tags\":[\"a\",\"b\"]} 200");
    assert_eq!(after(&mut s, "put"), "PUT /note [] [text/plain; charset=utf-8] คำ a/.. b");
}

#[test]
fn what_goes_wrong_can_be_shown() {
    let server = server();
    let mut s = open_routed(&net::APP, &[(API, &server.at)]);
    assert_eq!(after(&mut s, "one"), "http 404: The server could not do what was asked");
    at(&mut s, "bad");
    assert_eq!(after(&mut s, "one"), "mismatch 0: The data does not match what this version of the app expects");
    at(&mut s, "cut");
    assert_eq!(after(&mut s, "one"), "bad_answer 0: The server's answer could not be read");
    at(&mut s, "ก");
    assert_eq!(after(&mut s, "send"), "bad_header 0: The headers of the request cannot be used");
    assert_eq!(after(&mut s, "impatient"), "timeout 0: The server did not answer in time");
    // Whatever somebody types, only declared places are asked.
    let no = "denied 0: This app does not have permission to do this";
    for to in ["https://example.com", "https://api.example.com.evil.example/", "http://api.example.com/", "https://api.example.com:444/"] {
        at(&mut s, to);
        assert_eq!(after(&mut s, "anywhere"), no, "{to}");
    }
    at(&mut s, "https://api.example.com@evil.example/");
    assert_eq!(after(&mut s, "anywhere"), "bad_address 0: This web address cannot be used");
    at(&mut s, "https://api.example.com/");
    assert_eq!(after(&mut s, "anywhere"), "hello");
}

#[test]
fn a_slow_server_does_not_hold_the_window_and_can_be_cancelled() {
    let server = server();
    let mut s = open_routed(&net::APP, &[(API, &server.at)]);
    s.click("slow");
    let mut worst = Duration::ZERO;
    for i in 0..50 {
        let start = Instant::now();
        at(&mut s, &format!("typing {i}"));
        s.poll_native();
        worst = worst.max(start.elapsed());
    }
    assert!(worst.as_millis() < 100, "{worst:?}");
    let start = Instant::now();
    s.click("cancel");
    assert!(s.wait_native(1000));
    assert_eq!(log(&s), "cancelled 0: Cancelled");
    assert!(start.elapsed().as_millis() < 100, "{:?}", start.elapsed());
}

/// The same app, as if somebody had taken the rights out of it.
#[test]
fn without_the_right_nothing_leaves() {
    let server = server();
    let bare = App { permissions: &["network:http://127.0.0.1:47831"], ..net::APP };
    let mut s = open_routed(&bare, &[(API, &server.at)]);
    assert!(s.text().contains("first:denied"));
    for b in ["items", "one", "send", "put", "slow"] {
        assert_eq!(after(&mut s, b), "denied 0: This app does not have permission to do this", "{b}");
    }
    assert_eq!(server.count(), 0);
}

#[test]
fn closing_while_asking() {
    let server = server();
    let mut s = open_routed(&net::APP, &[(API, &server.at)]);
    s.click("slow");
    std::thread::sleep(Duration::from_millis(100));
    let start = Instant::now();
    s.close();
    assert!(start.elapsed().as_millis() < 300, "{:?}", start.elapsed());
}
