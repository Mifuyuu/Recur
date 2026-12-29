//! Pictures from outside in the app's own window: which ones it shows, how far each one is, and what the
//! app should hear about them. Fetching and checking is done by `recur-native`, unpacking by a program of
//! its own. Only apps that can show such pictures are built with this.
use crate::app::Session;
use crate::dom::Ui;
use crate::images::Pixmap;
use crate::native::{Done, Fail, JobRef};
use crate::store::Store;
use crate::Str;
use recur_native::pictures::{Found, Kind, OWN, PICKED};
use recur_native::{apart, Answer, Failure, Opener};
use std::rc::Rc;
use std::time::{Duration, Instant};

/// Numbers from here on stand for these pictures; the ones below for those built into the app.
pub(crate) const FIRST: u16 = 0x8000;
/// Pictures from the web that are fetched at the same time. Leaves room for the app's own requests.
const AT_ONCE: usize = 3;
/// With more than this, look which ones are no longer shown anywhere.
const MANY: usize = 64;
/// An element that comes to show a picture that failed this long ago asks for it once more.
const AGAIN: Duration = Duration::from_secs(3);

/// What an `<img>` does when its picture is there, or will not come.
#[derive(Default)]
pub(crate) struct Heard {
    pub done: Option<Rc<dyn Fn(&mut Store)>>,
    pub failed: Option<Rc<dyn Fn(&mut Store, Failure)>>,
    /// Its `src` names no picture at all.
    pub missing: Option<Str>,
}

enum State {
    New,
    Asked,
    Ready(Found),
    Failed(Failure, Instant),
}

struct Entry {
    src: Str,
    state: State,
    /// As shown. Stays known when the file has to be fetched once more.
    size: Option<(u32, u32)>,
}

#[derive(Default)]
pub(crate) struct Outside {
    list: Vec<Option<Entry>>,
    asked: usize,
    pub opener: Option<Opener>,
    /// There is something new to ask for.
    new: bool,
    /// Look again for pictures that nobody shows, from this many on.
    clean_at: usize,
    /// Elements that should hear something: node, its serial number, and what went wrong if it did.
    news: Vec<(u32, u32, Option<Failure>)>,
}

pub(crate) fn is_outside(src: &str) -> bool {
    src.starts_with("https://") || src.starts_with("http://") || src.starts_with(PICKED) || src.starts_with(OWN)
}

/// What is needed to unpack one, on any thread.
pub(crate) struct Order {
    opener: Opener,
    found: Found,
}
pub(crate) enum Trouble {
    Broken,
    /// The file is no longer kept. It can be fetched again.
    Gone,
}
impl Order {
    pub fn unpack(&self, to: (u32, u32)) -> Result<Pixmap, Trouble> {
        let f = self.opener.open(self.found.id).map_err(|f| if f.code == "no_file" { Trouble::Gone } else { Trouble::Broken })?;
        let l = self.found.look;
        let (px, opaque) = apart::unpack(f, apart::Work { from: (l.width, l.height), turn: l.turn, to }).ok_or(Trouble::Broken)?;
        Ok(Pixmap { w: to.0, h: to.1, px, opaque })
    }
}

impl Outside {
    fn at(&self, i: u16) -> Option<&Entry> {
        self.list.get((i - FIRST) as usize)?.as_ref()
    }
    fn at_mut(&mut self, i: u16) -> Option<&mut Entry> {
        self.list.get_mut((i - FIRST) as usize)?.as_mut()
    }
    pub fn len(&self) -> usize {
        self.list.iter().flatten().count()
    }
    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }
    /// The number of a picture. `before`: what the element showed until now. If that was another
    /// one, a picture that failed gets another chance.
    pub fn find(&mut self, src: &Str, before: Option<u16>) -> Option<u16> {
        if let Some(i) = self.list.iter().position(|e| e.as_ref().is_some_and(|e| e.src == *src)) {
            let e = self.list[i].as_mut().unwrap();
            if before != Some(FIRST + i as u16) && matches!(&e.state, State::Failed(_, t) if t.elapsed() > AGAIN) {
                e.state = State::New;
                self.new = true;
            }
            return Some(FIRST + i as u16);
        }
        let i = self.list.iter().position(Option::is_none).unwrap_or(self.list.len());
        if i >= FIRST as usize - 1 {
            return None;
        }
        if i == self.list.len() {
            self.list.push(None);
        }
        self.list[i] = Some(Entry { src: src.clone(), state: State::New, size: None });
        self.new = true;
        Some(FIRST + i as u16)
    }
    pub fn size(&self, i: u16) -> Option<(u32, u32)> {
        self.at(i)?.size
    }
    /// What has to be done to get its pixels, if its file is there.
    pub fn order(&self, i: u16) -> Option<Order> {
        match (&self.at(i)?.state, &self.opener) {
            (State::Ready(found), Some(o)) => Some(Order { opener: o.clone(), found: *found }),
            _ => None,
        }
    }
    /// Unpacking did not work.
    pub fn failed(&mut self, i: u16, t: Trouble) {
        if let (Trouble::Broken, Some(o)) = (&t, &self.opener) {
            o.log("a picture is damaged, or changed while it was in use");
        }
        let Some(e) = self.at_mut(i) else { return };
        match t {
            Trouble::Gone => {
                e.state = State::New;
                self.new = true;
            }
            Trouble::Broken => e.state = State::Failed(Failure::known("not_image"), Instant::now()),
        }
    }
    pub fn has_news(&self) -> bool {
        !self.news.is_empty() || self.new && self.asked < AT_ONCE
    }
}

impl Ui {
    /// Tells every element that shows this picture, and has it measured again.
    fn picture_news(&mut self, i: u16, failure: Option<Failure>) {
        for id in 0..self.nodes.len() as u32 {
            if !self.more_of(id).is_some_and(|m| m.image.is_some_and(|p| p.file == Some(i))) {
                continue;
            }
            self.images.outside.news.push((id, self.node(id).serial, failure.clone()));
            self.restyle(id);
            self.invalidate(id);
        }
        self.needs_paint = true;
    }
    /// A picture on screen turned out to be damaged while it was unpacked.
    pub(crate) fn picture_broke(&mut self, i: u16) {
        self.picture_news(i, Some(Failure::known("not_image")));
    }
    /// The element shows another picture now. If that is there already, or never will be, it hears so soon.
    pub(crate) fn picture_set(&mut self, id: u32, file: Option<u16>) {
        let failure = match file {
            Some(i) if i >= FIRST => match self.images.outside.at(i).map(|e| &e.state) {
                Some(State::Ready(_)) => None,
                Some(State::Failed(f, _)) => Some(f.clone()),
                _ => return,
            },
            Some(_) => None,
            None => Some(Failure::known("not_found")),
        };
        self.images.outside.news.push((id, self.node(id).serial, failure));
    }

    /// Forgets pictures that no element shows any more.
    fn forget_pictures(&mut self) {
        let mut used = vec![false; self.images.outside.list.len()];
        for id in 0..self.nodes.len() as u32 {
            if let Some(i) = self.more_of(id).and_then(|m| m.image?.file).filter(|i| *i >= FIRST) {
                used[(i - FIRST) as usize] = true;
            }
        }
        let o = &mut self.images.outside;
        let mut gone = Vec::new();
        for (i, slot) in o.list.iter_mut().enumerate() {
            if !used[i] && slot.as_ref().is_some_and(|e| !matches!(e.state, State::Asked)) {
                if let (Some(Entry { state: State::Ready(f), .. }), Some(o)) = (slot.take(), &o.opener) {
                    o.forget(f.id);
                }
                gone.push(FIRST + i as u16);
            }
        }
        while o.list.last().is_some_and(Option::is_none) {
            o.list.pop();
        }
        o.clean_at = MANY.max(o.list.iter().flatten().count() * 2);
        gone.into_iter().for_each(|i| self.images.let_go(i));
    }
}

/// What the store collects for the pictures until the session looks.
#[derive(Default)]
pub(crate) struct Mail {
    came: Vec<(u16, Result<Found, Failure>)>,
    /// Files of the app that are not what they were.
    changed: Vec<String>,
}

impl Session {
    /// Asks for pictures that are new on the page, takes in the ones that came, and lets the app know.
    /// Returns whether the app heard something, which may have changed its state.
    pub(crate) fn see_to_pictures(&mut self) -> bool {
        for name in std::mem::take(&mut self.store.pictures.changed) {
            let o = &mut self.ui.images.outside;
            if let Some(i) = o.list.iter().position(|e| e.as_ref().is_some_and(|e| e.src.strip_prefix(OWN) == Some(&name))) {
                let e = o.list[i].as_mut().unwrap();
                if let (State::Ready(f), Some(op)) = (&e.state, &o.opener) {
                    op.forget(f.id);
                }
                if !matches!(e.state, State::Asked) {
                    e.state = State::New;
                    o.new = true;
                }
                self.ui.images.let_go(FIRST + i as u16);
            }
        }
        for (i, r) in std::mem::take(&mut self.store.pictures.came) {
            let o = &mut self.ui.images.outside;
            o.asked -= 1;
            // The next one may have been waiting for this.
            o.new = true;
            let Some(e) = o.at_mut(i) else { continue };
            let failure = r.as_ref().err().cloned();
            e.state = match r {
                Ok(f) => {
                    e.size = Some(f.look.shown());
                    State::Ready(f)
                }
                Err(f) => State::Failed(f, Instant::now()),
            };
            self.ui.picture_news(i, failure);
        }
        if self.ui.images.outside.list.len() > self.ui.images.outside.clean_at.max(MANY) {
            self.ui.forget_pictures();
        }
        while let Some((i, src)) = self.ui.images.outside.next() {
            let id = self.store.natives().engine.picture(&src);
            let came = move |st: &mut Store, r: Result<Found, Failure>| st.pictures.came.push((i, r));
            let done: Done<Answer> = Box::new(move |st, a| if let Answer::Picture(f) = a { came(st, Ok(f)) });
            let fail: Fail = Box::new(move |st, f| came(st, Err(f)));
            self.store.expect("<img>", id, Some(done), Some(fail));
        }
        let news = std::mem::take(&mut self.ui.images.outside.news);
        let any = !news.is_empty();
        for (id, serial, failure) in news {
            let h = (id < self.ui.nodes.len() as u32 && self.ui.node(id).serial == serial).then(|| self.ui.more_of(id)).flatten().map(|m| (m.heard.done.clone(), m.heard.failed.clone()));
            match (h, failure) {
                (Some((Some(h), _)), None) => h(&mut self.store),
                (Some((_, Some(h))), Some(f)) => h(&mut self.store, f),
                (Some((_, None)), Some(f)) => eprintln!("recur: <img> cannot show its picture and has no onError: {f}"),
                _ => {}
            }
        }
        any
    }
}

impl Outside {
    /// The next one to ask for.
    fn next(&mut self) -> Option<(u16, Str)> {
        if !self.new || self.asked >= AT_ONCE {
            return None;
        }
        let i = self.list.iter().position(|e| matches!(e, Some(Entry { state: State::New, .. })));
        let Some(i) = i else {
            self.new = false;
            return None;
        };
        self.asked += 1;
        let e = self.list[i].as_mut().unwrap();
        e.state = State::Asked;
        Some((FIRST + i as u16, e.src.clone()))
    }
}

/// A picture that somebody chose. `src` works until the app closes.
#[derive(Clone, Debug, PartialEq)]
pub struct PickedImage {
    pub src: Str,
    pub name: Str,
    pub width: f64,
    pub height: f64,
}

impl Store {
    /// `openImage({ ... })`
    pub fn open_image(&mut self, done: Option<Done<PickedImage>>, fail: Option<Fail>) -> JobRef {
        let n = self.natives();
        let id = n.engine.choose_picture(n.owner);
        let done = done.map(|d| {
            Box::new(move |st: &mut Store, a: Answer| {
                if let Answer::ChosenPicture(f, name) = a {
                    let (w, h) = f.look.shown();
                    d(st, PickedImage { src: format!("{PICKED}{}", f.id).into(), name: name.into(), width: w as f64, height: h as f64 })
                }
            }) as Done<Answer>
        });
        self.expect("openImage", id, done, fail)
    }

    /// `keepImage(src, name, { ... })`: looks the picture up, from wherever it is, and copies its file.
    pub fn keep_image(&mut self, src: Str, name: Str, done: Option<Done<Str>>, fail: Option<Fail>) -> JobRef {
        let id = self.natives().engine.picture(&src);
        let fail = Rc::new(std::cell::Cell::new(fail));
        let other = fail.clone();
        let then: Done<Answer> = Box::new(move |st, a| {
            let Answer::Picture(f) = a else { return };
            let engine = &st.natives().engine;
            let (id, opener) = (engine.keep_picture(f.id, name.to_string()), engine.opener());
            let told = opener.clone();
            let kept: Done<Answer> = Box::new(move |st, _| {
                opener.forget(f.id);
                st.pictures.changed.push(name.to_string());
                if let Some(d) = done {
                    d(st, format!("{OWN}{name}").into())
                }
            });
            let no: Fail = Box::new(move |st, e| {
                told.forget(f.id);
                match other.take() { Some(g) => g(st, e), None => eprintln!("recur: keepImage failed and has no onError: {e}") }
            });
            st.expect("keepImage", id, Some(kept), Some(no));
        });
        let no: Fail = Box::new(move |st, e| match fail.take() { Some(g) => g(st, e), None => eprintln!("recur: keepImage failed and has no onError: {e}") });
        self.expect("keepImage", id, Some(then), Some(no))
    }
    /// A file of the app was removed. If it was a picture, it is not one any more.
    pub(crate) fn file_changed(&mut self, name: &str) {
        self.pictures.changed.push(name.into());
    }
}

/// Unpacks a picture, if this program was started for that. Then it does not return.
pub fn serve() {
    apart::serve(|f, w| {
        let kind = recur_native::pictures::look(&mut &f).ok().filter(|l| (l.width, l.height, l.turn) == (w.from.0, w.from.1, w.turn))?.kind;
        std::io::Seek::rewind(&mut &f).ok()?;
        let f = std::io::BufReader::with_capacity(64 * 1024, f);
        let m = match kind {
            Kind::Png => crate::images::png(f, w.from, w.turn, w.to, apart::MEMORY),
            Kind::Jpeg => crate::images::jpeg(f, w.from, w.turn, w.to, apart::MEMORY),
            Kind::Webp => crate::images::webp(f, w.from, w.to, apart::MEMORY),
        }?;
        Some((m.px, m.opaque))
    })
}
