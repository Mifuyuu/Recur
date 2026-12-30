//! What stays and what starts over when the source of a running app changes.
use recur_live::Builder;
use recur_runtime::paint::Masks;
use recur_runtime::Session;
use std::path::PathBuf;

struct Try {
    dir: PathBuf,
    builder: Builder,
    s: Session,
    files: Vec<(&'static str, String)>,
}
impl Drop for Try {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}
const CSS: &str = "body { margin: 0; } .a { color: red; } .b { color: blue; padding: 4px; } .list { height: 100px; overflow: auto; }";
const HEAD: &str = "import { useState, useEffect, VirtualList } from \"recur\";\nimport \"./app.css\";\n";

impl Try {
    fn new(source: &str) -> Try {
        Try::with(source, CSS)
    }
    fn with(source: &str, css: &str) -> Try {
        use std::sync::atomic::{AtomicU32, Ordering};
        static N: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!("recur-live-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("recur.json"), "{\"title\":\"t\",\"width\":400,\"height\":300}").unwrap();
        let files = vec![("src/App.tsx", format!("{HEAD}{source}")), ("src/app.css", css.to_string())];
        files.iter().for_each(|f| std::fs::write(dir.join(f.0), &f.1).unwrap());
        let mut builder = Builder::default();
        let b = builder.build(&dir).unwrap_or_else(|f| panic!("{}", f.diags[0].message));
        b.start();
        let mut s = Session::new(b.app, (400.0, 300.0));
        s.tick(0.0);
        Try { dir, builder, s, files }
    }
    /// Changes the source and goes on with it.
    fn change(&mut self, from: &str, to: &str) -> &mut Try {
        let f = self.files.iter_mut().find(|f| f.1.contains(from)).unwrap_or_else(|| panic!("no {from:?}"));
        f.1 = f.1.replace(from, to);
        std::fs::write(self.dir.join(f.0), &f.1).unwrap();
        let b = self.builder.build(&self.dir).unwrap_or_else(|f| panic!("{}", f.diags[0].message));
        b.swap(&mut self.s);
        self.s.ui_check();
        self
    }
    #[track_caller]
    fn shows(&self, lines: &[&str]) {
        let t = self.s.text();
        for l in lines {
            assert!(t.lines().any(|x| x == *l), "no {l:?} in:\n{t}");
        }
    }
    fn picture(s: &mut Session) -> Vec<u32> {
        let mut px = vec![0; 400 * 300];
        s.pointer_left();
        s.draw_cpu(&mut px, (400, 300), 1.0, &mut Masks::default());
        px
    }
    /// It must look like an app that was never anything else.
    fn like_new(&mut self) {
        let b = Builder::default().build(&self.dir).unwrap_or_else(|f| panic!("{}", f.diags[0].message));
        let was = Try::picture(&mut self.s);
        b.start();
        let mut s = Session::new(b.app, (400.0, 300.0));
        assert!(was == Try::picture(&mut s), "looks different from a new start:\n{}\n---\n{}", self.s.text(), s.text());
    }
}

const COUNTER: &str = "
function Row({ name }: { name: string }) {
  const [n, setN] = useState(0);
  return <div className=\"a\"><button onClick={() => setN(n + 1)}>{name} {n}</button></div>;
}
export default function App() {
  const [count, setCount] = useState(0);
  return <div>
    <button onClick={() => setCount(count + 1)}>count {count}</button>
    <Row name=\"one\" />
    <input defaultValue=\"\" aria-label=\"field\" />
  </div>;
}";

#[test]
fn state_stays_when_code_moves_around_it() {
    let mut t = Try::new(COUNTER);
    t.s.click("count 0");
    t.s.click("count 1");
    t.s.click("one 0");
    t.s.click_field("field");
    t.s.type_keys("hello");
    // Text, new elements above, another hook above, a new component in front.
    t.change("count {count}", "total {count}");
    t.shows(&["total 2", "one 1"]);
    t.change("return <div>\n", "return <div>\n<h1>title</h1><p>more</p>\n");
    t.shows(&["title", "total 2", "one 1"]);
    t.change("const [count, setCount]", "const [name, setName] = useState(\"x\");\n  const [count, setCount]");
    t.change("<h1>title</h1>", "<h1 onClick={() => setName(name + \"y\")}>{name}</h1>");
    t.shows(&["x", "total 2", "one 1"]);
    t.s.click("x");
    t.shows(&["xy", "total 2"]);
    t.change("\nfunction Row", "\nfunction First() { return <b>first</b>; }\nfunction Row");
    t.change("<Row name=\"one\" />", "<First /><Row name=\"one\" /><Row name=\"two\" />");
    t.shows(&["first", "one 1", "two 0", "xy", "total 2"]);
    assert_eq!(t.s.value_of("field"), "hello");
    t.s.click_field("field");
    t.s.press("End");
    t.change("<b>first</b>", "<b>First</b>");
    // The field still has the keyboard.
    t.s.type_keys("!");
    assert_eq!(t.s.value_of("field"), "hello!");
    // A second field in front of it does not take its place.
    t.change("<input ", "<input aria-label=\"new\" defaultValue=\"\" /><input ");
    assert_eq!((t.s.value_of("field"), t.s.value_of("new")), ("hello!".into(), "".into()));
    // Buttons do what the new code says, with the state from before.
    t.change("setCount(count + 1)", "setCount(count + 10)");
    t.s.click("total 2");
    t.shows(&["total 12"]);
}

#[test]
fn state_of_another_type_starts_over_and_only_that() {
    let mut t = Try::new(COUNTER);
    t.s.click("count 0");
    t.s.click("one 0");
    t.change("useState(0);\n  return <div>\n", "useState(\"text\");\n  return <div>\n").change("setCount(count + 1)", "setCount(count + \"1\")").shows(&["count text", "one 1"]);
}

#[test]
fn the_first_value_does_not_come_back_by_itself() {
    let mut t = Try::new(COUNTER);
    t.change("const [count, setCount] = useState(0)", "const [count, setCount] = useState(5)").shows(&["count 0"]);
}

#[test]
fn css_changes_leave_everything_else() {
    let mut t = Try::new(COUNTER);
    t.change("<input ", "<b className=\"a\">word</b><input ");
    t.s.click("count 0");
    assert_eq!(t.s.text_color("word"), Some(0xffff_0000));
    // `.0` comes first now, so every class has another number.
    t.change("body { margin: 0; }", "body { margin: 0; } .Aa { color: green; }").change(".a { color: red; }", ".a { color: lime; padding: 9px; }");
    t.shows(&["count 1", "one 0"]);
    assert_eq!(t.s.text_color("word"), Some(0xff00_ff00));
    t.change("<b className=\"a\">", "<b className=\"a b\">");
    assert_eq!(t.s.text_color("word"), Some(0xff00_00ff));
    t.change("<b className=\"a b\">", "<b>");
    t.change("count {count}", "count");
    t.like_new();
}

#[test]
fn what_an_element_no_longer_has_is_gone() {
    let mut t = Try::new("export default function App() { const [n, setN] = useState(0); return <div><p onClick={() => setN(n + 1)} aria-label=\"say\" tabIndex={0}>n {n}</p><input aria-label=\"in\" placeholder=\"here\" disabled={true} /><button disabled={true} onClick={() => setN(9)}>off</button></div>; }");
    t.s.click("n 0");
    t.change(" onClick={() => setN(n + 1)} aria-label=\"say\" tabIndex={0}", "").change(" placeholder=\"here\" disabled={true}", "").change("<button disabled={true}", "<button");
    t.s.click("n 1");
    t.shows(&["n 1"]);
    t.s.press("Tab");
    assert_eq!(t.s.focused(), "in");
    t.s.type_keys("ok");
    assert_eq!(t.s.value_of("in"), "ok");
    t.s.click("off");
    t.shows(&["n 9"]);
}

const EFFECTS: &str = "
const LIST = [1, 2, 3];
function word(n: number): string { return \"w\" + n; }
export default function App() {
  const [log, setLog] = useState(\"\");
  const [on, setOn] = useState(0);
  useEffect(() => { setLog((l) => l + \"[a\"); return () => setLog((l) => l + \"a]\"); }, [on]);
  useEffect(() => { setLog((l) => l + \"[\" + word(LIST.length)); }, [LIST]);
  useEffect(() => { const t = setInterval(() => setLog((l) => l + \".\"), 1000); return () => clearInterval(t); }, []);
  return <div><p>{log}</p><button onClick={() => setOn(on + 1)}>on {on}</button></div>;
}";

#[test]
fn effects_run_again_only_when_their_own_code_changed() {
    let mut t = Try::new(EFFECTS);
    t.shows(&["[a[w3"]);
    // Something else changed: nothing runs again, and the timer goes on.
    t.change("on {on}", "ON {on}").shows(&["[a[w3"]);
    t.change("function word", "const OTHER = 1;\nfunction word").shows(&["[a[w3"]);
    t.s.tick(1000.0);
    t.shows(&["[a[w3."]);
    // The effect itself: cleaned up, then run.
    t.change("\"[a\"", "\"[A\"").shows(&["[a[w3.a][A"]);
    // Something it uses, through a function.
    t.change("\"w\" + n", "\"W\" + n").shows(&["[a[w3.a][A[W3"]);
    t.change("[1, 2, 3]", "[1, 2]").shows(&["[a[w3.a][A[W3[W2"]);
    t.s.tick(2000.0);
    t.shows(&["[a[w3.a][A[W3[W2."]);
    // Taken out: its cleanup runs, and the timer stops.
    t.change("  useEffect(() => { const t = setInterval(() => setLog((l) => l + \".\"), 1000); return () => clearInterval(t); }, []);\n", "");
    t.change("  useEffect(() => { setLog((l) => l + \"[A\"); return () => setLog((l) => l + \"a]\"); }, [on]);\n", "");
    t.shows(&["[a[w3.a][A[W3[W2.a]"]);
    t.s.tick(9000.0);
    t.shows(&["[a[w3.a][A[W3[W2.a]"]);
}

#[test]
fn rows_of_lists_keep_their_state() {
    let app = "
type Item = { id: number };
const ITEMS: Item[] = Array.from({ length: 200 }, (_, i) => ({ id: i }));
function Line({ item }: { item: Item }) { const [n, setN] = useState(0); return <button onClick={() => setN(n + 1)}>row {item.id}: {n}</button>; }
export default function App() {
  return <div><VirtualList items={ITEMS} className=\"list\">{(r) => <Line key={r.id} item={r} />}</VirtualList>{ITEMS.slice(0, 3).map((r) => <p key={r.id}><Line item={r} /></p>)}</div>;
}";
    let mut t = Try::new(app);
    t.s.click("row 1: 0");
    t.change("row {item.id}", "line {item.id}").shows(&["line 1: 1", "line 0: 0"]);
    t.change("return <div>", "return <div><b>top</b>").shows(&["line 1: 1", "top"]);
}

#[test]
fn a_mistake_leaves_the_app_as_it_was() {
    let mut t = Try::new(COUNTER);
    t.s.click("count 0");
    let good = t.files[0].1.clone();
    for bad in [good.replace("useState(0)", "useState(")
, good.replace("{count}", "{cuont}"), String::new()] {
        std::fs::write(t.dir.join("src/App.tsx"), bad).unwrap();
        assert!(t.builder.build(&t.dir).is_err());
    }
    t.shows(&["count 1"]);
    std::fs::write(t.dir.join("src/App.tsx"), &good).unwrap();
    t.change("count {", "total {").shows(&["total 1", "one 0"]);
}

#[test]
fn code_that_goes_wrong_while_it_runs_is_reported_and_can_be_mended() {
    let mut t = Try::new("
function deep(n: number): number { return n === 0 ? 0 : deep(n - 1) + 1; }
function Part({ n }: { n: number }) { return <div><p>before</p><b>{deep(n)}</b></div>; }
export default function App() { const [n, setN] = useState(5); return <div><Part n={n} /><button onClick={() => setN(n + 1)}>n {n}</button></div>; }");
    t.shows(&["5", "n 5"]);
    recur_live::TROUBLE.with_borrow_mut(|t| t.clear());
    t.change("deep(n - 1) + 1", "deep(n) + 1");
    recur_live::TROUBLE.with_borrow(|t| assert_eq!(t.len(), 1, "{t:?}"));
    // The rest of the page is still there and works.
    t.s.click("n 5");
    t.shows(&["before", "n 6"]);
    t.change("deep(n) + 1", "deep(n - 1) + 1").shows(&["6", "n 6"]);
    t.change("useState(5)", "useState(6)").like_new();
}

#[test]
fn a_loop_that_never_ends_is_stopped() {
    recur_live::LOOP.store(100, std::sync::atomic::Ordering::Relaxed);
    let mut t = Try::new("
export default function App() {
  const [n, setN] = useState(0);
  return <button onClick={() => { let i = 0; while (i < 3) { i += 1; } setN(i); }}>n {n}</button>;
}");
    t.s.click("n 0");
    t.shows(&["n 3"]);
    t.change("while (i < 3) { i += 1; }", "while (i < 3) { }");
    t.s.click("n 3");
    t.shows(&["n 3"]);
    assert!(recur_live::TROUBLE.with_borrow_mut(std::mem::take)[0].contains("This loop does not seem to end"));
    t.change("while (i < 3) { }", "while (i < 5) { i += 1; }");
    t.s.click("n 3");
    t.shows(&["n 5"]);
}

#[test]
fn going_there_and_back_ends_where_it_began() {
    let mut t = Try::new(COUNTER);
    let start = Try::picture(&mut t.s);
    let both = [
        ("<Row name=\"one\" />", "<p className=\"b\">x</p><Row name=\"one\" />"), ("className=\"a\"", "className={name === \"one\" ? \"b\" : \"a\"}"), (".b { color: blue; padding: 4px; }", ".b { color: blue; padding: 14px; border: 1px solid red; }"),
        ("count {count}", "<b>count</b> {count}"), ("<input ", "<input placeholder=\"q\" "),
    ];
    for (a, b) in both {
        t.change(a, b).like_new();
    }
    for (a, b) in both.iter().rev() {
        t.change(b, a);
    }
    assert!(start == Try::picture(&mut t.s));
}

#[test]
fn memo_and_reducer_survive_hot_reload() {
    let mut t = Try::with(
        "
import { useMemo, useCallback, useReducer } from \"recur\";
export default function App() {
  const [n, dispatch] = useReducer((s: number, d: number) => s + d, 10);
  const [runs, setRuns] = useState(0);
  const val = useMemo(() => [n * 2], [n]);
  useEffect(() => { setRuns((r) => r + 1); }, [val]);
  const bump = useCallback(() => dispatch(1), [dispatch]);
  return <div><p>val {val[0]!} runs {runs}</p><button onClick={bump}>inc</button></div>;
}",
        CSS,
    );
    t.shows(&["val 20 runs 1"]);
    t.s.click("inc");
    t.shows(&["val 22 runs 2"]);
    // Editing unrelated text preserves reducer state AND keeps the memoized list identity.
    t.change(">inc<", ">+1<");
    t.shows(&["val 22 runs 2", "+1"]);
    // Editing the memo formula recomputes immediately while keeping reducer state `n = 11`.
    t.change("useMemo(() => [n * 2], [n])", "useMemo(() => [n * 3], [n])");
    t.shows(&["val 33 runs 3"]);
    // Editing the reducer logic applies on the next dispatch while keeping `n = 11`.
    t.change("s + d", "s + d * 5");
    t.s.click("+1");
    t.shows(&["val 48 runs 4"]);
}

#[test]
fn a_slider_nobody_touched_stays_where_it_is() {
    let mut t = Try::new("export default function App() { return <div><input type=\"range\" defaultValue={20} /><p>one</p></div>; }");
    let before = Try::picture(&mut t.s);
    t.change("<p>one", "<p className=\"\">one");
    assert!(before == Try::picture(&mut t.s));
}
