//! `position`, `z-index`, shadows, `opacity`, `transform` and `transition`.
use recur_runtime::Session;
use recur_tests::{looks, open, position};

fn picture(s: &mut Session, w: u32, h: u32) -> Vec<u32> {
    let mut px = vec![0u32; (w * h) as usize];
    s.draw_cpu(&mut px, (w, h), 1.0, &mut Default::default());
    px
}
fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.6
}
/// Colour of one pixel as three numbers.
fn rgb(p: u32) -> [i32; 3] {
    [(p >> 16 & 255) as i32, (p >> 8 & 255) as i32, (p & 255) as i32]
}

#[test]
fn what_lies_on_top_gets_the_click() {
    let mut s = open(&position::APP);
    let high = s.bounds("high").unwrap();
    let at = |s: &mut Session, x: f32, y: f32| {
        s.pointer_moved(x, y);
        s.pointer_down();
        s.pointer_up();
        s.ui_check();
        s.text()
    };
    let b = s.box_bounds("high").unwrap();
    assert!(high[1] > b[1]);
    // `high` lies over `low` and `mid`, although `mid` is written later.
    assert!(at(&mut s, b[0] + 5.0, b[1] + 30.0).contains("\nhigh\nCard"));
    assert!(at(&mut s, b[0] + b[2] - 5.0, b[1] + b[3] - 5.0).contains("\nhigh\nCard"));
    assert!(at(&mut s, b[0] + b[2] + 10.0, b[1] + b[3] - 5.0).contains("\nmid\nCard"));
    // `veil` lies over `low` but lets the pointer through.
    assert!(at(&mut s, 30.0, b[1] - 10.0).contains("\nlow\nCard"));
    // `z-index: -1` lies below the boxes of the page, so these get the click, as in browsers.
    assert!(at(&mut s, 240.0, b[1] - 10.0).contains("\nlow\nCard"));
    // A box moved and enlarged by `transform` is hit where it is seen.
    let big = s.bounds("scaled").unwrap();
    assert!(near(big[0], 196.0), "{big:?}");
    assert!(at(&mut s, 310.0, big[1] + 20.0).contains("\nbig\nCard"));
}

#[test]
fn a_dialog_covers_the_page() {
    let mut s = open(&position::APP);
    s.click("Open");
    assert!(s.text().contains("Really?"));
    let [x, y, ..] = s.bounds("Really?").unwrap();
    assert!(near(x, 240.0), "{x} {y}");
    // The page below is dimmed, and gets no clicks.
    let px = picture(&mut s, 700, 900);
    assert_eq!(rgb(px[880 * 700 + 10]), [0x87, 0x8b, 0x94]);
    s.pointer_moved(30.0, 28.0);
    s.pointer_down();
    s.pointer_up();
    assert!(!s.text().contains("Really?"));
    s.click("Open");
    s.click("Really?");
    assert!(s.text().contains("Really?"));
    s.click("Yes");
    assert!(s.text().contains("\nyes\nCard") && !s.text().contains("Really?"));
}

#[test]
fn sticky_heads_stay_and_push_each_other_away() {
    let mut s = open(&position::APP);
    let y = |s: &Session, t: &str| s.bounds(t).unwrap()[1];
    let (one, two) = (y(&s, "Group one"), y(&s, "Group two"));
    s.pointer_moved(100.0, one + 40.0);
    let mut seen_push = false;
    let mut by = 0.0;
    while by < 400.0 {
        s.wheel(0.0, 10.0);
        by += 10.0;
        let (a, b) = (y(&s, "Group one"), y(&s, "Group two"));
        // The first head stays at the top until its group ends, and never covers the second.
        assert!(a <= one + 0.1 && b <= two + 0.1 && a + 18.9 <= b, "after {by}: {a} {b}");
        if by < 230.0 {
            assert!(near(a, one), "after {by}: {a}");
        }
        seen_push |= a < one - 1.0;
        s.ui_check();
    }
    assert!(seen_push);
    assert!(near(y(&s, "Group two"), one));
}

#[test]
fn transitions_go_there_turn_around_and_end() {
    let mut s = open(&looks::APP);
    s.tick(1000.0);
    let x = |s: &Session| s.box_bounds("mover").unwrap()[0];
    let w = |s: &Session| s.box_bounds("grow").unwrap()[2];
    assert_eq!(s.next_tick(), None, "nothing moves yet");
    s.click("Go");
    s.painted();
    assert_eq!((x(&s), w(&s)), (20.0, 100.0));
    let next = s.next_tick().unwrap();
    assert!((1010.0..1020.0).contains(&next));
    s.tick(1100.0);
    assert!(s.wants_paint());
    s.ui_check();
    assert!(near(x(&s), 70.0), "{}", x(&s));
    assert!(w(&s) > 160.0 && w(&s) < 300.0, "ease-out is past the middle: {}", w(&s));
    // Half of the colour's 100 ms are over, after its delay of 50 ms.
    let y = s.box_bounds("mover").unwrap()[1] as usize + 28;
    let px = picture(&mut s, 640, 620);
    let c = rgb(px[y * 640 + 140]);
    assert!((c[0] - 128).abs() < 4 && c[1] == 0 && (c[2] - 128).abs() < 4, "{c:?}");
    // Children take over a colour on its way.
    assert_eq!(s.text_color("inherits").map(|c| c & 0xffff), Some(0));
    // Turning around in the middle takes as long as it has been under way.
    s.click("Go");
    s.tick(1150.0);
    assert!(near(x(&s), 45.0), "{}", x(&s));
    s.tick(1201.0);
    assert!(near(x(&s), 20.0), "{}", x(&s));
    s.tick(2000.0);
    assert_eq!((x(&s), w(&s)), (20.0, 100.0));
    assert_eq!(s.next_tick(), None, "at rest again");
    s.ui_check();
    s.click("Go");
    for t in 0..40 {
        s.tick(2000.0 + t as f64 * 16.0);
        s.ui_check();
    }
    assert_eq!((x(&s), w(&s)), (120.0, 300.0));
    assert_eq!(s.text_color("inherits"), Some(0xffff0000));
    assert_eq!(s.next_tick(), None);
}

#[test]
fn hovering_a_thousand_times_leaves_nothing_behind() {
    let mut s = open(&looks::APP);
    let b = s.bounds("hover me").unwrap();
    let mut t = 0.0;
    for i in 0..1000 {
        if i % 2 == 0 { s.pointer_moved(b[0] + 5.0, b[1] + 5.0) } else { s.pointer_moved(600.0, 600.0) }
        for _ in 0..5 {
            t += 17.0;
            s.tick(t);
        }
    }
    assert!(s.style_count() < 200, "{} styles are kept", s.style_count());
}

#[test]
fn moving_can_be_switched_off() {
    let mut s = open(&looks::APP);
    s.set_calm(true);
    s.click("Go");
    assert_eq!(s.box_bounds("mover").unwrap()[0], 120.0);
    assert_eq!(s.next_tick(), None);
}

#[test]
fn half_seen_things_are_drawn_as_a_whole() {
    let mut s = open(&looks::APP);
    let px = picture(&mut s, 640, 620);
    let at = |x: usize, y: usize| rgb(px[y * 640 + x]);
    // Half of #2563eb over #f1f5f9, and in it half of #dc2626: the blue does not shine through the red.
    assert_eq!(at(25, 335), [0x8b, 0xac, 0xf2]);
    let red = at(120, 290);
    assert!((red[0] - 0xe6).abs() <= 1 && (red[1] - 0x8d).abs() <= 1 && (red[2] - 0x8f).abs() <= 1, "{red:?}");
    // No shadow under a clear box, but around it.
    assert_eq!(at(240, 180), [0xf1, 0xf5, 0xf9]);
    assert!(at(240, 138)[1] < 0xd0);
}
