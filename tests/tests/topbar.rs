//! A title bar that the app draws itself: what each place in it is, its buttons and their names.
use recur_runtime::bar::{at, Ask, Place};
use recur_runtime::Session;
use recur_tests::*;

fn place(s: &Session, text: &str) -> Place {
    let b = s.box_bounds(text).unwrap();
    at(&s.places(), b[0] + b[2] / 2.0, b[1] + b[3] / 2.0)
}

#[test]
fn places_in_the_bar() {
    let mut s = open(&topbar::APP);
    assert!(topbar::APP.own_bar && !counter::APP.own_bar);
    assert_eq!(place(&s, "name"), Place::Drag);
    for t in ["over", "still", "_", "x", "stay", "off"] {
        assert_eq!(place(&s, t), Place::Page, "{t}");
    }
    assert_eq!(place(&s, "[]"), Place::Maximize);
    // The field, which has no text to find it by, is between these two.
    let (a, b) = (s.box_bounds("still").unwrap(), s.box_bounds("_").unwrap());
    assert_eq!(at(&s.places(), (a[0] + a[2] + b[0]) / 2.0, 15.0), Place::Page);
    assert_eq!(at(&s.places(), 395.0, 15.0), Place::Drag, "the rest of the bar");
    assert_eq!(at(&s.places(), 200.0, 250.0), Place::Page);
    // What lies on top of the bar is not the bar, and what is placed elsewhere can move the window too.
    s.click("over");
    let p = s.places();
    assert_eq!([at(&p, 20.0, 5.0), at(&p, 20.0, 15.0), at(&p, 50.0, 15.0), at(&p, 120.0, 210.0)], [Place::Drag, Place::Page, Place::Drag, Place::Drag]);
    // Outside of an open menu every click has to reach the app, to close it.
    let (a, b) = (s.box_bounds("still").unwrap(), s.box_bounds("_").unwrap());
    s.pointer_moved((a[0] + a[2] + b[0]) / 2.0, 15.0);
    s.context_menu();
    assert!(s.menu_is_open());
    assert_eq!(at(&s.places(), 395.0, 15.0), Place::Page);
    s.press("Escape");
    assert_eq!(at(&s.places(), 395.0, 15.0), Place::Drag);
}

#[test]
fn buttons_and_functions_ask_the_window() {
    let mut s = open(&topbar::APP);
    for (t, a) in [("_", Ask::Minimize), ("[]", Ask::Maximize), ("x", Ask::Close), ("a", Ask::Minimize), ("b", Ask::Maximize), ("c", Ask::Close), ("named", Ask::Close)] {
        s.click(t);
        assert_eq!(s.take_asks(), [a], "{t}");
    }
    // The app may have a reason to stay.
    s.click("stay");
    s.click("x");
    s.click("off");
    assert_eq!(s.take_asks(), []);
}

#[test]
fn the_app_knows_how_its_window_is() {
    let mut s = open(&topbar::APP);
    assert!(s.text().contains("small away"), "{}", s.text());
    s.set_window(true, true);
    assert!(s.text().contains("large in use"), "{}", s.text());
    s.set_window(false, true);
    assert!(s.text().contains("small in use"), "{}", s.text());
}
