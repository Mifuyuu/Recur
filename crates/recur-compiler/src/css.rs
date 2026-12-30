//! CSS to static Rust tables. Anything the runtime cannot do is an error here, never skipped.
use crate::diag::{closest, Diag, Level};
use cssparser::{Delimiter, Parser, Token};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub const TAGS: &[(&str, &str)] = &[
    ("body", "Body"), ("div", "Div"), ("span", "Span"), ("p", "P"), ("h1", "H1"), ("h2", "H2"), ("h3", "H3"), ("h4", "H4"),
    ("h5", "H5"), ("h6", "H6"), ("button", "Button"), ("section", "Section"), ("header", "Header"), ("footer", "Footer"),
    ("main", "Main"), ("nav", "Nav"), ("article", "Article"), ("aside", "Aside"), ("label", "Label"),
    ("form", "Form"), ("strong", "Strong"), ("b", "B"), ("em", "Em"), ("i", "I"), ("small", "Small"), ("code", "Code"), ("br", "Br"), ("img", "Img"), ("svg", "Svg"),
    ("input", "Input"), ("textarea", "Textarea"),
    ("ul", "Ul"), ("ol", "Ol"), ("li", "Li"), ("hr", "Hr"), ("pre", "Pre"),
];

const PROPERTIES: &[&str] = &[
    "display", "flex-direction", "flex-wrap", "flex-flow", "justify-content", "align-items", "align-content", "align-self", "flex",
    "flex-grow", "flex-shrink", "flex-basis", "order", "gap", "row-gap", "column-gap", "width", "height", "min-width", "min-height", "max-width",
    "max-height", "inline-size", "block-size", "min-inline-size", "min-block-size", "max-inline-size", "max-block-size",
    "margin", "margin-top", "margin-right", "margin-bottom", "margin-left",
    "margin-inline", "margin-inline-start", "margin-inline-end", "margin-block", "margin-block-start", "margin-block-end",
    "padding", "padding-top", "padding-right", "padding-bottom", "padding-left",
    "padding-inline", "padding-inline-start", "padding-inline-end", "padding-block", "padding-block-start", "padding-block-end",
    "border", "border-top", "border-right", "border-bottom", "border-left",
    "border-inline", "border-inline-start", "border-inline-end", "border-block", "border-block-start", "border-block-end",
    "border-width", "border-style", "border-color",
    "border-top-width", "border-right-width", "border-bottom-width", "border-left-width",
    "border-inline-width", "border-inline-start-width", "border-inline-end-width", "border-block-width", "border-block-start-width", "border-block-end-width",
    "border-top-color", "border-right-color", "border-bottom-color", "border-left-color",
    "border-inline-color", "border-inline-start-color", "border-inline-end-color", "border-block-color", "border-block-start-color", "border-block-end-color",
    "border-top-style", "border-right-style", "border-bottom-style", "border-left-style",
    "border-inline-style", "border-inline-start-style", "border-inline-end-style", "border-block-style", "border-block-start-style", "border-block-end-style",
    "border-radius", "border-top-left-radius", "border-top-right-radius", "border-bottom-right-radius", "border-bottom-left-radius",
    "border-start-start-radius", "border-start-end-radius", "border-end-end-radius", "border-end-start-radius",
    "background", "background-color", "background-image", "color", "font-size", "font-weight", "font-family", "line-height",
    "letter-spacing", "text-align", "text-transform", "text-overflow", "text-shadow", "white-space", "overflow", "overflow-x", "overflow-y", "box-sizing", "cursor",
    "outline", "outline-width", "outline-style", "outline-color", "outline-offset", "object-fit", "accent-color", "font-style", "text-decoration", "text-decoration-line",
    "overflow-wrap", "word-wrap", "resize", "aspect-ratio", "visibility", "list-style", "list-style-type",
    "position", "top", "right", "bottom", "left", "inset", "inset-inline", "inset-inline-start", "inset-inline-end", "inset-block", "inset-block-start", "inset-block-end",
    "z-index", "opacity", "transform", "box-shadow",
    "grid-template-columns", "grid-template-rows", "grid-template-areas", "grid-auto-columns", "grid-auto-rows", "grid-auto-flow",
    "grid-column", "grid-column-start", "grid-column-end", "grid-row", "grid-row-start", "grid-row-end", "grid-area",
    "justify-items", "justify-self", "place-items", "place-content", "place-self",
    "transition", "transition-property", "transition-duration", "transition-delay", "transition-timing-function",
    "animation", "animation-name", "animation-duration", "animation-delay", "animation-timing-function", "animation-iteration-count", "animation-direction",
    "animation-fill-mode", "animation-play-state",
    "pointer-events", "user-select", "overscroll-behavior", "will-change", "app-region",
];

/// Real CSS that Recur does not have yet. Listed so that the message can say so instead of "unknown".
const LATER: &[&str] = &[
    "transform-origin", "rotate", "scale", "translate", "transition-behavior",
    "grid", "grid-template", "float", "clear", "background-size", "background-position", "background-repeat", "background-clip", "background-origin", "background-attachment",
    "animation-timeline", "animation-composition", "fill", "stroke", "stroke-width",
    "font", "text-indent", "word-break", "vertical-align",
    "content", "filter", "backdrop-filter", "scroll-behavior", "scrollbar-width", "clip-path", "mix-blend-mode", "all", "appearance",
    "font-variant-numeric", "font-feature-settings", "font-stretch", "text-decoration-color", "text-decoration-style", "text-decoration-thickness", "text-underline-offset",
    "text-wrap", "hyphens", "tab-size", "caret-color", "object-position", "background-blend-mode", "isolation", "contain", "content-visibility", "overlay", "touch-action",
    "columns", "break-before", "break-after", "break-inside", "box-decoration-break", "border-collapse", "border-spacing", "table-layout", "caption-side",
    "perspective", "perspective-origin", "transform-style", "backface-visibility", "field-sizing", "color-scheme", "forced-color-adjust",
    "scroll-snap-type", "scroll-snap-align", "scroll-snap-stop", "scroll-margin", "scroll-margin-top", "scroll-padding", "list-style-position", "mask-image", "container-type", "overscroll-behavior-x", "overscroll-behavior-y",
];

type Pos = (usize, usize);
type Res<T> = Result<T, (Pos, String, Option<String>)>;

fn err<T>(p: Pos, m: impl Into<String>) -> Res<T> {
    Err((p, m.into(), None))
}
fn err_hint<T>(p: Pos, m: impl Into<String>, h: impl Into<String>) -> Res<T> {
    Err((p, m.into(), Some(h.into())))
}

#[derive(Clone, Debug, PartialEq)]
enum V {
    Ident(String),
    Num(f32),
    Pct(f32),
    Dim(f32, String),
    Hash(String),
    Func(String, Vec<(V, Pos)>),
    Str(String),
    Url(String),
    Comma,
    Slash,
    Other(String),
}
type Vals = Vec<(V, Pos)>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Comb {
    Desc,
    Child,
    Next,
    Later,
}
impl Comb {
    fn emit(self) -> &'static str {
        match self {
            Comb::Desc => "Comb::Desc",
            Comb::Child => "Comb::Child",
            Comb::Next => "Comb::Next",
            Comb::Later => "Comb::Later",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Check {
    First,
    Last,
    Only,
    Empty,
    Nth(i16, i16),
    NthLast(i16, i16),
    Not(Vec<Compound>),
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Compound {
    pub tag: Option<String>,
    /// `[type="checkbox"]` and the like, as the name of the `Tag`.
    pub kind: Option<&'static str>,
    pub classes: Vec<String>,
    pub states: u8,
    pub checks: Vec<Check>,
    /// `:is()`, or `:where()` whose weight does not count. `expand` puts them in their place.
    either: Vec<(bool, Vec<Selector>)>,
}
impl Compound {
    fn weight(&self) -> u32 {
        let mut w = ((self.classes.len() as u32 + self.states.count_ones() + self.kind.is_some() as u32) << 8) + self.tag.is_some() as u32;
        for c in &self.checks {
            w += match c {
                // Only the heaviest of the list counts.
                Check::Not(list) => list.iter().map(Compound::weight).max().unwrap_or(0),
                _ => 1 << 8,
            };
        }
        w
    }
    fn collect_classes(&self, out: &mut Vec<String>) {
        out.extend(self.classes.iter().cloned());
        for c in &self.checks {
            if let Check::Not(list) = c {
                list.iter().for_each(|x| x.collect_classes(out));
            }
        }
    }
    fn all_states(&self) -> u8 {
        let mut s = self.states;
        for c in &self.checks {
            if let Check::Not(list) = c {
                s |= list.iter().fold(0, |a, x| a | x.all_states());
            }
        }
        s
    }
    fn is_structural(&self) -> bool {
        self.checks.iter().any(|c| match c {
            Check::Not(list) => list.iter().any(Compound::is_structural),
            _ => true,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Selector {
    parts: Vec<Compound>,
    comb: Vec<Comb>,
    /// How much more or less it weighs than its parts, because of `:is()` and `:where()`.
    more: i32,
}
impl Selector {
    fn weight(&self) -> i32 {
        self.parts.iter().map(|p| p.weight() as i32).sum::<i32>() + self.more
    }
    /// The same without `:is()` and `:where()`: one selector for each that they allow.
    fn expand(mut self, at: Pos) -> Res<Vec<Selector>> {
        let Some(i) = self.parts.iter().position(|p| !p.either.is_empty()) else { return Ok(vec![self]) };
        let (counts, list) = self.parts[i].either.remove(0);
        let weight = if counts { list.iter().map(Selector::weight).max().unwrap_or(0) } else { 0 };
        let mut out = Vec::new();
        for mut s in list {
            if i > 0 && s.parts.len() > 1 {
                return err_hint(at, "A selector of several parts in :is() or :where() can only be the start of a selector", "Write it out, such as .a .b .c instead of .a :is(.b .c)");
            }
            let mut new = self.clone();
            new.more += weight + s.more - s.weight();
            let (last, me) = (s.parts.pop().unwrap(), &mut new.parts[i]);
            if me.tag.is_some() && last.tag.is_some() && me.tag != last.tag {
                continue; // Nothing is both.
            }
            me.tag = me.tag.take().or(last.tag);
            me.kind = me.kind.or(last.kind);
            me.states |= last.states;
            me.classes.extend(last.classes);
            me.checks.extend(last.checks);
            new.parts.splice(..0, s.parts);
            new.comb.splice(..0, s.comb);
            out.extend(new.expand(at)?);
        }
        Ok(out)
    }
}

struct RawDecl {
    name: String,
    name_pos: Pos,
    value: Vals,
}
struct RawVar {
    file: usize,
    media: u8,
    layer: Option<usize>,
    order: usize,
    decls: Vec<RawDecl>,
}
struct RawRule {
    file: usize,
    media: u8,
    layer: Option<usize>,
    selectors: Vec<Selector>,
    decls: Vec<RawDecl>,
}

/// Where a rule is, and what `&` stands for in it.
#[derive(Clone, Copy)]
struct Place<'a> {
    media: u8,
    layer: Option<usize>,
    selectors: &'a [Selector],
}

/// `@keyframes`, as written: each part with its places in time.
struct RawKeys {
    file: usize,
    name: String,
    parts: Vec<(Vec<f32>, Pos, Vec<RawDecl>)>,
}
/// What the value of a declaration may refer to.
struct Known<'a> {
    fonts: &'a [Font],
    keys: &'a [String],
}

pub struct Font {
    pub family: String,
    pub weight: u16,
    /// `plex` for the one that comes with Recur.
    pub path: PathBuf,
}

/// A rule ready to be written out.
pub struct OutRule {
    parts: Vec<Compound>,
    comb: Vec<Comb>,
    decls: Vec<String>,
    media: u8,
}

#[derive(Default)]
pub struct Css {
    files: Vec<PathBuf>,
    /// Those of them that belong to a package.
    pub packages: Vec<PathBuf>,
    layers: Vec<String>,
    raw: Vec<RawRule>,
    raw_vars: Vec<RawVar>,
    raw_keys: Vec<RawKeys>,
    /// `@property`: whether children inherit it, and its first value.
    props: BTreeMap<String, (bool, Option<Vals>)>,
    var_order: usize,
    /// Finished `@keyframes` and conditions of `@media`, as Rust.
    keys: Vec<String>,
    media: Vec<String>,
    vars: BTreeMap<String, Vals>,
    /// Other values for variables while a condition holds, in the order they are written.
    var_media: Vec<(u8, BTreeMap<String, Vals>)>,
    /// `color-scheme`, as the runtime takes it.
    scheme: u8,
    pub fonts: Vec<Font>,
    pub rules: Vec<OutRule>,
    /// Mistakes in rules that need these classes, by their place in `diags`.
    doubtful: Vec<(usize, Vec<String>)>,
    /// The classes that elements have, if they are known.
    worn: Option<BTreeSet<String>>,
    pub diags: Vec<Diag>,
}

fn is_root_selector(head: &str) -> bool {
    let mut any = false;
    for part in head.split(',') {
        let p = part.trim();
        if p.is_empty() {
            return false;
        }
        if p != ":root" && p != ":host" {
            return false;
        }
        any = true;
    }
    any
}

impl Css {
    fn report(&mut self, file: usize, level: Level, pos: Pos, message: String, hint: Option<String>) {
        self.diags.push(Diag { level, file: self.files[file].clone(), span: pos, message, hint });
    }

    /// The number of a layer, in the order in which their names first appear. `a.b` is a part of `a`.
    fn layer_index(&mut self, name: &str) -> usize {
        if let Some((outer, _)) = name.rsplit_once('.') {
            self.layer_index(outer);
        }
        self.layers.iter().position(|l| l == name).unwrap_or_else(|| {
            self.layers.push(name.to_string());
            self.layers.len() - 1
        })
    }
    /// What decides before the weight of the selector does: later layers win, then what is in none. Rules of a layer win over the
    /// layers in it.
    fn rank(&self, file: usize, layer: Option<usize>) -> Vec<usize> {
        if self.layers.is_empty() {
            return Vec::new();
        }
        // As if all of recur/ui was in a layer before those of the packages, and these before those of the app, so that the
        // classes of Tailwind can change them.
        let whose = if self.files[file] == Path::new("recur/ui.css") { 0 } else if self.packages.contains(&self.files[file]) { 1 } else { 2 };
        let name = layer.map_or("", |l| &self.layers[l]);
        let ends = name.match_indices('.').map(|d| d.0).chain((!name.is_empty()).then_some(name.len()));
        std::iter::once(whose).chain(ends.map(|e| self.layers.iter().position(|l| *l == name[..e]).unwrap())).chain([usize::MAX]).collect()
    }

    /// Puts the CSS that comes with Recur before what is there, whenever it is imported.
    pub fn add_first(&mut self, path: &Path, source: &str) {
        let old_layers = std::mem::take(&mut self.layers);
        let raw = std::mem::take(&mut self.raw);
        let raw_vars = std::mem::take(&mut self.raw_vars);
        let props = std::mem::take(&mut self.props);
        let scheme = std::mem::take(&mut self.scheme);
        self.add_file(path, source);
        let remap: Vec<usize> = old_layers.iter().map(|n| self.layer_index(n)).collect();
        for mut r in raw {
            r.layer = r.layer.map(|i| remap[i]);
            self.raw.push(r);
        }
        for mut v in raw_vars {
            v.layer = v.layer.map(|i| remap[i]);
            v.order = self.var_order;
            self.var_order += 1;
            self.raw_vars.push(v);
        }
        self.props.extend(props);
        if scheme != 0 {
            self.scheme = scheme;
        }
    }

    pub fn add_file(&mut self, path: &Path, source: &str) {
        if self.files.iter().any(|f| f == path) {
            return;
        }
        self.files.push(path.to_path_buf());
        let file = self.files.len() - 1;
        self.rules_in(&mut Parser::new(source), path, source, file, 0, None);
    }

    /// Everything up to the end of the file, or of the braces of a `@media` / `@layer` / `@supports`.
    fn rules_in(&mut self, p: &mut Parser, path: &Path, source: &str, file: usize, media: u8, layer: Option<usize>) {
        loop {
            p.skip_whitespace();
            if p.is_exhausted() {
                break;
            }
            let start = p.position().byte_index();
            let is_at = matches!(p.try_parse(|p| p.next().cloned().map_err(|_| ()).and_then(|t| if matches!(t, Token::AtKeyword(_)) { Ok(t) } else { Err(()) })), Ok(_));
            if is_at {
                let named = p.position().byte_index();
                let head = source[start..named].to_ascii_lowercase();
                let _ = p.parse_until_before(Delimiter::CurlyBracketBlock | Delimiter::Semicolon, |p| -> Result<(), cssparser::ParseError<()>> { while p.next().is_ok() {} Ok(()) });
                let end = p.position().byte_index();
                let block = matches!(p.next(), Ok(Token::CurlyBracketBlock));
                match head.as_str() {
                    "@font-face" if block && media == 0 => {
                        let d = self.block(p, source, file, None);
                        self.font_face(path, file, (start, end), d);
                    }
                    "@keyframes" if block && media == 0 => self.keyframes(p, source, file, (named, end)),
                    "@layer" => {
                        let outer = layer.map_or(String::new(), |l| self.layers[l].clone() + ".");
                        let text = source[named..end].trim();
                        // One without a name is another layer each time.
                        let text = if block && text.is_empty() { format!("({})", self.layers.len()) } else { text.to_string() };
                        let names: Vec<&str> = text.split(',').map(str::trim).collect();
                        if block && names.len() > 1 || names.iter().any(|n| n.split('.').any(|n| n.is_empty() || n.contains(char::is_whitespace))) {
                            self.report(file, Level::Error, (start, end.max(start + 1)), "This @layer cannot be read".into(), Some("Such as @layer base, utilities; to set the order, or @layer base { ... } with one name".into()));
                        }
                        let last = names.iter().map(|n| self.layer_index(&format!("{outer}{n}"))).last();
                        if block {
                            self.rules_inside(p, path, source, file, media, last);
                        }
                    }
                    "@property" if block => {
                        let decls = self.block(p, source, file, None);
                        self.property_rule(file, (start, end.max(start + 1)), source[named..end].trim(), decls);
                    }
                    "@supports" | "@media" if block => {
                        let on = if head == "@media" { self.condition(&source[named..end], named, media) } else { eval_supports(&source[named..end], named).map(|yes| yes.then_some(media)) };
                        match on {
                            Ok(Some(n)) => self.rules_inside(p, path, source, file, n, layer),
                            Ok(None) => skip_block(p),
                            Err((pos, m, h)) => {
                                self.report(file, Level::Error, pos, m, h);
                                self.rules_inside(p, path, source, file, media, layer);
                            }
                        }
                    }
                    _ => {
                        if block {
                            skip_block(p);
                        }
                        let (message, hint) = match head.as_str() {
                            "@import" => ("@import is not supported yet".to_string(), Some("Use import \"./file-name.css\" in the .tsx file instead")),
                            "@font-face" | "@keyframes" if block => (format!("{head} inside @media is not supported yet"), Some("Move it outside, then choose it with a rule in @media")),
                            "@font-face" | "@keyframes" | "@media" | "@property" | "@supports" => (format!("{{ }} is missing after {head}"), None),
                            _ => (format!("{head} is not supported yet"), None),
                        };
                        self.report(file, Level::Error, (start, end.max(start + 1)), message, hint.map(String::from));
                    }
                }
                continue;
            }
            let _ = p.parse_until_before(Delimiter::CurlyBracketBlock, |p| -> Result<(), cssparser::ParseError<()>> { while p.next().is_ok() {} Ok(()) });
            let end = p.position().byte_index();
            let has_block = matches!(p.next(), Ok(Token::CurlyBracketBlock));
            if !has_block {
                self.report(file, Level::Error, (start, end), "{ } is missing after the selector".into(), None);
                break;
            }
            let head = source[start..end].trim_end();
            if is_root_selector(head) {
                let decls = self.block(p, source, file, None);
                let order = self.var_order;
                self.var_order += 1;
                self.raw_vars.push(RawVar { file, media, layer, order, decls });
                continue;
            }
            match selectors(head, start, &[]) {
                Ok(selectors) => {
                    let first = self.raw.len();
                    self.style_rule(p, source, file, Place { media, layer, selectors: &selectors });
                    if head == "body" {
                        for i in first..self.raw.len() {
                            if let Some(k) = self.raw[i].decls.iter().position(|d| d.name == "color-scheme") {
                                let d = self.raw[i].decls.remove(k);
                                self.color_scheme(file, media, &d);
                            }
                        }
                    }
                }
                Err((pos, m, h)) => {
                    skip_block(p);
                    self.report(file, Level::Error, pos, m, h);
                }
            }
        }
    }
    fn rules_inside(&mut self, p: &mut Parser, path: &Path, source: &str, file: usize, media: u8, layer: Option<usize>) {
        let _ = p.parse_nested_block(|p| -> Result<(), cssparser::ParseError<()>> {
            self.rules_in(p, path, source, file, media, layer);
            Ok(())
        });
    }

    fn property_rule(&mut self, file: usize, at: Pos, name: &str, decls: Vec<RawDecl>) {
        if !name.starts_with("--") || name.contains(char::is_whitespace) {
            return self.report(file, Level::Error, at, "@property needs a variable name starting with --".into(), Some("Such as @property --tw-border-style { syntax: \"*\"; inherits: false; initial-value: solid; }".into()));
        }
        let (mut inherits, mut first) = (None, None);
        for d in decls {
            match (d.name.as_str(), &d.value[..]) {
                ("syntax", _) => {}
                ("inherits", [(V::Ident(s), _)]) if s == "true" || s == "false" => inherits = Some(s == "true"),
                ("inherits", _) => return self.report(file, Level::Error, d.name_pos, "inherits must be true or false".into(), None),
                ("initial-value", _) => first = Some(d.value).filter(|v| !v.is_empty()),
                _ => self.report(file, Level::Error, d.name_pos, format!("Unknown descriptor {} in @property", d.name), Some("Available: syntax, inherits and initial-value".into())),
            }
        }
        match inherits {
            Some(i) => { self.props.insert(name.into(), (i, first)); }
            None => self.report(file, Level::Error, at, format!("@property {name} needs inherits"), Some("Such as inherits: false;".into())),
        }
    }

    fn color_scheme(&mut self, file: usize, media: u8, d: &RawDecl) {
        let words: Vec<&str> = d.value.iter().filter_map(|v| match &v.0 { V::Ident(s) => Some(s.as_str()), _ => None }).collect();
        let hint = "Write color-scheme: light dark to make the background, text fields, buttons and scrollbars dark when the system is";
        if media != 0 {
            return self.report(file, Level::Error, d.name_pos, "color-scheme cannot be set in @media".into(), Some(hint.into()));
        }
        self.scheme = match words[..] {
            ["light" | "normal"] => 0,
            ["light", "dark"] | ["dark", "light"] => 1,
            ["dark"] => 2,
            _ => return self.report(file, Level::Error, d.name_pos, "color-scheme cannot have this value".into(), Some(hint.into())),
        };
    }
    /// Every condition of `media`, as one that has to hold together with those of `more`.
    fn both(&mut self, a: u8, b: u8) -> Option<u8> {
        if a == 0 || b == 0 || a == b {
            return Some(a.max(b));
        }
        let split = |m: &str| -> Vec<Vec<String>> { m.split(" | ").map(|a| a.split(" & ").map(String::from).collect()).collect() };
        let (x, y) = (split(&self.media[a as usize - 1]), split(&self.media[b as usize - 1]));
        let mut any: Vec<String> = Vec::new();
        for l in &x {
            for r in &y {
                let mut all = l.clone();
                all.extend(r.iter().filter(|c| !l.contains(c)).cloned());
                // `dark` and `light` at once never holds.
                let other = |c: &String| if c.contains("(true)") { c.replace("(true)", "(false)") } else { c.replace("(false)", "(true)") };
                if !all.iter().any(|c| other(c) != *c && all.contains(&other(c))) {
                    any.push(all.join(" & "));
                }
            }
        }
        if any.is_empty() {
            return None;
        }
        let code = any.join(" | ");
        let i = self.media.iter().position(|m| *m == code).unwrap_or_else(|| {
            self.media.push(code);
            self.media.len() - 1
        });
        Some(i as u8 + 1)
    }
    /// Variables that this value uses, also by way of others.
    fn uses(&self, v: &[(V, Pos)], scoped: &ScopedVars, out: &mut Vec<String>) {
        for (x, _) in v {
            let V::Func(n, args) = x else { continue };
            if let (true, Some((V::Ident(name), _))) = (n == "var", args.first()) {
                if !out.contains(name) {
                    out.push(name.clone());
                    let own = scoped.id(name).filter(|id| scoped.own.contains_key(&scoped.names[*id as usize]));
                    let own = own.into_iter().flat_map(|id| scoped.vals[id as usize].iter().filter_map(|v| v.1.as_ref()));
                    self.vars.get(name).into_iter().chain(self.var_media.iter().filter_map(|m| m.1.get(name))).chain(own).for_each(|v| self.uses(v, scoped, out));
                }
            }
            self.uses(args, scoped, out);
        }
    }

    /// The number of a condition, counted from 1. `Ok(None)` means it never holds (dead branch).
    fn condition(&mut self, text: &str, base: usize, outer: u8) -> Res<Option<u8>> {
        let any = match media(text, base)? {
            MediaResult::Never => return Ok(None),
            MediaResult::Always => return Ok(Some(outer)),
            MediaResult::Some(any) => any,
        };
        let any = if outer != 0 {
            let o: Vec<Vec<String>> = self.media[outer as usize - 1].split(" | ").map(|a| a.split(" & ").map(String::from).collect()).collect();
            o.iter().flat_map(|o| any.iter().map(|a| [o.clone(), a.clone()].concat())).collect()
        } else {
            any
        };
        let code = any.iter().map(|a| a.join(" & ")).collect::<Vec<_>>().join(" | ");
        if let Some(i) = self.media.iter().position(|m| *m == code) {
            return Ok(Some(i as u8 + 1));
        }
        if self.media.len() == 64 {
            return err((base, base + text.trim_end().len()), "There are more than 64 different @media conditions");
        }
        self.media.push(code);
        Ok(Some(self.media.len() as u8))
    }

    fn keyframes(&mut self, p: &mut Parser, source: &str, file: usize, at: Pos) {
        let name = source[at.0..at.1].trim();
        let pos = { let s = at.0 + source[at.0..at.1].find(name).unwrap_or(0); (s, (s + name.len()).max(s + 1)) };
        let plain = name.trim_matches(['"', '\'']);
        let mut parts = Vec::new();
        let _ = p.parse_nested_block(|p| -> Result<(), cssparser::ParseError<()>> {
            loop {
                p.skip_whitespace();
                if p.is_exhausted() {
                    return Ok(());
                }
                let start = p.position().byte_index();
                let mut v = Vec::new();
                let _ = p.parse_until_before(Delimiter::CurlyBracketBlock, |p| -> Result<(), cssparser::ParseError<()>> { read_values(p, &mut v); Ok(()) });
                let end = p.position().byte_index();
                if !matches!(p.next(), Ok(Token::CurlyBracketBlock)) {
                    self.report(file, Level::Error, (start, end.max(start + 1)), "{ } is missing in @keyframes".into(), None);
                    return Ok(());
                }
                let decls = self.block(p, source, file, None);
                let times: Res<Vec<f32>> = commas(&v, (start, end), |x| match &x.0 {
                    V::Ident(s) if s.eq_ignore_ascii_case("from") => Ok(0.0),
                    V::Ident(s) if s.eq_ignore_ascii_case("to") => Ok(1.0),
                    V::Pct(n) if (0.0..=1.0).contains(n) => Ok(*n),
                    _ => err_hint(x.1, "A step in @keyframes must be from, to, or 0% to 100%", "Such as 50% { opacity: 1; }"),
                });
                match times {
                    Ok(t) => parts.push((t, (start, end), decls)),
                    Err((p, m, h)) => self.report(file, Level::Error, p, m, h),
                }
            }
        });
        if plain.is_empty() || plain.contains(char::is_whitespace) || plain == "none" {
            return self.report(file, Level::Error, pos, "@keyframes needs one name".into(), Some("Such as @keyframes spin { ... }".into()));
        }
        if parts.is_empty() {
            return self.report(file, Level::Error, pos, format!("@keyframes {plain} has no steps in it"), Some("Such as from { opacity: 0; } to { opacity: 1; }".into()));
        }
        // The last one with a name counts, as in CSS.
        self.raw_keys.retain(|k| k.name != plain);
        self.raw_keys.push(RawKeys { file, name: plain.into(), parts });
    }

    /// Turns `@keyframes` into Rust. Returns whether it turns things around.
    fn finish_keys(&mut self, k: RawKeys, known: &Known, scoped: &ScopedVars) -> bool {
        // Declarations of each part, and which properties it says something about.
        struct Part { at: f32, decls: Vec<String>, props: Vec<String>, ease: Option<String> }
        let mut parts: Vec<Part> = Vec::new();
        // For each property the exact longhands that the first part with it sets.
        let mut sets: Vec<(String, Vec<String>)> = Vec::new();
        for (times, _, decls) in &k.parts {
            let (mut out, mut props, mut ease_, mut mine): (Vec<String>, Vec<String>, Option<String>, Vec<(String, Vec<String>, Pos)>) = Default::default();
            for d in decls {
                let mut u = Vec::new();
                self.uses(&d.value, scoped, &mut u);
                if let Some(n) = u.iter().find(|n| self.var_media.iter().any(|m| m.1.contains_key(*n))) {
                    let m = format!("In @keyframes, the variable {n} always has its normal value and does not follow @media");
                    self.report(k.file, Level::Warning, d.name_pos, m, None);
                } else if let Some(n) = u.iter().find(|n| scoped.id(n).is_some()) {
                    let m = format!("In @keyframes, the variable {n} always has its value from :root, not the one that other rules give it");
                    self.report(k.file, Level::Warning, d.name_pos, m, None);
                }
                let done: Res<()> = (|| {
                    if d.name.starts_with("--") {
                        return err(d.name_pos, "CSS variables can only be declared in :root");
                    }
                    let v = substitute(&d.value, &self.vars, 0)?;
                    if v.is_empty() {
                        return err(d.name_pos, format!("{} has no value", d.name));
                    }
                    if d.name == "animation-timing-function" {
                        ease_ = Some(ease(one(&v, d.name_pos)?)?.ok_or((v[0].1, "This timing is not valid".to_string(), Some("Such as ease-out or linear".to_string())))?);
                        return Ok(());
                    }
                    let what = moves(&(V::Ident(d.name.clone()), d.name_pos), "@keyframes")?;
                    if d.name == "all" {
                        return err(d.name_pos, "all cannot be used in @keyframes");
                    }
                    let list = declaration(&d.name, d.name_pos, &v, known, &mut Vec::new())?;
                    if list.iter().any(|d| d.starts_with("Decl::Gradients(&[G")) {
                        return err_hint(v[0].1, "A gradient cannot change smoothly yet", "Move or fade the box that has the gradient instead, with transform or opacity");
                    }
                    for w in what {
                        let keys: Vec<String> = list.iter().filter(|d| !d.starts_with("Decl::Gradients")).map(|d| longhand(d)).collect();
                        match mine.iter_mut().find(|m| m.0 == w) {
                            Some(m) => m.1.extend(keys),
                            None => mine.push((w.clone(), keys, d.name_pos)),
                        }
                        if !props.contains(&w) {
                            props.push(w);
                        }
                    }
                    out.extend(list.into_iter().filter(|d| !d.starts_with("Decl::Gradients")));
                    Ok(())
                })();
                if let Err((p, m, h)) = done {
                    self.report(k.file, Level::Error, p, m, h);
                }
            }
            for (w, mut keys, pos) in mine {
                keys.sort();
                keys.dedup();
                match sets.iter().find(|s| s.0 == w) {
                    Some(s) if s.1 != keys => self.report(k.file, Level::Error, pos, format!("Every step of @keyframes {} must set the same sides", k.name), Some("For example, if one step has both top and left, every other step that has one of them needs both".into())),
                    Some(_) => {}
                    None => sets.push((w, keys)),
                }
            }
            for &at in times {
                match parts.iter_mut().find(|p| p.at == at) {
                    Some(p) => {
                        p.decls.extend(out.iter().cloned());
                        props.iter().for_each(|x| if !p.props.contains(x) { p.props.push(x.clone()) });
                        p.ease = ease_.clone().or(p.ease.take());
                    }
                    None => parts.push(Part { at, decls: out.clone(), props: props.clone(), ease: ease_.clone() }),
                }
            }
        }
        parts.sort_by(|a, b| a.at.total_cmp(&b.at));
        let list: Vec<String> = parts.iter().map(|p| format!("Frame {{ at: {}, decls: &[{}], props: &[{}], ease: {} }}", f(p.at), p.decls.join(", "), p.props.join(", "), p.ease.as_ref().map_or("None".into(), |e| format!("Some({e})")))).collect();
        let all: Vec<&str> = sets.iter().map(|s| s.0.as_str()).collect();
        self.keys.push(format!("Keyframes {{ frames: &[{}], props: &[{}] }}", list.join(", "), all.join(", ")));
        parts.iter().flat_map(|p| &p.decls).any(|d| turns(d))
    }

    fn style_rule(&mut self, p: &mut Parser, source: &str, file: usize, rule: Place) {
        let first = self.raw.len();
        let decls = self.block(p, source, file, Some(rule));
        // An empty one still says that its classes are there.
        if !decls.is_empty() || self.raw.len() == first {
            self.raw.push(RawRule { file, media: rule.media, layer: rule.layer, selectors: rule.selectors.to_vec(), decls });
        }
    }

    /// The declarations between `{` and `}`. In a rule there may be others, which become rules of their own.
    fn block(&mut self, p: &mut Parser, source: &str, file: usize, rule: Option<Place>) -> Vec<RawDecl> {
        let mut out = Vec::new();
        self.block_into(p, source, file, rule, &mut out);
        out
    }
    fn block_into(&mut self, p: &mut Parser, source: &str, file: usize, rule: Option<Place>, out: &mut Vec<RawDecl>) {
        let _ = p.parse_nested_block(|p| -> Result<(), cssparser::ParseError<()>> {
            loop {
                p.skip_whitespace();
                if p.is_exhausted() {
                    break;
                }
                let start = p.position().byte_index();
                let name = match (p.next().cloned(), rule) {
                    (Ok(Token::Ident(n)), _) => n.to_string(),
                    (Ok(Token::Semicolon), _) => continue,
                    (Ok(Token::AtKeyword(_) | Token::Delim('&')), Some(rule)) => {
                        self.nested(p, source, file, rule, start, out);
                        continue;
                    }
                    _ => {
                        let hint = if rule.is_some() { "A rule inside a rule starts with &, such as &:hover { ... } or & .title { ... }" } else { "Rules cannot be written inside this one" };
                        self.report(file, Level::Error, (start, start + 1), "A property name must go here".into(), Some(hint.into()));
                        let _ = p.parse_until_after(Delimiter::Semicolon, |p| -> Result<(), cssparser::ParseError<()>> { while p.next().is_ok() {} Ok(()) });
                        continue;
                    }
                };
                let name_pos = (start, p.position().byte_index());
                if p.expect_colon().is_err() {
                    self.report(file, Level::Error, name_pos, format!(": is missing after {name}"), None);
                    let _ = p.parse_until_after(Delimiter::Semicolon, |p| -> Result<(), cssparser::ParseError<()>> { while p.next().is_ok() {} Ok(()) });
                    continue;
                }
                let mut value = Vec::new();
                let _ = p.parse_until_before(Delimiter::Semicolon, |p| -> Result<(), cssparser::ParseError<()>> {
                    read_values(p, &mut value);
                    Ok(())
                });
                let last_end = p.position().byte_index();
                let _ = p.next();
                // A missing semicolon swallows the next line; say that instead of a strange value error.
                if source[name_pos.1..last_end].contains('\n') && value.iter().skip(1).any(|(v, _)| matches!(v, V::Other(s) if s == ":")) {
                    let line_end = name_pos.1 + source[name_pos.1..].find('\n').unwrap();
                    self.report(file, Level::Error, (line_end.saturating_sub(1), line_end), format!("; is missing at the end of the line of {name}"), None);
                    continue;
                }
                let mut lower = if name.starts_with("--") { name } else { name.to_ascii_lowercase() };
                // The name it has in Electron.
                if lower == "-webkit-app-region" {
                    lower = "app-region".into();
                }
                out.push(RawDecl { name: lower, name_pos, value });
            }
            Ok(())
        });
    }
    /// `&:hover { ... }`, `@media ... { ... }` or `@supports ... { ... }` inside a rule.
    fn nested(&mut self, p: &mut Parser, source: &str, file: usize, rule: Place, start: usize, out: &mut Vec<RawDecl>) {
        let named = p.position().byte_index();
        let _ = p.parse_until_before(Delimiter::CurlyBracketBlock | Delimiter::Semicolon, |p| -> Result<(), cssparser::ParseError<()>> { while p.next().is_ok() {} Ok(()) });
        let end = p.position().byte_index();
        let at = (start, end.max(start + 1));
        let head = source[start..named].to_ascii_lowercase();
        if !matches!(p.next(), Ok(Token::CurlyBracketBlock)) {
            return self.report(file, Level::Error, at, format!("{{ }} is missing after {head}"), None);
        }
        let inner = match head.as_str() {
            "&" => selectors(source[start..end].trim_end(), start, rule.selectors).map(|s| Some((rule.media, Some(s)))),
            "@media" => self.condition(&source[named..end], named, rule.media).map(|n| Some((n?, None))),
            "@supports" => eval_supports(&source[named..end], named).map(|yes| yes.then_some((rule.media, None))),
            _ => err(at, format!("{head} inside a rule is not supported yet")),
        };
        match inner {
            // Nothing is different in there.
            Ok(Some((media, None))) if media == rule.media => self.block_into(p, source, file, Some(rule), out),
            Ok(Some((media, selectors))) => {
                // Of two that weigh the same the later one counts, so they stay in the order they are written.
                if !out.is_empty() {
                    self.raw.push(RawRule { file, media: rule.media, layer: rule.layer, selectors: rule.selectors.to_vec(), decls: std::mem::take(out) });
                }
                self.style_rule(p, source, file, Place { media, selectors: selectors.as_deref().unwrap_or(rule.selectors), ..rule });
            }
            Ok(None) => skip_block(p),
            Err((pos, m, h)) => {
                skip_block(p);
                self.doubt(rule.selectors);
                self.report(file, Level::Error, pos, m, h);
            }
        }
    }
    /// The mistake that is reported next only matters if an element has these classes.
    fn doubt(&mut self, selectors: &[Selector]) {
        // With several selectors one of them may still be on the page.
        if let [s] = selectors {
            self.doubtful.push((self.diags.len(), s.parts.iter().flat_map(|p| p.classes.clone()).collect()));
        }
    }

    fn font_face(&mut self, css: &Path, file: usize, at: Pos, decls: Vec<RawDecl>) {
        let (mut family, mut weight, mut src) = (None, 400, None);
        for d in decls {
            let r: Res<()> = (|| {
                match (d.name.as_str(), &d.value[..]) {
                    ("font-family", [(V::Str(s) | V::Ident(s), _)]) => family = Some(s.clone()),
                    ("font-weight", v) => weight = font_weight(v, d.name_pos)?,
                    ("font-style", [(V::Ident(s), _)]) if s == "normal" => {}
                    ("src", [(V::Url(s), p), ..]) if d.value.len() == 1 || matches!(d.value[1].0, V::Func(ref n, _) if n == "format") && d.value.len() == 2 => src = Some((s.clone(), *p)),
                    ("src", _) => return err_hint(d.name_pos, "src must be a single url(...)", "Such as src: url(\"./fonts/MyFont.ttf\")"),
                    _ => return err(d.name_pos, format!("This use of {} in @font-face is not supported yet", d.name)),
                }
                Ok(())
            })();
            if let Err((p, m, h)) = r {
                self.report(file, Level::Error, p, m, h);
            }
        }
        let (Some(family), Some((src, p))) = (family, src) else {
            return self.report(file, Level::Error, at, "@font-face needs both font-family and src".into(), None);
        };
        if css == Path::new("recur/ui.css") {
            return self.fonts.push(Font { family, weight, path: src.into() });
        }
        let path = css.parent().unwrap_or(Path::new(".")).join(&src);
        match std::fs::read(&path) {
            Err(_) => self.report(file, Level::Error, p, format!("Cannot find the font file {src}"), None),
            Ok(data) if ttf_parser::Face::parse(&data, 0).is_err() => {
                self.report(file, Level::Error, p, format!("Cannot open the font {src}"), Some("Use a .ttf or .otf file (.woff and .woff2 are not supported yet)".into()))
            }
            Ok(_) => self.fonts.push(Font { family, weight, path }),
        }
    }

    /// Resolves variables and turns every rule into declarations the runtime knows.
    pub fn finish(&mut self) {
        // Seed variables with `@property` initial-values, then apply `:root`/`:host` blocks in cascade layer order.
        self.vars = self.props.iter().filter_map(|(k, v)| Some((k.clone(), v.1.clone()?))).collect();
        self.var_media.clear();
        let mut raw_vars = std::mem::take(&mut self.raw_vars);
        raw_vars.sort_by_cached_key(|v| (self.rank(v.file, v.layer), v.order));
        for v in raw_vars {
            for d in v.decls {
                if d.name == "color-scheme" {
                    self.color_scheme(v.file, v.media, &d);
                } else if !d.name.starts_with("--") {
                    self.report(v.file, Level::Error, d.name_pos, ":root can only have variables that start with -- and color-scheme".into(), Some("Move it to body".into()));
                } else if v.media != 0 {
                    let i = self.var_media.iter().position(|m| m.0 == v.media).unwrap_or_else(|| {
                        self.var_media.push((v.media, BTreeMap::new()));
                        self.var_media.len() - 1
                    });
                    self.var_media[i].1.insert(d.name, d.value);
                } else {
                    self.var_media.iter_mut().for_each(|m| { m.1.remove(&d.name); });
                    self.vars.insert(d.name, d.value);
                }
            }
        }

        let raw = std::mem::take(&mut self.raw);
        let fonts = std::mem::take(&mut self.fonts);
        let mut raw_keys = std::mem::take(&mut self.raw_keys);
        let names: Vec<String> = raw_keys.iter().map(|k| k.name.clone()).collect();
        let known = Known { fonts: &fonts, keys: &names };
        let base = self.vars.clone();

        // Variables that only `:root` declares are put in here and cost nothing later. One that another rule declares too is
        // worked out by the runtime for every element, from a list of all the values it can have.
        let mut scoped = ScopedVars::default();
        scoped.names = raw.iter().flat_map(|r| &r.decls).filter(|d| d.name.starts_with("--")).map(|d| d.name.clone()).collect();
        scoped.names.sort();
        scoped.names.dedup();
        scoped.vals.resize_with(scoped.names.len(), Vec::new);
        scoped.own = self.props.iter().filter(|p| !p.1.0).map(|(k, v)| (k.clone(), v.1.clone())).collect();
        let sets: Vec<(u16, &RawRule, &RawDecl)> = raw.iter().flat_map(|r| r.decls.iter().map(move |d| (r, d))).filter_map(|(r, d)| Some((scoped.id(&d.name)?, r, d))).collect();
        let mut order = Vec::new();
        for (id, r, d) in &sets {
            if !in_order(*id, &sets, &scoped, &mut Vec::new(), &mut order) {
                self.report(r.file, Level::Error, d.name_pos, format!("The variable {} refers to itself in a circle", d.name), None);
                break;
            }
        }
        for id in order {
            for (_, _, d) in sets.iter().filter(|s| s.0 == id) {
                if scoped.own.contains_key(&d.name) {
                    scoped.intern(id, Some(d.value.clone()));
                    continue;
                }
                let mut names = Vec::new();
                self.uses(&d.value, &scoped, &mut names);
                let other: Vec<usize> = (0..self.var_media.len()).filter(|&m| names.iter().any(|n| self.var_media[m].1.contains_key(n))).collect();
                if other.len() > 3 {
                    continue; // Reported below.
                }
                let mut can_be = Vec::new();
                for set in 0u32..1 << other.len() {
                    let mut root = base.clone();
                    other.iter().enumerate().filter(|(i, _)| set >> i & 1 != 0).for_each(|(_, m)| root.extend(self.var_media[*m].1.clone()));
                    let pick = Pick { root: &root, scoped: &scoped, sets_own: Vec::new(), custom: true, at: d.name_pos, left: MOST.into(), lost: false.into() };
                    // Mistakes are reported below.
                    let _ = pick.each(&d.value, &mut Vec::new(), &[], &mut |v| { can_be.push(Some(v.to_vec())); Ok(Vec::new()) });
                    if pick.lost.get() {
                        can_be.push(None);
                    }
                }
                for v in can_be {
                    // Without a value in `:root`, 0 says "no value" already.
                    if v.is_some() || base.contains_key(&d.name) || self.var_media.iter().any(|m| m.1.contains_key(&d.name)) {
                        scoped.intern(id, v);
                    }
                }
            }
        }

        // Which `@keyframes` turn things around.
        let turning: Vec<bool> = raw_keys.drain(..).map(|k| self.finish_keys(k, &known, &scoped)).collect();
        let mut used = vec![false; names.len()];
        let mut out: Vec<((Vec<usize>, i32), OutRule)> = Vec::new();

        for r in raw {
            // The rule as it is, then once more for every condition under which a variable in it is another.
            let own = |d: &RawDecl| scoped.own.contains_key(&d.name);
            let used_vars: Vec<Vec<String>> = r.decls.iter().map(|d| { let mut u = Vec::new(); if !own(d) { self.uses(&d.value, &scoped, &mut u) } u }).collect();
            let touched = |m: &BTreeMap<String, Vals>, i: usize| used_vars[i].iter().any(|n| m.contains_key(n));
            let other: Vec<usize> = (0..self.var_media.len()).filter(|&m| (0..r.decls.len()).any(|i| touched(&self.var_media[m].1, i))).collect();
            if other.len() > 3 {
                self.report(r.file, Level::Error, r.decls[0].name_pos, "This rule uses variables that change with more than 3 different @media conditions".into(), Some("Split it into several rules, or write the rules in @media directly".into()));
                continue;
            }
            let mut sets: Vec<u32> = (0..1u32 << other.len()).collect();
            sets.sort_by_key(|s| s.count_ones());
            let rank = self.rank(r.file, r.layer);
            for set in sets {
                let on: Vec<usize> = other.iter().enumerate().filter(|(i, _)| set >> i & 1 != 0).map(|(_, m)| *m).collect();
                let mut media = Some(r.media);
                self.vars = base.clone();
                for m in &on {
                    let (n, v) = self.var_media[*m].clone();
                    media = media.and_then(|x| self.both(x, n));
                    self.vars.extend(v);
                }
                let Some(media) = media else { continue };
                let mut decls = Vec::new();
                for (i, d) in r.decls.iter().enumerate() {
                    if !on.is_empty() && !on.iter().any(|m| touched(&self.var_media[*m].1, i)) {
                        continue;
                    }
                    decls.extend(self.finish_decl(&r, d, &known, &turning, &mut used, set == 0, &scoped));
                }
                for s in &r.selectors {
                    out.push(((rank.clone(), s.weight()), OutRule { parts: s.parts.clone(), comb: s.comb.clone(), decls: decls.clone(), media }));
                }
            }
        }
        self.vars = base;
        if self.media.len() > 64 {
            self.report(0, Level::Error, (0, 1), "There are more than 64 different @media conditions".into(), None);
        }
        // Without any gradient there is nothing that `background` would have to take away.
        if !out.iter().any(|r| r.1.decls.iter().any(|d| d.contains("Decl::Gradients(&[G"))) {
            out.iter_mut().for_each(|r| r.1.decls.retain(|d| !d.starts_with("Decl::Gradients")));
        }
        self.fonts = fonts;
        out.sort_by(|a, b| a.0.cmp(&b.0));
        self.rules = out.into_iter().map(|(_, r)| r).collect();
    }

    /// Leaves out the rules that need a class which no element has. `worn` are all that there are.
    pub fn prune(&mut self, worn: BTreeSet<String>) {
        let on = |c: &Compound| c.classes.iter().all(|c| worn.contains(c));
        self.rules.retain(|r| r.parts.iter().all(on));
        for c in self.rules.iter_mut().flat_map(|r| &mut r.parts).flat_map(|p| &mut p.checks) {
            // An empty list holds for everything.
            if let Check::Not(list) = c {
                list.retain(on);
            }
        }
        // A mistake in one of them does no harm. The scan of Tailwind also makes classes of words that are none.
        for (i, needs) in std::mem::take(&mut self.doubtful) {
            if let Some(c) = needs.iter().find(|c| !worn.contains(*c)) {
                self.diags[i].level = Level::Warning;
                self.diags[i].hint = Some(format!("No element has the class {c}, so this rule is left out"));
            }
        }
        self.worn = Some(worn);
    }

    /// What one declaration comes to. Mistakes are reported, but warnings only the first time around.
    fn finish_decl(&mut self, r: &RawRule, d: &RawDecl, known: &Known, turning: &[bool], used: &mut [bool], first: bool, scoped: &ScopedVars) -> Vec<String> {
        if d.name == "color-scheme" {
            self.report(r.file, Level::Error, d.name_pos, "color-scheme can only be set in :root or body".into(), Some("Such as :root { color-scheme: light dark; }".into()));
            return Vec::new();
        }
        // The name for older browsers, next to the real one.
        if d.name.strip_prefix("-webkit-").or(d.name.strip_prefix("-moz-")).is_some_and(|n| r.decls.iter().any(|d| d.name == n)) {
            return Vec::new();
        }
        let check_list = |list: Vec<String>, used: &mut [bool]| -> Res<Vec<String>> {
            for x in &list {
                let keys: Vec<usize> = x.strip_prefix("Decl::AnimName").map_or(Vec::new(), |x| x.split("&KF").skip(1).filter_map(|k| k.split(')').next()?.parse().ok()).collect());
                keys.iter().for_each(|k| used[*k] = true);
                if (turns(x) || keys.iter().any(|k| turning[*k])) && r.selectors.iter().any(|s| s.parts.last().unwrap().tag.as_deref() != Some("svg")) {
                    return err_hint(d.name_pos, "rotate() only works on <svg>", "Write a selector that ends with svg, such as svg.spin { ... }, then put that class on the <svg>");
                }
            }
            Ok(list)
        };
        let sets_own = r.decls.iter().filter(|d| scoped.own.contains_key(&d.name)).filter_map(|d| scoped.id(&d.name)).collect();
        let pick = Pick { root: &self.vars, scoped, sets_own, custom: d.name.starts_with("--"), at: d.name_pos, left: MOST.into(), lost: false.into() };
        let mut warnings = Vec::new();
        let made = match scoped.id(&d.name) {
            Some(id) if scoped.own.contains_key(&d.name) => Ok(vec![format!("Decl::SetVar({}, {})", scoped.code(id), scoped.find(id, Some(&d.value)))]),
            Some(id) => {
                let set = |v: Option<&[(V, Pos)]>| vec![format!("Decl::SetVar({id}, {})", scoped.find(id, v))];
                // One that cannot be worked out is like one that was never set.
                pick.each(&d.value, &mut Vec::new(), &set(None), &mut |v| Ok(set(Some(v))))
            }
            None if d.value.is_empty() => err(d.name_pos, format!("{} has no value", d.name)),
            None => pick.declaration(d, &mut |v| declaration(&d.name, d.name_pos, v, known, &mut warnings).and_then(|list| check_list(list, used))),
        };
        if first {
            warnings.into_iter().for_each(|(p, m)| self.report(r.file, Level::Warning, p, m, None));
        }
        made.unwrap_or_else(|(p, m, h)| {
            self.doubt(&r.selectors);
            self.report(r.file, Level::Error, p, m, h);
            Vec::new()
        })
    }

    /// Whether anything on the page moves the window.
    pub fn has_drag(&self) -> bool {
        self.rules.iter().any(|r| r.decls.iter().any(|d| d.contains("Decl::Region(1)")))
    }

    pub fn class_names(&self) -> Vec<String> {
        let mut v = Vec::new();
        for r in &self.rules {
            for p in &r.parts {
                p.collect_classes(&mut v);
            }
        }
        v.sort();
        v.dedup();
        v
    }

    pub fn emit(&self, names: &[String]) -> String {
        fn emit_compound(p: &Compound, names: &[String]) -> String {
            let tag = p.kind.or_else(|| p.tag.as_ref().map(|t| TAGS.iter().find(|x| x.0 == t).unwrap().1)).map_or("None".to_string(), |t| format!("Some(Tag::{t})"));
            let classes: Vec<String> = p.classes.iter().map(|c| names.binary_search(c).unwrap().to_string()).collect();
            let checks: Vec<String> = p.checks.iter().map(|c| match c {
                Check::First => "Check::First".to_string(),
                Check::Last => "Check::Last".to_string(),
                Check::Only => "Check::Only".to_string(),
                Check::Empty => "Check::Empty".to_string(),
                Check::Nth(a, b) => format!("Check::Nth({a}, {b})"),
                Check::NthLast(a, b) => format!("Check::NthLast({a}, {b})"),
                Check::Not(list) => list.iter().map(|x| format!("Check::Not(&{})", emit_compound(x, names))).collect::<Vec<_>>().join(", "),
            }).filter(|c| !c.is_empty()).collect();
            format!("Compound {{ tag: {tag}, classes: &[{}], states: {}, checks: &[{}] }}", classes.join(", "), p.states, checks.join(", "))
        }
        let mut s = String::new();
        for (i, k) in self.keys.iter().enumerate() {
            s += &format!("static KF{i}: Keyframes = {k};\n");
        }
        // A long declaration is often the same in many rules, such as every shadow with every ring. It is written once.
        let mut long: Vec<&str> = self.rules.iter().flat_map(|r| &r.decls).map(String::as_str).filter(|d| d.len() > 300).collect();
        long.sort_unstable();
        long.dedup();
        for (i, d) in long.iter().enumerate() {
            s += &format!("const LONG{i}: Decl = {d};\n");
        }
        s += "static RULES: &[Rule] = &[\n";
        for r in &self.rules {
            let parts: Vec<String> = r.parts.iter().map(|p| emit_compound(p, names)).collect();
            let comb: Vec<&str> = r.comb.iter().map(|c| c.emit()).collect();
            let decls: Vec<String> = r.decls.iter().map(|d| long.binary_search(&d.as_str()).map_or(d.clone(), |i| format!("LONG{i}"))).collect();
            s += &format!("    Rule {{ parts: &[{}], comb: &[{}], decls: &[{}], media: {} }},\n", parts.join(", "), comb.join(", "), decls.join(", "), r.media);
        }
        s += "];\n";
        let outer = self.rules.iter().flat_map(|r| r.parts[..r.parts.len() - 1].iter()).fold(0, |a, p| a | p.all_states());
        let has_structural = self.rules.iter().any(|r| {
            r.comb.iter().any(|c| matches!(c, Comb::Next | Comb::Later)) || r.parts.iter().any(Compound::is_structural)
        });
        let table: Vec<String> = names.iter().enumerate().filter(|(_, n)| self.worn.as_ref().is_none_or(|w| w.contains(*n))).map(|(i, n)| format!("({n:?}, {i})")).collect();
        let media: Vec<String> = self.media.iter().map(|m| format!("&[{}]", m.split(" | ").map(|a| format!("&[{}]", a.replace(" & ", ", "))).collect::<Vec<_>>().join(", "))).collect();
        s += &format!("static SHEET: Sheet = Sheet {{ rules: RULES, class_names: &[{}], outer_states: {outer}, has_structural: {has_structural}, media: &[{}], scheme: {} }};\n", table.join(", "), media.join(", "), self.scheme);
        s
    }

    /// Whether a rule asks for something that only the usual painter can draw.
    pub fn needs_cpu(&self) -> bool {
        let cpu = |d: &str| {
            d.contains("Decl::Opacity(0")
                || d.contains("Decl::BoxShadow(&[S")
                || d.contains("Decl::MoreShadows(&[S")
                || d.contains("Decl::Gradients(&[G")
                || d.contains("BorderStyle::Dashed")
                || d.contains("BorderStyle::Dotted")
        };
        self.rules.iter().flat_map(|r| &r.decls).any(|d| cpu(d))
            || self.keys.iter().any(|k| k.contains("Decl::Opacity(0") || k.contains("Decl::BoxShadow(&[S") || k.contains("BorderStyle::Dashed") || k.contains("BorderStyle::Dotted"))
    }

    /// Family names in the order of their numbers; 0 is the built-in font.
    pub fn families(&self) -> Vec<String> {
        families(&self.fonts)
    }
}

fn families(fonts: &[Font]) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for f in fonts {
        if !v.iter().any(|x| x.eq_ignore_ascii_case(&f.family)) {
            v.push(f.family.clone());
        }
    }
    v
}

/// Goes past a block that was just opened.
fn skip_block(p: &mut Parser) {
    let _ = p.parse_nested_block(|p| -> Result<(), cssparser::ParseError<()>> { while p.next().is_ok() {} Ok(()) });
}
fn read_values(p: &mut Parser, out: &mut Vals) {
    loop {
        p.skip_whitespace();
        let start = p.position().byte_index();
        let Ok(t) = p.next().cloned() else { return };
        let v = match &t {
            Token::Ident(s) => V::Ident(s.to_string()),
            Token::Number { value, .. } => V::Num(*value),
            Token::Percentage { unit_value, .. } => V::Pct(*unit_value),
            Token::Dimension { value, unit, .. } => V::Dim(*value, unit.to_ascii_lowercase()),
            Token::Hash(s) | Token::IDHash(s) => V::Hash(s.to_string()),
            Token::QuotedString(s) => V::Str(s.to_string()),
            Token::UnquotedUrl(s) => V::Url(s.to_string()),
            Token::Comma => V::Comma,
            Token::Delim('/') => V::Slash,
            Token::Colon => V::Other(":".into()),
            Token::ParenthesisBlock => {
                let mut inner = Vec::new();
                let _ = p.parse_nested_block(|p| -> Result<(), cssparser::ParseError<()>> {
                    read_values(p, &mut inner);
                    Ok(())
                });
                V::Func(String::new(), inner)
            }
            Token::Function(name) => {
                let mut inner = Vec::new();
                let _ = p.parse_nested_block(|p| -> Result<(), cssparser::ParseError<()>> {
                    read_values(p, &mut inner);
                    Ok(())
                });
                match (name.to_ascii_lowercase().as_str(), &inner[..]) {
                    ("url", [(V::Str(s), _)]) => V::Url(s.clone()),
                    (n, _) => V::Func(n.to_string(), inner),
                }
            }
            Token::Delim(c) => V::Other(c.to_string()),
            _ => V::Other("?".into()),
        };
        out.push((v, (start, p.position().byte_index())));
    }
}

fn substitute(v: &[(V, Pos)], vars: &BTreeMap<String, Vals>, depth: usize) -> Res<Vals> {
    let mut out = Vec::new();
    for (x, p) in v {
        match x {
            V::Func(n, args) if n == "var" => {
                let Some((V::Ident(name), _)) = args.first() else { return err(*p, "var() needs the name of a variable, such as var(--main)") };
                if depth > 16 {
                    return err(*p, format!("The variable {name} refers to itself in a circle"));
                }
                let value = match vars.get(name) {
                    Some(v) => v.clone(),
                    None if args.get(1).is_some_and(|a| a.0 == V::Comma) => args[2..].to_vec(),
                    None => {
                        let near = closest(name, vars.keys().map(|k| k.as_str())).map(|k| format!("Did you mean {k}?"));
                        return Err((*p, format!("Cannot find the variable {name} in :root"), near));
                    }
                };
                // Point at the place that uses the variable, which is where the reader is looking.
                out.extend(substitute(&value, vars, depth + 1)?.into_iter().map(|(v, _)| (v, *p)));
            }
            V::Func(n, args) => out.push((V::Func(n.clone(), substitute(args, vars, depth)?), *p)),
            _ => out.push((x.clone(), *p)),
        }
    }
    Ok(out)
}

/// Variables that rules other than `:root` declare, and every value each of them can have there. Value 0 is the one from `:root`,
/// 1 the first in the list; None is no value at all.
#[derive(Default)]
struct ScopedVars {
    names: Vec<String>,
    vals: Vec<Vec<(Option<Vec<V>>, Option<Vals>)>>,
    /// Those that `@property` does not let children inherit, with their first value. Set and used on the same element, their values
    /// are kept as they are written and only worked out where they are used.
    own: BTreeMap<String, Option<Vals>>,
}
impl ScopedVars {
    fn id(&self, name: &str) -> Option<u16> {
        self.names.binary_search_by(|s| s.as_str().cmp(name)).ok().map(|i| i as u16)
    }
    /// The number the runtime knows it by: the top bit says that children do not inherit it.
    fn code(&self, id: u16) -> u16 {
        id | (self.own.contains_key(&self.names[id as usize]) as u16) << 15
    }
    fn intern(&mut self, id: u16, value: Option<Vals>) {
        let key = value.as_deref().map(strip_pos);
        let slot = &mut self.vals[id as usize];
        if !slot.iter().any(|(k, _)| *k == key) {
            slot.push((key, value));
        }
    }
    /// 0 for no value where `:root` has none either, and after a mistake that has been reported.
    fn find(&self, id: u16, value: Option<&[(V, Pos)]>) -> u16 {
        let key = value.map(strip_pos);
        self.vals[id as usize].iter().position(|(k, _)| *k == key).map_or(0, |i| i as u16 + 1)
    }
}

/// Why a value is not known: a scoped variable in it has to be chosen first, or there is a mistake.
enum Halt {
    Choose(u16),
    Bad((Pos, String, Option<String>)),
}
impl From<(Pos, String, Option<String>)> for Halt {
    fn from(e: (Pos, String, Option<String>)) -> Halt {
        Halt::Bad(e)
    }
}

/// How many different things one declaration may come to.
const MOST: usize = 2048;
/// Which value each scoped variable has, as far as it is chosen.
type Set = Vec<(u16, u16)>;

/// Works out everything a declaration can come to.
struct Pick<'a> {
    root: &'a BTreeMap<String, Vals>,
    scoped: &'a ScopedVars,
    /// Variables of its own that the same rule sets: here they always have a value.
    sets_own: Vec<u16>,
    /// Whether the declaration is a variable itself.
    custom: bool,
    at: Pos,
    left: std::cell::Cell<usize>,
    /// Whether it has no value for some of them.
    lost: std::cell::Cell<bool>,
}
impl Pick<'_> {
    /// `look` halts at each variable it meets, so that only those that matter are told apart. `none` is for no value.
    fn choose(&self, set: &mut Set, none: &[String], look: &dyn Fn(&Set) -> Result<Option<Vals>, Halt>, made: &mut dyn FnMut(&[(V, Pos)], &mut Set) -> Res<Vec<String>>) -> Res<Vec<String>> {
        let id = match look(set) {
            // A variable may be empty.
            Ok(Some(v)) if self.custom || !v.is_empty() => {
                let Some(left) = self.left.get().checked_sub(1) else {
                    return err_hint(self.at, "This declaration combines too many scoped CSS variables", "Use fewer scoped variables in one declaration");
                };
                self.left.set(left);
                return made(&v, set);
            }
            Ok(_) => {
                self.lost.set(true);
                return Ok(none.to_vec());
            }
            Err(Halt::Bad(e)) => return Err(e),
            Err(Halt::Choose(id)) => id,
        };
        let (mut table, mut wrong) = (Vec::new(), None);
        for n in self.sets_own.contains(&id) as u16..=self.scoped.vals[id as usize].len() as u16 {
            set.push((id, n));
            let list = self.choose(set, none, look, made);
            set.pop();
            table.push((n, match list {
                // What another rule sets on the same element need not fit here. Then there is no value, as in browsers.
                Err(e) if self.scoped.own.contains_key(&self.scoped.names[id as usize]) && self.left.get() > 0 => {
                    wrong = Some(e);
                    self.lost.set(true);
                    none.to_vec()
                }
                list => list?,
            }));
        }
        if let Some(e) = wrong.filter(|_| table.iter().all(|t| t.1 == none)) {
            return Err(e);
        }
        if table.iter().all(|t| t.1 == table[0].1) {
            return Ok(table.swap_remove(0).1);
        }
        let rows: Vec<String> = table.iter().filter(|t| !t.1.is_empty()).map(|(n, l)| format!("(&[{n}], &[{}])", l.join(", "))).collect();
        Ok(vec![format!("Decl::VarDecl(&[{}], &[{}])", self.scoped.code(id), rows.join(", "))])
    }
    /// Calls `made` with everything this value can be.
    fn each(&self, v: &[(V, Pos)], set: &mut Set, none: &[String], made: &mut dyn FnMut(&[(V, Pos)]) -> Res<Vec<String>>) -> Res<Vec<String>> {
        self.choose(set, none, &|set| substitute_scoped(v, self.root, self.scoped, set, 0), &mut |v, _| made(v))
    }
    /// The parts of a list that is one variable, such as `linear-gradient(var(--stops))`.
    fn list(&self, v: &[(V, Pos)], set: &Set) -> Result<Option<Vals>, Halt> {
        let [(V::Func(n, args), _)] = v else { return Ok(Some(v.to_vec())) };
        let (true, Some((V::Ident(name), _))) = (n == "var", args.first()) else { return Ok(Some(v.to_vec())) };
        let Some(first) = self.scoped.own.get(name) else { return Ok(Some(v.to_vec())) };
        let set_to = match self.scoped.id(name) {
            Some(id) => match set.iter().find(|s| s.0 == id).ok_or(Halt::Choose(id))?.1 {
                0 => None,
                n => self.scoped.vals[id as usize][n as usize - 1].1.as_ref(),
            },
            None => None,
        };
        match (set_to.or(first.as_ref()), args.get(1)) {
            (Some(v), _) => self.list(v, set),
            (None, Some((V::Comma, _))) => self.list(&args[2..], set),
            _ => Ok(None),
        }
    }
    /// Like `each` for a whole declaration. Shadows and the colours of a gradient are chosen one by one, or there would be a
    /// combination for every shadow with every ring.
    fn declaration(&self, d: &RawDecl, made: &mut dyn FnMut(&[(V, Pos)]) -> Res<Vec<String>>) -> Res<Vec<String>> {
        match &d.value[..] {
            v if scoped_refs(v, self.scoped).is_empty() => {}
            v if d.name == "box-shadow" && v.iter().any(|x| x.0 == V::Comma) => {
                let mut out = vec!["Decl::BoxShadow(&[])".to_string()];
                for part in v.split(|x| x.0 == V::Comma) {
                    out.extend(self.each(part, &mut Vec::new(), &[], &mut |v| Ok(made(v)?.iter().map(|d| d.replace("Decl::BoxShadow", "Decl::MoreShadows")).collect()))?);
                }
                // One without a value takes the others with it.
                if !self.lost.take() {
                    return Ok(out);
                }
                self.left.set(MOST);
            }
            [(V::Func(name, args), at)] if d.name == "background-image" && name.ends_with("-gradient") => {
                let none = ["Decl::Gradients(&[])".to_string()];
                return self.choose(&mut Vec::new(), &none, &|set| self.list(args, set), &mut |list, set| {
                    let parts: Vec<&[(V, Pos)]> = list.split(|x| x.0 == V::Comma).collect();
                    let mut out = Vec::new();
                    for (i, part) in parts.iter().enumerate() {
                        out.extend(self.each(part, set, &none, &mut |v| {
                            let mut out = Vec::new();
                            if i == 0 {
                                let (head, headed) = gradient_head(name, v)?;
                                if parts.len() < 2 + headed as usize {
                                    return err_hint(*at, "A gradient needs at least two colors", "Such as linear-gradient(to right, #38bdf8, #6366f1)");
                                }
                                out.push(format!("Decl::Gradients(&[Gradient {{ {head}, stops: &[] }}])"));
                                if headed {
                                    return Ok(out);
                                }
                            }
                            out.push(format!("Decl::Stops(&[{}])", gradient_stop(name, v, *at)?.join(", ")));
                            Ok(out)
                        })?);
                    }
                    Ok(out)
                });
            }
            _ => {}
        }
        self.each(&d.value, &mut Vec::new(), &[], made)
    }
}

/// Adds a variable to `order` after those it is made of. False if it is made of itself.
fn in_order(id: u16, sets: &[(u16, &RawRule, &RawDecl)], scoped: &ScopedVars, open: &mut Vec<u16>, order: &mut Vec<u16>) -> bool {
    if order.contains(&id) || open.contains(&id) {
        return !open.contains(&id);
    }
    open.push(id);
    let ok = sets.iter().filter(|s| s.0 == id).all(|s| scoped_refs(&s.2.value, scoped).into_iter().all(|r| in_order(r, sets, scoped, open, order)));
    open.pop();
    order.push(id);
    ok
}

fn strip_pos(v: &[(V, Pos)]) -> Vec<V> {
    v.iter().map(|(x, _)| match x {
        V::Func(n, args) => V::Func(n.clone(), strip_pos(args).into_iter().map(|a| (a, (0, 0))).collect()),
        other => other.clone(),
    }).collect()
}

/// The scoped variables in a value. What `:root` declares has its value from there, whatever it is made of.
fn scoped_refs(v: &[(V, Pos)], scoped: &ScopedVars) -> Vec<u16> {
    fn walk(v: &[(V, Pos)], scoped: &ScopedVars, out: &mut Vec<u16>) {
        for (x, _) in v {
            let V::Func(n, args) = x else { continue };
            if let (true, Some((V::Ident(name), _))) = (n == "var", args.first()) {
                out.extend(scoped.id(name).filter(|id| !out.contains(id)));
            }
            walk(args, scoped, out);
        }
    }
    let mut out = Vec::new();
    walk(v, scoped, &mut out);
    out.sort();
    out
}

/// Like `substitute`, where scoped variables have the value that `set` says. None if one has no value here and nothing takes its place.
fn substitute_scoped(v: &[(V, Pos)], root: &BTreeMap<String, Vals>, scoped: &ScopedVars, set: &Set, depth: usize) -> Result<Option<Vals>, Halt> {
    let mut out = Vec::new();
    for (x, p) in v {
        match x {
            V::Func(n, args) if n == "var" => {
                let Some((V::Ident(name), _)) = args.first() else { return Ok(err(*p, "var() needs the name of a variable, such as var(--main)")?) };
                let (id, own) = (scoped.id(name), scoped.own.get(name));
                let chosen = match id {
                    Some(id) => set.iter().find(|s| s.0 == id).ok_or(Halt::Choose(id))?.1,
                    None => 0,
                };
                let value = match (id, own) {
                    // Two that need each other have been reported.
                    _ if depth > 32 => None,
                    (Some(id), None) if chosen > 0 => scoped.vals[id as usize][chosen as usize - 1].1.clone(),
                    (Some(id), Some(_)) if chosen > 0 => substitute_scoped(scoped.vals[id as usize][chosen as usize - 1].1.as_deref().unwrap_or(&[]), root, scoped, set, depth + 1)?,
                    // What `:root` says about one that is not inherited reaches nothing on the page.
                    (_, Some(first)) => first.clone(),
                    // In `:root` a variable is made of what is there, not of what is set here.
                    _ if root.contains_key(name) => Some(substitute(&[(x.clone(), *p)], root, 0)?),
                    _ => None,
                };
                let value = match value {
                    None if args.get(1).is_some_and(|a| a.0 == V::Comma) => substitute_scoped(&args[2..], root, scoped, set, depth)?,
                    None if id.is_none() && own.is_none() => {
                        let near = closest(name, root.keys().chain(&scoped.names).map(|k| k.as_str())).map(|k| format!("Did you mean {k}?"));
                        return Err((*p, format!("Cannot find the variable {name} in :root"), near).into());
                    }
                    v => v,
                };
                let Some(value) = value else { return Ok(None) };
                out.extend(value.into_iter().map(|(v, _)| (v, *p)));
            }
            V::Func(n, args) => {
                let Some(inner) = substitute_scoped(args, root, scoped, set, depth)? else { return Ok(None) };
                out.push((V::Func(n.clone(), inner), *p));
            }
            _ => out.push((x.clone(), *p)),
        }
    }
    Ok(Some(out))
}

fn parse_pseudo(p: &mut Parser, c: &mut Compound, base: usize, start: usize, in_not: bool) -> Res<()> {
    let at = |p: &Parser| (base + start, base + p.position().byte_index());
    match p.next_including_whitespace().cloned() {
        Ok(Token::Ident(n)) => {
            let name = n.to_ascii_lowercase();
            match name.as_str() {
                "hover" => c.states |= 1,
                "active" => c.states |= 2,
                "disabled" => c.states |= 4,
                "focus" => c.states |= 8,
                "focus-visible" => c.states |= 16,
                "focus-within" => c.states |= 32,
                "checked" => c.states |= 64,
                "first-child" => c.checks.push(Check::First),
                "last-child" => c.checks.push(Check::Last),
                "only-child" => c.checks.push(Check::Only),
                "empty" => c.checks.push(Check::Empty),
                _ => {
                    return err_hint(
                        at(p),
                        format!(":{name} is not supported yet"),
                        "Available: :hover, :active, :disabled, :focus, :focus-visible, :focus-within, :checked, :first-child, :last-child, :only-child, :empty, :nth-child(), :nth-last-child(), :not(), :is() and :where()",
                    )
                }
            }
            Ok(())
        }
        Ok(Token::Function(n)) => {
            let name = n.to_ascii_lowercase();
            match name.as_str() {
                "nth-child" | "nth-last-child" => {
                    let mut parsed: Option<Res<(i16, i16)>> = None;
                    let _ = p.parse_nested_block(|p| -> Result<(), cssparser::ParseError<()>> {
                        let inner_start = p.position().byte_index();
                        let res = match cssparser::parse_nth(p) {
                            Ok((a, b)) => {
                                p.skip_whitespace();
                                if !p.is_exhausted() {
                                    err_hint((base + inner_start, base + p.position().byte_index().max(inner_start + 1)), format!("Invalid expression in :{name}()"), "Use odd, even, a number such as 3, or An+B such as 2n+1")
                                } else if let (Ok(a), Ok(b)) = (i16::try_from(a), i16::try_from(b)) {
                                    Ok((a, b))
                                } else {
                                    err((base + inner_start, base + p.position().byte_index()), format!("The number in :{name}() is too large"))
                                }
                            }
                            Err(_) => err_hint((base + start, base + p.position().byte_index().max(start + 1)), format!("Invalid expression in :{name}()"), "Use odd, even, a number such as 3, or An+B such as 2n+1"),
                        };
                        parsed = Some(res);
                        Ok(())
                    });
                    let (a, b) = parsed.unwrap_or_else(|| err(at(p), format!("Invalid expression in :{name}()")))?;
                    c.checks.push(if name == "nth-child" { Check::Nth(a, b) } else { Check::NthLast(a, b) });
                    Ok(())
                }
                "not" => {
                    if in_not {
                        let _ = p.parse_nested_block(|p| -> Result<(), cssparser::ParseError<()>> { while p.next().is_ok() {} Ok(()) });
                        return err(at(p), "Nested :not() is not supported");
                    }
                    let mut parsed: Option<Res<Vec<Compound>>> = None;
                    let _ = p.parse_nested_block(|p| -> Result<(), cssparser::ParseError<()>> {
                        parsed = Some(parse_not_list(p, base));
                        Ok(())
                    });
                    let list = parsed.unwrap_or_else(|| err(at(p), ":not() cannot be empty"))?;
                    c.checks.push(Check::Not(list));
                    Ok(())
                }
                "is" | "where" if !in_not => {
                    let mut list = Ok(Vec::new());
                    let _ = p.parse_nested_block(|p| -> Result<(), cssparser::ParseError<()>> {
                        let from = p.position();
                        while p.next().is_ok() {}
                        list = selectors(p.slice_from(from), base + from.byte_index(), &[]);
                        Ok(())
                    });
                    c.either.push((name == "is", list?));
                    Ok(())
                }
                _ => {
                    skip_block(p);
                    err_hint(
                        at(p),
                        format!(":{name}() is not supported {}", if in_not { "in :not() yet" } else { "yet" }),
                        "Available: :nth-child(), :nth-last-child(), :not(), :is() and :where()",
                    )
                }
            }
        }
        _ => err(at(p), "Pseudo-elements (::) are not supported yet"),
    }
}

fn parse_not_list(p: &mut Parser, base: usize) -> Res<Vec<Compound>> {
    let mut list = Vec::new();
    let mut cur: Option<Compound> = None;
    let mut saw_space = false;
    loop {
        let start = p.position().byte_index();
        let t = match p.next_including_whitespace() {
            Ok(t) => t.clone(),
            Err(_) => break,
        };
        let at = |p: &Parser| (base + start, base + p.position().byte_index());
        match t {
            Token::WhiteSpace(_) | Token::Comment(_) => {
                if cur.is_some() {
                    saw_space = true;
                }
            }
            Token::Comma => {
                let Some(c) = cur.take() else { return err(at(p), "There is an extra comma in :not()") };
                saw_space = false;
                list.push(c);
            }
            Token::Delim('>' | '+' | '~') => return err_hint(at(p), "Combinators inside :not() are not supported yet", "Use a simple selector such as :not(.active) or :not(:first-child)"),
            Token::Delim('*') => {
                if saw_space {
                    return err_hint(at(p), "Combinators inside :not() are not supported yet", "Use a simple selector such as :not(.active) or :not(:first-child)");
                }
                cur.get_or_insert_with(Compound::default);
            }
            Token::Ident(name) => {
                if saw_space {
                    return err_hint(at(p), "Combinators inside :not() are not supported yet", "Use a simple selector such as :not(.active) or :not(:first-child)");
                }
                let name = name.to_ascii_lowercase();
                if !TAGS.iter().any(|t| t.0 == name) {
                    let hint = if name == "html" { Some("Use body instead of html".to_string()) } else { closest(&name, TAGS.iter().map(|t| t.0)).map(|k| format!("Did you mean {k}? (The name of a class needs a dot in front)")) };
                    return Err((at(p), format!("The tag {name} is not supported yet"), hint));
                }
                cur.get_or_insert_with(Compound::default).tag = Some(name);
            }
            Token::Delim('.') => {
                if saw_space {
                    return err_hint(at(p), "Combinators inside :not() are not supported yet", "Use a simple selector such as :not(.active) or :not(:first-child)");
                }
                let Ok(name) = p.expect_ident_cloned() else { return err(at(p), "The name of a class must follow the dot") };
                let c = cur.get_or_insert_with(Compound::default);
                if !c.classes.iter().any(|x| **x == *name) {
                    c.classes.push(name.to_string());
                }
            }
            Token::Colon => {
                if saw_space {
                    return err_hint(at(p), "Combinators inside :not() are not supported yet", "Use a simple selector such as :not(.active) or :not(:first-child)");
                }
                let c = cur.get_or_insert_with(Compound::default);
                parse_pseudo(p, c, base, start, true)?;
            }
            Token::Hash(n) | Token::IDHash(n) => return err_hint(at(p), format!("#{n} is not supported yet"), "Use a class instead of an id"),
            Token::SquareBracketBlock => return err(at(p), "[attribute] in a selector is not supported yet"),
            _ => return err(at(p), "This selector in :not() cannot be read"),
        }
    }
    if let Some(c) = cur {
        list.push(c);
    }
    if list.is_empty() {
        return err((base, base + 1), ":not() needs a selector inside");
    }
    Ok(list)
}

/// `outer` is what `&` stands for.
fn selectors(text: &str, base: usize, outer: &[Selector]) -> Res<Vec<Selector>> {
    let mut p = Parser::new(text);
    let mut all = Vec::new();
    let mut parts: Vec<Compound> = Vec::new();
    let mut comb: Vec<Comb> = Vec::new();
    let mut cur: Option<Compound> = None;
    // A combinator seen but not yet used.
    let mut join: Option<Comb> = None;
    loop {
        let start = p.position().byte_index();
        let t = match p.next_including_whitespace() {
            Ok(t) => t.clone(),
            Err(_) => break,
        };
        let at = |p: &Parser| (base + start, base + p.position().byte_index());
        let mut simple = |cur: &mut Option<Compound>, parts: &mut Vec<Compound>, comb: &mut Vec<Comb>| {
            if let Some(j) = join.take() {
                if let Some(c) = cur.take() {
                    parts.push(c);
                    comb.push(j);
                }
            }
            cur.get_or_insert_with(Compound::default);
        };
        match t {
            Token::WhiteSpace(_) | Token::Comment(_) => {
                if cur.is_some() && join.is_none() {
                    join = Some(Comb::Desc);
                }
            }
            Token::Delim(c @ ('>' | '+' | '~')) => {
                if cur.is_none() || matches!(join, Some(Comb::Child | Comb::Next | Comb::Later)) {
                    return err(at(&p), format!("A selector is missing before {c}"));
                }
                join = Some(match c {
                    '>' => Comb::Child,
                    '+' => Comb::Next,
                    _ => Comb::Later,
                });
            }
            Token::Delim('*') => simple(&mut cur, &mut parts, &mut comb),
            Token::Delim('&') if !outer.is_empty() => {
                simple(&mut cur, &mut parts, &mut comb);
                cur.as_mut().unwrap().either.push((true, outer.to_vec()));
            }
            Token::Ident(name) => {
                let name = name.to_ascii_lowercase();
                if !TAGS.iter().any(|t| t.0 == name) {
                    let hint = if name == "html" { Some("Use body instead of html".to_string()) } else { closest(&name, TAGS.iter().map(|t| t.0)).map(|k| format!("Did you mean {k}? (The name of a class needs a dot in front)")) };
                    return Err((at(&p), format!("The tag {name} is not supported yet"), hint));
                }
                simple(&mut cur, &mut parts, &mut comb);
                cur.as_mut().unwrap().tag = Some(name);
            }
            Token::Delim('.') => {
                let Ok(name) = p.expect_ident_cloned() else { return err(at(&p), "The name of a class must follow the dot") };
                simple(&mut cur, &mut parts, &mut comb);
                let c = cur.as_mut().unwrap();
                if !c.classes.iter().any(|x| **x == *name) {
                    c.classes.push(name.to_string());
                }
            }
            Token::Colon => {
                simple(&mut cur, &mut parts, &mut comb);
                parse_pseudo(&mut p, cur.as_mut().unwrap(), base, start, false)?;
            }
            Token::Comma => {
                if matches!(join, Some(Comb::Child | Comb::Next | Comb::Later)) {
                    return err(at(&p), "The selector is not complete");
                }
                let Some(c) = cur.take() else { return err(at(&p), "There is an extra comma in the selector") };
                join = None;
                parts.push(c);
                all.push(Selector { parts: std::mem::take(&mut parts), comb: std::mem::take(&mut comb), more: 0 });
            }
            Token::Hash(n) | Token::IDHash(n) => return err_hint(at(&p), format!("#{n} is not supported yet"), "Use a class instead of an id"),
            Token::SquareBracketBlock => {
                let text = p.parse_nested_block(|p| -> Result<String, cssparser::ParseError<()>> {
                    p.expect_ident_matching("type")?;
                    p.expect_delim('=')?;
                    Ok(p.expect_ident_or_string()?.to_string())
                });
                let kind = text.ok().and_then(|t| [("checkbox", "Checkbox"), ("radio", "Radio"), ("range", "Range")].into_iter().find(|k| k.0 == t));
                let Some((_, kind)) = kind else {
                    return err_hint(at(&p), "This [attribute] in a selector is not supported yet", "Available: [type=\"checkbox\"], [type=\"radio\"] and [type=\"range\"]");
                };
                simple(&mut cur, &mut parts, &mut comb);
                let c = cur.as_mut().unwrap();
                if c.tag.as_ref().is_some_and(|t| t != "input") {
                    return err(at(&p), "Only input has this type");
                }
                c.kind = Some(kind);
            }
            Token::Delim(c) => return err_hint(at(&p), format!("{c} in a selector is not supported yet"), "Available: classes, tags, space (descendant), > (child), + (next sibling) and ~ (following sibling)"),
            _ => return err(at(&p), "This selector cannot be read"),
        }
    }
    match cur {
        Some(c) if !matches!(join, Some(Comb::Child | Comb::Next | Comb::Later)) => {
            parts.push(c);
            all.push(Selector { parts, comb, more: 0 });
            let at = (base, base + text.len());
            Ok(all.into_iter().map(|s| s.expand(at)).collect::<Res<Vec<_>>>()?.concat())
        }
        _ => err((base, base + text.len()), "The selector is not complete"),
    }
}

fn f(v: f32) -> String {
    // The debug form always has a dot, as Rust literals need.
    format!("{v:?}")
}

#[derive(Clone, Copy, Debug)]
enum CalcVal {
    Num(f32),
    Len { px: f32, pct: f32, vw: f32, vh: f32 },
}
impl CalcVal {
    fn neg(self) -> CalcVal {
        match self {
            CalcVal::Num(n) => CalcVal::Num(-n),
            CalcVal::Len { px, pct, vw, vh } => CalcVal::Len { px: -px, pct: -pct, vw: -vw, vh: -vh },
        }
    }
    fn scale(self, k: f32) -> CalcVal {
        match self {
            CalcVal::Num(n) => CalcVal::Num(n * k),
            CalcVal::Len { px, pct, vw, vh } => CalcVal::Len { px: px * k, pct: pct * k, vw: vw * k, vh: vh * k },
        }
    }
}

fn eval_calc(args: &[(V, Pos)], at: Pos) -> Res<CalcVal> {
    if args.is_empty() {
        return err(at, "calc() cannot be empty");
    }
    fn parse_expr(args: &[(V, Pos)], i: &mut usize, at: Pos) -> Res<CalcVal> {
        let mut lhs = parse_term(args, i, at)?;
        while *i < args.len() {
            let op = match &args[*i].0 {
                V::Other(s) if s == "+" => '+',
                V::Other(s) if s == "-" => '-',
                _ => break,
            };
            let op_pos = args[*i].1;
            *i += 1;
            let rhs = parse_term(args, i, op_pos)?;
            let rhs = if op == '-' { rhs.neg() } else { rhs };
            lhs = match (lhs, rhs) {
                (CalcVal::Num(a), CalcVal::Num(b)) => CalcVal::Num(a + b),
                (CalcVal::Len { px: a, pct: b, vw: c, vh: d }, CalcVal::Len { px: e, pct: f, vw: g, vh: h }) => {
                    CalcVal::Len { px: a + e, pct: b + f, vw: c + g, vh: d + h }
                }
                _ => return err_hint(op_pos, "Cannot add or subtract a length and a plain number in calc()", "Give both sides a unit, such as calc(100% - 20px)"),
            };
        }
        Ok(lhs)
    }
    fn parse_term(args: &[(V, Pos)], i: &mut usize, at: Pos) -> Res<CalcVal> {
        let mut lhs = parse_factor(args, i, at)?;
        while *i < args.len() {
            let op = match &args[*i].0 {
                V::Other(s) if s == "*" => '*',
                V::Slash => '/',
                _ => break,
            };
            let op_pos = args[*i].1;
            *i += 1;
            let rhs = parse_factor(args, i, op_pos)?;
            lhs = if op == '*' {
                match (lhs, rhs) {
                    (CalcVal::Num(a), CalcVal::Num(b)) => CalcVal::Num(a * b),
                    (l @ CalcVal::Len { .. }, CalcVal::Num(k)) | (CalcVal::Num(k), l @ CalcVal::Len { .. }) => l.scale(k),
                    (CalcVal::Len { .. }, CalcVal::Len { .. }) => return err(op_pos, "Cannot multiply two lengths in calc()"),
                }
            } else {
                match rhs {
                    CalcVal::Num(k) if k == 0.0 => return err(op_pos, "Cannot divide by zero in calc()"),
                    CalcVal::Num(k) => lhs.scale(1.0 / k),
                    CalcVal::Len { .. } => return err(op_pos, "Cannot divide by a length in calc()"),
                }
            };
        }
        Ok(lhs)
    }
    fn parse_factor(args: &[(V, Pos)], i: &mut usize, at: Pos) -> Res<CalcVal> {
        let Some((v, pos)) = args.get(*i) else {
            return err(at, "Incomplete expression in calc()");
        };
        match v {
            V::Other(s) if s == "+" => {
                *i += 1;
                parse_factor(args, i, *pos)
            }
            V::Other(s) if s == "-" => {
                *i += 1;
                Ok(parse_factor(args, i, *pos)?.neg())
            }
            V::Num(n) => {
                *i += 1;
                Ok(CalcVal::Num(*n))
            }
            V::Ident(s) if s.eq_ignore_ascii_case("infinity") => {
                *i += 1;
                Ok(CalcVal::Num(1e6))
            }
            V::Ident(s) if s.eq_ignore_ascii_case("-infinity") => {
                *i += 1;
                Ok(CalcVal::Num(-1e6))
            }
            V::Ident(s) if s.eq_ignore_ascii_case("pi") => {
                *i += 1;
                Ok(CalcVal::Num(std::f32::consts::PI))
            }
            V::Ident(s) if s.eq_ignore_ascii_case("e") => {
                *i += 1;
                Ok(CalcVal::Num(std::f32::consts::E))
            }
            V::Pct(n) => {
                *i += 1;
                Ok(CalcVal::Len { px: 0.0, pct: *n, vw: 0.0, vh: 0.0 })
            }
            V::Dim(n, u) => {
                *i += 1;
                match u.as_str() {
                    "px" => Ok(CalcVal::Len { px: *n, pct: 0.0, vw: 0.0, vh: 0.0 }),
                    "rem" => Ok(CalcVal::Len { px: n * 16.0, pct: 0.0, vw: 0.0, vh: 0.0 }),
                    "vw" => Ok(CalcVal::Len { px: 0.0, pct: 0.0, vw: n / 100.0, vh: 0.0 }),
                    "vh" => Ok(CalcVal::Len { px: 0.0, pct: 0.0, vw: 0.0, vh: n / 100.0 }),
                    _ => err_hint(*pos, format!("The unit {u} is not supported in calc() yet"), "Use px, %, rem, vw or vh"),
                }
            }
            V::Func(n, inner) if n.is_empty() || n == "calc" => {
                *i += 1;
                eval_calc(inner, *pos)
            }
            V::Func(n, _) => err_hint(*pos, format!("{n}() inside calc() is not supported yet"), "Use +, -, *, / and parentheses"),
            other => err_hint(*pos, format!("Unexpected {} in calc()", show(other)), "Use lengths, numbers, +, -, *, / and parentheses"),
        }
    }
    let mut i = 0;
    let val = parse_expr(args, &mut i, at)?;
    if i < args.len() {
        return err_hint(args[i].1, format!("Unexpected {} in calc()", show(&args[i].0)), "Put spaces around + and - in calc(), such as calc(100% - 20px)");
    }
    Ok(val)
}

fn length(v: &(V, Pos), auto: bool, negative: bool) -> Res<String> {
    if let V::Func(n, args) = &v.0 {
        if n == "calc" {
            let CalcVal::Len { px, pct, vw, vh } = eval_calc(args, v.1)? else {
                return err_hint(v.1, "calc() must evaluate to a length", "Such as calc(100% - 20px)");
            };
            return match (px, pct, vw, vh) {
                (p, 0.0, 0.0, 0.0) => {
                    if p < 0.0 && !negative { return err(v.1, "This value cannot be negative"); }
                    Ok(format!("Len::Px({})", f(p)))
                }
                (0.0, p, 0.0, 0.0) => {
                    if p < 0.0 && !negative { return err(v.1, "This value cannot be negative"); }
                    Ok(format!("Len::Pct({})", f(p)))
                }
                (0.0, 0.0, p, 0.0) => {
                    if p < 0.0 && !negative { return err(v.1, "This value cannot be negative"); }
                    Ok(format!("Len::Vw({})", f(p)))
                }
                (0.0, 0.0, 0.0, p) => {
                    if p < 0.0 && !negative { return err(v.1, "This value cannot be negative"); }
                    Ok(format!("Len::Vh({})", f(p)))
                }
                (px, pct, vw, vh) => Ok(format!("Len::Calc({}, {}, {}, {})", f(px), f(pct), f(vw), f(vh))),
            };
        }
    }
    let (n, s) = match &v.0 {
        V::Num(n) if *n == 0.0 => (0.0, "Len::Px(0.0)".to_string()),
        V::Num(n) => return err_hint(v.1, format!("{n} needs a unit"), format!("Such as {n}px")),
        V::Pct(n) => (*n, format!("Len::Pct({})", f(*n))),
        V::Dim(n, u) => match u.as_str() {
            "px" => (*n, format!("Len::Px({})", f(*n))),
            "rem" => (*n, format!("Len::Px({})", f(n * 16.0))),
            "vw" => (*n, format!("Len::Vw({})", f(n / 100.0))),
            "vh" => (*n, format!("Len::Vh({})", f(n / 100.0))),
            _ => return err_hint(v.1, format!("The unit {u} is not supported yet"), "Use px, %, rem, vw or vh"),
        },
        V::Ident(s) if auto && s == "auto" => (0.0, "Len::Auto".into()),
        _ => return bad(v, if auto { "a length, such as 12px, 50%, calc(100% - 20px) or auto" } else { "a length, such as 12px, 50% or calc(100% - 20px)" }),
    };
    if n < 0.0 && !negative {
        return err(v.1, "This value cannot be negative");
    }
    Ok(s)
}

/// Lengths that cannot depend on the parent: px or rem.
fn pixels(v: &(V, Pos), negative: bool) -> Res<f32> {
    if let V::Func(n, args) = &v.0 {
        if n == "calc" {
            let CalcVal::Len { px, pct, vw, vh } = eval_calc(args, v.1)? else {
                return err_hint(v.1, "calc() must evaluate to a length", "Such as calc(12px + 4px)");
            };
            if pct != 0.0 || vw != 0.0 || vh != 0.0 {
                return err_hint(v.1, "% and viewport units in calc() are not supported here yet", "Use px or rem");
            }
            return if px < 0.0 && !negative { err(v.1, "This value cannot be negative") } else { Ok(px) };
        }
    }
    let n = match &v.0 {
        V::Num(n) if *n == 0.0 => 0.0,
        V::Dim(n, u) if u == "px" => *n,
        V::Dim(n, u) if u == "rem" => n * 16.0,
        V::Num(n) => return err_hint(v.1, format!("{n} needs a unit"), format!("Such as {n}px")),
        V::Dim(_, u) => return err_hint(v.1, format!("The unit {u} is not supported here yet"), "Use px or rem"),
        V::Pct(_) => return err_hint(v.1, "% is not supported here yet", "Use px or rem"),
        _ => return bad(v, "a length, such as 12px"),
    };
    if n < 0.0 && !negative { err(v.1, "This value cannot be negative") } else { Ok(n) }
}

fn show(v: &V) -> String {
    match v {
        V::Ident(s) | V::Other(s) => s.clone(),
        V::Num(n) => n.to_string(),
        V::Pct(n) => format!("{}%", n * 100.0),
        V::Dim(n, u) => format!("{n}{u}"),
        V::Hash(s) => format!("#{s}"),
        V::Func(n, _) if n.is_empty() => "(...)".into(),
        V::Func(n, _) => format!("{n}()"),
        V::Str(s) => format!("{s:?}"),
        V::Url(_) => "url()".into(),
        V::Comma => ",".into(),
        V::Slash => "/".into(),
    }
}

fn bad<T>(v: &(V, Pos), want: &str) -> Res<T> {
    match &v.0 {
        V::Other(s) if s == "!" => err(v.1, "!important is not supported yet"),
        V::Ident(s) if matches!(s.as_str(), "inherit" | "initial" | "unset" | "revert") => err(v.1, format!("The value {s} is not supported yet")),
        V::Func(n, _) => err_hint(v.1, format!("{n}() is not supported here yet"), format!("Use {want}")),
        x => err_hint(v.1, format!("The value {} cannot be used here", show(x)), format!("Use {want}")),
    }
}

/// 0xAARRGGBB, or None for `currentcolor`.
fn color(v: &(V, Pos)) -> Res<Option<u32>> {
    let pack = |r: f32, g: f32, b: f32, a: f32| {
        let c = |x: f32| x.round().clamp(0.0, 255.0) as u32;
        Some(c(a.clamp(0.0, 1.0) * 255.0) << 24 | c(r) << 16 | c(g) << 8 | c(b))
    };
    match &v.0 {
        V::Hash(h) => match cssparser::color::parse_hash_color(h.as_bytes()) {
            Ok((r, g, b, a)) => Ok(pack(r as f32, g as f32, b as f32, a)),
            Err(_) => err_hint(v.1, format!("The color #{h} is not valid"), "Use 3, 4, 6 or 8 hexadecimal digits, such as #0ea5e9"),
        },
        V::Ident(s) => {
            let s = s.to_ascii_lowercase();
            match s.as_str() {
                "transparent" => Ok(Some(0)),
                "currentcolor" => Ok(None),
                _ => match cssparser::color::parse_named_color(&s) {
                    Ok((r, g, b)) => Ok(pack(r as f32, g as f32, b as f32, 1.0)),
                    Err(_) => bad(v, "a color, such as #0ea5e9, rgb(14, 165, 233) or white"),
                },
            }
        }
        V::Func(n, args) if matches!(n.as_str(), "rgb" | "rgba" | "hsl" | "hsla") => {
            let nums: Vec<&V> = args.iter().map(|a| &a.0).filter(|a| !matches!(a, V::Comma | V::Slash)).collect();
            if nums.len() != 3 && nums.len() != 4 {
                return err(v.1, format!("{n}() needs 3 or 4 values"));
            }
            let get = |x: &V, full: f32| match x {
                V::Num(n) => Some(*n),
                V::Pct(p) => Some(p * full),
                V::Dim(n, u) if u == "deg" => Some(*n),
                _ => None,
            };
            let hsl = n.starts_with("hsl");
            let full = if hsl { 1.0 } else { 255.0 };
            let parts: Option<Vec<f32>> = nums.iter().enumerate().map(|(i, x)| get(x, if i == 3 { 1.0 } else { full })).collect();
            let Some(c) = parts else { return err(v.1, format!("The values in {n}() must be numbers or %")) };
            let a = c.get(3).copied().unwrap_or(1.0);
            if hsl {
                let (r, g, b) = hsl_rgb(c[0], c[1], c[2]);
                return Ok(pack(r, g, b, a));
            }
            Ok(pack(c[0], c[1], c[2], a))
        }
        V::Func(n, args) if matches!(n.as_str(), "oklab" | "oklch" | "lab") => parse_ok_lab_lch(n, args, v.1),
        V::Func(n, args) if n == "color-mix" => parse_color_mix(args, v.1),
        V::Func(n, _) if n.ends_with("gradient") => err_hint(v.1, "A gradient cannot be used here", "Gradients work in background and background-image"),
        _ => bad(v, "a color, such as #0ea5e9 or white"),
    }
}

/// A colour written as text, as in the attributes of `<svg>`. None is `currentColor`.
pub fn color_of(text: &str) -> Result<Option<u32>, String> {
    let mut v = Vec::new();
    read_values(&mut Parser::new(text), &mut v);
    one(&v, (0, 0)).and_then(color).map_err(|e| e.1)
}

fn pack_rgba(r: f32, g: f32, b: f32, a: f32) -> u32 {
    let c = |x: f32| (x.clamp(0.0, 1.0) * 255.0).round() as u32;
    c(a) << 24 | c(r) << 16 | c(g) << 8 | c(b)
}
fn unpack_rgba(hex: u32) -> (f32, f32, f32, f32) {
    (
        ((hex >> 16) & 0xff) as f32 / 255.0,
        ((hex >> 8) & 0xff) as f32 / 255.0,
        (hex & 0xff) as f32 / 255.0,
        ((hex >> 24) & 0xff) as f32 / 255.0,
    )
}
fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}
fn linear_to_srgb(c: f32) -> f32 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.0031308 { 12.92 * c } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 }
}
fn oklab_to_linear_srgb(l: f32, a: f32, b: f32) -> (f32, f32, f32) {
    let l_ = (l + 0.3963377774 * a + 0.2158037573 * b).powi(3);
    let m_ = (l - 0.1055613458 * a - 0.0638541728 * b).powi(3);
    let s_ = (l - 0.0894841775 * a - 1.2914855480 * b).powi(3);
    (
         4.0767416621 * l_ - 3.3077115913 * m_ + 0.2309699292 * s_,
        -1.2684380046 * l_ + 2.6097574011 * m_ - 0.3413193965 * s_,
        -0.0041960863 * l_ - 0.7034186147 * m_ + 1.7076147010 * s_,
    )
}
fn linear_srgb_to_oklab(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
    let m = (0.2119034982 * r + 0.6806995451 * g + 0.0514459929 * 0.0 + 0.1073969566 * b).cbrt();
    let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
    (
        0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s,
        1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s,
        0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s,
    )
}
/// CIE Lab (D50) <-> linear sRGB (D65 via Bradford chromatic adaptation).
fn lab_to_linear_srgb(l: f32, a: f32, b: f32) -> (f32, f32, f32) {
    const K: f32 = 24389.0 / 27.0;
    const E: f32 = 216.0 / 24389.0;
    let fy = (l + 16.0) / 116.0;
    let fx = a / 500.0 + fy;
    let fz = fy - b / 200.0;
    let xr = if fx.powi(3) > E { fx.powi(3) } else { (116.0 * fx - 16.0) / K };
    let yr = if l > K * E { ((l + 16.0) / 116.0).powi(3) } else { l / K };
    let zr = if fz.powi(3) > E { fz.powi(3) } else { (116.0 * fz - 16.0) / K };
    // D50 white point
    let (x50, y50, z50) = (xr * 0.3457 / 0.3585, yr, zr * (1.0 - 0.3457 - 0.3585) / 0.3585);
    // D50 XYZ -> D65 XYZ (Bradford)
    let x65 =  0.9554734 * x50 - 0.0230985 * y50 + 0.0632593 * z50;
    let y65 = -0.0283697 * x50 + 1.0099955 * y50 + 0.0210414 * z50;
    let z65 =  0.0123140 * x50 - 0.0205077 * y50 + 1.3303659 * z50;
    (
         3.2409699 * x65 - 1.5373832 * y65 - 0.4986108 * z65,
        -0.9692436 * x65 + 1.8759675 * y65 + 0.0415551 * z65,
         0.0556301 * x65 - 0.2039770 * y65 + 1.0569715 * z65,
    )
}
fn linear_srgb_to_lab(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    const K: f32 = 24389.0 / 27.0;
    const E: f32 = 216.0 / 24389.0;
    // Linear sRGB -> D65 XYZ -> D50 XYZ (Bradford)
    let x65 = 0.4123908 * r + 0.3575843 * g + 0.1804808 * b;
    let y65 = 0.2126390 * r + 0.7151687 * g + 0.0721923 * b;
    let z65 = 0.0193308 * r + 0.1191948 * g + 0.9505322 * b;
    let x50 =  1.0479298 * x65 + 0.0229468 * y65 - 0.0501922 * z65;
    let y50 =  0.0296278 * x65 + 0.9904345 * y65 - 0.0170738 * z65;
    let z50 = -0.0092430 * x65 + 0.0150551 * y65 + 0.7518743 * z65;
    let f = |t: f32| if t > E { t.cbrt() } else { (K * t + 16.0) / 116.0 };
    let fx = f(x50 / (0.3457 / 0.3585));
    let fy = f(y50);
    let fz = f(z50 / ((1.0 - 0.3457 - 0.3585) / 0.3585));
    (116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz))
}
fn parse_ok_lab_lch(name: &str, args: &[(V, Pos)], at: Pos) -> Res<Option<u32>> {
    // Reject CSS relative color syntax (`from <color> ...`) and commas cleanly.
    if args.iter().any(|(x, _)| matches!(x, V::Comma) || matches!(x, V::Ident(s) if s.eq_ignore_ascii_case("from"))) {
        return err(at, format!("This form of {name}() is not supported yet"));
    }
    let slash_pos = args.iter().position(|(x, _)| *x == V::Slash);
    let (channels, alpha_slice) = match slash_pos {
        Some(i) => (&args[..i], Some(&args[i + 1..])),
        None => (args, None),
    };
    if channels.len() != 3 {
        return err(at, format!("{name}() needs 3 color values"));
    }
    let alpha = match alpha_slice {
        None => 1.0,
        Some([(V::Num(n), _)]) => n.clamp(0.0, 1.0),
        Some([(V::Pct(p), _)]) => p.clamp(0.0, 1.0),
        Some([(V::Ident(s), _)]) if s.eq_ignore_ascii_case("none") => 0.0,
        _ => return err(at, format!("Invalid alpha in {name}()")),
    };
    let num_or_pct = |v: &(V, Pos), pct_scale: f32| -> Res<f32> {
        match &v.0 {
            V::Num(n) => Ok(*n),
            V::Pct(p) => Ok(p * pct_scale),
            V::Ident(s) if s.eq_ignore_ascii_case("none") => Ok(0.0),
            V::Func(f, inner) if f == "calc" => match eval_calc(inner, v.1)? {
                CalcVal::Num(n) => Ok(n),
                CalcVal::Len { px: 0.0, pct, vw: 0.0, vh: 0.0 } => Ok(pct * pct_scale),
                _ => err(v.1, format!("Invalid calc() value in {name}()")),
            },
            _ => err(v.1, format!("Invalid value in {name}()")),
        }
    };
    let (lr, lg, lb) = match name {
        "oklab" => {
            let l = num_or_pct(&channels[0], 1.0)?.clamp(0.0, 1.0);
            let a = num_or_pct(&channels[1], 0.4)?;
            let b = num_or_pct(&channels[2], 0.4)?;
            oklab_to_linear_srgb(l, a, b)
        }
        "oklch" => {
            let l = num_or_pct(&channels[0], 1.0)?.clamp(0.0, 1.0);
            let c = num_or_pct(&channels[1], 0.4)?.max(0.0);
            let h_deg = match &channels[2].0 {
                V::Num(n) => *n,
                V::Dim(n, u) if u == "deg" => *n,
                V::Dim(n, u) if u == "rad" => n.to_degrees(),
                V::Dim(n, u) if u == "grad" => n * 0.9,
                V::Dim(n, u) if u == "turn" => n * 360.0,
                V::Ident(s) if s.eq_ignore_ascii_case("none") => 0.0,
                _ => return err(channels[2].1, "Hue in oklch() must be a number or angle"),
            };
            let h = h_deg.to_radians();
            oklab_to_linear_srgb(l, c * h.cos(), c * h.sin())
        }
        _ => {
            // CIE lab()
            let l = num_or_pct(&channels[0], 100.0)?.clamp(0.0, 100.0);
            let a = num_or_pct(&channels[1], 125.0)?;
            let b = num_or_pct(&channels[2], 125.0)?;
            lab_to_linear_srgb(l, a, b)
        }
    };
    Ok(Some(pack_rgba(linear_to_srgb(lr), linear_to_srgb(lg), linear_to_srgb(lb), alpha)))
}

fn parse_color_mix(args: &[(V, Pos)], at: Pos) -> Res<Option<u32>> {
    let parts: Vec<&[(V, Pos)]> = args.split(|(x, _)| *x == V::Comma).collect();
    if parts.len() != 3 {
        return err_hint(at, "color-mix() needs a color space and two colors", "Such as color-mix(in oklab, #0ea5e9 50%, transparent)");
    }
    let method = parts[0];
    let Some((V::Ident(in_kw), _)) = method.first() else {
        return err(at, "color-mix() must start with in <color-space>");
    };
    if !in_kw.eq_ignore_ascii_case("in") || method.len() < 2 {
        return err(at, "color-mix() must start with in <color-space>");
    }
    let space = match &method[1].0 {
        V::Ident(s) => s.to_ascii_lowercase(),
        _ => return err(method[1].1, "Expected a color space in color-mix()"),
    };
    if !matches!(space.as_str(), "srgb" | "srgb-linear" | "oklab" | "oklch" | "lab") {
        return err_hint(method[1].1, format!("Color space {space} in color-mix() is not supported yet"), "Available: oklab, oklch, srgb, srgb-linear and lab");
    }
    let hue_mode = if method.len() == 2 {
        "shorter"
    } else if space == "oklch" && method.len() == 4 {
        match (&method[2].0, &method[3].0) {
            (V::Ident(m), V::Ident(h)) if h.eq_ignore_ascii_case("hue") && matches!(m.to_ascii_lowercase().as_str(), "shorter" | "longer" | "increasing" | "decreasing") => {
                match m.to_ascii_lowercase().as_str() {
                    "longer" => "longer",
                    "increasing" => "increasing",
                    "decreasing" => "decreasing",
                    _ => "shorter",
                }
            }
            _ => return err(at, "Invalid hue interpolation in color-mix()"),
        }
    } else {
        return err(at, "Invalid color space specification in color-mix()");
    };

    let parse_stop = |slice: &[(V, Pos)]| -> Res<(u32, Option<f32>)> {
        let mut col = None;
        let mut pct = None;
        for item in slice {
            match &item.0 {
                V::Pct(p) => {
                    if pct.is_some() || *p < 0.0 || *p > 1.0 {
                        return err(item.1, "Percentage in color-mix() must be between 0% and 100%");
                    }
                    pct = Some(*p);
                }
                _ => {
                    if col.is_some() {
                        return err(item.1, "Unexpected extra value in color-mix()");
                    }
                    let Some(c) = color(item)? else {
                        return err(item.1, "currentColor in color-mix() is not supported yet");
                    };
                    col = Some(c);
                }
            }
        }
        match col {
            Some(c) => Ok((c, pct)),
            None => err(at, "A color is missing in color-mix()"),
        }
    };
    let (c1, p1_opt) = parse_stop(parts[1])?;
    let (c2, p2_opt) = parse_stop(parts[2])?;
    let (mut p1, mut p2) = match (p1_opt, p2_opt) {
        (None, None) => (0.5, 0.5),
        (Some(a), None) => (a, 1.0 - a),
        (None, Some(b)) => (1.0 - b, b),
        (Some(a), Some(b)) => (a, b),
    };
    let sum = p1 + p2;
    if sum <= 0.0 {
        return err(at, "Percentages in color-mix() cannot sum to 0%");
    }
    let alpha_mul = if sum < 1.0 { sum } else { 1.0 };
    p1 /= sum;
    p2 /= sum;

    let (r1, g1, b1, a1) = unpack_rgba(c1);
    let (r2, g2, b2, a2) = unpack_rgba(c2);
    let a = p1 * a1 + p2 * a2;
    if a <= 0.0 {
        return Ok(Some(0));
    }
    let mix3 = |x: (f32, f32, f32), y: (f32, f32, f32)| -> (f32, f32, f32) {
        (
            (p1 * a1 * x.0 + p2 * a2 * y.0) / a,
            (p1 * a1 * x.1 + p2 * a2 * y.1) / a,
            (p1 * a1 * x.2 + p2 * a2 * y.2) / a,
        )
    };
    let (sr, sg, sb) = match space.as_str() {
        "srgb" => mix3((r1, g1, b1), (r2, g2, b2)),
        "srgb-linear" => {
            let (lr, lg, lb) = mix3(
                (srgb_to_linear(r1), srgb_to_linear(g1), srgb_to_linear(b1)),
                (srgb_to_linear(r2), srgb_to_linear(g2), srgb_to_linear(b2)),
            );
            (linear_to_srgb(lr), linear_to_srgb(lg), linear_to_srgb(lb))
        }
        "oklab" => {
            let o1 = linear_srgb_to_oklab(srgb_to_linear(r1), srgb_to_linear(g1), srgb_to_linear(b1));
            let o2 = linear_srgb_to_oklab(srgb_to_linear(r2), srgb_to_linear(g2), srgb_to_linear(b2));
            let (l, ca, cb) = mix3(o1, o2);
            let (lr, lg, lb) = oklab_to_linear_srgb(l, ca, cb);
            (linear_to_srgb(lr), linear_to_srgb(lg), linear_to_srgb(lb))
        }
        "oklch" => {
            let o1 = linear_srgb_to_oklab(srgb_to_linear(r1), srgb_to_linear(g1), srgb_to_linear(b1));
            let o2 = linear_srgb_to_oklab(srgb_to_linear(r2), srgb_to_linear(g2), srgb_to_linear(b2));
            let (l1, ch1, h1) = (o1.0, o1.1.hypot(o1.2), o1.2.atan2(o1.1).to_degrees().rem_euclid(360.0));
            let (l2, ch2, h2) = (o2.0, o2.1.hypot(o2.2), o2.2.atan2(o2.1).to_degrees().rem_euclid(360.0));
            let l = (p1 * a1 * l1 + p2 * a2 * l2) / a;
            let ch = (p1 * a1 * ch1 + p2 * a2 * ch2) / a;
            let h_deg = if a1 == 0.0 || ch1 < 1e-4 {
                h2
            } else if a2 == 0.0 || ch2 < 1e-4 {
                h1
            } else {
                let (mut a_h, mut b_h) = (h1, h2);
                let diff = b_h - a_h;
                match hue_mode {
                    "shorter" => {
                        if diff > 180.0 { a_h += 360.0; } else if diff < -180.0 { b_h += 360.0; }
                    }
                    "longer" => {
                        if diff > 0.0 && diff < 180.0 { a_h += 360.0; } else if diff > -180.0 && diff <= 0.0 { b_h += 360.0; }
                    }
                    "increasing" => { if b_h < a_h { b_h += 360.0; } }
                    "decreasing" => { if a_h < b_h { a_h += 360.0; } }
                    _ => {}
                }
                (p1 * a_h + p2 * b_h).rem_euclid(360.0)
            };
            let hr = h_deg.to_radians();
            let (lr, lg, lb) = oklab_to_linear_srgb(l, ch * hr.cos(), ch * hr.sin());
            (linear_to_srgb(lr), linear_to_srgb(lg), linear_to_srgb(lb))
        }
        _ => {
            let l1 = linear_srgb_to_lab(srgb_to_linear(r1), srgb_to_linear(g1), srgb_to_linear(b1));
            let l2 = linear_srgb_to_lab(srgb_to_linear(r2), srgb_to_linear(g2), srgb_to_linear(b2));
            let (l, ca, cb) = mix3(l1, l2);
            let (lr, lg, lb) = lab_to_linear_srgb(l, ca, cb);
            (linear_to_srgb(lr), linear_to_srgb(lg), linear_to_srgb(lb))
        }
    };
    Ok(Some(pack_rgba(sr, sg, sb, a * alpha_mul)))
}

fn hsl_rgb(h: f32, s: f32, l: f32) -> (f32, f32, f32) {
    // Percentages arrive as 0..1; plain numbers in the new syntax mean percent.
    let fix = |v: f32| if v > 1.0 { v / 100.0 } else { v }.clamp(0.0, 1.0);
    let (h, s, l) = (h.rem_euclid(360.0) / 30.0, fix(s), fix(l));
    let a = s * l.min(1.0 - l);
    let ch = |n: f32| {
        let k = (n + h) % 12.0;
        (l - a * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)) * 255.0
    };
    (ch(0.0), ch(8.0), ch(4.0))
}

fn solid(v: &(V, Pos)) -> Res<String> {
    match color(v)? {
        Some(c) => Ok(format!("{c:#010x}")),
        None => err(v.1, "currentColor is not supported here yet"),
    }
}
fn border_paint(v: &(V, Pos)) -> Res<String> {
    Ok(match color(v)? {
        Some(c) => format!("BorderPaint::Rgba({c:#010x})"),
        None => "BorderPaint::Current".into(),
    })
}

fn font_weight(v: &[(V, Pos)], at: Pos) -> Res<u16> {
    match v {
        [(V::Ident(s), _)] if s == "normal" => Ok(400),
        [(V::Ident(s), _)] if s == "bold" => Ok(700),
        [(V::Num(n), _)] if (1.0..=1000.0).contains(n) => Ok(*n as u16),
        [x] => bad(x, "a font weight, such as 400, 700, normal or bold"),
        _ => err(at, "font-weight takes one value"),
    }
}

fn one(v: &[(V, Pos)], at: Pos) -> Res<&(V, Pos)> {
    match v {
        [x] => Ok(x),
        [_, x, ..] => match &x.0 {
            V::Other(s) if s == "!" => err(x.1, "!important is not supported yet"),
            _ => err(x.1, "There is an extra value. Only one can go here"),
        },
        [] => err(at, "There is no value"),
    }
}

/// 1 to 4 values to top, right, bottom, left.
fn four<T: Clone>(v: &[(V, Pos)], at: Pos, each: impl Fn(&(V, Pos)) -> Res<T>) -> Res<[T; 4]> {
    let x: Vec<T> = v.iter().map(each).collect::<Res<_>>()?;
    Ok(match &x[..] {
        [a] => [a.clone(), a.clone(), a.clone(), a.clone()],
        [a, b] => [a.clone(), b.clone(), a.clone(), b.clone()],
        [a, b, c] => [a.clone(), b.clone(), c.clone(), b.clone()],
        [a, b, c, d] => [a.clone(), b.clone(), c.clone(), d.clone()],
        _ => return err(at, "This takes 1 to 4 values"),
    })
}

fn keyword(v: &(V, Pos), table: &[(&str, &str)]) -> Res<String> {
    if let V::Ident(s) = &v.0 {
        if let Some(k) = table.iter().find(|k| k.0.eq_ignore_ascii_case(s)) {
            return Ok(k.1.to_string());
        }
    }
    let names: Vec<&str> = table.iter().map(|k| k.0).collect();
    bad(v, &format!("one of: {}", names.join(", ")))
}

const SIDES: [&str; 4] = ["top", "right", "bottom", "left"];
const DISPLAY: &[(&str, &str)] = &[("flex", "Disp::Flex"), ("grid", "Disp::Grid"), ("inline-grid", "Disp::InlineGrid"), ("block", "Disp::Block"), ("none", "Disp::None"), ("inline", "Disp::Inline"), ("inline-block", "Disp::InlineBlock"), ("inline-flex", "Disp::InlineFlex")];
const DIRECTION: &[(&str, &str)] = &[("row", "Dir::Row"), ("row-reverse", "Dir::RowReverse"), ("column", "Dir::Column"), ("column-reverse", "Dir::ColumnReverse")];
const WRAP: &[(&str, &str)] = &[("nowrap", "Wrap::NoWrap"), ("wrap", "Wrap::Wrap"), ("wrap-reverse", "Wrap::WrapReverse")];
const CONTENT: &[(&str, &str)] = &[
    ("flex-start", "Align::FlexStart"), ("flex-end", "Align::FlexEnd"), ("start", "Align::Start"), ("end", "Align::End"), ("center", "Align::Center"),
    ("space-between", "Align::SpaceBetween"), ("space-around", "Align::SpaceAround"), ("space-evenly", "Align::SpaceEvenly"), ("stretch", "Align::Stretch"), ("normal", "Align::Normal"),
];
const ITEMS: &[(&str, &str)] = &[
    ("stretch", "Align::Stretch"), ("flex-start", "Align::FlexStart"), ("flex-end", "Align::FlexEnd"), ("start", "Align::Start"), ("end", "Align::End"),
    ("center", "Align::Center"), ("baseline", "Align::Baseline"), ("normal", "Align::Normal"),
];
const OVERFLOW: &[(&str, &str)] = &[("visible", "Over::Visible"), ("hidden", "Over::Hidden"), ("auto", "Over::Auto"), ("scroll", "Over::Scroll")];

fn border_side(v: &[(V, Pos)], sides: &[usize]) -> Res<Vec<String>> {
    // Leaving a part out resets it, as in CSS.
    let (mut width, mut style, mut paint) = (3.0, "BorderStyle::None".to_string(), "BorderPaint::Current".to_string());
    for x in v {
        match &x.0 {
            V::Ident(s) if matches!(s.as_str(), "none" | "solid" | "dashed" | "dotted") => style = border_style(x)?,
            V::Ident(s) if matches!(s.as_str(), "double" | "groove" | "ridge" | "inset" | "outset" | "hidden") => {
                return err_hint(x.1, format!("The border style {s} is not supported yet"), "Available: solid, dashed, dotted and none")
            }
            V::Num(_) | V::Dim(..) => width = pixels(x, false)?,
            V::Func(n, _) if n == "calc" => width = pixels(x, false)?,
            _ => paint = border_paint(x)?,
        }
    }
    Ok(sides.iter().flat_map(|i| [format!("Decl::BorderWidth({i}, {})", f(width)), format!("Decl::BorderStyle({i}, {style})"), format!("Decl::BorderColor({i}, {paint})")]).collect())
}
fn border_style(v: &(V, Pos)) -> Res<String> {
    if let V::Ident(s) = &v.0 {
        if matches!(s.to_ascii_lowercase().as_str(), "double" | "groove" | "ridge" | "inset" | "outset" | "hidden") {
            return err_hint(v.1, format!("The border style {s} is not supported yet"), "Available: solid, dashed, dotted and none");
        }
    }
    keyword(v, &[("solid", "BorderStyle::Solid"), ("dashed", "BorderStyle::Dashed"), ("dotted", "BorderStyle::Dotted"), ("none", "BorderStyle::None")])
}
fn outline_style(v: &(V, Pos)) -> Res<String> {
    match &v.0 {
        V::Ident(s) => match s.to_ascii_lowercase().as_str() {
            "none" => Ok("BorderStyle::None".into()),
            "solid" | "auto" => Ok("BorderStyle::Solid".into()),
            "dashed" => Ok("BorderStyle::Dashed".into()),
            "dotted" => Ok("BorderStyle::Dotted".into()),
            _ => err_hint(v.1, format!("The line style {s} is not supported yet"), "Available: solid, dashed, dotted and none"),
        },
        x => err_hint(v.1, format!("The line style {} is not supported yet", show(x)), "Available: solid, dashed, dotted and none"),
    }
}
fn border_width(v: &(V, Pos)) -> Res<String> {
    match &v.0 {
        V::Ident(s) if s == "thin" => Ok("1.0".into()),
        V::Ident(s) if s == "medium" => Ok("3.0".into()),
        V::Ident(s) if s == "thick" => Ok("5.0".into()),
        _ => pixels(v, false).map(f),
    }
}

fn slash(v: &[(V, Pos)]) -> Vec<&[(V, Pos)]> {
    v.split(|x| x.0 == V::Slash).collect()
}

/// One size of a grid: `120px`, `1fr`, `auto`, `min-content`, `fit-content(200px)`.
fn grid_size(v: &(V, Pos), fr: bool) -> Res<String> {
    Ok(match &v.0 {
        V::Dim(n, u) if u == "fr" => {
            if !fr {
                return err_hint(v.1, "The first value in minmax() cannot be in fr", "Such as minmax(120px, 1fr) or minmax(0, 1fr)");
            }
            if *n < 0.0 {
                return err(v.1, "This value cannot be negative");
            }
            format!("Size::Fr({})", f(*n))
        }
        V::Ident(s) if s == "auto" => "Size::Auto".into(),
        V::Ident(s) if s == "min-content" => "Size::MinContent".into(),
        V::Ident(s) if s == "max-content" => "Size::MaxContent".into(),
        V::Ident(s) if s == "subgrid" || s == "masonry" => return err(v.1, format!("{s} is not supported yet")),
        V::Func(n, a) if n == "fit-content" && fr && a.len() == 1 => format!("Size::FitContent({})", length(&a[0], false, false)?),
        V::Func(n, _) if n == "calc" => format!("Size::Len({})", length(v, false, false)?),
        V::Func(n, _) if n == "minmax" || n == "repeat" => return err(v.1, format!("{n}() cannot be nested here")),
        V::Other(s) if s == "?" => return err_hint(v.1, "Naming lines with [ ] is not supported yet", "Use line numbers, such as grid-column: 1 / 3, or name the areas with grid-template-areas"),
        V::Num(_) | V::Pct(_) | V::Dim(..) => format!("Size::Len({})", length(v, false, false)?),
        _ => return bad(v, "a track size, such as 120px, 1fr, auto or minmax(120px, 1fr)"),
    })
}
fn track(v: &(V, Pos)) -> Res<String> {
    if let V::Func(n, a) = &v.0 {
        if n == "minmax" {
            return match &a[..] {
                [lo, (V::Comma, _), hi] => Ok(format!("Track({}, {})", grid_size(lo, false)?, grid_size(hi, true)?)),
                _ => err_hint(v.1, "minmax() needs two values", "Such as minmax(120px, 1fr)"),
            };
        }
    }
    let one = grid_size(v, true)?;
    Ok(format!("Track({one}, {one})"))
}
fn tracks(v: &[(V, Pos)], at: Pos) -> Res<String> {
    if let [(V::Ident(s), _)] = v {
        if s == "none" {
            return Ok("&[]".into());
        }
    }
    let mut out = Vec::new();
    let mut auto = false;
    for x in v {
        let V::Func(n, a) = &x.0 else {
            out.push(format!("Tracks::One({})", track(x)?));
            continue;
        };
        if n != "repeat" {
            out.push(format!("Tracks::One({})", track(x)?));
            continue;
        }
        let (Some(count), Some((V::Comma, _)), true) = (a.first(), a.get(1), a.len() > 2) else {
            return err_hint(x.1, "repeat() needs a count and a size", "Such as repeat(3, 1fr) or repeat(auto-fill, minmax(160px, 1fr))");
        };
        let list = a[2..].iter().map(track).collect::<Res<Vec<_>>>()?;
        let count = match &count.0 {
            V::Num(n) if *n >= 1.0 && *n <= 1000.0 && n.fract() == 0.0 => format!("Repeat::Times({n})"),
            V::Ident(s) if s == "auto-fill" || s == "auto-fit" => {
                if auto {
                    return err(count.1, "auto-fill or auto-fit can only be used once");
                }
                auto = true;
                // The number of columns follows from the width of one, so that width has to be known.
                if a[2..].iter().zip(&list).any(|(_, t)| !t.contains("Size::Len(")) {
                    return err_hint(x.1, format!("The tracks in repeat({s}, ...) need at least one fixed size"), format!("Such as repeat({s}, minmax(160px, 1fr))"));
                }
                format!("Repeat::{}", if s == "auto-fill" { "Fill" } else { "Fit" })
            }
            _ => return err_hint(count.1, "The count in repeat() must be a whole number from 1, auto-fill or auto-fit", "Such as repeat(3, 1fr)"),
        };
        out.push(format!("Tracks::Repeat({count}, &[{}])", list.join(", ")));
    }
    if out.is_empty() { err(at, "There is no value") } else { Ok(format!("&[{}]", out.join(", "))) }
}

/// Where an item starts or ends: `2`, `-1`, `span 2`, `auto`, or the name of an area.
fn grid_line(v: &[(V, Pos)], at: Pos) -> Res<String> {
    let whole = |n: f32, p: Pos| if n.fract() == 0.0 && n != 0.0 && n.abs() < 10000.0 { Ok(n as i32) } else { err_hint(p, "A line number must be a whole number that is not 0", "The first line is 1 and the last line is -1") };
    match v {
        [(V::Ident(s), _)] if s == "auto" => Ok("GridLine::Auto".into()),
        [(V::Num(n), p)] => Ok(format!("GridLine::Line({})", whole(*n, *p)?)),
        [(V::Ident(s), _), (V::Num(n), p)] | [(V::Num(n), p), (V::Ident(s), _)] if s == "span" => match whole(*n, *p)? {
            n if n > 0 => Ok(format!("GridLine::Span({n})")),
            _ => err(*p, "span must be a number from 1"),
        },
        [(V::Ident(s), _)] if s != "span" => Ok(format!("GridLine::Area({s:?})")),
        [x, ..] => bad(x, "a line number, such as 2, -1, span 2 or the name of an area from grid-template-areas"),
        [] => err(at, "There is no value"),
    }
}
/// The end that goes without saying: an area reaches to its own end, everything else is `auto`.
fn grid_end(start: &str) -> String {
    if start.starts_with("GridLine::Area") { start.into() } else { "GridLine::Auto".into() }
}

fn areas(v: &[(V, Pos)], at: Pos) -> Res<String> {
    if let [(V::Ident(s), _)] = v {
        if s == "none" {
            return Ok("Decl::GridAreas(0, 0, &[])".into());
        }
    }
    let mut rows: Vec<Vec<String>> = Vec::new();
    for x in v {
        let V::Str(s) = &x.0 else { return err_hint(x.1, "Each row must be in quotes", "Such as \"head head\" \"side main\"") };
        let row: Vec<String> = s.split_whitespace().map(String::from).collect();
        if row.is_empty() || rows.first().is_some_and(|r| r.len() != row.len()) {
            return err(x.1, "Every row must have the same number of cells");
        }
        rows.push(row);
    }
    let mut out: Vec<(String, usize, usize, usize, usize)> = Vec::new();
    for (y, row) in rows.iter().enumerate() {
        for (x, name) in row.iter().enumerate().filter(|(_, n)| n.chars().any(|c| c != '.')) {
            match out.iter_mut().find(|a| a.0 == *name) {
                Some(a) => (a.1, a.2, a.3, a.4) = (a.1.min(y), a.2.max(y + 1), a.3.min(x), a.4.max(x + 1)),
                None => out.push((name.clone(), y, y + 1, x, x + 1)),
            }
        }
    }
    for a in &out {
        if rows[a.1..a.2].iter().any(|r| r[a.3..a.4].iter().any(|n| *n != a.0)) || rows.iter().flatten().filter(|n| **n == a.0).count() != (a.2 - a.1) * (a.4 - a.3) {
            return err(at, format!("The area {} must form a single rectangle", a.0));
        }
    }
    let list: Vec<String> = out.iter().map(|a| format!("Area({:?}, {}, {}, {}, {})", a.0, a.1 + 1, a.2 + 1, a.3 + 1, a.4 + 1)).collect();
    Ok(format!("Decl::GridAreas({}, {}, &[{}])", rows.len(), rows.first().map_or(0, |r| r.len()), list.join(", ")))
}

fn shadow(v: &[(V, Pos)], at: Pos) -> Res<String> {
    let (mut inset, mut paint, mut n) = (false, "BorderPaint::Current".to_string(), Vec::new());
    for x in v {
        match &x.0 {
            V::Ident(s) if s == "inset" => inset = true,
            V::Num(_) | V::Dim(..) | V::Pct(_) => {
                if n.len() == 2 && pixels(x, true)? < 0.0 {
                    return err(x.1, "The blur of a shadow cannot be negative");
                }
                n.push(pixels(x, true)?);
            }
            V::Func(name, _) if name == "calc" => {
                let px = pixels(x, true)?;
                if n.len() == 2 && px < 0.0 {
                    return err(x.1, "The blur of a shadow cannot be negative");
                }
                n.push(px);
            }
            _ => paint = border_paint(x)?,
        }
    }
    if n.len() < 2 || n.len() > 4 {
        return err_hint(v.first().map_or(at, |x| x.1), "box-shadow needs 2 to 4 lengths", "Such as 0 4px 12px rgba(0, 0, 0, 0.2)");
    }
    let g = |i: usize| f(n.get(i).copied().unwrap_or(0.0));
    Ok(format!("Shadow {{ inset: {inset}, x: {}, y: {}, blur: {}, spread: {}, color: {paint} }}", g(0), g(1), g(2), g(3)))
}

fn text_shadow(v: &[(V, Pos)], at: Pos) -> Res<String> {
    let (mut paint, mut n) = ("BorderPaint::Current".to_string(), Vec::new());
    for x in v {
        match &x.0 {
            V::Num(_) | V::Dim(..) | V::Pct(_) => {
                if n.len() == 2 && pixels(x, true)? < 0.0 {
                    return err(x.1, "The blur of a shadow cannot be negative");
                }
                n.push(pixels(x, true)?);
            }
            _ => paint = border_paint(x)?,
        }
    }
    if n.len() < 2 || n.len() > 3 {
        return err_hint(v.first().map_or(at, |x| x.1), "text-shadow needs 2 or 3 lengths", "Such as 0 2px 4px rgba(0, 0, 0, 0.3)");
    }
    let g = |i: usize| f(n.get(i).copied().unwrap_or(0.0));
    Ok(format!("TextShadow {{ x: {}, y: {}, blur: {}, color: {paint} }}", g(0), g(1), g(2)))
}

fn transform(v: &[(V, Pos)], at: Pos) -> Res<String> {
    if let [(V::Ident(s), _)] = v {
        if s == "none" {
            return Ok("Decl::Transform(&Shift { x: [0.0, 0.0], y: [0.0, 0.0], scale: 1.0, turn: 0.0 })".into());
        }
    }
    // Moves are in pixels and in parts of the box; a move after `scale` is scaled too.
    let (mut x, mut y, mut k, mut turn) = ([0.0f32; 2], [0.0f32; 2], 1.0f32, None::<f32>);
    for item in v {
        let V::Func(name, args) = &item.0 else { return bad(item, "translate(), scale() or rotate()") };
        let a: Vec<&(V, Pos)> = args.iter().filter(|a| a.0 != V::Comma).collect();
        let by = |v: &(V, Pos)| -> Res<[f32; 2]> { if let V::Pct(p) = v.0 { Ok([0.0, p]) } else { Ok([pixels(v, true)?, 0.0]) } };
        let add = |to: &mut [f32; 2], d: [f32; 2]| *to = [to[0] + d[0] * k, to[1] + d[1] * k];
        match (name.as_str(), &a[..]) {
            ("translate" | "translatex" | "translatey", _) if turn.is_some() => return err_hint(item.1, format!("{name}() must come before rotate()"), "Such as translate(4px, 0) rotate(45deg)"),
            ("rotate", [a]) => match degrees(a)? {
                Some(d) => turn = Some(turn.unwrap_or(0.0) + d),
                None => return bad(a, "an angle, such as 45deg or 0.5turn"),
            },
            ("translate", [a]) => add(&mut x, by(a)?),
            ("translate", [a, b]) => {
                add(&mut x, by(a)?);
                add(&mut y, by(b)?);
            }
            ("translatex", [a]) => add(&mut x, by(a)?),
            ("translatey", [a]) => add(&mut y, by(a)?),
            ("scale", [(V::Num(n), _)]) if *n >= 0.0 => k *= n,
            ("scale", [(V::Num(n), _), (V::Num(m), _)]) if n == m && *n >= 0.0 => k *= n,
            ("scale", [(V::Pct(n), _)]) if *n >= 0.0 => k *= n,
            ("scale", ..) | ("scalex", ..) | ("scaley", ..) => return err_hint(item.1, "Scaling only works equally in both directions", "Such as scale(1.05)"),
            ("translate" | "translatex" | "translatey", _) => return err_hint(item.1, format!("The value in {name}() is not valid"), "Such as translate(0, -4px) or translateY(50%)"),
            _ => return err_hint(item.1, format!("{name}() in transform is not supported yet"), "Available: translate(), translateX(), translateY(), scale(), and rotate() on <svg>"),
        }
    }
    if v.is_empty() {
        return err(at, "There is no value");
    }
    Ok(format!("Decl::Transform(&Shift {{ x: [{}, {}], y: [{}, {}], scale: {}, turn: {} }})", f(x[0]), f(x[1]), f(y[0]), f(y[1]), f(k), f(turn.unwrap_or(0.0))))
}

/// An angle in degrees.
fn degrees(v: &(V, Pos)) -> Res<Option<f32>> {
    match &v.0 {
        V::Num(n) if *n == 0.0 => Ok(Some(0.0)),
        V::Num(n) => err_hint(v.1, format!("{n} needs a unit for angles"), format!("Such as {n}deg")),
        V::Dim(n, u) => Ok(match u.as_str() { "deg" => Some(*n), "turn" => Some(n * 360.0), "rad" => Some(n.to_degrees()), "grad" => Some(n * 0.9), _ => None }),
        _ => Ok(None),
    }
}
/// Whether a declaration turns things around.
fn turns(d: &str) -> bool {
    d.contains("Decl::Transform(") && d.contains("turn: ") && d.split("turn: ").skip(1).any(|s| !s.starts_with("0.0 "))
}
/// The longhand a finished declaration stands for, with its side.
fn longhand(d: &str) -> String {
    let sided = ["Margin", "Padding", "Inset", "BorderWidth", "BorderStyle", "BorderColor", "Radius"].iter().any(|s| d.strip_prefix("Decl::").and_then(|d| d.strip_prefix(s)).is_some_and(|d| d.starts_with('(')));
    d.split(if sided { ',' } else { '(' }).next().unwrap_or(d).to_string()
}

fn gradient_length(v: &(V, Pos)) -> Res<String> {
    match &v.0 {
        V::Pct(n) => Ok(format!("Len::Pct({})", f(*n))),
        _ => Ok(format!("Len::Px({})", f(pixels(v, true)?))),
    }
}
fn conic_stop(v: &(V, Pos)) -> Res<String> {
    match &v.0 {
        V::Pct(n) => Ok(format!("Len::Pct({})", f(*n))),
        V::Num(n) if *n == 0.0 => Ok("Len::Pct(0.0)".into()),
        V::Dim(..) => match degrees(v)? {
            Some(deg) => Ok(format!("Len::Pct({})", f(deg / 360.0))),
            None => bad(v, "an angle or percentage, such as 90deg or 25%"),
        },
        _ => bad(v, "an angle or percentage, such as 90deg or 25%"),
    }
}
fn gradient_at(rest: &[(V, Pos)], at_pos: Pos) -> Res<[String; 2]> {
    let is = |x: &(V, Pos), s: &str| matches!(&x.0, V::Ident(i) if i.eq_ignore_ascii_case(s));
    let mut spot = ["Len::Pct(0.5)".to_string(), "Len::Pct(0.5)".to_string()];
    let mut places: Vec<&(V, Pos)> = rest.iter().collect();
    // `top left` is the same as `left top`.
    if places.len() == 2 && (["top", "bottom"].iter().any(|s| is(places[0], s)) || ["left", "right"].iter().any(|s| is(places[1], s))) {
        places.swap(0, 1);
    }
    let side = |x: &(V, Pos), lo: &str, hi: &str| -> Res<String> {
        if is(x, lo) { Ok("Len::Pct(0.0)".into()) } else if is(x, hi) { Ok("Len::Pct(1.0)".into()) } else if is(x, "center") { Ok("Len::Pct(0.5)".into()) } else if matches!(x.0, V::Ident(_)) { bad(x, "a position, such as at 30% 20% or at top left") } else { gradient_length(x) }
    };
    match places[..] {
        [y] if is(y, "top") || is(y, "bottom") => spot[1] = side(y, "top", "bottom")?,
        [x] => spot[0] = side(x, "left", "right")?,
        [x, y] => spot = [side(x, "left", "right")?, side(y, "top", "bottom")?],
        _ => return err_hint(at_pos, "A position after at takes 1 or 2 values", "Such as at 30% 20%"),
    }
    Ok(spot)
}
/// `linear-gradient(...)` and its relatives. None if it is something else.
fn gradient(v: &(V, Pos)) -> Res<Option<String>> {
    let V::Func(name, args) = &v.0 else { return Ok(None) };
    if !matches!(name.strip_prefix("repeating-").unwrap_or(name), "linear-gradient" | "radial-gradient" | "conic-gradient") {
        return Ok(None);
    }
    let mut parts: Vec<&[(V, Pos)]> = args.split(|x| x.0 == V::Comma).collect();
    let (head, has_head) = gradient_head(name, parts[0])?;
    if has_head {
        parts.remove(0);
    }
    let stops = parts.iter().map(|p| gradient_stop(name, p, v.1)).collect::<Res<Vec<_>>>()?.concat();
    if stops.len() < 2 {
        return err_hint(v.1, "A gradient needs at least two colors", "Such as linear-gradient(to right, #38bdf8, #6366f1)");
    }
    Ok(Some(format!("Gradient {{ {head}, stops: &[{}] }}", stops.join(", "))))
}
/// How the colours of a gradient run, and whether its first part says so. If not, that is a colour already.
fn gradient_head(name: &str, first: &[(V, Pos)]) -> Res<(String, bool)> {
    let (repeat, kind) = match name.strip_prefix("repeating-") { Some(k) => (true, k), None => (false, name) };
    let is = |x: &(V, Pos), s: &str| matches!(&x.0, V::Ident(i) if i.eq_ignore_ascii_case(s));
    let (mut first, mut oklab, mut headed) = (first.to_vec(), false, false);
    if let Some(i) = first.iter().position(|x| is(x, "in")) {
        match first.get(i + 1) {
            Some(x) if is(x, "oklab") => oklab = true,
            Some(x) if is(x, "srgb") => {}
            x => return err_hint(x.unwrap_or(&first[i]).1, "Colors cannot be mixed this way yet", "Available: in oklab and in srgb"),
        }
        first.drain(i..i + 2);
        headed = true;
    }
    let first = &first[..];
    let mut shape = "Run::Angle(180.0)".to_string();
    if kind == "linear-gradient" {
        if let [x @ (V::Num(n), _)] = first {
            if *n != 0.0 {
                return err_hint(x.1, "An angle needs a unit", format!("Such as {}deg", n));
            }
        }
        let angle = match first { [x @ (V::Dim(..), _)] => degrees(x)?.map(Ok).unwrap_or_else(|| bad(x, "an angle, such as 45deg, or a color")).map(Some)?, _ => None };
        if let Some(a) = angle {
            shape = format!("Run::Angle({})", f(a));
            headed = true;
        } else if first.first().is_some_and(|x| is(x, "to")) {
            let has = |s: &str| first[1..].iter().any(|x| is(x, s));
            let (l, r, t, b) = (has("left"), has("right"), has("top"), has("bottom"));
            if first.len() - 1 != [l, r, t, b].iter().filter(|x| **x).count() || first.len() == 1 || l && r || t && b {
                return err_hint(first[0].1, "This direction is not valid", "Such as to right or to bottom right");
            }
            shape = match (l || r, t || b) {
                (true, true) => format!("Run::Corner({r}, {b})"),
                (true, false) => format!("Run::Angle({})", if r { "90.0" } else { "270.0" }),
                _ => format!("Run::Angle({})", if b { "180.0" } else { "0.0" }),
            };
            headed = true;
        }
    } else if kind == "conic-gradient" {
        let (mut from, mut spot) = (0.0f32, ["Len::Pct(0.5)".to_string(), "Len::Pct(0.5)".to_string()]);
        if first.first().is_some_and(|x| is(x, "from") || is(x, "at")) {
            let cut = first.iter().position(|x| is(x, "at")).unwrap_or(first.len());
            match &first[..cut] {
                [] => {}
                [k, a] if is(k, "from") => {
                    from = match &a.0 {
                        V::Num(n) if *n == 0.0 => 0.0,
                        _ => degrees(a)?.ok_or_else(|| (a.1, "Expected an angle after from".to_string(), Some("Such as from 90deg".to_string())))?,
                    };
                }
                _ => return err_hint(first[0].1, "Expected from <angle> or at <position>", "Such as conic-gradient(from 90deg at 50% 50%, red, blue)"),
            }
            if cut < first.len() {
                spot = gradient_at(&first[cut + 1..], first[cut].1)?;
            }
            headed = true;
        }
        shape = format!("Run::Conic({}, [{}, {}])", f(from), spot[0], spot[1]);
    } else {
        let mut reach = "Reach::FarthestCorner".to_string();
        let (mut circle, mut spot) = (None, ["Len::Pct(0.5)".to_string(), "Len::Pct(0.5)".to_string()]);
        let head = matches!(first.first(), Some((V::Num(_) | V::Dim(..) | V::Pct(_), _))) || first.iter().any(|x| ["circle", "ellipse", "at", "closest-side", "farthest-side", "closest-corner", "farthest-corner"].iter().any(|s| is(x, s)));
        if head {
            let cut = first.iter().position(|x| is(x, "at")).unwrap_or(first.len());
            let mut size = Vec::new();
            for x in &first[..cut] {
                match &x.0 {
                    V::Ident(s) => match s.to_ascii_lowercase().as_str() {
                        "circle" => circle = Some(true),
                        "ellipse" => circle = Some(false),
                        "closest-side" => reach = "Reach::ClosestSide".into(),
                        "farthest-side" => reach = "Reach::FarthestSide".into(),
                        "closest-corner" => reach = "Reach::ClosestCorner".into(),
                        "farthest-corner" => reach = "Reach::FarthestCorner".into(),
                        _ => return bad(x, "a shape or a size, such as circle closest-side"),
                    },
                    V::Num(_) | V::Dim(..) | V::Pct(_) => size.push(x),
                    _ => return bad(x, "a shape or a size, such as circle 80px"),
                }
            }
            match &size[..] {
                [] => {}
                [a] => {
                    if circle == Some(false) || matches!(a.0, V::Pct(_)) {
                        return err_hint(a.1, "An ellipse needs two radii", "Such as 80px 40px, or use circle 80px");
                    }
                    circle = Some(true);
                    let n = f(pixels(a, false)?);
                    reach = format!("Reach::Size(Len::Px({n}), Len::Px({n}))");
                }
                [a, b] if circle != Some(true) => reach = format!("Reach::Size({}, {})", gradient_length(a)?, gradient_length(b)?),
                [a, ..] => return err_hint(a.1, "The size of the gradient is not valid", "Such as circle 80px or 80px 40px"),
            }
            if cut < first.len() {
                spot = gradient_at(&first[cut + 1..], first[cut].1)?;
            }
            headed = true;
        }
        shape = format!("Run::Radial({}, {reach}, [{}, {}])", circle.unwrap_or(false), spot[0], spot[1]);
    }
    Ok((format!("shape: {shape}, repeat: {repeat}, oklab: {oklab}"), headed))
}
/// One colour of a gradient with its place, or two for one with two places.
fn gradient_stop(name: &str, p: &[(V, Pos)], at: Pos) -> Res<Vec<String>> {
    let place = |x: &(V, Pos)| if name.ends_with("conic-gradient") { conic_stop(x) } else { gradient_length(x) };
    let stop = |c, a| Ok(format!("({}, Some({}))", border_paint(c)?, place(a)?));
    match p {
        [] => err(at, "There is an extra comma in the gradient"),
        [x] if matches!(x.0, V::Pct(_) | V::Dim(..)) => err_hint(x.1, "A position without a color is not supported yet", "Put the position after a color, such as red 30%"),
        [c] => Ok(vec![format!("({}, None)", border_paint(c)?)]),
        [c, a] => Ok(vec![stop(c, a)?]),
        [c, a, b] => Ok(vec![stop(c, a)?, stop(c, b)?]),
        [_, _, _, x, ..] => err(x.1, "Each color takes at most 2 positions"),
    }
}

enum Feat {
    Cond(String),
    Always,
    Never,
}

enum MediaResult {
    Always,
    Never,
    Some(Vec<Vec<String>>),
}

/// `(min-width: 600px) and (orientation: landscape), (max-height: 400px)`: lists of which one has to hold,
/// with conditions that all have to hold.
fn media(text: &str, base: usize) -> Res<MediaResult> {
    const LIKE: &str = "Available: min-width, max-width, min-height, max-height, orientation, prefers-color-scheme, prefers-reduced-motion, hover and pointer, such as @media (max-width: 600px)";
    let whole = (base, base + text.trim_end().len().max(1));
    let mut p = Parser::new(text);
    let mut branches: Vec<Option<Vec<String>>> = vec![Some(Vec::new())];
    // Whether a condition, or `and`, comes next.
    let mut want = true;
    while let Ok(t) = { p.skip_whitespace(); p.next().cloned() } {
        let end = p.position().byte_index();
        let at = (base + end - text[..end].chars().next_back().map_or(0, char::len_utf8), base + end);
        match t {
            Token::Ident(s) if want && (s.eq_ignore_ascii_case("screen") || s.eq_ignore_ascii_case("all")) => want = false,
            Token::Ident(s) if want && s.eq_ignore_ascii_case("only") => {}
            Token::Ident(s) if !want && s.eq_ignore_ascii_case("and") => want = true,
            Token::Comma if !want => {
                branches.push(Some(Vec::new()));
                want = true;
            }
            Token::ParenthesisBlock if want => {
                let mut v = Vec::new();
                let _ = p.parse_nested_block(|p| -> Result<(), cssparser::ParseError<()>> { read_values(p, &mut v); Ok(()) });
                v.iter_mut().for_each(|x| x.1 = (x.1 .0 + base, x.1 .1 + base));
                match feature(&v, at, LIKE)? {
                    Feat::Always => {}
                    Feat::Never => *branches.last_mut().unwrap() = None,
                    Feat::Cond(c) => {
                        if let Some(list) = branches.last_mut().unwrap() {
                            list.push(c);
                        }
                    }
                }
                want = false;
            }
            Token::Ident(s) if s.eq_ignore_ascii_case("not") => return err_hint(whole, "not in @media is not supported yet", "Turn the condition around, such as min-width instead of not max-width"),
            Token::Ident(s) if s.eq_ignore_ascii_case("or") => return err_hint(whole, "or in @media is not supported yet", "Use a comma instead, such as @media (max-width: 600px), (max-height: 400px)"),
            Token::Ident(s) if s.eq_ignore_ascii_case("print") => return err_hint(whole, "@media print is not supported yet", "Apps cannot print yet, so this rule can be removed"),
            _ => return err_hint(whole, "This @media condition cannot be read", LIKE),
        }
    }
    if want {
        return err_hint(whole, "The @media condition is not complete", LIKE);
    }
    let alive: Vec<Vec<String>> = branches.into_iter().flatten().collect();
    if alive.is_empty() {
        return Ok(MediaResult::Never);
    }
    if alive.iter().any(Vec::is_empty) {
        return Ok(MediaResult::Always);
    }
    Ok(MediaResult::Some(alive))
}
/// What is in one pair of brackets.
fn feature(v: &[(V, Pos)], at: Pos, like: &str) -> Res<Feat> {
    let px = |x: &(V, Pos)| match &x.0 { V::Dim(n, u) if u == "em" => Ok(n * 16.0), _ => pixels(x, false) };
    let range = |name: &str, lo: f32, hi: f32| {
        let n = |v: f32| if v.is_infinite() { "f32::INFINITY".to_string() } else { f(v) };
        Feat::Cond(format!("Cond::{}({}, {})", if name == "width" { "Width" } else { "Height" }, n(lo), n(hi)))
    };
    let side = |x: &(V, Pos)| matches!(&x.0, V::Ident(s) if s == "width" || s == "height");
    let fixed = |yes: String| if yes.is_empty() { Feat::Never } else { Feat::Always };
    // `600px <= width < 900px` and shorter forms.
    let mut parts: Vec<&(V, Pos)> = Vec::new();
    let mut signs: Vec<String> = Vec::new();
    for x in v {
        match &x.0 {
            V::Other(s) if matches!(s.as_str(), "<" | ">" | "=") => {
                if signs.len() < parts.len() { signs.push(s.clone()) } else if s == "=" && !signs.is_empty() { signs.last_mut().unwrap().push('=') } else { return err_hint(x.1, "This @media condition cannot be read", like) }
            }
            _ => parts.push(x),
        }
    }
    if !signs.is_empty() {
        let Some(k) = parts.iter().position(|x| side(x)).filter(|_| parts.len() == signs.len() + 1 && parts.len() <= 3) else { return err_hint(at, "This @media condition cannot be read", like) };
        let V::Ident(name) = &parts[k].0 else { unreachable!() };
        let (mut lo, mut hi) = (0.0f32, f32::INFINITY);
        for (i, sign) in signs.iter().enumerate() {
            // Written as `width sign value`.
            let (other, sign) = if i >= k { (parts[i + 1], sign.clone()) } else { (parts[i], sign.replace('<', "+").replace('>', "<").replace('+', ">")) };
            let n = px(other)?;
            match sign.as_str() {
                "<" => hi = hi.min(n.next_down()),
                "<=" => hi = hi.min(n),
                ">" => lo = lo.max(n.next_up()),
                ">=" => lo = lo.max(n),
                _ => (lo, hi) = (lo.max(n), hi.min(n)),
            }
        }
        return Ok(range(name, lo, hi));
    }
    match v {
        [(V::Ident(s), _)] if s == "prefers-reduced-motion" => Ok(Feat::Cond("Cond::Calm(true)".into())),
        [(V::Ident(s), _)] if matches!(s.as_str(), "hover" | "any-hover" | "pointer" | "any-pointer") => Ok(Feat::Always),
        // The app always draws its own colours.
        [(V::Ident(s), _)] if s == "forced-colors" => Ok(Feat::Never),
        [(V::Ident(name), p), (V::Other(c), _), x] if c == ":" => match name.as_str() {
            "min-width" => Ok(range("width", px(x)?, f32::INFINITY)),
            "max-width" => Ok(range("width", 0.0, px(x)?)),
            "width" => Ok(range("width", px(x)?, px(x)?)),
            "min-height" => Ok(range("height", px(x)?, f32::INFINITY)),
            "max-height" => Ok(range("height", 0.0, px(x)?)),
            "height" => Ok(range("height", px(x)?, px(x)?)),
            "orientation" => Ok(Feat::Cond(keyword(x, &[("landscape", "Cond::Landscape(true)"), ("portrait", "Cond::Landscape(false)")])?)),
            "prefers-color-scheme" => Ok(Feat::Cond(keyword(x, &[("dark", "Cond::Dark(true)"), ("light", "Cond::Dark(false)")])?)),
            "prefers-reduced-motion" => Ok(Feat::Cond(keyword(x, &[("reduce", "Cond::Calm(true)"), ("no-preference", "Cond::Calm(false)")])?)),
            "hover" | "any-hover" => Ok(fixed(keyword(x, &[("hover", "yes"), ("none", "")])?)),
            "pointer" | "any-pointer" => Ok(fixed(keyword(x, &[("fine", "yes"), ("coarse", ""), ("none", "")])?)),
            "forced-colors" => Ok(fixed(keyword(x, &[("none", "yes"), ("active", "")])?)),
            _ => err_hint(*p, format!("{name} in @media is not supported yet"), like),
        },
        [(V::Ident(name), p), ..] => err_hint(*p, format!("{name} in @media is not supported yet"), like),
        _ => err_hint(at, "This @media condition cannot be read", like),
    }
}

/// Evaluates a `@supports` condition at compile time against the CSS features Recur supports.
fn eval_supports(text: &str, base: usize) -> Res<bool> {
    let whole = (base, base + text.trim_end().len().max(1));
    let mut p = Parser::new(text);
    let r = parse_supports_cond(&mut p, base, whole)?;
    p.skip_whitespace();
    if !p.is_exhausted() {
        return err(whole, "This @supports condition cannot be read");
    }
    Ok(r)
}

fn parse_supports_cond(p: &mut Parser, base: usize, whole: Pos) -> Res<bool> {
    p.skip_whitespace();
    if p.try_parse(|p| p.expect_ident_matching("not")).is_ok() {
        return Ok(!parse_supports_in_parens(p, base, whole)?);
    }
    let mut val = parse_supports_in_parens(p, base, whole)?;
    let mut op: Option<&'static str> = None;
    loop {
        p.skip_whitespace();
        if p.is_exhausted() {
            break;
        }
        let next_op = if p.try_parse(|p| p.expect_ident_matching("and")).is_ok() {
            "and"
        } else if p.try_parse(|p| p.expect_ident_matching("or")).is_ok() {
            "or"
        } else {
            return err(whole, "This @supports condition cannot be read");
        };
        if let Some(prev) = op {
            if prev != next_op {
                return err(whole, "Use parentheses to mix and and or in @supports");
            }
        }
        op = Some(next_op);
        let rhs = parse_supports_in_parens(p, base, whole)?;
        val = if next_op == "and" { val && rhs } else { val || rhs };
    }
    Ok(val)
}

fn parse_supports_in_parens(p: &mut Parser, base: usize, whole: Pos) -> Res<bool> {
    p.skip_whitespace();
    match p.next().cloned() {
        Ok(Token::ParenthesisBlock) => {
            let mut inner_res: Option<Res<bool>> = None;
            let _ = p.parse_nested_block(|p| -> Result<(), cssparser::ParseError<()>> {
                p.skip_whitespace();
                // Check if it is `(prop: val)` declaration test first.
                let is_decl = p.try_parse(|p| -> Result<String, ()> {
                    let Token::Ident(name) = p.next().map_err(|_| ())?.clone() else { return Err(()) };
                    p.expect_colon().map_err(|_| ())?;
                    Ok(name.to_string())
                });
                if let Ok(prop) = is_decl {
                    let mut vals = Vec::new();
                    read_values(p, &mut vals);
                    inner_res = Some(Ok(supports_decl(&prop, &vals)));
                    return Ok(());
                }
                let r = parse_supports_cond(p, base, whole);
                inner_res = Some(r);
                Ok(())
            });
            inner_res.unwrap_or_else(|| err(whole, "This @supports condition cannot be read"))
        }
        Ok(Token::Function(_)) => {
            let _ = p.parse_nested_block(|p| -> Result<(), cssparser::ParseError<()>> { while p.next().is_ok() {} Ok(()) });
            Ok(false)
        }
        _ => err(whole, "This @supports condition cannot be read"),
    }
}

fn supports_decl(prop: &str, vals: &[(V, Pos)]) -> bool {
    if vals.is_empty() {
        return false;
    }
    let name = if prop.starts_with("--") { prop.to_string() } else { prop.to_ascii_lowercase() };
    if name.starts_with("--") {
        return true;
    }
    fn has_var(v: &[(V, Pos)]) -> bool {
        v.iter().any(|(x, _)| match x {
            V::Func(n, args) => n == "var" || has_var(args),
            _ => false,
        })
    }
    if has_var(vals) {
        return PROPERTIES.contains(&name.as_str());
    }
    // Tailwind asks for lab before it mixes a gradient in oklab. Whoever really uses lab there gets an error.
    let lab = |a: &(V, Pos)| if a.0 == V::Ident("lab".into()) { (V::Ident("oklab".into()), a.1) } else { a.clone() };
    let vals: Vals = vals.iter().map(|(v, at)| (match v { V::Func(n, args) => V::Func(n.clone(), args.iter().map(lab).collect()), v => v.clone() }, *at)).collect();
    let known = Known { fonts: &[], keys: &[] };
    declaration(&name, (0, 0), &vals, &known, &mut Vec::new()).is_ok()
}

/// What `transition` and `animation` can change smoothly.
const MOVES: &[(&str, &str)] = &[
    ("all", "All"), ("color", "Color"), ("background", "Background"), ("background-color", "Background"), ("border-color", "BorderColor"), ("border-top-color", "BorderColor"),
    ("border-right-color", "BorderColor"), ("border-bottom-color", "BorderColor"), ("border-left-color", "BorderColor"),
    ("border-inline-color", "BorderColor"), ("border-inline-start-color", "BorderColor"), ("border-inline-end-color", "BorderColor"),
    ("border-block-color", "BorderColor"), ("border-block-start-color", "BorderColor"), ("border-block-end-color", "BorderColor"),
    ("border-width", "BorderWidth"), ("border-radius", "Radius"),
    ("outline", "Outline"), ("outline-color", "Outline"), ("outline-width", "Outline"), ("outline-offset", "Outline"), ("opacity", "Opacity"), ("transform", "Transform"),
    ("box-shadow", "Shadow"), ("accent-color", "Accent"),
    ("width", "Width"), ("height", "Height"), ("min-width", "MinWidth"), ("min-height", "MinHeight"), ("max-width", "MaxWidth"), ("max-height", "MaxHeight"),
    ("inline-size", "Width"), ("block-size", "Height"), ("min-inline-size", "MinWidth"), ("min-block-size", "MinHeight"), ("max-inline-size", "MaxWidth"), ("max-block-size", "MaxHeight"),
    ("margin", "Margin"), ("margin-top", "Margin"), ("margin-right", "Margin"), ("margin-bottom", "Margin"), ("margin-left", "Margin"),
    ("margin-inline", "Margin"), ("margin-inline-start", "Margin"), ("margin-inline-end", "Margin"), ("margin-block", "Margin"), ("margin-block-start", "Margin"), ("margin-block-end", "Margin"),
    ("padding", "Padding"), ("padding-top", "Padding"), ("padding-right", "Padding"), ("padding-bottom", "Padding"), ("padding-left", "Padding"),
    ("padding-inline", "Padding"), ("padding-inline-start", "Padding"), ("padding-inline-end", "Padding"), ("padding-block", "Padding"), ("padding-block-start", "Padding"), ("padding-block-end", "Padding"),
    ("inset", "Inset"), ("top", "Inset"), ("right", "Inset"), ("bottom", "Inset"), ("left", "Inset"),
    ("inset-inline", "Inset"), ("inset-inline-start", "Inset"), ("inset-inline-end", "Inset"), ("inset-block", "Inset"), ("inset-block-start", "Inset"), ("inset-block-end", "Inset"),
    ("gap", "Gap"), ("row-gap", "Gap"), ("column-gap", "Gap"),
    ("flex", "Flex"), ("flex-grow", "Flex"), ("flex-shrink", "Flex"), ("flex-basis", "Flex"), ("font-size", "FontSize"), ("letter-spacing", "LetterSpacing"), ("line-height", "LineHeight"),
];
fn moves(v: &(V, Pos), place: &str) -> Res<Vec<String>> {
    let V::Ident(s) = &v.0 else { return bad(v, "the name of a property, such as opacity or all") };
    if s == "border" {
        return Ok(vec!["Prop::BorderColor".into(), "Prop::BorderWidth".into()]);
    }
    if let Some(m) = MOVES.iter().find(|m| m.0 == s) {
        return Ok(vec![format!("Prop::{}", m.1)]);
    }
    let known = PROPERTIES.contains(&s.as_str()) || LATER.contains(&s.as_str());
    match closest(s, MOVES.iter().map(|m| m.0)).filter(|_| !known) {
        Some(k) => err_hint(v.1, format!("Unknown property {s} in {place}"), format!("Did you mean {k}?")),
        None => err_hint(v.1, format!("{place} cannot change {s} smoothly yet"), "Available, for example: color, background, opacity, transform, box-shadow, width, height, margin, padding and all"),
    }
}
fn millis(v: &(V, Pos)) -> Res<Option<f32>> {
    match &v.0 {
        V::Dim(n, u) if u == "s" => Ok(Some(n * 1000.0)),
        V::Dim(n, u) if u == "ms" => Ok(Some(*n)),
        V::Num(n) => err_hint(v.1, format!("{n} needs a unit for time"), format!("Such as {n}s or {n}ms")),
        V::Dim(_, u) => err_hint(v.1, format!("{u} is not a unit for time"), "Use s or ms"),
        _ => Ok(None),
    }
}
fn ease(v: &(V, Pos)) -> Res<Option<String>> {
    let b = |a: [f32; 4]| Ok(Some(format!("Ease::Bezier({}, {}, {}, {})", f(a[0]), f(a[1]), f(a[2]), f(a[3]))));
    match &v.0 {
        V::Ident(s) => match s.as_str() {
            "linear" => Ok(Some("Ease::Linear".into())),
            "ease" => b([0.25, 0.1, 0.25, 1.0]),
            "ease-in" => b([0.42, 0.0, 1.0, 1.0]),
            "ease-out" => b([0.0, 0.0, 0.58, 1.0]),
            "ease-in-out" => b([0.42, 0.0, 0.58, 1.0]),
            "step-start" => Ok(Some("Ease::Steps(1, 1)".into())),
            "step-end" => Ok(Some("Ease::Steps(1, 0)".into())),
            _ => Ok(None),
        },
        V::Func(n, a) if n == "cubic-bezier" => {
            let n: Vec<f32> = a.iter().filter_map(|x| if let V::Num(n) = x.0 { Some(n) } else { None }).collect();
            match n[..] {
                [x1, y1, x2, y2] if (0.0..=1.0).contains(&x1) && (0.0..=1.0).contains(&x2) && a.len() == 7 => b([x1, y1, x2, y2]),
                _ => err_hint(v.1, "cubic-bezier() needs 4 numbers, and the 1st and 3rd must be from 0 to 1", "Such as cubic-bezier(0.2, 0, 0, 1)"),
            }
        }
        V::Func(n, a) if n == "steps" => {
            let jump = match a.get(2) {
                None => 0,
                Some(x) => keyword(x, &[("end", "0"), ("jump-end", "0"), ("start", "1"), ("jump-start", "1"), ("jump-none", "2"), ("jump-both", "3")])?.parse().unwrap(),
            };
            match a.first() {
                Some((V::Num(n), _)) if n.fract() == 0.0 && *n >= if jump == 2 { 2.0 } else { 1.0 } && *n <= 1000.0 && matches!(a.len(), 1 | 3) => Ok(Some(format!("Ease::Steps({n}, {jump})"))),
                _ => err_hint(v.1, "steps() needs a whole number of steps", "Such as steps(8) or steps(4, jump-none)"),
            }
        }
        V::Func(n, _) if n == "linear" => err_hint(v.1, format!("{n}() is not supported yet"), "Use linear, ease, ease-in, ease-out, ease-in-out or cubic-bezier()"),
        _ => Ok(None),
    }
}
/// `transition: opacity 0.2s ease-out, transform 200ms`
fn transition(v: &[(V, Pos)], at: Pos) -> Res<Vec<String>> {
    let (mut props, mut times, mut delays, mut eases) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let made = |p: Vec<String>, t: Vec<String>, d: Vec<String>, e: Vec<String>| {
        Ok(vec![
            format!("Decl::TransitionProperty(&[{}])", p.join(", ")), format!("Decl::TransitionTime(&[{}])", t.join(", ")),
            format!("Decl::TransitionDelay(&[{}])", d.join(", ")), format!("Decl::TransitionEase(&[{}])", e.join(", ")),
        ])
    };
    if let [(V::Ident(s), _)] = v {
        if s == "none" {
            return made(vec!["Prop::All".into()], vec!["0.0".into()], vec!["0.0".into()], vec!["Ease::EASE".into()]);
        }
    }
    for part in v.split(|x| x.0 == V::Comma) {
        let (mut p, mut t, mut e) = (None, Vec::new(), None);
        for x in part {
            if let Some(ms) = millis(x)? {
                t.push(ms);
            } else if let Some(k) = ease(x)? {
                e = Some(k);
            } else if p.is_none() {
                p = Some(moves(x, "transition")?);
            } else {
                return bad(x, "the name of a property, a time and a timing, such as opacity 0.2s ease-out");
            }
        }
        if t.len() > 2 || t.is_empty() {
            return err_hint(part.first().map_or(at, |x| x.1), "transition needs a time", "Such as transition: opacity 0.2s");
        }
        if t[0] < 0.0 {
            return err(part[0].1, "The time of a transition cannot be negative");
        }
        for name in p.unwrap_or_else(|| vec!["Prop::All".into()]) {
            props.push(name);
            times.push(f(t[0]));
            delays.push(f(t.get(1).copied().unwrap_or(0.0)));
            eases.push(e.clone().unwrap_or("Ease::EASE".into()));
        }
    }
    made(props, times, delays, eases)
}
/// `animation: spin 1s linear infinite, fade 0.3s`
fn animation(v: &[(V, Pos)], at: Pos, known: &Known) -> Res<Vec<String>> {
    let mut l: [Vec<String>; 8] = Default::default();
    for part in v.split(|x| x.0 == V::Comma) {
        let mut one: [Option<String>; 8] = Default::default();
        let mut times = 0;
        for x in part {
            // A number alone says how often; without any time before it the unit was forgotten.
            let bare = matches!(x.0, V::Num(_)) && part.iter().any(|x| matches!(x.0, V::Dim(..)));
            let (i, code) = if let Some(ms) = if bare { None } else { millis(x)? } {
                times += 1;
                if times == 1 && ms < 0.0 {
                    return err(x.1, "The time of an animation cannot be negative");
                }
                (times, f(ms))
            } else if let Some(e) = ease(x)? {
                (3, e)
            } else {
                match &x.0 {
                    V::Num(_) => (4, count(x)?),
                    V::Ident(s) if s == "infinite" => (4, count(x)?),
                    V::Ident(s) if DIRECTIONS.iter().any(|d| d.0 == s) => (5, keyword(x, DIRECTIONS)?),
                    V::Ident(s) if s != "none" && FILLS.iter().any(|d| d.0 == s) => (6, keyword(x, FILLS)?),
                    V::Ident(s) if s == "running" || s == "paused" => (7, (s == "paused").to_string()),
                    V::Ident(_) | V::Str(_) => (0, keys(x, known)?),
                    _ => return bad(x, "a name, a time and a timing, such as spin 1s linear infinite"),
                }
            };
            if i > 2 && times > 2 || i > 7 || one.get(i).is_some_and(|o| o.is_some()) || times > 2 {
                return err_hint(x.1, "A value is here twice in animation", "Such as animation: spin 1s linear infinite");
            }
            one[i] = Some(code);
        }
        if one[0].is_none() {
            return err_hint(part.first().map_or(at, |x| x.1), "animation needs the name of @keyframes", "Such as animation: spin 1s linear infinite");
        }
        for (i, (o, d)) in one.into_iter().zip(["None", "0.0", "0.0", "Ease::EASE", "1.0", "0", "0", "false"]).enumerate() {
            l[i].push(o.unwrap_or(d.into()));
        }
    }
    Ok(["AnimName", "AnimTime", "AnimDelay", "AnimEase", "AnimTimes", "AnimTurn", "AnimFill", "AnimPaused"].iter().zip(l).map(|(n, l)| format!("Decl::{n}(&[{}])", l.join(", "))).collect())
}
const DIRECTIONS: &[(&str, &str)] = &[("normal", "0"), ("reverse", "1"), ("alternate", "2"), ("alternate-reverse", "3")];
const FILLS: &[(&str, &str)] = &[("none", "0"), ("backwards", "1"), ("forwards", "2"), ("both", "3")];
/// `animation-iteration-count`
fn count(v: &(V, Pos)) -> Res<String> {
    match &v.0 {
        V::Ident(s) if s == "infinite" => Ok("f32::INFINITY".into()),
        V::Num(n) if *n >= 0.0 => Ok(f(*n)),
        _ => bad(v, "a number of times, such as 3 or infinite"),
    }
}
/// The `@keyframes` with this name.
fn keys(v: &(V, Pos), known: &Known) -> Res<String> {
    let (V::Ident(s) | V::Str(s)) = &v.0 else { return bad(v, "the name of @keyframes") };
    if s == "none" {
        return Ok("None".into());
    }
    match known.keys.iter().position(|k| k == s) {
        Some(i) => Ok(format!("Some(&KF{i})")),
        None => Err((v.1, format!("Cannot find @keyframes {s}"), closest(s, known.keys.iter().map(|k| k.as_str())).map(|k| format!("Did you mean {k}?")).or(Some(format!("Add @keyframes {s} {{ ... }} to a .css file")))) ),
    }
}
fn commas<T>(v: &[(V, Pos)], at: Pos, each: impl Fn(&(V, Pos)) -> Res<T>) -> Res<Vec<T>> {
    v.split(|x| x.0 == V::Comma).map(|p| each(one(p, at)?)).collect()
}

fn declaration(name: &str, at: Pos, v: &[(V, Pos)], known: &Known, warnings: &mut Vec<(Pos, String)>) -> Res<Vec<String>> {
    let single = |d: String| Ok(vec![d]);
    let mut v = v.to_vec();
    if matches!(name, "line-height" | "opacity" | "z-index" | "order" | "flex" | "flex-grow" | "flex-shrink" | "font-weight" | "aspect-ratio") {
        for x in &mut v {
            let V::Func(n, args) = &x.0 else { continue };
            if n == "calc" {
                if let CalcVal::Num(k) = eval_calc(args, x.1)? {
                    x.0 = V::Num(k);
                }
            }
        }
    }
    let v = &v[..];
    let number = |v: &(V, Pos)| match &v.0 {
        V::Num(n) if *n >= 0.0 => Ok(f(*n)),
        _ => bad(v, "a number from 0"),
    };
    let side_of = |prefix: &str, suffix: &str| SIDES.iter().position(|s| name == format!("{prefix}{s}{suffix}"));

    match name {
        "display" => {
            let x = one(v, at)?;
            if let V::Ident(s) = &x.0 {
                if matches!(s.as_str(), "table" | "contents" | "list-item" | "inline-table" | "flow-root") {
                    return err_hint(x.1, format!("display: {s} is not supported yet"), "Available: flex, grid, block, inline, inline-block, inline-flex, inline-grid and none");
                }
            }
            single(format!("Decl::Display({})", keyword(x, DISPLAY)?))
        }
        "position" => single(format!("Decl::Position({})", keyword(one(v, at)?, &[
            ("static", "Place::Static"), ("relative", "Place::Relative"), ("absolute", "Place::Absolute"), ("fixed", "Place::Fixed"), ("sticky", "Place::Sticky"),
        ])?)),
        "top" | "right" | "bottom" | "left" => single(format!("Decl::Inset({}, {})", SIDES.iter().position(|s| *s == name).unwrap(), length(one(v, at)?, true, true)?)),
        "inset" => Ok(four(v, at, |x| length(x, true, true))?.iter().enumerate().map(|(i, l)| format!("Decl::Inset({i}, {l})")).collect()),
        "inset-inline" | "inset-block" => {
            let (a, b) = match v { [a] => (a, a), [a, b] => (a, b), _ => return err(at, format!("{name} takes 1 or 2 values")) };
            let (s0, s1) = if name == "inset-inline" { (3, 1) } else { (0, 2) };
            Ok(vec![format!("Decl::Inset({s0}, {})", length(a, true, true)?), format!("Decl::Inset({s1}, {})", length(b, true, true)?)])
        }
        "inset-inline-start" | "inset-inline-end" | "inset-block-start" | "inset-block-end" => {
            let s = match name { "inset-inline-start" => 3, "inset-inline-end" => 1, "inset-block-start" => 0, _ => 2 };
            single(format!("Decl::Inset({s}, {})", length(one(v, at)?, true, true)?))
        }
        "z-index" => match one(v, at)? {
            (V::Ident(s), _) if s == "auto" => single("Decl::ZIndex(None)".into()),
            (V::Num(n), _) if n.fract() == 0.0 && n.abs() <= 2147483647.0 => single(format!("Decl::ZIndex(Some({}))", *n as i32)),
            x => bad(x, "a whole number, such as 10, or auto"),
        },
        "opacity" => match one(v, at)? {
            (V::Num(n) | V::Pct(n), _) => single(format!("Decl::Opacity({})", f(n.clamp(0.0, 1.0)))),
            x => bad(x, "a number from 0 to 1"),
        },
        "transform" => single(transform(v, at)?),
        "box-shadow" => {
            if let [(V::Ident(s), _)] = v {
                if s == "none" {
                    return single("Decl::BoxShadow(&[])".into());
                }
            }
            let list = v.split(|x| x.0 == V::Comma).map(|p| shadow(p, at)).collect::<Res<Vec<_>>>()?;
            single(format!("Decl::BoxShadow(&[{}])", list.join(", ")))
        }
        "grid-template-columns" => single(format!("Decl::GridColumns({})", tracks(v, at)?)),
        "grid-template-rows" => single(format!("Decl::GridRows({})", tracks(v, at)?)),
        "grid-template-areas" => single(areas(v, at)?),
        "grid-auto-columns" | "grid-auto-rows" => {
            let list = v.iter().map(track).collect::<Res<Vec<_>>>()?;
            single(format!("Decl::{}(&[{}])", if name == "grid-auto-rows" { "GridAutoRows" } else { "GridAutoColumns" }, list.join(", ")))
        }
        "grid-auto-flow" => {
            let mut bits = 0;
            for x in v {
                bits |= keyword(x, &[("row", "0"), ("column", "1"), ("dense", "2")])?.parse::<u8>().unwrap();
            }
            single(format!("Decl::GridFlow({bits})"))
        }
        "grid-column" | "grid-row" => {
            let kind = if name == "grid-row" { "GridRow" } else { "GridColumn" };
            let (start, end) = match &slash(v)[..] {
                [a] => { let a = grid_line(a, at)?; let e = grid_end(&a); (a, e) }
                [a, b] => (grid_line(a, at)?, grid_line(b, at)?),
                _ => return err(at, format!("{name} takes 1 or 2 values separated by /")),
            };
            Ok(vec![format!("Decl::{kind}(0, {start})"), format!("Decl::{kind}(1, {end})")])
        }
        "grid-column-start" | "grid-column-end" | "grid-row-start" | "grid-row-end" => {
            let kind = if name.starts_with("grid-row") { "GridRow" } else { "GridColumn" };
            single(format!("Decl::{kind}({}, {})", name.ends_with("-end") as u8, grid_line(v, at)?))
        }
        "grid-area" => {
            let p = slash(v).into_iter().map(|p| grid_line(p, at)).collect::<Res<Vec<_>>>()?;
            if p.len() > 4 {
                return err(at, "grid-area takes at most 4 values");
            }
            let row = p[0].clone();
            let column = p.get(1).cloned().unwrap_or(grid_end(&row));
            let row_end = p.get(2).cloned().unwrap_or(grid_end(&row));
            let column_end = p.get(3).cloned().unwrap_or(grid_end(&column));
            Ok(vec![format!("Decl::GridRow(0, {row})"), format!("Decl::GridColumn(0, {column})"), format!("Decl::GridRow(1, {row_end})"), format!("Decl::GridColumn(1, {column_end})")])
        }
        "grid" | "grid-template" => err_hint(at, format!("The shorthand {name} is not supported yet"), "Split it into grid-template-columns, grid-template-rows and grid-template-areas"),
        "order" => match one(v, at)? {
            (V::Num(n), _) if n.fract() == 0.0 && n.abs() <= 2147483647.0 => single(format!("Decl::Order({})", *n as i32)),
            x => bad(x, "a whole number, such as -1, 0 or 2"),
        },
        "animation" => animation(v, at, known),
        "animation-name" => single(format!("Decl::AnimName(&[{}])", commas(v, at, |x| keys(x, known))?.join(", "))),
        "animation-duration" | "animation-delay" => {
            let late = name == "animation-delay";
            let list = commas(v, at, |x| match millis(x)? {
                Some(n) if n >= 0.0 || late => Ok(f(n)),
                Some(_) => err(x.1, "The time of an animation cannot be negative"),
                None => bad(x, "a time, such as 0.2s or 200ms"),
            })?;
            single(format!("Decl::{}(&[{}])", if late { "AnimDelay" } else { "AnimTime" }, list.join(", ")))
        }
        "animation-timing-function" => {
            let list = commas(v, at, |x| match ease(x)? { Some(e) => Ok(e), None => bad(x, "a timing, such as ease-out or linear") })?;
            single(format!("Decl::AnimEase(&[{}])", list.join(", ")))
        }
        "animation-iteration-count" => single(format!("Decl::AnimTimes(&[{}])", commas(v, at, count)?.join(", "))),
        "animation-direction" => single(format!("Decl::AnimTurn(&[{}])", commas(v, at, |x| keyword(x, DIRECTIONS))?.join(", "))),
        "animation-fill-mode" => single(format!("Decl::AnimFill(&[{}])", commas(v, at, |x| keyword(x, FILLS))?.join(", "))),
        "animation-play-state" => single(format!("Decl::AnimPaused(&[{}])", commas(v, at, |x| keyword(x, &[("running", "false"), ("paused", "true")]))?.join(", "))),
        "fill" | "stroke" | "stroke-width" => err_hint(at, format!("{name} cannot be changed in CSS yet"), "Write fill=\"currentColor\" or stroke=\"currentColor\" on the <svg>, then change color in CSS"),
        "justify-items" => single(format!("Decl::JustifyItems({})", keyword(one(v, at)?, ITEMS)?)),
        "justify-self" => {
            let x = one(v, at)?;
            single(if x.0 == V::Ident("auto".into()) { "Decl::JustifySelf(None)".into() } else { format!("Decl::JustifySelf(Some({}))", keyword(x, ITEMS)?) })
        }
        "place-items" | "place-content" | "place-self" => {
            let (a, b) = match v { [a] => (a, a), [a, b] => (a, b), _ => return err(at, format!("{name} takes 1 or 2 values")) };
            match name {
                "place-items" => Ok(vec![format!("Decl::AlignItems({})", keyword(a, ITEMS)?), format!("Decl::JustifyItems({})", keyword(b, ITEMS)?)]),
                "place-self" => Ok(vec![format!("Decl::AlignSelf(Some({}))", keyword(a, ITEMS)?), format!("Decl::JustifySelf(Some({}))", keyword(b, ITEMS)?)]),
                _ => Ok(vec![format!("Decl::AlignContent({})", keyword(a, CONTENT)?), format!("Decl::JustifyContent({})", keyword(b, CONTENT)?)]),
            }
        }
        "transition" => transition(v, at),
        "transition-property" => {
            if let [(V::Ident(s), _)] = v {
                if s == "none" {
                    return single("Decl::TransitionProperty(&[])".into());
                }
            }
            // Among others, a name of something that never changes smoothly, or that Recur has no way to set, does nothing.
            let idle = |x: &(V, Pos)| matches!(&x.0, V::Ident(s) if s != "all" && (s.starts_with('-') || LATER.contains(&s.as_str()) || matches!(s.as_str(), "display" | "pointer-events")));
            let list = v.split(|x| x.0 == V::Comma).filter(|p| !matches!(p, [x] if idle(x))).map(|p| moves(one(p, at)?, "transition")).collect::<Res<Vec<_>>>()?.concat();
            if list.is_empty() {
                moves(&v[0], "transition")?;
            }
            single(format!("Decl::TransitionProperty(&[{}])", list.join(", ")))
        }
        "transition-duration" | "transition-delay" => {
            let late = name == "transition-delay";
            let list = commas(v, at, |x| match millis(x)? {
                Some(n) if n >= 0.0 || late => Ok(f(n)),
                Some(_) => err(x.1, "The time of a transition cannot be negative"),
                None => bad(x, "a time, such as 0.2s or 200ms"),
            })?;
            single(format!("Decl::{}(&[{}])", if late { "TransitionDelay" } else { "TransitionTime" }, list.join(", ")))
        }
        "transition-timing-function" => {
            let list = commas(v, at, |x| match ease(x)? { Some(e) => Ok(e), None => bad(x, "a timing, such as ease-out or linear") })?;
            single(format!("Decl::TransitionEase(&[{}])", list.join(", ")))
        }
        "pointer-events" => single(format!("Decl::PointerEvents({})", keyword(one(v, at)?, &[("auto", "true"), ("none", "false")])?)),
        "overscroll-behavior" => single(format!("Decl::ScrollStays({})", keyword(one(v, at)?, &[("auto", "false"), ("contain", "true"), ("none", "true")])?)),
        "user-select" => single(format!("Decl::UserSelect({})", keyword(one(v, at)?, &[("auto", "Select::Auto"), ("none", "Select::None"), ("text", "Select::Text"), ("all", "Select::All")])?)),
        "app-region" => single(format!("Decl::Region({})", keyword(one(v, at)?, &[("none", "0"), ("drag", "1"), ("no-drag", "2")])?)),
        // Only a hint for browsers; there is nothing to prepare here.
        "will-change" => Ok(Vec::new()),
        // Letters are always drawn this way.
        "-webkit-font-smoothing" | "-moz-osx-font-smoothing" if matches!(v, [(V::Ident(s), _)] if s == "antialiased" || s == "grayscale") => Ok(Vec::new()),
        "flex-direction" => single(format!("Decl::FlexDirection({})", keyword(one(v, at)?, DIRECTION)?)),
        "flex-wrap" => single(format!("Decl::FlexWrap({})", keyword(one(v, at)?, WRAP)?)),
        "flex-flow" => {
            let mut out = Vec::new();
            for x in v {
                match keyword(x, DIRECTION) {
                    Ok(d) => out.push(format!("Decl::FlexDirection({d})")),
                    Err(_) => out.push(format!("Decl::FlexWrap({})", keyword(x, WRAP)?)),
                }
            }
            Ok(out)
        }
        "justify-content" => single(format!("Decl::JustifyContent({})", keyword(one(v, at)?, CONTENT)?)),
        "align-content" => single(format!("Decl::AlignContent({})", keyword(one(v, at)?, CONTENT)?)),
        "align-items" => single(format!("Decl::AlignItems({})", keyword(one(v, at)?, ITEMS)?)),
        "align-self" => {
            let x = one(v, at)?;
            single(if x.0 == V::Ident("auto".into()) { "Decl::AlignSelf(None)".into() } else { format!("Decl::AlignSelf(Some({}))", keyword(x, ITEMS)?) })
        }
        "flex" => {
            let made = |g: &str, s: &str, b: &str| Ok(vec![format!("Decl::FlexGrow({g})"), format!("Decl::FlexShrink({s})"), format!("Decl::FlexBasis({b})")]);
            match v {
                [(V::Ident(s), _)] if s == "none" => made("0.0", "0.0", "Len::Auto"),
                [(V::Ident(s), _)] if s == "auto" => made("1.0", "1.0", "Len::Auto"),
                [g @ (V::Num(_), _)] => made(&number(g)?, "1.0", "Len::Pct(0.0)"),
                [b] => made("1.0", "1.0", &length(b, true, false)?),
                [g, s @ (V::Num(n), _)] if *n != 0.0 => made(&number(g)?, &number(s)?, "Len::Pct(0.0)"),
                [g, b] => made(&number(g)?, "1.0", &length(b, true, false)?),
                [g, s, b] => made(&number(g)?, &number(s)?, &length(b, true, false)?),
                _ => err(at, "flex takes at most 3 values"),
            }
        }
        "flex-grow" => single(format!("Decl::FlexGrow({})", number(one(v, at)?)?)),
        "flex-shrink" => single(format!("Decl::FlexShrink({})", number(one(v, at)?)?)),
        "flex-basis" => single(format!("Decl::FlexBasis({})", length(one(v, at)?, true, false)?)),
        "gap" => {
            let (r, c) = match v { [a] => (a, a), [a, b] => (a, b), _ => return err(at, "gap takes 1 or 2 values") };
            Ok(vec![format!("Decl::RowGap({})", length(r, false, false)?), format!("Decl::ColumnGap({})", length(c, false, false)?)])
        }
        "row-gap" => single(format!("Decl::RowGap({})", length(one(v, at)?, false, false)?)),
        "column-gap" => single(format!("Decl::ColumnGap({})", length(one(v, at)?, false, false)?)),
        "width" | "height" | "min-width" | "min-height" | "inline-size" | "block-size" | "min-inline-size" | "min-block-size" => {
            let k = match name { "width" | "inline-size" => "Width", "height" | "block-size" => "Height", "min-width" | "min-inline-size" => "MinWidth", _ => "MinHeight" };
            let x = one(v, at)?;
            single(if !name.starts_with("min") && x.0 == V::Ident("fit-content".into()) { format!("Decl::{k}(Len::Fit)") } else { format!("Decl::{k}({})", length(x, true, false)?) })
        }
        "max-width" | "max-height" | "max-inline-size" | "max-block-size" => {
            let k = if matches!(name, "max-width" | "max-inline-size") { "MaxWidth" } else { "MaxHeight" };
            let x = one(v, at)?;
            single(if x.0 == V::Ident("none".into()) { format!("Decl::{k}(Len::Auto)") } else { format!("Decl::{k}({})", length(x, false, false)?) })
        }
        "margin" => Ok(four(v, at, |x| length(x, true, true))?.iter().enumerate().map(|(i, l)| format!("Decl::Margin({i}, {l})")).collect()),
        "margin-inline" | "margin-block" => {
            let (a, b) = match v { [a] => (a, a), [a, b] => (a, b), _ => return err(at, format!("{name} takes 1 or 2 values")) };
            let (s0, s1) = if name == "margin-inline" { (3, 1) } else { (0, 2) };
            Ok(vec![format!("Decl::Margin({s0}, {})", length(a, true, true)?), format!("Decl::Margin({s1}, {})", length(b, true, true)?)])
        }
        "margin-inline-start" | "margin-inline-end" | "margin-block-start" | "margin-block-end" => {
            let s = match name { "margin-inline-start" => 3, "margin-inline-end" => 1, "margin-block-start" => 0, _ => 2 };
            single(format!("Decl::Margin({s}, {})", length(one(v, at)?, true, true)?))
        }
        "padding" => Ok(four(v, at, |x| length(x, false, false))?.iter().enumerate().map(|(i, l)| format!("Decl::Padding({i}, {l})")).collect()),
        "padding-inline" | "padding-block" => {
            let (a, b) = match v { [a] => (a, a), [a, b] => (a, b), _ => return err(at, format!("{name} takes 1 or 2 values")) };
            let (s0, s1) = if name == "padding-inline" { (3, 1) } else { (0, 2) };
            Ok(vec![format!("Decl::Padding({s0}, {})", length(a, false, false)?), format!("Decl::Padding({s1}, {})", length(b, false, false)?)])
        }
        "padding-inline-start" | "padding-inline-end" | "padding-block-start" | "padding-block-end" => {
            let s = match name { "padding-inline-start" => 3, "padding-inline-end" => 1, "padding-block-start" => 0, _ => 2 };
            single(format!("Decl::Padding({s}, {})", length(one(v, at)?, false, false)?))
        }
        "border" => border_side(v, &[0, 1, 2, 3]),
        "border-inline" => border_side(v, &[3, 1]),
        "border-inline-start" => border_side(v, &[3]),
        "border-inline-end" => border_side(v, &[1]),
        "border-block" => border_side(v, &[0, 2]),
        "border-block-start" => border_side(v, &[0]),
        "border-block-end" => border_side(v, &[2]),
        "border-width" => Ok(four(v, at, border_width)?.iter().enumerate().map(|(i, l)| format!("Decl::BorderWidth({i}, {l})")).collect()),
        "border-inline-width" | "border-block-width" => {
            let (s, e) = if name == "border-inline-width" { (3, 1) } else { (0, 2) };
            let (a, b) = match v { [a] => (a, a), [a, b] => (a, b), _ => return err(at, format!("{name} takes 1 or 2 values")) };
            Ok(vec![format!("Decl::BorderWidth({s}, {})", border_width(a)?), format!("Decl::BorderWidth({e}, {})", border_width(b)?)])
        }
        "border-inline-start-width" | "border-inline-end-width" | "border-block-start-width" | "border-block-end-width" => {
            let i = match name { "border-inline-start-width" => 3, "border-inline-end-width" => 1, "border-block-start-width" => 0, _ => 2 };
            single(format!("Decl::BorderWidth({i}, {})", border_width(one(v, at)?)?))
        }
        "border-style" => Ok(four(v, at, border_style)?.iter().enumerate().map(|(i, l)| format!("Decl::BorderStyle({i}, {l})")).collect()),
        "border-inline-style" | "border-block-style" => {
            let (s, e) = if name == "border-inline-style" { (3, 1) } else { (0, 2) };
            let (a, b) = match v { [a] => (a, a), [a, b] => (a, b), _ => return err(at, format!("{name} takes 1 or 2 values")) };
            Ok(vec![format!("Decl::BorderStyle({s}, {})", border_style(a)?), format!("Decl::BorderStyle({e}, {})", border_style(b)?)])
        }
        "border-inline-start-style" | "border-inline-end-style" | "border-block-start-style" | "border-block-end-style" => {
            let i = match name { "border-inline-start-style" => 3, "border-inline-end-style" => 1, "border-block-start-style" => 0, _ => 2 };
            single(format!("Decl::BorderStyle({i}, {})", border_style(one(v, at)?)?))
        }
        "border-color" => Ok(four(v, at, border_paint)?.iter().enumerate().map(|(i, l)| format!("Decl::BorderColor({i}, {l})")).collect()),
        "border-inline-color" | "border-block-color" => {
            let (a, b) = match v { [a] => (a, a), [a, b] => (a, b), _ => return err(at, format!("{name} takes 1 or 2 values")) };
            let (s0, s1) = if name == "border-inline-color" { (3, 1) } else { (0, 2) };
            Ok(vec![format!("Decl::BorderColor({s0}, {})", border_paint(a)?), format!("Decl::BorderColor({s1}, {})", border_paint(b)?)])
        }
        "border-inline-start-color" | "border-inline-end-color" | "border-block-start-color" | "border-block-end-color" => {
            let s = match name { "border-inline-start-color" => 3, "border-inline-end-color" => 1, "border-block-start-color" => 0, _ => 2 };
            single(format!("Decl::BorderColor({s}, {})", border_paint(one(v, at)?)?))
        }
        "border-radius" => {
            if let Some(x) = v.iter().find(|x| x.0 == V::Slash) {
                return err(x.1, "Elliptical corners ( / ) are not supported yet");
            }
            if let Some(x) = v.iter().find(|x| matches!(x.0, V::Pct(_))) {
                return err_hint(x.1, "% in border-radius is not supported yet", "For a circle or a pill shape, use 999px");
            }
            Ok(four(v, at, |x| pixels(x, false))?.iter().enumerate().map(|(i, l)| format!("Decl::Radius({i}, {})", f(*l))).collect())
        }
        "border-top-left-radius" | "border-top-right-radius" | "border-bottom-right-radius" | "border-bottom-left-radius"
        | "border-start-start-radius" | "border-start-end-radius" | "border-end-end-radius" | "border-end-start-radius" => {
            let i = match name {
                "border-top-left-radius" | "border-start-start-radius" => 0,
                "border-top-right-radius" | "border-start-end-radius" => 1,
                "border-bottom-right-radius" | "border-end-end-radius" => 2,
                _ => 3,
            };
            single(format!("Decl::Radius({i}, {})", f(pixels(one(v, at)?, false)?)))
        }
        "background-color" => single(format!("Decl::Background({})", solid(one(v, at)?)?)),
        "background" | "background-image" => {
            // Layers from the top down. Only the last can have a plain colour, which lies below all.
            let (mut plain, mut list) = ("0x00000000".to_string(), Vec::new());
            let layers: Vec<&[(V, Pos)]> = v.split(|x| x.0 == V::Comma).collect();
            for (i, l) in layers.iter().enumerate() {
                if l.is_empty() {
                    return err(at, format!("There is an extra comma in {name}"));
                }
                for (k, x) in l.iter().enumerate() {
                    if let Some(g) = gradient(x)? {
                        if l[..k].iter().any(|x| matches!(x.0, V::Func(ref n, _) if n.ends_with("gradient"))) {
                            return err_hint(x.1, "Separate the gradients with commas", "Such as linear-gradient(...), linear-gradient(...)");
                        }
                        list.push(g);
                        continue;
                    }
                    match &x.0 {
                        V::Url(_) => return err_hint(x.1, "Background images are not supported yet", "Place an <img> under the content with position: absolute"),
                        V::Ident(s) if s == "none" => {}
                        V::Slash => return err(x.1, "The size of a background cannot be set yet"),
                        V::Ident(s) if matches!(s.as_str(), "repeat" | "no-repeat" | "repeat-x" | "repeat-y" | "center" | "top" | "left" | "right" | "bottom" | "cover" | "contain" | "fixed" | "scroll" | "local" | "border-box" | "padding-box" | "content-box" | "text") => {
                            return err_hint(x.1, format!("{s} in a background is not supported yet"), "A gradient always fills the whole box. To fill only a part, use a box inside it");
                        }
                        _ if name == "background-image" => return bad(x, "linear-gradient(...), radial-gradient(...) or conic-gradient(...)"),
                        _ if l.len() > 1 && !list.is_empty() && k > 0 && matches!(x.0, V::Num(_) | V::Dim(..) | V::Pct(_)) => return err(x.1, "The position of a background cannot be set yet"),
                        _ if plain != "0x00000000" => return err(x.1, "A background can only have one plain color"),
                        _ => {
                            plain = solid(x)?;
                            if i + 1 < layers.len() {
                                return err_hint(x.1, "The plain color must be the last layer", "Such as background: linear-gradient(...), white");
                            }
                        }
                    }
                }
            }
            let shades = format!("Decl::Gradients(&[{}])", list.join(", "));
            Ok(if name == "background" { vec![format!("Decl::Background({plain})"), shades] } else { vec![shades] })
        }
        "accent-color" => single(format!("Decl::Accent({})", solid(one(v, at)?)?)),
        "color" => single(format!("Decl::Color({})", solid(one(v, at)?)?)),
        "font-size" => {
            let x = one(v, at)?;
            if matches!(x.0, V::Dim(_, ref u) if u == "em") || matches!(x.0, V::Pct(_)) {
                return err_hint(x.1, "em and % in font-size are not supported yet", "Use px or rem");
            }
            single(format!("Decl::FontSize({})", f(pixels(x, false)?)))
        }
        "font-weight" => single(format!("Decl::FontWeight({})", font_weight(v, at)?)),
        "font-family" => {
            let known = families(known.fonts);
            let mut names: Vec<(String, Pos)> = Vec::new();
            for part in v.split(|x| x.0 == V::Comma) {
                let words: Option<Vec<&str>> = part.iter().map(|x| match &x.0 { V::Ident(s) | V::Str(s) => Some(s.as_str()), _ => None }).collect();
                match (words, part.first()) {
                    (Some(w), Some(p)) => names.push((w.join(" "), (p.1 .0, part.last().unwrap().1 .1))),
                    (_, Some(p)) => return bad(p, "the name of a font"),
                    _ => return err(at, "There is an extra comma in font-family"),
                }
            }
            for (n, p) in &names {
                if let Some(i) = known.iter().position(|k| k.eq_ignore_ascii_case(n)) {
                    return single(format!("Decl::FontFamily({})", i + 1));
                }
                if matches!(n.to_ascii_lowercase().as_str(), "sans-serif" | "system-ui" | "ui-sans-serif" | "sarabun") {
                    return single("Decl::FontFamily(0)".into());
                }
                warnings.push((*p, format!("There is no font file for {n}, so the next name is used (add it with @font-face)")));
            }
            warnings.clear();
            err_hint(names[0].1, format!("The font {} is not available", names[0].0), "Add the font file with @font-face, or use sans-serif (Sarabun, which comes with Recur)")
        }
        "line-height" => {
            let x = one(v, at)?;
            single(format!("Decl::LineHeight({})", match &x.0 {
                V::Ident(s) if s == "normal" => "LineHeight::Normal".into(),
                V::Num(n) if *n >= 0.0 => format!("LineHeight::Times({})", f(*n)),
                V::Pct(_) => return err_hint(x.1, "% in line-height is not supported yet", "Use a plain number, such as 1.5"),
                _ => format!("LineHeight::Px({})", f(pixels(x, false)?)),
            }))
        }
        "outline" => {
            // Leaving a part out resets it, as in CSS.
            let (mut width, mut style, mut paint) = (3.0, "BorderStyle::None".to_string(), "BorderPaint::Current".to_string());
            for x in v {
                match &x.0 {
                    V::Num(_) | V::Dim(..) => width = pixels(x, false)?,
                    V::Ident(s) if matches!(s.as_str(), "none" | "solid" | "auto" | "dashed" | "dotted" | "double" | "groove" | "ridge" | "inset" | "outset") => style = outline_style(x)?,
                    V::Func(n, _) if n == "calc" => width = pixels(x, false)?,
                    _ => paint = border_paint(x)?,
                }
            }
            Ok(vec![format!("Decl::OutlineWidth({})", f(width)), format!("Decl::OutlineStyle({style})"), format!("Decl::OutlineColor({paint})")])
        }
        "outline-width" => single(format!("Decl::OutlineWidth({})", border_width(one(v, at)?)?)),
        "outline-style" => single(format!("Decl::OutlineStyle({})", outline_style(one(v, at)?)?)),
        "outline-color" => single(format!("Decl::OutlineColor({})", border_paint(one(v, at)?)?)),
        "outline-offset" => single(format!("Decl::OutlineOffset({})", f(pixels(one(v, at)?, true)?))),
        "object-fit" => single(format!("Decl::ObjectFit({})", keyword(one(v, at)?, &[
            ("fill", "Fit::Fill"), ("contain", "Fit::Contain"), ("cover", "Fit::Cover"), ("none", "Fit::None"), ("scale-down", "Fit::ScaleDown"),
        ])?)),
        "aspect-ratio" => {
            let positive = |x: &(V, Pos)| match &x.0 {
                V::Num(n) if *n > 0.0 => Ok(*n),
                V::Num(_) => err(x.1, "aspect-ratio must be greater than 0"),
                _ => bad(x, "a ratio, such as 16 / 9, 1.5 or auto"),
            };
            match v {
                [(V::Ident(s), _)] if s.eq_ignore_ascii_case("auto") => single("Decl::AspectRatio(None)".into()),
                [a] => single(format!("Decl::AspectRatio(Some({}))", f(positive(a)?))),
                [a, (V::Slash, _), b] => single(format!("Decl::AspectRatio(Some({}))", f(positive(a)? / positive(b)?))),
                [] => err(at, "There is no value"),
                [x, ..] => bad(x, "a ratio, such as 16 / 9, 1.5 or auto"),
            }
        }
        "visibility" => single(format!("Decl::Visible({})", keyword(one(v, at)?, &[("visible", "true"), ("hidden", "false")])?)),
        "list-style" | "list-style-type" => single(format!("Decl::ListStyle({})", keyword(one(v, at)?, &[("none", "Marker::None"), ("disc", "Marker::Disc"), ("decimal", "Marker::Decimal")])?)),
        "font-style" => single(format!("Decl::Italic({})", keyword(one(v, at)?, &[("normal", "false"), ("italic", "true"), ("oblique", "true")])?)),
        "text-decoration" | "text-decoration-line" => {
            let mut bits = 0;
            for x in v {
                match &x.0 {
                    V::Ident(s) if s == "none" => bits = 0,
                    V::Ident(s) if s == "underline" => bits |= 1,
                    V::Ident(s) if s == "line-through" => bits |= 2,
                    _ => return err_hint(x.1, format!("The value {} cannot be used here", show(&x.0)), "Available: underline, line-through and none"),
                }
            }
            single(format!("Decl::Decoration({bits})"))
        }
        "overflow-wrap" | "word-wrap" => single(format!("Decl::BreakWord({})", keyword(one(v, at)?, &[("normal", "Cut::Never"), ("break-word", "Cut::BreakWord"), ("anywhere", "Cut::Anywhere")])?)),
        "resize" => {
            // Fields cannot be dragged larger, so `none` is already true.
            let x = one(v, at)?;
            if x.0 == V::Ident("none".into()) { Ok(Vec::new()) } else { err_hint(x.1, "A field cannot be resized with the mouse yet", "Use rows on the <textarea>, or set height") }
        }
        "letter-spacing" => {
            let x = one(v, at)?;
            match &x.0 {
                V::Dim(n, u) if u == "em" => single(format!("Decl::LetterEm({})", f(*n))),
                V::Ident(s) if s == "normal" => single("Decl::LetterSpacing(0.0)".into()),
                _ => single(format!("Decl::LetterSpacing({})", f(pixels(x, true)?))),
            }
        }
        "text-align" => single(format!("Decl::TextAlign({})", keyword(one(v, at)?, &[
            ("left", "TextAlign::Left"), ("center", "TextAlign::Center"), ("right", "TextAlign::Right"), ("start", "TextAlign::Left"), ("end", "TextAlign::Right"),
        ])?)),
        "text-transform" => single(format!("Decl::TextTransform({})", keyword(one(v, at)?, &[
            ("none", "TextTransform::None"), ("uppercase", "TextTransform::Uppercase"), ("lowercase", "TextTransform::Lowercase"), ("capitalize", "TextTransform::Capitalize"),
        ])?)),
        "text-overflow" => single(format!("Decl::Ellipsis({})", keyword(one(v, at)?, &[("clip", "false"), ("ellipsis", "true")])?)),
        "text-shadow" => {
            if let [(V::Ident(s), _)] = v {
                if s.eq_ignore_ascii_case("none") {
                    return single("Decl::TextShadow(&[])".into());
                }
            }
            let list = v.split(|x| x.0 == V::Comma).map(|p| text_shadow(p, at)).collect::<Res<Vec<_>>>()?;
            single(format!("Decl::TextShadow(&[{}])", list.join(", ")))
        }
        "white-space" => single(format!("Decl::WhiteSpace({})", keyword(one(v, at)?, &[
            ("normal", "WhiteSpace::Normal"), ("nowrap", "WhiteSpace::NoWrap"), ("pre", "WhiteSpace::Pre"), ("pre-wrap", "WhiteSpace::PreWrap"), ("pre-line", "WhiteSpace::PreLine"),
        ])?)),
        "overflow" => {
            let (x, y) = match v { [a] => (a, a), [a, b] => (a, b), _ => return err(at, "overflow takes 1 or 2 values") };
            Ok(vec![format!("Decl::OverflowX({})", keyword(x, OVERFLOW)?), format!("Decl::OverflowY({})", keyword(y, OVERFLOW)?)])
        }
        "overflow-x" => single(format!("Decl::OverflowX({})", keyword(one(v, at)?, OVERFLOW)?)),
        "overflow-y" => single(format!("Decl::OverflowY({})", keyword(one(v, at)?, OVERFLOW)?)),
        "box-sizing" => single(format!("Decl::BorderBox({})", keyword(one(v, at)?, &[("border-box", "true"), ("content-box", "false")])?)),
        "cursor" => single(format!("Decl::Cursor({})", keyword(one(v, at)?, &[
            ("default", "Cursor::Default"), ("auto", "Cursor::Auto"), ("grab", "Cursor::Grab"), ("grabbing", "Cursor::Grabbing"), ("col-resize", "Cursor::ColResize"), ("ew-resize", "Cursor::ColResize"),
            ("row-resize", "Cursor::RowResize"), ("ns-resize", "Cursor::RowResize"), ("pointer", "Cursor::Pointer"), ("text", "Cursor::Text"), ("move", "Cursor::Move"), ("not-allowed", "Cursor::NotAllowed"),
        ])?)),
        _ => {
            if let Some(i) = side_of("margin-", "") {
                return single(format!("Decl::Margin({i}, {})", length(one(v, at)?, true, true)?));
            }
            if let Some(i) = side_of("padding-", "") {
                return single(format!("Decl::Padding({i}, {})", length(one(v, at)?, false, false)?));
            }
            if let Some(i) = side_of("border-", "") {
                return border_side(v, &[i]);
            }
            if let Some(i) = side_of("border-", "-width") {
                return single(format!("Decl::BorderWidth({i}, {})", border_width(one(v, at)?)?));
            }
            if let Some(i) = side_of("border-", "-color") {
                return single(format!("Decl::BorderColor({i}, {})", border_paint(one(v, at)?)?));
            }
            if let Some(i) = side_of("border-", "-style") {
                return single(format!("Decl::BorderStyle({i}, {})", border_style(one(v, at)?)?));
            }
            if LATER.contains(&name) || name.starts_with('-') {
                return err(at, format!("{name} is not supported yet"));
            }
            match closest(name, PROPERTIES.iter().copied()) {
                Some(k) => err_hint(at, format!("Unknown property {name}"), format!("Did you mean {k}?")),
                None => err(at, format!("Unknown property {name}")),
            }
        }
    }
}
