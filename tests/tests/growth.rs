//! Counts every byte the to-do app holds while it is used over and over with new text each time.
use recur_runtime::paint::Masks;
use recur_runtime::Session;
use recur_tests::*;
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicIsize, Ordering::Relaxed};

struct Counting;
static HELD: AtomicIsize = AtomicIsize::new(0);
// SAFETY: hands everything on to the system's allocator.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        HELD.fetch_add(l.size() as isize, Relaxed);
        System.alloc(l)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        HELD.fetch_sub(l.size() as isize, Relaxed);
        System.dealloc(p, l)
    }
}
#[global_allocator]
static ALL: Counting = Counting;

/// Both tests count all memory of the program, so only one may run at a time.
static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[test]
#[cfg_attr(feature = "live", ignore = "calls Rust code of the app")]
fn commands_and_events_leave_nothing_behind() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = open(&native::APP);
    let once = |s: &mut Session| {
        // A thousand events, a cancelled one, typed values both ways, files, refusals and errors.
        for b in ["count", "echo", "save tree", "load tree", "write", "read", "list", "error", "nothing", "load new", "clear"] {
            s.click(b);
            assert!(s.wait_native(5000));
        }
        s.click("count");
        s.click("cancel");
        assert!(s.wait_native(5000));
        s.click("clear");
        s.ui_check();
        s.painted();
    };
    let mut held = Vec::new();
    for _ in 0..4 {
        // A command that was cancelled may still be on its way out, so only the lowest point counts.
        // Even that goes up and down by 15,000 when the computer is busy, but over 12 rounds it did not rise.
        held.push((0..40).map(|_| { once(&mut s); HELD.load(Relaxed) }).min().unwrap());
    }
    println!("{held:?}");
    assert!(held[3] < held[1] + 20_000, "still growing: {held:?}");
}

#[test]
fn memory_levels_off() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = open(&todo::APP);
    let mut masks = Masks::default();
    let mut px = vec![0u32; 700 * 700];
    let mut once = |s: &mut Session, i: usize| {
        // Add an item, copy its words, open it (it is the last one), paste, save, delete.
        s.click_field("รายการใหม่");
        s.type_keys(&format!("ซ้ำ {i}"));
        ["ctrl+a", "ctrl+c", "End", "Enter", "shift+Tab", "shift+Tab", "Enter", "ctrl+a", "ctrl+v", "End", "Enter"].iter().for_each(|k| s.press(k));
        s.click_field("รายการใหม่");
        ["shift+Tab", "Enter"].iter().for_each(|k| s.press(k));
        assert!(s.wait_native(5000));
        assert!(s.text().contains("จาก 3 รายการ"));
        let w = 500 + i as u32 % 97;
        s.resize((w as f32, 680.0));
        s.draw_cpu(&mut px[..w as usize * 680], (w, 680), 1.0, &mut masks);
        s.painted();
        s.tick(i as f64 * 5000.0);
    };
    // The caches fill up first; what matters is that the highest point stops rising.
    let mut peak = [0isize; 4];
    for (part, top) in peak.iter_mut().enumerate() {
        for i in 0..100 {
            once(&mut s, part * 100 + i);
            *top = (*top).max(HELD.load(Relaxed));
        }
    }
    println!("{peak:?}");
    assert!(peak[3] < peak[1] + 20_000, "still growing: {peak:?}");
}

#[test]
#[cfg_attr(feature = "live", ignore = "two apps at once, and `recur dev` runs one")]
fn long_lists_and_transitions_leave_nothing_behind() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let mut masks = Masks::default();
    let mut px = vec![0u32; 960 * 660];
    let mut now = 0.0;
    let mut held = Vec::new();
    let mut s = open(&rows::APP);
    let mut b = open(&board::APP);
    for _ in 0..4 {
        for i in 0..60 {
            // Rows come and go, a hidden one is reached with Tab, and text over thousands of rows is copied.
            s.pointer_moved(200.0, 200.0);
            s.wheel(0.0, 5000.0);
            s.draw_cpu(&mut px, (500, 420), 1.0, &mut masks);
            if i % 20 == 0 {
                s.press("Tab");
                s.press("ctrl+a");
                assert!(s.selected_text().len() > 1_000_000);
                s.click("plain");
                s.click("plain");
            }
            // Pictures in the middle of transitions.
            b.pointer_moved(if i % 2 == 0 { 200.0 } else { 500.0 }, 180.0);
            for _ in 0..6 {
                now += 16.0;
                b.tick(now);
                b.draw_cpu(&mut px, (960, 660), 1.0, &mut masks);
            }
        }
        s.wheel(0.0, -1e9);
        now += 5000.0;
        b.tick(now);
        held.push(HELD.load(Relaxed));
    }
    println!("{held:?}");
    assert!(held[3] < held[1] + 20_000, "still growing: {held:?}");
}

#[test]
#[cfg_attr(feature = "live", ignore = "two apps at once, and `recur dev` runs one")]
fn waiting_and_switching_colours_leaves_nothing_behind() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let mut now = 0.0;
    let (mut s, mut d) = (open(&waiting::APP), open(&dusk::APP));
    let mut held = Vec::new();
    for _ in 0..4 {
        for i in 0..40 {
            // Everything that is waited for: values, failures, several at once, files, and what nobody catches.
            for b in ["order", "values", "branch 3", "careful return", "careful fail", "careful inner", "lost", "together", "count", "own", "files", "clear"] {
                s.click(b);
                for _ in 0..20 {
                    now += 20.0;
                    s.tick(now);
                    assert!(s.wait_native(5000));
                }
            }
            s.click("clear");
            s.painted();
            d.set_dark(i % 2 == 0);
            for b in ["dark", "system", "far", "shut", "select"] {
                d.click(b);
            }
            d.painted();
        }
        held.push(HELD.load(Relaxed));
    }
    println!("{held:?}");
    assert!(held[3] < held[1] + 20_000, "still growing: {held:?}");
}
