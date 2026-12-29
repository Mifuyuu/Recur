//! Dark colours, from the system and from the app, and `ref` on elements.
use recur_runtime::paint::Masks;
use recur_runtime::Session;
use recur_tests::*;

/// The colour in a box, a little inside of its left edge, and that of its frame.
fn colours(s: &mut Session, w: u32, text: &str) -> (u32, u32) {
    let b = s.box_bounds(text).unwrap();
    let h = 360;
    let mut px = vec![0u32; (w * h) as usize];
    s.draw_cpu(&mut px, (w, h), 1.0, &mut Masks::default());
    s.painted();
    let at = |x: f32, y: f32| px[y as usize * w as usize + x as usize] & 0xffffff;
    (at(b[0] + 3.0, b[1] + b[3] / 2.0), at(b[0], b[1] + b[3] / 2.0))
}

#[test]
fn variables_change_with_the_system() {
    let mut s = open(&dusk::APP);
    assert_eq!(colours(&mut s, 420, "card"), (0xffffff, 0xcccccc));
    assert_eq!(colours(&mut s, 420, "wide").0, 0xeeeeee);
    let height = s.box_bounds("card").unwrap()[3];
    s.set_dark(true);
    s.ui_check();
    assert_eq!(colours(&mut s, 420, "card"), (0x202020, 0x404040));
    assert_eq!(colours(&mut s, 420, "late").0, 0x00ff00, "a rule that comes later still wins");
    assert_eq!(colours(&mut s, 420, "wide").0, 0xeeeeee);
    assert_eq!(s.text_color("page"), Some(0xffffffff), "what the app says nothing about");
    // With both conditions the one written later decides.
    s.resize((600.0, 360.0));
    s.ui_check();
    assert_eq!(colours(&mut s, 600, "card"), (0x202020, 0x0000ff));
    assert_eq!(colours(&mut s, 600, "wide").0, 0x111111);
    assert_eq!(s.box_bounds("card").unwrap()[3], height + 20.0);
    s.set_dark(false);
    s.ui_check();
    assert_eq!(colours(&mut s, 600, "card"), (0xffffff, 0x0000ff));
    assert_eq!(s.text_color("page"), Some(0xff000000));
}

#[test]
fn the_app_can_choose_for_itself() {
    let mut s = open(&dusk::APP);
    s.click("dark");
    assert_eq!((s.theme(), s.is_dark(), colours(&mut s, 420, "card").0), (Some(true), true, 0x202020));
    s.set_dark(false);
    assert!(s.is_dark(), "whatever the system says");
    s.click("light");
    s.set_dark(true);
    assert_eq!((s.theme(), s.is_dark(), colours(&mut s, 420, "card").0), (Some(false), false, 0xffffff));
    s.click("system");
    assert_eq!((s.theme(), s.is_dark(), colours(&mut s, 420, "card").0), (None, true, 0x202020));
}

#[test]
fn an_app_without_dark_colours_stays_as_it_is() {
    let mut s = open(&counter::APP);
    let mut look = |dark: bool| {
        s.set_dark(dark);
        let mut px = vec![0u32; 300 * 300];
        s.draw_cpu(&mut px, (300, 300), 1.0, &mut Masks::default());
        px
    };
    assert!(look(false) == look(true));
}

#[test]
fn elements_do_what_their_ref_is_asked_for() {
    let mut s = open(&dusk::APP);
    s.click("select");
    assert_eq!(s.typing(), Some((String::new(), "words".into(), String::new())));
    // It is only on the page after this click, but the wish is granted once it is there.
    s.click("far");
    assert!(s.text().contains("there:no"));
    s.click("again");
    assert!(s.text().contains("there:yes"));
    let b = s.box_bounds("end").unwrap();
    assert!(b[1] + b[3] <= 361.0, "{b:?}");
    s.click("shut");
    s.click("again");
    assert!(s.text().contains("there:no"));
}
