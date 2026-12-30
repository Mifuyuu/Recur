//! `import "recur/ui.css"` and `import { Dialog } from "recur/ui"`.
use recur_runtime::Session;
use recur_tests::{open, ui};

fn at(s: &mut Session, x: f32, y: f32) -> u32 {
    at_scale(s, 1, x, y)
}
fn at_scale(s: &mut Session, k: usize, x: f32, y: f32) -> u32 {
    let mut px = vec![0u32; 600 * 500 * k * k];
    s.draw_cpu(&mut px, (600 * k as u32, 500 * k as u32), k as f32, &mut Default::default());
    px[(y * k as f32) as usize * 600 * k + (x * k as f32) as usize] & 0xffffff
}

#[test]
fn the_app_has_the_last_word() {
    let mut s = open(&ui::APP);
    // Its colour counts in light and dark, although its CSS is imported first.
    for dark in [false, true] {
        s.set_dark(dark);
        let [x, y, w, h] = s.box_bounds("Remove").unwrap();
        assert!(w > 100.0, "{w}");
        assert_eq!(at(&mut s, x + 12.0, y + h / 2.0), 0x008040);
    }
    s.set_dark(false);
    // A checkbox has the colour of the buttons, and does not get the size of a text field.
    let [x, y, _, h] = s.box_bounds("Every month").unwrap();
    assert!(h < 30.0, "{h}");
    assert_eq!(at(&mut s, x + 3.0, y + h / 2.0 - 6.0), 0x008040);
    // The lowest point of the tick, also on a screen that shows everything larger.
    for k in [1, 2, 3] {
        assert_eq!(at_scale(&mut s, k, x + 7.8, y + h / 2.0 + 2.6), 0xffffff, "{k}");
    }
}

#[test]
fn a_dialog_keeps_the_keyboard() {
    let mut s = open(&ui::APP);
    s.click("Remove");
    assert!(s.text().contains("Remove all?"));
    let mut tab = |key: &str| {
        s.press(key);
        s.focused()
    };
    let all = "Remove all?They will be gone.KeepYes";
    assert_eq!([(); 4].map(|_| tab("Tab")), ["Keep", "Yes", all, "Keep"]);
    assert_eq!([(); 3].map(|_| tab("shift+Tab")), [all, all, all]);
    s.press("Escape");
    assert!(!s.text().contains("Remove all?"));
    s.click("Remove");
    s.click("They will be gone.");
    assert!(s.text().contains("Remove all?"));
    s.click("Keep");
    assert!(!s.text().contains("Remove all?"));
}

#[test]
fn the_page_behind_a_dialog_stays_where_it_is() {
    let mut s = open(&ui::APP);
    let top = |s: &Session| s.bounds("Far below").unwrap()[1];
    let start = top(&s);
    // Without a dialog, everything here moves the page.
    s.pointer_moved(300.0, 400.0);
    s.wheel(0.0, 50.0);
    assert_eq!(top(&s), start - 50.0);
    s.press("Home");
    assert_eq!(top(&s), start);
    s.press("PageDown");
    assert!(top(&s) < start);
    s.press("Home");
    s.click("Remove");
    // Over the dialog and beside it.
    for (x, y) in [(300.0, 250.0), (20.0, 480.0)] {
        s.pointer_moved(x, y);
        s.wheel(0.0, 50.0);
    }
    ["PageDown", "End", "ArrowDown", "Tab", "PageDown"].iter().for_each(|k| s.press(k));
    // The page's own scrollbar.
    s.pointer_moved(596.0, 20.0);
    s.pointer_down();
    s.pointer_moved(596.0, 300.0);
    assert_eq!(top(&s), start);
    s.pointer_up();
    if s.text().contains("Remove all?") {
        s.press("Escape");
    }
    s.wheel(0.0, 50.0);
    assert_eq!(top(&s), start - 50.0);
}

#[test]
fn a_checkbox_answers_the_pointer() {
    let mut s = open(&ui::APP);
    let [x, y, _, h] = s.box_bounds("Every month").unwrap();
    let (cx, cy) = (x + 9.0, y + h / 2.0);
    let fill = |s: &mut Session, now: f64| {
        s.tick(now);
        at(s, x + 3.0, cy - 5.0)
    };
    assert_eq!(fill(&mut s, 0.0), 0x008040);
    // Pointing at it leaves the colour as it is.
    s.pointer_moved(cx, cy);
    assert_eq!([10.0, 80.0, 400.0].map(|t| fill(&mut s, t)), [0x008040; 3]);
    // Off and on again, and the colour arrives.
    for (from, end) in [(500.0, 0xffffff), (1000.0, 0x008040)] {
        s.tick(from);
        s.pointer_down();
        s.pointer_up();
        let steps = [0.0, 70.0, 300.0].map(|t| fill(&mut s, from + t));
        assert!(steps[1] != end && steps[2] == end, "{steps:06x?}");
    }
}

#[test]
fn it_brings_its_own_font() {
    assert_eq!(ui::APP.fonts.iter().map(|f| f.weight).collect::<Vec<_>>(), [400, 500, 600]);
}
