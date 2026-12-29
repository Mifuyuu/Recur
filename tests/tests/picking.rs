//! Selecting text on the page, menus of the right mouse button, and letters from fonts of the system.
use recur_runtime::Session;
use recur_tests::{open, picking};

fn at(s: &Session, text: &str, dx: f32) -> (f32, f32) {
    let b = s.bounds(text).unwrap();
    (b[0] + dx, b[1] + b[3] / 2.0)
}
fn drag(s: &mut Session, a: (f32, f32), b: (f32, f32)) {
    s.pointer_moved(a.0, a.1);
    s.pointer_down();
    s.pointer_moved((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    s.pointer_moved(b.0, b.1);
    s.pointer_up();
    s.ui_check();
}
fn right(s: &mut Session, p: (f32, f32)) {
    s.pointer_moved(p.0, p.1);
    s.context_menu();
    s.ui_check();
}

#[test]
fn dragging_selects_across_lines_and_tags() {
    let mut s = open(&picking::APP);
    let (from, to) = (at(&s, "bold words", 0.0), at(&s, "Middle part", 500.0));
    drag(&mut s, from, to);
    assert_eq!(s.selected_text(), "bold words in it, and more.\nMiddle part");
    // The same backwards.
    drag(&mut s, to, from);
    assert_eq!(s.selected_text(), "bold words in it, and more.\nMiddle part");
    s.press("ctrl+c");
    assert_eq!(s.clipboard_text(), "bold words in it, and more.\nMiddle part");
    // What must not be selected is left out, and a click takes the selection away.
    let to = at(&s, "nothing yet", 500.0);
    drag(&mut s, from, to);
    assert_eq!(s.selected_text(), "bold words in it, and more.\nMiddle part\nAll of this at once\nnothing yet");
    s.click("Button words");
    assert_eq!(s.selected_text(), "");
    assert!(s.text().contains("pressed"));
}

#[test]
fn clicks_take_words_blocks_and_wholes() {
    let mut s = open(&picking::APP);
    let click = |s: &mut Session, p: (f32, f32), n: u32| {
        s.pointer_moved(p.0, p.1);
        for _ in 0..n {
            s.pointer_down();
            s.pointer_up();
        }
    };
    let p = at(&s, "bold words", 45.0);
    click(&mut s, p, 2);
    assert_eq!(s.selected_text(), "words");
    click(&mut s, p, 1);
    assert_eq!(s.selected_text(), "The first line has bold words in it, and more.");
    s.tick(5000.0);
    let h = at(&s, "ข้อความที่ เลือกได้", 20.0);
    click(&mut s, h, 2);
    assert_eq!(s.selected_text(), "ข้อความ");
    s.tick(10_000.0);
    let w = at(&s, "this", 5.0);
    click(&mut s, w, 1);
    assert_eq!(s.selected_text(), "All of this at once");
    s.tick(15_000.0);
    // Shift and a click stretch what is there.
    let a = at(&s, "Middle part", 1.0);
    let b = s.bounds("Middle part").unwrap();
    s.pointer_moved(b[0] + b[2] / 2.0 - 35.0, a.1);
    s.pointer_down();
    s.pointer_up();
    let e = at(&s, "nothing yet", 300.0);
    s.pointer_moved(e.0, e.1);
    s.pointer_down_with(true);
    s.pointer_up();
    assert!(s.selected_text().ends_with("Middle part\nAll of this at once\nnothing yet") || s.selected_text().ends_with("iddle part\nAll of this at once\nnothing yet"), "{}", s.selected_text());
    s.press("ctrl+a");
    let all = s.selected_text();
    assert!(all.starts_with("ข้อความที่ เลือกได้\nThe first") && all.contains("Row number 15\n") && !all.contains("Nobody") && !all.contains("Button words"), "{all}");
    // The pointer says where text can be selected.
    assert_eq!(s.cursor(), recur_runtime::style::Cursor::Text);
    let q = at(&s, "Nobody copies this", 5.0);
    s.pointer_moved(q.0, q.1);
    assert_eq!(s.cursor(), recur_runtime::style::Cursor::Default);
}

#[test]
fn a_selection_pulls_its_box_along() {
    let mut s = open(&picking::APP);
    let a = at(&s, "Row number 1", 0.0);
    s.pointer_moved(a.0, a.1);
    s.pointer_down();
    s.pointer_moved(a.0 + 200.0, a.1 + 51.0);
    let mut t = 0.0;
    while let Some(n) = s.next_tick().filter(|_| t < 5000.0) {
        t = n;
        s.tick(n);
    }
    assert!(t < 5000.0, "it stops at the end of the box");
    s.pointer_up();
    let got = s.selected_text();
    assert!(got.starts_with("Row number 1\nRow number 2\n") && got.ends_with("Row number 15"), "{got}");
    s.ui_check();
}

#[test]
fn the_usual_menu_knows_what_can_be_done() {
    let mut s = open(&picking::APP);
    let p = at(&s, "bold words", 10.0);
    right(&mut s, p);
    let thai = s.menu_text()[1] != "Select all";
    let (cut, copy, paste, all) = if thai { ("ตัด", "คัดลอก", "วาง", "เลือกทั้งหมด") } else { ("Cut", "Copy", "Paste", "Select all") };
    let off = |t: &str| format!("[{t}]");
    assert_eq!(s.menu_text(), [off(copy), all.into()]);
    // A press outside closes it and does nothing else.
    let b = at(&s, "Button words", 5.0);
    s.pointer_moved(b.0, b.1);
    s.pointer_down();
    s.pointer_up();
    assert!(!s.menu_is_open() && !s.text().contains("pressed"));
    right(&mut s, p);
    s.choose(all);
    right(&mut s, p);
    s.choose(copy);
    assert!(s.clipboard_text().contains("Middle part"));

    s.click_field("Name");
    s.press("ctrl+a");
    let f = s.caret_rect(s.field("Name"));
    s.pointer_moved(f.x - 5.0, f.y + 5.0);
    s.context_menu();
    assert_eq!(s.menu_text(), [cut, copy, paste, "---", all]);
    s.choose(cut);
    assert_eq!((s.value_of("Name"), s.clipboard_text()), (String::new(), "Somchai".into()));
    s.press("shift+F10");
    // By keyboard: the first entry that can be chosen is ready.
    assert_eq!(s.menu_text(), [off(cut), off(copy), paste.into(), "---".into(), off(all)]);
    s.press("Enter");
    assert_eq!(s.value_of("Name"), "Somchai");
    s.press("ContextMenu");
    s.press("Escape");
    assert!(!s.menu_is_open());
}

#[test]
fn apps_show_menus_of_their_own() {
    let mut s = open(&picking::APP);
    let p = at(&s, "Own menu here", 10.0);
    right(&mut s, p);
    assert_eq!(s.menu_text(), ["Rename", "Delete", "---", "Lock"]);
    s.choose("Lock");
    right(&mut s, p);
    assert_eq!(s.menu_text(), ["Rename", "[Delete]", "---", "Unlock"]);
    // What is switched off does nothing, and the menu stays.
    s.choose("Delete");
    assert!(s.menu_is_open() && s.text().contains("nothing yet"));
    s.press("ArrowDown");
    s.press("Enter");
    assert!(s.text().contains("\nrename\n"), "{}", s.text());
    let n = at(&s, "No menu here", 5.0);
    right(&mut s, n);
    assert!(!s.menu_is_open());
    s.click("More");
    s.choose("From a button");
    assert!(s.text().contains("button menu"));
}
