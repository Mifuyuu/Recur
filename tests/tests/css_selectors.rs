//! Structural pseudo-classes, `:not()`, sibling combinators (`+`, `~`), and `calc()`.
use recur_tests::{css_selectors, open};

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.6
}

#[test]
fn calc_layouts_and_viewport_resize() {
    let mut s = open(&css_selectors::APP);
    // .wrap is 400px wide; viewport is 600x500.
    // .calc-sub: width: calc(100% - 40px) = 360px (plus padding-left: 10px in content-box -> 370px), height: calc(10px + 1rem) = 26px.
    let sub = s.box_bounds("calc-sub").unwrap();
    assert!(near(sub[2], 370.0) && near(sub[3], 26.0), "calc-sub: {sub:?}");

    // .calc-var: width: calc((100% - var(--gap)) / 2) = (400 - 20) / 2 = 190px.
    let var_box = s.box_bounds("calc-var").unwrap();
    assert!(near(var_box[2], 190.0), "calc-var: {var_box:?}");

    // .calc-vp: width: calc(50vw - 50px) = 300 - 50 = 250px at 600px viewport.
    let vp = s.box_bounds("calc-vp").unwrap();
    assert!(near(vp[2], 250.0), "calc-vp initial: {vp:?}");

    // Resizing viewport to 800x500 recomputes calc(50vw - 50px) -> 400 - 50 = 350px.
    s.resize((800.0, 500.0));
    s.ui_check();
    let vp2 = s.box_bounds("calc-vp").unwrap();
    assert!(near(vp2[2], 350.0), "calc-vp resized: {vp2:?}");
}

#[test]
fn structural_selectors_and_dynamic_restyle() {
    let mut s = open(&css_selectors::APP);
    s.ui_check();

    // :first-child / :last-child / :only-child
    assert_eq!(s.text_color("One"), Some(0xffff0000));
    assert_eq!(s.text_color("Two"), Some(0xff111111));
    assert_eq!(s.text_color("Three"), Some(0xff0000ff));

    // :nth-child(odd/even) and :nth-last-child(2)
    assert_eq!(s.text_color("R1"), Some(0xffaa0000));
    assert_eq!(s.text_color("R2"), Some(0xff0055aa));
    // R3 is 2nd from last (:nth-last-child(2) comes after :nth-child(odd) with same specificity).
    assert_eq!(s.text_color("R3"), Some(0xffaa00aa));
    assert_eq!(s.text_color("R4"), Some(0xff0055aa));

    // :not(.active)
    assert_eq!(s.text_color("ActivePill"), Some(0xff333333));
    assert_eq!(s.text_color("MutedPill"), Some(0xff888888));

    // + and ~ combinators
    assert_eq!(s.text_color("NextStep"), Some(0xffcc4400));
    assert_eq!(s.text_color("LaterTail"), Some(0xff006688));

    // :empty and :empty + .empty-label
    assert_eq!(s.text_color("EmptyStatus"), Some(0xffff00ff));

    // Dynamic class toggle on preceding sibling updates `+` match.
    s.click("ToggleLead");
    s.ui_check();
    assert_eq!(s.text_color("NextStep"), Some(0xff009944));

    // Dynamic child insertion into `:empty` box updates both the box and `:empty + .empty-label`.
    s.click("ToggleEmpty");
    s.ui_check();
    assert_eq!(s.text_color("EmptyStatus"), Some(0xff111111));

    // Prepending an item shifts :first-child from One to Zero.
    s.click("Prepend");
    s.ui_check();
    assert_eq!(s.text_color("Zero"), Some(0xffff0000));
    assert_eq!(s.text_color("One"), Some(0xff111111));
    assert_eq!(s.text_color("Three"), Some(0xff0000ff));

    // Reducing to a single item triggers :only-child.
    s.click("ToSolo");
    s.ui_check();
    assert_eq!(s.text_color("Solo"), Some(0xff00aa00));
}

/// What changes in or on a box says nothing about its place.
#[test]
fn a_box_that_changes_keeps_its_place() {
    let mut s = open(&css_selectors::APP);
    s.click("ToggleLead");
    assert_eq!([s.text_color("PartTwo"), s.text_color("PartFour")], [Some(0xff00aa88); 2]);
    s.ui_check();
}

#[test]
fn a_list_in_not_weighs_as_its_heaviest() {
    let s = open(&css_selectors::APP);
    assert_eq!(s.text_color("Heaviest"), Some(0xff00ff00));
}

#[test]
fn rows_of_a_long_list_keep_their_stripes() {
    let mut s = open(&css_selectors::APP);
    let stripes = |s: &recur_runtime::Session, gone: usize| {
        let mut seen = 0;
        for n in 1..=1000usize {
            let Some(c) = s.text_color(&format!("V{n}")) else { continue };
            let place = if n > 2 { n - gone } else { n };
            let want = if place == 999 - gone { 0xff00ff00 } else if place % 2 == 1 { 0xffff0000 } else { 0xff0000ff };
            assert_eq!(c, want, "V{n}");
            seen += 1;
        }
        assert!((5..60).contains(&seen), "{seen} rows");
    };
    stripes(&s, 0);
    let b = s.box_bounds("V1").unwrap();
    s.pointer_moved(b[0] + 3.0, b[1] + 3.0);
    for by in [30.0, 200.0, 10.0, 3000.0, -500.0, 20.0, 1.0e9] {
        s.wheel(0.0, by);
        s.ui_check();
        stripes(&s, 0);
    }
    s.wheel(0.0, -3000.0);
    // Every row below moves up by one, although the same ones exist.
    s.click("DropSecond");
    s.ui_check();
    stripes(&s, 1);
}
