//! What a screen reader is told, and what it can do.
use accesskit::{Action, ActionData, ActionRequest, NodeId, Role, TextPosition, TextSelection, Toggled, TreeId, TreeUpdate};
use recur_runtime::{access, Session};
use recur_tests::*;
use std::collections::HashMap;

fn tree(s: &mut Session) -> TreeUpdate {
    let t = access::tree(s, "title", 1.0);
    // The rules of the tree: every child exists, every node has one parent.
    let ids: HashMap<NodeId, usize> = t.nodes.iter().enumerate().map(|(i, n)| (n.0, i)).collect();
    assert_eq!(ids.len(), t.nodes.len(), "an id was used twice");
    let mut seen = 1;
    for (_, n) in &t.nodes {
        for c in n.children() {
            assert!(ids.contains_key(c));
            seen += 1;
        }
    }
    assert_eq!(seen, t.nodes.len());
    assert!(ids.contains_key(&t.focus));
    for (_, n) in t.nodes.iter().filter(|n| n.1.role() == Role::TextRun) {
        assert_eq!(n.character_lengths().iter().map(|l| *l as usize).sum::<usize>(), n.value().unwrap().len());
        assert_eq!(n.character_positions().unwrap().len(), n.character_lengths().len());
    }
    t
}
/// One line per element: depth, role, name, value.
fn outline(t: &TreeUpdate) -> Vec<String> {
    fn go(t: &TreeUpdate, id: NodeId, depth: usize, out: &mut Vec<String>) {
        let n = &t.nodes.iter().find(|n| n.0 == id).unwrap().1;
        let mut l = format!("{}{:?}", "  ".repeat(depth), n.role());
        if let Some(x) = n.label() { l += &format!(" \"{x}\"") }
        if let Some(x) = n.value() { l += &format!(" = \"{x}\"") }
        if let Some(x) = n.toggled() { l += if x == Toggled::True { " on" } else { " off" } }
        if let Some(x) = n.size_of_set() { l += &format!(" of {x}") }
        if let Some(x) = n.position_in_set() { l += &format!(" #{}", x + 1) }
        if n.is_disabled() { l += " disabled" }
        if t.focus == id { l += " *" }
        out.push(l);
        n.children().iter().for_each(|c| go(t, *c, depth + 1, out));
    }
    let mut out = vec![];
    go(t, NodeId(0), 0, &mut out);
    out
}
fn by_name(t: &TreeUpdate, name: &str) -> NodeId {
    t.nodes.iter().find(|n| n.1.label() == Some(name)).unwrap_or_else(|| panic!("no {name}: {:#?}", outline(t))).0
}
fn ask(s: &mut Session, action: Action, target_node: NodeId, data: Option<ActionData>) {
    access::act(s, &ActionRequest { action, target_tree: TreeId::ROOT, target_node, data });
    s.ui_check();
}

#[test]
fn the_todo_app_reads_well() {
    let mut s = open(&todo::APP);
    s.type_keys("กี่");
    let got = outline(&tree(&mut s));
    let want = r#"Window "title"
  Header
    Heading "สิ่งที่ต้องทำ"
    Label = "เหลืออีก 2 จาก 3 รายการ"
  Form
    TextInput "รายการใหม่" = "กี่" *
      TextRun = "กี่"
    Button "เพิ่ม"
  Navigation "เลือกหมวด"
    Button "ทั้งหมด"
    Button "ยังไม่เสร็จ"
    Button "เสร็จแล้ว"
  Main
    List of 3
      ListItem "ซื้อน้ำดื่มกับข้าวสาร" #1
        CheckBox "ซื้อน้ำดื่มกับข้าวสาร" off
        Label = "ซื้อน้ำดื่มกับข้าวสาร"
        Button "แก้ไข ซื้อน้ำดื่มกับข้าวสาร"
        Button "ลบ ซื้อน้ำดื่มกับข้าวสาร"
      ListItem "ส่งพัสดุที่ไปรษณีย์ก่อนบ่ายสาม" #2
        CheckBox "ส่งพัสดุที่ไปรษณีย์ก่อนบ่ายสาม" on
        Label = "ส่งพัสดุที่ไปรษณีย์ก่อนบ่ายสาม"
        Button "แก้ไข ส่งพัสดุที่ไปรษณีย์ก่อนบ่ายสาม"
        Button "ลบ ส่งพัสดุที่ไปรษณีย์ก่อนบ่ายสาม"
      ListItem "โทรหาแม่" #3
        CheckBox "โทรหาแม่" off
        Label = "โทรหาแม่"
        Button "แก้ไข โทรหาแม่"
        Button "ลบ โทรหาแม่"
  GenericContainer"#;
    assert_eq!(got.join("\n"), want);
    // The first level is number zero in this tree.
    let t = tree(&mut s);
    assert_eq!(t.nodes.iter().find(|n| n.1.role() == Role::Heading).unwrap().1.level(), Some(0));
}

#[test]
fn what_it_asks_for_happens() {
    let mut s = open(&todo::APP);
    let t = tree(&mut s);
    ask(&mut s, Action::Click, by_name(&t, "โทรหาแม่"), None);
    assert!(outline(&tree(&mut s)).iter().any(|l| l.contains("CheckBox \"โทรหาแม่\" on")));
    ask(&mut s, Action::Click, by_name(&t, "แก้ไข โทรหาแม่"), None);
    let t = tree(&mut s);
    let field = by_name(&t, "แก้ข้อความ");
    assert_eq!(t.focus, field);
    ask(&mut s, Action::SetValue, field, Some(ActionData::Value("โทรหาพ่อ".into())));
    ask(&mut s, Action::Click, by_name(&t, "บันทึก"), None);
    let t = tree(&mut s);
    assert!(outline(&t).iter().any(|l| l.contains("CheckBox \"โทรหาพ่อ\"")));
    // The message is announced: it sits in a part marked as live.
    let live = t.nodes.iter().find(|n| n.1.live().is_some()).unwrap();
    let said = &t.nodes.iter().find(|n| n.0 == live.1.children()[0]).unwrap().1;
    assert_eq!(said.value(), Some("แก้เป็น โทรหาพ่อ แล้ว"));
    // Asking for something that has gone away does nothing.
    ask(&mut s, Action::Click, field, None);
    ask(&mut s, Action::Click, NodeId(u64::MAX), None);
}

#[test]
fn text_fields_line_by_line() {
    let mut s = open(&fields::APP);
    let t = tree(&mut s);
    let note = by_name(&t, "note");
    let kids = |t: &TreeUpdate| t.nodes.iter().find(|n| n.0 == note).unwrap().1.children().to_vec();
    let value = |t: &TreeUpdate, id: NodeId| t.nodes.iter().find(|n| n.0 == id).unwrap().1.value().unwrap().to_string();
    let rows = kids(&t);
    assert_eq!(rows.iter().map(|r| value(&t, *r)).collect::<Vec<_>>(), ["one\n", "two"]);
    ask(&mut s, Action::Focus, note, None);
    let at = |node, character_index| TextPosition { node, character_index };
    let sel = TextSelection { anchor: at(rows[0], 1), focus: at(rows[1], 2) };
    ask(&mut s, Action::SetTextSelection, note, Some(ActionData::SetTextSelection(sel)));
    assert_eq!(s.typing().unwrap().1, "ne\ntw");
    let t = tree(&mut s);
    assert_eq!(t.nodes.iter().find(|n| n.0 == note).unwrap().1.text_selection(), Some(&sel));
    ask(&mut s, Action::ReplaceSelectedText, note, Some(ActionData::Value("กี่".into())));
    assert_eq!(s.value_of("note"), "oกี่o");

    // Hidden text is not given away.
    s.click_field("secret");
    s.type_keys("abc");
    let t = tree(&mut s);
    let all = outline(&t).join("\n");
    assert!(all.contains("PasswordInput = \"•••\"") && !all.contains("abc"), "{all}");
    let id = t.focus;
    assert_eq!(t.nodes.iter().find(|n| n.0 == id).unwrap().1.placeholder(), Some("secret"));
    // A field that is switched off stays as it is.
    let off = t.nodes.iter().find(|n| n.1.placeholder() == Some("off")).unwrap().0;
    ask(&mut s, Action::SetValue, off, Some(ActionData::Value("x".into())));
    assert_eq!(s.value_of("off"), "");
}

#[test]
fn every_test_app_gives_a_sound_tree() {
    for app in [&counter::APP, &list::APP, &layout::APP, &language::APP, &state::APP, &inline::APP, &fields::APP, &effects::APP, &pictures::APP, &photos::APP] {
        let mut s = open(app);
        tree(&mut s);
    }
    let mut s = open(&pictures::APP);
    assert!(outline(&tree(&mut s)).iter().any(|l| l.trim_start().starts_with("Image \"")));
}

/// Rows given out, by their place in the list, and the size of the whole list.
fn rows(t: &TreeUpdate) -> (Vec<(usize, NodeId, String)>, usize) {
    let list = &t.nodes.iter().find(|n| n.1.size_of_set().is_some()).expect("a list").1;
    let rows = list.children().iter().filter_map(|c| {
        let n = &t.nodes.iter().find(|n| n.0 == *c).unwrap().1;
        Some((n.position_in_set()?, *c, n.label().unwrap_or_default().to_string()))
    });
    (rows.collect(), list.size_of_set().unwrap())
}

#[test]
fn long_lists_give_out_what_is_near_and_say_how_long_they_are() {
    let mut s = open(&list::APP);
    let t = tree(&mut s);
    assert!(t.nodes.len() < 250, "{} nodes", t.nodes.len());
    let (first, all) = rows(&t);
    assert_eq!(all, 1000);
    assert_eq!(first[0].0, 0);
    // A screen reader goes from row to row and brings each one into view. That way it reaches the end,
    // with no row left out.
    let mut seen = 0;
    let mut steps = 0;
    while seen < all {
        let t = tree(&mut s);
        assert!(t.nodes.len() < 500, "{} nodes", t.nodes.len());
        let (near, all) = rows(&t);
        assert!(near.windows(2).all(|w| w[1].0 == w[0].0 + 1), "rows in between are missing");
        assert_eq!(all, 1000);
        assert!(near[0].0 <= seen && near.last().unwrap().0 >= seen, "row {seen} cannot be reached from {:?}", near.iter().map(|r| r.0).collect::<Vec<_>>());
        seen = near.last().unwrap().0 + 1;
        ask(&mut s, Action::ScrollIntoView, near.last().unwrap().1, None);
        steps += 1;
    }
    assert!(steps < 200);
    let (last, _) = rows(&tree(&mut s));
    assert!(last.last().unwrap().2.contains("1000"), "{:?}", last.last());
    // And back to the top.
    s.pointer_moved(300.0, 400.0);
    s.wheel(0.0, -1e9);
    assert_eq!(rows(&tree(&mut s)).0[0].0, 0);
}

#[test]
fn the_focus_is_always_given_out() {
    let mut s = open(&list::APP);
    // Backwards from the start is the last button of the last row, far below.
    s.press("shift+Tab");
    let t = tree(&mut s);
    let focused = |t: &TreeUpdate| t.nodes.iter().find(|n| n.0 == t.focus).unwrap().1.clone();
    assert_eq!((focused(&t).role(), focused(&t).label()), (Role::Button, Some("ลบ")));
    let (near, _) = rows(&t);
    assert_eq!(near.last().unwrap().0, 999);
    // Going on by Tab, one button at a time, never loses it.
    for _ in 0..60 {
        s.press("shift+Tab");
        let t = tree(&mut s);
        assert_eq!(focused(&t).role(), Role::Button);
        let near = rows(&t).0;
        assert!(near.windows(2).all(|w| w[1].0 == w[0].0 + 1));
    }
    // Scrolled far away, the row with the focus is still there.
    let at = tree(&mut s).focus;
    s.pointer_moved(300.0, 400.0);
    s.wheel(0.0, -1e9);
    let t = tree(&mut s);
    assert_eq!(t.focus, at);
    let near = rows(&t).0;
    assert!(near[0].0 == 0 && near.last().unwrap().0 > 900);
}

#[test]
fn a_virtual_list_says_how_long_it_really_is() {
    let mut s = open(&rows::APP);
    let t = tree(&mut s);
    let (near, all) = rows(&t);
    assert_eq!((all, near[0].0), (100_000, 0));
    assert!(near.len() > 15 && near.windows(2).all(|w| w[1].0 == w[0].0 + 1), "{near:?}");
    let mut seen = 0;
    for _ in 0..40 {
        let (near, _) = rows(&tree(&mut s));
        assert!(near[0].0 <= seen && near.last().unwrap().0 > seen, "stuck at {seen}: {near:?}");
        assert!(near.windows(2).all(|w| w[1].0 == w[0].0 + 1));
        seen = near.last().unwrap().0;
        ask(&mut s, Action::ScrollIntoView, near.last().unwrap().1, None);
    }
    assert!(seen > 400, "{seen}");
    // Works from inside a row too, however far away it is now.
    s.click("after");
    s.press("shift+Tab");
    s.press("shift+Tab");
    let t = tree(&mut s);
    let f = t.nodes.iter().find(|n| n.0 == t.focus).unwrap();
    assert_eq!(f.1.label(), Some("Row 99999 pressed 0"));
    assert_eq!(rows(&t).0.last().unwrap().0, 99_999);
    assert!(s.node_count() < 1000);
}

#[test]
fn the_menu_can_be_read_and_used() {
    let mut s = open(&picking::APP);
    let b = s.bounds("Middle part").unwrap();
    s.pointer_moved(b[0] + 5.0, b[1] + 5.0);
    s.context_menu();
    let t = tree(&mut s);
    let o = outline(&t);
    assert!(o.iter().any(|l| l.trim() == "Menu *"), "{o:#?}");
    assert!(o.iter().any(|l| l.trim_start().starts_with("MenuItem ") && l.ends_with("disabled")), "{o:#?}");
    let last = o.iter().rev().find(|l| l.trim_start().starts_with("MenuItem ")).unwrap().trim().to_string();
    s.press("ArrowDown");
    let t = tree(&mut s);
    assert!(outline(&t).iter().any(|l| l.contains("MenuItem") && l.ends_with('*')), "{:#?}", outline(&t));
    // "Select all" is the last one.
    let id = by_name(&t, last.split('"').nth(1).unwrap());
    ask(&mut s, Action::Click, id, None);
    assert!(!s.menu_is_open());
    assert!(s.selected_text().contains("Middle part"));
    assert!(!outline(&tree(&mut s)).iter().any(|l| l.contains("Menu")));
}

#[test]
fn icons_are_read_only_when_they_have_a_name() {
    let mut s = open(&drawings::APP);
    let got = outline(&tree(&mut s));
    let count = |w: &str| got.iter().filter(|l| l.contains(w)).count();
    assert_eq!((count("Image \"หัวใจ\""), count("Image \"เหรียญ\""), count("Image \"ดวงอาทิตย์\""), count("Image")), (3, 3, 1, 7), "{got:#?}");
    // The icon in a button says nothing of its own.
    assert_eq!(count("Button \"More\""), 1, "{got:#?}");
    // What moves is not told step by step, only where it ends.
    s.painted();
    s.click("More");
    assert!(s.painted());
    s.tick(100.0);
    s.tick(150.0);
    assert!(!s.painted());
    s.tick(1000.0);
    assert!(s.painted());
}

#[test]
fn buttons_of_the_window_have_names() {
    let mut s = open(&topbar::APP);
    let names = |s: &mut Session| tree(s).nodes.iter().filter(|n| n.1.role() == Role::Button).filter_map(|n| n.1.label().map(String::from)).collect::<Vec<_>>();
    assert_eq!(names(&mut s), ["over", "Minimize", "Maximize", "Close", "stay", "a", "b", "c", "leave", "Maximize"]);
    s.set_window(true, true);
    assert_eq!(names(&mut s)[2], "Restore");
    let id = by_name(&tree(&mut s), "Minimize");
    ask(&mut s, Action::Click, id, None);
    assert_eq!(s.take_asks(), [recur_runtime::bar::Ask::Minimize]);
}

#[test]
fn components_say_what_they_are() {
    let mut s = open(&kit::APP);
    let all = |s: &mut Session| outline(&tree(s)).iter().map(|l| l.trim().to_string()).collect::<Vec<_>>();
    let t = all(&mut s);
    for want in ["Switch \"Sounds\" on", "ComboBox \"Fruit: Banana\"", "TabList", "Tab \"Day\"", "TabPanel \"Day\""] {
        assert!(t.iter().any(|l| l.starts_with(want)), "{want}: {t:#?}");
    }
    s.click("Banana");
    let t = all(&mut s);
    assert!(t.iter().any(|l| l.starts_with("ListBox \"Fruit\"")) && t.iter().any(|l| l.starts_with("ListBoxOption \"Banana\"")), "{t:#?}");
    s.press("Escape");
    s.click("Ask");
    assert!(all(&mut s).iter().any(|l| l.starts_with("AlertDialog \"Sure?\"")));
    s.press("Escape");
    s.click("Charts");
    assert!(all(&mut s).iter().any(|l| l.starts_with("Image \"Visits. Jan: Web 23. Feb: Web 11\"")));
}
