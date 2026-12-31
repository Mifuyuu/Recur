//! Everything unsupported must be reported, on the right line, with words that help.
use recur_compiler::compile;
use recur_compiler::diag::Level;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

struct Report {
    errors: Vec<(usize, String)>,
    warnings: Vec<(usize, String)>,
    rust: String,
}

fn run(app: &str, css: &str) -> Report {
    static N: AtomicU32 = AtomicU32::new(0);
    let dir: PathBuf = std::env::temp_dir().join(format!("recur-errors-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("recur.json"), "{}").unwrap();
    std::fs::write(dir.join("src/App.tsx"), app).unwrap();
    std::fs::write(dir.join("src/app.css"), css).unwrap();
    let (diags, rust) = match compile(&dir) {
        Ok(o) => (o.warnings, o.code),
        Err(f) => (f.diags, String::new()),
    };
    let mut r = Report { errors: vec![], warnings: vec![], rust };
    for d in diags {
        let src = std::fs::read_to_string(&d.file).unwrap();
        let line = d.position(&src).0;
        // The rendered form must never panic, whatever the text.
        let shown = d.render(&src, &dir);
        if d.level == Level::Error { r.errors.push((line, shown)) } else { r.warnings.push((line, shown)) }
    }
    std::fs::remove_dir_all(&dir).unwrap();
    r
}

/// `body` starts on line 4.
fn app(body: &str) -> String {
    format!("import {{ useState }} from \"recur\";\nimport \"./app.css\";\nexport default function App() {{\n{body}\n}}\n")
}

#[track_caller]
fn error(source: &str, css: &str, line: usize, words: &str) {
    let r = run(source, css);
    assert!(r.errors.iter().any(|(l, m)| *l == line && m.contains(words)), "wanted {words:?} on line {line}, got {:#?}", r.errors);
}

#[test]
fn code_that_is_not_supported() {
    for (body, line, words) in [
        ("return <img src=\"a.png\" />;", 4, "must be an imported image"),
        ("return <img src=\"https://x.com/a.png\" />;", 4, "needs the permission network:https://x.com"),
        ("return <img />;", 4, "<img> needs src"),
        ("return <video />;", 4, "<video> is not supported yet"),
        ("return <input type=\"number\" />;", 4, "type=\"number\" is not supported yet"),
        ("return <input type=\"checkbox\" value=\"x\" placeholder=\"y\" />;", 4, "placeholder"),
        ("return <input checked={true} />;", 4, "A text field has no checked"),
        ("return <input>x</input>;", 4, "input"),
        ("return <input ref={1} />;", 4, "ref must come from useRef"),
        ("return <div htmlFor=\"x\">a</div>;", 4, "It only works on <label>"),
        ("return <hr>x</hr>;", 4, "<hr> cannot have anything in it"),
        ("return <input type=\"radio\" defaultValue=\"x\" />;", 4, "A radio button has no defaultValue"),
        ("return <input type=\"range\" checked={true} />;", 4, "has no checked"),
        ("return <p onChange={() => {}}>a</p>;", 4, "onChange"),
        ("return <input onChange={(e) => console.log(e.key)} />;", 4, ".key"),
        ("return <input onKeyDown={(e) => console.log(e.clientX)} />;", 4, ".clientX of an event is not supported yet"),
        ("return <select></select>;", 4, "Use Select from recur/ui"),
        ("return <divv>x</divv>;", 4, "Did you mean div"),
        ("return <div style={{ padding: 8 }}>x</div>;", 4, "padding in style is not supported yet"),
        ("return <div style={{ widt: 8 }}>x</div>;", 4, "Did you mean width"),
        ("return <div style={{ width: \"4em\" }}>x</div>;", 4, "width cannot be \"4em\" here"),
        ("return <div style={{ color: \"rde\" }}>x</div>;", 4, "is not a color"),
        ("return <div style={{ opacity: \"1\" }}>x</div>;", 4, "Use a number"),
        ("const s = { width: 8 }; return <div style={s}>x</div>;", 4, "written right there"),
        ("return <div role=\"buton\">x</div>;", 4, "This role is not supported yet"),
        ("return <div class=\"a\">x</div>;", 4, "Use className"),
        ("return <div title=\"x\">x</div>;", 4, "title on <div> is not supported yet"),
        ("return <div onDragStart={() => {}}>x</div>;", 4, "onDragStart on <div> is not supported yet"),
        ("return <div onScroll={(e) => console.log(e.clientX)}>x</div>;", 4, ".clientX of an event is not supported yet"),
        ("const p = 1;\nreturn <div {...p}>x</div>;", 5, "{...props}"),
        ("const [a, setA] = useState(0);\nsetA(1);\nreturn <p>{a}</p>;", 5, "while rendering"),
        ("const [a, setA] = useState([]);\nreturn <p>{a.length}</p>;", 4, "the empty list holds"),
        ("if (true) {\n const [a] = useState(0);\n}\nreturn <p>x</p>;", 5, "at the top level of the component"),
        ("const n = 0;\nreturn <button onClick={() => { n = 1; }}>x</button>;", 5, "not declared with let"),
        ("const [n, setN] = useState(0);\nreturn <button onClick={() => n++}>x</button>;", 5, "call its setter"),
        ("const o = { a: 1 };\nreturn <button onClick={() => { o.a = 2; }}>x</button>;", 5, "{ ...item, done: true }"),
        ("const a = [1];\nreturn <button onClick={() => { a[0] = 2; }}>x</button>;", 5, "items.map"),
        ("for (const x in [1, 2]) {}\nreturn null;", 4, "for...in expects an object"),
        ("for (const x of 5) {}\nreturn null;", 4, "Cannot loop over number"),
        ("break;\nreturn null;", 4, "only works inside a loop"),
        ("a: while (true) { break a; }\nreturn null;", 4, "is not supported yet"),
        ("let x;\nreturn null;", 4, "needs a type"),
        ("let x = null;\nreturn null;", 4, "string | null"),
        ("const a = [1, 2];\nconst b = a[0] + 1;\nreturn null;", 5, "number | undefined, so it may have no value"),
        ("const o = { a: 1 };\nreturn <p>{o[\"b\"]}</p>;", 5, "has no b"),
        ("const n: string | null = \"\";\nreturn <p>{n.length}</p>;", 5, "Check it first with if (value !== null)"),
        ("const n: number | null = 0;\nconst t = \"\";\nreturn <div>{t && n && <p>x</p>}</div>;", 6, "would show a 0"),
        ("const n: string | undefined = \"\";\nconst m: string | null = n;\nreturn null;", 5, "value ?? null"),
        ("const n: string | null | undefined = \"\";\nconst m = n === null;\nreturn null;", 5, "== null"),
        ("const n = 1;\nconst m = n === null;\nreturn null;", 5, "can never be null"),
        ("const n = 1;\nconst m = n ?? 2;\nreturn null;", 5, "always has a value"),
        ("const n = \"a\";\nconst m = n?.length;\nreturn null;", 5, "Use . instead"),
        // What was checked may be something else when the function runs.
        ("let n: string | null = \"a\";\nconst f = () => { if (n !== null) { [1].forEach(() => { const l = n.length; }); } };\nn = null;\nreturn null;", 5, "string | null, so it may have no value"),
        ("let n: string | null = \"a\";\nif (n === null) return null;\nfor (let i = 0; i < 2; i++) {\n const l = n.length;\n n = null;\n}\nreturn null;", 7, "string | null, so it may have no value"),
        ("switch (1) {\n case 1: console.log(1);\n case 2: console.log(2);\n}\nreturn null;", 5, "has no break"),
        ("switch ([1]) {}\nreturn null;", 4, "Cannot switch on"),
        ("const a = [1, 2];\nreturn <button onClick={() => a.push(3)}>x</button>;", 5, "Use [...items, x]"),
        ("const a = [2, 1].sort();\nreturn null;", 4, "(a, b) => a - b"),
        ("const a = [2, 1];\nconst b = a.sort((x, y) => x - y);\nreturn null;", 5, "toSorted"),
        ("return <p>{1 == 1 ? \"a\" : \"b\"}</p>;", 4, "Use === instead of =="),
        ("return <p>{1 === \"1\" ? \"a\" : \"b\"}</p>;", 4, "can never be equal"),
        ("const n = 3;\nreturn <div>{n && <p>x</p>}</div>;", 5, "must be boolean, but it is number"),
        ("return <p>{true}</p>;", 4, "true/false shows nothing"),
        ("const o = { a: 1 };\nreturn <p>{o}</p>;", 5, "{ a: number } cannot be shown"),
        ("const o = { name: 1 };\nreturn <p>{o.nmae}</p>;", 5, "Did you mean name"),
        ("const cuont = 1;\nreturn <p>{count}</p>;", 5, "Did you mean cuont"),
        ("const x: { a: number; a: number } = { a: 1 };\nreturn null;", 4, "a is here twice"),
        ("const x: any = 1;\nreturn null;", 4, "any"),
        ("const x: null = null;\nreturn null;", 4, "null and undefined"),
        ("const x: number = null;\nreturn null;", 4, "add | null"),
        ("const x: string = 1;\nreturn null;", 4, "must be string, but it is number"),
        ("fetch(\"x\");\nreturn null;", 4, "There is no fetch"),
        ("useEffect(() => {}, []);\nreturn null;", 4, "useEffect"),
        ("const r = useRef(0);\nreturn null;", 4, "useRef"),
        ("setTimeout(() => {}, 1);\nreturn null;", 4, "setTimeout"),
        ("return <button onClick={console.log(\"x\")}>x</button>;", 4, "calls the function right away"),
        ("return <p>&foo;</p>;", 4, "&foo;"),
        ("return <Nope />;", 4, "Cannot find the component Nope"),
        ("const f = (n) => n;\nreturn null;", 4, "needs a type"),
        ("const s = \"a\"?.length;\nreturn null;", 4, "?."),
        ("return <p>{", 5, "Syntax error"),
        ("const a = Math.fround(1);\nreturn null;", 4, "Math.fround"),
        ("const x = 5;", 3, "must return JSX on every path"),
    ] {
        error(&app(body), "", line, words);
    }
}

#[test]
fn components_and_files() {
    let row = "function Row({ title, size = 1 }: { title: string; size?: number }) {\n  return <p>{title}{size}</p>;\n}\nexport default function App() {\n";
    error(&format!("{row}  return <Row />;\n}}"), "", 5, "is missing title");
    error(&format!("{row}  return <Row title={{1}} />;\n}}"), "", 5, "must be string, but it is number");
    error(&format!("{row}  return <Row titel=\"x\" />;\n}}"), "", 5, "Did you mean title");
    error(&format!("{row}  return <Row title=\"x\">y</Row>;\n}}"), "", 5, "does not take anything inside it");
    error("function Row({ a }: { a?: number }) {\n  return <p>{a + 1}</p>;\n}\nexport default function App() {\n  return <Row />;\n}", "", 2, "number | undefined, so it may have no value");
    error("function f(a?: number) {\n  return a + 1;\n}\nexport default function App() {\n  return null;\n}", "", 2, "number | undefined, so it may have no value");
    error("import { useState } from \"react\";\nexport default function App() {\n  return null;\n}", "", 1, "Change \"react\" to \"recur\"");
    error("import x from \"lodash\";\nexport default function App() {\n  return null;\n}", "", 1, "npm");
    error("import x from \"./gone\";\nexport default function App() {\n  return null;\n}", "", 1, "Cannot find the file ./gone");
    error("import { useLayoutEffect } from \"recur\";\nexport default function App() {\n  return null;\n}", "", 1, "useLayoutEffect");
    error("import { useMemo } from \"recur\";\nexport default function App() {\n  if (true) { const x = useMemo(() => 1, []); }\n  return null;\n}", "", 3, "useMemo must be at the top level");
    error("import { useMemo } from \"recur\";\nexport default function App() {\n  const x = useMemo(() => 1);\n  return <p>{x}</p>;\n}", "", 3, "useMemo needs a function and a [ ] list");
    error("import { useMemo } from \"recur\";\nexport default function App() {\n  const x = useMemo(async () => 1, []);\n  return null;\n}", "", 3, "cannot be async");
    error("import { useCallback } from \"recur\";\nexport default function App() {\n  const f = useCallback(42, []);\n  return null;\n}", "", 3, "must be a function");
    error("import { useReducer } from \"recur\";\nexport default function App() {\n  const [s, d] = useReducer((x: number) => x + 1, 0);\n  return <p>{s}</p>;\n}", "", 3, "takes 2 values");
    error("import { useReducer } from \"recur\";\nexport default function App() {\n  const [s, d] = useReducer((x: number, a: number) => x + a, 0);\n  d(1);\n  return <p>{s}</p>;\n}", "", 4, "cannot be called while rendering");
    error("export function App() {\n  return null;\n}", "", 1, "export default");
    // Half-typed: the parser reports it and still hands over the function.
    error("export function () { return 1; }\nexport default function App() {\n  return null;\n}", "", 1, "function name");
    error(&app("  function () {}\n  return null;"), "", 4, "function name");
    error("class X {}\nexport default function App() {\n  return null;\n}", "", 1, "class");
    error("let x = 1;\nexport default function App() {\n  return null;\n}", "", 1, "const");
    error("function f(n: number) {\n  return n > 1 ? f(n - 1) : 1;\n}\nexport default function App() {\n  return null;\n}", "", 1, "in a circle");
    error("function f(n: number) {\n  if (n > 1) return 1;\n}\nexport default function App() {\n  return null;\n}", "", 1, "on every path");
    error("enum Empty {}\nexport default function App() {\n  const x: Empty = 0;\n  return <p>{x}</p>;\n}", "", 1, "at least one member");
    error("enum Mix { A = 1, B = \"two\" }\nexport default function App() {\n  return <p>{Mix.A}</p>;\n}", "", 1, "cannot mix strings and numbers");
    error("enum Role { Admin = \"a\", User = \"u\" }\nexport default function App() {\n  return <p>{Role.Admn}</p>;\n}", "", 3, "Did you mean Admin");
    error("enum Role { Admin = \"a\" }\nexport default function App() {\n  const r = Role;\n  return null;\n}", "", 3, "is an enum and cannot be used as a value");
    // Object.keys goes by the type, so an object that JavaScript would list differently is refused.
    let keys = |made: &str| format!("type P = {{ a: number; b?: number; c: number }};\ntype Q = {{ b: number; a: number; c: number }};\nfunction names(p: P) {{\n  return Object.keys(p).join();\n}}\nexport default function App() {{\n  const q: Q = {{ b: 1, a: 2, c: 3 }};\n  const p: P = {{ a: 1, c: 3 }};\n  return <p>{{names({made})}}{{q.a}}{{p.a}}</p>;\n}}");
    for made in ["{ c: 1, a: 2 }", "q", "{ ...p, b: 2 }"] {
        error(&keys(made), "", 9, "list the fields of this one differently");
    }
    error("export default function App() {\n  const xs = Object.values({ a: 1, b: \"x\" });\n  return <p>{xs.length}</p>;\n}", "", 2, "same type");
    error("export default function App() {\n  const x = JSON.parse(\"{}\");\n  return null;\n}", "", 2, "JSON.parse is not supported");
    // Nothing in the finished program could catch its error, not even try.
    error("export default function App() {\n  async function load() {\n    try {\n      const n = JSON.parse(\"x\") as number;\n      console.log(n);\n    } catch (e) {\n    }\n  }\n  return <button onClick={() => { load(); }}>a</button>;\n}", "", 4, "JSON.parse is not supported");
    error("export default function App() {\n  const s = new Set([1]);\n  let n = 0;\n  for (const [i, v] of s.entries()) n += i + v;\n  return <p>{n}</p>;\n}", "", 4, "entries of a Set");
    error("export default function App() {\n  const x = parseJson<number>(\"1\");\n  return null;\n}", "", 2, "parseJson is not imported");
    error("export default function App() {\n  const s = new Set();\n  return null;\n}", "", 2, "what the Set holds");
    error("export default function App() {\n  const s = new Set<{ a: number }>();\n  return null;\n}", "", 2, "Set values must be string, number or boolean");
    for (line, words) in [
        ("const x = new Date(\"31/12/2026\");", "This date cannot be read"),
        ("const x = new Date(\"2026-1-5\");", "This date cannot be read"),
        ("const x = new Date(...[1]);", "... is not supported here yet"),
        ("const x = new Date(true);", "cannot be created from boolean"),
        ("const x = `${new Date()}`;", "Date cannot be turned into text on its own"),
        ("const x = new Date().toLocaleDateString();", "Put the text together"),
        ("const x = new Date() === new Date();", "a.getTime() === b.getTime()"),
        ("const x = new Date(2) - new Date(1);", "date.getTime()"),
        ("const x = new Date().setHours();", "expects 1 to 4 values"),
        ("const x = JSON.stringify({ at: new Date() });", "date.toISOString()"),
        ("const x = Date.parse(\"2026\");", "There is no Date.parse yet"),
        ("const x: Date = 5;", "new Date(...)"),
    ] {
        error(&format!("export default function App() {{\n  {line}\n  return null;\n}}"), "", 2, words);
    }
    for text in ["2026", "2026-12", "2026-12-31 18:30", "2026-12-31T18:30:05.123+07:00", "+012026-01-01"] {
        assert!(run(&format!("export default function App() {{\n  const x = new Date(\"{text}\");\n  return <p>{{x.getTime()}}</p>;\n}}"), "").errors.is_empty(), "{text}");
    }
    error("export default function App() {\n  const m = new Map<{ a: number }, number>();\n  return null;\n}", "", 2, "Map keys must be string, number or boolean");
}

#[test]
fn css_that_is_not_supported() {
    let ok = app("return <p className=\"a\">x</p>;");
    for (css, line, words) in [
        (".a {\n  colr: red;\n}", 2, "Did you mean color"),
        ("input[type=\"text\"] { color: red; }", 1, "[attribute]"),
        ("p[type=\"radio\"] { color: red; }", 1, "Only input"),
        (".a {\n  position: middle;\n}", 2, "position"),
        (".a {\n  width: 10;\n}", 2, "10px"),
        (".a {\n  width: 2em;\n}", 2, "The unit em"),
        (".a {\n  width: calc(10px + 5);\n}", 2, "plain number"),
        (".a {\n  width: calc(10px / 0);\n}", 2, "divide by zero"),
        (".a {\n  width: calc(10px * 2px);\n}", 2, "multiply two lengths"),
        (".a {\n  font-size: calc(100% - 2px);\n}", 2, "viewport units"),
        (".a {\n  padding: -3px;\n}", 2, "negative"),
        (".a {\n  color: blu;\n}", 2, "a color"),
        (".a {\n  color: #12;\n}", 2, "#12"),
        (".a {\n  color: red !important;\n}", 2, "!important"),
        (".a {\n  background: conic-gradient(from bad, red, blue);\n}", 2, "angle"),
        (".a {\n  --x: var(--x);\n  color: var(--x);\n}", 2, "circle"),
        (".a {\n  border: 1px double red;\n}", 2, "double"),
        (".a {\n  aspect-ratio: 0;\n}", 2, "greater than 0"),
        (".a {\n  visibility: maybe;\n}", 2, "visible, hidden"),
        (".a {\n  text-transform: big;\n}", 2, "uppercase"),
        (".a {\n  text-overflow: fade;\n}", 2, "clip, ellipsis"),
        (".a {\n  text-shadow: 1px;\n}", 2, "2 or 3 lengths"),
        (".a {\n  text-shadow: 1px 2px -3px red;\n}", 2, "negative"),
        (".a {\n  border-radius: 50%;\n}", 2, "999px"),
        (".a {\n  color: var(--mian);\n}\n:root { --main: red; }", 2, "Did you mean --main"),
        (".a {\n  --x: var(--y);\n}\n.b {\n  --y: var(--x);\n}", 2, "refers to itself in a circle"),
        (".a {\n  --x: calc(var(--x) + 1px);\n}", 2, "refers to itself in a circle"),
        (".a { --main: red; }\np {\n  color: var(--mian);\n}", 3, "Did you mean --main"),
        (".a {\n  font-family: Inter;\n}", 2, "font Inter is not available"),
        (".a {\n  color: red\n  width: 3px;\n}", 2, "; is missing"),
        (".a {\n  margin: 1px 2px 3px 4px 5px;\n}", 2, "1 to 4"),
        (".a {\n  width: 1px 2px;\n}", 2, "Only one can go here"),
        (".a {\n  color: inherit;\n}", 2, "inherit"),
        (".a {\n  .b { color: red; }\n}", 2, "starts with &"),
        ("#a {}", 1, "Use a class instead of an id"),
        (".a:visited {}", 1, ":visited"),
        (".a:nth-child(bad) {}", 1, "Invalid expression in :nth-child()"),
        (".a:not(:not(.b)) {}", 1, "Nested :not()"),
        (".a:not(.b .c) {}", 1, "Combinators inside :not()"),
        (".a {\n  object-fit: big;\n}", 2, "object-fit"),
        (".a {\n  accent-color: 3px;\n}", 2, "3px"),
        (".a::before {}", 1, "::"),
        (".a + {}", 1, "not complete"),
        ("[x] {}", 1, "[attribute]"),
        ("html {}", 1, "body"),
        ("card {}", 1, "card"),
        ("@media (min-width: 1cm) { .a { color: red; } }", 1, "cm"),
        ("@import \"x.css\";", 1, "import"),
        ("@font-face { font-family: X; src: url(\"x.ttf\"); }", 1, "Cannot find the font file"),
        (".a, {}", 1, "selector"),
    ] {
        error(&ok, css, line, words);
    }
}

#[test]
fn warnings_do_not_stop_the_build() {
    let r = run(&app("let n = 0;\nreturn <button onClick={() => { n += 1; }}>{n}</button>;"), "");
    assert!(r.errors.is_empty() && r.warnings[0].1.contains("does not draw the screen again"), "{:?} {:?}", r.errors, r.warnings);
    let r = run(&app("return <p className=\"titel\">x م</p>;"), ".title { font-family: Inter, sans-serif; }");
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    let all: String = r.warnings.iter().map(|w| w.1.clone()).collect();
    for w in ["Did you mean title", "from right to left", "Inter"] {
        assert!(all.contains(w), "{w}: {all}");
    }
    let r = run(&app("return <div>{[1].map((n) => <p>{n}</p>)}</div>;"), "");
    assert!(r.errors.is_empty() && r.warnings[0].1.contains("key"));
    let r = run(&app("return <p className=\"a dark\">x</p>;"), ":root { --c: red; }\n.dark { --c: blue; }\n.a { animation: go 1s; }\n@keyframes go {\n  to { color: var(--c); }\n}");
    assert!(r.errors.is_empty() && r.warnings[0].0 == 5 && r.warnings[0].1.contains("always has its value from :root"), "{:?} {:?}", r.errors, r.warnings);
}

#[test]
fn several_mistakes_are_reported_together() {
    let r = run(&app("return <div><img /><a>x</a></div>;"), ".a { colr: red; filter: none; }");
    assert_eq!(r.errors.len(), 4, "{:?}", r.errors);
}

/// `useEffect` has rules of its own.
#[test]
fn effects_that_are_not_right() {
    let app = |body: &str| format!("import {{ useEffect, useState }} from \"recur\";\nexport default function App() {{\n{body}\n}}\n");
    for (body, line, words) in [
        ("if (true) {\n useEffect(() => {}, []);\n}\nreturn null;", 4, "useEffect must be at the top level"),
        ("useEffect(async () => {}, []);\nreturn null;", 3, "async"),
        ("useEffect(() => {}, 1);\nreturn null;", 3, "must be a [ ] list"),
        ("useEffect(() => 5, []);\nreturn null;", 3, "useEffect"),
        ("const [a, setA] = useState(0);\nreturn <button onClick={() => useEffect(() => {}, [a])}>x</button>;", 4, "useEffect must be at the top level"),
    ] {
        error(&app(body), "", line, words);
    }
    let r = run(&app("const [a, setA] = useState(0);\nuseEffect(() => setA(1));\nreturn <p>{a}</p>;"), "");
    assert!(r.errors.is_empty() && r.warnings.iter().any(|w| w.1.contains("has no [ ] list")), "{:?} {:?}", r.errors, r.warnings);
}

#[test]
fn pictures_that_cannot_be_built_in() {
    let app = |file: &str| format!("import photo from \"{file}\";\nexport default function App() {{\n  return <img src={{photo}} alt=\"x\" />;\n}}\n");
    error(&app("./photo.svg"), "", 1, "Cannot find the file ./photo.svg");
    error(&app("./photo.webp"), "", 1, ".webp images are not supported yet");
    error(&app("./gone.png"), "", 1, "./gone.png");
}

/// An app folder with its own `recur.json` and native code.
fn run_native(json: &str, app: &str, native: Option<&str>) -> Report {
    static N: AtomicU32 = AtomicU32::new(0);
    let dir: PathBuf = std::env::temp_dir().join(format!("recur-native-errors-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("recur.json"), json).unwrap();
    std::fs::write(dir.join("src/App.tsx"), app).unwrap();
    if let Some(n) = native {
        std::fs::create_dir_all(dir.join("native")).unwrap();
        std::fs::write(dir.join("native/mod.rs"), n).unwrap();
    }
    let (diags, bad) = match compile(&dir) {
        Ok(o) => (o.warnings, false),
        Err(f) => (f.diags, true),
    };
    let mut r = Report { errors: vec![], warnings: vec![], rust: String::new() };
    for d in diags {
        let src = std::fs::read_to_string(&d.file).unwrap_or_default();
        let at = (d.position(&src).0, format!("{} {}", d.message, d.hint.clone().unwrap_or_default()));
        if d.level == Level::Error { r.errors.push(at) } else { r.warnings.push(at) }
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(bad, !r.errors.is_empty());
    r
}
fn files_app(body: &str) -> String {
    format!("import {{ loadData, saveData, readText, writeText, deleteFile, listFiles, startTask, noTask, useState }} from \"recur\";\nexport default function App() {{\n  const go = () => {{\n    {body}\n  }};\n  return <button onClick={{go}}>x</button>;\n}}\n")
}
const E: &str = "onError: (e) => console.log(e.code)";

#[test]
fn using_what_was_not_declared_stops_the_build() {
    for (json, body, words) in [
        ("{}", "readText(\"a\", { E });", "readText needs the permission files:read"),
        ("{}", "loadData<number>(\"a\", { E });", "files:read"),
        ("{}", "listFiles({ E });", "files:read"),
        ("{\"id\":\"abc\",\"permissions\":[\"files:read\"]}", "writeText(\"a\", \"b\", { E });", "writeText needs the permission files:write"),
        ("{\"id\":\"abc\",\"permissions\":[\"files:read\"]}", "saveData(\"a\", 1, { E });", "files:write"),
        ("{\"id\":\"abc\",\"permissions\":[\"files:read\"]}", "deleteFile(\"a\", { E });", "files:write"),
        ("{\"permissions\":[\"files:read\"]}", "readText(\"a\", { E });", "needs an id"),
    ] {
        let r = run_native(json, &files_app(&body.replace("E }", &format!("{E} }}"))), None);
        assert!(r.errors.iter().any(|e| e.0 == 4 && e.1.contains(words)), "{body}: {:?}", r.errors);
    }
}

#[test]
fn wrong_settings_are_refused() {
    let app = "export default function App() { return <p>x</p>; }";
    for (json, words) in [
        ("{\"version\":\"1.0-beta\"}", "version"),
        ("{\"version\":\"01.2\"}", "version"),
        ("{\"version\":1.2}", "1.2.0"),
        ("{\"publisher\":\"\"}", "publisher"),
        ("{\"publisher\":\"a\\nb\"}", "publisher"),
        ("{\"icon\":\"nope.png\"}", "nope.png"),
        ("{\"icon\":3}", "icon"),
        ("{\"permissions\":[\"files:*\"]}", "Unknown permission \"files:*\""),
        ("{\"permissions\":[\"*\"]}", "Unknown permission"),
        ("{\"permissions\":[\"command:*\"]}", "Unknown permission"),
        ("{\"permissions\":[\"shell\"]}", "Unknown permission"),
        ("{\"permissions\":[1]}", "Unknown permission"),
        ("{\"permissions\":\"files:read\"}", "The value of permissions"),
        ("{\"id\":\"../x\"}", "The id in recur.json"),
        ("{\"id\":\"C:x\"}", "The id in recur.json"),
        ("{\"id\":\"con\"}", "The id in recur.json"),
        ("{\"id\":5}", "The id in recur.json"),
        ("{\"fileLimit\":100000}", "The value of fileLimit"),
        ("{\"encryptFiles\":\"yes\"}", "The value of encryptFiles"),
    ] {
        let r = run_native(json, app, None);
        assert!(r.errors.iter().any(|e| e.1.contains(words)), "{json}: {:?}", r.errors);
    }
    let r = run_native("{\"id\":\"abc\",\"permissions\":[\"files:write\"]}", app, None);
    assert!(r.errors.is_empty() && r.warnings[0].1.contains("asks for the permission files:write but does not use it"), "{:?}", r.warnings);
}

#[test]
fn file_calls_that_are_not_right() {
    let json = "{\"id\":\"abc\",\"permissions\":[\"files:read\",\"files:write\"]}";
    for (body, words) in [
        ("loadData(\"a\", { E });", "loadData needs the type"),
        ("loadData<() => void>(\"a\", { E });", "() => void cannot be used here"),
        ("loadData<{ a?: () => void }>(\"a\", { E });", "() => void cannot be used here"),
        ("saveData(\"a\", go, { E });", "go"),
        ("readText(5, { E });", "must be string"),
        ("readText(\"../a\", { E });", "This file name cannot be used"),
        ("readText(\"C:\\\\a\", { E });", "This file name cannot be used"),
        ("writeText(\"nul.txt\", \"\", { E });", "This file name cannot be used"),
        ("writeText(\"a\");", "expects 2 to 3"),
        ("writeText(\"a\", 5, { E });", "must be string"),
        ("readText(\"a\", { ondone: () => {}, E });", "Did you mean onDone"),
        ("readText(\"a\", { onEvent: () => {}, E });", "readText has no onEvent"),
        ("readText(\"a\", () => {});", "must be { ... }"),
        ("readText(\"a\", { onDone: (n: number) => {}, E });", "the parameter is number"),
        ("startTask(go, {}, { E });", "must be a command"),
        ("localStorage.setItem(\"a\", \"b\");", "saveData"),
    ] {
        let r = run_native(json, &files_app(&body.replace("E }", &format!("{E} }}"))), None);
        assert!(r.errors.iter().any(|e| e.0 == 4 && e.1.contains(words)), "{body}: {:?}", r.errors);
    }
    let r = run_native(json, &files_app("readText(\"a\", { onDone: (t) => console.log(t) });\n    writeText(\"a\", \"b\");"), None);
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    assert_eq!(r.warnings.iter().filter(|w| w.1.contains("has no onError")).count(), 2);
    // While drawing, nothing may start.
    let r = run_native(json, "import { listFiles } from \"recur\";\nexport default function App() {\n  listFiles({});\n  return <p>x</p>;\n}", None);
    assert!(r.errors.iter().any(|e| e.0 == 3 && e.1.contains("while rendering")), "{:?}", r.errors);
    let r = run_native(json, "export default function App() {\n  return <button onClick={() => saveData(\"a\", 1)}>x</button>;\n}", None);
    assert!(r.errors.iter().any(|e| e.1.contains("saveData is not imported")), "{:?}", r.errors);
}

#[test]
fn native_commands_that_are_not_right() {
    let ok = "pub fn a_b(input: ABInput, job: &Job<ABEvent>) -> Result<ABOutput, Failure> { todo!() }";
    let json = "{\"permissions\":[\"command:a.b\"]}";
    let app = |decl: &str, call: &str| format!("import {{ command, startTask }} from \"recur\";\n{decl}\nexport default function App() {{\n  return <button onClick={{() => {call}}}>x</button>;\n}}\n");
    let good = "const go = command<{ n: number }, string>(\"a.b\");";
    let call = "startTask(go, { n: 1 }, { onDone: (s) => console.log(s), onError: (e) => console.log(e.code) })";
    let r = run_native(json, &app(good, call), Some(ok));
    assert!(r.errors.is_empty() && r.warnings.is_empty(), "{:?} {:?}", r.errors, r.warnings);
    for (json, decl, call, native, line, words) in [
        ("{}", good, call, Some(ok), 2, "The command a.b needs the permission command:a.b"),
        ("{\"permissions\":[\"command:a\"]}", good, call, Some(ok), 2, "command:a.b"),
        (json, good, call, None, 2, "There is no pub fn a_b"),
        (json, good, call, Some("pub fn a_bc() {}"), 2, "ABInput"),
        (json, "const go = command(\"a.b\");", call, Some(ok), 2, "command needs the types"),
        (json, "const go = command<{ f: () => void }, string>(\"a.b\");", call, Some(ok), 2, "() => void cannot be used"),
        (json, "const go = command<{ n: number }, string>(\"A B\");", call, Some(ok), 2, "cannot be used"),
        (json, "const go = command<{ n: number }, string>(\"../x\");", call, Some(ok), 2, "cannot be used"),
        (json, "const name = \"a.b\";\nconst go = command<{ n: number }, string>(name);", call, Some(ok), 3, "the name of one command"),
        (json, good, "startTask(go, { n: \"1\" }, {})", Some(ok), 4, "must be number"),
        (json, good, "startTask(go, { n: 1 }, { onEvent: () => {} })", Some(ok), 4, "has no onEvent"),
        (json, good, "startTask(go)", Some(ok), 4, "2 to 3"),
        (json, good, "console.log(go)", Some(ok), 4, "startTask(go"),
    ] {
        let r = run_native(json, &app(decl, call), native);
        assert!(r.errors.iter().any(|e| e.0 == line && e.1.contains(words)), "{decl} {call} wants {words:?}: {:?}", r.errors);
    }
}

#[test]
fn styles_of_v0_4_that_are_not_supported() {
    for (css, words) in [
        ("grid-template-columns: subgrid;", "subgrid is not supported yet"),
        ("grid-template-columns: masonry;", "masonry is not supported yet"),
        ("grid-template-columns: [side] 100px 1fr;", "Naming lines with [ ]"),
        ("grid-template-columns: repeat(auto-fill, 1fr);", "fixed size"),
        ("grid-template-areas: \"a b\" \"b a\";", "rectangle"),
        ("grid: 100px / 1fr;", "grid"),
        ("order: 1.5;", "whole number"),
        ("z-index: 1.5;", "1.5"),
        ("top: 4;", "needs a unit"),
        ("transform: rotate(4deg);", "rotate() only works on <svg>"),
        ("transform: scale(1, 2);", "scale"),
        ("transition: colour 1s;", "Did you mean color"),
        ("transition: display 1s;", "display"),
        ("transition: color 200;", "unit for time"),
        ("box-shadow: 0 1px 2px 3px 4px red;", "box-shadow"),
        ("opacity: red;", "red"),
        ("cursor: url(a.png);", "url"),
        ("filter: blur(3px);", "filter"),
    ] {
        error(&app("return <p className=\"a\">x</p>;"), &format!(".a {{\n  {css}\n}}"), 2, words);
    }
}

#[test]
fn long_lists_and_menus() {
    let with = |body: &str| format!("import {{ VirtualList, showMenu }} from \"recur\";\nexport default function App() {{\n  const items = [1, 2];\n  return {body};\n}}\n");
    for (body, words) in [
        ("<VirtualList>{(n) => <p key={n}>{n}</p>}</VirtualList>", "is missing items"),
        ("<VirtualList items={items}><p>x</p></VirtualList>", "a function that draws one row"),
        ("<VirtualList items={items} />", "a function that draws one row"),
        ("<VirtualList items={items}>{(n) => <p>{n}</p>}</VirtualList>", "need a key"),
        ("<VirtualList items=\"abc\">{(n) => <p key={n}>{n}</p>}</VirtualList>", "items"),
        ("<VirtualList items={items} rowHeight={20}>{(n) => <p key={n}>{n}</p>}</VirtualList>", "rowHeight on <VirtualList> is not supported yet"),
        ("<button onClick={() => showMenu(3)}>x</button>", "showMenu"),
        ("<button onClick={() => showMenu([{ label: 1 }])}>x</button>", "string"),
        ("<button onClick={() => showMenu([{ name: \"a\" }])}>x</button>", "name"),
        ("<p>{showMenu([])}</p>", "showMenu"),
    ] {
        let src = with(body);
        let r = run(&src, "");
        assert!(r.errors.iter().any(|(l, m)| *l == 4 && m.contains(words)), "wanted {words:?} for {body}, got {:#?}", r.errors);
    }
    let r = run(&with("<VirtualList items={items}>{(n, i) => <p key={n}>{i}</p>}</VirtualList>"), "");
    assert!(r.errors.is_empty() && r.warnings.is_empty(), "{:#?} {:#?}", r.errors, r.warnings);
}

#[test]
fn moving_styles_that_are_not_supported() {
    let keys = "@keyframes go { from { opacity: 0; } to { opacity: 1; } }";
    for (css, words) in [
        ("animation: spin 1s infinite;", "Cannot find @keyframes spin"),
        ("animation: goo 1s;", "Did you mean go"),
        ("animation: go 200;", "unit for time"),
        ("animation: go 1s -2;", "-2"),
        ("animation-iteration-count: many;", "many"),
        ("animation-fill-mode: maybe;", "maybe"),
        ("animation-timeline: scroll();", "animation-timeline"),
        ("animation-composition: add;", "animation-composition"),
        ("transition: color 1s steps(0);", "steps"),
        ("transition: color 1s linear(0, 1);", "linear("),
    ] {
        error(&app("return <p className=\"a\">x</p>;"), &format!("{keys} .a {{\n  {css}\n}}"), 2, words);
    }
    for (css, line, words) in [
        ("@keyframes x {\n  from { display: none; }\n}", 2, "display"),
        ("@keyframes x {\n  half { opacity: 0; }\n}", 2, "0% to 100%"),
        ("@keyframes x {\n  150% { opacity: 0; }\n}", 2, "0% to 100%"),
        ("@keyframes x {\n  from { colr: red; }\n}", 2, "colr"),
        ("@keyframes x {\n  from { background: linear-gradient(red, blue); }\n}", 2, "gradient cannot change smoothly"),
        ("@keyframes x {\n  from { inset: 0; }\n  to { top: 0; }\n}", 3, "the same sides"),
        ("@keyframes x {}", 1, "has no steps"),
        ("@keyframes { from { opacity: 0; } }", 1, "needs one name"),
        ("@keyframes x;", 1, "@keyframes"),
        ("@keyframes x {\n  to { transform: rotate(1turn); }\n}\n.a {\n  animation: x 1s;\n}", 5, "<svg>"),
    ] {
        error(&app("return <p className=\"a\">x</p>;"), css, line, words);
    }
    let r = run(&app("return <p className=\"a\">x</p>;"), &format!("{keys} @keyframes blink {{ 50% {{ opacity: 0; color: red; }} }}\n.a {{ animation: go 1s, blink 2s steps(2, jump-start) 3 alternate-reverse both paused; }}"));
    assert!(r.errors.is_empty() && r.warnings.is_empty(), "{:#?} {:#?}", r.errors, r.warnings);
}

#[test]
fn gradients_that_are_not_supported() {
    for (css, words) in [
        ("background: linear-gradient(red);", "two colors"),
        ("background: linear-gradient(in oklch, red, blue);", "in"),
        ("background: linear-gradient(red, 30%, blue);", "30%"),
        ("background: linear-gradient(to middle, red, blue);", "to"),
        ("background: linear-gradient(45, red, blue);", "deg"),
        ("background: radial-gradient(circle 20%, red, blue);", "circle"),
        ("background: url(a.png);", "url"),
        ("color: linear-gradient(red, blue);", "background"),
        ("background-size: 10px;", "background-size"),
        ("background-clip: text;", "background-clip"),
        ("border-image: linear-gradient(red, blue);", "border-image"),
        ("mask-image: linear-gradient(red, blue);", "mask"),
    ] {
        error(&app("return <p className=\"a\">x</p>;"), &format!(".a {{\n  {css}\n}}"), 2, words);
    }
}

#[test]
fn window_sizes_that_are_not_understood() {
    for (css, words) in [
        ("@media print { .a {} }", "print"),
        ("@media (color-gamut: p3) { .a {} }", "color-gamut"),
        ("@media not (min-width: 1px) { .a {} }", "not"),
        ("@media (min-width: 1px) or (max-width: 2px) { .a {} }", "or"),
        ("@media (min-width: 100) { .a {} }", "100px"),
        ("@media (min-widht: 100px) { .a {} }", "min-width"),
        ("@media (prefers-color-scheme: blue) { .a {} }", "prefers-color-scheme"),
        ("@media (prefers-contrast: more) { .a {} }", "prefers-contrast"),
        ("@media (min-width: 1px) { @keyframes x { from { top: 0; } } }", "inside @media"),
        ("@container (min-width: 1px) { .a {} }", "@container"),
        ("@supports broken { .a {} }", "@supports"),
        ("@property bad { syntax: \"*\"; }", "--"),
        ("@layer a, b { .a {} }", "with one name"),
    ] {
        error(&app("return <p className=\"a\">x</p>;"), css, 1, words);
    }
    let ok = "@media screen and (min-width: 1px) and (orientation: landscape), (400px <= width < 900px) { .a { color: red; } @media (height > 3px) { .a { top: 0; } } }";
    let r = run(&app("return <p className=\"a\">x</p>;"), ok);
    assert!(r.errors.is_empty() && r.warnings.is_empty(), "{:#?} {:#?}", r.errors, r.warnings);
}

/// The unusual parts of what Tailwind 4 writes.
#[test]
fn css_that_tailwind_writes() {
    let tw = r#"
        @layer theme, base, components, utilities;
        @layer theme {
          :root, :host {
            --color-sky-500: oklch(68.5% 0.169 237.323);
            --spacing: 0.25rem;
          }
        }
        @property --tw-border-style {
          syntax: "*";
          inherits: false;
          initial-value: solid;
        }
        @layer utilities {
          .used {
            padding-inline: calc(var(--spacing) * 4);
            border-style: var(--tw-border-style);
            border-radius: calc(infinity * 1px);
            background-color: color-mix(in oklab, var(--color-sky-500) 50%, transparent);
            &:hover {
              @media (hover: hover) {
                color: oklab(0.5 0.1 -0.1);
              }
            }
          }
          .unused { color: red; }
          @media (hover: none) { .used { color: yellow; } }
          @media (pointer: coarse) { .used { color: green; } }
        }
        @supports (color: color-mix(in lab, red, red)) {
          .used { margin-block: 4px 8px; }
        }
        @supports (((-webkit-hyphens: none)) and (not (margin-trim: inline))) or ((-moz-orient: inline) and (not (color: rgb(from red r g b)))) {
          .never-emitted { filter: blur(4px); }
        }
    "#;
    let r = run(&app("return <div className=\"used\">x</div>;"), tw);
    assert!(r.errors.is_empty() && r.warnings.is_empty(), "{:#?} {:#?}", r.errors, r.warnings);
    assert!(r.rust.contains("\"used\""), "used class must be kept");
    assert!(!r.rust.contains("\"unused\""), "unused class must be tree-shaken");
    assert!(!r.rust.contains("\"never-emitted\""), "false @supports block must be dropped");

    let page = app("return <p className=\"a\">x</p>;");
    for (css, words) in [
        ("@property --x { syntax: \"*\"; }", "needs inherits"),
        ("@property --x { inherits: maybe; }", "true or false"),
        (".a { background-image: linear-gradient(in hsl, red, blue); }", "in oklab and in srgb"),
        (".a { background-image: linear-gradient(in oklab, red); }", "at least two colors"),
        (".b :is(.c .a) { color: red; }", "only be the start of a selector"),
        (".a { @layer x { color: red; } }", "@layer inside a rule"),
        (".a { &:hover; }", "{ } is missing"),
        (".a { width: calc(2 * 3); }", "length"),
        (".a { translate: 1px; }", "translate is not supported yet"),
        (".a { font-variant-numeric: tabular-nums; }", "font-variant-numeric is not supported yet"),
        (".a { color: red !important; }", "!important"),
    ] {
        error(&page, css, 1, words);
    }
}

#[test]
fn css_is_only_left_out_when_no_element_can_use_it() {
    let kept = |app: &str| {
        let r = run(app, ".good { color: red; }\n.other { color: blue; }\np:not(.other) { top: 0; }");
        assert!(r.errors.is_empty(), "{app} {:#?}", r.errors);
        (r.rust.contains("(\"good\", "), r.rust.contains("(\"other\", "))
    };
    let whole = |s: &str| format!("import \"./app.css\";\n{s}");
    for body in ["return <p className=\"x good\">x</p>;", "return <p className={1 < 2 ? \"good\" : \"\"}>x</p>;", "return <p className={`go${\"od\"}`}>x</p>;", "return <p className={\"go\" + \"od\"}>x</p>;"] {
        assert_eq!(kept(&app(body)), (true, false), "{body}");
    }
    assert_eq!(kept(&whole("const A = \"good\";\nexport default function App() { return <p className={A}>x</p>; }")), (true, false));
    // Names that only the running program knows keep everything.
    for body in [
        "const a = \"go\"; return <p className={a + \"od\"}>x</p>;",
        "let a = \"go\"; a += \"od\"; return <p className={a}>x</p>;",
        "const kind: string = \"od\"; return <p className={[\"go\", kind].join(\"\")}>x</p>;",
        "return <p className={\"GOOD\".toLowerCase()}>x</p>;",
        "return <p className={\"good,other\".split(\",\")[0] ?? \"\"}>x</p>;",
        "const [a, set] = useState(\"\"); return <input className={a} value={a} onChange={(e) => set(e.target.value)} />;",
        "return <p className=\"x\">{[\"good\"].map((k) => <i key={k} className={k}>x</i>)}</p>;",
    ] {
        assert_eq!(kept(&app(body)), (true, true), "{body}");
    }
    // Here `tone` is another than the one of the file.
    for s in [
        "const tone = \"other\";\nexport default function App() { return <div>{[\"good\"].map((tone) => <p key={tone} className={tone}>x</p>)}</div>; }",
        "const tone = \"other\";\nfunction Box({ tone }: { tone: string }) { return <p className={tone}>x</p>; }\nexport default function App() { return <Box tone=\"good\" />; }",
        "const tone = \"other\";\nexport default function App() { const tone = [\"good\"].join(\"\"); return <div>{[1].map((n) => <p key={n} className={tone}>x</p>)}</div>; }",
    ] {
        assert_eq!(kept(&whole(s)), (true, true), "{s}");
    }
}

/// The scan of Tailwind also makes classes of words that are none.
#[test]
fn mistakes_in_css_that_no_element_uses() {
    let css = ".a { color: red; }\n.x { filter: blur(2px); &::before { color: red; } }\n.a .x { translate: 1px; }";
    let r = run(&app("return <p className=\"a\">x</p>;"), css);
    assert!(r.errors.is_empty(), "{:#?}", r.errors);
    assert_eq!(r.warnings.iter().filter(|w| w.1.contains("No element has the class x")).count(), 3, "{:#?}", r.warnings);
    // One selector of two is on the page, or a name is not known.
    error(&app("return <p className=\"a\">x</p>;"), ".a, .x { filter: blur(2px); }", 1, "filter is not supported yet");
    error(&app("const [k] = useState(\"\"); return <p className={k}>x</p>;"), css, 2, "filter is not supported yet");
}

#[test]
fn drawings_that_are_not_supported() {
    for (body, words) in [
        ("<svg />", "viewBox"),
        ("<svg viewBox=\"0 0 24\"><path d=\"M0 0h1\" /></svg>", "four numbers"),
        ("<svg viewBox={n}><path d=\"M0 0h1\" /></svg>", "written right there"),
        ("<svg viewBox=\"0 0 9 9\"><circle r={n} /></svg>", "written right there"),
        ("<svg viewBox=\"0 0 9 9\"><path d=\"M0 0h\" /></svg>", "not enough numbers"),
        ("<svg viewBox=\"0 0 9 9\"><path /></svg>", "needs d"),
        ("<svg viewBox=\"0 0 9 9\">{n && <path d=\"M0 0h1\" />}</svg>", "while the app runs"),
        ("<svg viewBox=\"0 0 9 9\"><Dot /></svg>", "Components cannot be used"),
        ("<svg viewBox=\"0 0 9 9\"><circle r=\"3\" className=\"a\" /></svg>", "className"),
        ("<svg viewBox=\"0 0 9 9\"><circle r=\"3\" onClick={() => {}} /></svg>", "onClick"),
        ("<svg viewBox=\"0 0 9 9\"><circle r=\"3\" fill=\"rde\" /></svg>", "fill=\"rde\""),
        ("<svg viewBox=\"0 0 9 9\"><text>a</text></svg>", "Text in an <svg>"),
        ("<svg viewBox=\"0 0 9 9\">สวัสดี</svg>", "Text in an <svg>"),
        ("<svg viewBox=\"0 0 9 9\" preserveAspectRatio=\"xMinYMin\" />", "preserveAspectRatio"),
        ("<svg viewBox=\"0 0 9 9\" role=\"button\" />", "role"),
        ("<svg viewBox=\"0 0 9 9\" src=\"a\" />", "src on <svg> is not supported yet"),
        ("<path d=\"M0 0h1\" />", "inside an <svg>"),
        ("<canvas />", "<svg>"),
    ] {
        error(&app(&format!("const [n] = useState(\"1\");\nreturn {body};")), "", 5, words);
    }
    for (css, words) in [("fill: red;", "currentColor"), ("stroke-width: 2px;", "stroke"), ("transform: rotate(9deg) translate(2px, 2px);", "translate")] {
        error(&app("return <svg viewBox=\"0 0 9 9\" />;"), &format!("svg {{\n  {css}\n}}"), 2, words);
    }
    let good = "<svg className=\"a\" key=\"k\" width={12 + 3} height=\"20\" viewBox=\"0 0 9 9\" fill=\"none\" stroke=\"currentColor\" strokeWidth={1.5} strokeLinecap=\"round\" aria-hidden=\"true\" xmlns=\"http://www.w3.org/2000/svg\">\n<title>ดาว</title>{/* a */}\n<g opacity=\"0.5\" transform=\"rotate(4 2 2)\"><polyline points=\"1,1 2 2 3,3\" /></g></svg>";
    let r = run(&app(&format!("return {good};")), ".a { color: red; }");
    assert!(r.errors.is_empty() && r.warnings.is_empty(), "{:#?} {:#?}", r.errors, r.warnings);
}

#[test]
fn asking_servers_in_ways_that_are_not_right() {
    let json = "{\"permissions\":[\"network:https://a.example.com\",\"network:http://localhost:8080\"]}";
    let app = |body: &str| {
        let body = body.replace("E }", "onError: (e) => console.log(e.code) }");
        format!("import {{ fetchJson, fetchText, saveData }} from \"recur\";\nconst OTHER = \"https://b.example.com\";\nconst GOOD = \"https://a.example.com\";\nexport default function App() {{\n  const go = (id: string) => {{\n    {body}\n  }};\n  return <button onClick={{() => go(\"1\")}}>x</button>;\n}}\n")
    };
    for (body, words) in [
        // Places that were not declared, however they are written.
        ("fetchText(\"https://b.example.com/x\", { E });", "needs the permission network:https://b.example.com"),
        ("fetchText(\"http://a.example.com/\", { E });", "http:// cannot be used with a.example.com"),
        ("fetchText(\"https://a.example.com:444/\", { E });", "needs the permission network:https://a.example.com:444"),
        ("fetchText(\"https://x.a.example.com/\", { E });", "needs the permission network:https://x.a.example.com"),
        ("fetchText(`${OTHER}/${id}`, { E });", "needs the permission network:https://b.example.com"),
        ("fetchText(OTHER + \"/\" + id, { E });", "needs the permission network:https://b.example.com"),
        ("fetchText(`https://a.example.com${id}`, { E });", "The server name must be complete"),
        ("fetchText(\"https://me:pass@a.example.com/\", { E });", "This address cannot be used"),
        ("fetchText(\"ftp://a.example.com/\", { E });", "This address cannot be used"),
        // What is asked for.
        ("fetchJson(GOOD, { E });", "fetchJson needs the type"),
        ("fetchJson<() => void>(GOOD, { E });", "cannot be used here"),
        ("fetchText();", "expects 1 to 2"),
        ("fetchText(5, { E });", "must be string"),
        ("fetchText(GOOD, { method: \"post\", E });", "method must be written right here"),
        ("fetchText(GOOD, { method: \"CONNECT\", E });", "method must be written right here"),
        ("fetchText(GOOD, { text: \"a\", E });", "needs a method"),
        ("fetchText(GOOD, { method: \"POST\", text: \"a\", json: 1, E });", "Only one of these can be used"),
        ("fetchText(GOOD, { headers: { Host: \"x\" }, E });", "\"Host\" cannot be set in headers"),
        ("fetchText(GOOD, { headers: { \"a b\": \"x\" }, E });", "cannot be set in headers"),
        ("fetchText(GOOD, { headers: { Accept: 5 }, E });", "must be string"),
        ("fetchText(GOOD, { timeout: \"5\", E });", "must be number"),
        ("fetchText(GOOD, { credentials: \"include\", E });", "credentials"),
        ("fetch(GOOD);", "fetchJson"),
    ] {
        let r = run_native(json, &app(body), None);
        assert!(r.errors.iter().any(|e| e.0 == 6 && e.1.contains(words)), "{body}: {:?}", r.errors);
    }
    for body in ["fetchText(`${GOOD}/${encodeURIComponent(id)}?a=1`, { E });", "fetchText(\"http://localhost:8080/\" + id, { E });", "fetchText(GOOD, { method: \"DELETE\", headers: { \"X-Key\": id }, timeout: 5, E });"] {
        let r = run_native(json, &app(body), None);
        assert!(r.errors.is_empty(), "{body}: {:?}", r.errors);
    }
    // Without any right, and with one that nothing uses.
    let r = run_native("{}", &app("fetchText(GOOD, { E });"), None);
    assert!(r.errors[0].1.contains("needs the permission network:https://a.example.com"), "{:?}", r.errors);
    let r = run_native(json, &app("fetchText(GOOD, { E });"), None);
    assert!(r.warnings.iter().any(|w| w.1.contains("network:http://localhost:8080 but does not use it")), "{:?}", r.warnings);
}

#[test]
fn places_that_cannot_be_declared() {
    for bad in ["https://*.example.com", "https://example.com/", "https://example.com/api", "http://example.com", "https://Example.com", "https://a@example.com", "example.com", "https://", "*", "https://exa mple.com", "https://example.com:443"] {
        let r = run_native(&format!("{{\"permissions\":[\"network:{bad}\"]}}"), "export default function App() { return <p>x</p>; }", None);
        assert!(r.errors.iter().any(|e| e.1.contains("in recur.json cannot be used")), "{bad}: {:?}", r.errors);
    }
    for (json, words) in [("{\"networkLimit\":100}", "The value of networkLimit"), ("{\"permissions\":[\"network\"]}", "Unknown permission")] {
        let r = run_native(json, "export default function App() { return <p>x</p>; }", None);
        assert!(r.errors.iter().any(|e| e.1.contains(words)), "{json}: {:?}", r.errors);
    }
}

#[test]
fn pictures_from_outside_that_are_not_right() {
    let json = "{\"id\":\"abc\",\"permissions\":[\"network:https://a.example.com\",\"files:read\",\"files:write\",\"dialog:open\"]}";
    let app = |jsx: &str, call: &str| {
        let call = call.replace("E }", "onError: (e) => console.log(e.code) }");
        format!("import {{ keepImage, openImage, type PickedImage }} from \"recur\";\nconst OTHER = \"https://b.example.com\";\nexport default function App({{ }}) {{\n  const go = (id: string, p: PickedImage) => {{\n    {call}\n  }};\n  const id = \"x\";\n  return <div><button onClick={{() => go(\"a\", {{ src: \"\", name: \"\", width: 1, height: 1 }})}}>x</button>\n    {jsx}\n  </div>;\n}}\n").replace("App({ })", "App()")
    };
    let img = |src: &str| format!("<img src={src} alt=\"\" onError={{(e) => console.log(e.code)}} />");
    let good = "openImage({ onDone: (p) => console.log(p.src, p.name, p.width), E });";
    for src in ["{`https://a.example.com/${id}.png`}", "\"https://a.example.com/x.png\"", "{id}", "\"app:photos/1.png\"", "{\"app:\" + id}"] {
        let r = run_native(json, &app(&img(src), good), None);
        assert!(r.errors.is_empty(), "{src}: {:?}", r.errors);
    }
    for (src, words) in [
        ("\"https://b.example.com/x.png\"", "needs the permission network:https://b.example.com"), ("{`${OTHER}/${id}`}", "needs the permission network:https://b.example.com"), ("\"http://a.example.com/x.png\"", "http://"),
        ("{`https://a.example.com${id}`}", "The server name must be complete"), ("\"photo.png\"", "an imported image"), ("\"data:image/png;base64,xx\"", "an imported image"), ("\"app:../x.png\"", "This file name cannot be used"), ("{5}", "string"),
    ] {
        let r = run_native(json, &app(&img(src), good), None);
        assert!(r.errors.iter().any(|e| e.0 == 9 && e.1.contains(words)), "{src}: {:?}", r.errors);
    }
    for (call, words) in [
        ("openImage({ onDone: (p: string) => {}, E });", "the parameter is string"), ("openImage(\"x\", { E });", "openImage"), ("keepImage(p.src);", "expects 2 to 3"), ("keepImage(p, \"a.png\", { E });", "string"),
        ("keepImage(p.src, \"../a.png\", { E });", "This file name cannot be used"), ("keepImage(p.src, \"a.png\", { onDone: (n: number) => {}, E });", "the parameter is number"),
    ] {
        let r = run_native(json, &app(&img("{id}"), call), None);
        assert!(r.errors.iter().any(|e| e.0 == 5 && e.1.contains(words)), "{call}: {:?}", r.errors);
    }
    // Each needs its own right.
    for (without, jsx, call, words) in [
        ("\"dialog:open\"", img("{id}"), good, "openImage needs the permission dialog:open"), ("\"files:write\"", img("{id}"), "keepImage(p.src, \"a\", { E });", "files:write"),
        ("\"files:read\"", img("\"app:x.png\""), "console.log(id);", "files:read"),
    ] {
        let r = run_native(&json.replace(without, "\"clipboard:none\"").replace(",\"clipboard:none\"", ""), &app(&jsx, call), None);
        assert!(r.errors.iter().any(|e| e.1.contains(words)), "{without}: {:?}", r.errors);
    }
    // One without words for when it does not come.
    let r = run_native(json, &app("<img src=\"https://a.example.com/x.png\" alt=\"\" onLoad={() => console.log(\"x\")} />", good), None);
    assert!(r.errors.is_empty(), "{:?}", r.errors);
}

#[test]
fn updates_that_are_not_right() {
    let key = "8a88e3dd7409f195fd52db2d3cba5d72ca6709bf1d94121bf3748801b40f6f5c";
    let json = |u: &str| format!("{{\"id\":\"abc\",\"version\":\"1.0\",\"update\":{}}}", u.replace("KEY", key));
    let app = |call: &str| format!("import {{ appVersion, checkUpdate, installUpdate, type Update }} from \"recur\";\nexport default function App() {{\n  return <button onClick={{() => {{\n    {}\n  }}}}>{{appVersion}}</button>;\n}}\n", call.replace("E }", "onError: (e) => console.log(e.code) }"));
    let good = "{\"address\":\"https://a.example.com/x/update.txt\",\"key\":\"KEY\"}";
    let calls = "checkUpdate({ onDone: (u: Update) => console.log(u.version, u.available, u.size, u.notes), E }); installUpdate({ onProgress: (p) => console.log(p * 2), E });";
    let r = run_native(&json(good), &app(calls), None);
    assert!(r.errors.is_empty() && r.warnings.is_empty(), "{:?} {:?}", r.errors, r.warnings);
    for (u, words) in [
        ("{}", "needs address and key"), ("{\"address\":\"https://a.example.com/x\"}", "needs address and key"), ("{\"address\":\"http://a.example.com/x\",\"key\":\"KEY\"}", "The address"), ("{\"address\":\"https://a.example.com/\",\"key\":\"KEY\"}", "The address"),
        ("{\"address\":\"https://a.example.com/x?y\",\"key\":\"KEY\"}", "The address"), ("{\"address\":\"https://a.example.com/x\",\"key\":\"abc\"}", "The key"), ("{\"address\":\"https://a.example.com/x\",\"key\":\"0100000000000000000000000000000000000000000000000000000000000000\"}", "The key"),
        ("{\"address\":\"https://a.example.com/x\",\"key\":[]}", "The value of key"), ("{\"address\":\"https://a.example.com/x\",\"key\":\"KEY\",\"also\":\"https://*.b.com\"}", "update.also"), ("{\"adress\":\"x\"}", "Unknown setting adress"), ("true", "The value of update"),
    ] {
        let r = run_native(&json(u), &app(calls), None);
        assert!(r.errors.iter().any(|e| e.1.contains(words)), "{u}: {:?}", r.errors);
    }
    let r = run_native(&json(good).replace("\"version\":\"1.0\",", ""), &app(calls), None);
    assert!(r.errors.iter().any(|e| e.1.contains("needs id and version")), "{:?}", r.errors);
    let r = run_native("{}", &app(calls), None);
    assert!(r.errors.iter().any(|e| e.1.contains("checkUpdate needs update in recur.json")), "{:?}", r.errors);
    assert!(r.errors.iter().any(|e| e.1.contains("appVersion needs version")), "{:?}", r.errors);
    let r = run_native(&json(good), "export default function App() { return <p>x</p>; }", None);
    assert!(r.warnings.iter().any(|w| w.1.contains("never calls checkUpdate")), "{:?}", r.warnings);
    for call in ["checkUpdate(5);", "installUpdate({ onProgress: (s: string) => {}, E });", "checkUpdate({ onProgress: (n) => {}, E });"] {
        assert!(!run_native(&json(good), &app(call), None).errors.is_empty(), "{call}");
    }
}

#[test]
fn waiting_that_is_not_right() {
    let app = |body: &str| format!("import {{ useRef, useState, loadData }} from \"recur\";\nconst later = (ms: number) => new Promise<number>((resolve) => setTimeout(() => resolve(1), ms));\nexport default function App() {{\n  const [n, setN] = useState(0);\n  {body}\n  return <p>{{n}}</p>;\n}}\n");
    for (body, words) in [
        ("const f = () => { const a = await later(1); setN(a); };", "async"),
        ("const f = async () => { const a = await 5; };", "not a Promise"),
        ("const f = async () => { const a = later(1); setN(a); };", "Promise"),
        ("const f = async () => { setN(n > 0 ? await later(1) : 2); };", "await"),
        ("const f = async () => { if (await later(1) > 0) return 1; };", "return"),
        ("const f = async () => { const a = await later(1), b = await later(2); };", "one const per line"),
        ("const f = async () => { const [a, b] = await Promise.all([later(1)]); };", "The number of values here is 1"),
        ("const f = async () => { await Promise.any([later(1)]); };", "Promise.any"),
        ("const f = async () => { await Promise.race([1]); };", "Promise.race needs a list of Promises"),
        ("const f = async () => { await Promise.reject(\"x\"); };", "new Error"),
        ("const f = () => { later(1).then((x) => x, () => \"bad\"); };", "same type"),
        ("const f = async () => { const n = await later(1).catch(() => \"bad\"); };", "no value to keep"),
        ("const f = () => { throw new Error(\"x\"); };", "throw"),
        ("const f = async () => { throw \"x\"; };", "new Error"),
        ("const f = async (): number => 1;", "Promise"),
        ("later(1);", "while rendering"),
        ("if (n > 0) { const r = useRef(0); }", "at the top level of the component"),
        ("const r = useRef(0); const f = () => { r.current = \"x\"; };", "number"),
    ] {
        let r = run(&app(body), "");
        assert!(r.errors.iter().any(|e| e.1.contains(words)), "{body}\nwanted {words:?}, got {:#?}", r.errors);
    }
    let r = run("import { forwardRef } from \"recur\";\nexport default function App() { return null; }\n", "");
    assert!(r.errors.iter().any(|e| e.1.contains("forwardRef is not needed")), "{:?}", r.errors);
}

#[test]
fn title_bars_that_are_not_right() {
    let app = |body: &str| format!("import {{ useWindow, closeWindow }} from \"recur\";\nexport default function App() {{\n  {body}\n}}\n");
    for (body, words) in [
        ("return <button windowButton=\"zoom\">x</button>;", "windowButton"),
        ("return <div windowButton=\"close\">x</div>;", "windowButton"),
        ("const w = useWindow(1);\nreturn null;", "useWindow"),
        ("return <button onClick={closeWindow}>x</button>;", "onClick={() => closeWindow()}"),
        ("return <button onClick={() => closeWindow(1)}>x</button>;", "takes no values"),
    ] {
        let r = run_native("{\"titleBar\":\"custom\"}", &app(body), None);
        assert!(r.errors.iter().any(|e| e.1.contains(words)), "{body}: {:?}", r.errors);
    }
    error(&format!("import \"./app.css\";\n{}", app("return <p className=\"a\">x</p>;")), ".a { app-region: move; }", 1, "drag");
    let r = run_native("{\"titleBar\":\"none\"}", &app("return null;"), None);
    assert!(r.errors.iter().any(|e| e.1.contains("titleBar")), "{:?}", r.errors);
    // Nobody could move this window, or close it.
    let r = run_native("{\"titleBar\":\"custom\"}", "export default function App() { return <p>x</p>; }", None);
    assert!(r.errors.is_empty() && r.warnings.len() == 2, "{:?} {:?}", r.errors, r.warnings);
}

#[test]
fn clipboard_and_open_url_errors() {
    let app = |call: &str| format!("import {{ readClipboard, writeClipboard, openUrl }} from \"recur\";\nexport default function App() {{\n  return <button onClick={{() => {{ {call}; }}}}>x</button>;\n}}\n");
    for (json, call, words) in [
        ("{}", "readClipboard({ onDone: () => {}, onError: () => {} })", "clipboard:read"),
        ("{}", "writeClipboard(\"hi\", { onDone: () => {}, onError: () => {} })", "clipboard:write"),
        ("{}", "openUrl(\"https://example.com/docs\", { onDone: () => {}, onError: () => {} })", "open:https://example.com"),
        ("{\"permissions\":[\"open:https://example.com\"]}", "openUrl(\"javascript:alert(1)\", { onDone: () => {}, onError: () => {} })", "cannot be used"),
        ("{\"permissions\":[\"open:https://example.com\"]}", "openUrl(\"file:///etc/passwd\", { onDone: () => {}, onError: () => {} })", "cannot be used"),
        ("{\"permissions\":[\"open:https://example.com\"]}", "openUrl(\"http://example.com\", { onDone: () => {}, onError: () => {} })", "http:// cannot be used"),
        ("{\"permissions\":[\"open:https://example.com/\"]}", "openUrl(\"https://example.com\", { onDone: () => {}, onError: () => {} })", "cannot be used"),
        ("{\"permissions\":[\"open:https://*\"]}", "openUrl(\"https://example.com\", { onDone: () => {}, onError: () => {} })", "cannot be used"),
    ] {
        let r = run_native(json, &app(call), None);
        assert!(r.errors.iter().any(|e| e.1.contains(words)), "{json} / {call} wanted {words:?}, got {:#?}", r.errors);
    }
}

/// An app folder with extra files, written as (path, text).
fn run_files(json: &str, app: &str, files: &[(&str, &str)]) -> Report {
    static N: AtomicU32 = AtomicU32::new(0);
    let dir: PathBuf = std::env::temp_dir().join(format!("recur-pkg-errors-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("recur.json"), json).unwrap();
    std::fs::write(dir.join("src/App.tsx"), app).unwrap();
    for (p, t) in files {
        let f = dir.join(p);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(f, t).unwrap();
    }
    let (diags, rust) = match compile(&dir) {
        Ok(o) => (o.warnings, o.code),
        Err(f) => (f.diags, String::new()),
    };
    let _ = std::fs::remove_dir_all(&dir);
    let (errors, warnings): (Vec<_>, Vec<_>) = diags.into_iter().partition(|d| d.level == Level::Error);
    let [errors, warnings] = [errors, warnings].map(|l| l.into_iter().map(|d| (0, format!("{} {}", d.message, d.hint.unwrap_or_default()))).collect());
    Report { errors, warnings, rust }
}

#[test]
fn package_errors() {
    let app = "import { A } from \"kit\";\nexport default function App() {\n  return <A />;\n}\n";
    let ok_index = ("pk/kit/src/index.tsx", "export function A() { return <p>a</p>; }\n");
    let cases: Vec<(&str, Vec<(&str, &str)>, &str)> = vec![
        (r#"{"packages":{"Bad Name":"./pk/kit"}}"#, vec![ok_index], "cannot be used"),
        (r#"{"packages":{"kit":"./pk/nowhere"}}"#, vec![ok_index], "Cannot find the folder"),
        (r#"{"packages":{"kit":{"path":"./pk/kit","version":"2.0.0"}}}"#, vec![ok_index, ("pk/kit/recur-package.json", r#"{"version":"1.0.0"}"#)], "requires"),
        (r#"{"packages":{"kit":"./pk/kit"}}"#, vec![ok_index, ("pk/kit/recur-package.json", r#"{"permissions":["clipboard:read"]}"#)], "needs the permission"),
        (r#"{"packages":{"kit":"./pk/kit"}}"#, vec![ok_index, ("pk/kit/recur-package.json", r#"{"bogus":1}"#)], "bogus"),
        (r#"{"packages":{"kit":"./pk/kit"}}"#, vec![ok_index, ("pk/kit/recur-package.json", r#"{"entry":"../x.tsx"}"#)], "Cannot find the entry"),
        (r#"{"packages":{"kit":"./pk/kit"}}"#, vec![("pk/kit/readme.txt", "x")], "no entry file"),
        (r#"{"packages":{"kit":{"version":"1.0.0"}}}"#, vec![ok_index], "needs a path"),
        (r#"{}"#, vec![], "packages"),
        (r#"{"packages":{"kit":"."}}"#, vec![], "has the app itself in it"),
        (r#"{"packages":{"kit":"./pk/kit","two":"./pk/../pk/kit"}}"#, vec![ok_index], "are the same folder"),
        (r#"{"packages":{"kit":"./pk/kit"}}"#, vec![("pk/kit/index.tsx", "export { A } from \"./a\";\n"), ("pk/kit/a.tsx", ok_index.1)], "export ... from is not supported yet"),
        (r#"{"packages":{"kit":"./pk/kit"}}"#, vec![ok_index, ("pk/kit/native/Cargo.toml", "")], "cannot bring Rust crates yet"),
        // A package has no way out of its folder.
        (r#"{"packages":{"kit":"./pk/kit"}}"#, vec![("pk/kit/index.tsx", "import { s } from \"../../src/s\";\nexport function A() { return <p>{s}</p>; }\n"), ("src/s.ts", "export const s = \"s\";\n")], "../../src/s is outside of the package \"kit\""),
        (r#"{"packages":{"kit":"./pk/kit"}}"#, vec![("pk/kit/index.tsx", "import \"../../src/s.css\";\nexport function A() { return <p>a</p>; }\n"), ("src/s.css", "")], "../../src/s.css is outside of the package \"kit\""),
        (r#"{"packages":{"kit":"./pk/kit"}}"#, vec![("pk/kit/index.tsx", "import s from \"../s.svg\";\nexport function A() { return <img src={s} />; }\n"), ("pk/s.svg", "<svg/>")], "../s.svg is outside of the package \"kit\""),
    ];
    for (json, files, words) in cases {
        let r = run_files(json, app, &files);
        assert!(r.errors.iter().any(|e| e.1.contains(words)), "{json} wanted {words:?}, got {:#?}", r.errors);
    }
    let r = run_files(r#"{"packages":{"kit":"./pk/kit"}}"#, "import { A } from \"kit/a\";\nimport d from \"kit/d.json\";\nexport default function App() { return null; }\n", &[ok_index, ("pk/kit/d.json", "{}")]);
    assert!(r.errors[0].1.contains("Cannot find the file kit/a") && r.errors[1].1.contains("This kind of file cannot be imported yet"), "{:#?}", r.errors);
}

#[test]
fn a_package_can_do_only_what_it_lists() {
    let button = |call: &str| format!("import {{ readClipboard, fetchText, openUrl, readText, useState }} from \"recur\";\nexport function A() {{\n  const [u] = useState(\"https://b.com/x\");\n  return <button onClick={{() => {call}}}>a</button>;\n}}\n");
    let ends = "{ onDone: () => {}, onError: () => {} }";
    let command = "import { command } from \"recur\";\nexport const c = command<{ n: number }, { n: number }>(\"a.b\");\nexport function A() { return null; }\n".to_string();
    let image = "import { useState } from \"recur\";\nexport function A() { const [u] = useState(\"\"); return <img src={u} />; }\n".to_string();
    // The app may do all of this, the package none of it until it says so.
    let json = r#"{"id":"my-app","permissions":["clipboard:read","files:read","command:a.b","open:https://b.com","network:https://b.com"],"packages":{"kit":"./pk/kit"}}"#;
    for (code, needs) in [
        (button(&format!("readClipboard({ends})")), &["clipboard:read"][..]),
        (button(&format!("readText(\"x.txt\", {ends})")), &["files:read"]),
        (button(&format!("fetchText(\"https://b.com/x\", {ends})")), &["network:https://b.com"]),
        // Nobody can tell which address this will be.
        (button(&format!("fetchText(u, {ends})")), &["network:https://b.com"]),
        (button(&format!("openUrl(u, {ends})")), &["open:https://b.com"]),
        (image, &["files:read", "network:https://b.com"]),
        (command, &["command:a.b"]),
    ] {
        // However the app gets to the file, it is a part of the package.
        for from in ["kit", "../pk/kit/index"] {
            let app = format!("import {{ A }} from \"{from}\";\nexport default function App() {{ return <A />; }}\n");
            let native = ("pk/kit/native/mod.rs", "pub fn a_b(");
            let r = run_files(json, &app, &[("pk/kit/index.tsx", &code), native]);
            assert_eq!(r.errors.len(), needs.len(), "{code}: {:#?}", r.errors);
            for (e, p) in r.errors.iter().zip(needs) {
                assert!(e.1.contains(&format!("needs the permission {p}, but the package \"kit\" does not list it")), "{code}: {e:?}");
            }
            let list = format!("{{\"permissions\":{needs:?}}}");
            let r = run_files(json, &app, &[("pk/kit/index.tsx", &code), native, ("pk/kit/recur-package.json", &list)]);
            assert!(r.errors.is_empty(), "{code}: {:#?}", r.errors);
        }
    }
    // What the app hands over is still code of the app.
    let app = "import { A } from \"kit\";\nimport { useState } from \"recur\";\nexport default function App() {\n  const [u] = useState(\"\");\n  return <A><img src={u} /></A>;\n}\n";
    let r = run_files(json, app, &[("pk/kit/index.tsx", "import { type ReactNode } from \"recur\";\nexport function A({ children }: { children: ReactNode }) { return <div>{children}</div>; }\n")]);
    assert!(r.errors.is_empty(), "{:#?}", r.errors);
    // Taking it out of recur.json alone would only bring the next error.
    let r = run_files(r#"{"permissions":["clipboard:read"],"packages":{"kit":"./pk/kit"}}"#, "export default function App() { return null; }\n", &[("pk/kit/index.tsx", ""), ("pk/kit/recur-package.json", r#"{"permissions":["clipboard:read"]}"#)]);
    assert!(r.errors.is_empty() && r.warnings[0].1.contains("The package \"kit\" lists it"), "{:?}", r.warnings);
}

#[test]
fn two_commands_cannot_have_one_name() {
    let code = "import { command } from \"recur\";\nexport const c = command<{ n: number }, { n: number }>(\"a.b\");\n";
    let list = r#"{"permissions":["command:a.b"]}"#;
    let app = "import { c } from \"kit\";\nimport { c as d } from \"two\";\nexport default function App() { return null; }\n";
    let r = run_files(r#"{"permissions":["command:a.b"],"packages":{"kit":"./kit","two":"./two"}}"#, app, &[
        ("kit/index.ts", code), ("kit/recur-package.json", list), ("kit/native/mod.rs", "pub fn a_b("), ("two/index.ts", code), ("two/recur-package.json", list), ("two/native/mod.rs", "pub fn a_b("),
    ]);
    assert!(r.errors.len() == 1 && r.errors[0].1.contains("There is already a command a.b in the package \"kit\""), "{:?}", r.errors);
}

#[test]
fn utility_types_and_record_errors() {
    let wrap = |extra: &str, body: &str| {
        format!(
            "import {{ useState }} from \"recur\";\n{extra}\nexport default function App() {{\n{body}\n}}\n"
        )
    };
    let user_ty = "type User = { id: number; name: string; bio?: string };";
    for (extra, body, words) in [
        // Partial on non-object
        ("", "const x: Partial<number> = 1; return null;", "Partial expects an object type"),
        // Required on non-object
        ("", "const x: Required<string> = \"a\"; return null;", "Required expects an object type"),
        // Required strips ? so missing field is rejected
        (user_ty, "const u: Required<User> = { id: 1, name: \"a\" }; return null;", "Missing bio"),
        // Pick unknown field with Did you mean hint
        (user_ty, "const u: Pick<User, \"nmae\"> = { nmae: \"a\" }; return null;", "Did you mean name"),
        // Pick with non-literal key
        (user_ty, "const u: Pick<User, string> = {}; return null;", "Pick keys must be string literals"),
        // Omit strips field so reading it fails
        (user_ty, "const u: Omit<User, \"bio\"> = { id: 1, name: \"a\" }; return <p>{u.bio}</p>;", "has no bio"),
        // Record with unsupported key type
        ("", "const r: Record<number, string> = {}; return null;", "Record<number, ...> is not supported yet"),
        // Record<string, V> lookup returns V | undefined so unguarded use fails
        ("", "const r: Record<string, number> = { a: 1 }; return <p>{r[\"a\"] + 1}</p>;", "may have no value"),
        // keyof on non-object
        ("type K = keyof number;", "const k: K = \"a\"; return null;", "keyof expects an object type"),
        // The fields of a type are not known inside of it
        ("type Node = { id: number; next?: Partial<Node> };", "const n: Node = { id: 1 }; return null;", "Partial cannot be used on Node inside of Node itself"),
        ("", "const r: Record<\"my-key\", number> = { a: 1 }; return null;", "The key \"my-key\" must be a plain word"),
        // A key that is not there: an error when it is written out, and undefined when it is in a variable
        ("", "const r: Record<\"home\" | \"about\", number> = { home: 1, about: 2 }; return <p>{r[\"hoem\"]}</p>;", "Did you mean home"),
        ("", "const r: Record<\"a\" | \"b\", number> = { a: 1, b: 2 }; const k: \"a\" | \"b\" = \"b\"; return <p>{r[k] + 1}</p>;", "may have no value"),
        (user_ty, "const u: User = { id: 1, name: \"a\" }; const k: keyof User = \"id\"; return <p>{u[k]}</p>;", "[ ] needs all fields of the object to have the same type"),
        // Neither a Record nor an object is a list
        ("", "const r: Record<string, number> = {}; r[\"a\"] = 1; return null;", "{ ...counts, [key]: value }"),
        (user_ty, "const u: User = { id: 1, name: \"a\" }; u[\"id\"] = 2; return null;", "An object cannot be changed directly"),
        // A name that is only known while the app runs
        (user_ty, "const u: User = { id: 1, name: \"a\" }; const k: \"id\" | \"name\" = \"id\"; const v: User = { ...u, [k]: 2 }; return null;", "An object needs names that are known when compiling"),
        ("", "const r: Record<string, number> = { __proto__: 1 }; return null;", "This cannot be a key of a Record"),
        ("", "const r: Record<string, number> = { a: 1 }; return <p>{Object.entries(r).map(([k]) => k)}</p>;", "Object.entries only works in for...of"),
        ("", "const r: Record<string, number | undefined> = { a: 1 }; return <p>{JSON.stringify(r)}</p>;", "JSON has no undefined"),
        // Whether an optional field was left out is not known when it holds nothing
        (user_ty, "const p: Partial<User> = { bio: undefined }; const u: User = { id: 1, name: \"a\", bio: \"b\" }; const v: User = { ...u, ...p }; return null;", "bio may be undefined here"),
        ("type Note = { text: string | null };", "const p: Partial<Note> = { text: null }; const n: Note = { text: \"a\" }; const v: Note = { ...n, ...p }; return null;", "text can be left out or null"),
        ("", "const o: { a?: number | null } = { a: null }; for (const [k, v] of Object.entries(o)) console.log(k); return null;", "a can be left out or null"),
        ("", "const o: { a?: number; b: number } = { a: undefined, b: 1 }; for (const [k, v] of Object.entries(o)) console.log(k); return null;", "a may be undefined here"),
        ("function C(props: { a?: number }) { const v = { ...{ a: 1 }, ...props }; return <p>{v.a}</p>; }", "const xs = [1]; return <C a={xs[0]} />;", "a may be undefined here"),
        // JavaScript would list b first
        ("type Two = { a: number; b: number };", "const o: Two = { b: 1, a: 2 }; const r: Record<string, number> = o; return null;", "in this order: a, b"),
    ] {
        let r = run(&wrap(extra, body), "");
        assert!(
            r.errors.iter().any(|e| e.1.contains(words)),
            "extra={extra}\nbody={body}\nwanted {words:?}, got {:#?}",
            r.errors
        );
    }
}

#[test]
fn classes_in_layers_can_change_a_package() {
    let r = run_files(
        r#"{"packages":{"kit":"./pk/kit"}}"#,
        "import \"./app.css\";\nimport { A } from \"kit\";\nexport default function App() { return <A />; }\n",
        &[
            ("src/app.css", "@layer utilities { .red { color: #f00; } }"),
            ("pk/kit/index.tsx", "import \"./kit.css\";\nexport function A() { return <p className=\"kit red\">a</p>; }\nexport function B() { return <p className=\"spare\">b</p>; }\n"),
            ("pk/kit/kit.css", "p.kit { color: #00f; }\n.spare { color: #0f0; }"),
        ],
    );
    assert!(r.errors.is_empty(), "{:#?}", r.errors);
    let at = |s: &str| r.rust.find(s);
    // The later rule wins, although the one of the package weighs more and is in no layer.
    assert!(at("Decl::Color(0xff0000ff)").unwrap() < at("Decl::Color(0xffff0000)").unwrap());
    // Nothing on the page uses the other component.
    assert_eq!(at("Decl::Color(0xff00ff00)"), None);
}

#[test]
fn discriminated_unions_errors() {
    let wrap = |extra: &str, body: &str| {
        format!(
            "import {{ useState }} from \"recur\";\n{extra}\nexport default function App() {{\n{body}\n}}\n"
        )
    };
    let action_ty = "type Action = { type: \"add\"; value: number } | { type: \"reset\" };";
    for (extra, body, words) in [
        // Missing required variant field
        (action_ty, "const a: Action = { type: \"add\" }; return null;", "Missing value"),
        // Unknown tag value
        (action_ty, "const a: Action = { type: \"remove\" }; return null;", "is not a valid type"),
        // Non-literal tag when constructing
        (action_ty, "const t: string = \"add\"; const a: Action = { type: t, value: 1 }; return null;", "must be a literal value"),
        // One of the tags it can have here needs more
        (action_ty, "const on = 1 > 0; const a: Action = { type: on ? \"reset\" : \"add\" }; return null;", "Missing value, which Action needs when type is \"add\""),
        // Nothing in a field that this one must have
        (action_ty, "const n = [1].find((x) => x > 1); const a: Action = { type: \"add\", value: n }; return null;", "This is number | undefined"),
        (
            "type Add = { type: \"add\"; value: number };\ntype Action = Add | { type: \"reset\" };",
            "const n = [1].find((x) => x > 1); const add: Add = { type: \"add\", value: 1 }; const a: Action = { ...add, value: n }; return null;",
            "This is number | undefined",
        ),
        (&format!("{action_ty}\nfunction Row(p: Action) {{ return <p>{{p.type}}</p>; }}"), "const n = [1].find((x) => x > 1); return <Row type=\"add\" value={n} />;", "This is number | undefined"),
        // What one has, with the tag of another
        (
            "type Add = { type: \"add\"; value: number };\ntype Action = Add | { type: \"set\"; to: number };",
            "const add: Add = { type: \"add\", value: 1 }; const a: Action = { ...add, type: \"set\" }; return null;",
            "Missing to, which Action needs when type is \"set\"",
        ),
        (
            "type Shape = { k: \"c\"; r: number } | { k: \"s\"; side: number };",
            "const s: Shape = { k: \"c\", r: 1 }; const t = { ...s, ...{ r: 2 } }; return null;",
            "is a union, which cannot be put together with another object yet",
        ),
        ("type Shape = { k: \"c\"; r: number } | { k: \"s\"; side: number };\ntype Some = Partial<Shape>;", "const s: Some = { k: \"c\" }; return null;", "because it is a union"),
        // Another tag without what it needs
        (action_ty, "const [a, setA] = useState<Action>({ type: \"reset\" }); return <button onClick={() => setA({ ...a, type: \"add\" })}>go</button>;", "Missing value"),
        // A union that may be another variant than the one that is needed
        (
            "interface Circle { kind: \"circle\"; r: number }\ninterface Dot { kind: \"dot\" }\ntype Shape = Circle | Dot;\nconst area = (c: Circle): number => c.r;",
            "const [s] = useState<Shape>({ kind: \"dot\" }); return <p>{area(s)}</p>;",
            "Check first which one it is, such as if (value.kind === \"circle\")",
        ),
        // Props that belong to another variant, or are missing for this one
        (&format!("{action_ty}\nfunction Row(p: Action) {{ return <p>{{p.type}}</p>; }}"), "return <Row type=\"add\" />;", "Missing value"),
        (&format!("{action_ty}\nfunction Row(p: Action) {{ return <p>{{p.type}}</p>; }}"), "return <Row type=\"reset\" value={1} />;", "Field value does not exist"),
        // A function that may have changed it in between
        (
            action_ty,
            "const go = () => { let a: Action = { type: \"add\", value: 1 }; const swap = () => { a = { type: \"reset\" }; }; if (a.type === \"add\") { swap(); console.log(a.value + 1); } }; return <button onClick={go}>go</button>;",
            "keep the value in a const before the check",
        ),
        (
            action_ty,
            "const go = () => { let a: Action = { type: \"add\", value: 1 }; const swap = (): boolean => { a = { type: \"reset\" }; return true; }; if (a.type === \"add\" && swap() && a.value > 0) console.log(1); }; return <button onClick={go}>go</button>;",
            "keep the value in a const before the check",
        ),
        (
            action_ty,
            "const go = () => { let a: Action = { type: \"add\", value: 1 }; const swap = (n: number): void => { a = { type: \"reset\" }; }; if (a.type === \"add\") { [1].forEach(swap); console.log(a.value + 1); } }; return <button onClick={go}>go</button>;",
            "keep the value in a const before the check",
        ),
        // What was an object while it was read, and then turned out to be one or null
        ("type Item = { next: Item } | null;", "const [i] = useState<Item>(null); return <p>{i === null ? \"none\" : \"some\"}</p>;", "refers to itself in a circle"),
        // Nothing checks what Rust gives back
        (&format!("import {{ command }} from \"recur\";\n{action_ty}\nconst next = command<string, Action>(\"next\");"), "return null;", "is a union, which a Rust command cannot give back yet"),
        // Field belonging to another variant
        (action_ty, "const a: Action = { type: \"reset\", value: 1 }; return null;", "does not exist"),
        // Accessing variant field without narrowing
        (action_ty, "const [a, setA] = useState<Action>({ type: \"reset\" }); return <p>{a.value + 1}</p>;", "Check first which one it is, such as if (a.type === \"add\")"),
        // Non-exhaustive switch in non-void function
        (
            action_ty,
            "function f(a: Action): number { switch (a.type) { case \"add\": return a.value; } }\nreturn <p>{f({ type: \"reset\" })}</p>;",
            "must return number on every path",
        ),
        // Conflicting field types across variants
        (
            "type Bad = { kind: \"a\"; v: number } | { kind: \"b\"; v: string };",
            "const b: Bad = { kind: \"a\", v: 1 }; return null;",
            "different types",
        ),
        // Non-discriminated object union (no literal tag)
        (
            "type Plain = { a: number } | { b: string };",
            "const p: Plain = { a: 1 }; return null;",
            "A union of different types",
        ),
    ] {
        let r = run(&wrap(extra, body), "");
        assert!(
            r.errors.iter().any(|e| e.1.contains(words)),
            "extra={extra}\nbody={body}\nwanted {words:?}, got {:#?}",
            r.errors
        );
    }
}

#[test]
fn context_and_custom_hooks_errors() {
    let cases = [
        (
            "import { createContext } from \"recur\";\nexport default function App() {\n  const C = createContext(\"a\");\n  return null;\n}",
            "top level of a file",
        ),
        (
            "import { createContext } from \"recur\";\nconst C = createContext(null);\nexport default function App() { return null; }",
            "createContext<User | null>",
        ),
        (
            "import { createContext, useContext } from \"recur\";\nconst C = createContext(\"a\");\nexport default function App() {\n  if (true) { const v = useContext(C); }\n  return null;\n}",
            "top level of the component",
        ),
        (
            "import { createContext } from \"recur\";\nconst C = createContext(\"a\");\nexport default function App() {\n  return <C.Provider><p>x</p></C.Provider>;\n}",
            "missing value",
        ),
        (
            "import { createContext } from \"recur\";\nconst C = createContext(\"a\");\nexport default function App() {\n  return <C.Provider value={42}><p>x</p></C.Provider>;\n}",
            "string",
        ),
        (
            "import { createContext } from \"recur\";\nconst C = createContext(\"a\");\nexport default function App() {\n  return <C.Consumer><p>x</p></C.Consumer>;\n}",
            "Provider",
        ),
        (
            "import { useState } from \"recur\";\nasync function useBad() {\n  const [n] = useState(0);\n  return n;\n}\nexport default function App() { return null; }",
            "custom hook cannot be async",
        ),
        (
            "import { useState } from \"recur\";\nfunction useVal() {\n  const [n] = useState(0);\n  return n;\n}\nexport default function App() {\n  if (true) { const v = useVal(); }\n  return null;\n}",
            "top level of the component",
        ),
        (
            "import { useState } from \"recur\";\nfunction useVal() {\n  const [n] = useState(0);\n  return n;\n}\nexport default function App() {\n  const [show] = useState(true);\n  const v = show ? useVal() : 0;\n  return <p>{v}</p>;\n}",
            "top level of the component",
        ),
        (
            "import { useState } from \"recur\";\nfunction useVal() {\n  const [n] = useState(0);\n  return n;\n}\nexport default function App() {\n  return <button onClick={useVal}>x</button>;\n}",
            "custom hook",
        ),
    ];
    for (src, words) in cases {
        let r = run(src, "");
        assert!(
            r.errors.iter().any(|e| e.1.contains(words)),
            "{src}\nwanted {words:?}, got {:#?}",
            r.errors
        );
    }
}


/// Forms that components are written in, all of which TypeScript takes too.
#[test]
fn what_components_are_made_of() {
    let source = r##"import { useRef, useState, type ReactNode } from "recur";
import "./app.css";
type Named = { label: string; hint?: string };
type RowProps = Named & { value: number; open?: boolean; children?: ReactNode };
const COLORS = ["one", "two"];

function Row({ label, hint, value, open = false, children }: RowProps) {
  const box = useRef<HTMLDivElement>(null);
  const [wide, setWide] = useState(0);
  const calm = matchMedia("(prefers-reduced-motion: reduce)").matches;
  return (
    <div
      ref={box}
      className={COLORS[value % 2]!}
      role={open ? "listbox" : "menu"}
      aria-label={label}
      aria-expanded={open}
      style={{ width: `${value}%`, height: open ? "auto" : 0, left: calm ? undefined : value, opacity: value / 100, backgroundColor: "white" }}
      onClick={() => setWide(box.current?.getBoundingClientRect().width ?? 0)}
    >
      {hint} {wide}
      {open && children}
      <svg viewBox="0 0 10 10" preserveAspectRatio="none">
        <path d={`M0 0L${value} 5`} fill="none" stroke="#ff0000" vectorEffect="non-scaling-stroke" />
      </svg>
    </div>
  );
}

export default function App() {
  const [day, setDay] = useState<Date | null>(null);
  const pick = (then: (d: Date) => void) => <button onClick={() => then(new Date())}>{day ? `${day.getDate()}` : "none"}</button>;
  const rows = [{ label: "a", value: 1 }, { label: "b", value: 2, hint: "h" }];
  const cells: ReactNode[][] = [["text", 5, <b>bold</b>]];
  return (
    <div>
      {pick(setDay)}
      {rows.map((r) => <Row key={r.label} label={r.label} value={r.value} hint={r.hint} open>{r.value}</Row>)}
      {cells.map((c, n) => <p key={n}>{c.map((x, i) => <span key={i}>{x}</span>)}</p>)}
    </div>
  );
}
"##;
    let r = run(source, ".one { top: 0; }\n.two { top: 1px; }\n.three { top: 2px; }");
    assert!(r.errors.is_empty(), "{:#?}", r.errors);
    // The names in COLORS are known, so what is not among them can still be left out.
    assert!(r.warnings.is_empty() && r.rust.contains("\"two\"") && !r.rust.contains("\"three\""), "{:#?}", r.warnings);
    error("type A = { x: number } & { x: string };\nexport default function App() { const a: A = { x: 1 }; return <p>{a.x}</p>; }", "", 1, "Both sides of & have the field x");
}
