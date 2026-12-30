use super::*;

fn dir() -> PathBuf {
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let d = std::env::temp_dir().join(format!("recur-picks-{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}
const LIMIT: usize = 10_000;

#[test]
fn every_way_of_writing_text_stays_as_it_was() {
    let d = dir();
    let le = |t: &str| [0xff, 0xfe].into_iter().chain(t.encode_utf16().flat_map(u16::to_le_bytes)).collect::<Vec<u8>>();
    let be = |t: &str| [0xfe, 0xff].into_iter().chain(t.encode_utf16().flat_map(u16::to_be_bytes)).collect::<Vec<u8>>();
    let cases: Vec<(Vec<u8>, &str, Vec<u8>)> = vec![
        ("ก\nข".into(), "ก\nข", "ก\nข!\n".into()),
        ("ก\r\nข".into(), "ก\nข", "ก\r\nข!\r\n".into()),
        ("mixed\r\nx\n".into(), "mixed\r\nx\n", "mixed\r\nx\n!\n".into()),
        ("\u{feff}ก\r\n".into(), "ก\n", "\u{feff}ก\r\n!\r\n".into()),
        (le("ก😀\r\n"), "ก😀\n", le("ก😀\r\n!\r\n")),
        (be("x\n"), "x\n", be("x\n!\n")),
        (vec![], "", "!\n".into()),
    ];
    for (i, (bytes, text, after)) in cases.into_iter().enumerate() {
        let p = d.join(format!("{i}.txt"));
        fs::write(&p, &bytes).unwrap();
        let mut all = Picks::default();
        let (id, name, t) = all.open(&p, LIMIT).unwrap();
        assert_eq!((t.as_str(), name), (text, format!("{i}.txt")));
        all.write(id, &t, false, LIMIT).unwrap();
        assert_eq!(fs::read(&p).unwrap(), bytes, "saving without a change changes nothing");
        all.write(id, &format!("{t}!\n"), false, LIMIT).unwrap();
        assert_eq!(fs::read(&p).unwrap(), after);
    }
    for bad in [&[0xff, 0xfe, 1][..], &[0xff, 0xfe, 0, 0xd8], &[0xa1, 0xa1, 0xd2], b"a\0", "x\0".as_bytes()] {
        fs::write(d.join("bad"), bad).unwrap();
        assert_eq!(Picks::default().open(&d.join("bad"), LIMIT).unwrap_err().code, "not_text", "{bad:?}");
    }
}

#[test]
fn only_the_numbers_that_were_given_work() {
    let d = dir();
    fs::write(d.join("a"), "a").unwrap();
    let mut all = Picks::default();
    let (id, ..) = all.open(&d.join("a"), LIMIT).unwrap();
    for n in [0, id + 1, u64::MAX] {
        assert_eq!(all.write(n, "x", true, LIMIT).unwrap_err().code, "no_file");
    }
    for _ in 0..MOST {
        all.open(&d.join("a"), LIMIT).unwrap();
    }
    assert_eq!(all.write(id, "x", true, LIMIT).unwrap_err().code, "no_file", "the oldest is forgotten");
    assert_eq!(all.list.len(), MOST);
    assert_eq!(fs::read_to_string(d.join("a")).unwrap(), "a");
}

#[cfg(unix)]
#[test]
fn nobody_can_turn_a_chosen_file_into_another() {
    use std::os::unix::fs::{symlink, MetadataExt, PermissionsExt};
    let d = dir();
    fs::write(d.join("secret"), "secret").unwrap();
    fs::write(d.join("mine"), "mine").unwrap();
    let mut all = Picks::default();
    let (id, ..) = all.open(&d.join("mine"), LIMIT).unwrap();
    // The file becomes a link to another one.
    fs::remove_file(d.join("mine")).unwrap();
    symlink(d.join("secret"), d.join("mine")).unwrap();
    for over in [false, true] {
        assert_eq!(all.write(id, "x", over, LIMIT).unwrap_err().code, "changed");
    }
    // Its folder becomes a link to another folder.
    fs::create_dir_all(d.join("in")).unwrap();
    fs::create_dir_all(d.join("other")).unwrap();
    fs::write(d.join("in/f"), "f").unwrap();
    fs::write(d.join("other/f"), "f").unwrap();
    let (id, ..) = all.open(&d.join("in/f"), LIMIT).unwrap();
    fs::rename(d.join("in"), d.join("was")).unwrap();
    symlink(d.join("other"), d.join("in")).unwrap();
    assert_eq!(all.write(id, "x", true, LIMIT).unwrap_err().code, "changed");
    assert_eq!(fs::read_to_string(d.join("other/f")).unwrap(), "f");
    assert_eq!(fs::read_to_string(d.join("secret")).unwrap(), "secret");
    // It becomes a folder, or a pipe that would make us wait for ever.
    fs::write(d.join("p"), "p").unwrap();
    let (id, ..) = all.open(&d.join("p"), LIMIT).unwrap();
    fs::remove_file(d.join("p")).unwrap();
    assert!(std::process::Command::new("mkfifo").arg(d.join("p")).status().unwrap().success());
    assert_eq!(all.write(id, "x", true, LIMIT).unwrap_err().code, "not_file");
    assert_eq!(all.open(&d.join("p"), LIMIT).unwrap_err().code, "not_file");
    assert_eq!(all.save_as(&d.join("p"), "x").unwrap_err().code, "not_file");
    assert_eq!(all.open(Path::new("/dev/zero"), LIMIT).unwrap_err().code, "not_file");
    // A link that somebody chooses leads to the file, and stays a link.
    symlink(d.join("secret"), d.join("link")).unwrap();
    let (id, name, _) = all.open(&d.join("link"), LIMIT).unwrap();
    assert_eq!(name, "secret");
    all.write(id, "new", false, LIMIT).unwrap();
    assert!(fs::symlink_metadata(d.join("link")).unwrap().is_symlink());
    assert_eq!(fs::read_to_string(d.join("secret")).unwrap(), "new");
    // Who may read it stays the same, and a second name still leads to the same file.
    fs::set_permissions(d.join("secret"), fs::Permissions::from_mode(0o640)).unwrap();
    all.write(id, "newer", false, LIMIT).unwrap();
    assert_eq!(fs::metadata(d.join("secret")).unwrap().mode() & 0o777, 0o640);
    fs::hard_link(d.join("secret"), d.join("second")).unwrap();
    all.write(id, "x", false, LIMIT).unwrap();
    assert_eq!(fs::read_to_string(d.join("second")).unwrap(), "x");
    assert!(!fs::read_dir(&d).unwrap().any(|e| e.unwrap().file_name().to_string_lossy().contains("tmp")));
}

#[test]
fn files_that_must_not_be_written() {
    let d = dir();
    let p = d.join("fixed");
    fs::write(&p, "x").unwrap();
    let mut all = Picks::default();
    let (id, ..) = all.open(&p, LIMIT).unwrap();
    let mut r = fs::metadata(&p).unwrap().permissions();
    r.set_readonly(true);
    fs::set_permissions(&p, r).unwrap();
    assert_eq!(all.write(id, "y", true, LIMIT).unwrap_err().code, "read_only");
    assert_eq!(all.save_as(&p, "y").unwrap_err().code, "read_only");
    assert_eq!(all.save_as(&d, "y").unwrap_err().code, "not_file");
    assert_eq!(fs::read_to_string(&p).unwrap(), "x");
    // Gone: says so, and comes back only if asked to.
    fs::write(d.join("g"), "g").unwrap();
    let (id, ..) = all.open(&d.join("g"), LIMIT).unwrap();
    fs::remove_file(d.join("g")).unwrap();
    assert_eq!(all.write(id, "new", false, LIMIT).unwrap_err().code, "not_found");
    all.write(id, "new", true, LIMIT).unwrap();
    assert_eq!(fs::read_to_string(d.join("g")).unwrap(), "new");
}

#[test]
fn open_many_is_all_or_nothing_and_bounded() {
    let d = dir();
    fs::write(d.join("a.txt"), "A").unwrap();
    fs::write(d.join("b.txt"), "B").unwrap();
    fs::write(d.join("bad.bin"), [0u8, 1, 2]).unwrap();
    let mut all = Picks::default();

    // Atomic rollback if any file in the batch fails.
    assert_eq!(all.open_many(&[d.join("a.txt"), d.join("bad.bin")], LIMIT, LIMIT * 4).unwrap_err().code, "not_text");
    assert!(all.list.is_empty(), "failed batch must not register partial picks");

    // Batch size cap.
    let too_many: Vec<PathBuf> = (0..=MAX_BATCH).map(|_| d.join("a.txt")).collect();
    assert_eq!(all.open_many(&too_many, LIMIT, LIMIT * 200).unwrap_err().code, "too_many");

    // Total byte limit across batch.
    assert_eq!(all.open_many(&[d.join("a.txt"), d.join("b.txt")], LIMIT, 1).unwrap_err().code, "too_large");
    assert!(all.list.is_empty());

    // Happy path registers every picked file.
    let items = all.open_many(&[d.join("a.txt"), d.join("b.txt")], LIMIT, LIMIT * 4).unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!((items[0].1.as_str(), items[0].2.as_str()), ("a.txt", "A"));
    assert_eq!((items[1].1.as_str(), items[1].2.as_str()), ("b.txt", "B"));
    assert_eq!(all.list.len(), 2);
}

#[test]
fn folder_pick_lists_and_reads_safely() {
    let d = dir();
    fs::create_dir_all(d.join("sub")).unwrap();
    fs::write(d.join("a.txt"), "A").unwrap();
    fs::write(d.join("sub/b.txt"), "B").unwrap();
    let mut all = Picks::default();

    // Picking a regular file as a folder fails with not_folder.
    assert_eq!(all.open_folder(&d.join("a.txt")).unwrap_err().code, "not_folder");
    // Listing or reading with unknown folder id fails with no_folder.
    assert_eq!(all.list_folder(0).unwrap_err().code, "no_folder");
    assert_eq!(all.open_in_folder(99, "a.txt", LIMIT).unwrap_err().code, "no_folder");

    let (fid, fname) = all.open_folder(&d).unwrap();
    assert!(!fname.is_empty());
    assert_eq!(all.list_folder(fid).unwrap(), vec!["a.txt", "sub/b.txt"]);

    // Reading a valid nested file registers a normal Pick that can be saved.
    let (id, name, text) = all.open_in_folder(fid, "sub/b.txt", LIMIT).unwrap();
    assert_eq!((name.as_str(), text.as_str()), ("b.txt", "B"));
    all.write(id, "B2", false, LIMIT).unwrap();
    assert_eq!(fs::read_to_string(d.join("sub/b.txt")).unwrap(), "B2");

    // Path traversal, directories, and missing files are rejected.
    assert_eq!(all.open_in_folder(fid, "../a.txt", LIMIT).unwrap_err().code, "bad_name");
    assert_eq!(all.open_in_folder(fid, "/etc/passwd", LIMIT).unwrap_err().code, "bad_name");
    assert_eq!(all.open_in_folder(fid, "sub", LIMIT).unwrap_err().code, "not_file");
    assert_eq!(all.open_in_folder(fid, "missing.txt", LIMIT).unwrap_err().code, "not_found");

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let outside = dir();
        fs::write(outside.join("secret.txt"), "S").unwrap();
        symlink(outside.join("secret.txt"), d.join("link.txt")).unwrap();
        symlink(&outside, d.join("linkdir")).unwrap();
        // Listing skips both file and directory symlinks.
        assert_eq!(all.list_folder(fid).unwrap(), vec!["a.txt", "sub/b.txt"]);
        // Direct read through a symlink is rejected.
        assert_eq!(all.open_in_folder(fid, "link.txt", LIMIT).unwrap_err().code, "bad_name");
        assert_eq!(all.open_in_folder(fid, "linkdir/secret.txt", LIMIT).unwrap_err().code, "bad_name");
    }
}

#[test]
fn a_folder_is_listed_whole_or_not_at_all() {
    let d = dir();
    // As long as names in Thai get.
    let long = format!("{}.txt", "ก".repeat(if cfg!(windows) { 200 } else { 80 }));
    fs::write(d.join(&long), "x").unwrap();
    let mut all = Picks::default();
    let (id, _) = all.open_folder(&d).unwrap();
    assert_eq!(all.list_folder(id).unwrap(), [long.clone()]);
    assert_eq!(all.open_in_folder(id, &long, LIMIT).unwrap().2, "x");
    (1..MAX_FOLDER_FILES).for_each(|i| fs::write(d.join(format!("{i}.txt")), "").unwrap());
    assert_eq!(all.list_folder(id).unwrap().len(), MAX_FOLDER_FILES);
    fs::write(d.join("one more.txt"), "").unwrap();
    assert_eq!(all.list_folder(id).unwrap_err().code, "too_many");
}
