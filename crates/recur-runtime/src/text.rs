//! Fonts, shaping (HarfBuzz rules, needed for Thai vowels and tone marks) and line breaking
//! (Unicode rules from ICU4X plus our own Thai word finder).
use crate::style::{Cut, LineHeight, TextStyle};
use rustybuzz::{ttf_parser::GlyphId, UnicodeBuffer};
use std::cell::OnceCell;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

/// A font file built into the app. Its pages stay on disk until a glyph is actually needed.
#[derive(Clone, Copy)]
pub struct FontFile {
    /// Index of the CSS family; 0 is the built-in default.
    pub family: u8,
    pub weight: u16,
    pub data: &'static [u8],
}

/// Arrows, check marks and other signs that interfaces use but text fonts lack.
const SIGNS: u8 = 255;
/// The font of `recur/ui`. Only what a program asks for gets into it.
pub const fn plex(weight: u16) -> &'static [u8] {
    match weight {
        ..=400 => include_bytes!("../assets/IBMPlexSansThai-Regular.ttf"),
        ..=500 => include_bytes!("../assets/IBMPlexSansThai-Medium.ttf"),
        _ => include_bytes!("../assets/IBMPlexSansThai-SemiBold.ttf"),
    }
}
/// Fonts found on this computer.
const SYSTEM: u8 = 254;

const BUILT_IN: [FontFile; 4] = [
    FontFile { family: 0, weight: 400, data: include_bytes!("../assets/Sarabun-Regular.ttf") },
    FontFile { family: 0, weight: 700, data: include_bytes!("../assets/Sarabun-Bold.ttf") },
    FontFile { family: SIGNS, weight: 400, data: include_bytes!("../assets/symbols.ttf") },
    FontFile { family: SIGNS, weight: 400, data: include_bytes!("../assets/arrows.ttf") },
];

struct Slot {
    file: FontFile,
    face: OnceCell<rustybuzz::Face<'static>>,
    color: bool,
}

pub struct Fonts {
    slots: Vec<Slot>,
    segmenter: icu_segmenter::LineSegmenterBorrowed<'static>,
    /// Shaped text, and whether it was needed since the last round of cleaning.
    cache: HashMap<u64, (Rc<Shaped>, bool)>,
    frame: u32,
    cached_glyphs: usize,
    library: crate::sysfonts::Library,
    /// Which font of the system has a letter, once that has been found out. None: no font has it.
    found: HashMap<(char, bool), Option<u8>>,
    mapped: Vec<(std::path::PathBuf, u8)>,
}

#[derive(Clone, Copy, Debug)]
pub struct Glyph {
    pub face: u8,
    pub id: u16,
    pub dx: f32,
    pub dy: f32,
    pub advance: f32,
}

#[derive(Clone, Copy, Debug)]
struct Break {
    /// First glyph after the break.
    glyph: u32,
    /// Width of the spaces just before it; they do not count at a line end.
    spaces: f32,
}

#[derive(Debug, Default)]
pub struct Shaped {
    pub glyphs: Vec<Glyph>,
    /// For each glyph, the byte where its letter starts.
    pub clusters: Vec<u32>,
    breaks: Vec<Break>,
    pub width: f32,
    pub min_width: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Line {
    pub start: u32,
    pub end: u32,
    pub width: f32,
}

impl Fonts {
    #[cfg(feature = "live")]
    pub fn same_files(&self, extra: &[FontFile]) -> bool {
        let mine = &self.slots[BUILT_IN.len()..];
        mine.len() == extra.len() && mine.iter().zip(extra).all(|(a, b)| (a.file.family, a.file.weight) == (b.family, b.weight) && std::ptr::eq(a.file.data, b.data))
    }
    pub fn new(extra: &[FontFile]) -> Fonts {
        let slots = BUILT_IN.iter().chain(extra).map(|f| Slot { file: *f, face: OnceCell::new(), color: false }).collect();
        Fonts {
            slots,
            segmenter: icu_segmenter::LineSegmenter::new_for_non_complex_scripts(Default::default()),
            cache: HashMap::new(),
            frame: 0,
            cached_glyphs: 0,
            library: Default::default(),
            found: HashMap::new(),
            mapped: Vec::new(),
        }
    }

    pub fn face(&self, i: u8) -> &rustybuzz::Face<'static> {
        let s = &self.slots[i as usize];
        s.face.get_or_init(|| rustybuzz::Face::from_slice(s.file.data, 0).expect("font was checked at build time"))
    }

    /// Whether a font may have letters in colour.
    pub fn is_color(&self, face: u8) -> bool {
        self.slots[face as usize].color
    }

    /// The font of the system that has a letter the app's own fonts lack.
    fn system_font(&mut self, c: char, emoji: bool) -> Option<u8> {
        if let Some(f) = self.found.get(&(c, emoji)) {
            return *f;
        }
        let mut hit = None;
        let mut library = std::mem::take(&mut self.library);
        library.search(c, emoji, |path| {
            let slot = match self.mapped.iter().find(|m| m.0 == path) {
                Some(m) => m.1,
                None if self.slots.len() >= 200 => return false,
                None => {
                    let Some(data) = crate::sysfonts::map(path) else { return false };
                    let Some(face) = rustybuzz::Face::from_slice(data, 0) else { return false };
                    let color = crate::color::has_color(&face);
                    self.slots.push(Slot { file: FontFile { family: SYSTEM, weight: 400, data }, face: OnceCell::from(face), color });
                    let slot = self.slots.len() as u8 - 1;
                    self.mapped.push((path.to_path_buf(), slot));
                    slot
                }
            };
            let fits = self.face(slot).glyph_index(c).is_some_and(|g| g.0 != 0);
            if fits {
                hit = Some(slot);
            }
            fits
        });
        self.library = library;
        if self.found.len() > 4096 {
            self.found.clear();
        }
        self.found.insert((c, emoji), hit);
        hit
    }

    /// CSS font matching for weights, reduced to the files we have.
    fn pick(&self, family: u8, weight: u16) -> Option<u8> {
        let score = |w: u16| {
            let (w, want) = (w as i32, weight as i32);
            // Up to 500 prefers lighter files first, above that heavier ones first.
            let wrong_side = if want <= 500 { w > want.max(500) } else { w < want };
            (wrong_side, (w - want).abs())
        };
        (0..self.slots.len()).filter(|&i| self.slots[i].file.family == family).min_by_key(|&i| score(self.slots[i].file.weight)).map(|i| i as u8)
    }

    /// How far letters reach above and below the line they stand on, whatever the line height.
    pub fn letter_box(&self, s: &TextStyle) -> (f32, f32) {
        let f = self.face(self.pick(s.family, s.weight).unwrap_or(0));
        let k = s.size / f.units_per_em() as f32;
        ((f.ascender() as f32 * k).round(), (-f.descender() as f32 * k).round())
    }

    /// Ascent and height of one line, in CSS pixels.
    pub fn line_metrics(&self, s: &TextStyle) -> (f32, f32) {
        let f = self.face(self.pick(s.family, s.weight).unwrap_or(0));
        let k = s.size / f.units_per_em() as f32;
        // Browsers round these, which keeps lines on whole pixels.
        let (asc, desc, gap) = ((f.ascender() as f32 * k).round(), (-f.descender() as f32 * k).round(), f.line_gap() as f32 * k);
        let h = match s.line_height {
            LineHeight::Normal => asc + desc + gap,
            LineHeight::Times(n) => n * s.size,
            LineHeight::Px(v) => v,
        };
        ((h - asc - desc) / 2.0 + asc, h)
    }

    pub fn shape(&mut self, text: &str, s: &TextStyle) -> Rc<Shaped> {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (text, s.size.to_bits(), s.weight, s.family, s.letter_spacing.to_bits()).hash(&mut h);
        let key = h.finish();
        if let Some((r, used)) = self.cache.get_mut(&key) {
            *used = true;
            return r.clone();
        }
        let r = Rc::new(self.shape_now(text, s));
        // Only text near the screen is worth keeping; everything else is shaped again when needed.
        if self.cached_glyphs + r.glyphs.len() > 8192 || self.cache.len() >= 512 {
            self.cache.clear();
            self.cached_glyphs = 0;
        }
        self.cached_glyphs += r.glyphs.len();
        self.cache.insert(key, (r.clone(), true));
        r
    }

    /// A frame was shown. Now and then this lets go of text that has not been needed for a while, such
    /// as everything a field held on the way to what it holds now.
    pub fn next_frame(&mut self) {
        const KEEP: u32 = 32;
        self.frame += 1;
        if self.frame >= KEEP {
            self.frame = 0;
            self.cache.retain(|_, (_, used)| std::mem::take(used));
            self.cached_glyphs = self.cache.values().map(|(r, _)| r.glyphs.len()).sum();
            if self.cache.capacity() > 4 * self.cache.len().max(64) {
                self.cache.shrink_to(2 * self.cache.len());
            }
        }
    }

    fn shape_now(&mut self, text: &str, s: &TextStyle) -> Shaped {
        let mut out = Shaped::default();
        if text.is_empty() {
            return out;
        }
        let first = self.pick(s.family, s.weight).unwrap_or(0);
        let fallback = self.pick(0, s.weight).unwrap_or(0);
        let mut clusters: Vec<u32> = Vec::with_capacity(text.len());
        let mut run_start = 0;
        let mut run_face = None;
        let mut before = ' ';
        let mut rest = text.char_indices().peekable();
        while let Some((i, c)) = rest.next() {
            let has = |f: u8| self.face(f).glyph_index(c).is_some();
            let after = rest.peek().map(|n| n.1);
            // Emoji made of several signs are joined by the font, so they must not be parted.
            let joined = before == '\u{200d}' || matches!(c, '\u{1f3fb}'..='\u{1f3ff}' | '\u{20e3}' | '\u{e0020}'..='\u{e007f}') || is_flag(c) && is_flag(before);
            before = c;
            let colored = after == Some('\u{fe0f}') || crate::sysfonts::is_emoji(c) && after != Some('\u{fe0e}');
            let own = |f: &Fonts| (0..f.slots.len() as u8).filter(|&i| f.slots[i as usize].file.family == SIGNS).find(|&i| f.face(i).glyph_index(c).is_some());
            let f = match run_face {
                // Keep marks with their base letter.
                Some(f) if c.is_whitespace() && self.slots[f as usize].file.family != SYSTEM || is_mark(c) && (has(f) || !c.is_alphanumeric()) || joined && has(f) => f,
                _ if colored && c > '\u{ff}' => match self.system_font(c, true) {
                    Some(f) => f,
                    None => own(self).unwrap_or(first),
                },
                _ if c.is_control() || has(first) => first,
                _ if has(fallback) => fallback,
                _ => own(self).or_else(|| self.system_font(c, false)).unwrap_or(first),
            };
            if let Some(old) = run_face {
                if old != f {
                    self.shape_run(&text[run_start..i], run_start, old, s, &mut out, &mut clusters);
                    run_start = i;
                }
            }
            run_face = Some(f);
        }
        self.shape_run(&text[run_start..], run_start, run_face.unwrap(), s, &mut out, &mut clusters);
        if text.contains('\t') {
            // Tabs reach to the next multiple of 8 spaces, as in browsers.
            // shortcut: counted from the start of this text, not of the line it stands on; pass the place in when tabs after a tag must line up.
            let f = self.face(first);
            let space = f.glyph_index(' ').unwrap_or_default();
            let stop = 8.0 * (f.glyph_hor_advance(space).unwrap_or(0) as f32 * s.size / f.units_per_em() as f32 + s.letter_spacing).max(1.0);
            let mut pen = 0.0;
            for (g, &c) in out.glyphs.iter_mut().zip(&clusters) {
                match text.as_bytes()[c as usize] {
                    b'\n' => pen = 0.0,
                    b'\t' => {
                        *g = Glyph { face: first, id: space.0, dx: 0.0, dy: 0.0, advance: stop - pen % stop };
                        pen += g.advance;
                    }
                    _ => pen += g.advance,
                }
            }
        }

        out.width = out.glyphs.iter().map(|g| g.advance).sum();
        self.find_breaks(text, &clusters, &mut out);
        clusters.shrink_to_fit();
        out.clusters = clusters;
        out.glyphs.shrink_to_fit();
        out.breaks.shrink_to_fit();
        out
    }

    fn shape_run(&self, run: &str, offset: usize, face: u8, s: &TextStyle, out: &mut Shaped, clusters: &mut Vec<u32>) {
        let f = self.face(face);
        let k = s.size / f.units_per_em() as f32;
        let mut b = UnicodeBuffer::new();
        b.push_str(run);
        b.guess_segment_properties();
        let g = rustybuzz::shape(f, &[], b);
        let first = clusters.len();
        for (info, p) in g.glyph_infos().iter().zip(g.glyph_positions()) {
            let mut advance = p.x_advance as f32 * k;
            if advance > 0.0 {
                advance += s.letter_spacing;
            }
            out.glyphs.push(Glyph { face, id: info.glyph_id as u16, dx: p.x_offset as f32 * k, dy: p.y_offset as f32 * k, advance });
            clusters.push(info.cluster + offset as u32);
        }
        // Scripts written from right to left come out in the order they are seen. Everything here counts
        // on rising places, so these letters share theirs out from the left.
        if clusters[first..].windows(2).any(|w| w[0] > w[1]) {
            clusters[first..].sort_unstable();
        }
    }

    fn find_breaks(&self, text: &str, clusters: &[u32], out: &mut Shaped) {
        let mut widest: f32 = 0.0;
        let mut last = 0usize;
        let mut add = |byte: usize| {
            let g = clusters.partition_point(|&c| (c as usize) < byte);
            let mut spaces = 0.0;
            let mut j = g;
            while j > last && text[clusters[j - 1] as usize..].starts_with(' ') {
                spaces += out.glyphs[j - 1].advance;
                j -= 1;
            }
            let w: f32 = out.glyphs[last..g].iter().map(|g| g.advance).sum();
            widest = widest.max(w - spaces);
            out.breaks.push(Break { glyph: g as u32, spaces });
            last = g;
        };
        self.break_offsets(text).into_iter().for_each(&mut add);
        out.min_width = widest;
    }
}

impl Fonts {
    /// Bytes where a new line may start, ending with the length of the text.
    pub fn break_offsets(&self, text: &str) -> Vec<usize> {
        let b = text.as_bytes();
        if b.iter().all(|c| c.is_ascii_alphanumeric() || matches!(c, b' ' | b',' | b'.')) {
            // Same result as the full algorithm for plain words, without touching its tables.
            let mut at: Vec<usize> = (1..b.len()).filter(|&i| b[i - 1] == b' ' && b[i].is_ascii_alphanumeric()).collect();
            at.push(b.len());
            return at;
        }
        // The general rules leave Thai to a word finder. Ours runs separately, so here Thai letters
        // stand in as ordinary letters of the same length in bytes.
        let plain: String = text.chars().map(|c| if crate::thai::is_thai(c) { '\u{1401}' } else { c }).collect();
        let mut at: Vec<usize> = self.segmenter.segment_str(&plain).filter(|&i| i > 0).collect();
        thai_words(text, |i| at.push(i));
        at.sort_unstable();
        at.dedup();
        at
    }
}

/// Calls `each` with every place where one Thai word ends and the next begins.
fn thai_words(text: &str, mut each: impl FnMut(usize)) {
    let mut start = None;
    for (i, c) in text.char_indices().chain([(text.len(), ' ')]) {
        match (start, crate::thai::is_thai(c)) {
            (None, true) => start = Some(i),
            (Some(s), false) => {
                crate::thai::breaks(&text[s..i], |b| each(s + b));
                start = None;
            }
            _ => {}
        }
    }
}

/// Bytes where the caret may stand: between what people see as letters. A Thai consonant keeps its
/// vowel signs and tone marks.
pub fn letters(text: &str) -> impl Iterator<Item = usize> + '_ {
    icu_segmenter::GraphemeClusterSegmenter::new().segment_str(text)
}

/// Where Ctrl+arrow and a double click stop: the start of every word, run of signs, and run of spaces.
pub fn word_starts(text: &str) -> Vec<usize> {
    let kind = |c: char| match c {
        c if c.is_whitespace() => 0,
        c if c.is_alphanumeric() || c == '_' || is_mark(c) || crate::thai::is_thai(c) => 1,
        _ => 2,
    };
    let mut at = Vec::new();
    let mut last = None;
    for (i, c) in text.char_indices() {
        let k = (kind(c), crate::thai::is_thai(c));
        if last != Some(k) {
            at.push(i);
        }
        last = Some(k);
    }
    thai_words(text, |i| at.push(i));
    at.sort_unstable();
    at.dedup();
    at
}

fn is_flag(c: char) -> bool {
    ('\u{1f1e6}'..='\u{1f1ff}').contains(&c)
}
pub(crate) fn is_mark(c: char) -> bool {
    matches!(c, '\u{0300}'..='\u{036f}' | '\u{0e31}' | '\u{0e34}'..='\u{0e3a}' | '\u{0e47}'..='\u{0e4e}' | '\u{200d}' | '\u{fe00}'..='\u{fe0f}')
}

impl Shaped {
    /// Greedy line filling. A word wider than the box stays whole, as in browsers, unless `cut` says
    /// otherwise.
    pub fn lines(&self, max: f32, nowrap: bool, cut: Cut) -> Vec<Line> {
        if nowrap || self.width <= max + 0.01 {
            let trailing = self.breaks.last().map_or(0.0, |b| b.spaces);
            return vec![Line { start: 0, end: self.glyphs.len() as u32, width: self.width - trailing }];
        }
        let mut lines = Vec::new();
        let (mut start, mut from) = (0u32, 0u32);
        // `fit` is the best break so far on this line.
        let mut fit: Option<(u32, f32)> = None;
        let mut w = 0.0;
        for b in &self.breaks {
            let mut seg: f32 = self.advance(from, b.glyph);
            if w + seg - b.spaces > max + 0.01 {
                if let Some((end, width)) = fit {
                    lines.push(Line { start, end, width });
                    start = end;
                    w = 0.0;
                }
                if cut != Cut::Never && seg - b.spaces > max + 0.01 {
                    // Fill whole lines with as many letters as fit; the rest carries on as usual.
                    let mut g = from;
                    while g < b.glyph {
                        let next = self.next_letter(g, b.glyph);
                        let a = self.advance(g, next);
                        if w + a > max + 0.01 && g > start && self.advance(g, b.glyph) > b.spaces {
                            lines.push(Line { start, end: g, width: w });
                            start = g;
                            w = 0.0;
                        }
                        w += a;
                        g = next;
                    }
                    seg = 0.0;
                }
            }
            w += seg;
            fit = Some((b.glyph, w - b.spaces));
            from = b.glyph;
        }
        if let Some((end, width)) = fit {
            lines.push(Line { start, end, width });
        }
        lines
    }

    pub fn advance(&self, from: u32, to: u32) -> f32 {
        self.glyphs[from as usize..to as usize].iter().map(|g| g.advance).sum()
    }
    /// First glyph of the letter after the one at `g`.
    pub fn next_letter(&self, g: u32, end: u32) -> u32 {
        let c = self.clusters[g as usize];
        (g + 1..end).find(|&i| self.clusters[i as usize] != c && self.glyphs[i as usize].advance > 0.0).unwrap_or(end)
    }
    /// Index of the first glyph that belongs to the text from `byte` on.
    pub fn glyph_at(&self, byte: usize) -> u32 {
        self.clusters.partition_point(|&c| (c as usize) < byte) as u32
    }
    /// Width of the spaces at the end of a range of glyphs.
    pub fn spaces_before(&self, text: &str, from: u32, to: u32) -> f32 {
        (from..to).rev().take_while(|&g| text[self.clusters[g as usize] as usize..].starts_with(' ')).map(|g| self.glyphs[g as usize].advance).sum()
    }
}

/// CSS `white-space: normal`: runs of spaces, tabs and new lines become one space.
///
/// One space stays at either end, because what stands next to it on the line decides whether it counts.
pub fn collapse(s: &crate::Str) -> crate::Str {
    let ws = |c: char| matches!(c, ' ' | '\n' | '\t' | '\r');
    let mut prev = false;
    let clean = s.chars().all(|c| {
        let bad = c != ' ' && ws(c) || (c == ' ' && prev);
        prev = c == ' ';
        !bad
    });
    if clean {
        return s.clone();
    }
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if !ws(c) {
            out.push(c);
        } else if !out.ends_with(' ') {
            out.push(' ');
        }
    }
    out.into()
}

/// Normalises whitespace according to CSS `white-space`.
pub fn collapse_ws(s: &crate::Str, mode: crate::style::WhiteSpace) -> crate::Str {
    use crate::style::WhiteSpace;
    match mode {
        WhiteSpace::Normal | WhiteSpace::NoWrap => collapse(s),
        WhiteSpace::Pre | WhiteSpace::PreWrap => {
            if !s.contains('\r') {
                return s.clone();
            }
            s.replace("\r\n", "\n").replace('\r', "\n").into()
        }
        WhiteSpace::PreLine => {
            let mut out = String::with_capacity(s.len());
            let mut chars = s.chars().peekable();
            while let Some(c) = chars.next() {
                if c == '\r' {
                    if chars.peek() == Some(&'\n') {
                        chars.next();
                    }
                    while out.ends_with(' ') {
                        out.pop();
                    }
                    out.push('\n');
                } else if c == '\n' {
                    while out.ends_with(' ') {
                        out.pop();
                    }
                    out.push('\n');
                } else if c == ' ' || c == '\t' {
                    if !out.ends_with(' ') && !out.ends_with('\n') {
                        out.push(' ');
                    }
                } else {
                    out.push(c);
                }
            }
            out.into()
        }
    }
}

/// Text ready for shaping: trimmed when whitespace is collapsed, and case-transformed.
pub fn display_text<'a>(text: &'a str, ts: &TextStyle) -> std::borrow::Cow<'a, str> {
    let t = if ts.white_space.preserves_spaces() { text } else { text.trim_matches(' ') };
    crate::style::apply_text_transform(t, ts.transform)
}

/// Coverage mask of one glyph.
pub struct Mask {
    pub left: i32,
    pub top: i32,
    pub w: u32,
    pub h: u32,
    pub data: Box<[u8]>,
}

struct Pen {
    r: ab_glyph_rasterizer::Rasterizer,
    k: f32,
    dx: f32,
    dy: f32,
    slant: f32,
    last: ab_glyph_rasterizer::Point,
    start: ab_glyph_rasterizer::Point,
}
impl Pen {
    fn p(&self, x: f32, y: f32) -> ab_glyph_rasterizer::Point {
        ab_glyph_rasterizer::point((x + y * self.slant) * self.k + self.dx, self.dy - y * self.k)
    }
}
impl rustybuzz::ttf_parser::OutlineBuilder for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.last = self.p(x, y);
        self.start = self.last;
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let p = self.p(x, y);
        self.r.draw_line(self.last, p);
        self.last = p;
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (a, p) = (self.p(x1, y1), self.p(x, y));
        self.r.draw_quad(self.last, a, p);
        self.last = p;
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (a, b, p) = (self.p(x1, y1), self.p(x2, y2), self.p(x, y));
        self.r.draw_cubic(self.last, a, b, p);
        self.last = p;
    }
    fn close(&mut self) {
        self.r.draw_line(self.last, self.start);
        self.last = self.start;
    }
}

/// Set in `sub` to lean the letter over, for fonts without an italic of their own.
pub const LEAN: u8 = 4;

/// `sub` is the horizontal position inside a pixel, in quarters, and possibly `LEAN`.
pub fn rasterize(face: &rustybuzz::Face<'static>, id: u16, px: f32, sub: u8) -> Option<Mask> {
    let slant = if sub & LEAN != 0 { 0.25 } else { 0.0 };
    let sub = sub & 3;
    let k = px / face.units_per_em() as f32;
    let b = face.glyph_bounding_box(GlyphId(id))?;
    let fx = sub as f32 / 4.0;
    let left = ((b.x_min as f32 + b.y_min as f32 * slant) * k + fx).floor() as i32;
    let right = ((b.x_max as f32 + b.y_max as f32 * slant) * k + fx).ceil() as i32 + 1;
    let top = (-(b.y_max as f32) * k).floor() as i32;
    let bottom = (-(b.y_min as f32) * k).ceil() as i32 + 1;
    let (w, h) = ((right - left).max(1) as usize, (bottom - top).max(1) as usize);
    let zero = ab_glyph_rasterizer::point(0.0, 0.0);
    let mut pen = Pen { r: ab_glyph_rasterizer::Rasterizer::new(w, h), k, dx: fx - left as f32, dy: -top as f32, slant, last: zero, start: zero };
    face.outline_glyph(GlyphId(id), &mut pen)?;
    let mut data = vec![0u8; w * h].into_boxed_slice();
    pen.r.for_each_pixel(|i, a| {
        if let Some(d) = data.get_mut(i) {
            *d = (a.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
        }
    });
    Some(Mask { left, top, w: w as u32, h: h as u32, data })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::ROOT_TEXT;

    #[test]
    fn thai_breaks_between_words_only() {
        let mut f = Fonts::new(&[]);
        let t = "ภาษาไทยไม่มีช่องว่างระหว่างคำ";
        let s = f.shape(t, &ROOT_TEXT);
        assert!(s.glyphs.iter().all(|g| g.id != 0), "missing Thai glyphs");
        let lines = s.lines(s.width / 2.5, false, Cut::Never);
        assert!(lines.len() >= 3, "{lines:?}");
        assert!(lines.iter().all(|l| l.width <= s.width / 2.5 + 0.02));
        assert_eq!(lines.last().unwrap().end as usize, s.glyphs.len());
        // Nothing narrower than a word: the longest word sets the minimum.
        assert!(s.min_width > 20.0 && s.min_width < s.width / 2.0, "{} of {}", s.min_width, s.width);
    }

    #[test]
    fn thai_marks_do_not_take_width() {
        let mut f = Fonts::new(&[]);
        let a = f.shape("ก", &ROOT_TEXT).width;
        let b = f.shape("กี่", &ROOT_TEXT);
        assert!((a - b.width).abs() < 0.01);
        // The tone mark must sit above the vowel, not on top of it.
        assert!(b.glyphs.iter().any(|g| g.dy != 0.0) || b.glyphs.len() == 3);
    }

    #[test]
    fn long_word_stays_whole_and_spaces_hang() {
        let mut f = Fonts::new(&[]);
        let s = f.shape("aaa incomprehensibilities bb", &ROOT_TEXT);
        let l = s.lines(40.0, false, Cut::Never);
        assert_eq!(l.len(), 3);
        assert!(l[1].width > 40.0);
        assert!((l[1].width - s.min_width).abs() < 0.01);
        assert_eq!(s.lines(40.0, true, Cut::Never).len(), 1);
    }

    #[test]
    fn long_words_can_be_cut() {
        let mut f = Fonts::new(&[]);
        for t in ["aaa incomprehensibilities bb", "กกกกกกกี่กกี้กกกกกำกกก", "https://example.com/a/very/long/path?with=things"] {
            let s = f.shape(t, &ROOT_TEXT);
            let l = s.lines(40.0, false, Cut::BreakWord);
            assert!(l.len() > 3, "{l:?}");
            assert!(l.iter().all(|l| l.width <= 40.02), "{l:?}");
            assert!(l.windows(2).all(|p| p[0].end == p[1].start));
            assert_eq!((l[0].start, l.last().unwrap().end as usize), (0, s.glyphs.len()));
            // Never between a consonant and its marks.
            assert!(l.iter().all(|l| s.glyphs[l.start as usize].advance > 0.0));
        }
        assert!(f.shape("ก", &ROOT_TEXT).lines(1.0, false, Cut::BreakWord).len() == 1);
    }

    #[test]
    fn carets_and_words_in_thai() {
        let at = |t: &str| letters(t).collect::<Vec<_>>();
        // น้ำ is one letter to a reader; เ is written on its own.
        assert_eq!(at("น้ำ"), [0, 9]);
        assert_eq!(at("เก็บ"), [0, 3, 9, 12]);
        assert_eq!(at("กี่a"), [0, 9, 10]);
        let words = |t: &'static str| {
            let mut w = word_starts(t);
            w.push(t.len());
            w.windows(2).map(|p| &t[p[0]..p[1]]).collect::<Vec<_>>()
        };
        assert_eq!(words("ซื้อน้ำดื่ม 2 ขวด, ok!"), ["ซื้อ", "น้ำ", "ดื่ม", " ", "2", " ", "ขวด", ",", " ", "ok", "!"]);
    }

    #[test]
    fn ascii_shortcut_agrees_with_the_full_breaker() {
        let mut f = Fonts::new(&[]);
        for t in ["one two  three", "end. Next", "v0.1, 2.50 ,x .y a.b", "x"] {
            let full: Vec<usize> = f.segmenter.segment_str(t).filter(|&i| i > 0).collect();
            let s = f.shape_now(t, &ROOT_TEXT);
            let mine: Vec<usize> = s.breaks.iter().map(|b| b.glyph as usize).collect();
            assert_eq!(mine, full, "{t}");
        }
    }

    #[test]
    fn signs_come_from_the_extra_fonts() {
        let mut f = Fonts::new(&[]);
        for c in ["✓", "↻", "★", "→", "⋮"] {
            assert_ne!(f.shape(c, &ROOT_TEXT).glyphs[0].id, 0, "{c}");
        }
    }

    #[test]
    fn letters_nobody_built_in_come_from_the_system() {
        let mut f = Fonts::new(&[]);
        if f.system_font('中', false).is_none() || f.system_font('😀', true).is_none() {
            return eprintln!("this computer has no fonts to test this with");
        }
        let s = f.shape("ก中😀 a", &ROOT_TEXT);
        let faces: Vec<u8> = s.glyphs.iter().map(|g| g.face).collect();
        assert!(s.glyphs.iter().all(|g| g.id != 0) && faces[0] == faces[3] && faces[0] == faces[4] && faces[1] != faces[0] && faces[2] != faces[1], "{faces:?}");
        // One sign to a reader, one glyph from the font: a family, a flag, a hand with a skin colour.
        for t in ["👨\u{200d}👩\u{200d}👧", "🇹🇭", "👍🏽", "❤\u{fe0f}"] {
            // The font of Windows makes a family from one glyph for each person, and a flag from two letters.
            if cfg!(windows) && t.starts_with(['👨', '🇹']) {
                continue;
            }
            let s = f.shape(t, &ROOT_TEXT);
            assert_eq!(s.glyphs.iter().filter(|g| g.advance > 0.0).count(), 1, "{t} {:?}", s.glyphs);
            assert!(f.is_color(s.glyphs[0].face));
        }
        // Letters written from right to left keep their places in order.
        let s = f.shape("שלום abc", &ROOT_TEXT);
        assert!(s.clusters.windows(2).all(|w| w[0] <= w[1]));
        // Asking for what no font has must not look through all of them every time.
        let c = '\u{e123}';
        let hit = f.system_font(c, false);
        assert_eq!(f.found.get(&(c, false)), Some(&hit));
        // An answer that no search gives, so it can only come from what was remembered.
        f.found.insert((c, false), Some(u8::MAX));
        assert_eq!(f.system_font(c, false), Some(u8::MAX));
    }

    #[test]
    fn whitespace_collapses() {
        assert_eq!(&*collapse(&"  a \n b ".into()), " a b ");
        assert_eq!(&*collapse(&"a b".into()), "a b");
    }
}
