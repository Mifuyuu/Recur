//! The to-do example, used the way a person would.
use recur_runtime::Session;
use recur_tests::*;

#[track_caller]
fn expect(s: &Session, lines: &[&str]) {
    for l in lines {
        assert!(s.text().lines().any(|x| x == *l), "missing {l:?} in:\n{}", s.text());
    }
}
fn gone(s: &Session, line: &str) -> bool {
    !s.text().lines().any(|l| l == line)
}

#[test]
fn typing_adds_items() {
    let mut s = open(&todo::APP);
    // Ready to type at once.
    assert_eq!(s.focused(), "รายการใหม่");
    s.type_keys("ไปรับผ้าที่ร้าน\n");
    expect(&s, &["ไปรับผ้าที่ร้าน", "เพิ่ม ไปรับผ้าที่ร้าน แล้ว", "3", "จาก 4 รายการ"]);
    assert_eq!(s.value_of("รายการใหม่"), "");
    // Nothing but spaces adds nothing, by key or by button.
    s.type_keys("   \n");
    s.click("เพิ่ม");
    expect(&s, &["จาก 4 รายการ"]);
    s.click_field("รายการใหม่");
    s.press("ctrl+a");
    s.type_keys("รดน้ำต้นไม้");
    s.click("เพิ่ม");
    expect(&s, &["รดน้ำต้นไม้", "จาก 5 รายการ"]);
}

#[test]
fn items_can_be_edited_and_edits_dropped() {
    let mut s = open(&todo::APP);
    // The third row's button, reached by Tab from the field: filters, then rows of box, edit, delete.
    let mut order = vec![];
    for _ in 0..13 {
        s.press("Tab");
        order.push(s.focused());
    }
    assert_eq!(order[..3], ["ทั้งหมด", "ยังไม่เสร็จ", "เสร็จแล้ว"]);
    assert_eq!(order[4..6], ["แก้ไข", "ลบ"]);
    assert_eq!(order[12], "รายการใหม่", "the disabled button is left out: {order:?}");
    (0..3).for_each(|_| s.press("shift+Tab"));
    s.press("Tab");
    assert_eq!(s.focused(), "แก้ไข");
    s.press("Enter");
    assert_eq!(s.focused(), "แก้ข้อความ");
    assert_eq!(s.typing().unwrap(), ("โทรหาแม่".into(), "".into(), "".into()));
    s.type_keys("ตอนเย็น");
    s.press("Enter");
    expect(&s, &["โทรหาแม่ตอนเย็น", "แก้เป็น โทรหาแม่ตอนเย็น แล้ว"]);
    // Escape leaves the item as it was.
    s.click("แก้ไข");
    s.press("ctrl+a");
    s.type_keys("x");
    s.press("Escape");
    expect(&s, &["ซื้อน้ำดื่มกับข้าวสาร"]);
    // So does saving nothing.
    s.click("แก้ไข");
    s.press("ctrl+a");
    s.press("Delete");
    s.press("Enter");
    expect(&s, &["ซื้อน้ำดื่มกับข้าวสาร"]);
}

#[test]
fn ticking_filtering_and_deleting() {
    let mut s = open(&todo::APP);
    // A click on the words ticks the box beside them.
    s.click("โทรหาแม่");
    expect(&s, &["1"]);
    s.click("ยังไม่เสร็จ");
    expect(&s, &["ซื้อน้ำดื่มกับข้าวสาร"]);
    assert!(gone(&s, "โทรหาแม่"));
    s.click("ลบ");
    expect(&s, &["ไม่มีรายการในหมวดนี้", "ลบแล้ว 1 รายการ"]);
    // The message goes away by itself.
    s.tick(3900.0);
    expect(&s, &["ลบแล้ว 1 รายการ"]);
    s.tick(4001.0);
    assert!(gone(&s, "ลบแล้ว 1 รายการ"));
    assert_eq!(s.next_tick(), None, "nothing left to wake up for");
    s.click("เสร็จแล้ว");
    expect(&s, &["โทรหาแม่", "ส่งพัสดุที่ไปรษณีย์ก่อนบ่ายสาม"]);
}

#[test]
fn copying_from_one_item_into_another() {
    let mut s = open(&todo::APP);
    s.click("แก้ไข");
    // The last Thai word: there are no spaces to go by.
    s.press("ctrl+shift+ArrowLeft");
    let word = s.typing().unwrap().1;
    assert_eq!(word, "สาร");
    s.press("ctrl+c");
    s.press("Escape");
    s.click_field("รายการใหม่");
    s.press("ctrl+v");
    s.type_keys("สองถุง\n");
    expect(&s, &["สารสองถุง"]);
}

#[test]
fn long_use_leaves_nothing_behind() {
    let mut s = open(&todo::APP);
    let once = |s: &mut Session| {
        s.click_field("รายการใหม่");
        s.type_keys("ลองใช้ซ้ำ\n");
        s.click("แก้ไข");
        s.press("Escape");
        // The new item is the last row.
        s.press("shift+Tab");
        while s.focused() != "ลบ" {
            s.press("shift+Tab");
        }
        s.press("Enter");
    };
    once(&mut s);
    once(&mut s);
    let nodes = s.node_count();
    (0..200).for_each(|_| once(&mut s));
    assert_eq!(s.node_count(), nodes);
}

// ---- what is left after closing ----

fn file(d: &std::path::Path, n: &str) -> std::path::PathBuf {
    d.join("recur-todo/files").join(n)
}
fn add(s: &mut Session, t: &str) {
    s.click_field("รายการใหม่");
    s.type_keys(&format!("{t}\n"));
}

#[test]
fn items_are_there_after_closing_and_opening() {
    let d = folder();
    let mut s = open_in(&todo::APP, &d);
    add(&mut s, "ซื้อไข่ \"เบอร์ 0\"");
    s.click("โทรหาแม่");
    // Closed at once, with the save perhaps still under way.
    assert_eq!(s.close(), Default::default());
    drop(s);
    let mut s = open_in(&todo::APP, &d);
    expect(&s, &["ซื้อไข่ \"เบอร์ 0\"", "2", "จาก 4 รายการ"]);
    s.click("เสร็จแล้ว");
    expect(&s, &["โทรหาแม่"]);
    s.click("ทั้งหมด");
    // Deleting everything is also kept: the examples do not come back.
    (0..4).for_each(|_| s.click("ลบ"));
    s.close();
    drop(s);
    let mut s = open_in(&todo::APP, &d);
    expect(&s, &["ไม่มีรายการในหมวดนี้", "จาก 0 รายการ"]);
    add(&mut s, "ใหม่");
    s.wait_native(5000);
    assert!(!s.text().contains("ยังไม่ได้บันทึก"), "{}", s.text());
    // Numbers of deleted items are not used again.
    assert_eq!(std::fs::read_to_string(file(&d, "todos.json")).unwrap(), "{\"todos\":[{\"id\":5,\"text\":\"ใหม่\",\"done\":false}],\"nextId\":6}");
}

#[test]
fn a_damaged_file_is_said_and_the_version_before_opens() {
    let d = folder();
    let mut s = open_in(&todo::APP, &d);
    add(&mut s, "หนึ่ง");
    s.wait_native(5000);
    add(&mut s, "สอง");
    s.close();
    drop(s);
    let whole = std::fs::read(file(&d, "todos.json")).unwrap();
    std::fs::write(file(&d, "todos.json"), &whole[..whole.len() / 2]).unwrap();
    let mut s = open_in(&todo::APP, &d);
    let words = "ไฟล์ล่าสุดเสีย จึงเปิดรายการที่บันทึกไว้ก่อนหน้านั้นแทน สิ่งที่เพิ่งแก้อาจหายไป";
    expect(&s, &[words, "หนึ่ง"]);
    assert!(gone(&s, "สอง"));
    add(&mut s, "สาม");
    s.wait_native(5000);
    expect(&s, &[words]);
    s.click("รับทราบ");
    assert!(gone(&s, words));
    s.close();
    drop(s);
    expect(&open_in(&todo::APP, &d), &["หนึ่ง", "สาม"]);
}

#[test]
fn when_nothing_can_be_read_nothing_is_overwritten() {
    let d = folder();
    std::fs::create_dir_all(file(&d, "")).unwrap();
    std::fs::write(file(&d, "todos.json"), "{\"todos\":[{\"id\":1,").unwrap();
    let mut s = open_in(&todo::APP, &d);
    expect(&s, &["เปิดรายการที่บันทึกไว้ไม่ได้: The file is damaged and cannot be opened"]);
    add(&mut s, "ห้ามเขียนทับ");
    s.wait_native(5000);
    assert_eq!(std::fs::read_to_string(file(&d, "todos.json")).unwrap(), "{\"todos\":[{\"id\":1,");
    // Starting over is a choice, and the damaged file stays beside the new one.
    s.click("เริ่มรายการใหม่");
    s.wait_native(5000);
    expect(&s, &["จาก 0 รายการ"]);
    assert_eq!(std::fs::read_to_string(file(&d, "todos.json.recur-damaged")).unwrap(), "{\"todos\":[{\"id\":1,");
    s.close();
    drop(s);
    // Data of another version of the app is not thrown away either.
    std::fs::write(file(&d, "todos.json"), "{\"todos\":[{\"id\":\"x\"}],\"nextId\":1}").unwrap();
    expect(&open_in(&todo::APP, &d), &["เปิดรายการที่บันทึกไว้ไม่ได้: The data in the file does not match what this version of the app expects"]);
}

#[test]
fn a_save_that_fails_is_said_and_can_be_tried_again() {
    let d = folder();
    let mut s = open_in(&todo::APP, &d);
    add(&mut s, "ก่อน");
    s.wait_native(5000);
    // Something stands where the new version would be written.
    std::fs::create_dir(file(&d, "todos.json.recur-tmp")).unwrap();
    add(&mut s, "ระหว่าง");
    s.wait_native(5000);
    // Windows and macOS call it a lack of rights.
    let words = if cfg!(any(windows, target_os = "macos")) { "ยังไม่ได้บันทึก: The system does not let the app read or write here" } else { "ยังไม่ได้บันทึก: The file could not be read or written" };
    expect(&s, &[words, "ระหว่าง"]);
    assert!(std::fs::read_to_string(file(&d, "todos.json")).unwrap().contains("ก่อน"), "the old file is whole");
    std::fs::remove_dir(file(&d, "todos.json.recur-tmp")).unwrap();
    s.click("ลองบันทึกอีกครั้ง");
    s.wait_native(5000);
    assert!(gone(&s, words));
    assert!(std::fs::read_to_string(file(&d, "todos.json")).unwrap().contains("ระหว่าง"));
}

#[test]
fn two_windows_do_not_undo_each_other() {
    let d = folder();
    let mut a = open_in(&todo::APP, &d);
    add(&mut a, "จากหน้าต่างแรก");
    a.wait_native(5000);
    let mut b = open_in(&todo::APP, &d);
    expect(&b, &["แอปนี้เปิดอยู่อีกหน้าต่างหนึ่ง สิ่งที่แก้ในหน้าต่างนี้จะไม่ถูกบันทึก", "จากหน้าต่างแรก"]);
    add(&mut b, "จากหน้าต่างที่สอง");
    b.wait_native(5000);
    expect(&b, &["ยังไม่ได้บันทึก: This app is open in another window, so this window cannot save"]);
    add(&mut a, "ต่อ");
    a.close();
    let t = std::fs::read_to_string(file(&d, "todos.json")).unwrap();
    assert!(t.contains("จากหน้าต่างแรก") && t.contains("ต่อ") && !t.contains("ที่สอง"));
}

#[test]
fn an_app_that_encrypts_never_saves_plain_text() {
    let d = folder();
    let locked = recur_runtime::App { encrypt_files: true, ..todo::APP };
    let mut a = open_in(&locked, &d);
    add(&mut a, "private words");
    a.wait_native(5000);
    if cfg!(windows) {
        let saved = std::fs::read(file(&d, "todos.json")).unwrap();
        assert!(!saved.windows(7).any(|w| w == b"private"));
        a.close();
        expect(&open_in(&locked, &d), &["private words"]);
    } else {
        expect(&a, &["ยังไม่ได้บันทึก: The data could not be encrypted, so it was not saved"]);
        assert!(!file(&d, "todos.json").exists());
    }
}

#[test]
fn a_todo_app_without_rights_says_so() {
    let bare = recur_runtime::App { permissions: &[], ..todo::APP };
    expect(&open(&bare), &["เปิดรายการที่บันทึกไว้ไม่ได้: This app does not have permission to do this"]);
}
