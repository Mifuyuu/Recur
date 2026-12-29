use recur_runtime::Session;
use recur_tests::*;

fn has(s: &Session, line: &str) -> bool {
    s.text().lines().any(|l| l == line)
}
#[track_caller]
fn expect(s: &Session, lines: &[&str]) {
    for l in lines {
        assert!(has(s, l), "missing {l:?} in:\n{}", s.text());
    }
}

#[test]
fn use_memo_caches_until_dependencies_change() {
    let mut s = open(&hooks::APP);
    expect(&s, &["memo 4 v2 runs 1 empty 0", "other 0"]);
    // Changing unrelated state must not recompute useMemo.
    s.click("bump other");
    s.click("bump other");
    expect(&s, &["memo 4 v2 runs 1 empty 0", "other 2"]);
    // Changing a dependency recomputes once.
    s.click("bump a");
    expect(&s, &["memo 6 v3 runs 2 empty 0"]);
}

#[test]
fn use_callback_keeps_identity_until_dependencies_change() {
    let mut s = open(&hooks::APP);
    expect(&s, &["cb effects 1", "cb result 20"]);
    // Unrelated render keeps the exact callback reference so the child effect does not re-run.
    s.click("bump other");
    expect(&s, &["cb effects 1", "cb result 20"]);
    // Changing `a` produces a new callback and triggers the child effect.
    s.click("bump a");
    expect(&s, &["cb effects 2", "cb result 30"]);
}

#[test]
fn use_reducer_handles_dispatches_lazy_init_and_latest_closure() {
    let mut s = open(&hooks::APP);
    expect(&s, &["count 1", "box 30 seed-3", "scaled 0", "dispatch effects 1"]);
    // Sequential dispatches in one click accumulate.
    s.click("add 3");
    expect(&s, &["count 4"]);
    // Passed to a child component as a function prop.
    s.click("child +5");
    expect(&s, &["count 9"]);
    // Reset action.
    s.click("reset count");
    expect(&s, &["count 0"]);
    // 3-arg lazy initializer runs only once across renders.
    s.click("box +7");
    s.click("bump other");
    expect(&s, &["box 37 seed-3"]);
    // Dispatch stored in a ref from render 1 still uses the latest reducer closure (`a` is now 3).
    s.click("bump a");
    s.click("scale via ref");
    expect(&s, &["scaled 3", "dispatch effects 1"]);
}
