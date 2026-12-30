//! `async`, `await`, `try` and `useRef`. What `cases.ts` says here is what Node makes of the same file.
use recur_runtime::Session;
use recur_tests::*;

fn log(s: &Session) -> String {
    s.text().lines().find_map(|l| l.strip_prefix("log:")).unwrap().to_string()
}
/// Clicks, and lets a second go by in small steps.
#[track_caller]
fn after(s: &mut Session, button: &str, now: &mut f64) -> String {
    s.click("clear");
    s.click(button);
    for _ in 0..100 {
        *now += 10.0;
        s.tick(*now);
        assert!(s.wait_native(10_000));
    }
    log(s)
}

#[test]
fn it_runs_in_the_order_that_javascript_does() {
    let mut s = open(&waiting::APP);
    let mut now = 0.0;
    for (button, want) in [
        ("order", "1|2|5|3 1.5|4|"),
        ("values", "small 4|big 40|16|10|6,8|2+5+4|"),
        ("branch 0", "n0 none|"),
        ("branch 1", "under|small 2|n1|n1 end|"),
        ("branch 3", "over|6|small 6|n3|n3 end|"),
        ("branch 6", "over|n6 far|"),
        ("careful ok", "try|got 2|no harm|inner end|finally|after|late|"),
        ("careful return", "try|finally|early|"),
        ("careful throw", "try|caught thrown|finally|from catch|"),
        ("careful fail", "try|caught failed|finally|after|late|"),
        ("careful inner", "try|got 2|inner inside|inner end|caught again|finally|after|late|"),
        ("lost", "clean|lost lost|"),
        ("together", "2 small 6 2.5|3|2|1|1,4,9|all first|"),
        ("count", "3|2|1|go|"),
        ("own", "1|1|late|again late|"),
        ("rounds", "of 1 1|of 3 4|while 2|while 0|do 2|do 3|0-5,2-3 05,14,23|x1|y1|y2|end 4|"),
        ("guarded", "fine 0|finally 0|finally 1|caught two|finally 2|finally 3|in 1|in 2|out|after|"),
        ("many", "p|q|many 5|"),
        ("search 1", "1|11|21|none after 3|"),
        ("search 9", "1|11|21|none after 3|"),
        ("chosen a", "ab a|a no label|"),
        ("chosen b", "ab b|b no label|"),
        ("chosen c", "c early|"),
        ("chosen d", "returned|"),
        ("chosen e", "e other|"),
        ("changed if", "null after if|"),
        ("changed loop", "null after loop|"),
        ("changed try", "null after try|"),
        ("changed none", "WORD|"),
    ] {
        assert_eq!(after(&mut s, button, &mut now), want, "{button}");
    }
}

#[test]
fn files_can_be_waited_for() {
    let mut s = open(&waiting::APP);
    let mut now = 0.0;
    assert!(s.text().contains("still หนึ่ง"), "{}", s.text());
    assert_eq!(log(&s), "loaded|");
    assert_eq!(after(&mut s, "files", &mut now), "คำ|a.txt,items.json|not_found The file was not found 0|");
}

#[test]
fn what_is_missing_is_missing_after_reading_too() {
    let mut s = open(&waiting::APP);
    let want = concat!(
        r#"[{"id":1,"parent":null,"due":null,"tags":["x",null]},{"id":2,"parent":{"id":1,"note":"in","parent":null,"due":null,"tags":["x",null]},"due":0,"both":3}]|"#,
        "1 - - - - 2,2 - in 0 3 -|3 true true|",
    );
    let got = after(&mut s, "gaps", &mut 0.0);
    // The last one lacks a field that has to be there.
    assert_eq!(got, format!("{want}mismatch|"));
}

#[test]
fn what_nobody_catches_goes_to_the_log() {
    let d = folder();
    let mut s = open_in(&waiting::APP, &d);
    let mut now = 0.0;
    assert_eq!(after(&mut s, "dropped", &mut now), "clean|");
    s.close();
    let log = std::fs::read_to_string(d.join("recur-waiting/logs/app.log")).unwrap();
    assert!(log.contains("async function failed and nothing caught it"), "{log}");
    assert!(log.contains("lost"), "written in the source: {log}");
}

#[test]
fn a_ref_keeps_its_value_without_drawing() {
    let mut s = open(&waiting::APP);
    let mut now = 0.0;
    assert_eq!(after(&mut s, "keep", &mut now), "1 a1! 1|");
    assert_eq!(after(&mut s, "keep", &mut now), "2 a1!a2! 2|");
    // Three clicks in a row: only the last one goes on after its wait.
    s.click("clear");
    for _ in 0..3 {
        s.click("late");
        now += 5.0;
        s.tick(now);
    }
    assert_eq!(log(&s), "");
    for _ in 0..10 {
        now += 10.0;
        s.tick(now);
    }
    assert_eq!(log(&s), "last 5|");
}
