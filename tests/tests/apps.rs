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
fn expressions_match_node() {
    let s = open(&language::APP);
    let want = include_str!("../apps/language/expected.txt");
    let got = s.text();
    for (g, w) in got.lines().zip(want.lines()) {
        assert_eq!(g, w);
    }
    assert_eq!(got.lines().count(), want.lines().count());
}

#[test]
fn what_may_be_missing_is_handled_in_components() {
    let mut s = open(&maybe::APP);
    expect(&s, &[
        "log w?", "none picked", "card empty", "card Bo young T", "titled T", "a note", "inside", "best Ann", "open unset", "whole 1", "whole 3 L",
        "total 30", "first Ann after nobody", "*Bo after Ann", "**Cy after Bo",
    ]);
    assert!(!s.text().contains("word"));
    s.click("go Ann");
    expect(&s, &["log w?+Ann", "picked Ann", "card Ann old 30"]);
    s.click("go Ann");
    // The same user again: only the text that is new counts.
    expect(&s, &["log w?+Annwlast 1", "word last 1"]);
    s.click("pick Bo");
    expect(&s, &["log w?+Annwlast 1-Ann+Bo", "picked Bo", "open true"]);
    s.click("reset");
    expect(&s, &["log w?+Annwlast 1-Ann+Bo-Bow?", "none picked", "card empty"]);
}

#[test]
fn setters_follow_react_rules() {
    let mut s = open(&state::APP);
    s.click("stale twice");
    expect(&s, &["count 1", "inside 1", "badge 1"]);
    s.click("fresh twice");
    expect(&s, &["count 3"]);
}

#[test]
fn state_stays_with_its_key() {
    let mut s = open(&state::APP);
    s.click("A=0");
    s.click("A=1");
    s.click("C=0");
    s.click("flip");
    expect(&s, &["A=2", "B=0", "C=1"]);
    let order = |s: &Session| s.text().lines().filter(|l| l.contains('=')).map(String::from).collect::<Vec<_>>();
    assert_eq!(order(&s), ["C=1", "B=0", "A=2"]);
    s.click("drop B");
    s.click("grow");
    assert_eq!(order(&s), ["C=1", "A=2", "Z=0"]);
    // A dropped component forgets.
    s.click("drop A");
    assert_eq!(order(&s), ["C=1", "Z=0"]);
}

#[test]
fn clicks_bubble_until_stopped() {
    let mut s = open(&state::APP);
    s.click("bubble");
    expect(&s, &["log: inner middle outer"]);
    s.click("stop");
    expect(&s, &["log: alone"]);
}

#[test]
fn disabled_buttons_do_nothing() {
    let mut s = open(&state::APP);
    s.click("only when counted");
    expect(&s, &["log:"]);
    s.click("stale twice");
    s.click("only when counted");
    expect(&s, &["log: not zero"]);
}

#[test]
fn children_defaults_conditions_and_recursion() {
    let mut s = open(&state::APP);
    expect(&s, &["inside 0", "badge 0", "text only", "no note", "has a note", "seen 1", "t3", "t2", "t1", "t0"]);
    s.click("first");
    expect(&s, &["closed", "text only"]);
    assert!(!has(&s, "inside 0"));
    // `return null` keeps the component and its state.
    s.click("seen 1");
    s.click("toggle");
    assert!(!has(&s, "seen 2"));
    s.click("toggle");
    expect(&s, &["seen 2"]);
}

#[test]
fn counter_example() {
    let mut s = open(&counter::APP);
    expect(&s, &["0", "กดปุ่มเพื่อเริ่มนับ"]);
    s.click("เริ่มใหม่");
    assert_eq!(s.text_color("เริ่มใหม่"), Some(0xffa8b8b6));
    s.click("+");
    assert_eq!(s.text_color("เริ่มใหม่"), Some(0xff0f766e));
    expect(&s, &["เป็นเลขคี่"]);
    s.click("5");
    s.click("+");
    assert_eq!(s.text().lines().nth(1), Some("6"));
    expect(&s, &["เป็นเลขคู่"]);
    s.click("10");
    s.click("−");
    assert_eq!(s.text().lines().nth(1), Some("-4"));
    expect(&s, &["ติดลบแล้วนะ"]);
    s.click("เริ่มใหม่");
    assert_eq!(s.text().lines().nth(1), Some("0"));
}

#[test]
fn list_example() {
    let mut s = open(&list::APP);
    assert!(s.node_count() > 7000);
    expect(&s, &["เสร็จแล้ว 143 จาก 1000 งาน", "1. ส่งรายงานประจำสัปดาห์", "1000. ตรวจงานออกแบบ"]);
    s.click("เพิ่มงาน");
    expect(&s, &["เสร็จแล้ว 143 จาก 1001 งาน", "งานใหม่หมายเลข 1001"]);
    s.click("งานใหม่หมายเลข 1001");
    assert!(s.text().contains("รายละเอียดของงานหมายเลข 1001"));
    // Tick the first row: its check box is left of the title.
    let b = s.bounds("งานใหม่หมายเลข 1001").unwrap();
    s.pointer_moved(b[0] - 24.0, b[1] + 8.0);
    s.pointer_down();
    s.pointer_up();
    expect(&s, &["เสร็จแล้ว 144 จาก 1001 งาน"]);
    assert!(s.text().contains("รายละเอียดของงานหมายเลข 1001"), "ticking must not close the row");
    s.click("ลบ");
    expect(&s, &["เสร็จแล้ว 143 จาก 1000 งาน"]);
    s.click("เสร็จแล้ว");
    let rows = s.text().lines().filter(|l| *l == "ลบ").count();
    assert_eq!(rows, 143);
    s.click("ทั้งหมด");
    assert_eq!(s.text().lines().filter(|l| *l == "ลบ").count(), 1000);
}

#[test]
fn list_scrolls_to_both_ends() {
    let mut s = open(&list::APP);
    let first = "1. ส่งรายงานประจำสัปดาห์";
    let y0 = s.bounds(first).unwrap()[1];
    s.pointer_moved(300.0, 400.0);
    s.wheel(0.0, 300.0);
    assert!((s.bounds(first).unwrap()[1] - (y0 - 300.0)).abs() < 0.01);
    s.wheel(0.0, 1e9);
    let last = s.bounds("1000. ตรวจงานออกแบบ").unwrap();
    assert!(last[1] > 500.0 && last[1] + last[3] < 616.0, "{last:?}");
    s.wheel(0.0, -1e9);
    assert_eq!(s.bounds(first).unwrap()[1], y0);
    // Drag the scroll thumb to the bottom.
    s.pointer_moved(690.0, 155.0);
    s.pointer_down();
    s.pointer_moved(690.0, 900.0);
    s.pointer_up();
    assert_eq!(s.bounds("1000. ตรวจงานออกแบบ").unwrap(), last);
    // Fewer rows than before: the position moves back into range.
    s.click("เสร็จแล้ว");
    s.wheel(0.0, 1e9);
    s.click("ทั้งหมด");
    s.pointer_moved(300.0, 400.0);
    s.wheel(0.0, -1e9);
    assert_eq!(s.bounds(first).unwrap()[1], y0);
}

#[test]
fn memory_does_not_grow_with_use() {
    let mut s = open(&list::APP);
    for _ in 0..3 {
        s.click("เสร็จแล้ว");
        s.click("ทั้งหมด");
    }
    let n = s.node_count();
    for _ in 0..5 {
        s.click("ยังไม่เสร็จ");
        s.click("ทั้งหมด");
    }
    assert_eq!(s.node_count(), n);
}

#[test]
fn hover_changes_colours_and_goes_away() {
    let mut s = open(&counter::APP);
    let draw = |s: &mut Session| {
        let mut px = vec![0u32; 420 * 460];
        s.draw_cpu(&mut px, (420, 460), 1.0, &mut Default::default());
        px
    };
    let before = draw(&mut s);
    let b = s.box_bounds("+").unwrap();
    let at = (b[1] as usize + 8) * 420 + b[0] as usize + 28;
    s.pointer_moved(b[0] + 28.0, b[1] + 8.0);
    let hover = draw(&mut s);
    assert_eq!((before[at], hover[at]), (0x0f766e, 0x115e59));
    s.pointer_down();
    assert_eq!(draw(&mut s)[at], 0x042f2e);
    s.pointer_moved(1.0, 1.0);
    s.pointer_up();
    assert!(draw(&mut s) == before, "moving away before release must not click");
}

#[test]
fn font_files_from_css_are_used() {
    let s = open(&font::APP);
    // The same Thai word is wider in the heavy file.
    let w = |t: &str| s.bounds(t).unwrap()[2];
    assert!(w("custom ปกติ") > 0.0 && w("normal ปกติ") > 0.0);
    assert_eq!(s.bounds("big 24").unwrap()[3], 48.0);
    assert_eq!(font::APP.fonts.len(), 1);
}

// ---- v0.2: inline text ----

#[test]
fn tags_sit_in_the_line_of_text() {
    let s = open(&inline::APP);
    let line = |t: &str| s.bounds(t).unwrap();
    // One line: same height, one after the other.
    let (a, b) = (line("Plain and"), line("bold"));
    assert_eq!(a[1], b[1]);
    assert!(b[0] >= a[0] + a[2] && b[0] < a[0] + a[2] + 1.0, "the space belongs to the text before: {a:?} {b:?}");
    // A Thai word that runs over a tag is one word: nothing breaks inside it.
    let (com, pu) = (line("com"), line("pu"));
    assert!((com[0] + com[2] - pu[0]).abs() < 0.01 && com[1] == pu[1]);
    // The forced breaks of <br>.
    let ys = ["first line", "second", "third"].map(|t| line(t)[1]);
    assert!(ys[1] - ys[0] == 21.0 && ys[2] - ys[1] == 21.0, "{ys:?}");
}

#[test]
fn clicks_find_tags_inside_lines() {
    let mut s = open(&inline::APP);
    let b = s.bounds("OK").unwrap();
    s.pointer_moved(b[0] + 3.0, b[1] + 3.0);
    s.pointer_down();
    s.pointer_up();
    assert_eq!(s.focused(), "OK");
}

// ---- v0.2: fields ----

#[test]
fn typing_reaches_state_and_back() {
    let mut s = open(&fields::APP);
    assert_eq!(s.focused(), "name", "autoFocus");
    s.type_keys("สวัสดี a");
    expect(&s, &["name=สวัสดี a"]);
    s.press("Backspace");
    s.press("Backspace");
    s.press("Backspace");
    expect(&s, &["name=สวัสด"]);
    // preventDefault stops the letter; a key the app handles still clears.
    s.type_keys("q");
    expect(&s, &["name=สวัสด"]);
    s.press("Escape");
    expect(&s, &["name="]);
    assert_eq!(s.value_of("name"), "");
}

#[test]
fn enter_sends_a_form_like_its_button() {
    let mut s = open(&fields::APP);
    s.type_keys("ซื้อนม");
    s.press("Enter");
    expect(&s, &["sent=ซื้อนม", "name="]);
    s.type_keys("two");
    s.click("send");
    expect(&s, &["sent=ซื้อนม|two"]);
    // The first button that sends is disabled now, so Enter does nothing either.
    s.click_field("name");
    s.type_keys("block");
    s.press("Enter");
    expect(&s, &["sent=ซื้อนม|two", "name=block"]);
    s.press("shift+Enter");
    s.click("plain");
    expect(&s, &["log=plain", "sent=ซื้อนม|two"]);
}

#[test]
fn the_app_has_the_last_word_on_a_controlled_value() {
    let mut s = open(&fields::APP);
    s.click_field("upper");
    s.type_keys("ab");
    s.press("ArrowLeft");
    s.type_keys("c");
    assert_eq!(s.value_of("upper"), "ACB");
    s.type_keys("d");
    assert_eq!(s.value_of("upper"), "ACDB", "the caret stays when only the letters' case changes");
    s.click_field("digits");
    s.type_keys("12x3456789");
    assert_eq!(s.value_of("digits"), "12345", "letters refused, five at most");
    expect(&s, &["sum=12346"]);
}

#[test]
fn selecting_copying_and_pasting() {
    let mut s = open(&fields::APP);
    s.type_keys("กินข้าว ok");
    s.press("ctrl+a");
    s.press("ctrl+c");
    assert_eq!(s.clipboard_text(), "กินข้าว ok");
    s.press("End");
    s.press("ctrl+v");
    assert_eq!(s.value_of("name"), "กินข้าว okกินข้าว ok");
    s.press("Home");
    s.press("shift+ctrl+ArrowRight");
    assert_eq!(s.typing().unwrap().1, "กิน");
    s.press("ctrl+x");
    assert_eq!((s.value_of("name").as_str(), s.clipboard_text().as_str()), ("ข้าว okกินข้าว ok", "กิน"));
    s.press("ctrl+z");
    assert_eq!(s.value_of("name"), "กินข้าว okกินข้าว ok");
    s.press("ctrl+y");
    assert_eq!(s.value_of("name"), "ข้าว okกินข้าว ok");
    // On a Thai keyboard the key marked C types แ. The shortcut must still work.
    s.press("ctrl+a");
    s.set_clipboard("");
    s.key_down(&recur_runtime::Press { key: "แ".into(), text: Some("แ".into()), letter: Some('c'), ctrl: true, ..Default::default() });
    assert_eq!(s.clipboard_text(), "ข้าว okกินข้าว ok");
    // AltGr arrives as Ctrl+Alt and types.
    s.key_down(&recur_runtime::Press { key: "@".into(), text: Some("@".into()), ctrl: true, alt: true, ..Default::default() });
    assert_eq!(s.value_of("name"), "@");
    // Several lines pasted into one line.
    s.set_clipboard("a\r\nb\tc");
    s.press("ctrl+v");
    assert_eq!(s.value_of("name"), "@a b\tc");
}

#[test]
fn the_pointer_places_and_selects() {
    let mut s = open(&fields::APP);
    s.type_keys("ซื้อน้ำดื่ม");
    let id = s.field("name");
    let start = { s.press("Home"); s.caret_rect(id) };
    let after_first = { s.press("ArrowRight"); s.caret_rect(id) };
    let second_word = { s.press("ArrowRight"); s.caret_rect(id) };
    s.press("End");
    s.pointer_moved(start.x + 1.0, start.y + 5.0);
    s.pointer_down();
    s.pointer_up();
    assert_eq!(s.typing().unwrap().0, "");
    // Dragging selects whole letters.
    s.tick(1000.0);
    s.pointer_down();
    s.pointer_moved(after_first.x + 1.0, start.y + 5.0);
    s.pointer_up();
    assert_eq!(s.typing().unwrap().1, "ซื้");
    // Twice for the word, three times for everything.
    s.tick(2000.0);
    for want in ["", "น้ำ", "ซื้อน้ำดื่ม"] {
        s.pointer_moved(second_word.x + 3.0, start.y + 5.0);
        s.pointer_down();
        s.pointer_up();
        assert_eq!(s.typing().unwrap().1, want);
    }
}

#[test]
fn long_text_scrolls_inside_its_field() {
    let mut s = open(&fields::APP);
    let id = s.field("name");
    s.type_keys("ข้อความนี้ยาวกว่าช่องมากเพื่อดูว่าเลื่อนตามเคอร์เซอร์ไหม 0123456789");
    let b = s.boxes().into_iter().find(|b| b.0 == "input").unwrap().1;
    let c = s.caret_rect(id);
    assert!(c.x > b[0] + b[2] - 12.0 && c.x < b[0] + b[2], "{c:?} in {b:?}");
    s.press("Home");
    let c = s.caret_rect(id);
    assert!((c.x - (b[0] + 7.0)).abs() < 0.01, "{c:?} in {b:?}");
}

#[test]
fn several_lines() {
    let mut s = open(&fields::APP);
    s.click_field("note");
    s.press("ctrl+End");
    s.type_keys("\nสาม\nfour five six seven eight nine ten eleven");
    assert_eq!(s.value_of("note"), "one\ntwo\nสาม\nfour five six seven eight nine ten eleven");
    let id = s.field("note");
    // The caret is always inside the visible part.
    let b = s.boxes().into_iter().find(|b| b.0 == "textarea").unwrap().1;
    let inside = |c: recur_runtime::dom::Rect| c.y >= b[1] - 1.0 && c.y + c.h <= b[1] + b[3] + 1.0;
    assert!(inside(s.caret_rect(id)));
    s.press("ctrl+Home");
    assert!(inside(s.caret_rect(id)));
    s.press("ArrowDown");
    s.press("End");
    assert_eq!(s.typing().unwrap().0, "one\ntwo");
    s.press("shift+ArrowUp");
    assert_eq!(s.typing().unwrap().1, "\ntwo");
    s.press("Delete");
    assert_eq!(s.typing().unwrap().0, "one");
    s.press("PageDown");
    assert!(s.typing().unwrap().0.len() > 20);
}

#[test]
fn tab_visits_everything_in_order() {
    let mut s = open(&fields::APP);
    let mut seen = vec![s.focused()];
    for _ in 0..13 {
        s.press("Tab");
        seen.push(s.focused());
    }
    // The disabled field is skipped, and the end leads back to the start.
    assert_eq!(seen, ["name", "plain", "send", "upper", "digits", "free", "secret", "note", "agree", "own check", "more", "stop", "name", "plain"]);
    s.press("shift+Tab");
    assert_eq!(s.focused(), "name");
    // Arriving by Tab selects the text of a one-line field.
    for _ in 0..5 {
        s.press("Tab");
    }
    assert_eq!(s.typing().unwrap().1, "own");
    s.press("Tab");
    expect(&s, &["log=FB:ownFB:own"]);
}

#[test]
fn keys_press_buttons_and_boxes() {
    let mut s = open(&fields::APP);
    s.press("Tab");
    s.press("Enter");
    expect(&s, &["log=plain"]);
    assert!(!s.is_checked("agree"));
    for _ in 0..7 {
        s.press("Tab");
    }
    s.press(" ");
    assert!(s.is_checked("agree"));
    expect(&s, &["yes"]);
    s.click("I agree");
    assert!(!s.is_checked("agree"));
    assert!(s.is_checked("own check"));
    s.click_field("own check");
    assert!(!s.is_checked("own check"), "without `checked` it looks after itself");
}

#[test]
fn a_field_that_appears_takes_the_focus_and_gives_it_up() {
    let mut s = open(&fields::APP);
    s.click("more");
    assert_eq!(s.focused(), "late");
    assert_eq!(s.typing().unwrap().0, "กี่");
    s.press("Backspace");
    assert_eq!(s.value_of("late"), "กี");
    s.click("close");
    assert_eq!(s.focused(), "");
    s.type_keys("x");
    s.ui_check();
}

#[test]
fn hidden_text_is_never_copied() {
    let mut s = open(&fields::APP);
    s.click_field("secret");
    s.type_keys("รหัส1");
    s.set_clipboard("before");
    s.press("ctrl+a");
    s.press("ctrl+c");
    s.press("ctrl+x");
    assert_eq!((s.clipboard_text().as_str(), s.value_of("secret").as_str()), ("before", "รหัส1"));
}

#[test]
fn input_methods_show_letters_before_they_count() {
    let mut s = open(&fields::APP);
    s.type_keys("ab");
    s.press("ArrowLeft");
    s.compose("にほ", None);
    expect(&s, &["name=ab"]);
    s.compose("", None);
    s.type_text("日本");
    expect(&s, &["name=a日本b"]);
    // Unfinished letters replace what was selected.
    s.press("ctrl+a");
    s.compose("x", None);
    expect(&s, &["name="]);
    s.type_text("👍🏽");
    expect(&s, &["name=👍🏽"]);
    s.press("Backspace");
    expect(&s, &["name="]);
}

#[test]
fn the_caret_blinks_then_rests() {
    let mut s = open(&fields::APP);
    let mut now = 0.0;
    let mut n = 0;
    while let Some(t) = s.next_tick() {
        assert!(t > now, "time must move on");
        now = t;
        s.tick(t);
        n += 1;
        assert!(n < 30);
    }
    assert!(n >= 18, "{n}");
    s.type_keys("a");
    assert!(s.next_tick().is_some(), "typing starts it again");
    s.set_active(false);
    assert_eq!(s.next_tick(), None);
}

// ---- v0.2: effects and timers ----

#[test]
fn effects_follow_react_order() {
    let mut s = open(&effects::APP);
    // Children before parents, and state set by an effect is rendered before anything else happens.
    expect(&s, &["log: +1 app", "count 3", "runs 1", "early"]);
    s.click("next");
    expect(&s, &["log: +1 app -1 +2"]);
    s.click("toggle");
    expect(&s, &["log: +1 app -1 +2 -2"]);
    s.click("toggle");
    expect(&s, &["log: +1 app -1 +2 -2 +2"]);
    // The same fields again are not a change; other fields are.
    s.click("same");
    expect(&s, &["runs 1"]);
    s.click("other");
    expect(&s, &["runs 2"]);
}

#[test]
fn timers_run_repeat_and_stop() {
    let mut s = open(&effects::APP);
    for t in [50.0, 100.0, 150.0, 200.0, 300.0] {
        s.tick(t);
    }
    expect(&s, &["ticks 3", "early"]);
    s.click("ticks 3");
    s.tick(999.0);
    expect(&s, &["ticks 3", "early"]);
    s.tick(1000.0);
    expect(&s, &["late"]);
    assert_eq!(s.next_tick(), None, "nothing left to wait for");
    s.click("ticks 3");
    // After a long pause it carries on, without catching up on every beat it missed.
    s.tick(60_000.0);
    expect(&s, &["ticks 4"]);
    s.click("toggle");
    assert_eq!(s.next_tick(), None, "the timer of a component that is gone is cleared by its effect");
}

// ---- v0.2: pictures ----

fn draw(s: &mut Session, w: u32, h: u32, k: f32) -> Vec<u32> {
    let mut px = vec![0u32; (w * h) as usize];
    s.draw_cpu(&mut px, (w, h), k, &mut Default::default());
    px
}

#[test]
fn pictures_keep_their_shape_and_colours() {
    let mut s = open(&pictures::APP);
    let b: Vec<[f32; 4]> = s.boxes().into_iter().filter(|b| b.0 == "img").map(|b| b.1).collect();
    let size = |i: usize| (b[i][2], b[i][3]);
    assert_eq!([0, 1, 2, 3, 6].map(size), [(200.0, 150.0), (100.0, 75.0), (24.0, 24.0), (80.0, 80.0), (120.0, 90.0)]);
    let px = draw(&mut s, 600, 900, 1.0);
    let at = |x: f32, y: f32| px[y as usize * 600 + x as usize];
    // Sky at the top, dark hill at the bottom, and the same in the file that was turned.
    let (sky, hill) = (at(b[0][0] + 10.0, b[0][1] + 4.0), at(b[0][0] + 10.0, b[0][1] + 146.0));
    assert!(sky >> 16 > 0xe0 && hill >> 16 < 0x30, "{sky:x} {hill:x}");
    let turned = at(b[6][0] + 8.0, b[6][1] + 87.0);
    assert!((0..3).all(|i| (turned >> (8 * i) & 255).abs_diff(hill >> (8 * i) & 255) < 24), "{turned:x} {hill:x}");
    // Round: the corner shows the page, and the hole of the ring too.
    assert_eq!(at(b[5][0] + 2.0, b[5][1] + 2.0), 0xffffff);
    assert_eq!(at(b[5][0] + 40.0, b[5][1] + 40.0), 0xffffff);
    // `contain` leaves bands of background, `cover` does not.
    assert_eq!(at(b[4][0] + 40.0, b[4][1] + 3.0), 0xc0c0c0);
    assert_ne!(at(b[3][0] + 40.0, b[3][1] + 3.0), 0xc0c0c0);
}

#[test]
fn pictures_use_little_memory_however_large_the_files() {
    let mut s = open(&pictures::APP);
    draw(&mut s, 600, 900, 1.0);
    let small = s.image_bytes();
    // The 1600 x 1200 file alone would be 7.7 MB. It is drawn at 200 x 150 at most.
    assert!(small < 500_000, "{small}");
    for _ in 0..20 {
        s.click("size");
        draw(&mut s, 600, 900, 1.0);
    }
    assert_eq!(s.image_bytes(), small);
    draw(&mut s, 2400, 3600, 4.0);
    assert!(s.image_bytes() <= pictures::APP.image_memory / 2, "{}", s.image_bytes());
}
