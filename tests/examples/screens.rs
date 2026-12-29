//! Moves the window of an app with its own title bar between screens of different scales, as far as that
//! is a message to the window, and looks at the size of the page. Windows, or Wine:
//! `cargo build -p recur-tests --example screens --features recur-runtime/window,recur-runtime/painter-cpu --target x86_64-pc-windows-gnu`
#[cfg(not(windows))]
fn main() {}

#[cfg(windows)]
fn main() {
    #[repr(C)]
    #[derive(Default, Debug, Clone, Copy)]
    struct Area { l: i32, t: i32, r: i32, b: i32 }
    #[link(name = "user32")]
    extern "system" {
        fn FindWindowW(class: *const u16, name: *const u16) -> isize;
        fn SendMessageW(w: isize, m: u32, wp: usize, lp: *const Area) -> isize;
        fn GetClientRect(w: isize, r: *mut Area) -> i32;
        fn GetWindowRect(w: isize, r: *mut Area) -> i32;
        fn ShowWindow(w: isize, how: i32) -> i32;
    }
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_secs(2));
        let name: Vec<u16> = "topbar\0".encode_utf16().collect();
        let (mut last, mut bad) = (96, 0);
        for (dpi, large) in [(144, false), (96, false), (192, false), (120, false), (96, false), (144, true), (96, true), (96, false)] {
            // SAFETY: the window belongs to this program, and the rectangles outlive the calls.
            let (page, whole) = unsafe {
                let w = FindWindowW(std::ptr::null(), name.as_ptr());
                let mut r = Area::default();
                ShowWindow(w, if large { 3 } else { 9 });
                std::thread::sleep(std::time::Duration::from_millis(200));
                GetWindowRect(w, &mut r);
                let new = |v: i32| v * dpi / last;
                let to = Area { l: r.l, t: r.t, r: r.l + new(r.r - r.l), b: r.t + new(r.b - r.t) };
                SendMessageW(w, 0x2e0, (dpi | dpi << 16) as usize, &to);
                std::thread::sleep(std::time::Duration::from_millis(300));
                let mut c = Area::default();
                GetClientRect(w, &mut c);
                GetWindowRect(w, &mut r);
                (c, r)
            };
            let want = (400 * dpi / 96, 300 * dpi / 96);
            let ok = large || (page.r, page.b) == want;
            bad += !ok as i32;
            println!("{} {dpi} large {large}: page {}x{}, should be {want:?}, window {whole:?}", if ok { "ok   " } else { "WRONG" }, page.r, page.b);
            last = dpi;
        }
        std::process::exit(bad);
    });
    recur_runtime::run(&recur_tests::topbar::APP);
}
