use recur_runtime::Session;
use recur_tests::*;

fn out(s: &Session) -> String {
    s.text().lines().find_map(|l| l.strip_prefix("out:")).unwrap().to_string()
}

#[track_caller]
fn run_btn(s: &mut Session, button: &str, now: &mut f64) -> String {
    s.click(button);
    for _ in 0..40 {
        *now += 10.0;
        s.tick(*now);
        assert!(s.wait_native(10_000));
    }
    out(s)
}

#[test]
fn promise_race_then_catch_finally_and_for_in() {
    let mut s = open(&async_ref_forin::APP);
    let mut now = 0.0;

    assert_eq!(run_btn(&mut s, "race", &mut now), "race:fast|first-fail");
    assert_eq!(run_btn(&mut s, "resolve-reject", &mut now), "res:42|unwrapped|denied");
    assert_eq!(
        run_btn(&mut s, "chains", &mut now),
        "chain:13|HI|handled:oops|fallback:net|async:db|quiet|kept|kept-err|f1,f2"
    );
    assert_eq!(run_btn(&mut s, "waits", &mut now), "waits:caught,last,in finally,2");
    assert_eq!(run_btn(&mut s, "for-in", &mut now), "forin:id,title,tag|id,note");
}

#[test]
fn ref_prop_forwards_to_host_element() {
    let mut s = open(&async_ref_forin::APP);
    s.click("focus-first");
    s.type_keys("hello");
    assert!(s.text().contains("first:hello"), "{}", s.text());
}
