//! Lines that a text brings along, tabs, and lines that end in three dots.
use recur_runtime::Session;
use recur_tests::{lines, open};

fn boxes(s: &Session, class_of: &str) -> [f32; 4] {
    s.boxes().into_iter().filter(|b| b.0 == "div").find(|b| b.2.starts_with(class_of)).unwrap_or_else(|| panic!("no {class_of:?} in {:?}", s.boxes())).1
}
fn drag(s: &mut Session, a: (f32, f32), b: (f32, f32)) -> String {
    s.pointer_moved(a.0, a.1);
    s.pointer_down();
    s.pointer_moved(b.0, b.1);
    s.pointer_up();
    s.ui_check();
    s.tick(10_000.0);
    s.selected_text()
}

#[test]
fn kept_lines_stand_below_each_other_next_to_tags_too() {
    let s = open(&lines::APP);
    let two = boxes(&s, "first line")[3];
    let one = two / 2.0;
    assert!(one > 15.0, "{two}");
    let near = |a: f32, b: f32| (a - b).abs() < 1.5;
    assert!(near(boxes(&s, "one")[3], 4.0 * one), "an empty line counts, and lines before and after <b>: {:?}", s.boxes());
    assert!(near(boxes(&s, "in a")[3], two), "in a flex box: {:?}", s.boxes());
    assert!(near(boxes(&s, "aa bb")[3], 3.0 * one), "long lines wrap as well: {:?}", s.boxes());
    // The bold word is on the third line.
    let (b, top) = (s.bounds("bold").unwrap(), boxes(&s, "one")[1]);
    assert!(near(b[1], top + 2.0 * one), "{b:?} {top}");
}

#[test]
fn dragging_takes_the_line_under_the_pointer() {
    let mut s = open(&lines::APP);
    let b = boxes(&s, "first line");
    let (upper, lower) = (b[1] + b[3] * 0.25, b[1] + b[3] * 0.75);
    assert_eq!(drag(&mut s, (0.0, lower), (300.0, lower)), "second line");
    assert_eq!(drag(&mut s, (0.0, upper), (300.0, upper)), "first line");
    assert_eq!(drag(&mut s, (0.0, upper), (300.0, lower)), "first line\nsecond line");
}

#[test]
fn tabs_and_capitals_look_as_if_written_out() {
    let mut s = open(&lines::APP);
    let mut px = vec![0u32; 400 * 400];
    s.draw_cpu(&mut px, (400, 400), 1.0, &mut Default::default());
    let row = |b: [f32; 4]| -> Vec<u32> { (0..b[3] as usize).flat_map(|y| px[(b[1] as usize + y) * 400 + b[0] as usize..][..b[2] as usize].to_vec()).collect() };
    // One tab is as wide as eight spaces.
    assert!(row(boxes(&s, "\ttab")) == row(boxes(&s, "        tab")));
    assert!(row(boxes(&s, "don't")) == row(boxes(&s, "Don't")), "{:?}", s.boxes());
}

#[test]
fn a_line_with_tags_ends_in_dots() {
    let mut s = open(&lines::APP);
    let mut px = vec![0u32; 400 * 400];
    s.draw_cpu(&mut px, (400, 400), 1.0, &mut Default::default());
    let row = |b: &[f32; 4], w: std::ops::Range<usize>| -> Vec<u32> { (0..b[3] as usize).flat_map(|y| px[(b[1] as usize + y) * 400 + w.start..][..w.len()].to_vec()).collect() };
    let long: Vec<_> = s.boxes().into_iter().filter(|b| b.0 == "b" && b.2 == "Report").map(|b| b.1).collect();
    let short = s.boxes().into_iter().filter(|b| b.0 == "b" && b.2 == "Short").map(|b| b.1).collect::<Vec<_>>();
    assert!(row(&long[0], 0..90) == row(&long[1], 0..90), "the start of the line is the same");
    assert!(row(&long[0], 95..120) != row(&long[1], 95..120), "the end is not");
    // Only the lower part of the last letters: dots leave everything above them empty.
    let upper = |b: &[f32; 4]| (0..12).flat_map(|y| px[(b[1] as usize + y) * 400 + 108..][..12].to_vec()).filter(|p| *p != 0xffffff).count();
    assert!(upper(&long[0]) == 0 && upper(&long[1]) > 0, "{} {}", upper(&long[0]), upper(&long[1]));
    assert!(row(&short[0], 0..120) == row(&short[1], 0..120), "a line that fits stays whole");
}
