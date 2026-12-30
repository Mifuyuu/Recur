//! The text buffer behind `<input>` and `<textarea>`: caret, selection, undo and line positions.
//! Positions are byte offsets that always lie between two letters as people see them.
use crate::style::{Cut, TextStyle};
use crate::text::{letters, word_starts, Fonts};
use crate::Str;
use std::borrow::Cow;
use std::ops::Range;

/// How many steps back undo goes, and how much text it may hold on to.
const UNDO_STEPS: usize = 100;
const UNDO_BYTES: usize = 256 * 1024;

struct Step {
    at: usize,
    removed: String,
    inserted: String,
    before: (usize, usize),
}

/// One line on screen, as offsets into the shown text.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row {
    pub start: u32,
    pub end: u32,
    /// The paragraph this line was cut from.
    pub from: u32,
    pub to: u32,
    pub width: f32,
}

#[derive(Default)]
pub struct Edit {
    pub text: String,
    /// The moving end and the fixed end of the selection.
    pub caret: usize,
    pub anchor: usize,
    pub multiline: bool,
    pub password: bool,
    pub read_only: bool,
    /// The app decides the value (`value={...}`).
    pub controlled: bool,
    /// Somebody typed here.
    pub touched: bool,
    pub placeholder: Str,
    /// `maxLength`, counted like JavaScript does.
    pub max: Option<usize>,
    /// `rows` of a textarea.
    pub rows: f32,
    /// Letters an input method is still putting together, shown but not yet part of the value.
    pub preedit: String,
    pub preedit_caret: usize,
    undo: Vec<Step>,
    redo: Vec<Step>,
    typing: bool,
    pub goal: Option<f32>,
    pub lines: Vec<Row>,
    /// How far a one-line field has moved sideways.
    pub shift: f32,
    /// What `lines` was made from.
    laid: Option<(u32, TextStyle)>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Move {
    Left, Right, WordLeft, WordRight, LineStart, LineEnd, Start, End, Up, Down,
    /// Rows up (negative) or down.
    Page(i32),
}

impl Edit {
    /// Back to what a field is before its attributes are set. What was typed stays.
    #[cfg(feature = "live")]
    pub fn forget_attributes(&mut self) {
        (self.password, self.read_only, self.controlled, self.placeholder, self.max, self.rows) = (false, false, false, Str::EMPTY, None, 2.0);
    }
    pub fn new(multiline: bool) -> Edit {
        Edit { multiline, rows: 2.0, ..Default::default() }
    }
    pub fn selection(&self) -> Range<usize> {
        self.caret.min(self.anchor)..self.caret.max(self.anchor)
    }
    pub fn selected(&self) -> &str {
        &self.text[self.selection()]
    }

    /// Gives the field a new value from outside, as when the app changes its state.
    pub fn assign(&mut self, value: &str) {
        if self.text == value {
            return;
        }
        let same_length = self.text.len() == value.len() && value.is_char_boundary(self.caret);
        self.text = value.to_string();
        self.caret = if same_length { self.caret } else { value.len() };
        self.anchor = self.caret;
        self.preedit.clear();
        self.undo.clear();
        self.redo.clear();
        self.changed();
        self.touched = false;
    }

    fn changed(&mut self) {
        self.touched = true;
        self.laid = None;
        self.goal = None;
    }

    // ---- the text as shown ----

    /// Hidden letters become dots, unfinished letters are included, and tabs become spaces.
    pub fn shown(&self) -> Cow<'_, str> {
        if self.password {
            let n = self.text.chars().count() + self.preedit.chars().count();
            return Cow::Owned("•".repeat(n));
        }
        if self.preedit.is_empty() && !self.text.contains('\t') {
            return Cow::Borrowed(&self.text);
        }
        let mut s = self.text.clone();
        s.insert_str(self.caret, &self.preedit);
        Cow::Owned(s.replace('\t', " "))
    }
    pub fn to_shown(&self, at: usize) -> usize {
        // Unfinished letters sit at the caret; what follows them is pushed along.
        let extra = if at > self.caret { self.preedit.as_str() } else { "" };
        if self.password { (self.text[..at].chars().count() + extra.chars().count()) * 3 } else { at + extra.len() }
    }
    pub fn from_shown(&self, at: usize) -> usize {
        if self.password {
            return self.text.char_indices().nth(at / 3).map_or(self.text.len(), |(i, _)| i);
        }
        if at <= self.caret { at } else { at.saturating_sub(self.preedit.len()).max(self.caret) }
    }
    /// The caret in the shown text, inside the unfinished letters if there are any.
    pub fn shown_caret(&self) -> usize {
        let base = self.to_shown(self.caret);
        base + if self.password { self.preedit[..self.preedit_caret].chars().count() * 3 } else { self.preedit_caret }
    }
    pub fn shown_preedit(&self) -> Range<usize> {
        let base = self.to_shown(self.caret);
        base..base + if self.password { self.preedit.chars().count() * 3 } else { self.preedit.len() }
    }

    // ---- changes ----

    fn clean(&self, s: &str) -> String {
        let s = s.replace("\r\n", "\n").replace('\r', "\n");
        let s = if self.multiline { s } else { s.trim_end_matches('\n').replace('\n', " ") };
        s.chars().filter(|c| !c.is_control() || matches!(c, '\n' | '\t')).collect()
    }

    fn replace(&mut self, r: Range<usize>, new: &str) -> bool {
        if r.is_empty() && new.is_empty() {
            return false;
        }
        let before = (self.caret, self.anchor);
        let removed = self.text[r.clone()].to_string();
        self.text.replace_range(r.clone(), new);
        self.caret = r.start + new.len();
        self.anchor = self.caret;
        self.redo.clear();
        self.changed();
        // Letters typed one after another undo together, a word at a time.
        if let (true, Some(s)) = (self.typing, self.undo.last_mut()) {
            if removed.is_empty() && s.removed.is_empty() && s.at + s.inserted.len() == r.start && !(new.starts_with(char::is_whitespace) && !s.inserted.ends_with(char::is_whitespace)) {
                s.inserted.push_str(new);
                return true;
            }
            if new.is_empty() && s.inserted.is_empty() && r.end == s.at {
                s.removed.insert_str(0, &removed);
                s.at = r.start;
                return true;
            }
        }
        self.undo.push(Step { at: r.start, removed, inserted: new.to_string(), before });
        let mut bytes: usize = self.undo.iter().map(|s| s.removed.len() + s.inserted.len()).sum();
        while self.undo.len() > 1 && (self.undo.len() > UNDO_STEPS || bytes > UNDO_BYTES) {
            let s = self.undo.remove(0);
            bytes -= s.removed.len() + s.inserted.len();
        }
        true
    }

    /// Typed or pasted text, in place of the selection. Returns whether the value changed.
    pub fn insert(&mut self, s: &str, typed: bool) -> bool {
        let mut s = self.clean(s);
        let r = self.selection();
        if let Some(max) = self.max {
            let units = |s: &str| s.encode_utf16().count();
            let mut room = max.saturating_sub(units(&self.text) - units(&self.text[r.clone()]));
            let end = s.char_indices().find(|(_, c)| {
                let full = c.len_utf16() > room;
                room = room.saturating_sub(c.len_utf16());
                full
            });
            if let Some((i, _)) = end {
                s.truncate(i);
            }
        }
        if s.is_empty() {
            return false;
        }
        self.typing &= typed;
        let done = self.replace(r, &s);
        self.typing = typed;
        done
    }

    /// Backspace takes away one typed sign: the tone mark first, then the vowel, then the consonant.
    pub fn backspace(&mut self, word: bool) -> bool {
        let r = self.selection();
        let r = if !r.is_empty() {
            r
        } else if word {
            self.word_left(self.caret)..self.caret
        } else {
            let letter = self.left(self.caret);
            let whole = &self.text[letter..self.caret];
            // Signs built from several codes, like flags and joined emoji, go in one press.
            let joined = whole.chars().any(|c| matches!(c, '\u{200d}' | '\u{fe0f}' | '\u{1f1e6}'..='\u{1f1ff}' | '\u{1f3fb}'..='\u{1f3ff}'));
            let one = whole.chars().next_back().map_or(0, char::len_utf8);
            if joined { letter..self.caret } else { self.caret - one..self.caret }
        };
        let done = self.replace(r, "");
        self.typing = true;
        done
    }

    /// Delete takes away the whole letter after the caret, marks included.
    pub fn delete(&mut self, word: bool) -> bool {
        self.typing = false;
        let r = self.selection();
        let r = if !r.is_empty() { r } else { self.caret..if word { self.word_right(self.caret) } else { self.right(self.caret) } };
        self.replace(r, "")
    }

    pub fn undo(&mut self) -> bool {
        self.typing = false;
        let Some(s) = self.undo.pop() else { return false };
        self.text.replace_range(s.at..s.at + s.inserted.len(), &s.removed);
        (self.caret, self.anchor) = s.before;
        self.changed();
        self.redo.push(s);
        true
    }
    pub fn redo(&mut self) -> bool {
        self.typing = false;
        let Some(s) = self.redo.pop() else { return false };
        self.text.replace_range(s.at..s.at + s.removed.len(), &s.inserted);
        self.caret = s.at + s.inserted.len();
        self.anchor = self.caret;
        self.changed();
        self.undo.push(s);
        true
    }

    /// Letters an input method is still working on. An empty text ends it.
    pub fn compose(&mut self, s: &str, caret: Option<usize>) -> bool {
        // Unfinished letters take the place of the selection, as finished ones would.
        let gone = !s.is_empty() && !self.selection().is_empty() && self.delete(false);
        self.preedit = self.clean(s).replace('\n', " ");
        let c = caret.unwrap_or(self.preedit.len()).min(self.preedit.len());
        self.preedit_caret = if self.preedit.is_char_boundary(c) { c } else { self.preedit.len() };
        self.laid = None;
        gone
    }

    // ---- moving ----

    fn left(&self, at: usize) -> usize {
        // A letter is never long; looking back a little saves reading everything before the caret.
        let from = self.text[..at].rfind('\n').map_or(0, |i| if i + 1 == at { i } else { i + 1 });
        letters(&self.text[from..at]).filter(|&i| from + i < at).last().map_or(0, |i| from + i)
    }
    fn right(&self, at: usize) -> usize {
        letters(&self.text[at..]).find(|&i| i > 0).map_or(self.text.len(), |i| at + i)
    }
    fn paragraph(&self, at: usize) -> Range<usize> {
        let start = self.text[..at].rfind('\n').map_or(0, |i| i + 1);
        start..self.text[at..].find('\n').map_or(self.text.len(), |i| at + i)
    }
    fn word_left(&self, at: usize) -> usize {
        let p = self.paragraph(at);
        if at == p.start {
            return self.left(at);
        }
        if self.password {
            return p.start;
        }
        let t = &self.text[p.clone()];
        word_starts(t).into_iter().rev().find(|&i| p.start + i < at && !t[i..].starts_with(char::is_whitespace)).map_or(p.start, |i| p.start + i)
    }
    fn word_right(&self, at: usize) -> usize {
        let p = self.paragraph(at);
        if at == p.end {
            return self.right(at);
        }
        if self.password {
            return p.end;
        }
        let t = &self.text[p.clone()];
        word_starts(t).into_iter().find(|&i| p.start + i > at && !t[i..].starts_with(char::is_whitespace)).map_or(p.end, |i| p.start + i)
    }
    /// The word around a place, for a double click.
    pub fn word_at(&self, at: usize) -> Range<usize> {
        let p = self.paragraph(at);
        if self.password {
            return p;
        }
        let starts = word_starts(&self.text[p.clone()]);
        let mut i = starts.partition_point(|&i| p.start + i <= at);
        if p.start + at.saturating_sub(p.start) == p.end && i > 0 && i == starts.len() {
            // Behind the last letter: the word before it.
            i = starts.len();
        }
        if i == 0 {
            return p;
        }
        p.start + starts[i - 1]..starts.get(i).map_or(p.end, |&e| p.start + e)
    }
    pub fn paragraph_at(&self, at: usize) -> Range<usize> {
        let p = self.paragraph(at);
        p.start..(p.end + 1).min(self.text.len())
    }

    pub fn select(&mut self, anchor: usize, caret: usize) {
        (self.anchor, self.caret) = (anchor, caret);
        self.typing = false;
        self.goal = None;
    }

    pub fn go(&mut self, m: Move, extend: bool, fonts: &mut Fonts, ts: &TextStyle) {
        let sel = self.selection();
        let mut goal = None;
        let mut vertical = |e: &mut Edit, rows: i32, fonts: &mut Fonts| {
            let (row, x) = e.caret_place(fonts, ts);
            let x = e.goal.unwrap_or(x);
            goal = Some(x);
            let to = row as i32 + rows;
            if to < 0 { 0 } else if to as usize >= e.lines.len() { e.text.len() } else { e.place_at(to as usize, x, fonts, ts) }
        };
        let to = match m {
            // Without shift, an arrow first closes the selection at that side.
            Move::Left if !extend && !sel.is_empty() => sel.start,
            Move::Right if !extend && !sel.is_empty() => sel.end,
            Move::Left => self.left(self.caret),
            Move::Right => self.right(self.caret),
            Move::WordLeft => self.word_left(self.caret),
            Move::WordRight => self.word_right(self.caret),
            Move::Start => 0,
            Move::End => self.text.len(),
            Move::Up => vertical(self, -1, fonts),
            Move::Down => vertical(self, 1, fonts),
            Move::Page(n) => vertical(self, n, fonts),
            Move::LineStart => {
                let row = self.caret_place(fonts, ts).0;
                self.lines.get(row).map_or(0, |r| self.from_shown(r.start as usize))
            }
            Move::LineEnd => {
                let row = self.caret_place(fonts, ts).0;
                self.row_end(row)
            }
        };
        self.caret = to;
        if !extend {
            self.anchor = to;
        }
        self.typing = false;
        self.goal = goal;
    }

    /// Last place on a row. Where a long line was cut, that is before its last letter's end, so that
    /// the caret does not jump to the next row.
    fn row_end(&self, row: usize) -> usize {
        let Some(r) = self.lines.get(row) else { return self.text.len() };
        let end = self.from_shown(r.end as usize);
        if r.end < r.to { self.left(end).max(self.from_shown(r.start as usize)) } else { end }
    }

    // ---- positions on screen ----

    /// Works out the rows for a width. Cheap when nothing changed.
    pub fn lay(&mut self, width: f32, fonts: &mut Fonts, ts: &TextStyle) {
        let key = (width.to_bits(), *ts);
        if self.laid.as_ref().map_or(false, |l| l.0 == key.0 && l.1.same_metrics(ts)) {
            return;
        }
        let shown = self.shown().into_owned();
        let mut rows = Vec::new();
        let mut from = 0usize;
        for p in shown.split('\n') {
            let to = from + p.len();
            if p.is_empty() || !self.multiline {
                let width = if p.is_empty() { 0.0 } else { fonts.shape(p, ts).width };
                rows.push(Row { start: from as u32, end: to as u32, from: from as u32, to: to as u32, width });
            } else {
                let s = fonts.shape(p, ts);
                let byte = |g: u32| s.clusters.get(g as usize).map_or(p.len(), |&c| c as usize);
                for l in s.lines(width, !ts.white_space.wraps(), if ts.cut == Cut::Never { Cut::BreakWord } else { ts.cut }) {
                    rows.push(Row { start: (from + byte(l.start)) as u32, end: (from + byte(l.end)) as u32, from: from as u32, to: to as u32, width: l.width });
                }
            }
            from = to + 1;
        }
        rows.shrink_to_fit();
        self.lines = rows;
        self.laid = Some(key);
    }

    /// Row of a place in the shown text.
    pub fn row_of(&self, at: usize) -> usize {
        self.lines.partition_point(|r| r.start as usize <= at).saturating_sub(1)
    }
    /// Distance from the start of the row to a place in the shown text.
    pub fn x_of(&self, row: usize, at: usize, fonts: &mut Fonts, ts: &TextStyle) -> f32 {
        let Some(r) = self.lines.get(row) else { return 0.0 };
        let shown = self.shown();
        let s = fonts.shape(&shown[r.from as usize..r.to as usize], ts);
        let g = |b: usize| s.glyph_at(b.clamp(r.start as usize, r.end as usize) - r.from as usize);
        s.advance(g(r.start as usize), g(at))
    }
    pub fn caret_place(&self, fonts: &mut Fonts, ts: &TextStyle) -> (usize, f32) {
        let at = self.shown_caret();
        let row = self.row_of(at);
        (row, self.x_of(row, at, fonts, ts))
    }
    /// The place on a row nearest to a distance from its start.
    pub fn place_at(&self, row: usize, x: f32, fonts: &mut Fonts, ts: &TextStyle) -> usize {
        let Some(r) = self.lines.get(row) else { return self.text.len() };
        let shown = self.shown();
        let line = &shown[r.start as usize..r.end as usize];
        let s = fonts.shape(&shown[r.from as usize..r.to as usize], ts);
        let (mut g, mut w) = (s.glyph_at((r.start - r.from) as usize), 0.0);
        let mut last = r.start as usize;
        for i in letters(line).skip(1) {
            let at = r.start as usize + i;
            let next = s.glyph_at(at - r.from as usize);
            let a = s.advance(g, next);
            if x < w + a / 2.0 {
                return self.from_shown(last);
            }
            (g, w, last) = (next, w + a, at);
        }
        self.row_end(row).min(self.from_shown(last))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::ROOT_TEXT;

    fn typed(s: &str) -> Edit {
        let mut e = Edit { multiline: true, ..Default::default() };
        s.chars().for_each(|c| {
            e.insert(&c.to_string(), true);
        });
        e
    }

    #[test]
    fn backspace_removes_marks_one_by_one_and_delete_takes_the_letter() {
        let mut e = typed("ที่นี้");
        for want in ["ที่นี", "ที่น", "ที่", "ที", "ท", ""] {
            assert!(e.backspace(false));
            assert_eq!(e.text, want);
        }
        assert!(!e.backspace(false));
        let mut e = typed("น้ำใจ");
        e.select(0, 0);
        assert!(e.delete(false));
        assert_eq!(e.text, "ใจ");
        let mut e = typed("a👨‍👩‍👧");
        e.backspace(false);
        assert_eq!(e.text, "a");
    }

    #[test]
    fn arrows_step_over_whole_thai_letters() {
        let mut f = Fonts::new(&[]);
        let mut e = typed("กี่เก็บน้ำ");
        e.lay(1e9, &mut f, &ROOT_TEXT);
        let mut stops = vec![];
        while e.caret > 0 {
            e.go(Move::Left, false, &mut f, &ROOT_TEXT);
            stops.push(e.caret / 3);
        }
        assert_eq!(stops, [7, 6, 4, 3, 0]);
        let mut n = 0;
        while e.caret < e.text.len() {
            e.go(Move::Right, true, &mut f, &ROOT_TEXT);
            n += 1;
        }
        assert_eq!((n, e.selected()), (5, "กี่เก็บน้ำ"));
        e.go(Move::Left, false, &mut f, &ROOT_TEXT);
        assert_eq!((e.caret, e.selection().is_empty()), (0, true));
        // Never a stop inside a letter, wherever the pointer lands.
        for x in 0..200 {
            let at = e.place_at(0, x as f32 / 2.0, &mut f, &ROOT_TEXT);
            assert!(letters(&e.text).any(|i| i == at), "{at}");
        }
    }

    #[test]
    fn words_move_and_delete() {
        let mut f = Fonts::new(&[]);
        let mut e = typed("ซื้อน้ำดื่ม ok");
        e.lay(1e9, &mut f, &ROOT_TEXT);
        let mut at = vec![];
        while e.caret > 0 {
            e.go(Move::WordLeft, false, &mut f, &ROOT_TEXT);
            at.push(e.caret);
        }
        assert_eq!(at, ["ซื้อน้ำดื่ม ".len(), "ซื้อน้ำ".len(), "ซื้อ".len(), 0]);
        assert!(e.delete(true));
        assert_eq!(e.text, "น้ำดื่ม ok");
        assert_eq!(&e.text[e.word_at("น้ำ".len())], "ดื่ม");
        assert_eq!(&e.text[e.word_at(e.text.len())], "ok");
    }

    #[test]
    fn undo_goes_back_by_word_and_redo_returns() {
        let mut e = typed("hello big world");
        e.undo();
        assert_eq!(e.text, "hello big");
        e.undo();
        assert_eq!(e.text, "hello");
        e.redo();
        assert_eq!(e.text, "hello big");
        e.select(0, 5);
        e.insert("bye", false);
        assert_eq!(e.text, "bye big");
        e.undo();
        assert_eq!((e.text.as_str(), e.selected()), ("hello big", "hello"));
        while e.undo() {}
        assert_eq!(e.text, "");
        while e.redo() {}
        assert_eq!(e.text, "bye big");
    }

    #[test]
    fn undo_memory_is_bounded() {
        let mut e = Edit { multiline: true, ..Default::default() };
        let big = "x".repeat(50_000);
        for _ in 0..50 {
            e.insert(&big, false);
            e.select(0, e.text.len());
        }
        assert!(e.undo.iter().map(|s| s.removed.len() + s.inserted.len()).sum::<usize>() <= UNDO_BYTES);
        for i in 0..500 {
            e.insert(&i.to_string(), false);
        }
        assert!(e.undo.len() <= UNDO_STEPS);
    }

    #[test]
    fn pasting_is_cleaned_for_the_kind_of_field() {
        let mut e = Edit::default();
        e.insert("one\r\ntwo\u{7}\n", false);
        assert_eq!(e.text, "one two");
        let mut e = Edit { multiline: true, ..Default::default() };
        e.insert("one\r\ntwo\rthree", false);
        assert_eq!(e.text, "one\ntwo\nthree");
        let mut e = Edit { max: Some(4), ..Default::default() };
        e.insert("ab😀c", false);
        assert_eq!(e.text, "ab😀");
        assert!(!e.insert("x", true));
        e.select(0, 1);
        assert!(e.insert("yz", true));
        assert_eq!(e.text, "yb😀");
    }

    #[test]
    fn rows_cover_the_text_and_up_down_keep_the_column() {
        let mut f = Fonts::new(&[]);
        let mut e = typed("ภาษาไทยไม่มีช่องว่างระหว่างคำจึงต้องตัดบรรทัดตามคำ\n\nwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwww end");
        e.lay(120.0, &mut f, &ROOT_TEXT);
        assert!(e.lines.len() > 6, "{:?}", e.lines);
        assert!(e.lines.iter().all(|r| r.width <= 120.02));
        for w in e.lines.windows(2) {
            assert!(w[1].start == w[0].end || w[1].start == w[0].end + 1);
        }
        e.select(0, 0);
        e.go(Move::Right, false, &mut f, &ROOT_TEXT);
        e.go(Move::Right, false, &mut f, &ROOT_TEXT);
        let x = e.caret_place(&mut f, &ROOT_TEXT).1;
        let mut rows = vec![0];
        for _ in 1..e.lines.len() {
            e.go(Move::Down, false, &mut f, &ROOT_TEXT);
            rows.push(e.caret_place(&mut f, &ROOT_TEXT).0);
        }
        assert_eq!(rows, (0..e.lines.len()).collect::<Vec<_>>());
        assert!((e.caret_place(&mut f, &ROOT_TEXT).1 - x).abs() < 12.0, "the empty row must not lose the column");
        e.go(Move::LineEnd, false, &mut f, &ROOT_TEXT);
        let row = e.caret_place(&mut f, &ROOT_TEXT).0;
        assert_eq!(row, e.lines.len() - 1);
        e.go(Move::Up, false, &mut f, &ROOT_TEXT);
        e.go(Move::LineEnd, false, &mut f, &ROOT_TEXT);
        assert_eq!(e.caret_place(&mut f, &ROOT_TEXT).0, row - 1, "End stays on its row");
    }

    #[test]
    fn unfinished_letters_are_shown_but_not_in_the_value() {
        let mut e = typed("ab");
        e.select(1, 1);
        e.compose("にほ", Some(3));
        assert_eq!((&*e.shown(), e.text.as_str()), ("aにほb", "ab"));
        assert_eq!(e.shown_caret(), 4);
        assert_eq!(e.shown_preedit(), 1..7);
        e.compose("", None);
        e.insert("日本", true);
        assert_eq!(e.text, "a日本b");
        let mut p = Edit { password: true, ..Default::default() };
        p.insert("กี่x", true);
        assert_eq!(&*p.shown(), "••••");
        assert_eq!(p.from_shown(9), 9);
        assert_eq!(p.shown_caret(), 12);
    }
}
