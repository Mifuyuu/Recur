//! Files that people choose themselves, from the side of an app.
use recur_native::{Ask, Mode};
use recur_runtime::Session;
use recur_tests::{chooser, folder, native, open};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// Answers the system's window with a path, and keeps what was asked.
fn answer(s: &mut Session, p: Option<PathBuf>) -> Arc<Mutex<Vec<Ask>>> {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let a = asked.clone();
    s.engine().set_chooser(Box::new(move |ask| {
        a.lock().unwrap().push(ask.clone());
        p.iter().cloned().collect()
    }));
    asked
}
#[track_caller]
fn after(s: &mut Session, button: &str) -> String {
    s.click(button);
    assert!(s.wait_native(10_000));
    s.text().lines().find_map(|l| l.strip_prefix("log")).unwrap().trim().to_string()
}
fn put(s: &mut Session, t: &str) {
    s.click_field("text");
    s.press("ctrl+a");
    s.set_clipboard(t);
    s.press("ctrl+v");
}
fn dir() -> PathBuf {
    let d = folder();
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn open_change_and_save() {
    let d = dir();
    let p = d.join("บันทึก.txt");
    std::fs::write(&p, "บรรทัดแรก\r\nสอง\r\n").unwrap();
    let mut s = open(&chooser::APP);
    assert!(after(&mut s, "save").starts_with("no_file"));
    let asked = answer(&mut s, Some(p.clone()));
    assert_eq!(after(&mut s, "open"), "opened บันทึก.txt");
    assert_eq!(asked.lock().unwrap()[0], Ask { mode: Mode::Open, name: String::new(), types: vec![".txt", ".md"], owner: 0 });
    // Windows' line ends are not the app's business, but they stay in the file.
    assert_eq!(s.value_of("text"), "บรรทัดแรก\nสอง\n");
    assert_eq!(after(&mut s, "save"), "saved บันทึก.txt");
    assert_eq!(std::fs::read_to_string(&p).unwrap(), "บรรทัดแรก\r\nสอง\r\n");
    put(&mut s, "ใหม่\nหมด");
    assert_eq!(after(&mut s, "save"), "saved บันทึก.txt");
    assert_eq!(std::fs::read_to_string(&p).unwrap(), "ใหม่\r\nหมด");
    // Another program changes it: not overwritten without being told to.
    std::fs::write(&p, "ของคนอื่น").unwrap();
    assert!(after(&mut s, "save").starts_with("changed"));
    assert_eq!(std::fs::read_to_string(&p).unwrap(), "ของคนอื่น");
    assert_eq!(after(&mut s, "replace"), "replaced");
    assert_eq!(std::fs::read_to_string(&p).unwrap(), "ใหม่\r\nหมด");
    // Nothing is left beside it.
    assert_eq!(std::fs::read_dir(&d).unwrap().count(), 1);
}

#[test]
fn save_somewhere_new() {
    let d = dir();
    let mut s = open(&chooser::APP);
    put(&mut s, "hello");
    let asked = answer(&mut s, Some(d.join("a.txt")));
    assert_eq!(after(&mut s, "save as"), "saved as a.txt");
    let a = asked.lock().unwrap()[0].clone();
    assert_eq!((a.mode, &*a.name), (Mode::Save, "new note.txt"));
    assert_eq!(std::fs::read_to_string(d.join("a.txt")).unwrap(), "hello");
    put(&mut s, "hello again");
    assert_eq!(after(&mut s, "save"), "saved a.txt");
    assert_eq!(std::fs::read_to_string(d.join("a.txt")).unwrap(), "hello again");
    // An effect sees each new file once.
    assert!(s.text().contains("file \"a.txt\" 2"), "{}", s.text());
    // Nobody chose anything.
    answer(&mut s, None);
    assert!(after(&mut s, "save as").starts_with("cancelled"));
    assert!(after(&mut s, "open").starts_with("cancelled"));
    assert!(s.text().contains("file \"a.txt\""));
    // A folder in the suggested name, or a trick with dots: refused before anything opens.
    let asked = answer(&mut s, Some(d.join("b.txt")));
    for n in ["../x.txt", "a/b.txt", "C:\\x", "nul", ""] {
        put(&mut s, if n.is_empty() { " " } else { n });
        assert!(after(&mut s, "save under text").starts_with("bad_name"), "{n}");
    }
    assert!(asked.lock().unwrap().is_empty() && !d.join("b.txt").exists());
}

#[test]
fn files_that_cannot_be_opened() {
    let d = dir();
    let mut s = open(&chooser::APP);
    std::fs::write(d.join("photo.txt"), [0xff, 0xd8, 0xff, 0xe0, 0, 1]).unwrap();
    std::fs::write(d.join("zero.txt"), "a\0b").unwrap();
    std::fs::write(d.join("large.txt"), "x".repeat(20_000)).unwrap();
    for (n, code) in [("photo.txt", "not_text"), ("zero.txt", "not_text"), ("large.txt", "too_large"), ("gone.txt", "not_found"), (".", "not_file")] {
        answer(&mut s, Some(d.join(n)));
        assert!(after(&mut s, "open").starts_with(code), "{n}: {}", s.text());
    }
    assert!(s.text().contains("file \"\""), "no file was handed over");
}

#[test]
fn one_window_at_a_time_and_cancel() {
    let mut s = open(&chooser::APP);
    let (go, wait) = std::sync::mpsc::channel::<()>();
    let wait = Mutex::new(wait);
    s.engine().set_chooser(Box::new(move |_| {
        let _ = wait.lock().unwrap().recv();
        vec![]
    }));
    s.click("open");
    let id_text = |s: &mut Session| {
        std::thread::sleep(std::time::Duration::from_millis(30));
        s.poll_native();
        s.text()
    };
    s.click("save as");
    assert!(id_text(&mut s).contains("log dialog_open"));
    s.click("cancel");
    go.send(()).unwrap();
    assert!(s.wait_native(5000));
    assert!(s.text().contains("log cancelled"));
    // Closing with the window open does not wait for it.
    s.click("open");
    let t = std::time::Instant::now();
    s.close();
    assert!(t.elapsed().as_millis() < 1000);
}

#[test]
fn an_app_without_the_right_gets_nothing() {
    let d = dir();
    std::fs::write(d.join("a.txt"), "secret").unwrap();
    let mut s = open(&native::APP);
    let asked = answer(&mut s, Some(d.join("a.txt")));
    let e = s.engine();
    e.choose(Ask::default(), String::new());
    e.choose(Ask { mode: Mode::Save, name: "a.txt".into(), ..Default::default() }, "x".into());
    e.save(1, "x".into(), true);
    let (notes, _) = e.poll(8);
    assert_eq!(notes.len(), 3);
    for (_, n) in notes {
        let recur_native::Note::End(Err(f)) = n else { panic!() };
        assert_eq!(f.code, "denied");
    }
    assert!(asked.lock().unwrap().is_empty(), "no window was opened");
    assert_eq!(std::fs::read_to_string(d.join("a.txt")).unwrap(), "secret");
}
