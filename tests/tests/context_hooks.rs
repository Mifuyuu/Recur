use recur_runtime::Session;
use recur_tests::*;

#[track_caller]
fn expect(s: &Session, lines: &[&str]) {
    let text = s.text();
    for l in lines {
        assert!(text.lines().any(|line| line == *l), "missing {l:?} in:\n{text}");
    }
}

#[test]
fn context_providers_nesting_and_nullable_override() {
    let mut s = open(&context_hooks::APP);
    expect(&s, &[
        "default:light",
        "outer:dark",
        "inner:sepia",
        "after:dark",
        "direct:contrast",
        "user-outer:Ada",
        "user-null:guest",
    ]);

    // Switching provider state updates outer, after, and nested hook consumers without affecting inner/default/direct.
    s.click("switch-theme");
    expect(&s, &[
        "default:light",
        "outer:nord",
        "inner:sepia",
        "after:nord",
        "direct:contrast",
    ]);
}

#[test]
fn custom_hooks_isolate_state_and_run_effect_cleanups() {
    let mut s = open(&context_hooks::APP);
    expect(&s, &[
        "counters:1:10:2",
        "logs:mount:panel:dark:1",
    ]);

    // Two calls to useCounter keep independent state slots.
    s.click("inc-a");
    s.click("inc-a");
    s.click("inc-b");
    expect(&s, &["counters:3:11:6"]);

    s.click("reset-a");
    expect(&s, &["counters:1:11:2"]);

    // Changing context re-runs the custom hook's useEffect cleanup and increments its useRef counter.
    s.click("switch-theme");
    expect(&s, &["logs:mount:panel:dark:1,cleanup:panel:dark,mount:panel:nord:2"]);

    // Unmounting the component using useTracked runs its custom hook effect cleanup.
    s.click("toggle-panel");
    expect(&s, &["logs:mount:panel:dark:1,cleanup:panel:dark,mount:panel:nord:2,cleanup:panel:nord"]);
    assert!(!s.text().contains("tracked:"), "panel should be unmounted:\n{}", s.text());

    // Re-mounting starts a fresh hook instance (runs ref resets to 1) and runs effect mount again.
    s.click("toggle-panel");
    expect(&s, &[
        "tracked:nord:1",
        "logs:mount:panel:dark:1,cleanup:panel:dark,mount:panel:nord:2,cleanup:panel:nord,mount:panel:nord:1",
    ]);
}

#[test]
fn hooks_run_in_the_order_of_react() {
    let mut s = open(&context_hooks::APP);
    expect(&s, &["own:light"]);
    s.click("toggle-order");
    expect(&s, &["order: child 1 hook 3"]);
    s.click("toggle-order");
    expect(&s, &["order: child 1 hook 3 -1 -hook -3 -child"]);
}
