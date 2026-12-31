//! Turns the tables that the compiler writes for CSS and drawings, which are Rust literals, into values.
//! What is made here is never freed: `recur dev` keeps a table for as long as its text stays the same.
use recur_runtime::style::*;
use recur_runtime::vector::{Drawing, Ink, Shape, Stroke};
use std::collections::HashMap;
use syn::{Expr, Lit, UnOp};

pub type R<T> = Result<T, String>;

pub fn unknown<T>(what: &str, e: &impl quote::ToTokens) -> R<T> {
    let mut s = e.to_token_stream().to_string();
    if s.len() > 200 {
        s = s.chars().take(200).collect::<String>() + "…";
    }
    Err(format!("{what}: {s}"))
}

/// Names of other tables that a literal may point to.
#[derive(Default)]
pub struct Tables {
    pub keys: HashMap<String, &'static Keyframes>,
    pub long: HashMap<String, Decl>,
    pub rules: &'static [Rule],
}

pub fn last(p: &syn::Path) -> String {
    p.segments.last().unwrap().ident.to_string()
}

pub trait Read: Sized {
    fn read(e: &Expr, t: &Tables) -> R<Self>;
}

fn number(e: &Expr) -> R<f64> {
    match e {
        Expr::Lit(l) => match &l.lit {
            Lit::Float(f) => f.base10_digits().parse().or(unknown("number", e)),
            Lit::Int(i) => i.base10_parse::<u64>().map(|n| n as f64).or(unknown("number", e)),
            _ => unknown("number", e),
        },
        Expr::Unary(u) if matches!(u.op, UnOp::Neg(_)) => number(&u.expr).map(|n| -n),
        Expr::Path(p) if last(&p.path) == "INFINITY" => Ok(f64::INFINITY),
        Expr::Path(p) if last(&p.path) == "MAX" => Ok(f32::MAX as f64),
        Expr::Path(p) if last(&p.path) == "NAN" => Ok(f64::NAN),
        _ => unknown("number", e),
    }
}
macro_rules! numbers {
    ($($t:ty)*) => { $(impl Read for $t { fn read(e: &Expr, _: &Tables) -> R<$t> { number(e).map(|n| n as $t) } })* };
}
numbers!(f64 u8 u16 u32 i16 i32);
impl Read for f32 {
    fn read(e: &Expr, _: &Tables) -> R<f32> {
        // Straight from the digits: by way of an f64 it could be rounded twice.
        fn go(e: &Expr) -> R<f32> {
            match e {
                Expr::Lit(l) => match &l.lit {
                    Lit::Float(f) => f.base10_digits().parse().or(unknown("number", e)),
                    _ => number(e).map(|n| n as f32),
                },
                Expr::Unary(u) if matches!(u.op, UnOp::Neg(_)) => go(&u.expr).map(|n| -n),
                _ => number(e).map(|n| n as f32),
            }
        }
        go(e)
    }
}
impl Read for bool {
    fn read(e: &Expr, _: &Tables) -> R<bool> {
        match e {
            Expr::Lit(l) => match &l.lit { Lit::Bool(b) => Ok(b.value), _ => unknown("bool", e) },
            _ => unknown("bool", e),
        }
    }
}
impl Read for &'static str {
    fn read(e: &Expr, _: &Tables) -> R<&'static str> {
        match e {
            Expr::Lit(l) => match &l.lit { Lit::Str(s) => Ok(crate::intern(&s.value())), _ => unknown("text", e) },
            _ => unknown("text", e),
        }
    }
}
impl<T: Read> Read for Option<T> {
    fn read(e: &Expr, t: &Tables) -> R<Option<T>> {
        match e {
            Expr::Path(p) if last(&p.path) == "None" => Ok(None),
            Expr::Call(c) if c.args.len() == 1 && matches!(&*c.func, Expr::Path(p) if last(&p.path) == "Some") => T::read(&c.args[0], t).map(Some),
            _ => unknown("option", e),
        }
    }
}
fn items(e: &Expr) -> R<Vec<&Expr>> {
    match e {
        Expr::Reference(r) => items(&r.expr),
        Expr::Array(a) => Ok(a.elems.iter().collect()),
        _ => unknown("list", e),
    }
}
impl<T: Read> Read for &'static [T] {
    fn read(e: &Expr, t: &Tables) -> R<&'static [T]> {
        let v = items(e)?.into_iter().map(|x| T::read(x, t)).collect::<R<Vec<T>>>()?;
        Ok(if v.is_empty() { &[] } else { Vec::leak(v) })
    }
}
impl<T: Read, const N: usize> Read for [T; N] {
    fn read(e: &Expr, t: &Tables) -> R<[T; N]> {
        let v = items(e)?.into_iter().map(|x| T::read(x, t)).collect::<R<Vec<T>>>()?;
        v.try_into().or(unknown("list", e))
    }
}
impl<A: Read, B: Read> Read for (A, B) {
    fn read(e: &Expr, t: &Tables) -> R<(A, B)> {
        match e {
            Expr::Tuple(x) if x.elems.len() == 2 => Ok((A::read(&x.elems[0], t)?, B::read(&x.elems[1], t)?)),
            _ => unknown("pair", e),
        }
    }
}

/// The name of a variant and what is in its brackets.
fn variant(e: &Expr) -> R<(String, Vec<&Expr>)> {
    match e {
        Expr::Path(p) => Ok((last(&p.path), Vec::new())),
        Expr::Call(c) => match &*c.func {
            Expr::Path(p) => Ok((last(&p.path), c.args.iter().collect())),
            _ => unknown("variant", e),
        },
        _ => unknown("variant", e),
    }
}
fn at<T: Read>(a: &[&Expr], i: usize, t: &Tables) -> R<T> {
    a.get(i).ok_or("too few values".to_string()).and_then(|x| T::read(x, t))
}

macro_rules! choices {
    ($($t:ident { $($plain:ident)* $(; $($name:ident($($i:tt)*))*)? } $(| $table:ident)?)*) => { $(
        impl Read for $t {
            #[allow(unused_variables)]
            fn read(e: &Expr, t: &Tables) -> R<$t> {
                let (n, a) = variant(e)?;
                match n.as_str() {
                    $(stringify!($plain) => Ok($t::$plain),)*
                    $($(stringify!($name) => Ok($t::$name($(at(&a, $i, t)?),*)),)*)?
                    $(n if t.$table.contains_key(n) => Ok(t.$table[n]),)?
                    _ => unknown(stringify!($t), e),
                }
            }
        }
    )* };
}
choices! {
    Tag { Body Div Span P H1 H2 H3 H4 H5 H6 Button Section Header Footer Main Nav Article Aside Label Form Strong B Em I Small Code Br Img Svg Input Textarea Ul Ol Li Hr Pre Checkbox Radio Range List Text }
    Align { Normal Start End FlexStart FlexEnd Center Baseline Stretch SpaceBetween SpaceAround SpaceEvenly }
    Disp { Block Flex Grid None Inline InlineBlock InlineFlex InlineGrid }
    Cut { Never BreakWord Anywhere }
    Fit { Fill Contain Cover None ScaleDown }
    Dir { Row RowReverse Column ColumnReverse }
    Wrap { NoWrap Wrap WrapReverse }
    Over { Visible Hidden Auto Scroll }
    TextAlign { Left Center Right }
    Cursor { Auto Default Pointer Text Move NotAllowed Grab Grabbing ColResize RowResize }
    Place { Static Relative Absolute Fixed Sticky }
    Select { Auto None Text All }
    Prop { Color Background BorderColor BorderWidth Radius Outline Opacity Transform Shadow Accent Width Height MinWidth MinHeight MaxWidth MaxHeight Margin Padding Inset Gap Flex FontSize LetterSpacing LineHeight All }
    Len { Auto Fit; Px(0) Pct(0) Vw(0) Vh(0) Calc(0 1 2 3) }
    Comb { Desc Child Next Later }
    Check { First Last Only Empty; Nth(0 1) NthLast(0 1) Not(0) }
    BorderPaint { Current; Rgba(0) }
    LineHeight { Normal; Times(0) Px(0) }
    Size { Auto MinContent MaxContent; Len(0) Fr(0) FitContent(0) }
    Repeat { Fill Fit; Times(0) }
    Tracks { ; One(0) Repeat(0 1) }
    GridLine { Auto; Line(0) Span(0) Area(0) }
    Run { ; Angle(0) Corner(0 1) Radial(0 1 2) Conic(0 1) }
    Reach { ClosestSide FarthestSide ClosestCorner FarthestCorner; Size(0 1) }
    Cond { ; Width(0 1) Height(0 1) Landscape(0) Calm(0) Dark(0) }
    Ease { Linear EASE; Bezier(0 1 2 3) Steps(0 1) }
    Ink { None; Current(0) Rgba(0) }
    BorderStyle { None Solid Dashed Dotted }
    Marker { None Disc Decimal }
    TextTransform { None Uppercase Lowercase Capitalize }
    WhiteSpace { Normal NoWrap Pre PreWrap PreLine }
    Decl { Ticked;
        Display(0) FlexDirection(0) FlexWrap(0) JustifyContent(0) AlignItems(0) AlignContent(0) AlignSelf(0) FlexGrow(0) FlexShrink(0) FlexBasis(0)
        RowGap(0) ColumnGap(0) Width(0) Height(0) MinWidth(0) MinHeight(0) MaxWidth(0) MaxHeight(0) Margin(0 1) Padding(0 1)
        BorderWidth(0 1) BorderStyle(0 1) BorderColor(0 1) Radius(0 1) Background(0) Color(0) FontSize(0) FontWeight(0) FontFamily(0) LineHeight(0) LetterSpacing(0) LetterEm(0)
        TextAlign(0) WhiteSpace(0) TextTransform(0) TextShadow(0) Ellipsis(0) OverflowX(0) OverflowY(0) BorderBox(0) Cursor(0) OutlineWidth(0) OutlineStyle(0) OutlineColor(0) OutlineOffset(0)
        ObjectFit(0) Italic(0) Decoration(0) BreakWord(0) Accent(0) AspectRatio(0) Visible(0) ListStyle(0) Position(0) Inset(0 1) ZIndex(0) Opacity(0) Transform(0) BoxShadow(0)
        GridColumns(0) GridRows(0) GridAutoColumns(0) GridAutoRows(0) GridFlow(0) GridAreas(0 1 2) GridColumn(0 1) GridRow(0 1) JustifyItems(0) JustifySelf(0)
        TransitionProperty(0) TransitionTime(0) TransitionDelay(0) TransitionEase(0)
        AnimName(0) AnimTime(0) AnimDelay(0) AnimEase(0) AnimTimes(0) AnimTurn(0) AnimFill(0) AnimPaused(0)
        Gradients(0) MoreShadows(0) Stops(0) PointerEvents(0) UserSelect(0) ScrollStays(0) Region(0) Order(0) SetVar(0 1) VarDecl(0 1) MarginEm(0 1) FontEm(0)
    } | long
}
impl Read for Track {
    fn read(e: &Expr, t: &Tables) -> R<Track> {
        let (_, a) = variant(e)?;
        Ok(Track(at(&a, 0, t)?, at(&a, 1, t)?))
    }
}
impl Read for Area {
    fn read(e: &Expr, t: &Tables) -> R<Area> {
        let (_, a) = variant(e)?;
        Ok(Area(at(&a, 0, t)?, at(&a, 1, t)?, at(&a, 2, t)?, at(&a, 3, t)?, at(&a, 4, t)?))
    }
}

fn part<T: Read>(e: &Expr, name: &str, t: &Tables) -> R<T> {
    let Expr::Struct(s) = e else { return unknown("struct", e) };
    let f = s.fields.iter().find(|f| matches!(&f.member, syn::Member::Named(n) if n == name)).ok_or(format!("no field {name}"))?;
    T::read(&f.expr, t)
}
macro_rules! structs {
    ($($t:ident { $($f:ident)* })*) => { $(
        impl Read for $t {
            fn read(e: &Expr, t: &Tables) -> R<$t> {
                Ok($t { $($f: part(e, stringify!($f), t)?),* })
            }
        }
    )* };
}
structs! {
    Shadow { inset x y blur spread color }
    TextShadow { x y blur color }
    Shift { x y scale turn }
    Gradient { shape stops repeat oklab }
    Frame { at decls props ease }
    Keyframes { frames props }
    Compound { tag classes states checks }
    Rule { parts comb decls media }
    Drawing { view size shapes stretch }
    Stroke { ink width cap join miter dash dash_at fixed }
}
impl Read for &'static Compound {
    fn read(e: &Expr, t: &Tables) -> R<&'static Compound> {
        match e { Expr::Reference(r) => Ok(Box::leak(Box::new(Compound::read(&r.expr, t)?))), _ => unknown("reference", e) }
    }
}
impl Read for &'static Shift {
    fn read(e: &Expr, t: &Tables) -> R<&'static Shift> {
        match e { Expr::Reference(r) => Ok(Box::leak(Box::new(Shift::read(&r.expr, t)?))), _ => unknown("reference", e) }
    }
}
impl Read for &'static Stroke {
    fn read(e: &Expr, t: &Tables) -> R<&'static Stroke> {
        match e { Expr::Reference(r) => Ok(Box::leak(Box::new(Stroke::read(&r.expr, t)?))), _ => unknown("reference", e) }
    }
}
impl Read for &'static Keyframes {
    fn read(e: &Expr, t: &Tables) -> R<&'static Keyframes> {
        match e {
            Expr::Reference(r) => match &*r.expr {
                Expr::Path(p) => t.keys.get(&last(&p.path)).copied().ok_or("no such keyframes".into()),
                _ => unknown("keyframes", e),
            },
            _ => unknown("keyframes", e),
        }
    }
}
impl Read for Shape<'static> {
    fn read(e: &Expr, t: &Tables) -> R<Shape<'static>> {
        Ok(Shape { path: part::<Letters>(e, "path", t)?.0, at: part(e, "at", t)?, fill: part(e, "fill", t)?, even: part(e, "even", t)?, stroke: part(e, "stroke", t)? })
    }
}
/// The letters of a path. The only list written as `b"..."`.
pub struct Letters(&'static [u8]);
impl Read for Letters {
    fn read(e: &Expr, _: &Tables) -> R<Letters> {
        match e { Expr::Lit(l) => match &l.lit { Lit::ByteStr(b) => Ok(Letters(Vec::leak(b.value()))), _ => unknown("bytes", e) }, _ => unknown("bytes", e) }
    }
}

pub fn sheet(e: &Expr, t: &Tables) -> R<Sheet> {
    Ok(Sheet { rules: t.rules, class_names: part(e, "class_names", t)?, outer_states: part(e, "outer_states", t)?, has_structural: part(e, "has_structural", t)?, media: part(e, "media", t)?, scheme: part(e, "scheme", t)? })
}
