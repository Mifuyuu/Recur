//! `animation`, `@media`, gradients and `<svg>` while the app runs.
use recur_runtime::{App, Session};
use recur_tests::{board, drawings, gradients, looks, moves, open, quiet, sizes, weather};

fn draw(s: &mut Session, size: (u32, u32), scale: f32) -> Vec<u32> {
    let mut px = vec![0u32; (size.0 * size.1) as usize];
    s.draw_cpu(&mut px, size, scale, &mut Default::default());
    px
}

/// Goes through an app and draws only what changed over the last frame. Every time that has to give the
/// same picture as drawing all of it. Returns how many frames were only a part.
#[track_caller]
fn parts_make_the_whole(app: &App, scale: f32, steps: &mut dyn FnMut(&mut Session, usize)) -> usize {
    let mut s = open(app);
    let size = ((app.width * scale) as u32, (app.height * scale) as u32);
    let (mut kept, mut masks) = (draw(&mut s, size, scale), Default::default());
    s.painted();
    let mut parts = 0;
    for i in 0..160 {
        s.tick(1000.0 + i as f64 * 17.3);
        steps(&mut s, i);
        s.ui_check();
        if !s.wants_paint() {
            continue;
        }
        let part = s.draw_new(&mut kept, size, scale, &mut masks);
        let all = draw(&mut s, size, scale);
        s.painted();
        if let Some(at) = kept.iter().zip(&all).position(|(a, b)| a != b) {
            let (x, y) = (at as u32 % size.0, at as u32 / size.0);
            panic!("{} at scale {scale}, step {i}: pixel {x},{y} is {:06x} and not {:06x}, drawn was {part:?}", app.title, kept[at], all[at]);
        }
        parts += part.is_some() as usize;
    }
    parts
}

// Drawing a part has to give the same picture as drawing all. Each size of screen is a test of its own.
fn at_scale(scale: f32) {
    let n = parts_make_the_whole(&moves::APP, scale, &mut |_, _| {});
    assert!(n < 160, "boxes that push others around need the whole window");
    let n = parts_make_the_whole(&quiet::APP, scale, &mut |s, i| match i {
        40 | 90 => s.click("Work"),
        60 => s.wheel(0.0, 5000.0),
        80 => s.wheel(0.0, -30.0),
        85 => s.wheel(0.0, -5000.0),
        _ => {}
    });
    assert!(n > 50, "{n}");
    let n = parts_make_the_whole(&drawings::APP, scale, &mut |s, i| if i % 30 == 3 { s.click("More") });
    assert!(n > 30, "{n}");
    let n = parts_make_the_whole(&looks::APP, scale, &mut |s, i| if i % 25 == 3 { s.click("Go") });
    assert!(n < 160, "{n}");
    let n = parts_make_the_whole(&weather::APP, scale, &mut |s, i| match i {
        30 => s.click("ภูเก็ต"),
        70 => s.click("เชียงใหม่"),
        100 => s.click("โหลดใหม่"),
        _ => {}
    });
    assert!(n > 100, "{n}");
    parts_make_the_whole(&board::APP, scale, &mut |s, i| {
        s.pointer_moved((i * 7 % 900) as f32, (i * 5 % 600) as f32);
    });
}
#[test]
fn parts_make_the_whole_at_100_percent() {
    at_scale(1.0);
}
#[test]
fn parts_make_the_whole_at_125_percent() {
    at_scale(1.25);
}
#[test]
fn parts_make_the_whole_at_150_percent() {
    at_scale(1.5);
}
#[test]
fn parts_make_the_whole_at_200_percent() {
    at_scale(2.0);
}

#[test]
fn nothing_runs_when_nothing_can_be_seen_moving() {
    let mut s = open(&quiet::APP);
    let x = |s: &Session| s.box_bounds("passes by").unwrap()[0];
    s.pointer_moved(200.0, 200.0);
    assert!(s.next_tick().is_some(), "the note comes in");
    s.tick(1000.0);
    s.painted();
    let y = |s: &Session| s.box_bounds("hello").unwrap()[1];
    assert_eq!(y(&s), 12.0);
    s.tick(1100.0);
    assert!(y(&s) > 0.0 && y(&s) < 8.0, "{}", y(&s));
    s.tick(1299.0);
    // Its end is a frame of its own, and after that there is nothing to do: the rest is far below.
    assert!(s.next_tick().unwrap() < 1320.0);
    s.tick(1320.0);
    assert_eq!(y(&s), 0.0);
    assert_eq!(s.next_tick(), None);
    // In sight they move, from where they would be by now.
    s.painted();
    s.wheel(0.0, 5000.0);
    s.tick(3000.0);
    assert!(s.next_tick().unwrap() < 3020.0);
    assert!((x(&s) - 200.0).abs() < 0.6, "{}", x(&s));
    // Not while the window is out of sight.
    s.set_asleep(true);
    assert_eq!(s.next_tick(), None);
    s.set_asleep(false);
    assert!(s.next_tick().is_some());
    s.wheel(0.0, -5000.0);
    s.tick(3100.0);
    assert_eq!(s.next_tick(), None);
    // One that comes and goes with a condition.
    s.click("Work");
    s.tick(3200.0);
    assert!(s.next_tick().unwrap() < 3220.0);
    s.painted();
    s.tick(3220.0);
    assert!(s.wants_paint());
    s.click("Work");
    s.tick(3300.0);
    s.painted();
    assert_eq!(s.next_tick(), None);
    // It passes behind the edge of the window for part of its way, but may come back at any time.
    s.wheel(0.0, 5000.0);
    s.tick(4990.0);
    assert!(x(&s) > 400.0);
    assert!(s.next_tick().is_some());
}

#[test]
fn people_who_want_no_movement_get_none() {
    let mut s = open(&quiet::APP);
    s.set_calm(true);
    s.tick(1000.0);
    assert_eq!(s.box_bounds("hello").unwrap()[1], 0.0);
    s.wheel(0.0, 5000.0);
    s.click("Work");
    s.tick(1100.0);
    assert_eq!(s.next_tick(), None);
    let mut m = open(&moves::APP);
    m.set_calm(true);
    m.tick(1000.0);
    assert_eq!(m.next_tick(), None);
}

/// Places of the boxes in the order they are written: lane, box, lane, box, ...
fn lefts(s: &Session) -> Vec<f32> {
    s.boxes().iter().filter(|b| b.0 == "div").skip(1).step_by(2).take(14).map(|b| b.1[0] - 16.0).collect()
}

#[test]
fn animations_pause_and_start_over() {
    let mut s = open(&moves::APP);
    s.tick(1000.0);
    s.tick(1250.0);
    let l = lefts(&s);
    assert!((l[0] - 100.0).abs() < 0.1 && (l[5] - 180.0).abs() < 0.1, "{l:?}");
    s.click("Stop");
    s.tick(1900.0);
    let l = lefts(&s);
    assert!((l[0] - 100.0).abs() < 0.1 && (l[13] - 400.0).abs() < 0.1, "{l:?}");
    s.click("Stop");
    s.tick(1950.0);
    assert!((lefts(&s)[0] - 120.0).abs() < 0.1, "goes on from where it was: {:?}", lefts(&s));
    // The last two boxes of the row come in from below, once.
    let y = |s: &Session, i: usize| s.boxes().iter().filter(|b| b.0 == "div").nth(29 + i).map(|b| b.1[1]).unwrap();
    let rest = (y(&s, 2), y(&s, 3));
    assert_eq!(rest.0, rest.1);
    s.click("Again");
    s.tick(2000.0);
    assert!(y(&s, 3) > rest.1 + 15.0, "a new key is a new box, which comes in again");
    assert_eq!(y(&s, 2), rest.0);
    s.click("Hide");
    s.tick(3000.0);
    s.click("Hide");
    s.tick(3017.0);
    assert!(y(&s, 2) > rest.0 + 15.0, "what was hidden starts over");
    s.tick(5000.0);
    assert_eq!((y(&s, 2), y(&s, 3)), rest);
}

#[test]
fn moving_for_long_leaves_nothing_behind() {
    let mut s = open(&moves::APP);
    let mut px = vec![0u32; 640 * 600];
    let mut masks = Default::default();
    for i in 0..3000 {
        s.tick(i as f64 * 16.0);
        if i % 50 == 0 {
            s.draw_new(&mut px, (640, 600), 1.0, &mut masks);
            s.painted();
        }
        if i % 100 == 7 {
            s.click("Again");
        }
    }
    assert!(s.style_count() < 80, "{} styles are kept", s.style_count());
}

#[test]
fn the_window_decides_which_rules_count() {
    let mut s = open(&sizes::APP);
    let side = |s: &Session| s.boxes().iter().find(|b| b.0 == "nav").unwrap().1;
    let shown = |s: &Session, t: &str| s.box_bounds(t).is_some_and(|b| b[3] > 0.0);
    s.click("Clicked 0");
    assert_eq!(side(&s)[2], 200.0);
    s.resize((800.0, 600.0));
    assert_eq!(side(&s)[2], 72.0, "max-width: 800px holds at 800");
    s.resize((801.0, 600.0));
    assert_eq!(side(&s)[2], 200.0);
    s.tick(100.0);
    assert_eq!(s.next_tick(), None, "a new window size does not start transitions");
    s.resize((480.0, 700.0));
    assert_eq!(side(&s)[2], 480.0);
    assert!(shown(&s, "wide or tall") && !shown(&s, "tall") && !shown(&s, "short"), "portrait, and 700 is below 700.5");
    s.resize((480.0, 400.0));
    assert!(shown(&s, "short") && !shown(&s, "wide or tall"));
    s.ui_check();
    assert!(s.text().contains("Clicked 1"), "the app itself goes on");
}

#[test]
fn icons_are_sharp_and_take_the_colour_of_the_text() {
    let mut s = open(&drawings::APP);
    let at = |px: &[u32], w: usize, x: usize, y: usize| px[y * w + x];
    let one = draw(&mut s, (640, 520), 1.0);
    let two = draw(&mut s, (1280, 1040), 2.0);
    // The middle of the third heart, in `color: #e11d48`.
    assert_eq!((at(&one, 640, 168, 64), at(&two, 1280, 336, 128)), (0xe11d48, 0xe11d48));
    // Pixels that are neither one nor the other lie only along its edge, at any size.
    let edge = |px: &[u32], w: usize, r: std::ops::Range<usize>, c: std::ops::Range<usize>| r.map(|y| c.clone().filter(|x| !matches!(at(px, w, *x, y), 0xe11d48 | 0xffffff)).count()).sum::<usize>();
    let (a, b) = (edge(&one, 640, 16..112, 120..216), edge(&two, 1280, 32..224, 240..432));
    assert!(a > 100 && b > 150 && b < 3 * a, "{a} {b}");
    assert_eq!(s.image_bytes(), 0, "shapes need no memory for pictures");
}

#[test]
fn gradients_reach_their_colours() {
    let mut s = open(&gradients::APP);
    let px = draw(&mut s, (640, 560), 1.0);
    let at = |x: usize, y: usize| [(px[y * 640 + x] >> 16 & 255) as i32, (px[y * 640 + x] >> 8 & 255) as i32, (px[y * 640 + x] & 255) as i32];
    let near = |a: [i32; 3], b: [i32; 3]| a.iter().zip(b).all(|(a, b)| (a - b).abs() <= 3);
    assert!(near(at(70, 16), [254, 0, 1]) && near(at(70, 132), [1, 0, 254]) && near(at(70, 74), [127, 0, 128]), "{:?} {:?} {:?}", at(70, 16), at(70, 132), at(70, 74));
    // The page runs from white to #dbeafe over the whole window.
    assert!(near(at(2, 0), [255, 255, 255]) && near(at(2, 559), [0xdb, 0xea, 0xfe]));
}

#[test]
fn the_weather_example() {
    let mut s = open(&weather::APP);
    s.tick(1000.0);
    s.painted();
    s.tick(1500.0);
    assert!(s.next_tick().is_some(), "the sun turns and a cloud goes by");
    s.click("หยุดภาพเคลื่อนไหว");
    s.tick(1520.0);
    s.painted();
    assert_eq!(s.next_tick(), None);
    // The button of the new city, the new page and its icons.
    s.click("ภูเก็ต");
    s.tick(1600.0);
    assert!(s.text().contains("ฝนตกเป็นช่วง ๆ") && !s.text().contains("แดดจัด"));
    s.tick(3000.0);
    assert_eq!(s.next_tick(), None, "it arrived, and the rain stands still");
    s.click("โหลดใหม่");
    s.click("กำลังโหลด");
    s.tick(3100.0);
    assert!(s.next_tick().unwrap() < 3120.0, "the arrow turns while it loads");
    s.tick(3950.0);
    assert!(s.text().contains("โหลดแล้ว 1 ครั้ง"));
    s.tick(4000.0);
    s.painted();
    assert_eq!(s.next_tick(), None);
    for size in [(1400.0, 900.0), (700.0, 620.0), (420.0, 760.0), (300.0, 200.0)] {
        s.resize(size);
        s.ui_check();
        let wide = s.boxes().iter().map(|b| b.1[0] + b.1[2]).fold(0.0, f32::max);
        assert!(wide <= size.0 + 40.0 || size.0 < 400.0, "{wide} at {size:?}");
    }
}
