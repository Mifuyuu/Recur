//! Opens the real programs, uses a real mouse, and compares the screen with what the same clicks
//! give without a window. Needs an X display, `xdotool` and ImageMagick, so it runs only on request:
//! Typing also needs `xclip`, and closing needs `wmctrl` and a window manager.
//! `RECUR_APPS=<folder with counter, list, todo, primes and weather> cargo test -p recur-tests --test window -- --ignored --test-threads 1`
use recur_runtime::Session;
use recur_tests::*;
use std::path::Path;
use std::process::{Child, Command};
use std::time::{Duration, Instant};

struct Window {
    child: Child,
    id: String,
    size: (u32, u32),
}

fn trace(data: &Path) -> String {
    std::fs::read_to_string(data.join("trace")).unwrap()
}
fn sh(cmd: &str) -> String {
    let o = Command::new("sh").args(["-c", cmd]).env("LC_ALL", "C.UTF-8").output().unwrap();
    assert!(o.status.success(), "{cmd}: {}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8_lossy(&o.stdout).trim().to_string()
}
fn pause(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms))
}

impl Window {
    fn open(name: &str, size: (u32, u32)) -> Window {
        Window::open_in(name, size, &folder())
    }
    /// `data` stands in for the folder where the system keeps the data of programs.
    fn open_in(name: &str, size: (u32, u32), data: &Path) -> Window {
        std::fs::create_dir_all(data).unwrap();
        let trace = std::fs::File::create(data.join("trace")).unwrap();
        let child = Command::new(format!("{}/{name}", std::env::var("RECUR_APPS").expect("set RECUR_APPS")))
            .env("XDG_DATA_HOME", data).env("RECUR_TRACE", "1").stderr(trace).spawn().unwrap();
        pause(700);
        sh("xdotool mousemove 1200 880");
        pause(200);
        let id = sh(&format!("xdotool search --onlyvisible --pid {} | tail -1", child.id()));
        sh(&format!("xdotool windowfocus --sync {id}"));
        pause(100);
        Window { child, id, size }
    }
    fn mouse(&self, x: f32, y: f32) {
        sh(&format!("xdotool mousemove --window {} {} {}", self.id, x as i32, y as i32));
        pause(60);
    }
    fn click(&self) {
        sh("xdotool click 1");
        pause(120);
    }
    fn wheel(&self, down: bool, times: usize) {
        sh(&format!("xdotool click --repeat {times} --delay 15 {}", if down { 5 } else { 4 }));
        pause(200);
    }
    /// Real key presses: names like xdotool's, or `ctrl+shift+Left`.
    fn key(&self, keys: &str) {
        sh(&format!("xdotool key --delay 30 {keys}"));
        pause(80);
    }
    fn type_keys(&self, text: &str) {
        sh(&format!("xdotool type --delay 60 '{text}'"));
        pause(150);
    }
    /// Asks the window to close, as its × does, and waits for the program to end by itself.
    fn close(&mut self) -> Duration {
        let start = Instant::now();
        sh(&format!("wmctrl -i -c {}", self.id));
        while start.elapsed() < Duration::from_secs(10) {
            if let Some(code) = self.child.try_wait().unwrap() {
                assert!(code.success(), "{code}");
                return start.elapsed();
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        panic!("still running 10 seconds after closing");
    }
    fn picture(&self) -> Vec<u32> {
        let o = Command::new("import").args(["-window", &self.id, "-depth", "8", "rgb:-"]).output().unwrap();
        assert_eq!(o.stdout.len(), (self.size.0 * self.size.1 * 3) as usize, "window size differs");
        o.stdout.chunks(3).map(|p| (p[0] as u32) << 16 | (p[1] as u32) << 8 | p[2] as u32).collect()
    }
}
impl Drop for Window {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[track_caller]
fn same(w: &Window, s: &mut Session, step: &str) {
    let mut want = vec![0u32; (w.size.0 * w.size.1) as usize];
    s.draw_cpu(&mut want, w.size, 1.0, &mut Default::default());
    // A blinking caret may be away for half a second.
    let mut got = w.picture();
    for _ in 0..5 {
        if got == want {
            return;
        }
        pause(170);
        got = w.picture();
    }
    let limit = if std::env::var("RECUR_PAINTER").as_deref() == Ok("gpu") { 10 } else { 0 };
    let bad = got.iter().zip(&want).filter(|(a, b)| (0..3).any(|i| (**a >> (8 * i) & 255).abs_diff(**b >> (8 * i) & 255) > limit)).count();
    if bad > 0 {
        let ppm = |px: &[u32], n: &str| {
            let mut b = format!("P6 {} {} 255\n", w.size.0, w.size.1).into_bytes();
            px.iter().for_each(|p| b.extend([(p >> 16) as u8, (p >> 8) as u8, *p as u8]));
            std::fs::write(std::env::temp_dir().join(n), b).unwrap();
        };
        ppm(&got, "recur-got.ppm");
        ppm(&want, "recur-want.ppm");
    }
    assert_eq!(bad, 0, "{step}: pixels differ (see recur-got.ppm and recur-want.ppm in the temp folder)");
}

/// The same action in the window and in the session without one.
fn both_click(w: &Window, s: &mut Session, text: &str) {
    let b = s.bounds(text).unwrap();
    let (x, y) = ((b[0] + b[2] / 2.0).floor(), (b[1] + b[3] / 2.0).floor());
    w.mouse(x, y);
    s.pointer_moved(x, y);
    w.click();
    s.pointer_down();
    s.pointer_up();
}

#[test]
#[ignore]
fn counter_in_a_real_window() {
    let w = Window::open("counter", (420, 460));
    let mut s = open(&counter::APP);
    same(&w, &mut s, "start");
    for t in ["+", "+", "5", "+", "−", "10", "−", "เริ่มใหม่"] {
        both_click(&w, &mut s, t);
        same(&w, &mut s, t);
    }
}

#[test]
#[ignore]
fn list_in_a_real_window() {
    let w = Window::open("list", (720, 640));
    let mut s = open(&list::APP);
    same(&w, &mut s, "start");
    both_click(&w, &mut s, "เพิ่มงาน");
    both_click(&w, &mut s, "งานใหม่หมายเลข 1001");
    same(&w, &mut s, "add and open");
    for (down, times) in [(true, 10), (true, 300), (true, 400), (false, 5)] {
        w.wheel(down, times);
        // winit reports a simulated wheel click twice, on press and on release. Real wheels send
        // motion events instead and are not affected.
        (0..times * 2).for_each(|_| s.wheel(0.0, if down { 80.0 } else { -80.0 }));
        same(&w, &mut s, &format!("scroll {down} {times}"));
    }
    both_click(&w, &mut s, "เสร็จแล้ว");
    same(&w, &mut s, "filter");
    both_click(&w, &mut s, "ทั้งหมด");
    same(&w, &mut s, "all again");
}

#[test]
#[ignore]
fn todo_in_a_real_window() {
    let w = Window::open("todo", (520, 680));
    let mut s = open(&todo::APP);
    // The window has the keyboard and the caret is in the field.
    same(&w, &mut s, "start");
    // Thai letters, vowels above and below, and tone marks, one key at a time.
    for t in ["ซื้อน้ำปลากับไข่ที่ตลาด", " Hello กี่ปู่ญู่"] {
        w.type_keys(t);
        s.type_keys(t);
        same(&w, &mut s, t);
    }
    // Backspace takes one mark at a time, Delete the whole letter.
    let pairs = [
        ("BackSpace", "Backspace"), ("BackSpace", "Backspace"), ("Home", "Home"), ("Right", "ArrowRight"), ("Delete", "Delete"),
        ("ctrl+Right", "ctrl+ArrowRight"), ("shift+End", "shift+End"), ("ctrl+z", "ctrl+z"), ("ctrl+a", "ctrl+a"), ("ctrl+c", "ctrl+c"),
        ("End", "End"), ("ctrl+shift+Left", "ctrl+shift+ArrowLeft"), ("ctrl+x", "ctrl+x"),
    ];
    for (x, key) in pairs {
        w.key(x);
        s.press(key);
        same(&w, &mut s, key);
    }
    // What was cut is on the clipboard for other programs, and theirs can be pasted.
    assert_eq!(sh("xclip -selection clipboard -o"), s.clipboard_text().trim());
    let given = "วางจากโปรแกรมอื่น\nสองบรรทัด";
    sh(&format!("printf '{given}' | xclip -selection clipboard -i >/dev/null 2>&1"));
    s.set_clipboard(given);
    w.key("ctrl+v");
    s.press("ctrl+v");
    same(&w, &mut s, "paste");
    w.key("Return");
    s.press("Enter");
    same(&w, &mut s, "add");
    // Tab to the first box, tick it with the space bar, on to its edit button, change the words.
    for (x, key) in [("Tab", "Tab"), ("Tab", "Tab"), ("Tab", "Tab"), ("Tab", "Tab"), ("space", " "), ("Tab", "Tab"), ("Return", "Enter")] {
        w.key(x);
        s.press(key);
        same(&w, &mut s, key);
    }
    w.type_keys(" 2 ถุง");
    s.type_keys(" 2 ถุง");
    w.key("Return");
    s.press("Enter");
    same(&w, &mut s, "edited");
    // Dragging over the words of the field, then typing over them.
    s.click_field("รายการใหม่");
    w.mouse(100.0, 115.0);
    w.click();
    w.type_keys("ลากเมาส์เลือก");
    s.type_keys("ลากเมาส์เลือก");
    w.mouse(60.0, 115.0);
    sh("xdotool mousedown 1");
    s.pointer_moved(60.0, 115.0);
    s.pointer_down();
    w.mouse(90.0, 116.0);
    s.pointer_moved(90.0, 116.0);
    sh("xdotool mouseup 1");
    s.pointer_up();
    pause(100);
    same(&w, &mut s, "drag");
    w.type_keys("ฝ");
    s.type_keys("ฝ");
    same(&w, &mut s, "typed over");
    // The message disappears by itself after 4 seconds.
    pause(4000);
    s.tick(1e6);
    same(&w, &mut s, "message gone");
}

#[test]
#[ignore]
fn todo_keeps_its_items_after_a_real_close() {
    let d = folder();
    let mut w = Window::open_in("todo", (520, 680), &d);
    w.type_keys("ซื้อไข่ที่ตลาด");
    // Added and closed in one go.
    sh(&format!("xdotool key Return; wmctrl -i -c {}", w.id));
    let start = Instant::now();
    while w.child.try_wait().unwrap().is_none() {
        assert!(start.elapsed().as_secs() < 10);
        pause(5);
    }
    assert!(trace(&d).contains("left behind: Left { writes: 0, tasks: [] }"), "{}", trace(&d));
    let file = d.join("recur-todo/files/todos.json");
    assert!(std::fs::read_to_string(&file).unwrap().contains("ซื้อไข่ที่ตลาด"));
    // The window that opens next shows exactly what the file says.
    let copy = folder();
    std::fs::create_dir_all(copy.join("recur-todo/files")).unwrap();
    std::fs::copy(&file, copy.join("recur-todo/files/todos.json")).unwrap();
    let mut s = open_in(&todo::APP, &copy);
    assert!(s.text().contains("จาก 4 รายการ"));
    let mut w = Window::open_in("todo", (520, 680), &d);
    same(&w, &mut s, "opened again");
    // Nothing changed, so nothing is written, and closing is quick.
    let before = std::fs::metadata(&file).unwrap().modified().unwrap();
    let t = w.close();
    assert!(t < Duration::from_millis(500), "{t:?}");
    assert_eq!(std::fs::metadata(&file).unwrap().modified().unwrap(), before);
}

#[test]
#[ignore]
fn todo_survives_being_killed_again_and_again() {
    let d = folder();
    let mut items = 0;
    for i in 0..12 {
        let mut w = Window::open_in("todo", (520, 680), &d);
        sh(&format!("xdotool type --delay 2 'k{i}'"));
        sh("xdotool key Return");
        std::thread::sleep(Duration::from_millis(i * 6));
        w.child.kill().unwrap();
        w.child.wait().unwrap();
        let mut s = open_in(&todo::APP, &d);
        let t = s.text();
        // Lets go of the folder, so that the next window may save again.
        s.close();
        assert!(!t.contains("ไฟล์ล่าสุดเสีย") && !t.contains("ไม่ได้"), "round {i}:\n{t}");
        let n: usize = t.lines().find_map(|l| l.strip_prefix("จาก ")?.strip_suffix(" รายการ")?.parse().ok()).unwrap();
        assert!(n == items || n == items + 1 || (items == 0 && n == 4), "round {i}: {items} then {n}");
        items = n;
    }
    println!("{items} items after 12 kills, 0 to 66 ms after pressing Enter");
    assert!(items > 6, "hardly anything was saved: {items}");
}

#[test]
#[ignore]
fn closing_in_the_middle_of_work_ends_the_program() {
    let d = folder();
    let mut w = Window::open_in("primes", (520, 420), &d);
    w.key("Tab ctrl+a");
    w.type_keys("4000000000");
    w.key("Return");
    pause(500);
    let threads = std::fs::read_dir(format!("/proc/{}/task", w.child.id())).unwrap().count();
    assert!(threads >= 2, "the work runs beside the window");
    let t = w.close();
    println!("closed {t:?} after asking, with work under way");
    assert!(t < Duration::from_secs(1), "{t:?}");
    assert!(trace(&d).contains("left behind: Left { writes: 0, tasks: [] }"), "{}", trace(&d));
}

#[test]
#[ignore]
fn cancelling_with_the_mouse() {
    let w = Window::open("primes", (520, 420));
    let mut s = open(&primes::APP);
    same(&w, &mut s, "start");
    both_click(&w, &mut s, "เริ่มนับ");
    pause(300);
    both_click(&w, &mut s, "กดแล้ว 0 ครั้ง");
    both_click(&w, &mut s, "กดแล้ว 1 ครั้ง");
    both_click(&w, &mut s, "ยกเลิก");
    s.wait_native(3000);
    pause(300);
    assert!(s.text().contains("กดแล้ว 2 ครั้ง"));
    same(&w, &mut s, "cancelled");
}

#[test]
#[ignore]
fn a_failed_save_keeps_the_window_open_once() {
    let d = folder();
    let own = d.join("recur-todo/files");
    let mut w = Window::open_in("todo", (520, 680), &d);
    // Something stands where the new version would be written.
    std::fs::create_dir(own.join("todos.json.recur-tmp")).unwrap();
    w.type_keys("เกือบหาย");
    sh(&format!("xdotool key Return; wmctrl -i -c {}", w.id));
    pause(700);
    assert!(w.child.try_wait().unwrap().is_none(), "closed without a word about the failed save");
    // The same, seen without a window.
    let same_place = folder();
    std::fs::create_dir_all(same_place.join("recur-todo/files/todos.json.recur-tmp")).unwrap();
    let mut s = open_in(&todo::APP, &same_place);
    s.type_keys("เกือบหาย\n");
    s.wait_native(3000);
    assert!(s.text().contains("ยังไม่ได้บันทึก"));
    same(&w, &mut s, "the message is on screen");
    assert!(w.close() < Duration::from_secs(1), "the second time it closes");
}

/// While something moves only that part is sent to the window. Everything around it has to stay right,
/// also after another window lay on top.
#[test]
#[ignore]
fn moving_pictures_leave_the_rest_alone() {
    let w = Window::open("weather", (880, 620));
    let mut s = open(&weather::APP);
    s.tick(1000.0);
    s.tick(60_000.0);
    let around = |w: &Window, s: &mut Session, step: &str| {
        let mut want = vec![0u32; 880 * 620];
        s.draw_cpu(&mut want, w.size, 1.0, &mut Default::default());
        let got = w.picture();
        // The sun, the clouds and the rain are to the right of the temperature.
        let bad = (0..620 * 880).filter(|i| !((580..880).contains(&(i % 880)) && i / 880 < 205) && got[*i] != want[*i]).count();
        if bad > 0 {
            let at: Vec<usize> = (0..620 * 880).filter(|i| !((580..880).contains(&(i % 880)) && i / 880 < 205) && got[*i] != want[*i]).collect();
            let (x, y) = (at.iter().map(|i| i % 880), at.iter().map(|i| i / 880));
            println!("{step}: {}..{} x {}..{}, first {:06x} for {:06x}", x.clone().min().unwrap(), x.max().unwrap(), y.clone().min().unwrap(), y.max().unwrap(), got[at[0]], want[at[0]]);
        }
        assert_eq!(bad, 0, "{step}: {bad} pixels around the moving ones differ");
    };
    pause(600);
    around(&w, &mut s, "the sun turns");
    both_click(&w, &mut s, "ภูเก็ต");
    s.tick(119_000.0);
    s.tick(120_000.0);
    pause(700);
    around(&w, &mut s, "it rains");
    let shots: Vec<_> = (0..4).map(|_| { pause(90); w.picture() }).collect();
    assert!(shots.windows(2).all(|p| p[0] != p[1]), "the rain falls");
    let mut over = Command::new("sh").args(["-c", "exec xclock -geometry 300x300+100+250"]).spawn();
    if let Ok(c) = &mut over {
        pause(500);
        let _ = c.kill();
        let _ = c.wait();
        pause(800);
        around(&w, &mut s, "after another window lay on top");
    }
    both_click(&w, &mut s, "หยุดภาพเคลื่อนไหว");
    s.tick(120_100.0);
    pause(300);
    around(&w, &mut s, "it stands still");
    let used = || {
        let t = std::fs::read_to_string(format!("/proc/{}/stat", w.child.id())).unwrap();
        let f: Vec<u64> = t.rsplit(')').next().unwrap().split_whitespace().skip(11).take(2).map(|n| n.parse().unwrap()).collect();
        f[0] + f[1]
    };
    let before = used();
    pause(3000);
    assert_eq!(used(), before, "nothing moves, so no processor time");
}

/// Where the window is, and whether it fills the screen or is put away.
fn state(w: &Window) -> ([i32; 4], bool, bool) {
    let g = sh(&format!("xdotool getwindowgeometry --shell {}", w.id));
    let n = |k: &str| g.lines().find_map(|l| l.strip_prefix(k)?.parse().ok()).unwrap();
    let s = sh(&format!("xprop -id {} _NET_WM_STATE", w.id));
    ([n("X="), n("Y="), n("WIDTH="), n("HEIGHT=")], s.contains("MAXIMIZED_VERT") && s.contains("MAXIMIZED_HORZ"), s.contains("HIDDEN"))
}
fn drag(w: &Window, from: (f32, f32), by: (i32, i32)) {
    w.mouse(from.0, from.1);
    sh("xdotool mousedown 1");
    for _ in 0..10 {
        sh(&format!("xdotool mousemove_relative -- {} {}", by.0, by.1));
        pause(20);
    }
    sh("xdotool mouseup 1");
    pause(300);
}

#[test]
#[ignore]
fn a_title_bar_of_its_own() {
    let data = folder();
    let mut w = Window::open_in("journal", (760, 540), &data);
    let start = state(&w).0;
    drag(&w, (250.0, 18.0), (10, 5));
    let moved = state(&w).0;
    assert!((80..=100).contains(&(moved[0] - start[0])) && (40..=50).contains(&(moved[1] - start[1])) && moved[2..] == start[2..], "{start:?} {moved:?}");
    // Not from a button in the bar.
    drag(&w, (560.0, 18.0), (10, 5));
    assert_eq!(state(&w).0, moved);

    let twice = || { sh("xdotool click --repeat 2 --delay 80 1"); pause(500) };
    w.mouse(250.0, 18.0);
    twice();
    let (large, all, _) = state(&w);
    assert!(all, "{large:?}");
    twice();
    assert_eq!(state(&w), (moved, false, false));
    w.mouse(690.0, 18.0);
    w.click();
    pause(400);
    assert!(state(&w).1);
    w.mouse(large[2] as f32 - 70.0, 18.0);
    w.click();
    pause(400);
    assert_eq!(state(&w), (moved, false, false));

    // Every side and corner changes the size, and the opposite one stays.
    let [x, y, wide, high] = moved;
    for (at, by, want) in [
        ((wide as f32 - 1.0, high as f32 - 1.0), (4, 3), [x, y, wide + 40, high + 30]),
        ((wide as f32 + 39.0, 200.0), (-4, 0), [x, y, wide, high + 30]),
        ((300.0, high as f32 + 29.0), (0, -3), [x, y, wide, high]),
        ((1.0, 1.0), (-4, -3), [x - 40, y - 30, wide + 40, high + 30]),
        ((1.0, 200.0), (4, 0), [x, y - 30, wide, high + 30]),
        ((300.0, 1.0), (0, 3), moved),
    ] {
        drag(&w, at, by);
        assert_eq!(state(&w).0, want, "from {at:?} by {by:?}");
    }

    w.mouse(645.0, 18.0);
    w.click();
    pause(400);
    assert!(state(&w).2);
    sh(&format!("xdotool windowactivate --sync {}", w.id));
    pause(300);
    assert!(!state(&w).2);

    // Closing with the app's own button keeps what is being saved.
    w.mouse(200.0, 80.0);
    w.click();
    w.type_keys("hello");
    sh("xdotool key ctrl+Return");
    w.mouse(735.0, 18.0);
    w.click();
    let until = Instant::now() + Duration::from_secs(5);
    while w.child.try_wait().unwrap().is_none() && Instant::now() < until {
        pause(20);
    }
    assert!(w.child.try_wait().unwrap().is_some_and(|c| c.success()));
    assert!(std::fs::read_to_string(data.join("recur-journal/files/entries.json")).unwrap().contains("hello"));
}
