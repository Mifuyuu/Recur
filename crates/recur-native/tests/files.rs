//! Files, treated the way an attacker, a crash, a full disk and a second window would.
use recur_native::{Bad, Failure, Files, Info};
use std::fs;
use std::io::{BufRead, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

const LIMIT: usize = 1 << 20;

/// A folder with something precious outside the app's own folder.
struct Place(PathBuf);
impl Place {
    fn new() -> Place {
        static N: AtomicU32 = AtomicU32::new(0);
        let p = std::env::temp_dir().join(format!("recur-files-{}-{}", std::process::id(), N.fetch_add(1, Relaxed)));
        fs::create_dir_all(&p).unwrap();
        fs::write(p.join("secret.txt"), "outside").unwrap();
        Place(p)
    }
    fn open(&self) -> Files {
        Files::new(self.0.join("app"), LIMIT, true, false)
    }
    fn own(&self, n: &str) -> PathBuf {
        self.0.join("app/files").join(n)
    }
    fn untouched(&self) {
        assert_eq!(fs::read_to_string(self.0.join("secret.txt")).unwrap(), "outside");
        let mut all: Vec<String> = fs::read_dir(&self.0).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        all.sort();
        assert!(all == ["app", "secret.txt"] || all == ["secret.txt"], "{all:?}");
    }
}
impl Drop for Place {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn text(f: &mut Files, n: &str) -> Result<(String, Info), Failure> {
    f.read(n, Ok)
}
fn json(f: &mut Files, n: &str) -> Result<(String, Info), Failure> {
    f.read(n, |t| recur_native::json::check(&t).map(|_| t))
}
fn code<T: std::fmt::Debug>(r: Result<T, Failure>) -> &'static str {
    r.unwrap_err().code
}

#[test]
fn names_that_lead_elsewhere_are_refused() {
    let p = Place::new();
    let mut f = p.open();
    let outside = p.0.join("secret.txt").display().to_string();
    let long = "a".repeat(5000);
    let deep = "a/".repeat(50) + "b";
    let thai = "ก".repeat(100);
    for n in [
        // Up and out.
        "..", "../secret.txt", "../../secret.txt", "a/../../../secret.txt", "a/..", "./a", ".", "a/./b", "..\\..\\secret.txt", "a\\b", "....//secret.txt", "a/.. /b", "a/... /b", ".. ", "...",
        // From the top.
        "/etc/passwd", "//server/share/x", "\\\\server\\share\\x", "\\\\?\\C:\\x", "\\\\.\\PhysicalDrive0", "\\??\\C:\\x", "/", "//", outside.as_str(),
        // Drives, streams.
        "C:", "C:x", "c:/x", "C:\\x", "file:///etc/passwd", "a.txt:hidden", "a.txt::$DATA", "a/C:/x",
        // Devices, wherever they stand and however they are dressed.
        "CON", "con", "nul", "NUL.txt", "nul.tar.gz", "aux", "PRN.json", "COM1", "com9.log", "LPT1", "lpt0", "COM¹", "lpt³.txt", "CONIN$", "conout$", "a/con/b", "a/NUL", "nul .txt", "CLOCK$",
        // Two spellings of one file on Windows.
        "a.", "a ", "a. ", " a", "a./b",
        // Not names.
        "", "a//b", "a/", "/a", "a\0b", "a\nb", "a\u{7f}", "*", "a?", "<a>", "a|b", "\"a\"", long.as_str(), deep.as_str(), thai.as_str(),
        // Recur's own.
        "a.recur-old", "a.RECUR-tmp", ".recur-x/a",
    ] {
        assert_eq!(code(text(&mut f, n)), "bad_name", "read {n:?}");
        assert_eq!(code(f.write(n, "x", false)), "bad_name", "write {n:?}");
        assert_eq!(code(f.delete(n)), "bad_name", "delete {n:?}");
    }
    p.untouched();
    assert_eq!(f.list().unwrap(), Vec::<String>::new());
}

#[test]
fn ordinary_names_work() {
    let p = Place::new();
    let mut f = p.open();
    let names = ["a", "todos.json", "โน้ต/วันนี้ ตอนเช้า.txt", "a.b.c", ".hidden", "console.txt", "com10", "nullable.json", "a..b", "x/y/z/1/2/3/4/5"];
    for n in names {
        assert_eq!(code(text(&mut f, n)), "not_found");
        f.write(n, n, false).unwrap();
    }
    for n in names {
        assert_eq!(text(&mut f, n).unwrap(), (n.to_string(), Info::default()));
    }
    let mut want = names.map(String::from).to_vec();
    want.sort();
    assert_eq!(f.list().unwrap(), want);
    // A folder is not a file, and a file is not a folder.
    assert_eq!(code(text(&mut f, "x/y")), "bad_name");
    assert_eq!(code(f.delete("x")), "bad_name");
    assert_eq!(code(f.write("a/b", "x", false)), "bad_name");
    f.write("a", "second", false).unwrap();
    f.delete("a").unwrap();
    // Gone for good: no copy brings it back.
    assert_eq!(code(text(&mut f, "a")), "not_found");
    assert_eq!(code(f.delete("a")), "not_found");
    assert!(!f.list().unwrap().contains(&"a".into()));
    p.untouched();
}

#[cfg(unix)]
#[test]
fn links_are_not_followed() {
    use std::os::unix::fs::symlink;
    let p = Place::new();
    let mut f = p.open();
    f.write("real.txt", "inside", false).unwrap();
    symlink(p.0.join("secret.txt"), p.own("file")).unwrap();
    symlink(&p.0, p.own("folder")).unwrap();
    symlink(p.0.join("app/files/real.txt"), p.own("near")).unwrap();
    symlink("/nowhere", p.own("broken")).unwrap();
    for n in ["file", "folder/secret.txt", "folder", "near", "broken", "folder/new.txt"] {
        assert_eq!(code(text(&mut f, n)), "bad_name", "{n}");
        assert_eq!(code(f.write(n, "x", false)), "bad_name", "{n}");
        assert_eq!(code(f.delete(n)), "bad_name", "{n}");
    }
    assert_eq!(f.list().unwrap(), ["real.txt"]);
    // Links waiting where Recur puts its own files.
    symlink(p.0.join("secret.txt"), p.own("b.recur-tmp")).unwrap();
    symlink(p.0.join("secret.txt"), p.own("b.recur-old")).unwrap();
    assert_ne!(text(&mut f, "b").map(|t| t.0), Ok("outside".into()));
    f.write("b", "one", false).unwrap();
    f.write("b", "two", false).unwrap();
    assert_eq!(text(&mut f, "b").unwrap().0, "two");
    p.untouched();
    // A pipe must not make the app wait for ever.
    assert!(Command::new("mkfifo").arg(p.own("pipe")).status().unwrap().success());
    assert_eq!(code(text(&mut f, "pipe")), "bad_name");
}

#[test]
fn too_much_is_refused_and_changes_nothing() {
    let p = Place::new();
    let mut f = p.open();
    f.write("a", "small", false).unwrap();
    assert_eq!(code(f.write("a", &"x".repeat(LIMIT + 1), false)), "too_large");
    f.write("b", &"x".repeat(LIMIT), false).unwrap();
    assert_eq!(text(&mut f, "b").unwrap().0.len(), LIMIT);
    // A file that something else made too large.
    fs::write(p.own("c"), vec![b'x'; LIMIT + 1]).unwrap();
    assert_eq!(code(text(&mut f, "c")), "too_large");
    assert_eq!(text(&mut f, "a").unwrap().0, "small");
}

/// Everything that can stand where the file should be after something went wrong.
#[test]
fn a_damaged_file_gives_the_version_before() {
    let whole = "{\"n\":2,\"list\":[1,2,3]}";
    let cut = &whole.as_bytes()[..12];
    for (what, bytes) in [("cut off", cut), ("empty", b""), ("zeros", &[0u8; 64][..]), ("noise", b"\xff\xfe\x00garbage"), ("other text", b"hello")] {
        let p = Place::new();
        let mut f = p.open();
        f.write("d.json", "{\"n\":1}", true).unwrap();
        f.write("d.json", whole, true).unwrap();
        fs::write(p.own("d.json"), bytes).unwrap();
        assert_eq!(json(&mut f, "d.json").unwrap(), ("{\"n\":1}".into(), Info { recovered: true, read_only: false }), "{what}");
        // The damaged one is kept for whoever wants to repair it, and the good one is back in place.
        assert_eq!(fs::read(p.own("d.json.recur-damaged")).unwrap(), bytes);
        assert_eq!(json(&mut f, "d.json").unwrap().1.recovered, false);
        f.write("d.json", "{\"n\":3}", true).unwrap();
        assert_eq!(json(&mut f, "d.json").unwrap().0, "{\"n\":3}");
        assert_eq!(f.list().unwrap(), ["d.json"]);
    }
}

#[test]
fn saving_over_a_damaged_file_keeps_the_good_copy() {
    let p = Place::new();
    let mut f = p.open();
    f.write("d.json", "[1]", true).unwrap();
    f.write("d.json", "[2]", true).unwrap();
    fs::write(p.own("d.json"), "[2").unwrap();
    // Without reading first.
    f.write("d.json", "[3]", true).unwrap();
    assert_eq!(fs::read_to_string(p.own("d.json.recur-old")).unwrap(), "[1]");
    assert_eq!(fs::read_to_string(p.own("d.json.recur-damaged")).unwrap(), "[2");
    assert_eq!(json(&mut f, "d.json").unwrap().0, "[3]");
}

#[test]
fn when_both_are_damaged_nothing_is_thrown_away() {
    let p = Place::new();
    let mut f = p.open();
    f.write("d.json", "[1]", true).unwrap();
    f.write("d.json", "[2]", true).unwrap();
    fs::write(p.own("d.json"), "[2").unwrap();
    fs::write(p.own("d.json.recur-old"), "[1").unwrap();
    for _ in 0..3 {
        assert_eq!(code(json(&mut f, "d.json")), "damaged");
    }
    assert_eq!(fs::read_to_string(p.own("d.json")).unwrap(), "[2");
    // Starting over is the app's choice. What was there stays beside it.
    f.write("d.json", "[]", true).unwrap();
    assert_eq!(json(&mut f, "d.json").unwrap().0, "[]");
    assert_eq!(fs::read_to_string(p.own("d.json.recur-damaged")).unwrap(), "[2");
    // Another shape is not damage: an older or newer app wrote it, and it must stay.
    f.write("d.json", "{\"new\":1}", true).unwrap();
    let r = f.read("d.json", |_| -> Result<(), Bad> { Err(Bad::Shape("x".into())) });
    assert_eq!(code(r), "mismatch");
    assert_eq!(json(&mut f, "d.json").unwrap().0, "{\"new\":1}");
}

#[test]
fn stopped_between_the_two_steps() {
    let p = Place::new();
    let mut f = p.open();
    f.write("d.json", "[1]", true).unwrap();
    // The old one is aside, the new one not yet in place.
    fs::rename(p.own("d.json"), p.own("d.json.recur-old")).unwrap();
    fs::write(p.own("d.json.recur-tmp"), "[1,").unwrap();
    assert_eq!(f.list().unwrap(), ["d.json"]);
    let (t, i) = json(&mut f, "d.json").unwrap();
    assert_eq!((t.as_str(), i.recovered), ("[1]", true));
    assert_eq!(json(&mut f, "d.json").unwrap().1, Info::default());
}

#[test]
fn a_second_window_can_look_but_not_save() {
    let p = Place::new();
    let mut a = p.open();
    a.write("d", "from a", false).unwrap();
    let mut b = p.open();
    assert_eq!(text(&mut b, "d").unwrap(), ("from a".into(), Info { recovered: false, read_only: true }));
    assert_eq!(code(b.write("d", "from b", false)), "in_use");
    assert_eq!(code(b.delete("d")), "in_use");
    a.write("d", "newer", false).unwrap();
    drop(a);
    // What b shows is old by now, so it still may not save. Opened again, it may.
    assert_eq!(code(b.write("d", "from b", false)), "in_use");
    let mut c = p.open();
    assert_eq!(text(&mut c, "d").unwrap(), ("newer".into(), Info::default()));
    c.write("d", "from c", false).unwrap();
}

fn payload(n: u64) -> String {
    format!("{{\"n\":{n},\"fill\":\"{}\"}}", char::from(b'a' + (n % 26) as u8).to_string().repeat(150_000))
}
fn number(t: &str) -> u64 {
    let n = t[5..t.find(',').unwrap()].parse().unwrap();
    assert_eq!(t, payload(n), "a mix of two versions");
    n
}

/// Not a test by itself: the program that gets killed below.
#[test]
#[ignore]
fn child_that_saves() {
    let Some(dir) = std::env::var_os("RECUR_CHILD") else { return };
    let mut f = Files::new(PathBuf::from(dir), LIMIT, true, false);
    let mut n = json(&mut f, "d.json").map_or(0, |t| number(&t.0));
    println!("ready");
    loop {
        n += 1;
        f.write("d.json", &payload(n), true).unwrap();
        println!("saved {n}");
    }
}

#[test]
fn killed_in_the_middle_of_saving() {
    let p = Place::new();
    let base = p.0.join("app");
    let (mut last, mut recovered, mut half) = (0, 0, 0);
    let rounds = 60;
    for i in 0..rounds {
        let mut c = Command::new(std::env::current_exe().unwrap())
            .args(["child_that_saves", "--exact", "--ignored", "--nocapture"])
            .env("RECUR_CHILD", &base).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
        // Counting starts when it is about to save, however long the program takes to start.
        let mut said = std::io::BufReader::new(c.stdout.take().unwrap());
        let mut out = String::new();
        while !out.contains("ready") {
            assert!(said.read_line(&mut out).unwrap() > 0, "the child ended early");
        }
        std::thread::sleep(std::time::Duration::from_micros(3_000 + i * 733 % 20_000));
        c.kill().unwrap();
        said.read_to_string(&mut out).unwrap();
        c.wait().unwrap();
        let said = out.lines().filter_map(|l| l.strip_prefix("saved ")).filter_map(|n| n.parse::<u64>().ok()).max().unwrap_or(last);
        half += Path::new(&format!("{}.recur-tmp", base.join("files/d.json").display())).exists() as u32;
        let mut f = Files::new(base.clone(), LIMIT, true, false);
        match json(&mut f, "d.json") {
            Ok((t, info)) => {
                let n = number(&t);
                // Everything the app was told is saved is there. One more may have made it.
                assert!(n >= said, "round {i}: told {said}, found {n}");
                recovered += info.recovered as u32;
                last = n;
            }
            Err(e) => assert!(said == 0 && e.code == "not_found", "round {i}: {e}"),
        }
    }
    println!("{rounds} kills, {last} saves, {half} times with an unfinished file, {recovered} times back to the version before");
    assert!(last > 20, "the child hardly saved anything: {last}");
}

#[cfg(windows)]
#[test]
fn encrypted_files_leave_nothing_to_read() {
    let p = Place::new();
    let locked = || Files::new(p.0.join("app"), LIMIT, true, true);
    let readable = || fs::read_dir(p.own("")).unwrap().filter(|e| {
        let b = fs::read(e.as_ref().unwrap().path()).unwrap();
        b.windows(6).any(|w| w == b"secret")
    }).count();
    // Saved before the app encrypted anything: still opens, and no copy of it stays.
    p.open().write("d.json", "[\"secret 1\"]", true).unwrap();
    assert_eq!(readable(), 1);
    assert_eq!(json(&mut locked(), "d.json").unwrap().0, "[\"secret 1\"]");
    locked().write("d.json", "[\"secret 2\"]", true).unwrap();
    assert_eq!(readable(), 0);
    assert_eq!(json(&mut locked(), "d.json").unwrap(), ("[\"secret 2\"]".into(), Info::default()));
    // One changed byte: the version before is used, as for every other damaged file.
    let mut b = fs::read(p.own("d.json")).unwrap();
    *b.last_mut().unwrap() ^= 1;
    fs::write(p.own("d.json"), &b).unwrap();
    assert_eq!(json(&mut locked(), "d.json").unwrap(), ("[\"secret 1\"]".into(), Info { recovered: true, read_only: false }));
    // The limit is that of the text, and an app that no longer encrypts can still read.
    let full = "x".repeat(LIMIT);
    locked().write("full", &full, false).unwrap();
    assert_eq!(text(&mut p.open(), "full").unwrap().0, full);
    assert_eq!(code(locked().write("full", &(full + "x"), false)), "too_large");
    locked().write("empty", "", false).unwrap();
    assert_eq!(text(&mut locked(), "empty").unwrap().0, "");
    p.untouched();
}

#[cfg(not(windows))]
#[test]
fn nothing_is_saved_where_it_cannot_be_encrypted() {
    let p = Place::new();
    p.open().write("d", "before", false).unwrap();
    assert_eq!(code(Files::new(p.0.join("app"), LIMIT, true, true).write("d", "secret", false)), "cannot_encrypt");
    assert_eq!(text(&mut p.open(), "d").unwrap().0, "before");
    assert_eq!(fs::read_dir(p.own("")).unwrap().count(), 1);
}

/// Needs a disk of about 256 KB: `RECUR_SMALL_DISK=<folder> cargo test -p recur-native -- --ignored full`.
#[test]
#[ignore]
fn a_full_disk_costs_nothing() {
    let Some(d) = std::env::var_os("RECUR_SMALL_DISK") else { panic!("set RECUR_SMALL_DISK") };
    let base = PathBuf::from(d).join("app");
    let _ = fs::remove_dir_all(&base);
    let mut f = Files::new(base.clone(), 16 * LIMIT, true, false);
    f.write("d.json", "[1]", true).unwrap();
    f.write("d.json", "[2]", true).unwrap();
    let big = format!("[\"{}\"]", "x".repeat(4 * LIMIT));
    for _ in 0..3 {
        assert_eq!(code(f.write("d.json", &big, true)), "disk_full");
        assert_eq!(json(&mut f, "d.json").unwrap(), ("[2]".into(), Info::default()));
    }
    let names: Vec<_> = fs::read_dir(base.join("files")).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(names.len(), 2, "no leftovers: {names:?}");
    // Room again: saving works again.
    f.write("d.json", "[3]", true).unwrap();
    assert_eq!(json(&mut f, "d.json").unwrap().0, "[3]");
    // The same when the disk fills up in the middle of small saves.
    let mut n = 0;
    let e = loop {
        match f.write(&format!("f{n}"), &"y".repeat(9000), false) { Ok(()) => n += 1, Err(e) => break e }
    };
    assert_eq!(e.code, "disk_full");
    assert!(n > 5);
    assert_eq!(json(&mut f, "d.json").unwrap().0, "[3]");
    let _ = fs::remove_dir_all(&base);
}

/// Junctions need no special rights on Windows, so they are the links an attacker would use.
#[cfg(windows)]
#[test]
fn junctions_are_not_followed() {
    let p = Place::new();
    let mut f = p.open();
    f.write("real.txt", "inside", false).unwrap();
    let made = Command::new("cmd").args(["/c", "mklink", "/J"]).arg(p.own("j")).arg(&p.0).output();
    if !made.is_ok_and(|o| o.status.success()) || !p.own("j").exists() {
        // Wine 9 cannot make them.
        eprintln!("SKIPPED: no junctions here");
        return;
    }
    for n in ["j/secret.txt", "j/new.txt", "j"] {
        assert_eq!(code(text(&mut f, n)), "bad_name", "{n}");
        assert_eq!(code(f.write(n, "x", false)), "bad_name", "{n}");
        assert_eq!(code(f.delete(n)), "bad_name", "{n}");
    }
    assert_eq!(f.list().unwrap(), ["real.txt"]);
    let _ = fs::remove_dir(p.own("j"));
    p.untouched();
}
