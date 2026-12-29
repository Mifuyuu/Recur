//! A title bar that the app draws itself: `"titleBar": "custom"` in `recur.json`, `app-region` in CSS
//! and `windowButton` on buttons. Everything that a system's own title bar does has to go on working,
//! so on Windows the window stays an ordinary one, and is only told that the page covers its title bar.
use crate::app::Session;
use crate::dom::{Rect, Ui, NONE, ROOT};
use crate::style::{Place as Position, Tag};

/// What a place in the window is to the system.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Place {
    /// Part of the page: the app gets every click.
    Page,
    /// Moves the window.
    Drag,
    /// The button that maximises. Windows 11 shows its layouts there.
    Maximize,
}

/// What an app asks of its window.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ask { Minimize, Maximize, Close }

/// `windowButton="..."`
pub const MINIMIZE: u8 = 1;
pub const MAXIMIZE: u8 = 2;
pub const CLOSE: u8 = 3;
impl Ask {
    pub(crate) fn of(n: u8) -> Option<Ask> {
        match n { MINIMIZE => Some(Ask::Minimize), MAXIMIZE => Some(Ask::Maximize), CLOSE => Some(Ask::Close), _ => None }
    }
}

/// What screen readers call these buttons if the app gives them no `aria-label`.
#[cfg_attr(not(feature = "reader-tree"), allow(dead_code))]
pub(crate) fn name(n: u8, maximized: bool) -> Option<&'static str> {
    Some(match n { MINIMIZE => "ย่อหน้าต่าง", MAXIMIZE if maximized => "คืนขนาดหน้าต่าง", MAXIMIZE => "ขยายหน้าต่าง", CLOSE => "ปิดหน้าต่าง", _ => return None })
}

impl Ui {
    /// Every place that means something else than the one before it in the list. The last that holds a
    /// point decides.
    pub(crate) fn places(&self) -> Vec<(Rect, Place)> {
        if self.menu.is_some() {
            return Vec::new();
        }
        // With how high it lies, because what is placed on top of the bar belongs to the page.
        let mut out: Vec<(i32, Rect, Place)> = Vec::new();
        let all = Rect { x: 0.0, y: 0.0, w: self.viewport.0, h: self.viewport.1 };
        self.add_places(ROOT, 0, &all, &mut out);
        out.sort_by_key(|p| p.0);
        // Without anywhere to drag from, nothing has to be left out of it.
        if out.iter().all(|p| p.2 == Place::Page) {
            return Vec::new();
        }
        out.into_iter().map(|p| (p.1, p.2)).collect()
    }
    fn add_places(&self, id: u32, height: i32, seen: &Rect, out: &mut Vec<(i32, Rect, Place)>) {
        let (n, st) = (self.node(id), self.style_of(id));
        if n.tag == Tag::Text || st.layout.display == taffy::Display::None {
            return;
        }
        let (mut height, mut seen) = (height, *seen);
        if self.is_layer(id) {
            seen = self.window_of(id).0;
            if st.place != Position::Static {
                height = height.max(1 + st.z.unwrap_or(0).max(0));
            }
        }
        let r = self.seen_box(id).intersect(&seen);
        let more = self.more_of(id);
        let works = self.can_focus(id) || n.extra.as_ref().is_some_and(|e| e.on_click.is_some()) || self.scroll_range(id)[1] > 0.0 && id != ROOT;
        let place = match (st.region, more.map_or(0, |m| m.window_button)) {
            (_, MAXIMIZE) if n.state & crate::style::DISABLED == 0 => Some(Place::Maximize),
            (2, _) => Some(Place::Page),
            (1, _) => Some(Place::Drag),
            _ if works => Some(Place::Page),
            // It lies over what it is not a part of.
            _ if st.place != Position::Static && st.place != Position::Relative && st.hits && self.nearest(n.parent, |i| i != NONE && self.style_of(i).region == 1).is_none() => Some(Place::Page),
            _ => None,
        };
        if let Some(p) = place.filter(|_| !r.is_empty() && st.hits) {
            out.push((height, r, p));
        }
        if st.clip[0] || st.clip[1] {
            seen = seen.intersect(&self.inside_border(id));
        }
        for &c in &n.children {
            self.add_places(c, height, &seen, out);
        }
    }
}

impl Session {
    pub fn places(&self) -> Vec<(Rect, Place)> {
        self.ui.places()
    }
    /// What the app asked of its window since the last time.
    pub fn take_asks(&mut self) -> Vec<Ask> {
        std::mem::take(&mut self.store.asks)
    }
    /// Tells the app how its window is.
    pub fn set_window(&mut self, maximized: bool, focused: bool) {
        if self.store.window != (maximized, focused) {
            self.store.window = (maximized, focused);
            self.ui.maximized = maximized;
            if self.store.window_seen {
                self.store.dirty = true;
                self.flush();
            }
        }
    }
}

/// What is at a point of a list from `places`.
pub fn at(places: &[(Rect, Place)], x: f32, y: f32) -> Place {
    places.iter().rev().find(|p| p.0.contains(x, y)).map_or(Place::Page, |p| p.1)
}

/// A side or corner of the window that changes its size: -1, 0 or 1 across and down.
pub fn edge(x: f32, y: f32, (w, h): (f32, f32), wide: f32) -> (i8, i8) {
    // Corners reach a little further than the sides, as they do elsewhere.
    let far = wide * 2.0;
    let side = |v: f32, len: f32, wide: f32| if v < wide { -1 } else if v >= len - wide { 1 } else { 0 };
    let (sx, sy) = (side(x, w, wide), side(y, h, wide));
    match (sx, sy) {
        (0, 0) => (0, 0),
        (0, sy) => (side(x, w, far), sy),
        (sx, 0) => (sx, side(y, h, far)),
        s => s,
    }
}

/// Windows: takes the title bar away from an ordinary window, and nothing else.
#[cfg(all(windows, feature = "window"))]
pub(crate) mod system {
    use super::{at, Place};
    use crate::dom::Rect;
    use std::cell::{Cell, RefCell};

    type Hwnd = isize;
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct Area { l: i32, t: i32, r: i32, b: i32 }
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct Point { x: i32, y: i32 }
    #[repr(C)]
    struct Track { size: u32, flags: u32, window: Hwnd, hover: u32 }
    type Proc = unsafe extern "system" fn(Hwnd, u32, usize, isize, usize, usize) -> isize;
    #[link(name = "comctl32")]
    extern "system" {
        fn SetWindowSubclass(w: Hwnd, f: Proc, id: usize, data: usize) -> i32;
        fn DefSubclassProc(w: Hwnd, m: u32, wp: usize, lp: isize) -> isize;
    }
    #[link(name = "user32")]
    extern "system" {
        fn GetClientRect(w: Hwnd, r: *mut Area) -> i32;
        fn GetWindowRect(w: Hwnd, r: *mut Area) -> i32;
        fn SetWindowPos(w: Hwnd, after: Hwnd, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
        fn ScreenToClient(w: Hwnd, p: *mut Point) -> i32;
        fn GetCursorPos(p: *mut Point) -> i32;
        fn IsZoomed(w: Hwnd) -> i32;
        fn TrackMouseEvent(t: *mut Track) -> i32;
        fn GetSystemMenu(w: Hwnd, back: i32) -> isize;
        fn EnableMenuItem(m: isize, id: u32, how: u32) -> i32;
        fn SetMenuDefaultItem(m: isize, id: u32, by_place: u32) -> i32;
        fn TrackPopupMenu(m: isize, flags: u32, x: i32, y: i32, zero: i32, w: Hwnd, none: usize) -> i32;
        fn PostMessageW(w: Hwnd, m: u32, wp: usize, lp: isize) -> i32;
    }
    const NOTHING_ELSE: u32 = 0x2 | 0x1 | 0x4 | 0x10; // no move, size, order, activation
    const FRAME_CHANGED: u32 = 0x20;

    thread_local! {
        /// The places of the page, in pixels, and how large a CSS pixel is.
        static NOW: RefCell<(Vec<(Rect, Place)>, f32)> = const { RefCell::new((Vec::new(), 1.0)) };
        /// How thick the frame is that changes the size, in pixels.
        static FRAME: Cell<i32> = const { Cell::new(8) };
    }
    pub fn tell(places: Vec<(Rect, Place)>, scale: f32) {
        NOW.with(|n| *n.borrow_mut() = (places, scale));
    }

    fn client(w: Hwnd) -> Area {
        let mut r = Area::default();
        // SAFETY: writes one rectangle.
        unsafe { GetClientRect(w, &mut r) };
        r
    }
    /// Changes the height of the window by this much.
    fn grow(w: Hwnd, by: i32) {
        let mut r = Area::default();
        // SAFETY: a window of this thread.
        unsafe {
            GetWindowRect(w, &mut r);
            SetWindowPos(w, 0, 0, 0, r.r - r.l, r.b - r.t + by, 0x2 | 0x4 | 0x10);
        }
    }

    /// Lets the page cover the title bar. The page keeps the size it has.
    pub fn take_over(w: Hwnd) -> bool {
        let before = client(w);
        // SAFETY: the function stays for as long as the program runs, and the window belongs to this thread.
        if unsafe { SetWindowSubclass(w, listen, 0x7265_6375, 0) } == 0 {
            return false;
        }
        // SAFETY: only makes the window work its frame out again.
        unsafe { SetWindowPos(w, 0, 0, 0, 0, 0, NOTHING_ELSE | FRAME_CHANGED) };
        let after = client(w);
        if after.b != before.b {
            grow(w, before.b - after.b);
        }
        true
    }

    /// Where a point of the screen is in the page, and what that is to the system.
    fn look(w: Hwnd, x: i32, y: i32) -> (Point, Option<isize>) {
        const CLIENT: isize = 1;
        const CAPTION: isize = 2;
        const MAX_BUTTON: isize = 9;
        const TOP: isize = 12;
        const TOP_LEFT: isize = 13;
        const TOP_RIGHT: isize = 14;
        let mut p = Point { x, y };
        // SAFETY: changes one point; asks one question about a window.
        let zoomed = unsafe {
            ScreenToClient(w, &mut p);
            IsZoomed(w) != 0
        };
        let c = client(w);
        if p.x < 0 || p.y < 0 || p.x >= c.r || p.y >= c.b {
            return (p, None);
        }
        let found = NOW.with(|n| {
            let n = n.borrow();
            at(&n.0, p.x as f32 / n.1, p.y as f32 / n.1)
        });
        if !zoomed {
            // The upper side of the frame lies on the page now. On buttons it is thin, to leave them whole.
            let f = FRAME.get();
            let high = if found == Place::Drag { f } else { (f + 1) / 2 };
            if p.y < high {
                return (p, Some(if p.x < f { TOP_LEFT } else if p.x >= c.r - f { TOP_RIGHT } else { TOP }));
            }
        }
        (p, Some(match found { Place::Page => CLIENT, Place::Drag => CAPTION, Place::Maximize => MAX_BUTTON }))
    }

    /// The window's own menu. Windows shows it only on title bars that it draws itself.
    unsafe fn menu(w: Hwnd, x: i32, y: i32) {
        const SIZE: u32 = 0xf000;
        const MOVING: u32 = 0xf010;
        const SMALLER: u32 = 0xf020;
        const LARGER: u32 = 0xf030;
        const CLOSE: u32 = 0xf060;
        const BACK: u32 = 0xf120;
        let (m, zoomed) = (GetSystemMenu(w, 0), IsZoomed(w) != 0);
        for (id, on) in [(SIZE, !zoomed), (MOVING, !zoomed), (SMALLER, true), (LARGER, !zoomed), (BACK, zoomed)] {
            EnableMenuItem(m, id, !on as u32);
        }
        SetMenuDefaultItem(m, CLOSE, 0);
        // 0x100: answers with what was chosen. 2: the right button chooses too.
        let chosen = TrackPopupMenu(m, 0x100 | 2, x, y, 0, w, 0);
        if chosen != 0 {
            PostMessageW(w, 0x112, chosen as usize, 0);
        }
    }

    unsafe extern "system" fn listen(w: Hwnd, m: u32, wp: usize, lp: isize, _: usize, _: usize) -> isize {
        const NCCALCSIZE: u32 = 0x83;
        const NCHITTEST: u32 = 0x84;
        const NCMOUSEMOVE: u32 = 0xa0;
        const NCLDOWN: u32 = 0xa1;
        const NCLUP: u32 = 0xa2;
        const NCLDOUBLE: u32 = 0xa3;
        const NCLEAVE: u32 = 0x2a2;
        const NCRDOWN: u32 = 0xa4;
        const NCRUP: u32 = 0xa5;
        const MOVE: u32 = 0x200;
        const LDOWN: u32 = 0x201;
        const LUP: u32 = 0x202;
        const LEAVE: u32 = 0x2a3;
        const DPI: u32 = 0x2e0;
        const MAX_BUTTON: isize = 9;
        let (x, y) = (lp as i16 as i32, (lp >> 16) as i16 as i32);
        let packed = |p: Point| ((p.y as u16 as isize) << 16) | p.x as u16 as isize;
        match m {
            NCCALCSIZE if wp != 0 => {
                // SAFETY: Windows gives a pointer to three rectangles here, of which the first is the window.
                let r = lp as *mut Area;
                let (left, top) = ((*r).l, (*r).t);
                let out = DefSubclassProc(w, m, wp, lp);
                if out != 0 {
                    return out;
                }
                // Left, right and below, the frame stays as it is. A maximised window reaches over the
                // edges of the screen by the width of its frame, which must not cut off the page.
                let frame = (*r).l - left;
                FRAME.set(frame.max(4));
                (*r).t = top + if IsZoomed(w) != 0 { frame } else { 0 };
                0
            }
            NCHITTEST => match look(w, x, y).1 { Some(h) => h, None => DefSubclassProc(w, m, wp, lp) },
            // Windows keeps the mouse to itself on this button. The app gets it as on any other.
            NCMOUSEMOVE | NCLDOWN | NCLUP | NCLDOUBLE if wp as isize == MAX_BUTTON => {
                let mut p = Point { x, y };
                ScreenToClient(w, &mut p);
                if m == NCMOUSEMOVE {
                    TrackMouseEvent(&mut Track { size: std::mem::size_of::<Track>() as u32, flags: 0x2 | 0x10, window: w, hover: 0 });
                }
                let (m, keys) = match m { NCMOUSEMOVE => (MOVE, 0), NCLUP => (LUP, 0), _ => (LDOWN, 1) };
                DefSubclassProc(w, MOVE, keys, packed(p));
                if m != MOVE {
                    DefSubclassProc(w, m, keys, packed(p));
                }
                0
            }
            NCRDOWN if wp == 2 => 0,
            NCRUP if wp == 2 => {
                menu(w, x, y);
                0
            }
            NCLEAVE => {
                DefSubclassProc(w, m, wp, lp);
                DefSubclassProc(w, LEAVE, 0, 0)
            }
            // Said at once when the pointer goes on to that button, although it is still over the page.
            LEAVE => {
                let mut p = Point::default();
                GetCursorPos(&mut p);
                if look(w, p.x, p.y).1 == Some(MAX_BUTTON) { 0 } else { DefSubclassProc(w, m, wp, lp) }
            }
            DPI => {
                // The size is worked out for a window with a title bar, which is not there.
                let (old, zoomed) = (client(w), IsZoomed(w) != 0);
                let scale = NOW.with(|n| n.borrow().1);
                let out = DefSubclassProc(w, m, wp, lp);
                let new = (wp & 0xffff) as f32 / 96.0;
                let want = (old.b as f32 / scale * new).round() as i32;
                let now = client(w);
                if !zoomed && now.b != want && (now.r as f32 - old.r as f32 / scale * new).abs() <= 2.0 {
                    grow(w, want - now.b);
                }
                out
            }
            _ => DefSubclassProc(w, m, wp, lp),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edges_and_corners() {
        let e = |x: f32, y: f32| edge(x, y, (400.0, 300.0), 5.0);
        assert_eq!([e(200.0, 150.0), e(2.0, 150.0), e(398.0, 150.0), e(200.0, 0.0), e(200.0, 299.0)], [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)]);
        assert_eq!([e(8.0, 2.0), e(2.0, 8.0), e(392.0, 297.0), e(399.0, 299.0)], [(-1, -1), (-1, -1), (1, 1), (1, 1)]);
        assert_eq!(e(12.0, 2.0), (0, -1));
    }
}
