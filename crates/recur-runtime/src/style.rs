//! Styles. The compiler turns CSS files into the static tables below; the runtime only picks which
//! rules apply to a node and stores each distinct result once.
use taffy::prelude::{Dimension, LengthPercentage, LengthPercentageAuto};
use taffy::prelude::{FromFr, FromLength, FromPercent, TaffyAuto, TaffyFitContent, TaffyGridLine, TaffyGridSpan, TaffyMaxContent, TaffyMinContent};
use taffy::style::{AlignContent, AlignItems, BoxSizing, Display, FlexDirection, FlexWrap, GridAutoFlow, GridPlacement, GridTemplateArea, GridTemplateAreas, GridTemplateComponent, GridTemplateRepetition, MaxTrackSizingFunction, MinTrackSizingFunction, Overflow, Position, RepetitionCount, TrackSizingFunction};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Tag {
    Body, Div, Span, P, H1, H2, H3, H4, H5, H6, Button, Section, Header, Footer, Main, Nav, Article, Aside, Label,
    Form, Strong, B, Em, I, Small, Code, Br, Img, Svg, Input, Textarea,
    Ul, Ol, Li, Hr, Pre,
    /// `<input type="checkbox">`. Selectors see it as `input`.
    Checkbox,
    /// `<input type="radio">`. Selectors see it as `input`.
    Radio,
    /// `<input type="range">`. Selectors see it as `input`.
    Range,
    /// `<VirtualList>`. Selectors see it as `div`.
    List,
    /// A run of text. Never matched by a selector.
    Text,
}

impl Tag {
    /// Part of a line of text by default, like a word.
    fn flows(self) -> bool {
        matches!(self, Tag::Span | Tag::Label | Tag::Strong | Tag::B | Tag::Em | Tag::I | Tag::Small | Tag::Code)
    }
    /// Sits in a line of text as one piece by default, like a big letter.
    fn is_piece(self) -> bool {
        matches!(self, Tag::Button | Tag::Img | Tag::Svg | Tag::Input | Tag::Textarea | Tag::Checkbox | Tag::Radio | Tag::Range)
    }
    /// Has a text buffer that can be typed into.
    pub fn is_edit(self) -> bool {
        matches!(self, Tag::Input | Tag::Textarea)
    }
    pub fn selector(self) -> Tag {
        match self { Tag::Checkbox | Tag::Radio | Tag::Range => Tag::Input, Tag::List => Tag::Div, t => t }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Len {
    Auto,
    Px(f32),
    /// 0..1
    Pct(f32),
    Vw(f32),
    Vh(f32),
    /// Linear combination `px + pct * basis + vw * viewport_w + vh * viewport_h`.
    Calc(f32, f32, f32, f32),
    /// `fit-content`, only for width and height.
    Fit,
}

/// 0xAARRGGBB, not premultiplied.
pub type Color = u32;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum BorderPaint {
    Current,
    Rgba(Color),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BorderStyle { None, Solid, Dashed, Dotted }

/// `list-style`: what stands to the left of `<li>`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Marker { None, Disc, Decimal }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TextTransform { None, Uppercase, Lowercase, Capitalize }

/// Applies CSS `text-transform`. Returns `Cow::Borrowed` with zero allocation for `None`.
pub fn apply_text_transform(text: &str, mode: TextTransform) -> std::borrow::Cow<'_, str> {
    use std::borrow::Cow;
    match mode {
        TextTransform::None => Cow::Borrowed(text),
        TextTransform::Uppercase => Cow::Owned(text.to_uppercase()),
        TextTransform::Lowercase => Cow::Owned(text.to_lowercase()),
        TextTransform::Capitalize => {
            let mut out = String::with_capacity(text.len());
            let mut start = true;
            for ch in text.chars() {
                if ch.is_alphanumeric() {
                    if start {
                        for u in ch.to_uppercase() {
                            out.push(u);
                        }
                        start = false;
                    } else {
                        out.push(ch);
                    }
                } else {
                    // These stand inside a word, as in don't.
                    start |= !matches!(ch, '\'' | '\u{2019}' | '.' | '_') && !crate::text::is_mark(ch);
                    out.push(ch);
                }
            }
            Cow::Owned(out)
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WhiteSpace { Normal, NoWrap, Pre, PreWrap, PreLine }
impl WhiteSpace {
    pub fn wraps(self) -> bool {
        matches!(self, WhiteSpace::Normal | WhiteSpace::PreWrap | WhiteSpace::PreLine)
    }
    pub fn preserves_newlines(self) -> bool {
        matches!(self, WhiteSpace::Pre | WhiteSpace::PreWrap | WhiteSpace::PreLine)
    }
    pub fn preserves_spaces(self) -> bool {
        matches!(self, WhiteSpace::Pre | WhiteSpace::PreWrap)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Align { Normal, Start, End, FlexStart, FlexEnd, Center, Baseline, Stretch, SpaceBetween, SpaceAround, SpaceEvenly }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Disp { Block, Flex, Grid, None, Inline, InlineBlock, InlineFlex, InlineGrid }
/// How a box takes part in its parent.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Outer { Block, Inline, Piece }
/// `overflow-wrap`: whether a word wider than its box may be cut.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cut { Never, BreakWord, Anywhere }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fit { Fill, Contain, Cover, None, ScaleDown }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Dir { Row, RowReverse, Column, ColumnReverse }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wrap { NoWrap, Wrap, WrapReverse }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Over { Visible, Hidden, Auto, Scroll }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum LineHeight { Normal, Times(f32), Px(f32) }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TextAlign { Left, Center, Right }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cursor {
    /// An arrow, or an I-beam over text that can be selected.
    Auto, Default, Pointer, Text, Move, NotAllowed, Grab, Grabbing, ColResize, RowResize,
}
/// `position`
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Place { Static, Relative, Absolute, Fixed, Sticky }

/// One size in `grid-template-columns` and the like.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Size { Len(Len), Fr(f32), Auto, MinContent, MaxContent, FitContent(Len) }
/// `minmax(a, b)`; a single size stands for both.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Track(pub Size, pub Size);
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Repeat { Times(u16), Fill, Fit }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tracks { One(Track), Repeat(Repeat, &'static [Track]) }
/// Where an item starts or ends in a grid.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum GridLine { Auto, Line(i16), Span(u16), Area(&'static str) }
/// A named part of a grid: name, first row, row after, first column, column after. They count from 1.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Area(pub &'static str, pub u16, pub u16, pub u16, pub u16);

/// One shadow of `box-shadow`, in CSS pixels.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Shadow { pub inset: bool, pub x: f32, pub y: f32, pub blur: f32, pub spread: f32, pub color: BorderPaint }

/// One shadow of `text-shadow`, in CSS pixels.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct TextShadow { pub x: f32, pub y: f32, pub blur: f32, pub color: BorderPaint }

/// `transform`: pixels and parts of the own size sideways, the same downwards, scale, and degrees to the
/// right. Only `<svg>` can turn.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Shift { pub x: [f32; 2], pub y: [f32; 2], pub scale: f32, pub turn: f32 }
impl Shift {
    pub const NONE: Shift = Shift { x: [0.0; 2], y: [0.0; 2], scale: 1.0, turn: 0.0 };
}

/// Colours that run into each other, as `background`. Colours without a place are spread evenly. `oklab` says how they are mixed.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Gradient { pub shape: Run, pub stops: &'static [Stop], pub repeat: bool, pub oklab: bool }
pub type Stop = (BorderPaint, Option<Len>);
/// `g` with more colours at its end. Each different one is made once and kept.
fn with_stops(g: &'static [Gradient], more: &'static [Stop]) -> &'static [Gradient] {
    thread_local!(static MADE: std::cell::RefCell<std::collections::HashMap<(usize, usize), &'static [Gradient]>> = Default::default());
    let [one] = g else { return g };
    MADE.with_borrow_mut(|m| *m.entry((g.as_ptr() as usize, more.as_ptr() as usize)).or_insert_with(|| Vec::leak(vec![Gradient { stops: Vec::leak([one.stops, more].concat()), ..*one }])))
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Run {
    /// Degrees; 0 is up, 90 to the right.
    Angle(f32),
    /// `to bottom right`: whether to the right, and whether down.
    Corner(bool, bool),
    /// From a point outwards: whether round, how far, and the point.
    Radial(bool, Reach, [Len; 2]),
    /// Around a point clockwise: starting angle in degrees (0 is up), and the center point.
    Conic(f32, [Len; 2]),
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Reach { ClosestSide, FarthestSide, ClosestCorner, FarthestCorner, Size(Len, Len) }

/// One part of `@keyframes`. `at` runs from 0 to 1; `ease` leads from here to the next part.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Frame { pub at: f32, pub decls: &'static [Decl], pub props: &'static [Prop], pub ease: Option<Ease> }
/// `@keyframes`, sorted by time, and all it changes.
#[derive(Debug)]
pub struct Keyframes { pub frames: &'static [Frame], pub props: &'static [Prop] }
impl PartialEq for Keyframes {
    fn eq(&self, o: &Keyframes) -> bool {
        std::ptr::eq(self, o)
    }
}
/// One `animation`. Times are in milliseconds.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Anim {
    pub keys: &'static Keyframes,
    pub time: f32,
    pub delay: f32,
    pub ease: Ease,
    /// How often; may be infinite.
    pub times: f32,
    /// Bit 0: backwards first. Bit 1: every other time the other way.
    pub turn: u8,
    /// Bit 0: looks like the start before it begins. Bit 1: stays as it is at the end.
    pub fill: u8,
    pub paused: bool,
}

/// A condition of `@media`. Sizes are in pixels, both ends included.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cond { Width(f32, f32), Height(f32, f32), Landscape(bool), Calm(bool), Dark(bool) }
impl Cond {
    pub fn holds(self, (w, h): (f32, f32), calm: bool, dark: bool) -> bool {
        match self {
            Cond::Width(a, b) => a <= w && w <= b,
            Cond::Height(a, b) => a <= h && h <= b,
            Cond::Landscape(on) => (w > h) == on,
            Cond::Calm(on) => calm == on,
            Cond::Dark(on) => dark == on,
        }
    }
}

/// How a transition moves on.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ease {
    Linear,
    Bezier(f32, f32, f32, f32),
    /// How many steps, and when it jumps: 0 at the end of each, 1 at the start, 2 neither first nor
    /// last, 3 both.
    Steps(u16, u8),
}
impl Ease {
    pub const EASE: Ease = Ease::Bezier(0.25, 0.1, 0.25, 1.0);
    /// From time (0..1) to how far along it is.
    pub fn at(self, t: f32) -> f32 {
        let (x1, y1, x2, y2) = match self {
            Ease::Linear => return t,
            Ease::Steps(n, jump) => {
                let (n, t) = (n as f32, t.clamp(0.0, 1.0));
                let k = (t * n + 1e-4).floor();
                return match jump { 0 => k / n, 1 => (k + 1.0) / n, 2 => k / (n - 1.0).max(1.0), _ => (k + 1.0) / (n + 1.0) }.min(1.0);
            }
            Ease::Bezier(a, b, c, d) => (a, b, c, d),
        };
        if t <= 0.0 || t >= 1.0 {
            return t.clamp(0.0, 1.0);
        }
        let curve = |a: f32, b: f32, s: f32| ((1.0 - 3.0 * b + 3.0 * a) * s + (3.0 * b - 6.0 * a)) * s * s + 3.0 * a * s;
        let (mut lo, mut hi) = (0.0f32, 1.0f32);
        for _ in 0..24 {
            let mid = (lo + hi) / 2.0;
            if curve(x1, x2, mid) < t { lo = mid } else { hi = mid }
        }
        curve(y1, y2, (lo + hi) / 2.0)
    }
}

/// What a transition can change smoothly. Shorthands such as `padding` cover all their sides.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Prop {
    Color, Background, BorderColor, BorderWidth, Radius, Outline, Opacity, Transform, Shadow, Accent,
    Width, Height, MinWidth, MinHeight, MaxWidth, MaxHeight, Margin, Padding, Inset, Gap, Flex, FontSize, LetterSpacing, LineHeight,
    All,
}
pub const PROPS: [Prop; 24] = [
    Prop::Color, Prop::Background, Prop::BorderColor, Prop::BorderWidth, Prop::Radius, Prop::Outline, Prop::Opacity, Prop::Transform, Prop::Shadow, Prop::Accent,
    Prop::Width, Prop::Height, Prop::MinWidth, Prop::MinHeight, Prop::MaxWidth, Prop::MaxHeight, Prop::Margin, Prop::Padding, Prop::Inset, Prop::Gap, Prop::Flex, Prop::FontSize, Prop::LetterSpacing, Prop::LineHeight,
];
/// `transition` of one property: what, how long, after how long (both in milliseconds), and how.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Trans { pub prop: Prop, pub time: f32, pub delay: f32, pub ease: Ease }

/// One CSS declaration after shorthands are expanded. Sides are 0 top, 1 right, 2 bottom, 3 left;
/// corners are 0 top-left, 1 top-right, 2 bottom-right, 3 bottom-left.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Decl {
    Display(Disp), FlexDirection(Dir), FlexWrap(Wrap),
    JustifyContent(Align), AlignItems(Align), AlignContent(Align), AlignSelf(Option<Align>),
    FlexGrow(f32), FlexShrink(f32), FlexBasis(Len),
    RowGap(Len), ColumnGap(Len),
    Width(Len), Height(Len), MinWidth(Len), MinHeight(Len), MaxWidth(Len), MaxHeight(Len),
    Margin(u8, Len), Padding(u8, Len),
    BorderWidth(u8, f32), BorderStyle(u8, BorderStyle), BorderColor(u8, BorderPaint), Radius(u8, f32),
    Background(Color), Color(Color),
    FontSize(f32), FontWeight(u16), FontFamily(u8), LineHeight(LineHeight), LetterSpacing(f32),
    TextAlign(TextAlign), WhiteSpace(WhiteSpace), TextTransform(TextTransform), TextShadow(&'static [TextShadow]), Ellipsis(bool),
    OverflowX(Over), OverflowY(Over), BorderBox(bool), Cursor(Cursor),
    OutlineWidth(f32), OutlineStyle(BorderStyle), OutlineColor(BorderPaint), OutlineOffset(f32),
    ObjectFit(Fit), Italic(bool), Decoration(u8), BreakWord(Cut), Accent(Color),
    AspectRatio(Option<f32>), Visible(bool), ListStyle(Marker),
    Position(Place), Inset(u8, Len), ZIndex(Option<i32>), Opacity(f32), Transform(&'static Shift), BoxShadow(&'static [Shadow]),
    GridColumns(&'static [Tracks]), GridRows(&'static [Tracks]), GridAutoColumns(&'static [Track]), GridAutoRows(&'static [Track]),
    /// Bit 0: columns first. Bit 1: dense.
    GridFlow(u8),
    /// Rows, columns, and the named parts.
    GridAreas(u16, u16, &'static [Area]),
    GridColumn(u8, GridLine), GridRow(u8, GridLine), JustifyItems(Align), JustifySelf(Option<Align>),
    TransitionProperty(&'static [Prop]), TransitionTime(&'static [f32]), TransitionDelay(&'static [f32]), TransitionEase(&'static [Ease]),
    AnimName(&'static [Option<&'static Keyframes>]), AnimTime(&'static [f32]), AnimDelay(&'static [f32]), AnimEase(&'static [Ease]), AnimTimes(&'static [f32]),
    AnimTurn(&'static [u8]), AnimFill(&'static [u8]), AnimPaused(&'static [bool]),
    Gradients(&'static [Gradient]),
    /// More of what the declaration before it began: shadows, and colours of a gradient.
    MoreShadows(&'static [Shadow]), Stops(&'static [Stop]),
    PointerEvents(bool), UserSelect(Select), ScrollStays(bool),
    /// `app-region`: 0 none, 1 drag, 2 no-drag.
    Region(u8),
    /// Flex/grid item ordering (`order`).
    Order(i32),
    /// Scoped CSS custom property assignment `(var_id, val_id)`.
    SetVar(u16, u16),
    /// Declaration resolved against scoped CSS custom properties `(var_ids, &[(val_ids, decls)])`.
    VarDecl(&'static [u16], &'static [(&'static [u16], &'static [Decl])]),
    /// `letter-spacing` in letters of its own size.
    LetterEm(f32),
    /// Margin in letters of its own size, and letters measured by those around; only the built-in rules use them.
    MarginEm(u8, f32), FontEm(f32),
    /// This box is ticked; only the built-in rules use it.
    Ticked,
}

/// `user-select`
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Select { Auto, None, Text, All }

/// Bits of `Decl::Decoration`.
pub const UNDERLINE: u8 = 1;
pub const LINE_THROUGH: u8 = 2;

pub const HOVER: u8 = 1;
pub const ACTIVE: u8 = 2;
pub const DISABLED: u8 = 4;
pub const FOCUS: u8 = 8;
pub const FOCUS_VISIBLE: u8 = 16;
pub const FOCUS_WITHIN: u8 = 32;
pub const CHECKED: u8 = 64;

/// How two parts of a selector relate (`a b`, `a > b`, `a + b`, `a ~ b`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Comb { Desc, Child, Next, Later }

/// Structural and negation pseudo-classes on one part of a selector.
#[derive(Clone, Copy, Debug)]
pub enum Check {
    First,
    Last,
    Only,
    Empty,
    /// `An + B` counted from the first element child (1-based).
    Nth(i16, i16),
    /// `An + B` counted from the last element child (1-based).
    NthLast(i16, i16),
    Not(&'static Compound),
}

/// `button.primary:hover` and the like. All parts must match.
#[derive(Clone, Copy, Debug)]
pub struct Compound {
    pub tag: Option<Tag>,
    pub classes: &'static [u16],
    pub states: u8,
    pub checks: &'static [Check],
}

/// `parts` is in source order; `comb[i]` says how `parts[i + 1]` relates to `parts[i]`.
#[derive(Clone, Copy, Debug)]
pub struct Rule {
    pub parts: &'static [Compound],
    pub comb: &'static [Comb],
    pub decls: &'static [Decl],
    /// Which `@media` it is in, counted from 1. 0 for none.
    pub media: u8,
}

/// Everything the compiler produced from CSS. Rules are sorted: later ones win.
pub struct Sheet {
    pub rules: &'static [Rule],
    /// Sorted, so that class names computed at run time can be looked up.
    pub class_names: &'static [(&'static str, u16)],
    /// States used left of a combinator (`.card:hover .title`): a change there restyles descendants.
    pub outer_states: u8,
    /// Whether any rule uses structural pseudo-classes (`:first-child`, `:nth-child`, `:empty`, ...) or sibling combinators (`+`, `~`).
    pub has_structural: bool,
    /// Each `@media`: one of its lists has to hold, and in it everything.
    pub media: &'static [&'static [&'static [Cond]]],
    /// `color-scheme`: 0 light, 1 whichever the system has, 2 dark. For what no rule of the app says.
    pub scheme: u8,
}
impl Sheet {
    /// Whether the app looks different when the system is dark.
    pub fn minds_dark(&self) -> bool {
        self.scheme == 1 || self.media.iter().any(|m| m.iter().any(|a| a.iter().any(|c| matches!(c, Cond::Dark(_)))))
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct TextStyle {
    pub size: f32,
    pub weight: u16,
    pub family: u8,
    pub white_space: WhiteSpace,
    pub align: TextAlign,
    pub line_height: LineHeight,
    pub letter_spacing: f32,
    pub color: Color,
    pub italic: bool,
    pub decoration: u8,
    pub cut: Cut,
    pub transform: TextTransform,
    pub text_shadows: &'static [TextShadow],
}

impl TextStyle {
    pub fn same_metrics(&self, o: &TextStyle) -> bool {
        TextStyle { color: o.color, align: o.align, decoration: o.decoration, italic: o.italic, text_shadows: o.text_shadows, ..*self } == *o
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Computed {
    pub layout: taffy::Style,
    pub text: TextStyle,
    pub background: Color,
    pub border_width: [f32; 4],
    pub border_style: [BorderStyle; 4],
    pub border_color: [Color; 4],
    pub radius: [f32; 4],
    pub scroll: [bool; 2],
    pub clip: [bool; 2],
    pub cursor: Cursor,
    pub uses_viewport: bool,
    pub outer: Outer,
    /// Width, distance from the box, colour. No width means no outline.
    pub outline: (f32, f32, Color),
    pub outline_style: BorderStyle,
    pub fit: Fit,
    /// `accent-color`: what a ticked box is filled with.
    pub accent: Color,
    /// `visibility`: inherited; hidden boxes keep their layout space but are not painted or hit.
    pub visible: bool,
    /// `list-style`: inherited, so that `<ul>` decides for its `<li>`.
    pub marker: Marker,
    /// `text-overflow: ellipsis`
    pub ellipsis: bool,
    pub place: Place,
    pub z: Option<i32>,
    pub opacity: f32,
    pub shift: Shift,
    pub shadows: Vec<Shadow>,
    pub transitions: Vec<Trans>,
    pub animations: Vec<Anim>,
    /// Drawn over `background`, the first on top.
    pub gradients: &'static [Gradient],
    /// Whether the pointer can meet it (`pointer-events`).
    pub hits: bool,
    /// Scrolling that starts inside never moves a box around it (`overscroll-behavior`).
    pub scroll_stays: bool,
    /// `app-region`: whether it moves the window.
    pub region: u8,
    /// Flex/grid item ordering (`order`).
    pub order: i32,
    /// Scoped CSS custom properties inherited from ancestors (`None` when unused — zero heap cost).
    pub vars: Option<std::rc::Rc<[(u16, u16)]>>,
    pub select: Select,
    /// Drawn on its own, after or before the plain content of the page.
    pub layer: bool,
    /// Layers inside it stay together (a stacking context).
    pub context: bool,
    /// While it changes smoothly, a node has a style of its own: its serial number. Otherwise 0.
    pub own: u32,
}

impl Computed {
    pub fn out_of_flow(&self) -> bool {
        matches!(self.place, Place::Absolute | Place::Fixed)
    }
    /// Whether children could look different under `o`.
    pub fn same_for_children(&self, o: &Computed) -> bool {
        self.text == o.text && self.cursor == o.cursor && self.accent == o.accent && self.hits == o.hits && self.select == o.select && self.visible == o.visible && self.marker == o.marker && self.layout.display == o.layout.display && self.vars == o.vars
    }
    /// How far shadows and the ring around it reach out of the box.
    pub fn reach(&self) -> f32 {
        let ring = if self.outline.0 > 0.0 { self.outline.0 + self.outline.1.max(0.0) + 1.0 } else { 0.0 };
        let text = self.text.text_shadows.iter().map(|s| s.blur * 1.5 + s.x.abs().max(s.y.abs())).fold(ring, f32::max);
        self.shadows.iter().filter(|s| !s.inset).map(|s| s.blur * 1.5 + s.spread.max(0.0) + s.x.abs().max(s.y.abs())).fold(text, f32::max)
    }
}

/// Finds out whether a property differs, and mixes it: `t` runs from 0 (`a`) to 1 (`b`).
pub fn differs(p: Prop, a: &Computed, b: &Computed) -> bool {
    match p {
        Prop::Color => a.text.color != b.text.color,
        Prop::Background => a.background != b.background,
        Prop::BorderColor => a.border_color != b.border_color,
        Prop::BorderWidth => a.border_width != b.border_width,
        Prop::Radius => a.radius != b.radius,
        Prop::Outline => a.outline != b.outline,
        Prop::Opacity => a.opacity != b.opacity,
        Prop::Transform => a.shift != b.shift,
        Prop::Shadow => a.shadows != b.shadows,
        Prop::Accent => a.accent != b.accent,
        Prop::Width => a.layout.size.width != b.layout.size.width,
        Prop::Height => a.layout.size.height != b.layout.size.height,
        Prop::MinWidth => a.layout.min_size.width != b.layout.min_size.width,
        Prop::MinHeight => a.layout.min_size.height != b.layout.min_size.height,
        Prop::MaxWidth => a.layout.max_size.width != b.layout.max_size.width,
        Prop::MaxHeight => a.layout.max_size.height != b.layout.max_size.height,
        Prop::Margin => a.layout.margin != b.layout.margin,
        Prop::Padding => a.layout.padding != b.layout.padding,
        Prop::Inset => a.layout.inset != b.layout.inset,
        Prop::Gap => a.layout.gap != b.layout.gap,
        Prop::Flex => a.layout.flex_grow != b.layout.flex_grow || a.layout.flex_shrink != b.layout.flex_shrink || a.layout.flex_basis != b.layout.flex_basis,
        Prop::FontSize => a.text.size != b.text.size,
        Prop::LetterSpacing => a.text.letter_spacing != b.text.letter_spacing,
        Prop::LineHeight => a.text.line_height != b.text.line_height,
        Prop::All => false,
    }
}

fn num(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
/// Colours mix with their alpha taken into account, so that a clear colour does not darken the way.
pub fn mix_color(a: Color, b: Color, t: f32) -> Color {
    let part = |c: Color, s: u32| (c >> s & 255) as f32;
    let (x, y) = (part(a, 24), part(b, 24));
    let alpha = num(x, y, t).clamp(0.0, 255.0);
    if alpha <= 0.0 {
        return 0;
    }
    let ch = |s: u32| ((num(part(a, s) * x, part(b, s) * y, t) / alpha).round().clamp(0.0, 255.0) as u32) << s;
    (alpha.round() as u32) << 24 | ch(16) | ch(8) | ch(0)
}
/// Lengths of the same kind mix. Anything else, like `auto`, cannot.
fn mix_len(a: LengthPercentageAuto, b: LengthPercentageAuto, t: f32) -> Option<LengthPercentageAuto> {
    use taffy::style::ExpandedLengthPercentageAuto::*;
    Some(match (a.expand(), b.expand()) {
        (Length(a), Length(b)) => LengthPercentageAuto::length(num(a, b, t)),
        (Percent(a), Percent(b)) => LengthPercentageAuto::percent(num(a, b, t)),
        // Nothing is nothing in either unit.
        (Length(a), Percent(b)) if a == 0.0 => LengthPercentageAuto::percent(b * t),
        (Percent(a), Length(b)) if b == 0.0 => LengthPercentageAuto::percent(a * (1.0 - t)),
        (Percent(a), Length(b)) if a == 0.0 => LengthPercentageAuto::length(b * t),
        (Length(a), Percent(b)) if b == 0.0 => LengthPercentageAuto::length(a * (1.0 - t)),
        _ => return None,
    })
}
fn mix_dim(a: Dimension, b: Dimension, t: f32) -> Option<Dimension> {
    use taffy::style::ExpandedDimension::*;
    let plain = |d: Dimension| match d.expand() { Length(v) => Some(LengthPercentageAuto::length(v)), Percent(v) => Some(LengthPercentageAuto::percent(v)), _ => None };
    mix_len(plain(a)?, plain(b)?, t).map(Dimension::from)
}
fn mix_lp(a: LengthPercentage, b: LengthPercentage, t: f32) -> LengthPercentage {
    use taffy::style::ExpandedLengthPercentageAuto::*;
    match mix_len(a.into(), b.into(), t).map(|v| v.expand()) {
        Some(Length(v)) => LengthPercentage::length(v.max(0.0)),
        Some(Percent(v)) => LengthPercentage::percent(v.max(0.0)),
        _ => b,
    }
}
fn sides<T: Copy>(a: taffy::Rect<T>, b: taffy::Rect<T>, f: impl Fn(T, T) -> T) -> taffy::Rect<T> {
    taffy::Rect { left: f(a.left, b.left), right: f(a.right, b.right), top: f(a.top, b.top), bottom: f(a.bottom, b.bottom) }
}
fn same_line(a: LineHeight, b: LineHeight, t: f32) -> Option<LineHeight> {
    match (a, b) {
        (LineHeight::Times(a), LineHeight::Times(b)) => Some(LineHeight::Times(num(a, b, t))),
        (LineHeight::Px(a), LineHeight::Px(b)) => Some(LineHeight::Px(num(a, b, t))),
        _ => None,
    }
}

/// Whether there is a way between two values. `width: auto` for example can only jump.
pub fn can_mix(p: Prop, a: &Computed, b: &Computed) -> bool {
    let (x, y) = (&a.layout, &b.layout);
    let len = |a, b| mix_len(a, b, 0.5).is_some();
    match p {
        Prop::Width => mix_dim(x.size.width, y.size.width, 0.5).is_some(),
        Prop::Height => mix_dim(x.size.height, y.size.height, 0.5).is_some(),
        Prop::MinWidth => len(x.min_size.width, y.min_size.width),
        Prop::MinHeight => len(x.min_size.height, y.min_size.height),
        Prop::MaxWidth => len(x.max_size.width, y.max_size.width),
        Prop::MaxHeight => len(x.max_size.height, y.max_size.height),
        Prop::LineHeight => same_line(a.text.line_height, b.text.line_height, 0.5).is_some(),
        Prop::Shadow => a.shadows.iter().zip(&b.shadows).all(|(a, b)| a.inset == b.inset),
        _ => true,
    }
}

/// Puts the value between `a` and `b` into `out`.
pub fn mix(p: Prop, a: &Computed, b: &Computed, t: f32, out: &mut Computed) {
    let color = |a, b| mix_color(a, b, t);
    let n = |a, b| num(a, b, t);
    let size = |a, b| num(a, b, t).max(0.0);
    let len = |a: LengthPercentageAuto, b: LengthPercentageAuto| mix_len(a, b, t).unwrap_or(b);
    match p {
        Prop::Color => out.text.color = color(a.text.color, b.text.color),
        Prop::Background => out.background = color(a.background, b.background),
        Prop::BorderColor => out.border_color = std::array::from_fn(|i| color(a.border_color[i], b.border_color[i])),
        Prop::BorderWidth => {
            out.border_width = std::array::from_fn(|i| size(a.border_width[i], b.border_width[i]));
            let w = out.border_width.map(LengthPercentage::length);
            out.layout.border = taffy::Rect { top: w[0], right: w[1], bottom: w[2], left: w[3] };
        }
        Prop::Radius => out.radius = std::array::from_fn(|i| size(a.radius[i], b.radius[i])),
        Prop::Outline => {
            // A ring that comes or goes keeps the colour it has when it is there.
            let (x, y) = (if a.outline.0 == 0.0 { (0.0, b.outline.1, b.outline.2 & 0xff_ffff) } else { a.outline }, if b.outline.0 == 0.0 { (0.0, a.outline.1, a.outline.2 & 0xff_ffff) } else { b.outline });
            out.outline = (size(x.0, y.0), n(x.1, y.1), color(x.2, y.2));
        }
        Prop::Opacity => out.opacity = n(a.opacity, b.opacity).clamp(0.0, 1.0),
        Prop::Transform => {
            let (a, b) = (a.shift, b.shift);
            out.shift = Shift { x: [n(a.x[0], b.x[0]), n(a.x[1], b.x[1])], y: [n(a.y[0], b.y[0]), n(a.y[1], b.y[1])], scale: size(a.scale, b.scale), turn: n(a.turn, b.turn) };
        }
        Prop::Shadow => {
            let none = |s: &Shadow| Shadow { x: 0.0, y: 0.0, blur: 0.0, spread: 0.0, color: BorderPaint::Rgba(0), ..*s };
            out.shadows = (0..a.shadows.len().max(b.shadows.len())).map(|i| {
                let (x, y) = match (a.shadows.get(i), b.shadows.get(i)) { (Some(x), Some(y)) => (*x, *y), (Some(x), None) => (*x, none(x)), (None, Some(y)) => (none(y), *y), _ => unreachable!() };
                let paint = |c| match c { BorderPaint::Rgba(c) => c, BorderPaint::Current => 0 };
                Shadow { inset: y.inset, x: n(x.x, y.x), y: n(x.y, y.y), blur: size(x.blur, y.blur), spread: n(x.spread, y.spread), color: BorderPaint::Rgba(color(paint(x.color), paint(y.color))) }
            }).collect();
        }
        Prop::Accent => out.accent = color(a.accent, b.accent),
        Prop::Width => out.layout.size.width = mix_dim(a.layout.size.width, b.layout.size.width, t).unwrap_or(b.layout.size.width),
        Prop::Height => out.layout.size.height = mix_dim(a.layout.size.height, b.layout.size.height, t).unwrap_or(b.layout.size.height),
        Prop::MinWidth => out.layout.min_size.width = len(a.layout.min_size.width, b.layout.min_size.width),
        Prop::MinHeight => out.layout.min_size.height = len(a.layout.min_size.height, b.layout.min_size.height),
        Prop::MaxWidth => out.layout.max_size.width = len(a.layout.max_size.width, b.layout.max_size.width),
        Prop::MaxHeight => out.layout.max_size.height = len(a.layout.max_size.height, b.layout.max_size.height),
        Prop::Margin => out.layout.margin = sides(a.layout.margin, b.layout.margin, len),
        Prop::Inset => out.layout.inset = sides(a.layout.inset, b.layout.inset, len),
        Prop::Padding => out.layout.padding = sides(a.layout.padding, b.layout.padding, |a, b| mix_lp(a, b, t)),
        Prop::Gap => out.layout.gap = taffy::Size { width: mix_lp(a.layout.gap.width, b.layout.gap.width, t), height: mix_lp(a.layout.gap.height, b.layout.gap.height, t) },
        Prop::Flex => {
            out.layout.flex_grow = size(a.layout.flex_grow, b.layout.flex_grow);
            out.layout.flex_shrink = size(a.layout.flex_shrink, b.layout.flex_shrink);
            out.layout.flex_basis = mix_dim(a.layout.flex_basis, b.layout.flex_basis, t).unwrap_or(b.layout.flex_basis);
        }
        Prop::FontSize => out.text.size = size(a.text.size, b.text.size),
        Prop::LetterSpacing => out.text.letter_spacing = n(a.text.letter_spacing, b.text.letter_spacing),
        Prop::LineHeight => out.text.line_height = same_line(a.text.line_height, b.text.line_height, t).unwrap_or(b.text.line_height),
        Prop::All => {}
    }
}

const fn compound(tag: Tag) -> [Compound; 1] {
    [Compound { tag: Some(tag), classes: &[], states: 0, checks: &[] }]
}
macro_rules! ua {
    ($tag:ident, $decls:expr) => {
        Rule { parts: { const P: [Compound; 1] = compound(Tag::$tag); &P }, comb: &[], decls: $decls, media: 0 }
    };
}
macro_rules! heading {
    ($tag:ident, $size:expr, $margin:expr) => {
        ua!($tag, &[
            Decl::FontEm($size), Decl::FontWeight(700), Decl::MarginEm(0, $margin), Decl::MarginEm(2, $margin),
        ])
    };
}

macro_rules! state {
    ($tag:expr, $states:expr, $decls:expr) => {
        Rule { parts: &[Compound { tag: $tag, classes: &[], states: $states, checks: &[] }], comb: &[], decls: $decls, media: 0 }
    };
}

/// What buttons and fields do not take from the text around them.
const CONTROL: [Decl; 7] = [
    Decl::FontSize(13.333), Decl::FontWeight(400), Decl::Color(0xff000000), Decl::LetterSpacing(0.0), Decl::LineHeight(LineHeight::Normal), Decl::Italic(false),
    Decl::BorderBox(true),
];
const GRAY: BorderPaint = BorderPaint::Rgba(0xff767676);
const FRAME: [Decl; 12] = [
    Decl::BorderWidth(0, 1.0), Decl::BorderWidth(1, 1.0), Decl::BorderWidth(2, 1.0), Decl::BorderWidth(3, 1.0),
    Decl::BorderStyle(0, BorderStyle::Solid), Decl::BorderStyle(1, BorderStyle::Solid), Decl::BorderStyle(2, BorderStyle::Solid), Decl::BorderStyle(3, BorderStyle::Solid),
    Decl::BorderColor(0, GRAY), Decl::BorderColor(1, GRAY), Decl::BorderColor(2, GRAY), Decl::BorderColor(3, GRAY),
];

/// Browser-like defaults, so CSS knowledge carries over.
const DEFAULTS: &[Rule] = &[
    ua!(Body, &[
        Decl::Margin(0, Len::Px(8.0)), Decl::Margin(1, Len::Px(8.0)), Decl::Margin(2, Len::Px(8.0)), Decl::Margin(3, Len::Px(8.0)),
    ]),
    ua!(P, &[Decl::MarginEm(0, 1.0), Decl::MarginEm(2, 1.0)]),
    heading!(H1, 2.0, 0.67),
    heading!(H2, 1.5, 0.83),
    heading!(H3, 1.17, 1.0),
    heading!(H4, 1.0, 1.33),
    heading!(H5, 0.83, 1.67),
    heading!(H6, 0.67, 2.33),
    ua!(Strong, &[Decl::FontWeight(700)]),
    ua!(B, &[Decl::FontWeight(700)]),
    ua!(Em, &[Decl::Italic(true)]),
    ua!(I, &[Decl::Italic(true)]),
    ua!(Button, &[
        Decl::Cursor(Cursor::Default), Decl::UserSelect(Select::None),
        // The content of a button is centred both ways, whatever its height.
        Decl::AlignContent(Align::Center), Decl::TextAlign(TextAlign::Center),
        CONTROL[0], CONTROL[1], CONTROL[2], CONTROL[3], CONTROL[4], CONTROL[5], CONTROL[6],
        Decl::Background(0xffefefef),
        Decl::Padding(0, Len::Px(1.0)), Decl::Padding(1, Len::Px(6.0)), Decl::Padding(2, Len::Px(1.0)), Decl::Padding(3, Len::Px(6.0)),
        FRAME[0], FRAME[1], FRAME[2], FRAME[3], FRAME[4], FRAME[5], FRAME[6], FRAME[7], FRAME[8], FRAME[9], FRAME[10], FRAME[11],
        Decl::Radius(0, 3.0), Decl::Radius(1, 3.0), Decl::Radius(2, 3.0), Decl::Radius(3, 3.0),
    ]),
    ua!(Input, &[
        CONTROL[0], CONTROL[1], CONTROL[2], CONTROL[3], CONTROL[4], CONTROL[5], Decl::TextAlign(TextAlign::Left), Decl::WhiteSpace(WhiteSpace::NoWrap),
        Decl::Background(0xffffffff), Decl::Cursor(Cursor::Text),
        Decl::Padding(0, Len::Px(1.0)), Decl::Padding(1, Len::Px(2.0)), Decl::Padding(2, Len::Px(1.0)), Decl::Padding(3, Len::Px(2.0)),
        FRAME[0], FRAME[1], FRAME[2], FRAME[3], FRAME[4], FRAME[5], FRAME[6], FRAME[7], FRAME[8], FRAME[9], FRAME[10], FRAME[11],
    ]),
    ua!(Textarea, &[
        CONTROL[0], CONTROL[1], CONTROL[2], CONTROL[3], CONTROL[4], CONTROL[5], Decl::TextAlign(TextAlign::Left), Decl::WhiteSpace(WhiteSpace::Normal), Decl::BreakWord(Cut::BreakWord),
        Decl::Background(0xffffffff), Decl::Cursor(Cursor::Text), Decl::OverflowX(Over::Auto), Decl::OverflowY(Over::Auto),
        Decl::Padding(0, Len::Px(2.0)), Decl::Padding(1, Len::Px(2.0)), Decl::Padding(2, Len::Px(2.0)), Decl::Padding(3, Len::Px(2.0)),
        FRAME[0], FRAME[1], FRAME[2], FRAME[3], FRAME[4], FRAME[5], FRAME[6], FRAME[7], FRAME[8], FRAME[9], FRAME[10], FRAME[11],
    ]),
    // Weaker than any rule in the app, but it still sees `Tag::Checkbox` and not `input`.
    ua!(Checkbox, &[
        Decl::BorderBox(true), Decl::Width(Len::Px(13.0)), Decl::Height(Len::Px(13.0)), Decl::Cursor(Cursor::Default), Decl::Background(0xffffffff),
        Decl::Padding(0, Len::Px(0.0)), Decl::Padding(1, Len::Px(0.0)), Decl::Padding(2, Len::Px(0.0)), Decl::Padding(3, Len::Px(0.0)),
        Decl::Margin(0, Len::Px(3.0)), Decl::Margin(1, Len::Px(3.0)), Decl::Margin(2, Len::Px(3.0)), Decl::Margin(3, Len::Px(4.0)),
        FRAME[0], FRAME[1], FRAME[2], FRAME[3], FRAME[4], FRAME[5], FRAME[6], FRAME[7], FRAME[8], FRAME[9], FRAME[10], FRAME[11],
        Decl::Radius(0, 2.0), Decl::Radius(1, 2.0), Decl::Radius(2, 2.0), Decl::Radius(3, 2.0),
    ]),
    ua!(Ul, &[Decl::ListStyle(Marker::Disc), Decl::MarginEm(0, 1.0), Decl::MarginEm(2, 1.0), Decl::Padding(3, Len::Px(28.0))]),
    ua!(Ol, &[Decl::ListStyle(Marker::Decimal), Decl::MarginEm(0, 1.0), Decl::MarginEm(2, 1.0), Decl::Padding(3, Len::Px(28.0))]),
    ua!(Hr, &[
        Decl::Margin(0, Len::Px(8.0)), Decl::Margin(2, Len::Px(8.0)), Decl::Height(Len::Px(0.0)),
        Decl::BorderWidth(0, 1.0), Decl::BorderStyle(0, BorderStyle::Solid), Decl::BorderColor(0, BorderPaint::Rgba(0xffcbd5e1)),
    ]),
    ua!(Pre, &[Decl::WhiteSpace(WhiteSpace::Pre), Decl::MarginEm(0, 1.0), Decl::MarginEm(2, 1.0)]),
    ua!(Radio, &[
        Decl::BorderBox(true), Decl::Width(Len::Px(13.0)), Decl::Height(Len::Px(13.0)), Decl::Cursor(Cursor::Default), Decl::Background(0xffffffff),
        Decl::Padding(0, Len::Px(0.0)), Decl::Padding(1, Len::Px(0.0)), Decl::Padding(2, Len::Px(0.0)), Decl::Padding(3, Len::Px(0.0)),
        Decl::Margin(0, Len::Px(3.0)), Decl::Margin(1, Len::Px(3.0)), Decl::Margin(2, Len::Px(3.0)), Decl::Margin(3, Len::Px(4.0)),
        FRAME[0], FRAME[1], FRAME[2], FRAME[3], FRAME[4], FRAME[5], FRAME[6], FRAME[7], FRAME[8], FRAME[9], FRAME[10], FRAME[11],
        Decl::Radius(0, 999.0), Decl::Radius(1, 999.0), Decl::Radius(2, 999.0), Decl::Radius(3, 999.0),
    ]),
    ua!(Range, &[
        Decl::BorderBox(true), Decl::Width(Len::Px(129.0)), Decl::Height(Len::Px(16.0)), Decl::Cursor(Cursor::Pointer), Decl::UserSelect(Select::None),
        Decl::Margin(0, Len::Px(2.0)), Decl::Margin(1, Len::Px(2.0)), Decl::Margin(2, Len::Px(2.0)), Decl::Margin(3, Len::Px(2.0)),
    ]),
    ua!(List, &[Decl::OverflowX(Over::Auto), Decl::OverflowY(Over::Auto)]),
    state!(None, FOCUS_VISIBLE, &[
        Decl::OutlineWidth(2.0), Decl::OutlineStyle(BorderStyle::Solid), Decl::OutlineColor(BorderPaint::Rgba(0xff2563eb)), Decl::OutlineOffset(0.0),
    ]),
    state!(Some(Tag::Checkbox), CHECKED, &[Decl::Color(0xffffffff), Decl::Ticked]),
    state!(Some(Tag::Input), DISABLED, &[Decl::Color(0xff808080), Decl::Background(0xfff4f4f4), Decl::Cursor(Cursor::Default)]),
    state!(Some(Tag::Textarea), DISABLED, &[Decl::Color(0xff808080), Decl::Background(0xfff4f4f4), Decl::Cursor(Cursor::Default)]),
    state!(Some(Tag::Checkbox), DISABLED, &[Decl::Background(0xffe0e0e0)]),
    state!(Some(Tag::Radio), DISABLED, &[Decl::Background(0xffe0e0e0)]),
    state!(Some(Tag::Range), DISABLED, &[Decl::Cursor(Cursor::Default)]),
    state!(Some(Tag::Button), DISABLED, &[Decl::Color(0xffa0a0a0)]),
];

const LIGHT_GRAY: BorderPaint = BorderPaint::Rgba(0xff858585);
const DARK_FRAME: [Decl; 4] = [Decl::BorderColor(0, LIGHT_GRAY), Decl::BorderColor(1, LIGHT_GRAY), Decl::BorderColor(2, LIGHT_GRAY), Decl::BorderColor(3, LIGHT_GRAY)];
/// The same for pages with `color-scheme: dark`. These come after the ones above.
const DARK: &[Rule] = &[
    ua!(Body, &[Decl::Color(0xffffffff)]),
    ua!(Hr, &[Decl::BorderColor(0, BorderPaint::Rgba(0xff475569))]),
    ua!(Button, &[Decl::Color(0xffffffff), Decl::Background(0xff6b6b6b), DARK_FRAME[0], DARK_FRAME[1], DARK_FRAME[2], DARK_FRAME[3]]),
    ua!(Input, &[Decl::Color(0xffffffff), Decl::Background(0xff3b3b3b), DARK_FRAME[0], DARK_FRAME[1], DARK_FRAME[2], DARK_FRAME[3]]),
    ua!(Textarea, &[Decl::Color(0xffffffff), Decl::Background(0xff3b3b3b), DARK_FRAME[0], DARK_FRAME[1], DARK_FRAME[2], DARK_FRAME[3]]),
    ua!(Checkbox, &[Decl::Background(0xff3b3b3b), DARK_FRAME[0], DARK_FRAME[1], DARK_FRAME[2], DARK_FRAME[3]]),
    ua!(Radio, &[Decl::Background(0xff3b3b3b), DARK_FRAME[0], DARK_FRAME[1], DARK_FRAME[2], DARK_FRAME[3]]),
    state!(None, FOCUS_VISIBLE, &[Decl::OutlineColor(BorderPaint::Rgba(0xff60a5fa))]),
    state!(Some(Tag::Input), DISABLED, &[Decl::Color(0xff9a9a9a), Decl::Background(0xff2a2a2a)]),
    state!(Some(Tag::Textarea), DISABLED, &[Decl::Color(0xff9a9a9a), Decl::Background(0xff2a2a2a)]),
    state!(Some(Tag::Checkbox), DISABLED, &[Decl::Background(0xff4a4a4a)]),
    state!(Some(Tag::Radio), DISABLED, &[Decl::Background(0xff4a4a4a)]),
    state!(Some(Tag::Button), DISABLED, &[Decl::Color(0xffa8a8a8), Decl::Background(0xff4a4a4a)]),
];
/// What lies behind the page when the app does not say.
pub const PAPER: [Color; 2] = [0xffffffff, 0xff121212];

pub fn dark_defaults() -> &'static [Rule] {
    DARK
}
pub fn defaults() -> &'static [Rule] {
    DEFAULTS
}

pub const ROOT_TEXT: TextStyle = TextStyle {
    size: 16.0, weight: 400, family: 0, white_space: WhiteSpace::Normal, align: TextAlign::Left,
    line_height: LineHeight::Normal, letter_spacing: 0.0, color: 0xff000000,
    italic: false, decoration: 0, cut: Cut::Never,
    transform: TextTransform::None, text_shadows: &[],
};

struct Build<'a> {
    c: Computed,
    ticked: bool,
    width: [f32; 4],
    border_style: [BorderStyle; 4],
    paint: [BorderPaint; 4],
    outline: (f32, BorderStyle, BorderPaint),
    vp: (f32, f32),
    calcs: &'a std::cell::RefCell<Vec<(f32, f32)>>,
    em: [Option<f32>; 4],
    letter: Option<f32>,
    trans: (&'static [Prop], &'static [f32], &'static [f32], &'static [Ease]),
    anim: Anims,
}

/// The lists of `animation-*`, as they were written.
struct Anims {
    names: &'static [Option<&'static Keyframes>],
    time: &'static [f32],
    delay: &'static [f32],
    ease: &'static [Ease],
    times: &'static [f32],
    turn: &'static [u8],
    fill: &'static [u8],
    paused: &'static [bool],
}

type Name = String;

impl Build<'_> {
    fn calc_handle(&self, px: f32, pct: f32) -> taffy::CalcHandle {
        let mut list = self.calcs.borrow_mut();
        let idx = list.iter().position(|&(a, b)| a.to_bits() == px.to_bits() && b.to_bits() == pct.to_bits()).unwrap_or_else(|| {
            list.push((px, pct));
            list.len() - 1
        });
        taffy::CalcHandle::from_bits(((idx + 1) as u64) << 3)
    }
    fn px(&mut self, l: Len) -> Len {
        match l {
            Len::Vw(v) => { self.c.uses_viewport = true; Len::Px(v * self.vp.0) }
            Len::Vh(v) => { self.c.uses_viewport = true; Len::Px(v * self.vp.1) }
            Len::Calc(px, pct, vw, vh) => {
                if vw != 0.0 || vh != 0.0 {
                    self.c.uses_viewport = true;
                }
                let p = px + vw * self.vp.0 + vh * self.vp.1;
                if pct == 0.0 {
                    Len::Px(p)
                } else if p == 0.0 {
                    Len::Pct(pct)
                } else {
                    Len::Calc(p, pct, 0.0, 0.0)
                }
            }
            l => l,
        }
    }
    fn dim(&mut self, l: Len) -> Dimension {
        match self.px(l) {
            Len::Px(v) => Dimension::length(v),
            Len::Pct(v) => Dimension::percent(v),
            Len::Calc(p, pct, ..) => Dimension::calc(self.calc_handle(p, pct)),
            Len::Fit => Dimension::fit_content(),
            _ => Dimension::auto(),
        }
    }
    fn lpa(&mut self, l: Len) -> LengthPercentageAuto {
        match self.px(l) {
            Len::Px(v) => LengthPercentageAuto::length(v),
            Len::Pct(v) => LengthPercentageAuto::percent(v),
            Len::Calc(p, pct, ..) => LengthPercentageAuto::calc(self.calc_handle(p, pct)),
            _ => LengthPercentageAuto::auto(),
        }
    }
    fn lp(&mut self, l: Len) -> LengthPercentage {
        match self.px(l) {
            Len::Pct(v) => LengthPercentage::percent(v),
            Len::Px(v) => LengthPercentage::length(v),
            Len::Calc(p, pct, ..) => LengthPercentage::calc(self.calc_handle(p, pct)),
            _ => LengthPercentage::length(0.0),
        }
    }
    fn track(&mut self, t: Track) -> TrackSizingFunction {
        let min = match t.0 {
            Size::Len(l) => match self.px(l) {
                Len::Pct(p) => MinTrackSizingFunction::from_percent(p),
                Len::Px(v) => MinTrackSizingFunction::from_length(v),
                Len::Calc(p, pct, ..) => MinTrackSizingFunction::calc(self.calc_handle(p, pct)),
                _ => MinTrackSizingFunction::AUTO,
            },
            Size::MinContent => MinTrackSizingFunction::MIN_CONTENT,
            Size::MaxContent => MinTrackSizingFunction::MAX_CONTENT,
            Size::Auto | Size::Fr(_) | Size::FitContent(_) => MinTrackSizingFunction::AUTO,
        };
        let max = match t.1 {
            Size::Len(l) => match self.px(l) {
                Len::Pct(p) => MaxTrackSizingFunction::from_percent(p),
                Len::Px(v) => MaxTrackSizingFunction::from_length(v),
                Len::Calc(p, pct, ..) => MaxTrackSizingFunction::calc(self.calc_handle(p, pct)),
                _ => MaxTrackSizingFunction::AUTO,
            },
            Size::Fr(f) => MaxTrackSizingFunction::from_fr(f),
            Size::MinContent => MaxTrackSizingFunction::MIN_CONTENT,
            Size::MaxContent => MaxTrackSizingFunction::MAX_CONTENT,
            Size::FitContent(l) => MaxTrackSizingFunction::fit_content(self.lp(l)),
            Size::Auto => MaxTrackSizingFunction::AUTO,
        };
        TrackSizingFunction { min, max }
    }
    fn tracks(&mut self, list: &[Tracks]) -> Vec<GridTemplateComponent<Name>> {
        list.iter().map(|t| match *t {
            Tracks::One(t) => GridTemplateComponent::Single(self.track(t)),
            Tracks::Repeat(count, list) => GridTemplateComponent::Repeat(GridTemplateRepetition {
                count: match count { Repeat::Times(n) => RepetitionCount::Count(n), Repeat::Fill => RepetitionCount::AutoFill, Repeat::Fit => RepetitionCount::AutoFit },
                tracks: list.iter().map(|t| self.track(*t)).collect(),
                line_names: Vec::new(),
            }),
        }).collect()
    }
    fn tick(&mut self) {
        if self.ticked {
            self.c.background = self.c.accent;
            self.paint = [BorderPaint::Rgba(self.c.accent); 4];
        }
    }
    fn apply(&mut self, d: Decl) {
        fn side<T>(r: &mut taffy::Rect<T>, i: u8) -> &mut T {
            match i { 0 => &mut r.top, 1 => &mut r.right, 2 => &mut r.bottom, _ => &mut r.left }
        }
        match d {
            Decl::Display(v) => {
                (self.c.layout.display, self.c.outer) = match v {
                    Disp::Block => (Display::Block, Outer::Block),
                    Disp::Flex => (Display::Flex, Outer::Block),
                    Disp::Grid => (Display::Grid, Outer::Block),
                    Disp::InlineGrid => (Display::Grid, Outer::Piece),
                    Disp::None => (Display::None, Outer::Block),
                    Disp::Inline => (Display::Block, Outer::Inline),
                    Disp::InlineBlock => (Display::Block, Outer::Piece),
                    Disp::InlineFlex => (Display::Flex, Outer::Piece),
                }
            }
            Decl::FlexDirection(v) => self.c.layout.flex_direction = match v {
                Dir::Row => FlexDirection::Row, Dir::RowReverse => FlexDirection::RowReverse,
                Dir::Column => FlexDirection::Column, Dir::ColumnReverse => FlexDirection::ColumnReverse,
            },
            Decl::FlexWrap(v) => self.c.layout.flex_wrap = match v {
                Wrap::NoWrap => FlexWrap::NoWrap, Wrap::Wrap => FlexWrap::Wrap, Wrap::WrapReverse => FlexWrap::WrapReverse,
            },
            Decl::JustifyContent(v) => self.c.layout.justify_content = content(v),
            Decl::AlignContent(v) => self.c.layout.align_content = content(v),
            Decl::AlignItems(v) => self.c.layout.align_items = items(v),
            Decl::AlignSelf(v) => self.c.layout.align_self = v.map(items),
            Decl::FlexGrow(v) => self.c.layout.flex_grow = v,
            Decl::FlexShrink(v) => self.c.layout.flex_shrink = v,
            Decl::FlexBasis(v) => self.c.layout.flex_basis = self.dim(v),
            Decl::RowGap(v) => self.c.layout.gap.height = self.lp(v),
            Decl::ColumnGap(v) => self.c.layout.gap.width = self.lp(v),
            Decl::Width(v) => self.c.layout.size.width = self.dim(v),
            Decl::Height(v) => self.c.layout.size.height = self.dim(v),
            Decl::MinWidth(v) => self.c.layout.min_size.width = self.lpa(v),
            Decl::MinHeight(v) => self.c.layout.min_size.height = self.lpa(v),
            Decl::MaxWidth(v) => self.c.layout.max_size.width = self.lpa(v),
            Decl::MaxHeight(v) => self.c.layout.max_size.height = self.lpa(v),
            Decl::Margin(i, v) => { self.em[i as usize] = None; let v = self.lpa(v); *side(&mut self.c.layout.margin, i) = v }
            Decl::Padding(i, v) => { let v = self.lp(v); *side(&mut self.c.layout.padding, i) = v }
            Decl::BorderWidth(i, v) => self.width[i as usize] = v,
            Decl::BorderStyle(i, v) => self.border_style[i as usize] = v,
            Decl::BorderColor(i, v) => self.paint[i as usize] = v,
            Decl::Radius(i, v) => self.c.radius[i as usize] = v,
            Decl::Background(v) => self.c.background = v,
            Decl::Color(v) => self.c.text.color = v,
            Decl::FontSize(v) => self.c.text.size = v,
            Decl::FontEm(v) => self.c.text.size *= v,
            Decl::MarginEm(i, v) => self.em[i as usize] = Some(v),
            Decl::FontWeight(v) => self.c.text.weight = v,
            Decl::FontFamily(v) => self.c.text.family = v,
            Decl::LineHeight(v) => self.c.text.line_height = v,
            Decl::LetterSpacing(v) => (self.letter, self.c.text.letter_spacing) = (None, v),
            Decl::LetterEm(v) => self.letter = Some(v),
            Decl::TextAlign(v) => self.c.text.align = v,
            Decl::WhiteSpace(v) => self.c.text.white_space = v,
            Decl::TextTransform(v) => self.c.text.transform = v,
            Decl::TextShadow(v) => self.c.text.text_shadows = v,
            Decl::Ellipsis(v) => self.c.ellipsis = v,
            Decl::OverflowX(v) => { self.c.layout.overflow.x = over(v); self.c.scroll[0] = v == Over::Auto || v == Over::Scroll; self.c.clip[0] = v != Over::Visible }
            Decl::OverflowY(v) => { self.c.layout.overflow.y = over(v); self.c.scroll[1] = v == Over::Auto || v == Over::Scroll; self.c.clip[1] = v != Over::Visible }
            Decl::BorderBox(v) => self.c.layout.box_sizing = if v { BoxSizing::BorderBox } else { BoxSizing::ContentBox },
            Decl::Cursor(v) => self.c.cursor = v,
            Decl::OutlineWidth(v) => self.outline.0 = v,
            Decl::OutlineStyle(v) => self.outline.1 = v,
            Decl::OutlineColor(v) => self.outline.2 = v,
            Decl::OutlineOffset(v) => self.c.outline.1 = v,
            Decl::ObjectFit(v) => self.c.fit = v,
            Decl::Italic(v) => self.c.text.italic = v,
            Decl::Decoration(v) => self.c.text.decoration = v,
            Decl::BreakWord(v) => self.c.text.cut = v,
            Decl::Accent(v) => {
                self.c.accent = v;
                self.tick();
            }
            Decl::AspectRatio(v) => self.c.layout.aspect_ratio = v,
            Decl::Visible(v) => self.c.visible = v,
            Decl::ListStyle(v) => self.c.marker = v,
            Decl::Position(v) => self.c.place = v,
            Decl::Inset(i, v) => { let v = self.lpa(v); *side(&mut self.c.layout.inset, i) = v }
            Decl::ZIndex(v) => self.c.z = v,
            Decl::Opacity(v) => self.c.opacity = v,
            Decl::Transform(v) => self.c.shift = *v,
            Decl::BoxShadow(v) => self.c.shadows = v.to_vec(),
            Decl::MoreShadows(v) => self.c.shadows.extend(v),
            Decl::Stops(v) => self.c.gradients = with_stops(self.c.gradients, v),
            Decl::GridColumns(v) => self.c.layout.grid_template_columns = self.tracks(v),
            Decl::GridRows(v) => self.c.layout.grid_template_rows = self.tracks(v),
            Decl::GridAutoColumns(v) => self.c.layout.grid_auto_columns = v.iter().map(|t| self.track(*t)).collect(),
            Decl::GridAutoRows(v) => self.c.layout.grid_auto_rows = v.iter().map(|t| self.track(*t)).collect(),
            Decl::GridFlow(v) => self.c.layout.grid_auto_flow = match v { 0 => GridAutoFlow::Row, 1 => GridAutoFlow::Column, 2 => GridAutoFlow::RowDense, _ => GridAutoFlow::ColumnDense },
            Decl::GridAreas(rows, columns, list) => self.c.layout.grid_template_areas = (rows > 0).then(|| GridTemplateAreas {
                areas: list.iter().map(|a| GridTemplateArea { name: a.0.to_string(), row_start: a.1, row_end: a.2, column_start: a.3, column_end: a.4 }).collect(),
                row_count: rows,
                column_count: columns,
            }),
            Decl::GridColumn(i, v) => *(if i == 0 { &mut self.c.layout.grid_column.start } else { &mut self.c.layout.grid_column.end }) = grid_line(v, i),
            Decl::GridRow(i, v) => *(if i == 0 { &mut self.c.layout.grid_row.start } else { &mut self.c.layout.grid_row.end }) = grid_line(v, i),
            Decl::JustifyItems(v) => self.c.layout.justify_items = items(v),
            Decl::JustifySelf(v) => self.c.layout.justify_self = v.map(items),
            Decl::TransitionProperty(v) => self.trans.0 = v,
            Decl::TransitionTime(v) => self.trans.1 = v,
            Decl::TransitionDelay(v) => self.trans.2 = v,
            Decl::TransitionEase(v) => self.trans.3 = v,
            Decl::AnimName(v) => self.anim.names = v,
            Decl::AnimTime(v) => self.anim.time = v,
            Decl::AnimDelay(v) => self.anim.delay = v,
            Decl::AnimEase(v) => self.anim.ease = v,
            Decl::AnimTimes(v) => self.anim.times = v,
            Decl::AnimTurn(v) => self.anim.turn = v,
            Decl::AnimFill(v) => self.anim.fill = v,
            Decl::AnimPaused(v) => self.anim.paused = v,
            Decl::Gradients(v) => self.c.gradients = v,
            Decl::PointerEvents(v) => self.c.hits = v,
            Decl::UserSelect(v) => self.c.select = v,
            Decl::ScrollStays(v) => self.c.scroll_stays = v,
            Decl::Region(v) => self.c.region = v,
            Decl::Order(v) => self.c.order = v,
            Decl::SetVar(..) => {}
            Decl::VarDecl(..) => {
                let vars = self.c.vars.clone();
                d.chosen(|id| inherited(vars.as_deref().unwrap_or(&[]), id)).iter().for_each(|d| self.apply(*d));
            }
            Decl::Ticked => {
                self.ticked = true;
                self.tick();
            }
        }
    }
}

fn grid_line(l: GridLine, _end: u8) -> GridPlacement<Name> {
    match l {
        GridLine::Auto => GridPlacement::Auto,
        GridLine::Line(n) => GridPlacement::from_line_index(n),
        GridLine::Span(n) => GridPlacement::from_span(n),
        GridLine::Area(s) => GridPlacement::NamedLine(s.to_string(), 0),
    }
}
fn over(v: Over) -> Overflow {
    // Scroll bars float above the content, so they never take layout space.
    match v { Over::Visible => Overflow::Visible, Over::Hidden => Overflow::Hidden, _ => Overflow::Scroll }
}
fn items(a: Align) -> AlignItems {
    match a {
        Align::Start => AlignItems::START, Align::End => AlignItems::END,
        Align::FlexStart => AlignItems::FLEX_START, Align::FlexEnd => AlignItems::FLEX_END,
        Align::Center => AlignItems::CENTER, Align::Baseline => AlignItems::BASELINE, Align::Stretch => AlignItems::STRETCH,
        _ => AlignItems::NORMAL,
    }
}
fn content(a: Align) -> AlignContent {
    match a {
        Align::Start => AlignContent::START, Align::End => AlignContent::END,
        Align::FlexStart => AlignContent::FLEX_START, Align::FlexEnd => AlignContent::FLEX_END,
        Align::Center => AlignContent::CENTER, Align::Stretch => AlignContent::STRETCH,
        Align::SpaceBetween => AlignContent::SPACE_BETWEEN, Align::SpaceAround => AlignContent::SPACE_AROUND, Align::SpaceEvenly => AlignContent::SPACE_EVENLY,
        _ => AlignContent::NORMAL,
    }
}

impl Decl {
    /// The variable it sets, whichever value that will have.
    fn sets_var(&self) -> Option<u16> {
        match self {
            Decl::SetVar(k, _) => Some(*k),
            Decl::VarDecl(_, [(_, [d]), ..]) => d.sets_var(),
            _ => None,
        }
    }
    /// What it comes to with these values of the variables in it.
    fn chosen(&self, value: impl Fn(u16) -> u16) -> &'static [Decl] {
        let Decl::VarDecl(ids, table) = self else { return &[] };
        let now: Vec<u16> = ids.iter().map(|id| value(*id)).collect();
        table.iter().find(|t| *t.0 == now[..]).map_or(&[], |t| t.1)
    }
}

/// The value of a variable around an element; 0 is the one from `:root`.
fn inherited(vars: &[(u16, u16)], id: u16) -> u16 {
    vars.binary_search_by_key(&id, |v| v.0).map_or(0, |i| vars[i].1)
}
/// The value of a variable on an element whose own rules set `sets`, in whatever order they do. The compiler refuses circles.
fn variable(id: u16, sets: &[(u16, &Decl)], outer: &[(u16, u16)]) -> u16 {
    let Some((_, mut d)) = sets.iter().find(|s| s.0 == id) else { return inherited(outer, id) };
    loop {
        d = match d {
            Decl::SetVar(_, v) => return *v,
            _ => match d.chosen(|id| variable(id, sets, outer)) { [d] => d, _ => return 0 },
        }
    }
}
/// The bit in the number of a variable that children do not inherit (`@property`).
const OWN: u16 = 1 << 15;

/// Builds the final style of an element from the rules that match it, weakest first.
pub fn compute<'a>(tag: Tag, parent: Option<&Computed>, decls: impl Iterator<Item = &'a [Decl]>, vp: (f32, f32), calcs: &std::cell::RefCell<Vec<(f32, f32)>>) -> Computed {
    let mut b = Build {
        c: Computed {
            layout: taffy::Style { display: Display::Block, box_sizing: BoxSizing::ContentBox, ..taffy::Style::DEFAULT },
            text: {
                let t = parent.map_or(ROOT_TEXT, |p| p.text);
                // Lines under or through text do not reach into boxes placed within it.
                if tag.is_piece() { TextStyle { decoration: 0, ..t } } else { t }
            },
            background: 0,
            border_width: [0.0; 4],
            border_style: [BorderStyle::None; 4],
            border_color: [0; 4],
            radius: [0.0; 4],
            scroll: [false; 2],
            clip: [false; 2],
            cursor: parent.map_or(Cursor::Auto, |p| p.cursor),
            uses_viewport: false,
            outer: if tag.flows() { Outer::Inline } else if tag.is_piece() { Outer::Piece } else { Outer::Block },
            outline: (0.0, 0.0, 0),
            outline_style: BorderStyle::None,
            fit: Fit::Fill,
            accent: parent.map_or(0xff2563eb, |p| p.accent),
            visible: parent.map_or(true, |p| p.visible),
            marker: parent.map_or(Marker::None, |p| p.marker),
            ellipsis: false,
            place: Place::Static,
            z: None,
            opacity: 1.0,
            shift: Shift::NONE,
            shadows: Vec::new(),
            transitions: Vec::new(),
            animations: Vec::new(),
            gradients: &[],
            region: 0,
            order: 0,
            vars: parent.and_then(|p| p.vars.clone()),
            hits: parent.map_or(true, |p| p.hits),
            scroll_stays: false,
            select: parent.map_or(Select::Auto, |p| p.select),
            layer: false,
            context: false,
            own: 0,
        },
        ticked: false,
        width: [3.0; 4],
        border_style: [BorderStyle::None; 4],
        paint: [BorderPaint::Current; 4],
        outline: (3.0, BorderStyle::None, BorderPaint::Current),
        vp,
        calcs,
        em: [None; 4],
        letter: None,
        trans: (&[Prop::All], &[0.0], &[0.0], &[Ease::EASE]),
        anim: Anims { names: &[], time: &[0.0], delay: &[0.0], ease: &[Ease::EASE], times: &[1.0], turn: &[0], fill: &[0], paused: &[false] },
    };
    let mut stack: [&'a [Decl]; 16] = [&[]; 16];
    let mut len = 0usize;
    let mut extra: Vec<&'a [Decl]> = Vec::new();
    let mut sets: Vec<(u16, &Decl)> = Vec::new();
    for list in decls {
        for d in list {
            if let Some(k) = d.sets_var() {
                sets.retain(|s| s.0 != k);
                sets.push((k, d));
            }
        }
        if len < stack.len() {
            stack[len] = list;
            len += 1;
        } else {
            extra.push(list);
        }
    }
    if !sets.is_empty() {
        let old = b.c.vars.take();
        let mut new: Vec<(u16, u16)> = old.as_deref().unwrap_or(&[]).iter().copied().filter(|v| sets.iter().all(|s| s.0 != v.0)).collect();
        new.extend(sets.iter().map(|s| (s.0, variable(s.0, &sets, old.as_deref().unwrap_or(&[])))));
        new.sort();
        b.c.vars = Some(old.filter(|o| **o == new[..]).unwrap_or_else(|| new.into()));
    }
    for &list in stack[..len].iter().chain(&extra) {
        for d in list {
            b.apply(*d);
        }
    }
    let mut c = b.c;
    if c.vars.as_ref().is_some_and(|v| v.iter().any(|v| v.0 & OWN != 0)) {
        c.vars = c.vars.map(|v| v.iter().copied().filter(|v| v.0 & OWN == 0).collect()).filter(|v: &std::rc::Rc<[_]>| !v.is_empty());
    }
    if let Some(m) = b.letter {
        c.text.letter_spacing = m * c.text.size;
    }
    for (i, m) in b.em.iter().enumerate() {
        if let Some(m) = m {
            let v = LengthPercentageAuto::length(m * c.text.size);
            match i { 0 => c.layout.margin.top = v, 1 => c.layout.margin.right = v, 2 => c.layout.margin.bottom = v, _ => c.layout.margin.left = v }
        }
    }
    for i in 0..4 {
        c.border_style[i] = b.border_style[i];
        c.border_width[i] = if b.border_style[i] != BorderStyle::None { b.width[i] } else { 0.0 };
        c.border_color[i] = match b.paint[i] { BorderPaint::Current => c.text.color, BorderPaint::Rgba(v) => v };
    }
    let w = c.border_width.map(LengthPercentage::length);
    c.layout.border = taffy::Rect { top: w[0], right: w[1], bottom: w[2], left: w[3] };
    // CSS: if one axis is not `visible`, the other becomes `auto`.
    for (a, o) in [(0, 1), (1, 0)] {
        if c.clip[o] && !c.clip[a] {
            c.clip[a] = true;
            c.scroll[a] = true;
            if a == 0 { c.layout.overflow.x = Overflow::Scroll } else { c.layout.overflow.y = Overflow::Scroll }
        }
    }
    if b.outline.1 != BorderStyle::None {
        c.outline.0 = b.outline.0;
        c.outline.2 = match b.outline.2 { BorderPaint::Current => c.text.color, BorderPaint::Rgba(v) => v };
        c.outline_style = b.outline.1;
    } else {
        c.outline = (0.0, 0.0, 0);
    }
    for s in &mut c.shadows {
        if s.color == BorderPaint::Current {
            s.color = BorderPaint::Rgba(c.text.color);
        }
    }
    if b.trans.1.iter().any(|t| *t > 0.0) || b.trans.2.iter().any(|t| *t > 0.0) {
        // Shorter lists start over, as in CSS.
        c.transitions = b.trans.0.iter().enumerate().map(|(i, &prop)| Trans { prop, time: b.trans.1[i % b.trans.1.len()], delay: b.trans.2[i % b.trans.2.len()], ease: b.trans.3[i % b.trans.3.len()] }).collect();
    }
    fn nth<T: Copy>(list: &[T], i: usize) -> T {
        list[i % list.len()]
    }
    let a = &b.anim;
    c.animations = a.names.iter().enumerate().filter_map(|(i, k)| {
        Some(Anim { keys: (*k)?, time: nth(a.time, i), delay: nth(a.delay, i), ease: nth(a.ease, i), times: nth(a.times, i), turn: nth(a.turn, i), fill: nth(a.fill, i), paused: nth(a.paused, i) })
    }).collect();
    // Inside a flex box or a grid everything is an item of its own, and so is what `position` takes
    // out of its place. Fields and pictures cannot flow like words.
    let in_boxes = parent.map_or(true, |p| matches!(p.layout.display, Display::Flex | Display::Grid));
    if in_boxes || c.out_of_flow() {
        c.outer = Outer::Block;
    } else if c.outer == Outer::Inline && tag.is_piece() {
        c.outer = Outer::Piece;
    }
    // Neither fields nor pictures stretch to the width of the page, and buttons fit their words.
    match tag {
        Tag::Img | Tag::Svg | Tag::Input | Tag::Textarea | Tag::Checkbox => c.layout.item_is_replaced = true,
        Tag::Button if c.outer == Outer::Block && !in_boxes && !c.out_of_flow() && c.layout.size.width.is_auto() => {
            c.layout.size.width = Dimension::fit_content();
        }
        _ => {}
    }
    let moves = c.shift != Shift::NONE && c.outer != Outer::Inline;
    c.layout.position = match c.place {
        // A box that is moved by `transform` holds what is placed inside it.
        Place::Static if moves => Position::Relative,
        Place::Static => Position::Static,
        Place::Relative => Position::Relative,
        Place::Absolute => Position::Absolute,
        Place::Fixed => Position::Fixed,
        Place::Sticky => Position::Sticky,
    };
    if c.place == Place::Static {
        c.layout.inset = taffy::Rect { left: LengthPercentageAuto::auto(), right: LengthPercentageAuto::auto(), top: LengthPercentageAuto::auto(), bottom: LengthPercentageAuto::auto() };
    }
    let z = if c.place != Place::Static || in_boxes && parent.is_some() { c.z } else { None };
    c.z = z;
    let faded = c.opacity < 1.0;
    c.context = parent.is_none() || z.is_some() || faded || moves || matches!(c.place, Place::Fixed | Place::Sticky);
    c.layer = parent.is_some() && c.outer != Outer::Inline && (c.place != Place::Static || c.context);
    c
}

/// `style={{ ... }}`, which the compiler writes as `width: 40%; left: 12px`. What cannot be read counts for nothing,
/// as in browsers.
pub fn worn(text: &str) -> Vec<Decl> {
    let number = |v: &str| v.trim().parse::<f32>().ok().filter(|v| v.is_finite());
    let len = |v: &str| {
        let with = |unit: &str| v.strip_suffix(unit).and_then(number);
        if v == "auto" { Some(Len::Auto) } else { with("px").map(Len::Px).or_else(|| with("%").map(|p| Len::Pct(p / 100.0))).or_else(|| with("vw").map(Len::Vw)).or_else(|| with("vh").map(Len::Vh)).or_else(|| number(v).filter(|v| *v == 0.0).map(Len::Px)) }
    };
    // Nothing is smaller than nothing.
    let size = |v: &str| len(v).filter(|_| !v.starts_with('-'));
    text.split(';').filter_map(|d| {
        let (name, v) = d.split_once(':')?;
        let v = v.trim();
        Some(match name.trim() {
            "width" => Decl::Width(size(v)?),
            "height" => Decl::Height(size(v)?),
            "minWidth" => Decl::MinWidth(size(v)?),
            "minHeight" => Decl::MinHeight(size(v)?),
            "maxWidth" => Decl::MaxWidth(size(v)?),
            "maxHeight" => Decl::MaxHeight(size(v)?),
            "top" => Decl::Inset(0, len(v)?),
            "right" => Decl::Inset(1, len(v)?),
            "bottom" => Decl::Inset(2, len(v)?),
            "left" => Decl::Inset(3, len(v)?),
            "opacity" => Decl::Opacity(number(v)?.clamp(0.0, 1.0)),
            "flexGrow" => Decl::FlexGrow(number(v)?.max(0.0)),
            "aspectRatio" => Decl::AspectRatio(Some(number(v)?).filter(|v| *v > 0.0)),
            "color" => Decl::Color(hex(v)?),
            "backgroundColor" => Decl::Background(hex(v)?),
            _ => return None,
        })
    }).collect()
}
/// `#rgb`, `#rrggbb`, and both with how solid it is.
fn hex(v: &str) -> Option<Color> {
    let h = v.strip_prefix('#')?;
    let n = u32::from_str_radix(h, 16).ok()?;
    let twice = |n: u32| (0..4).fold(0, |a, i| a | (n >> (i * 4) & 15) * 17 << (i * 8));
    // As written the last two say how solid it is; here that comes first.
    Some(match h.len() { 3 => twice(n) | 0xff00_0000, 4 => twice(n).rotate_right(8), 6 => n | 0xff00_0000, 8 => n.rotate_right(8), _ => return None })
}

/// Box style of a text run: nothing but its own size.
pub fn text_style() -> taffy::Style {
    taffy::Style { display: Display::Block, box_sizing: BoxSizing::BorderBox, ..taffy::Style::DEFAULT }
}

impl Computed {
    /// Whether `transform` moves it. Tags within a line are not boxes and stay where they are.
    pub fn moved(&self) -> bool {
        self.shift != Shift::NONE && self.outer != Outer::Inline
    }
    /// On the way to `to`, a node counts as a layer if it is one at either end, so that it does not
    /// jump between the two in the middle.
    pub(crate) fn settle_layer(&mut self, to: &Computed) {
        let boxed = self.outer != Outer::Inline;
        self.context |= to.context || self.opacity < 1.0 || self.moved();
        self.layer |= to.layer || boxed && (self.opacity < 1.0 || self.moved());
        if (self.moved() || to.moved()) && self.layout.position == Position::Static {
            self.layout.position = Position::Relative;
        }
    }
}

#[cfg(test)]
mod worn {
    use super::*;

    #[test]
    fn values_from_code() {
        let all = worn("width:40%;left:-12px;height:auto;opacity:2;backgroundColor:#0af8;color:#102030");
        assert!(matches!(all[..], [Decl::Width(Len::Pct(w)), Decl::Inset(3, Len::Px(l)), Decl::Height(Len::Auto), Decl::Opacity(o), Decl::Background(0x8800aaff), Decl::Color(0xff102030)] if w == 0.4 && l == -12.0 && o == 1.0), "{}", all.len());
        // What a browser would not take counts for nothing.
        for bad in ["", "width", "width:", "width:4em", "width:NaNpx", "width:-5px", "height:1e99px", "color:red", "color:#12", "padding:4px", "opacity:x"] {
            assert!(worn(bad).is_empty(), "{bad}");
        }
    }
}
