use recur_tests::open;

#[test]
fn mouse_enter_leave_are_non_bubbling_and_ordered() {
    let mut s = open(&recur_tests::events::APP);
    let outer = s.box_bounds("InnerBox").unwrap();
    // Move directly onto InnerBox (inside outer): should fire enter:outer then enter:inner.
    s.pointer_moved(outer[0] + 10.0, outer[1] + 10.0);
    s.ui_check();
    assert!(s.text().contains("hover=enter:outer,enter:inner\n"), "{}", s.text());

    // Move to the outer box outside InnerBox: should fire leave:inner only.
    s.pointer_moved(outer[0] + outer[2] + 20.0, outer[1] + 10.0);
    s.ui_check();
    assert!(s.text().contains("hover=enter:outer,enter:inner,leave:inner\n"), "{}", s.text());

    // Move off the window: should fire leave:outer.
    s.pointer_left();
    s.ui_check();
    assert!(s.text().contains("hover=enter:outer,enter:inner,leave:inner,leave:outer\n"), "{}", s.text());

    // Disabled button ignores mouse enter and mouse down.
    let dis = s.bounds("DisabledBtn").unwrap();
    s.pointer_moved(dis[0] + 5.0, dis[1] + 5.0);
    s.pointer_down();
    s.pointer_up();
    assert!(!s.text().contains("disabled-enter"), "{}", s.text());
    assert!(!s.text().contains("disabled-down"), "{}", s.text());
}

#[test]
fn mouse_down_up_move_buttons_modifiers_and_double_click() {
    let mut s = open(&recur_tests::events::APP);
    let pad = s.box_bounds("MousePad").unwrap();
    let (x, y) = ((pad[0] + 30.0).round(), (pad[1] + 20.0).round());

    s.pointer_moved(x, y);
    s.ui_check();
    assert!(s.text().contains(&format!("move={x},{y}\n")), "{}", s.text());

    // Left click with shift+ctrl modifiers.
    s.set_modifiers(true, true, false, false);
    s.pointer_down_with(true);
    s.pointer_up();
    s.set_modifiers(false, false, false, false);
    assert!(s.text().contains(&format!("mouse=down:0:{x},{y}:SC|up:0|click:0:{x},{y}\n")), "{}", s.text());
    assert!(s.text().contains("dbl=0\n"), "{}", s.text());

    // Fast second click within 500ms fires onDoubleClick.
    s.tick(100.0);
    s.pointer_down();
    s.pointer_up();
    assert!(s.text().contains("dbl=1\n"), "{}", s.text());

    // Slow click after >500ms does NOT fire onDoubleClick.
    s.tick(800.0);
    s.pointer_down();
    s.pointer_up();
    assert!(s.text().contains("dbl=1\n"), "{}", s.text());

    // Middle and right mouse buttons fire mouseDown/mouseUp with button 1 and 2.
    s.pointer_button_down(1);
    s.pointer_button_up(1);
    s.pointer_button_down(2);
    s.pointer_button_up(2);
    let txt = s.text();
    assert!(txt.contains(&format!("|down:1:{x},{y}:|up:1|down:2:{x},{y}:|up:2")), "{txt}");

    // preventDefault() on onMouseDown prevents moving focus to the button.
    s.click_field("TypeHere");
    assert_eq!(s.focused(), "TypeHere");
    s.click("NoFocusBtn");
    assert_eq!(s.focused(), "TypeHere");
}

#[test]
fn key_up_receives_key_modifiers_and_updated_value() {
    let mut s = open(&recur_tests::events::APP);
    s.click_field("TypeHere");
    s.press("a");
    s.press("shift+B");
    let txt = s.text();
    assert!(txt.contains("keys=down:a,up:a::a,down:B,up:B:S:aB\n"), "{txt}");
}

#[test]
fn scroll_event_reports_metrics_and_does_not_bubble() {
    let mut s = open(&recur_tests::events::APP);
    let sc = s.box_bounds("ScrollBody").unwrap();
    s.pointer_moved(sc[0] + 20.0, sc[1] + 20.0);
    s.wheel(40.0, 50.0);
    s.ui_check();
    let txt = s.text();
    // Scroll container uses default content-box (200x80 inside 1px border), content 320x300.
    assert!(txt.contains("scroll=50,40/80,200/300,320\n"), "{txt}");
    assert!(txt.contains("outerScrolls=0\n"), "{txt}");
}

#[test]
fn an_element_that_steps_aside_does_so_once_per_move() {
    let mut s = open(&recur_tests::events::APP);
    let b = s.box_bounds("Dodger").unwrap();
    for (i, want) in ["1:away", "1:home", "2:away", "2:home"].iter().enumerate() {
        s.pointer_moved(b[0] + 5.0 + i as f32, b[1] + 5.0);
        s.ui_check();
        assert!(s.text().contains(&format!("dodges={want}\n")), "{want}: {}", s.text());
    }
}

#[test]
fn a_click_on_a_disabled_button_takes_the_focus_from_a_field() {
    let mut s = open(&recur_tests::events::APP);
    s.click_field("TypeHere");
    let b = s.bounds("DisabledBtn").unwrap();
    s.pointer_moved(b[0] + 5.0, b[1] + 5.0);
    s.pointer_down();
    s.pointer_up();
    assert_eq!(s.focused(), "");
}
