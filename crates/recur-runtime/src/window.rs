//! Opens the real window and passes its events on.
use crate::app::{App, Clipboard, Press, Session};
#[cfg(not(windows))]
use crate::bar;
use crate::bar::Ask;
use crate::style::Cursor;
use std::num::NonZeroU32;
use std::sync::Arc;
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalPosition, LogicalSize};
use winit::event::{ElementState, Ime, KeyEvent, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::keyboard::{Key, KeyCode, ModifiersState, PhysicalKey};
use winit::window::{CursorIcon, Theme, Window, WindowId};

#[cfg(all(feature = "painter-cpu", not(feature = "painter-gpu")))]
type Screen = cpu_screen::Screen;
#[cfg(feature = "painter-gpu")]
type Screen = gpu_screen::Screen;

#[cfg(all(feature = "painter-cpu", not(feature = "painter-gpu")))]
mod cpu_screen {
    use super::*;
    use crate::paint::Masks;
    pub struct Screen {
        surface: softbuffer::Surface<Arc<Window>, Arc<Window>>,
        masks: Masks,
        /// The size of the last frame, and when all of it was sent to the window.
        last: ((NonZeroU32, NonZeroU32), Instant),
        /// How much of the window the last frame drew: left, top, right, bottom. None is everything.
        pub part: Option<[i32; 4]>,
        /// How long the system took to put it on the screen, for `RECUR_TRACE`.
        pub showing: Duration,
    }
    /// While only a part of the window changes, the rest is sent along this often. The system may have
    /// lost some of it, and its request to draw that again can fall together with one of our own.
    const WHOLE: Duration = Duration::from_millis(500);
    impl Screen {
        pub fn new(w: Arc<Window>) -> Result<Screen, String> {
            let c = softbuffer::Context::new(w.clone()).map_err(|e| e.to_string())?;
            Ok(Screen { surface: softbuffer::Surface::new(&c, w).map_err(|e| e.to_string())?, masks: Masks::default(), last: ((NonZeroU32::MIN, NonZeroU32::MIN), Instant::now()), part: None, showing: Duration::ZERO })
        }
        pub fn draw(&mut self, s: &mut Session, scale: f32, size: (NonZeroU32, NonZeroU32)) -> Result<bool, String> {
            self.surface.resize(size.0, size.1).map_err(|e| e.to_string())?;
            let mut b = self.surface.buffer_mut().map_err(|e| e.to_string())?;
            let pixels = (size.0.get(), size.1.get());
            self.part = None;
            if b.age() == 1 && self.last.0 == size {
                // The buffer still holds the last frame, so only what is new has to be drawn.
                self.part = s.draw_new(&mut b, pixels, scale, &mut self.masks);
            } else {
                s.draw_cpu(&mut b, pixels, scale, &mut self.masks);
            }
            let drawn = Instant::now();
            match self.part.filter(|_| self.last.1.elapsed() < WHOLE) {
                Some([l, t, r, u]) => {
                    if let (Some(width), Some(height)) = (NonZeroU32::new((r - l).max(0) as u32), NonZeroU32::new((u - t).max(0) as u32)) {
                        b.present_with_damage(&[softbuffer::Rect { x: l as u32, y: t as u32, width, height }]).map_err(|e| e.to_string())?;
                    }
                }
                None => {
                    self.last = (size, Instant::now());
                    b.present().map_err(|e| e.to_string())?;
                }
            }
            self.showing = drawn.elapsed();
            Ok(true)
        }
    }
}
#[cfg(feature = "painter-gpu")]
mod gpu_screen {
    use super::*;
    pub struct Screen(crate::paint::gpu::Gpu);
    impl Screen {
        pub fn new(w: Arc<Window>) -> Result<Screen, String> {
            crate::paint::gpu::Gpu::new(w).map(Screen)
        }
        pub fn draw(&mut self, s: &mut Session, scale: f32, size: (NonZeroU32, NonZeroU32)) -> Result<bool, String> {
            Ok(self.0.draw(&mut s.ui, scale, (size.0.get(), size.1.get())))
        }
    }
}

/// What other threads tell the window.
pub enum Note {
    PictureReady,
    /// A native command has something to say.
    Native,
    /// Text that no key on the keyboard stands for.
    #[cfg(windows)]
    Typed(String),
    #[cfg(feature = "screen-reader")]
    Reader(accesskit_winit::Event),
    /// `recur dev` has something to change.
    #[cfg(feature = "live")]
    Live(Change),
}

/// What `recur dev` does to a running window, on the window's own thread.
#[cfg(feature = "live")]
pub type Change = Box<dyn FnOnce(&mut Live) + Send>;
#[cfg(feature = "live")]
pub struct Live<'a> {
    pub session: &'a mut Session,
    /// Set to start this app over in the same window.
    pub restart: Option<&'static App>,
    pub title: Option<String>,
    /// Runs once the next frame is on screen.
    pub shown: Option<Box<dyn FnOnce()>>,
}
/// Where `recur dev` sends its changes.
#[cfg(feature = "live")]
#[derive(Clone)]
pub struct Door(EventLoopProxy<Note>);
#[cfg(feature = "live")]
impl Door {
    /// Returns whether the window is still there.
    pub fn send(&self, f: Change) -> bool {
        self.0.send_event(Note::Live(f)).is_ok()
    }
}
#[cfg(feature = "screen-reader")]
impl From<accesskit_winit::Event> for Note {
    fn from(e: accesskit_winit::Event) -> Note {
        Note::Reader(e)
    }
}

/// The system's clipboard, opened when it is first used.
#[derive(Default)]
struct SystemClipboard(Option<arboard::Clipboard>);
impl SystemClipboard {
    fn open(&mut self) -> Option<&mut arboard::Clipboard> {
        if self.0.is_none() {
            self.0 = arboard::Clipboard::new().map_err(|e| eprintln!("recur: cannot open the clipboard: {e}")).ok();
        }
        self.0.as_mut()
    }
}
impl Clipboard for SystemClipboard {
    fn get(&mut self) -> Option<String> {
        self.open()?.get_text().ok()
    }
    fn set(&mut self, text: &str) {
        if let Some(Err(e)) = self.open().map(|c| c.set_text(text)) {
            eprintln!("recur: cannot copy: {e}");
        }
    }
}

/// Pictures are unpacked for a new size once the window has kept its size this long.
const STILL: Duration = Duration::from_millis(150);
/// Answers of native commands are looked at no more often than this, so that a command that talks all
/// the time cannot keep the window from drawing and listening.
const APART: Duration = Duration::from_millis(8);
/// How long the first picture may wait for files the app reads at the start, so that it does not
/// flash an empty page.
const FIRST: u64 = 60;
/// How long a closing window waits for saves before it goes away.
const SAVING: Duration = Duration::from_secs(5);
/// Nobody can have read that a save failed if they closed the window sooner than this.
const UNSEEN: Duration = Duration::from_millis(1500);

struct Running {
    window: Arc<Window>,
    screen: Screen,
    session: Session,
    #[cfg(feature = "screen-reader")]
    reader: accesskit_winit::Adapter,
    scale: f32,
    cursor: Cursor,
    keys: ModifiersState,
    /// Where the input method was last told the caret is. None while no field is in use.
    typing: Option<crate::dom::Rect>,
    still_at: Option<Instant>,
    /// When to look for answers of native commands, and when that last happened.
    native_at: Option<Instant>,
    native_last: Instant,
    /// Set while the window waits for saves before closing: until when, and how many had failed before.
    closing: Option<(Instant, u64)>,
    /// A save failed while closing, and the person can see it. The next try closes for good.
    warned: bool,
    /// How many saves have failed, and when that was last seen to go up.
    failed: (u64, Option<Instant>),
    /// Everything has ended; only the event loop still has to notice.
    over: bool,
    shown: bool,
    /// What the app chose with `setTheme`, as far as the window knows.
    theme: Option<bool>,
    /// Of the inside of the window, in pixels, as it was last told.
    size: winit::dpi::PhysicalSize<u32>,
    #[cfg(not(windows))]
    bar: Bar,
    #[cfg(windows)]
    own_bar: bool,
    #[cfg(feature = "live")]
    told: Option<Box<dyn FnOnce()>>,
}
/// Where the mouse is on a title bar of the app's own.
#[cfg(not(windows))]
#[derive(Default)]
struct Bar {
    at: (f32, f32),
    #[cfg(not(target_os = "macos"))]
    edge: Option<winit::window::ResizeDirection>,
    /// Where the button went down, until the mouse moves or it goes up.
    held: Option<(f32, f32)>,
    last: Option<Instant>,
}
#[cfg(not(windows))]
const TWICE: Duration = Duration::from_millis(400);

/// Ends the program. On Windows the loop waits once more before it looks whether it should end, and for a
/// window that is not in front nothing would wake it: the window is gone and the program stays.
fn leave(el: &ActiveEventLoop) {
    el.exit();
    el.set_control_flow(ControlFlow::Poll);
}

struct Shell {
    app: &'static App,
    started: Instant,
    proxy: EventLoopProxy<Note>,
    run: Option<Running>,
    error: Option<String>,
}

impl Shell {
    fn open(&mut self, el: &ActiveEventLoop) -> Result<Running, String> {
        #[allow(unused_mut)]
        let mut attrs = Window::default_attributes()
            .with_title(self.app.title)
            .with_inner_size(LogicalSize::new(self.app.width, self.app.height))
            // Shown once everything is ready, so there is no white flash, and because screen readers
            // have to be connected before.
            .with_visible(false)
            // On Windows and macOS the native frame stays so resize, shadows and rounded corners keep working.
            .with_decorations(!self.app.own_bar || cfg!(any(windows, target_os = "macos")));
        #[cfg(target_os = "macos")]
        if self.app.own_bar {
            use winit::platform::macos::WindowAttributesExtMacOS;
            attrs = attrs
                .with_titlebar_transparent(true)
                .with_title_hidden(true)
                .with_titlebar_buttons_hidden(true)
                .with_fullsize_content_view(true);
        }
        let window = Arc::new(el.create_window(attrs).map_err(|e| e.to_string())?);
        #[cfg(feature = "screen-reader")]
        let reader = accesskit_winit::Adapter::with_event_loop_proxy(el, &window, self.proxy.clone());
        #[cfg(windows)]
        if self.app.own_bar && !handle(&window).is_some_and(crate::bar::system::take_over) {
            eprintln!("recur: cannot take over the title bar; the system's own stays");
        }
        let scale = window.scale_factor() as f32;
        let size = window.inner_size();
        // The picture that `recur build` put into the program. Without one, Windows shows its own.
        #[cfg(windows)]
        {
            use winit::platform::windows::{IconExtWindows, WindowExtWindows};
            let icon = |n: f32| winit::window::Icon::from_resource(1, Some(winit::dpi::PhysicalSize::new((n * scale) as u32, (n * scale) as u32))).ok();
            window.set_window_icon(icon(16.0));
            window.set_taskbar_icon(icon(32.0));
        }
        let session = self.session(&window, (size.width as f32 / scale, size.height as f32 / scale));
        let screen = Screen::new(window.clone())?;
        let mut r = Running {
            window, screen, session, scale, cursor: Cursor::Default, keys: ModifiersState::empty(), typing: None, still_at: None, native_at: None, native_last: self.started, closing: None, warned: false, failed: (0, None), over: false, shown: false, theme: None, size,
            #[cfg(not(windows))]
            bar: Bar::default(),
            #[cfg(windows)]
            own_bar: self.app.own_bar,
            #[cfg(feature = "live")]
            told: None,
            #[cfg(feature = "screen-reader")]
            reader,
        };
        // Hidden windows get no redraw events on Windows, so draw the first frame by hand.
        if cfg!(windows) {
            r.frame(self.started, self.app)?;
        }
        r.window.set_visible(true);
        r.window.request_redraw();
        Ok(r)
    }
    /// The app itself, connected to its window.
    #[cfg_attr(not(windows), allow(unused_variables))]
    fn session(&self, window: &Window, size: (f32, f32)) -> Session {
        let mut session = Session::new(self.app, size);
        session.clipboard = Box::new(SystemClipboard::default());
        #[cfg(windows)]
        {
            if let Some(h) = handle(window) {
                session.set_owner(h);
            }
        }
        // Until the window says that it has the keyboard.
        session.set_active(false);
        let proxy = self.proxy.clone();
        session.engine().set_wake(move || {
            let _ = proxy.send_event(Note::Native);
        });
        session.wait_files(FIRST);
        let proxy = self.proxy.clone();
        session.ui.images.wake = Some(Box::new(move || {
            let _ = proxy.send_event(Note::PictureReady);
        }));
        session.set_calm(wants_calm());
        if self.app.sheet.minds_dark() {
            session.set_dark(wants_dark(window));
        }
        session
    }
    fn now(&self) -> f64 {
        self.started.elapsed().as_secs_f64() * 1e3
    }
}

#[cfg(feature = "live")]
impl Shell {
    fn change(&mut self, f: Change) {
        let now = self.now();
        let Some(r) = &mut self.run else { return };
        r.session.tick(now);
        let mut l = Live { session: &mut r.session, restart: None, title: None, shown: None };
        f(&mut l);
        let (restart, title, shown) = (l.restart, l.title, l.shown);
        if let Some(t) = title {
            r.window.set_title(&t);
        }
        r.told = shown.or(r.told.take());
        if let Some(app) = restart {
            // Lets go of its files first, so that the next one can have them.
            r.session.close();
            let (size, scale) = (r.window.inner_size(), r.scale);
            let again = |app| Session::new(app, (size.width as f32 / scale, size.height as f32 / scale));
            // The old one has to be gone before the new one starts.
            static NOTHING: App = App {
                title: "", width: 1.0, height: 1.0, sheet: &crate::style::Sheet { rules: &[], class_names: &[], outer_states: 0, has_structural: false, media: &[], scheme: 0 }, fonts: &[], images: &[], drawings: &[],
                image_memory: 0, root: |_| {}, id: "", permissions: &[], file_limit: 0, network_limit: 0, encrypt_files: false, own_bar: false, update: None,
            };
            r.session = again(&NOTHING);
            if (app.width, app.height) != (self.app.width, self.app.height) {
                let _ = r.window.request_inner_size(LogicalSize::new(app.width, app.height));
            }
            let window = r.window.clone();
            self.app = app;
            let started = self.started;
            let mut s = self.session(&window, (size.width as f32 / scale, size.height as f32 / scale));
            s.tick(started.elapsed().as_secs_f64() * 1e3);
            s.set_active(window.has_focus());
            let r = self.run.as_mut().unwrap();
            r.session = s;
            (r.typing, r.warned, r.closing, r.failed) = (None, false, None, (0, None));
        }
        self.run.as_ref().unwrap().window.request_redraw();
    }
}

impl ApplicationHandler<Note> for Shell {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.run.is_none() {
            match self.open(el) {
                Ok(r) => self.run = Some(r),
                Err(e) => {
                    self.error = Some(e);
                    leave(el);
                }
            }
        }
    }

    fn user_event(&mut self, _: &ActiveEventLoop, n: Note) {
        let Some(r) = &mut self.run else { return };
        match n {
            Note::PictureReady => r.window.request_redraw(),
            // Dealt with in `about_to_wait`.
            Note::Native => r.native_at = Some((r.native_last + APART).max(Instant::now())),
            #[cfg(windows)]
            Note::Typed(t) => {
                r.session.tick(self.started.elapsed().as_secs_f64() * 1e3);
                r.session.type_text(&t);
            }
            #[cfg(feature = "live")]
            Note::Live(f) => self.change(f),
            #[cfg(feature = "screen-reader")]
            Note::Reader(e) => match e.window_event {
                accesskit_winit::WindowEvent::InitialTreeRequested => r.tell_reader(self.app),
                accesskit_winit::WindowEvent::ActionRequested(a) => crate::access::act(&mut r.session, &a),
                accesskit_winit::WindowEvent::AccessibilityDeactivated => {}
            },
        }
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        let now = self.now();
        let Some(r) = &mut self.run else { return };
        #[cfg(feature = "screen-reader")]
        r.reader.process_event(&r.window, &e);
        let k = r.scale;
        if e == WindowEvent::RedrawRequested {
            if let Err(e) = r.frame(self.started, self.app) {
                self.error = Some(e);
                leave(el);
            }
            return;
        }
        r.session.tick(now);
        #[cfg(not(windows))]
        if self.app.own_bar && r.on_bar(&e) {
            return;
        }
        match e {
            WindowEvent::CloseRequested => r.close(el),
            WindowEvent::Resized(s) if s.width > 0 && s.height > 0 => {
                r.session.set_asleep(false);
                r.session.set_window(r.window.is_maximized(), r.window.has_focus());
                r.resized();
            }
            // Windows says it like this when the window goes down to the taskbar.
            WindowEvent::Resized(_) => r.session.set_asleep(true),
            WindowEvent::Occluded(on) => r.session.set_asleep(on),
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                r.scale = scale_factor as f32;
                r.resized();
            }
            WindowEvent::ThemeChanged(_) if r.theme.is_none() => {
                r.session.set_dark(wants_dark(&r.window));
            }
            WindowEvent::Focused(on) => {
                // Not every system says when this changes, so look when somebody comes back from the settings.
                if on && r.shown && self.app.sheet.minds_dark() {
                    r.session.set_dark(wants_dark(&r.window));
                }
                r.session.set_active(on);
                r.session.set_window(r.window.is_maximized(), on);
                if !on {
                    r.keys = ModifiersState::empty();
                    r.session.set_modifiers(false, false, false, false);
                }
            }
            WindowEvent::CursorMoved { position: p, .. } => r.session.pointer_moved(p.x as f32 / k, p.y as f32 / k),
            WindowEvent::CursorLeft { .. } => r.session.pointer_left(),
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => match state {
                ElementState::Pressed => r.session.pointer_down_with(r.keys.shift_key()),
                ElementState::Released => r.session.pointer_up(),
            },
            WindowEvent::MouseInput { state, button: MouseButton::Middle, .. } => match state {
                ElementState::Pressed => r.session.pointer_button_down(1),
                ElementState::Released => r.session.pointer_button_up(1),
            },
            // Menus come when the button goes up on Windows, and when it goes down elsewhere.
            WindowEvent::MouseInput { state, button: MouseButton::Right, .. } => {
                match state {
                    ElementState::Pressed => r.session.pointer_button_down(2),
                    ElementState::Released => r.session.pointer_button_up(2),
                }
                if (state == ElementState::Released) == cfg!(windows) {
                    r.session.context_menu();
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let (x, y) = match delta {
                    MouseScrollDelta::LineDelta(x, y) => (-x * 80.0, -y * 80.0),
                    MouseScrollDelta::PixelDelta(p) => (-p.x as f32 / k, -p.y as f32 / k),
                };
                // Like in browsers, Shift turns the wheel sideways.
                if r.keys.shift_key() && x == 0.0 { r.session.wheel(y, 0.0) } else { r.session.wheel(x, y) }
            }
            WindowEvent::ModifiersChanged(m) => {
                r.keys = m.state();
                r.session.set_modifiers(r.keys.shift_key(), r.keys.control_key(), r.keys.alt_key(), r.keys.super_key());
            }
            // Made-up presses arrive for keys that were already down when the window got the keyboard.
            WindowEvent::KeyboardInput { event, is_synthetic, .. } => match event.state {
                ElementState::Pressed if is_synthetic => {}
                #[cfg(feature = "live")]
                ElementState::Pressed
                    if (r.keys.control_key() || (cfg!(target_os = "macos") && r.keys.super_key()))
                        && r.keys.shift_key()
                        && event.physical_key == PhysicalKey::Code(KeyCode::KeyR) =>
                {
                    let app = self.app;
                    self.change(Box::new(move |l| l.restart = Some(app)));
                }
                ElementState::Pressed => r.session.key_down(&press(&event, r.keys)),
                ElementState::Released => r.session.key_up_press(&press(&event, r.keys)),
            },
            WindowEvent::Ime(Ime::Preedit(text, at)) => r.session.compose(&text, at.map(|a| a.1)),
            WindowEvent::Ime(Ime::Commit(text)) => r.session.type_text(&text),
            WindowEvent::Ime(Ime::Disabled) => r.session.compose("", None),
            _ => {}
        }
    }

    /// After every batch of events: run what is due, show what changed, then sleep until the next timer.
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        if el.exiting() {
            return;
        }
        let now = self.now();
        let Some(r) = &mut self.run else { return };
        r.session.tick(now);
        if r.native_at.is_some_and(|t| t <= Instant::now()) {
            let more = r.session.poll_native();
            r.native_last = Instant::now();
            r.native_at = more.then_some(r.native_last + APART);
            let failed = r.session.engine().saving().1;
            if failed > r.failed.0 {
                r.failed = (failed, Some(r.native_last));
            }
        }
        r.do_asks(el);
        if r.may_close() {
            return r.finish(el);
        }
        r.follow();
        if r.moves_only() {
            // Straight to the window. By way of the system, every picture costs a second round of the loop.
            if let Err(e) = r.draw(self.started, self.app, r.size) {
                self.error = Some(e);
                return leave(el);
            }
        }
        let mut next = r.session.next_tick().map(|t| self.started + Duration::from_secs_f64((t / 1e3).clamp(0.0, 1e9)));
        for t in [r.native_at, r.closing.map(|c| c.0)].into_iter().flatten() {
            next = Some(next.map_or(t, |n| n.min(t)));
        }
        if let Some(t) = r.still_at {
            if t <= Instant::now() {
                r.still_at = None;
                r.session.ui.images.moving = false;
                r.window.request_redraw();
            } else {
                next = Some(next.map_or(t, |n| n.min(t)));
            }
        }
        el.set_control_flow(next.map_or(ControlFlow::Wait, ControlFlow::WaitUntil));
    }
}

impl Running {
    /// Somebody wants the window gone, by whichever button. Saves that are under way come first.
    fn close(&mut self, el: &ActiveEventLoop) {
        match self.closing {
            _ if self.warned => self.finish(el),
            None if self.failed.1.is_some_and(|t| t.elapsed() < UNSEEN) => self.warned = true,
            None => self.closing = Some((Instant::now() + SAVING, self.session.engine().saving().1)),
            Some(_) => {}
        }
    }
    /// What the app asked of its window.
    fn do_asks(&mut self, el: &ActiveEventLoop) {
        for a in self.session.take_asks() {
            match a {
                Ask::Minimize => self.window.set_minimized(true),
                Ask::Maximize => self.window.set_maximized(!self.window.is_maximized()),
                Ask::Close => self.close(el),
            }
        }
    }
    /// The mouse on a title bar that the app draws, where the system leaves all of it to the program.
    /// Returns whether the page has nothing to do with it.
    #[cfg(not(windows))]
    fn on_bar(&mut self, e: &WindowEvent) -> bool {
        #[cfg(not(target_os = "macos"))]
        let page = self.session.ui.viewport;
        #[cfg(not(target_os = "macos"))]
        let edge = |r: &Self, (x, y): (f32, f32)| if r.window.is_maximized() || r.window.fullscreen().is_some() { None } else { direction(bar::edge(x, y, page, EDGE)) };
        match e {
            WindowEvent::CursorMoved { position: p, .. } => {
                self.bar.at = (p.x as f32 / self.scale, p.y as f32 / self.scale);
                if let Some(from) = self.bar.held {
                    if (from.0 - self.bar.at.0).abs().max((from.1 - self.bar.at.1).abs()) > 3.0 {
                        self.bar.held = None;
                        let _ = self.window.drag_window();
                    }
                    return true;
                }
                #[cfg(not(target_os = "macos"))]
                {
                    let over = edge(self, self.bar.at);
                    if over != self.bar.edge {
                        self.bar.edge = over;
                        match over {
                            Some(d) => self.window.set_cursor(CursorIcon::from(d)),
                            // `follow` puts the page's own back.
                            None => self.cursor = Cursor::Auto,
                        }
                        self.session.pointer_left();
                    }
                    return over.is_some();
                }
                #[cfg(target_os = "macos")]
                false
            }
            WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Left, .. } => {
                #[cfg(not(target_os = "macos"))]
                if let Some(d) = self.bar.edge {
                    let _ = self.window.drag_resize_window(d);
                    return true;
                }
                if bar::at(&self.session.places(), self.bar.at.0, self.bar.at.1) != bar::Place::Drag {
                    return false;
                }
                let again = self.bar.last.is_some_and(|t| t.elapsed() < TWICE);
                self.bar.last = (!again).then(Instant::now);
                if again {
                    self.window.set_maximized(!self.window.is_maximized());
                } else {
                    self.bar.held = Some(self.bar.at);
                }
                true
            }
            WindowEvent::MouseInput { state: ElementState::Released, button: MouseButton::Left, .. } => self.bar.held.take().is_some(),
            #[cfg(not(target_os = "macos"))]
            WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Right, .. } if bar::at(&self.session.places(), self.bar.at.0, self.bar.at.1) == bar::Place::Drag => {
                self.window.show_window_menu(LogicalPosition::new(self.bar.at.0, self.bar.at.1));
                true
            }
            _ => false,
        }
    }
    /// Whether a window that was asked to close can go. If a save failed on the way, it stays, so that
    /// the person sees what the app says about it.
    fn may_close(&mut self) -> bool {
        let Some((until, failed)) = self.closing else { return false };
        let (saving, now) = self.session.engine().saving();
        if now > failed {
            // The app has to hear of it first.
            self.session.wait_native(100);
            self.closing = None;
            self.warned = true;
            return false;
        }
        !saving || until <= Instant::now()
    }
    fn finish(&mut self, el: &ActiveEventLoop) {
        if std::mem::replace(&mut self.over, true) {
            return;
        }
        self.window.set_visible(false);
        let left = self.session.close();
        if crate::tracing() {
            eprintln!("recur: closed, left behind: {left:?}");
        }
        leave(el);
    }

    fn resized(&mut self) {
        let s = self.window.inner_size();
        self.size = s;
        let size = (s.width as f32 / self.scale, s.height as f32 / self.scale);
        if self.shown && !self.session.ui.images.is_empty() && size != self.session.ui.viewport {
            self.session.ui.images.moving = true;
            self.still_at = Some(Instant::now() + STILL);
        }
        self.session.resize(size);
        self.window.request_redraw();
    }

    /// Brings the pointer's shape, the input method and the picture on screen in line with the app.
    fn follow(&mut self) {
        let theme = self.session.theme();
        if std::mem::replace(&mut self.theme, theme) != theme {
            // The title bar goes along.
            self.window.set_theme(theme.map(|d| if d { Theme::Dark } else { Theme::Light }));
            if theme.is_none() && self.session.ui.sheet.minds_dark() {
                self.session.set_dark(wants_dark(&self.window));
            }
        }
        let c = self.session.cursor();
        if c != self.cursor {
            self.cursor = c;
            self.window.set_cursor(match c {
                Cursor::Default | Cursor::Auto => CursorIcon::Default,
                Cursor::Grab => CursorIcon::Grab,
                Cursor::Grabbing => CursorIcon::Grabbing,
                Cursor::ColResize => CursorIcon::ColResize,
                Cursor::RowResize => CursorIcon::RowResize,
                Cursor::Pointer => CursorIcon::Pointer,
                Cursor::Text => CursorIcon::Text,
                Cursor::Move => CursorIcon::Move,
                Cursor::NotAllowed => CursorIcon::NotAllowed,
            });
        }
        if self.session.wants_paint() {
            let at = self.session.typing_at();
            if at != self.typing {
                if at.is_some() != self.typing.is_some() {
                    self.window.set_ime_allowed(at.is_some());
                }
                if let Some(a) = at {
                    self.window.set_ime_cursor_area(LogicalPosition::new(a.x, a.y), LogicalSize::new(a.w, a.h));
                }
                self.typing = at;
            }
            if !self.moves_only() {
                self.window.request_redraw();
            }
        }
    }
    /// Whether all that is new is the next step of something that moves.
    fn moves_only(&self) -> bool {
        self.shown && !self.over && self.session.moves_only()
    }

    #[cfg(feature = "screen-reader")]
    fn tell_reader(&mut self, app: &App) {
        let (s, scale) = (&mut self.session, self.scale);
        self.reader.update_if_active(|| crate::access::tree(s, app.title, scale));
    }

    fn frame(&mut self, started: Instant, app: &App) -> Result<(), String> {
        self.size = self.window.inner_size();
        self.draw(started, app, self.size)
    }
    fn draw(&mut self, started: Instant, _app: &App, s: winit::dpi::PhysicalSize<u32>) -> Result<(), String> {
        let (Some(w), Some(h)) = (NonZeroU32::new(s.width), NonZeroU32::new(s.height)) else { return Ok(()) };
        let t = Instant::now();
        if self.screen.draw(&mut self.session, self.scale, (w, h))? {
            #[cfg(windows)]
            if self.own_bar && !self.session.moves_only() {
                crate::bar::system::tell(self.session.places(), self.scale);
            }
            if self.session.painted() {
                #[cfg(feature = "screen-reader")]
                self.tell_reader(_app);
            }
            #[cfg(feature = "live")]
            if let Some(f) = self.told.take() {
                f();
            }
        } else {
            self.window.request_redraw();
        }
        if crate::tracing() {
            #[cfg(all(feature = "painter-cpu", not(feature = "painter-gpu")))]
            let (part, showing) = (self.screen.part.map_or(String::new(), |p| format!(" (only {}x{})", p[2] - p[0], p[3] - p[1])), format!(" ({:.2} to show)", self.screen.showing.as_secs_f64() * 1e3));
            #[cfg(feature = "painter-gpu")]
            let (part, showing) = ("", "");
            eprintln!("recur: frame {w}x{h}{part} in {:.2} ms{showing}, pictures {} bytes", t.elapsed().as_secs_f64() * 1e3, self.session.image_bytes());
        }
        if !self.shown {
            self.shown = true;
            if crate::tracing() {
                eprintln!("recur: first frame after {:.1} ms, {} nodes", started.elapsed().as_secs_f64() * 1e3, self.session.node_count());
            }
        }
        Ok(())
    }
}

/// The number Windows knows the window by.
#[cfg(windows)]
fn handle(window: &Window) -> Option<isize> {
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match window.window_handle().map(|h| h.as_raw()) { Ok(RawWindowHandle::Win32(h)) => Some(h.hwnd.get()), _ => None }
}

/// The system's names for what the pointer does on the edges of a window.
#[cfg(all(not(windows), not(target_os = "macos")))]
fn direction(e: (i8, i8)) -> Option<winit::window::ResizeDirection> {
    use winit::window::ResizeDirection::*;
    Some(match e { (0, -1) => North, (0, 1) => South, (1, 0) => East, (-1, 0) => West, (1, -1) => NorthEast, (-1, -1) => NorthWest, (1, 1) => SouthEast, (-1, 1) => SouthWest, _ => return None })
}
/// How wide the edge is that changes the size of a window whose frame is gone.
#[cfg(all(not(windows), not(target_os = "macos")))]
const EDGE: f32 = 5.0;

/// Whether the system is set to dark colours.
#[cfg(windows)]
fn wants_dark(_: &Window) -> bool {
    #[link(name = "advapi32")]
    extern "system" {
        fn RegGetValueW(key: isize, path: *const u16, name: *const u16, flags: u32, kind: *mut u32, data: *mut u32, size: *mut u32) -> i32;
    }
    let wide = |t: &str| t.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (path, name) = (wide("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"), wide("AppsUseLightTheme"));
    let (mut light, mut size) = (1u32, 4u32);
    // SAFETY: both texts end in 0, and there is one number to write to. Without the setting it stays light.
    let r = unsafe { RegGetValueW(0x8000_0001u32 as i32 as isize, path.as_ptr(), name.as_ptr(), 0x10, std::ptr::null_mut(), &mut light, &mut size) };
    r == 0 && light == 0
}
#[cfg(not(windows))]
fn wants_dark(window: &Window) -> bool {
    match window.theme() {
        Some(t) => t == Theme::Dark,
        #[cfg(target_os = "linux")]
        None => {
            // `'prefer-dark'` in GNOME and those that follow it.
            let mut c = std::process::Command::new("gsettings");
            c.args(["get", "org.gnome.desktop.interface", "color-scheme"]).stderr(std::process::Stdio::null());
            c.output().is_ok_and(|o| String::from_utf8_lossy(&o.stdout).contains("dark"))
        }
        #[cfg(target_os = "macos")]
        None => {
            let mut c = std::process::Command::new("defaults");
            c.args(["read", "-g", "AppleInterfaceStyle"]).stderr(std::process::Stdio::null());
            c.output().is_ok_and(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).contains("Dark"))
        }
        #[cfg(all(not(target_os = "linux"), not(target_os = "macos")))]
        None => false,
    }
}

/// Whether the person switched off moving things in the settings of the system.
fn wants_calm() -> bool {
    #[cfg(windows)]
    {
        #[link(name = "user32")]
        extern "system" {
            fn SystemParametersInfoW(what: u32, n: u32, out: *mut std::ffi::c_void, flags: u32) -> i32;
        }
        const GET_CLIENT_AREA_ANIMATION: u32 = 0x1042;
        let mut on = 1i32;
        // SAFETY: this setting writes one BOOL to the place it is given.
        let ok = unsafe { SystemParametersInfoW(GET_CLIENT_AREA_ANIMATION, 0, &mut on as *mut i32 as *mut _, 0) };
        return ok != 0 && on == 0;
    }
    #[cfg(target_os = "macos")]
    {
        let mut c = std::process::Command::new("defaults");
        c.args(["read", "com.apple.universalaccess", "reduceMotion"]).stderr(std::process::Stdio::null());
        return c.output().is_ok_and(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).trim() == "1");
    }
    #[cfg(all(not(windows), not(target_os = "macos")))]
    false
}

/// The name browsers give a key.
fn key_name(k: &Key) -> String {
    match k {
        Key::Named(winit::keyboard::NamedKey::Space) => " ".into(),
        // The other names come from the same standard browsers follow.
        Key::Named(n) => format!("{n:?}"),
        Key::Character(c) => c.to_string(),
        Key::Dead(_) => "Dead".into(),
        Key::Unidentified(_) => "Unidentified".into(),
    }
}

fn press(e: &KeyEvent, m: ModifiersState) -> Press {
    // KeyCode::KeyA and so on: where the key sits, whatever language the keyboard is set to.
    let letter = match e.physical_key {
        PhysicalKey::Code(c) if (KeyCode::KeyA..=KeyCode::KeyZ).contains(&c) => format!("{c:?}").chars().nth(3).map(|c| c.to_ascii_lowercase()),
        _ => None,
    };
    Press {
        key: key_name(&e.logical_key),
        text: e.text.as_ref().map(|t| t.to_string()),
        letter,
        shift: m.shift_key(),
        ctrl: m.control_key(),
        alt: m.alt_key(),
        meta: m.super_key(),
        repeat: e.repeat,
    }
}

/// The touch keyboard, the emoji panel and programs that type for you send letters without a key
/// (`VK_PACKET`). winit takes their codes for places on the keyboard, so that some Thai letters turn
/// into arrow keys. This picks such letters out before winit sees them.
#[cfg(windows)]
mod packets {
    use super::Note;
    use std::cell::RefCell;
    use std::ffi::c_void;
    use winit::event_loop::EventLoopProxy;

    #[repr(C)]
    struct Message {
        window: *mut c_void,
        kind: u32,
        w: usize,
        l: isize,
        time: u32,
        x: i32,
        y: i32,
    }
    #[link(name = "user32")]
    extern "system" {
        fn TranslateMessage(m: *const Message) -> i32;
        fn PeekMessageW(m: *mut Message, window: *mut c_void, from: u32, to: u32, remove: u32) -> i32;
    }
    const KEY_DOWN: u32 = 0x100;
    const KEY_UP: u32 = 0x101;
    const CHAR: u32 = 0x102;
    const PACKET: usize = 0xe7;

    thread_local! {
        pub static PROXY: RefCell<Option<EventLoopProxy<Note>>> = const { RefCell::new(None) };
        /// The first half of a character that comes in two.
        static HALF: RefCell<Vec<u16>> = const { RefCell::new(Vec::new()) };
    }

    /// Returns whether the message was used up here.
    pub fn take(m: *const c_void) -> bool {
        // SAFETY: winit passes the MSG it has just received, on the thread that owns the window.
        let m = unsafe { &*(m as *const Message) };
        if m.w & 0xffff != PACKET || !matches!(m.kind, KEY_DOWN | KEY_UP) {
            return false;
        }
        if m.kind == KEY_DOWN {
            let mut c = Message { window: std::ptr::null_mut(), kind: 0, w: 0, l: 0, time: 0, x: 0, y: 0 };
            // SAFETY: both calls only read `m` and write `c`, which live through them.
            let mut next = || unsafe { PeekMessageW(&mut c, m.window, CHAR, CHAR, 1) != 0 }.then(|| c.w as u16);
            unsafe { TranslateMessage(m) };
            HALF.with_borrow_mut(|half| {
                while let Some(u) = next() {
                    half.push(u);
                }
                if half.last().is_some_and(|u| (0xd800..0xdc00).contains(u)) {
                    return;
                }
                let text: String = String::from_utf16_lossy(half).chars().filter(|c| !c.is_control()).collect();
                half.clear();
                PROXY.with_borrow(|p| p.as_ref().map(|p| p.send_event(Note::Typed(text)).is_ok()));
            });
        }
        true
    }
}

/// Runs the app until its window closes.
pub fn run(app: &'static App) {
    run_with(app, |_| {})
}
/// Runs an app that can be changed meanwhile, through the door that `ready` gets.
#[cfg(feature = "live")]
pub fn run_live(app: &'static App, ready: impl FnOnce(Door)) {
    run_with(app, |p| ready(Door(p)))
}

fn run_with(app: &'static App, ready: impl FnOnce(EventLoopProxy<Note>)) {
    #[cfg(feature = "pictures")]
    crate::outside::serve();
    let started = Instant::now();
    if app.permissions.iter().any(|p| p.starts_with("dialog:")) {
        recur_native::dialog::serve();
    }
    let go = || {
        let mut b = EventLoop::<Note>::with_user_event();
        #[cfg(windows)]
        winit::platform::windows::EventLoopBuilderExtWindows::with_msg_hook(&mut b, packets::take);
        let el = b.build().map_err(|e| e.to_string())?;
        #[cfg(windows)]
        packets::PROXY.set(Some(el.create_proxy()));
        ready(el.create_proxy());
        let mut shell = Shell { app, started, proxy: el.create_proxy(), run: None, error: None };
        el.run_app(&mut shell).map_err(|e| e.to_string())?;
        shell.error.map_or(Ok(()), Err)
    };
    if let Err(e) = go() {
        eprintln!("recur: cannot run the window: {e}");
        std::process::exit(1);
    }
}
