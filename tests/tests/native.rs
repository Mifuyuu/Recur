//! Files and native commands from the side of an app written in TypeScript.
use recur_runtime::{App, Session};
use recur_tests::*;

/// Clicks and waits for the answer. Gives back what the app wrote down, and clears it.
#[track_caller]
fn after(s: &mut Session, button: &str) -> String {
    s.click(button);
    assert!(s.wait_native(10_000));
    let t = s.text();
    let l = t.lines().find_map(|l| l.strip_prefix("log:")).unwrap().trim().trim_end_matches('|').trim().to_string();
    s.click("clear");
    l
}
fn name(s: &mut Session, n: &str) {
    s.click_field("name");
    s.press("ctrl+a");
    s.set_clipboard(n);
    s.press("ctrl+v");
}

#[test]
fn text_files() {
    let mut s = open(&native::APP);
    assert_eq!(after(&mut s, "read"), "not_found: The file was not found");
    assert_eq!(after(&mut s, "write"), "written");
    assert_eq!(after(&mut s, "read"), "read words for a.txt false");
    name(&mut s, "โฟลเดอร์/ข.txt");
    assert_eq!(after(&mut s, "write"), "written");
    assert_eq!(after(&mut s, "list"), "files a.txt,โฟลเดอร์/ข.txt");
    assert_eq!(after(&mut s, "delete"), "deleted");
    assert_eq!(after(&mut s, "delete"), "not_found: The file was not found");
    assert_eq!(after(&mut s, "list"), "files a.txt");
    // Names typed by whoever uses the app get no further than the app's folder.
    for n in ["../../secret", "/etc/passwd", "C:\\x", "NUL", "a:b"] {
        name(&mut s, n);
        for b in ["read", "write", "delete"] {
            assert_eq!(after(&mut s, b), "bad_name: This file name cannot be used", "{b} {n}");
        }
    }
}

const TREE: &str = "root/1.5/ต้นไม้/ใบ \"หนึ่ง\":false[kid/-0.1/ลูก/[]]";

#[test]
fn typed_data_comes_back_the_same() {
    let d = folder();
    let mut s = open_in(&native::APP, &d);
    assert_eq!(after(&mut s, "save tree"), "saved");
    assert_eq!(after(&mut s, "load tree"), TREE);
    let file = std::fs::read_to_string(d.join("recur-test/files/tree.json")).unwrap();
    assert!(file.starts_with("{\"type\":\"root\",\"size\":1.5,\"leaves\":[{\"text\":\"ใบ \\\"หนึ่ง\\\"\",\"ok\":false}]"), "{file}");
    // Fields in another order, more of them, and spaces, as other programs may write them.
    std::fs::write(d.join("recur-test/files/tree.json"), "{ \"more\": {\"x\":[1,{}]}, \"ชื่อ\": \"ก\", \"children\": [], \"leaves\": [],\n \"size\": 2e1, \"type\": \"t\" }").unwrap();
    assert_eq!(after(&mut s, "load tree"), "t/20/ก/[]");
    assert_eq!(after(&mut s, "odd numbers"), "NaN,NaN,0.1");
}

#[test]
fn an_app_can_take_over_the_data_of_its_older_self() {
    let mut s = open(&native::APP);
    assert_eq!(after(&mut s, "save old"), "");
    assert_eq!(after(&mut s, "load new"), "old 1");
    assert_eq!(after(&mut s, "load new"), "old 1", "looking does not change the file");
}

#[test]
#[cfg_attr(feature = "live", ignore = "calls Rust code of the app")]
fn native_commands_take_and_give_typed_values() {
    let mut s = open(&native::APP);
    let t = "root!/1.5/ต้นไม้/ใบ \"หนึ่ง\":false,ต้นไม้:true[kid/-0.1/ลูก/[]]";
    assert_eq!(after(&mut s, "echo"), format!("{t} and {t}"));
    assert_eq!(after(&mut s, "nothing"), "nothing done");
    assert_eq!(after(&mut s, "error"), "no_luck: ไม่สำเร็จ: ปกติ");
    assert_eq!(after(&mut s, "panic"), "crashed: This task stopped because of an error in its code");
    assert_eq!(after(&mut s, "count"), "sent 1000");
    assert!(s.text().contains("events 1000 sum 500500"), "{}", s.text());
}

#[test]
#[cfg_attr(feature = "live", ignore = "calls Rust code of the app")]
fn after_cancelling_there_is_one_answer_and_no_more_events() {
    let mut s = open(&native::APP);
    s.click("count");
    // Not one event is taken before that. The command waits once 64 of its 1,000 are unread, so it cannot
    // be done already, however slow this computer is.
    s.click("cancel");
    let before = s.text().lines().skip_while(|l| !l.starts_with("events")).take(4).collect::<Vec<_>>().join(" ");
    assert!(s.wait_native(5000));
    assert_eq!(s.text().lines().skip_while(|l| !l.starts_with("events")).take(4).collect::<Vec<_>>().join(" "), before);
    assert!(s.text().contains("cancelled: Cancelled |"), "{}", s.text());
    s.click("clear");
    // A command that does not listen runs on, but its result is not taken for an answer.
    s.click("deaf");
    std::thread::sleep(std::time::Duration::from_millis(30));
    assert_eq!(after(&mut s, "cancel"), "cancelled: Cancelled");
    assert_eq!(after(&mut s, "cancel"), "", "cancelling something finished does nothing");
}

/// The same app, as if somebody had taken the rights out of it or put other code in.
#[test]
#[cfg_attr(feature = "live", ignore = "calls Rust code of the app")]
fn without_the_right_every_call_is_refused() {
    let d = folder();
    let bare = App { permissions: &[], ..native::APP };
    let mut s = open_in(&bare, &d);
    let no = "denied: This app does not have permission to do this";
    for b in ["read", "write", "delete", "list", "save tree", "load tree", "echo", "count", "nothing"] {
        assert_eq!(after(&mut s, b), no, "{b}");
    }
    s.close();
    assert!(!d.join("recur-test/files").exists(), "nothing was made");
    let reader = App { permissions: &["files:read", "command:nothing"], ..native::APP };
    let mut s = open_in(&reader, &d);
    assert_eq!(after(&mut s, "write"), no);
    assert_eq!(after(&mut s, "delete"), no);
    assert_eq!(after(&mut s, "echo"), no);
    assert_eq!(after(&mut s, "read"), "not_found: The file was not found");
    assert_eq!(after(&mut s, "nothing"), "nothing done");
}

#[test]
fn closing_runs_cleanups_and_finishes_their_saves() {
    let d = folder();
    let mut s = open_in(&native::APP, &d);
    s.click("count");
    s.click("deaf");
    s.click("write");
    let start = std::time::Instant::now();
    assert_eq!(s.close(), Default::default());
    assert!(start.elapsed().as_millis() < 1500);
    assert_eq!(std::fs::read_to_string(d.join("recur-test/files/last.txt")).unwrap(), "ปิดแล้ว");
    assert_eq!(std::fs::read_to_string(d.join("recur-test/files/a.txt")).unwrap(), "words for a.txt");
}

#[test]
#[cfg_attr(feature = "live", ignore = "calls Rust code of the app")]
fn the_log_file_hides_what_was_typed() {
    let d = folder();
    let mut s = open_in(&native::APP, &d);
    name(&mut s, "สมชาย ใจดี");
    s.click("console");
    after(&mut s, "error");
    s.close();
    let log = std::fs::read_to_string(d.join("recur-test/logs/app.log")).unwrap();
    assert!(log.contains("info ชื่อ [10 characters hidden] 42 [13 characters hidden] true จบ"), "{log}");
    assert!(log.contains("boom failed: no_luck") && !log.contains("ปกติ") && !log.contains("สมชาย"), "{log}");
}

#[test]
#[cfg_attr(feature = "live", ignore = "calls Rust code of the app")]
fn counting_primes_with_progress_and_cancel() {
    let mut s = open(&primes::APP);
    let line = |s: &Session, w: &str| s.text().lines().any(|l| l.contains(w));
    let set = |s: &mut Session, n: &str| {
        s.press("Tab");
        s.press("ctrl+a");
        s.type_keys(n);
    };
    set(&mut s, "100000");
    s.press("Enter");
    assert!(s.wait_native(20_000));
    assert!(line(&s, "มี 9592 ตัว"), "{}", s.text());
    s.press("ctrl+a");
    s.type_keys("4000000000");
    s.press("Enter");
    let start = std::time::Instant::now();
    while !line(&s, "เจอแล้ว") {
        s.poll_native();
        assert!(start.elapsed().as_secs() < 10);
    }
    s.click("กดแล้ว 0 ครั้ง");
    assert!(line(&s, "กดแล้ว 1 ครั้ง"));
    s.click("ยกเลิก");
    assert!(s.wait_native(2000), "cancelling takes effect soon");
    assert!(line(&s, "ยกเลิกแล้ว"));
}
