//! Time of one frame while something moves:
//! `cargo run --release --config 'profile.release.opt-level="s"' --example frame -p recur-tests`
//! (apps are built for size, so measure them that way). A word after it picks the lines that hold it,
//! and a number after that asks for so many frames, however long they take.
use recur_runtime::paint::Masks;
use recur_runtime::{App, Session};
use std::time::Instant;

fn measure(app: &App, what: &str, size: (u32, u32), begin: impl Fn(&mut Session), mut each: impl FnMut(&mut Session, usize)) {
    if std::env::args().nth(1).is_some_and(|a| !format!("{what} {}x{}", size.0, size.1).contains(&a)) {
        return;
    }
    let mut s = recur_tests::open(app);
    s.resize((size.0 as f32, size.1 as f32));
    let (mut m, mut px) = (Masks::default(), vec![0u32; (size.0 * size.1) as usize]);
    begin(&mut s);
    s.draw_cpu(&mut px, size, 1.0, &mut m);
    s.painted();
    let (mut tick, mut draw, mut n, mut parts) = (0.0, Vec::new(), 0, 0.0);
    let start = Instant::now();
    let all: Option<usize> = std::env::args().nth(2).and_then(|n| n.parse().ok());
    while all.map_or(n < 300 && start.elapsed().as_millis() < 700, |a| n < a) {
        each(&mut s, n);
        let t = Instant::now();
        s.tick(1000.0 + n as f64 * 17.0);
        let u = Instant::now();
        if let Some(p) = s.draw_new(&mut px, size, 1.0, &mut m) { parts += ((p[2] - p[0]) * (p[3] - p[1])) as f64 } else { parts += px.len() as f64 }
        s.painted();
        tick += (u - t).as_secs_f64() * 1e3;
        draw.push(u.elapsed().as_secs_f64() * 1e3);
        n += 1;
    }
    draw.sort_by(f64::total_cmp);
    println!("{what:32} {:4}x{:<4}  tick {:6.3} ms  draw {:7.3} ms  {:5.1}% of the window", size.0, size.1, tick / n as f64, draw[n / 2], parts / n as f64 / px.len() as f64 * 100.0);
}

fn main() {
    let hover = |s: &mut Session, i: usize| if i % 8 == 0 { s.pointer_moved(if i % 16 == 0 { 200.0 } else { 500.0 }, 180.0) };
    measure(&recur_tests::board::APP, "a card lifts", (960, 660), |_| {}, hover);
    for size in [(900, 640), (1920, 1080), (3840, 2160)] {
        measure(&recur_tests::weather::APP, "sun and cloud", size, |_| {}, |_, _| {});
        for (kind, what) in [("corner", "one icon turns"), ("run", "60 cards slide"), ("plain", "whole page changes colour"), ("slide", "whole page slides"), ("fade", "whole page fades")] {
            measure(&recur_tests::whole::APP, what, size, |s| s.click(kind), |_, _| {});
        }
    }
}
