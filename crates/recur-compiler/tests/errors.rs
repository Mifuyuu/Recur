//! Everything unsupported must be reported, on the right line, with words that help.
use recur_compiler::compile;
use recur_compiler::diag::Level;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

struct Report {
    errors: Vec<(usize, String)>,
    warnings: Vec<(usize, String)>,
}

fn run(app: &str, css: &str) -> Report {
    static N: AtomicU32 = AtomicU32::new(0);
    let dir: PathBuf = std::env::temp_dir().join(format!("recur-errors-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("recur.json"), "{}").unwrap();
    std::fs::write(dir.join("src/App.tsx"), app).unwrap();
    std::fs::write(dir.join("src/app.css"), css).unwrap();
    let diags = match compile(&dir) {
        Ok(o) => o.warnings,
        Err(f) => f.diags,
    };
    let mut r = Report { errors: vec![], warnings: vec![] };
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
        ("return <img src=\"a.png\" />;", 4, "ต้องเป็นรูปที่ import"),
        ("return <img src=\"https://x.com/a.png\" />;", 4, "ต้องมีสิทธิ์ network:https://x.com"),
        ("return <img />;", 4, "<img> ต้องมี src"),
        ("return <video />;", 4, "ยังไม่รองรับ <video>"),
        ("return <input type=\"number\" />;", 4, "ยังไม่รองรับ type=\"number\""),
        ("return <input type=\"checkbox\" value=\"x\" placeholder=\"y\" />;", 4, "placeholder"),
        ("return <input checked={true} />;", 4, "ช่องข้อความไม่มี checked"),
        ("return <input>x</input>;", 4, "input"),
        ("return <input ref={1} />;", 4, "ref ต้องเป็นของที่ได้จาก useRef"),
        ("return <label htmlFor=\"x\">a</label>;", 4, "ยังไม่รองรับ htmlFor"),
        ("return <p onChange={() => {}}>a</p>;", 4, "onChange"),
        ("return <input onChange={(e) => console.log(e.key)} />;", 4, ".key"),
        ("return <input onKeyDown={(e) => console.log(e.clientX)} />;", 4, "ยังไม่รองรับ .clientX"),
        ("return <ul></ul>;", 4, "ใช้ div แทน"),
        ("return <divv>x</divv>;", 4, "หมายถึง div"),
        ("return <div style={{ color: \"red\" }}>x</div>;", 4, "ยังไม่รองรับ style"),
        ("return <div class=\"a\">x</div>;", 4, "ใช้ className"),
        ("return <div onMouseEnter={() => {}}>x</div>;", 4, "ยังไม่รองรับ onMouseEnter"),
        ("return <div id=\"x\">x</div>;", 4, "ยังไม่รองรับ id"),
        ("const p = 1;\nreturn <div {...p}>x</div>;", 5, "{...props}"),
        ("const [a, setA] = useState(0);\nsetA(1);\nreturn <p>{a}</p>;", 5, "ระหว่างวาดหน้าจอ"),
        ("const [a, setA] = useState([]);\nreturn <p>{a.length}</p>;", 4, "รายการว่าง"),
        ("if (true) {\n const [a] = useState(0);\n}\nreturn <p>x</p>;", 5, "บนสุดของคอมโพเนนต์"),
        ("const n = 0;\nreturn <button onClick={() => { n = 1; }}>x</button>;", 5, "ไม่ได้ประกาศด้วย let"),
        ("const [n, setN] = useState(0);\nreturn <button onClick={() => n++}>x</button>;", 5, "เรียกตัวตั้งค่า"),
        ("const o = { a: 1 };\nreturn <button onClick={() => { o.a = 2; }}>x</button>;", 5, "{ ...item, done: true }"),
        ("const a = [1];\nreturn <button onClick={() => { a[0] = 2; }}>x</button>;", 5, "items.map"),
        ("for (const x in { a: 1 }) {}\nreturn null;", 4, "for...in"),
        ("for (const x of 5) {}\nreturn null;", 4, "วนลูปใน number ไม่ได้"),
        ("break;\nreturn null;", 4, "ในลูปเท่านั้น"),
        ("a: while (true) { break a; }\nreturn null;", 4, "ยังไม่รองรับ"),
        ("let x;\nreturn null;", 4, "ต้องบอกชนิด"),
        ("let x = null;\nreturn null;", 4, "string | null"),
        ("const a = [1, 2];\nconst b = a[0] + 1;\nreturn null;", 5, "number | undefined จึงอาจไม่มีค่า"),
        ("const o = { a: 1 };\nreturn <p>{o[\"a\"]}</p>;", 5, "ใช้ .ชื่อฟิลด์"),
        ("const n: string | null = \"\";\nreturn <p>{n.length}</p>;", 5, "ตรวจก่อนด้วย if (value !== null)"),
        ("const n: number | null = 0;\nconst t = \"\";\nreturn <div>{t && n && <p>x</p>}</div>;", 6, "แสดงเลข 0"),
        ("const n: string | undefined = \"\";\nconst m: string | null = n;\nreturn null;", 5, "value ?? null"),
        ("const n: string | null | undefined = \"\";\nconst m = n === null;\nreturn null;", 5, "== null"),
        ("const n = 1;\nconst m = n === null;\nreturn null;", 5, "ไม่มีทางเป็น null"),
        ("const n = 1;\nconst m = n ?? 2;\nreturn null;", 5, "มีค่าเสมอ"),
        ("const n = \"a\";\nconst m = n?.length;\nreturn null;", 5, "ใช้ . แทน"),
        // What was checked may be something else when the function runs.
        ("let n: string | null = \"a\";\nconst f = () => { if (n !== null) { [1].forEach(() => { const l = n.length; }); } };\nn = null;\nreturn null;", 5, "string | null จึงอาจไม่มีค่า"),
        ("let n: string | null = \"a\";\nif (n === null) return null;\nfor (let i = 0; i < 2; i++) {\n const l = n.length;\n n = null;\n}\nreturn null;", 7, "string | null จึงอาจไม่มีค่า"),
        ("switch (1) {\n case 1: console.log(1);\n case 2: console.log(2);\n}\nreturn null;", 5, "ไม่มี break"),
        ("switch ([1]) {}\nreturn null;", 4, "switch ใช้กับ"),
        ("const a = [1, 2];\nreturn <button onClick={() => a.push(3)}>x</button>;", 5, "ใช้ [...items, x]"),
        ("const a = [2, 1].sort();\nreturn null;", 4, "(a, b) => a - b"),
        ("const a = [2, 1];\nconst b = a.sort((x, y) => x - y);\nreturn null;", 5, "toSorted"),
        ("return <p>{1 == 1 ? \"a\" : \"b\"}</p>;", 4, "ใช้ === แทน =="),
        ("return <p>{1 === \"1\" ? \"a\" : \"b\"}</p>;", 4, "ไม่มีทางเท่ากัน"),
        ("const n = 3;\nreturn <div>{n && <p>x</p>}</div>;", 5, "ต้องเป็น boolean แต่ได้ number"),
        ("return <p>{true}</p>;", 4, "true/false ไม่แสดง"),
        ("const o = { a: 1 };\nreturn <p>{o}</p>;", 5, "แสดง { a: number }"),
        ("const o = { name: 1 };\nreturn <p>{o.nmae}</p>;", 5, "หมายถึง name"),
        ("const cuont = 1;\nreturn <p>{count}</p>;", 5, "หมายถึง cuont"),
        ("const x: { a: number; a: number } = { a: 1 };\nreturn null;", 4, "มี a ซ้ำ"),
        ("const x: any = 1;\nreturn null;", 4, "any"),
        ("const x: null = null;\nreturn null;", 4, "null และ undefined"),
        ("const x: number = null;\nreturn null;", 4, "เติม | null"),
        ("const x: string = 1;\nreturn null;", 4, "ต้องเป็น string แต่ได้ number"),
        ("fetch(\"x\");\nreturn null;", 4, "ไม่มี fetch"),
        ("useEffect(() => {}, []);\nreturn null;", 4, "useEffect"),
        ("const r = useRef(0);\nreturn null;", 4, "useRef"),
        ("setTimeout(() => {}, 1);\nreturn null;", 4, "setTimeout"),
        ("return <button onClick={console.log(\"x\")}>x</button>;", 4, "เรียกฟังก์ชันทันที"),
        ("return <p>&foo;</p>;", 4, "&foo;"),
        ("return <Nope />;", 4, "ไม่พบคอมโพเนนต์ Nope"),
        ("const f = (n) => n;\nreturn null;", 4, "ต้องบอกชนิด"),
        ("const s = \"a\"?.length;\nreturn null;", 4, "?."),
        ("return <p>{", 5, "ไวยากรณ์"),
        ("const a = Math.fround(1);\nreturn null;", 4, "Math.fround"),
        ("const x = 5;", 3, "ต้อง return JSX ทุกทาง"),
    ] {
        error(&app(body), "", line, words);
    }
}

#[test]
fn components_and_files() {
    let row = "function Row({ title, size = 1 }: { title: string; size?: number }) {\n  return <p>{title}{size}</p>;\n}\nexport default function App() {\n";
    error(&format!("{row}  return <Row />;\n}}"), "", 5, "ขาด title");
    error(&format!("{row}  return <Row title={{1}} />;\n}}"), "", 5, "ต้องเป็น string แต่ได้ number");
    error(&format!("{row}  return <Row titel=\"x\" />;\n}}"), "", 5, "หมายถึง title");
    error(&format!("{row}  return <Row title=\"x\">y</Row>;\n}}"), "", 5, "ไม่รับเนื้อหาข้างใน");
    error("function Row({ a }: { a?: number }) {\n  return <p>{a + 1}</p>;\n}\nexport default function App() {\n  return <Row />;\n}", "", 2, "number | undefined จึงอาจไม่มีค่า");
    error("function f(a?: number) {\n  return a + 1;\n}\nexport default function App() {\n  return null;\n}", "", 2, "number | undefined จึงอาจไม่มีค่า");
    error("import { useState } from \"react\";\nexport default function App() {\n  return null;\n}", "", 1, "เปลี่ยน \"react\" เป็น \"recur\"");
    error("import x from \"lodash\";\nexport default function App() {\n  return null;\n}", "", 1, "npm");
    error("import x from \"./gone\";\nexport default function App() {\n  return null;\n}", "", 1, "ไม่พบไฟล์ ./gone");
    error("import { useMemo } from \"recur\";\nexport default function App() {\n  return null;\n}", "", 1, "useMemo");
    error("export function App() {\n  return null;\n}", "", 1, "export default");
    // Half-typed: the parser reports it and still hands over the function.
    error("export function () { return 1; }\nexport default function App() {\n  return null;\n}", "", 1, "function name");
    error(&app("  function () {}\n  return null;"), "", 4, "function name");
    error("class X {}\nexport default function App() {\n  return null;\n}", "", 1, "class");
    error("let x = 1;\nexport default function App() {\n  return null;\n}", "", 1, "const");
    error("function f(n: number) {\n  return n > 1 ? f(n - 1) : 1;\n}\nexport default function App() {\n  return null;\n}", "", 1, "วนไปมา");
    error("function f(n: number) {\n  if (n > 1) return 1;\n}\nexport default function App() {\n  return null;\n}", "", 1, "ทุกทาง");
}

#[test]
fn css_that_is_not_supported() {
    let ok = app("return <p className=\"a\">x</p>;");
    for (css, line, words) in [
        (".a {\n  colr: red;\n}", 2, "หมายถึง color"),
        (".a {\n  position: middle;\n}", 2, "position"),
        (".a {\n  width: 10;\n}", 2, "10px"),
        (".a {\n  width: 2em;\n}", 2, "หน่วย em"),
        (".a {\n  width: calc(1px + 2px);\n}", 2, "calc()"),
        (".a {\n  padding: -3px;\n}", 2, "ติดลบ"),
        (".a {\n  color: blu;\n}", 2, "สี"),
        (".a {\n  color: #12;\n}", 2, "#12"),
        (".a {\n  color: red !important;\n}", 2, "!important"),
        (".a {\n  background: conic-gradient(red, blue);\n}", 2, "conic-gradient"),
        (".a {\n  border: 1px dashed red;\n}", 2, "dashed"),
        (".a {\n  border-radius: 50%;\n}", 2, "999px"),
        (".a {\n  color: var(--mian);\n}\n:root { --main: red; }", 2, "หมายถึง --main"),
        (".a {\n  font-family: Inter;\n}", 2, "ไม่มีฟอนต์ Inter"),
        (".a {\n  color: red\n  width: 3px;\n}", 2, "ขาด ;"),
        (".a {\n  margin: 1px 2px 3px 4px 5px;\n}", 2, "1 ถึง 4"),
        (".a {\n  width: 1px 2px;\n}", 2, "ค่าเดียว"),
        (".a {\n  color: inherit;\n}", 2, "inherit"),
        (".a {\n  .b { color: red; }\n}", 2, "nesting"),
        ("#a {}", 1, "ใช้ class แทน id"),
        (".a:first-child {}", 1, ":first-child"),
        (".a {\n  object-fit: big;\n}", 2, "object-fit"),
        (".a {\n  accent-color: 3px;\n}", 2, "3px"),
        (".a::before {}", 1, "::"),
        (".a + .a {}", 1, "+"),
        ("[x] {}", 1, "[attribute]"),
        ("html {}", 1, "body"),
        ("card {}", 1, "card"),
        ("@media (min-width: 1cm) { .a { color: red; } }", 1, "cm"),
        ("@import \"x.css\";", 1, "import"),
        ("@font-face { font-family: X; src: url(\"x.ttf\"); }", 1, "ไม่พบไฟล์ฟอนต์"),
        (".a, {}", 1, "selector"),
    ] {
        error(&ok, css, line, words);
    }
}

#[test]
fn warnings_do_not_stop_the_build() {
    let r = run(&app("let n = 0;\nreturn <button onClick={() => { n += 1; }}>{n}</button>;"), "");
    assert!(r.errors.is_empty() && r.warnings[0].1.contains("ไม่วาดใหม่"), "{:?} {:?}", r.errors, r.warnings);
    let r = run(&app("return <p className=\"titel\">x م</p>;"), ".title { font-family: Inter, sans-serif; }");
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    let all: String = r.warnings.iter().map(|w| w.1.clone()).collect();
    for w in ["หมายถึง title", "จากขวาไปซ้าย", "Inter"] {
        assert!(all.contains(w), "{w}: {all}");
    }
    let r = run(&app("return <div>{[1].map((n) => <p>{n}</p>)}</div>;"), "");
    assert!(r.errors.is_empty() && r.warnings[0].1.contains("key"));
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
        ("if (true) {\n useEffect(() => {}, []);\n}\nreturn null;", 4, "useEffect ต้องอยู่บนสุด"),
        ("useEffect(async () => {}, []);\nreturn null;", 3, "async"),
        ("useEffect(() => {}, 1);\nreturn null;", 3, "ต้องเป็นรายการ [ ]"),
        ("useEffect(() => 5, []);\nreturn null;", 3, "useEffect"),
        ("const [a, setA] = useState(0);\nreturn <button onClick={() => useEffect(() => {}, [a])}>x</button>;", 4, "useEffect ต้องอยู่บนสุด"),
    ] {
        error(&app(body), "", line, words);
    }
    let r = run(&app("const [a, setA] = useState(0);\nuseEffect(() => setA(1));\nreturn <p>{a}</p>;"), "");
    assert!(r.errors.is_empty() && r.warnings.iter().any(|w| w.1.contains("ไม่มีรายการ [ ]")), "{:?} {:?}", r.errors, r.warnings);
}

#[test]
fn pictures_that_cannot_be_built_in() {
    let app = |file: &str| format!("import photo from \"{file}\";\nexport default function App() {{\n  return <img src={{photo}} alt=\"x\" />;\n}}\n");
    error(&app("./photo.svg"), "", 1, "ไม่พบไฟล์ ./photo.svg");
    error(&app("./photo.webp"), "", 1, "ยังไม่รองรับรูปแบบ .webp");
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
    let mut r = Report { errors: vec![], warnings: vec![] };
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
        ("{}", "readText(\"a\", { E });", "readText ต้องมีสิทธิ์ files:read"),
        ("{}", "loadData<number>(\"a\", { E });", "files:read"),
        ("{}", "listFiles({ E });", "files:read"),
        ("{\"id\":\"abc\",\"permissions\":[\"files:read\"]}", "writeText(\"a\", \"b\", { E });", "writeText ต้องมีสิทธิ์ files:write"),
        ("{\"id\":\"abc\",\"permissions\":[\"files:read\"]}", "saveData(\"a\", 1, { E });", "files:write"),
        ("{\"id\":\"abc\",\"permissions\":[\"files:read\"]}", "deleteFile(\"a\", { E });", "files:write"),
        ("{\"permissions\":[\"files:read\"]}", "readText(\"a\", { E });", "ต้องมี id"),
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
        ("{\"permissions\":[\"files:*\"]}", "ไม่รู้จักสิทธิ์ \"files:*\""),
        ("{\"permissions\":[\"*\"]}", "ไม่รู้จักสิทธิ์"),
        ("{\"permissions\":[\"command:*\"]}", "ไม่รู้จักสิทธิ์"),
        ("{\"permissions\":[\"shell\"]}", "ไม่รู้จักสิทธิ์"),
        ("{\"permissions\":[1]}", "ไม่รู้จักสิทธิ์"),
        ("{\"permissions\":\"files:read\"}", "ค่าของ permissions"),
        ("{\"id\":\"../x\"}", "id ใน recur.json"),
        ("{\"id\":\"C:x\"}", "id ใน recur.json"),
        ("{\"id\":\"con\"}", "id ใน recur.json"),
        ("{\"id\":5}", "id ใน recur.json"),
        ("{\"fileLimit\":100000}", "ค่าของ fileLimit"),
    ] {
        let r = run_native(json, app, None);
        assert!(r.errors.iter().any(|e| e.1.contains(words)), "{json}: {:?}", r.errors);
    }
    let r = run_native("{\"id\":\"abc\",\"permissions\":[\"files:write\"]}", app, None);
    assert!(r.errors.is_empty() && r.warnings[0].1.contains("ขอสิทธิ์ files:write แต่ไม่ได้ใช้"), "{:?}", r.warnings);
}

#[test]
fn file_calls_that_are_not_right() {
    let json = "{\"id\":\"abc\",\"permissions\":[\"files:read\",\"files:write\"]}";
    for (body, words) in [
        ("loadData(\"a\", { E });", "ต้องบอกชนิด"),
        ("loadData<() => void>(\"a\", { E });", "ใช้ () => void ตรงนี้ไม่ได้"),
        ("loadData<{ a?: () => void }>(\"a\", { E });", "ใช้ () => void ตรงนี้ไม่ได้"),
        ("saveData(\"a\", go, { E });", "go"),
        ("readText(5, { E });", "ต้องเป็น string"),
        ("readText(\"../a\", { E });", "ใช้ชื่อไฟล์นี้ไม่ได้"),
        ("readText(\"C:\\\\a\", { E });", "ใช้ชื่อไฟล์นี้ไม่ได้"),
        ("writeText(\"nul.txt\", \"\", { E });", "ใช้ชื่อไฟล์นี้ไม่ได้"),
        ("writeText(\"a\");", "ต้องการ 2 ถึง 3"),
        ("writeText(\"a\", 5, { E });", "ต้องเป็น string"),
        ("readText(\"a\", { ondone: () => {}, E });", "หมายถึง onDone"),
        ("readText(\"a\", { onEvent: () => {}, E });", "readText ไม่มี onEvent"),
        ("readText(\"a\", () => {});", "ต้องเป็น { ... }"),
        ("readText(\"a\", { onDone: (n: number) => {}, E });", "พารามิเตอร์เป็น number"),
        ("startTask(go, {}, { E });", "ต้องเป็นคำสั่ง"),
        ("localStorage.setItem(\"a\", \"b\");", "saveData"),
    ] {
        let r = run_native(json, &files_app(&body.replace("E }", &format!("{E} }}"))), None);
        assert!(r.errors.iter().any(|e| e.0 == 4 && e.1.contains(words)), "{body}: {:?}", r.errors);
    }
    let r = run_native(json, &files_app("readText(\"a\", { onDone: (t) => console.log(t) });\n    writeText(\"a\", \"b\");"), None);
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    assert_eq!(r.warnings.iter().filter(|w| w.1.contains("ไม่มี onError")).count(), 2);
    // While drawing, nothing may start.
    let r = run_native(json, "import { listFiles } from \"recur\";\nexport default function App() {\n  listFiles({});\n  return <p>x</p>;\n}", None);
    assert!(r.errors.iter().any(|e| e.0 == 3 && e.1.contains("ระหว่างวาดหน้าจอ")), "{:?}", r.errors);
    let r = run_native(json, "export default function App() {\n  return <button onClick={() => saveData(\"a\", 1)}>x</button>;\n}", None);
    assert!(r.errors.iter().any(|e| e.1.contains("ยังไม่ได้ import saveData")), "{:?}", r.errors);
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
        ("{}", good, call, Some(ok), 2, "คำสั่ง a.b ต้องมีสิทธิ์ command:a.b"),
        ("{\"permissions\":[\"command:a\"]}", good, call, Some(ok), 2, "command:a.b"),
        (json, good, call, None, 2, "ไม่พบ pub fn a_b"),
        (json, good, call, Some("pub fn a_bc() {}"), 2, "ABInput"),
        (json, "const go = command(\"a.b\");", call, Some(ok), 2, "ต้องบอกชนิด"),
        (json, "const go = command<{ f: () => void }, string>(\"a.b\");", call, Some(ok), 2, "ใช้ () => void"),
        (json, "const go = command<{ n: number }, string>(\"A B\");", call, Some(ok), 2, "ใช้ไม่ได้"),
        (json, "const go = command<{ n: number }, string>(\"../x\");", call, Some(ok), 2, "ใช้ไม่ได้"),
        (json, "const name = \"a.b\";\nconst go = command<{ n: number }, string>(name);", call, Some(ok), 3, "หนึ่งชื่อ"),
        (json, good, "startTask(go, { n: \"1\" }, {})", Some(ok), 4, "ต้องเป็น number"),
        (json, good, "startTask(go, { n: 1 }, { onEvent: () => {} })", Some(ok), 4, "ไม่มี onEvent"),
        (json, good, "startTask(go)", Some(ok), 4, "2 ถึง 3"),
        (json, good, "console.log(go)", Some(ok), 4, "startTask(go"),
    ] {
        let r = run_native(json, &app(decl, call), native);
        assert!(r.errors.iter().any(|e| e.0 == line && e.1.contains(words)), "{decl} {call} wants {words:?}: {:?}", r.errors);
    }
}

#[test]
fn styles_of_v0_4_that_are_not_supported() {
    for (css, words) in [
        ("grid-template-columns: subgrid;", "ยังไม่รองรับ subgrid"),
        ("grid-template-columns: masonry;", "ยังไม่รองรับ masonry"),
        ("grid-template-columns: [side] 100px 1fr;", "การตั้งชื่อเส้นด้วย [ ]"),
        ("grid-template-columns: repeat(auto-fill, 1fr);", "ขนาดที่แน่นอน"),
        ("grid-template-areas: \"a b\" \"b a\";", "สี่เหลี่ยม"),
        ("grid: 100px / 1fr;", "grid"),
        ("order: 2;", "order"),
        ("z-index: 1.5;", "1.5"),
        ("top: 4;", "ต้องมีหน่วย"),
        ("transform: rotate(4deg);", "rotate() ใช้ได้กับ <svg>"),
        ("transform: scale(1, 2);", "scale"),
        ("transition: colour 1s;", "หมายถึง color"),
        ("transition: display 1s;", "display"),
        ("transition: color 200;", "หน่วยเวลา"),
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
        ("<VirtualList>{(n) => <p key={n}>{n}</p>}</VirtualList>", "ขาด items"),
        ("<VirtualList items={items}><p>x</p></VirtualList>", "ฟังก์ชันที่วาดหนึ่งแถว"),
        ("<VirtualList items={items} />", "ฟังก์ชันที่วาดหนึ่งแถว"),
        ("<VirtualList items={items}>{(n) => <p>{n}</p>}</VirtualList>", "ต้องมี key"),
        ("<VirtualList items=\"abc\">{(n) => <p key={n}>{n}</p>}</VirtualList>", "items"),
        ("<VirtualList items={items} rowHeight={20}>{(n) => <p key={n}>{n}</p>}</VirtualList>", "ยังไม่รองรับ rowHeight"),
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
        ("animation: spin 1s infinite;", "ไม่พบ @keyframes spin"),
        ("animation: goo 1s;", "หมายถึง go"),
        ("animation: go 200;", "หน่วยเวลา"),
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
        ("@keyframes x {\n  half { opacity: 0; }\n}", 2, "0% ถึง 100%"),
        ("@keyframes x {\n  150% { opacity: 0; }\n}", 2, "0% ถึง 100%"),
        ("@keyframes x {\n  from { colr: red; }\n}", 2, "colr"),
        ("@keyframes x {\n  from { background: linear-gradient(red, blue); }\n}", 2, "ไล่สีอย่างนุ่มนวลไม่ได้"),
        ("@keyframes x {\n  from { inset: 0; }\n  to { top: 0; }\n}", 3, "ด้านเดียวกัน"),
        ("@keyframes x {}", 1, "ยังไม่มีช่วง"),
        ("@keyframes { from { opacity: 0; } }", 1, "ชื่อ"),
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
        ("background: linear-gradient(red);", "สองสี"),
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
        ("@media (hover: hover) { .a {} }", "hover"),
        ("@media not (min-width: 1px) { .a {} }", "not"),
        ("@media (min-width: 1px) or (max-width: 2px) { .a {} }", "or"),
        ("@media (min-width: 100) { .a {} }", "100px"),
        ("@media (min-widht: 100px) { .a {} }", "min-width"),
        ("@media (prefers-color-scheme: blue) { .a {} }", "prefers-color-scheme"),
        ("@media (prefers-contrast: more) { .a {} }", "prefers-contrast"),
        ("@media (min-width: 1px) { @keyframes x { from { top: 0; } } }", "ข้างใน @media"),
        ("@container (min-width: 1px) { .a {} }", "@container"),
        ("@supports (display: grid) { .a {} }", "@supports"),
    ] {
        error(&app("return <p className=\"a\">x</p>;"), css, 1, words);
    }
    let ok = "@media screen and (min-width: 1px) and (orientation: landscape), (400px <= width < 900px) { .a { color: red; } @media (height > 3px) { .a { top: 0; } } }";
    let r = run(&app("return <p className=\"a\">x</p>;"), ok);
    assert!(r.errors.is_empty() && r.warnings.is_empty(), "{:#?} {:#?}", r.errors, r.warnings);
}

#[test]
fn drawings_that_are_not_supported() {
    for (body, words) in [
        ("<svg />", "viewBox"),
        ("<svg viewBox=\"0 0 24\"><path d=\"M0 0h1\" /></svg>", "สี่ตัวเลข"),
        ("<svg viewBox={n}><path d=\"M0 0h1\" /></svg>", "เขียนไว้ตรง ๆ"),
        ("<svg viewBox=\"0 0 9 9\"><path d={n} /></svg>", "เขียนไว้ตรง ๆ"),
        ("<svg viewBox=\"0 0 9 9\"><path d=\"M0 0h\" /></svg>", "ไม่ครบ"),
        ("<svg viewBox=\"0 0 9 9\"><path /></svg>", "ต้องมี d"),
        ("<svg viewBox=\"0 0 9 9\">{n && <path d=\"M0 0h1\" />}</svg>", "ตอนแอปทำงาน"),
        ("<svg viewBox=\"0 0 9 9\"><Dot /></svg>", "คอมโพเนนต์"),
        ("<svg viewBox=\"0 0 9 9\"><circle r=\"3\" className=\"a\" /></svg>", "className"),
        ("<svg viewBox=\"0 0 9 9\"><circle r=\"3\" onClick={() => {}} /></svg>", "onClick"),
        ("<svg viewBox=\"0 0 9 9\"><circle r=\"3\" fill=\"rde\" /></svg>", "fill=\"rde\""),
        ("<svg viewBox=\"0 0 9 9\"><text>a</text></svg>", "ข้อความ"),
        ("<svg viewBox=\"0 0 9 9\">สวัสดี</svg>", "ข้อความ"),
        ("<svg viewBox=\"0 0 9 9\" preserveAspectRatio=\"none\" />", "preserveAspectRatio"),
        ("<svg viewBox=\"0 0 9 9\" role=\"button\" />", "role"),
        ("<svg viewBox=\"0 0 9 9\" src=\"a\" />", "ยังไม่รองรับ src"),
        ("<path d=\"M0 0h1\" />", "ข้างใน <svg>"),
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
        ("fetchText(\"https://b.example.com/x\", { E });", "ต้องมีสิทธิ์ network:https://b.example.com"),
        ("fetchText(\"http://a.example.com/\", { E });", "ใช้ http:// กับ a.example.com ไม่ได้"),
        ("fetchText(\"https://a.example.com:444/\", { E });", "ต้องมีสิทธิ์ network:https://a.example.com:444"),
        ("fetchText(\"https://x.a.example.com/\", { E });", "ต้องมีสิทธิ์ network:https://x.a.example.com"),
        ("fetchText(`${OTHER}/${id}`, { E });", "ต้องมีสิทธิ์ network:https://b.example.com"),
        ("fetchText(OTHER + \"/\" + id, { E });", "ต้องมีสิทธิ์ network:https://b.example.com"),
        ("fetchText(`https://a.example.com${id}`, { E });", "ชื่อเซิร์ฟเวอร์ต้องเขียนให้จบ"),
        ("fetchText(\"https://me:pass@a.example.com/\", { E });", "ที่อยู่นี้ใช้ไม่ได้"),
        ("fetchText(\"ftp://a.example.com/\", { E });", "ที่อยู่นี้ใช้ไม่ได้"),
        // What is asked for.
        ("fetchJson(GOOD, { E });", "fetchJson ต้องบอกชนิด"),
        ("fetchJson<() => void>(GOOD, { E });", "ตรงนี้ไม่ได้"),
        ("fetchText();", "ต้องการ 1 ถึง 2"),
        ("fetchText(5, { E });", "ต้องเป็น string"),
        ("fetchText(GOOD, { method: \"post\", E });", "method ต้องเขียนตรง ๆ"),
        ("fetchText(GOOD, { method: \"CONNECT\", E });", "method ต้องเขียนตรง ๆ"),
        ("fetchText(GOOD, { text: \"a\", E });", "ต้องบอก method"),
        ("fetchText(GOOD, { method: \"POST\", text: \"a\", json: 1, E });", "ใส่ได้อย่างเดียว"),
        ("fetchText(GOOD, { headers: { Host: \"x\" }, E });", "\"Host\" ใน headers ไม่ได้"),
        ("fetchText(GOOD, { headers: { \"a b\": \"x\" }, E });", "ใน headers ไม่ได้"),
        ("fetchText(GOOD, { headers: { Accept: 5 }, E });", "ต้องเป็น string"),
        ("fetchText(GOOD, { timeout: \"5\", E });", "ต้องเป็น number"),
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
    assert!(r.errors[0].1.contains("ต้องมีสิทธิ์ network:https://a.example.com"), "{:?}", r.errors);
    let r = run_native(json, &app("fetchText(GOOD, { E });"), None);
    assert!(r.warnings.iter().any(|w| w.1.contains("network:http://localhost:8080 แต่ไม่ได้ใช้")), "{:?}", r.warnings);
}

#[test]
fn places_that_cannot_be_declared() {
    for bad in ["https://*.example.com", "https://example.com/", "https://example.com/api", "http://example.com", "https://Example.com", "https://a@example.com", "example.com", "https://", "*", "https://exa mple.com", "https://example.com:443"] {
        let r = run_native(&format!("{{\"permissions\":[\"network:{bad}\"]}}"), "export default function App() { return <p>x</p>; }", None);
        assert!(r.errors.iter().any(|e| e.1.contains("ใน recur.json ใช้ไม่ได้")), "{bad}: {:?}", r.errors);
    }
    for (json, words) in [("{\"networkLimit\":100}", "ค่าของ networkLimit"), ("{\"permissions\":[\"network\"]}", "ไม่รู้จักสิทธิ์")] {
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
        ("\"https://b.example.com/x.png\"", "ต้องมีสิทธิ์ network:https://b.example.com"), ("{`${OTHER}/${id}`}", "ต้องมีสิทธิ์ network:https://b.example.com"), ("\"http://a.example.com/x.png\"", "http://"),
        ("{`https://a.example.com${id}`}", "ชื่อเซิร์ฟเวอร์ต้องเขียนให้จบ"), ("\"photo.png\"", "รูปที่ import มา"), ("\"data:image/png;base64,xx\"", "รูปที่ import มา"), ("\"app:../x.png\"", "ใช้ชื่อไฟล์นี้ไม่ได้"), ("{5}", "string"),
    ] {
        let r = run_native(json, &app(&img(src), good), None);
        assert!(r.errors.iter().any(|e| e.0 == 9 && e.1.contains(words)), "{src}: {:?}", r.errors);
    }
    for (call, words) in [
        ("openImage({ onDone: (p: string) => {}, E });", "พารามิเตอร์เป็น string"), ("openImage(\"x\", { E });", "openImage"), ("keepImage(p.src);", "ต้องการ 2 ถึง 3"), ("keepImage(p, \"a.png\", { E });", "string"),
        ("keepImage(p.src, \"../a.png\", { E });", "ใช้ชื่อไฟล์นี้ไม่ได้"), ("keepImage(p.src, \"a.png\", { onDone: (n: number) => {}, E });", "พารามิเตอร์เป็น number"),
    ] {
        let r = run_native(json, &app(&img("{id}"), call), None);
        assert!(r.errors.iter().any(|e| e.0 == 5 && e.1.contains(words)), "{call}: {:?}", r.errors);
    }
    // Each needs its own right.
    for (without, jsx, call, words) in [
        ("\"dialog:open\"", img("{id}"), good, "openImage ต้องมีสิทธิ์ dialog:open"), ("\"files:write\"", img("{id}"), "keepImage(p.src, \"a\", { E });", "files:write"),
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
        ("{}", "ต้องมี address และ key"), ("{\"address\":\"https://a.example.com/x\"}", "ต้องมี address และ key"), ("{\"address\":\"http://a.example.com/x\",\"key\":\"KEY\"}", "ที่อยู่"), ("{\"address\":\"https://a.example.com/\",\"key\":\"KEY\"}", "ที่อยู่"),
        ("{\"address\":\"https://a.example.com/x?y\",\"key\":\"KEY\"}", "ที่อยู่"), ("{\"address\":\"https://a.example.com/x\",\"key\":\"abc\"}", "กุญแจ"), ("{\"address\":\"https://a.example.com/x\",\"key\":\"0100000000000000000000000000000000000000000000000000000000000000\"}", "กุญแจ"),
        ("{\"address\":\"https://a.example.com/x\",\"key\":[]}", "ค่าของ key"), ("{\"address\":\"https://a.example.com/x\",\"key\":\"KEY\",\"also\":\"https://*.b.com\"}", "update.also"), ("{\"adress\":\"x\"}", "ไม่รู้จัก adress"), ("true", "ค่าของ update"),
    ] {
        let r = run_native(&json(u), &app(calls), None);
        assert!(r.errors.iter().any(|e| e.1.contains(words)), "{u}: {:?}", r.errors);
    }
    let r = run_native(&json(good).replace("\"version\":\"1.0\",", ""), &app(calls), None);
    assert!(r.errors.iter().any(|e| e.1.contains("ต้องมี id และ version")), "{:?}", r.errors);
    let r = run_native("{}", &app(calls), None);
    assert!(r.errors.iter().any(|e| e.1.contains("checkUpdate ต้องมี update ใน recur.json")), "{:?}", r.errors);
    assert!(r.errors.iter().any(|e| e.1.contains("appVersion ต้องมี version")), "{:?}", r.errors);
    let r = run_native(&json(good), "export default function App() { return <p>x</p>; }", None);
    assert!(r.warnings.iter().any(|w| w.1.contains("ไม่ได้เรียก checkUpdate")), "{:?}", r.warnings);
    for call in ["checkUpdate(5);", "installUpdate({ onProgress: (s: string) => {}, E });", "checkUpdate({ onProgress: (n) => {}, E });"] {
        assert!(!run_native(&json(good), &app(call), None).errors.is_empty(), "{call}");
    }
}

#[test]
fn waiting_that_is_not_right() {
    let app = |body: &str| format!("import {{ useRef, useState, loadData }} from \"recur\";\nconst later = (ms: number) => new Promise<number>((resolve) => setTimeout(() => resolve(1), ms));\nexport default function App() {{\n  const [n, setN] = useState(0);\n  {body}\n  return <p>{{n}}</p>;\n}}\n");
    for (body, words) in [
        ("const f = () => { const a = await later(1); setN(a); };", "async"),
        ("const f = async () => { const a = await 5; };", "ไม่ใช่ Promise"),
        ("const f = async () => { const a = later(1); setN(a); };", "Promise"),
        ("const f = async () => { setN(n > 0 ? await later(1) : 2); };", "await"),
        ("const f = async () => { if (await later(1) > 0) return 1; };", "return"),
        ("const f = async () => { const a = await later(1), b = await later(2); };", "ละบรรทัด"),
        ("const f = async () => { const [a, b] = await Promise.all([later(1)]); };", "ตรงนี้มี 1 ค่า"),
        ("const f = async () => { await Promise.race([later(1)]); };", "Promise.race"),
        ("const f = () => { later(1).then((x) => setN(x)); };", ".then()"),
        ("const f = () => { throw new Error(\"x\"); };", "throw"),
        ("const f = async () => { throw \"x\"; };", "new Error"),
        ("const f = async (): number => 1;", "Promise"),
        ("later(1);", "ระหว่างวาดหน้าจอ"),
        ("if (n > 0) { const r = useRef(0); }", "บนสุดของคอมโพเนนต์"),
        ("const r = useRef(0); const f = () => { r.current = \"x\"; };", "number"),
    ] {
        let r = run(&app(body), "");
        assert!(r.errors.iter().any(|e| e.1.contains(words)), "{body}\nwanted {words:?}, got {:#?}", r.errors);
    }
}

#[test]
fn title_bars_that_are_not_right() {
    let app = |body: &str| format!("import {{ useWindow, closeWindow }} from \"recur\";\nexport default function App() {{\n  {body}\n}}\n");
    for (body, words) in [
        ("return <button windowButton=\"zoom\">x</button>;", "windowButton"),
        ("return <div windowButton=\"close\">x</div>;", "windowButton"),
        ("const w = useWindow(1);\nreturn null;", "useWindow"),
        ("return <button onClick={closeWindow}>x</button>;", "onClick={() => closeWindow()}"),
        ("return <button onClick={() => closeWindow(1)}>x</button>;", "ไม่รับค่า"),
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
