//! `<VirtualList>`: a hundred thousand rows of which a few exist.
use recur_runtime::Session;
use recur_tests::{open, rows};

/// Rows on screen, by their name: top and bottom.
fn seen(s: &Session) -> Vec<(usize, f32, f32)> {
    let mut div = [0.0; 4];
    let mut v = Vec::new();
    for (tag, b, text) in s.boxes() {
        match tag.as_str() {
            "div" => div = b,
            "span" => if let Some(n) = text.strip_prefix("Row ") { v.push((n.parse().unwrap(), div[1], div[1] + div[3])) },
            _ => {}
        }
    }
    v
}
/// Every part of the list's box is covered by rows, in order, without a gap.
fn covered(s: &Session, top: f32, bottom: f32) {
    let v: Vec<_> = seen(s).into_iter().filter(|r| r.2 > top && r.1 < bottom).collect();
    assert!(!v.is_empty(), "nothing in view");
    assert!(v[0].1 <= top + 0.5 || v[0].0 == 0, "a gap at the top: {v:?}");
    for w in v.windows(2) {
        assert!((w[0].2 - w[1].1).abs() < 0.02, "rows apart: {w:?}");
    }
    assert!(v.last().unwrap().2 >= bottom - 0.5 || v.last().unwrap().0 == 99_999, "a gap below: {v:?}");
}
fn over_list(s: &mut Session) {
    let b = s.box_bounds("Row 1").unwrap();
    s.pointer_moved(b[0] + 3.0, b[1] + 3.0);
}

#[test]
fn only_a_few_rows_exist_and_scrolling_shows_no_gap() {
    let mut s = open(&rows::APP);
    let few = s.node_count();
    assert!(few < 400, "{few} nodes");
    assert!(s.text().contains("Row 99999"), "the last row is there for Tab");
    over_list(&mut s);
    let mut most = 0;
    for i in 0..400 {
        s.wheel(0.0, if i % 5 == 4 { -90.0 } else { 37.0 + i as f32 });
        covered(&s, 60.0, 340.0);
        most = most.max(s.node_count());
        if i % 40 == 0 { s.ui_check() }
    }
    assert!(most < 600, "{most} nodes");
    // Straight to the end and back.
    s.wheel(0.0, 1.0e9);
    covered(&s, 60.0, 340.0);
    let last = seen(&s).last().copied().unwrap();
    assert_eq!(last.0, 99_999);
    s.wheel(0.0, 100.0);
    assert_eq!(seen(&s).last().copied().unwrap(), last, "the end does not move");
    s.wheel(0.0, -1.0e9);
    covered(&s, 60.0, 340.0);
    assert_eq!(seen(&s)[0].0, 0);
    // As many effects are alive as rows.
    let alive = seen(&s).len();
    assert!(s.text().contains(&format!("alive {alive}")), "{alive}: {}", s.text().lines().next().unwrap());
    s.ui_check();
}

#[test]
fn rows_keep_what_people_did_in_them() {
    let mut s = open(&rows::APP);
    s.click("Row 2 pressed 0");
    s.click("Row 2 pressed 1");
    s.click_field("note 1");
    s.type_text("hello");
    over_list(&mut s);
    // The field has the focus, so its row stays. Then it stays for what is in it.
    s.wheel(0.0, 50_000.0);
    assert_eq!(s.value_of("note 1"), "hello");
    assert!(!s.text().contains("Row 4 pressed"), "a row nobody touched is gone");
    s.click("insert");
    s.wheel(0.0, 40_000.0);
    assert_eq!(s.value_of("note 1"), "hello");
    s.wheel(0.0, 9_000.0);
    s.click("drop first");
    over_list(&mut s);
    s.wheel(0.0, -1.0e9);
    assert!(s.text().contains("Row 2 pressed 2"), "{}", s.text());
    assert_eq!(s.value_of("note 1"), "hello");
    // Gone from the data, and back under the same key: starts over.
    s.click("none");
    assert!(!s.text().contains("Row"));
    s.click("five");
    assert!(s.text().contains("Row 2 pressed 0"), "{}", s.text());
    assert!(s.text().contains("alive 5"));
    s.ui_check();
}

#[test]
fn what_is_in_view_stays_when_rows_come_and_go_above() {
    let mut s = open(&rows::APP);
    over_list(&mut s);
    s.wheel(0.0, 123_456.0);
    let mid = |s: &Session| seen(s).into_iter().find(|r| r.1 > 150.0).unwrap();
    let a = mid(&s);
    for _ in 0..3 {
        s.click("insert");
    }
    let b = seen(&s).into_iter().find(|r| r.0 == a.0).unwrap();
    assert!((a.1 - b.1).abs() < 0.6, "{a:?} moved to {b:?}");
    s.click("drop first");
    let b = seen(&s).into_iter().find(|r| r.0 == a.0).unwrap();
    assert!((a.1 - b.1).abs() < 0.6, "{a:?} moved to {b:?}");
    // At the top the new row shows.
    over_list_any(&mut s);
    s.wheel(0.0, -1.0e9);
    s.click("insert");
    assert!(s.box_bounds("New 100003").unwrap()[1] < 100.0);
    s.click("even");
    covered_even(&s);
    s.ui_check();
}
fn over_list_any(s: &mut Session) {
    s.pointer_moved(30.0, 200.0);
}
fn covered_even(s: &Session) {
    let v = seen(s);
    assert!(v.iter().all(|r| r.0 % 2 == 0 || r.0 == 99_999), "{v:?}");
}

#[test]
fn tab_walks_through_every_row() {
    let mut s = open(&rows::APP);
    s.click("plain");
    s.click("plain");
    let mut at = Vec::new();
    for _ in 0..80 {
        s.press("Tab");
        at.push(s.focused());
        covered(&s, 60.0, 340.0);
    }
    for i in 0..36 {
        assert!(at.iter().any(|f| f.contains(&format!("Row {i} pressed"))), "Tab missed row {i}: {at:?}");
    }
    let here = s.focused();
    s.press("Tab");
    s.press("shift+Tab");
    assert_eq!(s.focused(), here);
    // Backwards from behind the list: the last row, then the ones before it.
    s.click("after");
    s.press("shift+Tab");
    s.press("shift+Tab");
    assert!(s.focused().contains("Row 99999"), "{}", s.focused());
    s.press("shift+Tab");
    s.press("shift+Tab");
    assert!(s.focused().contains("Row 99998"), "{}", s.focused());
    s.ui_check();
}

#[test]
fn a_selection_reaches_over_rows_that_do_not_exist() {
    let mut s = open(&rows::APP);
    s.click("plain");
    let b = s.bounds("Line 1 is Row 1").unwrap();
    s.pointer_moved(b[0] + 0.5, b[1] + 5.0);
    s.pointer_down();
    s.pointer_moved(b[0] + 90.0, b[1] + 5.0);
    s.pointer_up();
    s.pointer_moved(200.0, 200.0);
    s.wheel(0.0, 30_000.0);
    let line = s.text().lines().find(|l| l.starts_with("Line ") && !l.starts_with("Line 0") && !l.starts_with("Line 1 ") && !l.starts_with("Line 2 ")).unwrap().to_string();
    let n: usize = line.split(' ').nth(1).unwrap().parse().unwrap();
    assert!(n > 500);
    let n = n + 8;
    let b = s.bounds(&format!("Line {n} is Row {n}")).unwrap();
    s.pointer_moved(b[0] + 400.0, b[1] + 5.0);
    s.pointer_down_with(true);
    s.pointer_up();
    let nodes = s.node_count();
    let t = s.selected_text();
    let lines: Vec<&str> = t.lines().collect();
    assert_eq!(lines.len(), n);
    for (i, l) in lines.iter().enumerate() {
        assert_eq!(*l, format!("Line {0} is Row {0}", i + 1));
    }
    assert_eq!(s.node_count(), nodes);
    s.press("ctrl+a");
    let t = s.selected_text();
    assert_eq!(t.lines().filter(|l| l.starts_with("Line ")).count(), 100_000);
    s.ui_check();
}

#[test]
fn a_list_without_a_height_goes_with_the_page() {
    let mut s = open(&rows::APP);
    s.click("plain");
    assert!(s.node_count() < 200, "{}", s.node_count());
    s.pointer_moved(200.0, 200.0);
    let mut last = 0;
    for _ in 0..200 {
        s.wheel(0.0, 500.0);
        let on: Vec<usize> = (0..100_000).step_by(1).skip(last).take(60).filter(|i| s.bounds(&format!("Line {i} is Row {i}")).is_some_and(|b| b[1] < 420.0 && b[1] + b[3] > 0.0)).collect();
        assert!(on.len() >= 10 && on.windows(2).all(|w| w[1] == w[0] + 1), "{on:?}");
        last = on[0];
    }
    s.wheel(0.0, 1.0e9);
    assert!(s.bounds("Line 99999 is Row 99999").unwrap()[1] < 420.0);
    assert!(s.bounds("after").unwrap()[1] < 420.0);
    s.resize((300.0, 500.0));
    s.ui_check();
}

#[test]
fn time_for_a_step() {
    use recur_runtime::paint::Masks;
    let mut s = open(&rows::APP);
    over_list(&mut s);
    let (mut masks, mut px) = (Masks::default(), vec![0u32; 500 * 420]);
    let (mut worst, mut all) = (0.0f64, 0.0);
    for i in 0..300 {
        let t = std::time::Instant::now();
        s.wheel(0.0, if i % 100 == 99 { 200_000.0 } else { 100.0 });
        s.draw_cpu(&mut px, (500, 420), 1.0, &mut masks);
        let t = t.elapsed().as_secs_f64() * 1000.0;
        worst = worst.max(t);
        all += t;
    }
    println!("scroll and paint: {:.2} ms on average, {worst:.2} at worst", all / 300.0);
    let t = std::time::Instant::now();
    s.click("insert");
    println!("one more row at the top: {:.2} ms", t.elapsed().as_secs_f64() * 1000.0);
}
