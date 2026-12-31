//! The components of `recur/ui` that open, choose, sort and move.
use recur_runtime::Session;
use recur_tests::{kit, open};

fn start() -> Session {
    let mut s = open(&kit::APP);
    s.set_calm(true);
    s
}
fn has(s: &Session, text: &str) -> bool {
    s.text().contains(text)
}

#[test]
fn a_menu_is_used_by_keyboard() {
    let mut s = start();
    s.press("Tab");
    assert_eq!(s.focused(), "Options");
    s.press("Enter");
    s.press("ArrowDown");
    assert_eq!(s.focused(), "Rename");
    // Over what is locked, and around the end.
    s.press("ArrowDown");
    assert_eq!(s.focused(), "Loud");
    s.press("ArrowDown");
    s.press("Enter");
    assert!(has(&s, "Last: rename") && !has(&s, "Locked"));
    assert_eq!(s.focused(), "Options");
    s.press("Enter");
    s.press("Escape");
    assert!(!has(&s, "Rename"));
    assert_eq!(s.focused(), "Options");
    // A click beside it closes it too, and does nothing else.
    s.click("Options");
    s.pointer_moved(650.0, 650.0);
    s.pointer_down();
    s.pointer_up();
    assert!(!has(&s, "Rename"));
}

#[test]
fn what_opens_stays_beside_its_button() {
    let mut s = start();
    let [x, y, _, h] = s.box_bounds("Options").unwrap();
    s.click("Options");
    let menu = s.bounds("Rename").unwrap();
    assert!(menu[0] >= x && menu[1] > y + h && menu[1] < y + h + 40.0, "{menu:?}");
    s.press("Escape");
    // Where there is no room below, it opens above.
    s.resize((700.0, y + h + 30.0));
    s.click("Options");
    assert!(s.bounds("Loud").unwrap()[1] < y, "{:?}", s.bounds("Loud"));
}

/// The panel is 442 wide, so it has to move to the left of its button.
#[test]
fn what_opens_stays_in_the_window() {
    let mut s = start();
    s.resize((600.0, 700.0));
    s.click("Places");
    s.tick(500.0);
    // Its second column is 210 wide.
    let x = s.box_bounds("Budget").unwrap()[0];
    assert!(x > 300.0 && x + 200.0 < 600.0, "{x} {:?}", s.box_bounds("Places"));
    s.click("Budget");
    assert!(has(&s, "Last: budget"));
}

#[test]
fn a_list_chooses() {
    let mut s = start();
    s.click("Banana");
    assert_eq!(s.focused(), "Banana");
    s.click("Cherry");
    assert!(has(&s, "Apple"), "what cannot be chosen closes nothing");
    s.press("End");
    s.press("Enter");
    assert!(has(&s, "Mango") && !has(&s, "Banana"));
    // By typing.
    s.click("Select");
    s.type_keys("ph");
    assert!(has(&s, "Phuket") && !has(&s, "Krabi"));
    s.press("Enter");
    assert!(has(&s, "Phuket") && !has(&s, "Bangkok"));
}

#[test]
fn an_alert_dialog_waits_for_an_answer() {
    let mut s = start();
    s.click("Ask");
    s.pointer_moved(5.0, 5.0);
    s.pointer_down();
    s.pointer_up();
    assert!(has(&s, "Sure?"));
    s.press("Escape");
    assert!(!has(&s, "Sure?"));
    assert_eq!(s.focused(), "Ask");
    s.click("Ask");
    s.click("Delete");
    assert!(has(&s, "Last: deleted") && !has(&s, "Sure?"));
    assert_eq!(s.focused(), "Ask");
}

#[test]
fn a_calendar_goes_from_day_to_day() {
    let mut s = start();
    s.click("15");
    // Into the next month and back, and a shorter month keeps the day in it.
    for (key, day) in [("ArrowDown", "22.1."), ("ArrowDown", "29.1."), ("ArrowRight", "30.1."), ("PageDown", "28.2."), ("ArrowRight", "1.3."), ("ArrowLeft", "28.2.")] {
        s.press(key);
        s.press("Enter");
        assert!(has(&s, day), "{key}: {}", s.text());
    }
    assert!(has(&s, "February 2026"));
}

#[test]
fn a_code_takes_only_digits() {
    let mut s = start();
    s.click("Code");
    s.press("Tab");
    s.type_keys("1a2 345");
    assert!(has(&s, "Code: 1234"), "{}", s.text());
    s.press("Backspace");
    assert!(has(&s, "Code: 123"));
}

#[test]
fn a_table_sorts_searches_and_has_pages() {
    let mut s = start();
    s.click("Table");
    let order = |s: &Session| {
        let mut at: Vec<_> = ["Ann", "Bo", "Cy", "Dee"].iter().filter_map(|n| Some((s.bounds(n)?[1], *n))).collect();
        at.sort_by(|a, b| a.0.total_cmp(&b.0));
        at.iter().map(|a| a.1).collect::<Vec<_>>().join(" ")
    };
    assert_eq!(order(&s), "Ann Bo Cy");
    s.click("Nights");
    assert_eq!(order(&s), "Bo Ann Dee");
    s.click("Nights");
    assert_eq!(order(&s), "Cy Dee Ann");
    s.click("Next");
    assert_eq!(order(&s), "Bo");
    s.click("Bo");
    assert!(has(&s, "Last: row 1"), "its place among all of them");
    s.click_field("Search");
    s.type_keys("bang");
    assert_eq!(order(&s), "Dee Ann");
    s.type_keys("x");
    assert!(has(&s, "Nothing found"));
}

#[test]
fn a_chart_moves_to_new_numbers() {
    let mut s = open(&kit::APP);
    s.click("Charts");
    // The number stands on its bar.
    let bar = |s: &Session| s.bounds("23").or(s.bounds("47")).unwrap()[1];
    let mut now = 0.0;
    let mut settle = |s: &mut Session| {
        let mut seen = vec![bar(s)];
        for _ in 0..100 {
            std::thread::sleep(std::time::Duration::from_millis(16));
            now += 16.0;
            s.tick(now);
            seen.push(bar(s));
        }
        seen
    };
    let up = settle(&mut s);
    assert!(up[0] > up[100] + 50.0 && up.windows(2).all(|w| w[1] <= w[0]), "{up:?}");
    assert_eq!(up[90], up[100]);
    let half = s.bounds("11").unwrap()[1];
    s.click("Change");
    settle(&mut s);
    // 11 of 47 is lower than 11 of 23.
    assert!(s.bounds("11").unwrap()[1] > half + 20.0);
    // At once for people who asked for less movement.
    s.set_calm(true);
    s.click("Change");
    assert_eq!(bar(&s), up[100]);
}

#[test]
fn a_message_goes_away_by_itself() {
    let mut s = start();
    s.tick(0.0);
    s.click("Save");
    assert!(has(&s, "Saved"));
    s.click("Undo");
    assert!(has(&s, "Undone"));
    s.pointer_moved(5.0, 5.0);
    for t in 1..80 {
        s.tick(t as f64 * 100.0);
    }
    assert!(!has(&s, "Saved") && !has(&s, "Undone"));
}

#[test]
fn titles_open_one_at_a_time() {
    let mut s = start();
    s.click("Help");
    s.click("Where?");
    assert!(has(&s, "Here."));
    s.click("When?");
    for t in 0..20 {
        s.tick(t as f64 * 50.0);
    }
    assert!(has(&s, "Now.") && !has(&s, "Here."));
}
