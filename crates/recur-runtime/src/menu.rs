//! The menu of the right mouse button. It is drawn by the app itself, inside its window.
use crate::dom::Rect;
use crate::store::Task;
use crate::style::{Cut, LineHeight, TextAlign, TextStyle, TextTransform, WhiteSpace};
use crate::text::Fonts;
use crate::Str;

/// One entry of `showMenu([...])`. Without a name it is a line between groups.
#[derive(Clone, Default)]
pub struct MenuItem {
    pub label: Str,
    pub disabled: bool,
    pub run: Option<Task>,
}
impl MenuItem {
    pub const LINE: MenuItem = MenuItem { label: Str::EMPTY, disabled: true, run: None };
}

#[derive(Clone)]
pub(crate) enum Act { Cut, Copy, Paste, All, App(Task), Nothing }

pub(crate) struct Entry {
    pub label: Str,
    pub hint: &'static str,
    pub on: bool,
    pub act: Act,
}
impl Entry {
    pub fn is_line(&self) -> bool {
        self.label.is_empty()
    }
    fn height(&self) -> f32 {
        if self.is_line() { 9.0 } else { 28.0 }
    }
}

pub(crate) struct Menu {
    pub entries: Vec<Entry>,
    pub rect: Rect,
    pub hot: Option<usize>,
    /// The field that Cut, Paste and the like are for.
    pub field: Option<u32>,
}

pub(crate) const TEXT: TextStyle = TextStyle {
    size: 14.0, weight: 400, family: 0, white_space: WhiteSpace::NoWrap, align: TextAlign::Left, line_height: LineHeight::Normal, letter_spacing: 0.0, color: 0xff1e293b, italic: false, decoration: 0, cut: Cut::Never,
    transform: TextTransform::None, text_shadows: &[],
};
const EDGE: f32 = 5.0;
pub(crate) const SIDE: f32 = 14.0;

impl Menu {
    /// Opens at a point, moved so that all of it is inside the window.
    pub fn new(entries: Vec<Entry>, field: Option<u32>, at: (f32, f32), window: (f32, f32), fonts: &mut Fonts) -> Menu {
        let w = |fonts: &mut Fonts, t: &str| if t.is_empty() { 0.0 } else { fonts.shape(t, &TEXT).width };
        let wide = entries.iter().map(|e| w(fonts, &e.label) + if e.hint.is_empty() { 0.0 } else { 28.0 + w(fonts, e.hint) }).fold(0.0, f32::max);
        let (w, h) = ((wide + 2.0 * (SIDE + EDGE)).ceil().clamp(120.0, window.0.max(120.0)), entries.iter().map(Entry::height).sum::<f32>() + 2.0 * EDGE);
        let y = if at.1 + h > window.1 && at.1 - h >= 0.0 { at.1 - h } else { at.1.min(window.1 - h).max(0.0) };
        Menu { entries, rect: Rect { x: at.0.min(window.0 - w).max(0.0).round(), y: y.round(), w, h }, hot: None, field }
    }
    /// Top of every entry, and its height.
    pub fn places(&self) -> impl Iterator<Item = (usize, f32, f32)> + '_ {
        let mut y = self.rect.y + EDGE;
        self.entries.iter().enumerate().map(move |(i, e)| {
            let at = y;
            y += e.height();
            (i, at, e.height())
        })
    }
    pub fn at(&self, x: f32, y: f32) -> Option<usize> {
        if x < self.rect.x || x >= self.rect.x + self.rect.w {
            return None;
        }
        self.places().find(|(i, top, h)| y >= *top && y < top + h && !self.entries[*i].is_line()).map(|p| p.0)
    }
    pub fn step(&mut self, back: bool) {
        let n = self.entries.len();
        let from = self.hot.unwrap_or(if back { 0 } else { n - 1 });
        self.hot = (1..=n).map(|d| if back { (from + 2 * n - d) % n } else { (from + d) % n }).find(|&i| self.entries[i].on).or(self.hot);
    }
}

pub(crate) use recur_native::dialog::thai;
