//! Pictures from the web, from people's own files and from the app's folder. A server on this computer
//! stands in for the one that the app declares. Each picture is unpacked by a second program, as in a
//! finished app.
use recur_runtime::paint::Masks;
use recur_runtime::Session;
use recur_tests::*;
use std::path::PathBuf;
use std::time::{Duration, Instant};

const IMG: &str = "https://img.example.com";

fn log(s: &Session) -> String {
    let t = s.text();
    t.lines().find_map(|l| l.strip_prefix("log")).unwrap().trim().to_string()
}
fn ready(s: &mut Session) {
    assert!(s.wait_native(20_000));
}
#[track_caller]
fn show(s: &mut Session, src: &str) -> String {
    s.click("clear");
    s.click_field("where");
    s.press("ctrl+a");
    s.set_clipboard(src);
    s.press("ctrl+v");
    ready(s);
    log(s)
}
fn server() -> Server {
    Server::new(|r| {
        assert!(r.header("accept").contains("image/png") && r.header("accept-encoding").is_empty());
        match r.path.as_str() {
            "/moved" => Answer::moved("/a.png"),
            "/away" => Answer::moved("https://evil.example/a.png"),
            "/slow.png" => Answer::later(Duration::from_millis(400)),
            "/huge" => vec![0; (32 << 20) + 1].into(),
            "/text" => "<html>".into(),
            "/liar.png" => {
                // Says that it is much larger than it is.
                let mut b = file("a.png");
                b[16..24].copy_from_slice(&[0, 0, 0x20, 0, 0, 0, 0x20, 0]);
                b.into()
            }
            "/bomb.png" => {
                let mut b = file("a.png");
                b[16..24].copy_from_slice(&[0, 1, 0, 0, 0, 1, 0, 0]);
                b.into()
            }
            "/cut.jpg" => {
                let b = file("a.jpg");
                b[..b.len() - 292].to_vec().into()
            }
            p if p.starts_with("/many/") || p == "/first.png" => file("a.png").into(),
            p => match std::fs::read(PathBuf::from("files").join(&p[1..])) {
                Ok(b) => b.into(),
                Err(_) => Answer::status(404),
            },
        }
    })
}
fn start(server: &Server) -> Session {
    use_helper(env!("CARGO_BIN_EXE_recur-tests"));
    let mut s = open_routed(&outside::APP, &[(IMG, &server.at)]);
    ready(&mut s);
    s
}
/// Draws the window, and says which colour a point of the large picture has, in parts of its size.
fn colour(s: &mut Session, at: (f32, f32)) -> u32 {
    let b = shown(s);
    let mut px = vec![0u32; 400 * 400];
    s.draw_cpu(&mut px, (400, 400), 1.0, &mut Masks::default());
    px[((b[1] + b[3] * at.1) as usize).min(399) * 400 + ((b[0] + b[2] * at.0) as usize).min(399)] & 0xff_ffff
}
fn shown(s: &Session) -> [f32; 4] {
    s.boxes().into_iter().find(|b| b.0 == "img" && b.1[2] != 10.0).map(|b| b.1).unwrap_or_default()
}
fn near(a: u32, b: u32) -> bool {
    [16, 8, 0].iter().all(|s| (a >> s & 255).abs_diff(b >> s & 255) < 24)
}

#[test]
fn every_kind_is_shown_at_its_size() {
    let server = server();
    let mut s = start(&server);
    for (f, size) in [("a.png", [40.0, 20.0]), ("a.jpg", [40.0, 20.0]), ("progressive.jpg", [40.0, 20.0]), ("a.webp", [40.0, 20.0]), ("lossless.webp", [40.0, 20.0]), ("turned.jpg", [20.0, 40.0])] {
        assert_eq!(show(&mut s, &format!("{IMG}/{f}")), "loaded;", "{f}");
        assert_eq!(shown(&s)[2..], size, "{f}");
        // Red on the left, green and blue on the right. The last one was held sideways.
        let (red, green, blue) = if f == "turned.jpg" { ((0.5, 0.2), (0.8, 0.8), (0.2, 0.8)) } else { ((0.2, 0.5), (0.8, 0.2), (0.8, 0.8)) };
        for (at, want) in [(red, 0xff0000), (green, 0x00ff00), (blue, 0x0000ff)] {
            let c = colour(&mut s, at);
            assert!(near(c, want), "{f} {at:?}: {c:06x}");
        }
    }
    assert_eq!(show(&mut s, &format!("{IMG}/alpha.webp")), "loaded;");
    let c = colour(&mut s, (0.2, 0.5));
    assert!(near(c, 0xff8080), "{c:06x}");
    // One that came with the app says so too.
    s.click("clear");
    s.click("own");
    ready(&mut s);
    s.poll_native();
    assert_eq!(log(&s), "loaded;");
}

#[test]
fn what_cannot_be_shown_is_told() {
    let server = server();
    let mut s = start(&server);
    let no = "not_image: This image cannot be opened. Only JPEG, PNG and WebP images work;";
    for (f, want) in [
        ("a.gif", no), ("text", no), ("nothing", "http: The server could not do what was asked;"), ("huge", "too_large: The data is larger than this app allows;"), ("bomb.png", "too_large: The data is larger than this app allows;"),
        ("away", "redirected: The server redirected to an address that the app did not declare;"), ("moved", "loaded;"),
    ] {
        assert_eq!(show(&mut s, &format!("{IMG}/{f}")), want, "{f}");
    }
    for (src, want) in [
        ("https://evil.example/a.png", "denied: This app does not have permission to do this;"), ("http://img.example.com/a.png", "denied: This app does not have permission to do this;"), ("https://img.example.com@evil.example/a.png", "bad_address: This web address cannot be used;"),
        ("picked:1", "no_file: No file has been chosen yet;"), ("app:../../secret.png", "bad_name: This file name cannot be used;"), ("app:none.png", "not_found: The file was not found;"), ("file:///etc/passwd", "not_found: The file was not found;"),
        ("/etc/passwd", "not_found: The file was not found;"),
    ] {
        assert_eq!(show(&mut s, src), want, "{src}");
    }
    // These look right at first, and turn out to be broken when somebody wants to see them.
    for f in ["liar.png", "cut.jpg"] {
        assert_eq!(show(&mut s, &format!("{IMG}/{f}")), "loaded;", "{f}");
        let _ = colour(&mut s, (0.5, 0.5));
        s.tick(1.0);
        let l = log(&s);
        assert!(l == format!("loaded;{no}") || f == "cut.jpg" && l == "loaded;", "{f}: {l}");
    }
}

#[test]
fn a_chosen_picture_can_be_kept() {
    let server = server();
    let mut s = start(&server);
    let d = folder();
    std::fs::create_dir_all(&d).unwrap();
    let p = d.join("แมว.jpg");
    std::fs::write(&p, file("turned.jpg")).unwrap();
    let q = p.clone();
    s.engine().set_chooser(Box::new(move |ask| {
        assert!(ask.mode == recur_native::Mode::Open && ask.types.contains(&".webp"));
        vec![q.clone()]
    }));
    s.click("open");
    ready(&mut s);
    assert_eq!(log(&s), "แมว.jpg 20x40;loaded;");
    assert!(near(colour(&mut s, (0.5, 0.2)), 0xff0000));
    // Nothing in the window tells where it is.
    assert!(!s.text().contains("recur-tests-") && s.value_of("where").starts_with("picked:"), "{}", s.value_of("where"));

    s.click("clear");
    s.click("keep");
    ready(&mut s);
    assert_eq!(log(&s), "kept app:photos/kept.png;loaded;");
    // The kept one is a copy. The chosen one can go.
    std::fs::remove_file(&p).unwrap();
    assert!(near(colour(&mut s, (0.5, 0.2)), 0xff0000));
    s.click("clear");
    s.click("chosen");
    ready(&mut s);
    assert_eq!(log(&s), "loaded;", "the app still has what it looked at");

    // Another picture under the same name shows at once.
    assert_eq!(show(&mut s, "app:photos/kept.png"), "loaded;");
    assert_eq!(show(&mut s, &format!("{IMG}/a.webp")), "loaded;");
    let asked = server.count();
    s.click("clear");
    s.click("keep");
    ready(&mut s);
    assert_eq!(log(&s), "kept app:photos/kept.png;loaded;");
    assert_eq!(server.count(), asked, "it is not fetched a second time");
    assert_eq!(shown(&s)[2..], [40.0, 20.0]);
    s.click("clear");
    s.click("delete");
    ready(&mut s);
    assert_eq!(log(&s), "deleted;not_found: The file was not found;");
    s.click("clear");
    show(&mut s, &format!("{IMG}/text"));
    s.click("clear");
    s.click("keep");
    ready(&mut s);
    assert!(log(&s).starts_with("not_image"), "{}", log(&s));
}

#[test]
fn many_pictures_come_a_few_at_a_time_and_go_again() {
    let server = server();
    let mut s = start(&server);
    for round in 1..=8 {
        s.click("many");
        ready(&mut s);
        assert_eq!(server.count(), 1 + round * 40);
    }
    let mut px = vec![0u32; 400 * 400];
    s.draw_cpu(&mut px, (400, 400), 1.0, &mut Masks::default());
    assert!(s.outside_pictures() <= 130, "{}", s.outside_pictures());
}

#[test]
fn a_slow_server_does_not_hold_the_window() {
    let server = server();
    let mut s = start(&server);
    s.click_field("where");
    s.set_clipboard(&format!("{IMG}/slow.png"));
    s.press("ctrl+v");
    let start = Instant::now();
    for _ in 0..20 {
        s.poll_native();
        s.click("clear");
    }
    assert!(start.elapsed() < Duration::from_millis(200), "{:?}", start.elapsed());
    let start = Instant::now();
    s.close();
    assert!(start.elapsed() < Duration::from_millis(300), "{:?}", start.elapsed());
}

/// The helper ends by itself or is ended, whatever it is given, and the app goes on.
#[test]
fn damaged_files_end_only_the_helper() {
    use recur_native::apart::{unpack, Work};
    use_helper(env!("CARGO_BIN_EXE_recur-tests"));
    let mut seed = 7u64;
    let mut next = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % n as u64) as usize
    };
    let d = folder();
    std::fs::create_dir_all(&d).unwrap();
    let (mut good, mut bad) = (0, 0);
    for i in 0..240 {
        let name = ["a.png", "a.jpg", "progressive.jpg", "a.webp", "lossless.webp", "alpha.webp"][i % 6];
        let mut b = file(name);
        for _ in 0..1 + next(6) {
            let at = next(b.len());
            b[at] = next(256) as u8;
        }
        if next(4) == 0 {
            b.truncate(next(b.len()));
        }
        let p = d.join("x");
        std::fs::write(&p, &b).unwrap();
        let start = Instant::now();
        let r = unpack(std::fs::File::open(&p).unwrap(), Work { from: (40, 20), turn: 1, to: (40, 20) });
        assert!(start.elapsed() < Duration::from_secs(3), "{name} {i}");
        if let Some((px, _)) = &r {
            assert_eq!(px.len(), 800);
        }
        if r.is_some() { good += 1 } else { bad += 1 }
    }
    assert!(good > 20 && bad > 20, "{good} {bad}");
}

#[test]
fn a_chosen_file_is_the_one_that_was_chosen() {
    let server = server();
    let mut s = start(&server);
    let d = folder();
    std::fs::create_dir_all(&d).unwrap();
    let (p, other) = (d.join("a.png"), d.join("other.png"));
    for (name, want) in [("a.gif", "not_image"), ("cut", "not_image")] {
        std::fs::write(&p, if name == "cut" { file("a.png")[..20].to_vec() } else { file(name) }).unwrap();
        let q = p.clone();
        s.engine().set_chooser(Box::new(move |_| vec![q.clone()]));
        s.click("clear");
        s.click("open");
        ready(&mut s);
        assert!(log(&s).starts_with(want), "{}", log(&s));
    }
    std::fs::write(&p, file("a.png")).unwrap();
    std::fs::write(&other, file("a.webp")).unwrap();
    s.click("clear");
    s.click("open");
    // Exchanged for a link between choosing and drawing.
    ready(&mut s);
    // Windows only lets administrators make links.
    #[cfg(unix)]
    {
        std::fs::remove_file(&p).unwrap();
        std::os::unix::fs::symlink(&other, &p).unwrap();
        let _ = colour(&mut s, (0.5, 0.5));
        s.tick(1.0);
        assert!(log(&s).ends_with("not_image: This image cannot be opened. Only JPEG, PNG and WebP images work;"), "{}", log(&s));
    }
    // Closing the window for choosing is told apart.
    s.engine().set_chooser(Box::new(|_| vec![]));
    s.click("clear");
    s.click("open");
    ready(&mut s);
    assert_eq!(log(&s), "cancelled: Cancelled;");
}

#[test]
fn a_picture_that_failed_is_tried_again_later() {
    use std::sync::atomic::{AtomicBool, Ordering};
    static UP: AtomicBool = AtomicBool::new(false);
    let server = Server::new(|_| if UP.load(Ordering::Relaxed) { file("a.png").into() } else { Answer::status(503) });
    let mut s = start(&server);
    assert!(show(&mut s, &format!("{IMG}/x.png")).starts_with("http:"));
    UP.store(true, Ordering::Relaxed);
    // At once it is not worth it.
    s.click("own");
    ready(&mut s);
    assert!(show(&mut s, &format!("{IMG}/x.png")).starts_with("http:"));
    std::thread::sleep(Duration::from_millis(3100));
    s.click("own");
    ready(&mut s);
    assert_eq!(show(&mut s, &format!("{IMG}/x.png")), "loaded;");
}

#[test]
fn the_helper_does_not_take_a_wrong_size() {
    use recur_native::apart::{unpack, Work};
    let d = folder();
    std::fs::create_dir_all(&d).unwrap();
    let p = d.join("a");
    std::fs::write(&p, file("a.png")).unwrap();
    let w = Work { from: (40, 20), turn: 1, to: (40, 20) };
    // Wrong about the size: refused by the helper.
    use_helper(env!("CARGO_BIN_EXE_recur-tests"));
    assert!(unpack(std::fs::File::open(&p).unwrap(), Work { from: (41, 20), ..w }).is_none());
    assert!(unpack(std::fs::File::open(&p).unwrap(), w).is_some());
}
