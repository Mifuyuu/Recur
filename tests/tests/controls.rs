//! Semantic tags (`ul`, `ol`, `li`, `hr`, `pre`), `<label htmlFor>`, `readOnly`, `<input type="radio">`, and `<input type="range">`.
use accesskit::{Action, ActionData, ActionRequest, NodeId, Role, Toggled, TreeId};
use recur_runtime::{access, Session};
use recur_tests::{controls, open};

fn picture(s: &mut Session, w: u32, h: u32) -> Vec<u32> {
    let mut px = vec![0u32; (w * h) as usize];
    s.draw_cpu(&mut px, (w, h), 1.0, &mut Default::default());
    px
}

fn rgb(p: u32) -> [u8; 3] {
    [(p >> 16 & 255) as u8, (p >> 8 & 255) as u8, (p & 255) as u8]
}

#[test]
fn semantic_lists_hr_and_pre_render_markers_and_roles() {
    let mut s = open(&controls::APP);
    let li1 = s.bounds("Bullet one").unwrap();
    let ol1 = s.bounds("First item").unwrap();
    // Both ul and ol indent their items by 28px padding + 16px body padding = 44px.
    assert!((li1[0] - 44.0).abs() < 1.0, "ul item x: {li1:?}");
    assert!((ol1[0] - 44.0).abs() < 1.0, "ol item x: {ol1:?}");

    // Left gutter must contain dark marker pixels for both bullet (`•`) and number (`1.`).
    let px = picture(&mut s, 600, 700);
    let has_ink = |y0: usize, y1: usize| {
        let mut dark = 0;
        for y in y0..y1.min(700) {
            for x in 16..42 {
                let c = rgb(px[y * 600 + x]);
                if c[0] < 120 && c[1] < 120 && c[2] < 120 {
                    dark += 1;
                }
            }
        }
        dark
    };
    assert!(has_ink(li1[1] as usize, (li1[1] + li1[3]) as usize) > 3, "bullet marker not drawn");
    assert!(has_ink(ol1[1] as usize, (ol1[1] + ol1[3]) as usize) > 5, "numbered marker not drawn");

    // `list-style: none` takes the marker away.
    let plain = s.bounds("No marker").unwrap();
    assert_eq!(has_ink(plain[1] as usize, (plain[1] + plain[3]) as usize), 0, "marker drawn in spite of list-style: none");
    // `<pre>` keeps its lines and spaces.
    let pre = s.boxes().into_iter().find(|b| b.0 == "pre").unwrap();
    assert_eq!(pre.2, "code {\n  block");
    assert!(pre.1[3] > 1.8 * li1[3], "pre has two lines: {pre:?}");

    // AccessKit exposes List, ListItem, Splitter (<hr>), and htmlFor labels.
    let tree = access::tree(&mut s, "Controls", 1.0);
    let roles: Vec<Role> = tree.nodes.iter().map(|n| n.1.role()).collect();
    assert!(roles.iter().filter(|&&r| r == Role::List).count() >= 2, "expected 2 lists");
    assert!(roles.contains(&Role::Splitter), "expected <hr> Splitter role");
    assert!(tree.nodes.iter().any(|n| n.1.role() == Role::TextInput && n.1.label() == Some("Your name")));
    assert!(tree.nodes.iter().any(|n| n.1.role() == Role::TextInput && n.1.label() == Some("Locked") && n.1.is_read_only()));
}

#[test]
fn label_html_for_and_read_only_work() {
    let mut s = open(&controls::APP);
    // Clicking <label htmlFor="name-box"> focuses the input so typing goes there.
    s.click("Your name");
    s.type_keys("Ada");
    assert!(s.text().contains("name:Ada"), "htmlFor did not focus input: {}", s.text());

    // Clicking <label htmlFor="agree-box"> toggles the checkbox.
    s.click("Accept terms");
    assert!(s.text().contains("agreed:yes"), "htmlFor did not toggle checkbox: {}", s.text());
    s.click("Accept terms");
    assert!(s.text().contains("agreed:no"));

    // readOnly field can be focused and copied, but blocks typing/backspace/paste.
    s.click("Locked");
    s.type_keys("EXTRA");
    s.press("Backspace");
    s.press("ctrl+a");
    s.press("ctrl+c");
    assert_eq!(s.clipboard_text(), "readonly-text");
    s.set_clipboard("NEW");
    s.press("ctrl+v");
    s.press("ctrl+x");
    s.press("ctrl+a");
    s.press("ctrl+c");
    assert_eq!(s.clipboard_text(), "readonly-text", "readOnly field allowed modification");
}

#[test]
fn radio_buttons_group_select_and_arrow_navigate() {
    let mut s = open(&controls::APP);
    assert!(s.text().contains("size:m:0"));

    // Clicking the already-checked radio's label does NOT fire onChange again.
    s.click("Medium");
    assert!(s.text().contains("size:m:0"), "clicking checked radio fired onChange: {}", s.text());

    // Clicking Large selects it and fires onChange with value="l".
    s.click("Large");
    assert!(s.text().contains("size:l:1"), "clicking Large failed: {}", s.text());

    // ArrowRight wraps around from Large -> Small!
    s.press("ArrowRight");
    assert!(s.text().contains("size:s:2"), "ArrowRight did not wrap to Small: {}", s.text());

    // ArrowLeft wraps back to Large!
    s.press("ArrowLeft");
    assert!(s.text().contains("size:l:3"), "ArrowLeft did not wrap to Large: {}", s.text());

    // Uncontrolled radio group: clicking FreeB unchecks FreeA and checks FreeB.
    s.click("FreeB");
    assert!(s.text().contains("free:b"), "uncontrolled radio failed: {}", s.text());
    let tree = access::tree(&mut s, "Controls", 1.0);
    let toggled = |label: &str| tree.nodes.iter().find(|n| n.1.role() == Role::RadioButton && n.1.label() == Some(label)).unwrap().1.toggled();
    assert_eq!(toggled("FreeA"), Some(Toggled::False));
    assert_eq!(toggled("FreeB"), Some(Toggled::True));

    // Checked radio paints its accent-color (#ef4444) dot!
    let px = picture(&mut s, 600, 700);
    let lbl = s.bounds("Large").unwrap();
    let mut red = 0;
    for y in (lbl[1] as usize).saturating_sub(2)..((lbl[1] + 20.0) as usize).min(700) {
        for x in (lbl[0] as usize).saturating_sub(26)..(lbl[0] as usize) {
            let c = rgb(px[y * 600 + x]);
            if c[0] > 200 && c[1] < 100 && c[2] < 100 {
                red += 1;
            }
        }
    }
    assert!(red > 15, "checked radio dot not painted in accent color: red={red}");
}

#[test]
fn range_slider_supports_pointer_keyboard_and_screen_reader() {
    let mut s = open(&controls::APP);
    assert!(s.text().contains("vol:30"));

    // Focus via <label htmlFor="vol"> and drive with keyboard.
    s.click("Volume");
    s.press("ArrowRight");
    assert!(s.text().contains("vol:35"), "ArrowRight step failed: {}", s.text());
    s.press("PageUp");
    assert!(s.text().contains("vol:85"), "PageUp failed: {}", s.text());
    s.press("End");
    assert!(s.text().contains("vol:100"), "End failed: {}", s.text());
    s.press("Home");
    assert!(s.text().contains("vol:0"), "Home failed: {}", s.text());

    // Pointer click & drag on the 200px wide slider right next to the "Volume" label.
    let tree = access::tree(&mut s, "Controls", 1.0);
    let slider_node = tree.nodes.iter().find(|n| n.1.role() == Role::Slider && n.1.label() == Some("Volume")).unwrap();
    let b = slider_node.1.bounds().unwrap();
    let mid_y = ((b.y0 + b.y1) / 2.0) as f32;
    // Click near middle (~50%)
    s.pointer_moved(((b.x0 + b.x1) / 2.0) as f32, mid_y);
    s.pointer_down();
    assert!(s.text().contains("vol:50"), "pointer click middle failed: {}", s.text());
    // Drag to right end (100%)
    s.pointer_moved(b.x1 as f32 - 2.0, mid_y);
    assert!(s.text().contains("vol:100"), "pointer drag end failed: {}", s.text());
    s.pointer_up();

    // Screen reader Increment/Decrement/SetValue on uncontrolled slider.
    let free_id: NodeId = tree.nodes.iter().find(|n| n.1.role() == Role::Slider && n.1.label() == Some("Free slider")).unwrap().0;
    access::act(&mut s, &ActionRequest { action: Action::Increment, target_tree: TreeId::ROOT, target_node: free_id, data: None });
    assert!(s.text().contains("fvol:30"), "AccessKit Increment failed: {}", s.text());
    access::act(&mut s, &ActionRequest { action: Action::SetValue, target_tree: TreeId::ROOT, target_node: free_id, data: Some(ActionData::NumericValue(15.0)) });
    assert!(s.text().contains("fvol:15"), "AccessKit SetValue failed: {}", s.text());

    // Steps of 3 from 0 end at 9, not at the max of 11.
    s.click_field("Uneven");
    s.press("End");
    assert!(s.text().contains("uneven:9"), "last step wrong: {}", s.text());
}
