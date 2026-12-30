//! Several files and whole folders that people choose themselves.
use recur_native::{Ask, Mode};
use recur_runtime::Session;
use recur_tests::{folder, folders, native, open};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

fn answer(s: &mut Session, v: Vec<PathBuf>) -> Arc<Mutex<Vec<Ask>>> {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let a = asked.clone();
    s.engine().set_chooser(Box::new(move |ask| {
        a.lock().unwrap().push(ask.clone());
        v.clone()
    }));
    asked
}
#[track_caller]
fn after(s: &mut Session, button: &str) -> String {
    s.click(button);
    assert!(s.wait_native(10_000));
    s.text().lines().find_map(|l| l.strip_prefix("log")).unwrap().trim().to_string()
}

#[test]
fn many_files_and_a_folder() {
    let d = folder();
    std::fs::create_dir_all(d.join("sub")).unwrap();
    std::fs::write(d.join("a.txt"), "A").unwrap();
    std::fs::write(d.join("sub/b.txt"), "B").unwrap();
    let mut s = open(&folders::APP);

    let asked = answer(&mut s, vec![d.join("a.txt"), d.join("sub/b.txt")]);
    assert_eq!(after(&mut s, "many"), "files 2 a.txt=A,b.txt=B");
    assert_eq!(asked.lock().unwrap()[0], Ask { mode: Mode::OpenMany, name: String::new(), types: vec![".txt"], owner: 0 });

    // Without a folder, nothing can be listed.
    assert!(after(&mut s, "list").starts_with("no_folder"), "{}", s.text());
    let asked = answer(&mut s, vec![d.clone()]);
    assert!(after(&mut s, "folder").starts_with("folder "));
    assert_eq!(asked.lock().unwrap()[0], Ask { mode: Mode::Folder, name: String::new(), types: Vec::new(), owner: 0 });
    assert_eq!(after(&mut s, "list"), "names a.txt,sub/b.txt");
    assert_eq!(after(&mut s, "read"), "read b.txt B");
    assert_eq!(after(&mut s, "gone"), "not_found");

    // Cancelling is told.
    answer(&mut s, vec![]);
    assert_eq!(after(&mut s, "folder"), "cancelled");
    assert_eq!(after(&mut s, "many"), "cancelled");
}

#[test]
fn async_await_works_for_many_files_and_folder() {
    let d = folder();
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("a.txt"), "A").unwrap();
    std::fs::write(d.join("b.txt"), "B").unwrap();
    let mut s = open(&folders::APP);
    let d2 = d.clone();
    s.engine().set_chooser(Box::new(move |ask| match ask.mode {
        Mode::OpenMany => vec![d2.join("a.txt"), d2.join("b.txt")],
        Mode::Folder => vec![d2.clone()],
        _ => vec![],
    }));
    s.click("async");
    for _ in 0..8 {
        if s.text().contains("log async ") {
            break;
        }
        assert!(s.wait_native(10_000));
    }
    let line = s.text().lines().find_map(|l| l.strip_prefix("log")).unwrap().trim().to_string();
    assert!(line.starts_with("async 2 ") && line.ends_with(" 2 a.txt=A"), "{line}");
}

#[test]
fn folder_ops_require_dialog_open_permission() {
    let d = folder();
    std::fs::create_dir_all(&d).unwrap();
    let mut s = open(&native::APP);
    let asked = answer(&mut s, vec![d.clone()]);
    let e = s.engine();
    e.choose(Ask { mode: Mode::OpenMany, ..Default::default() }, String::new());
    e.choose(Ask { mode: Mode::Folder, ..Default::default() }, String::new());
    e.list_folder(1);
    e.open_in_folder(1, "a.txt".into());
    let (notes, _) = e.poll(8);
    assert_eq!(notes.len(), 4);
    for (_, n) in notes {
        let recur_native::Note::End(Err(f)) = n else { panic!() };
        assert_eq!(f.code, "denied");
    }
    assert!(asked.lock().unwrap().is_empty());
}

#[cfg(unix)]
#[test]
fn a_link_out_of_the_folder_is_not_followed() {
    let (d, outside) = (folder(), folder());
    std::fs::create_dir_all(d.join("sub")).unwrap();
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("secret.txt"), "S").unwrap();
    std::os::unix::fs::symlink(outside.join("secret.txt"), d.join("link.txt")).unwrap();
    std::fs::write(d.join("sub/b.txt"), "B").unwrap();
    let mut s = open(&folders::APP);
    answer(&mut s, vec![d.clone()]);
    after(&mut s, "folder");
    assert_eq!(after(&mut s, "list"), "names sub/b.txt");
}
