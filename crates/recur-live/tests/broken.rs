//! While somebody types, the source is broken most of the time. Whatever it is, nothing may fall over.
use recur_live::Builder;
use recur_runtime::Session;
use std::path::Path;

struct Dice(u64);
impl Dice {
    fn roll(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize % n.max(1)
    }
}

/// Changes the text the way typing and pasting do.
fn spoil(t: &str, d: &mut Dice) -> String {
    let at = |d: &mut Dice| {
        let mut i = d.roll(t.len() + 1);
        while !t.is_char_boundary(i) {
            i -= 1;
        }
        i
    };
    let word = |i: usize| i + t[i..].find(|c: char| !c.is_alphanumeric()).unwrap_or(0);
    let lines: Vec<&str> = t.lines().collect();
    match d.roll(7) {
        0 => {
            let i = at(d);
            format!("{}{}", &t[..i], t[i..].chars().skip(1).collect::<String>())
        }
        1 => {
            let i = at(d);
            format!("{}{}", &t[..i], &t[word(i)..])
        }
        2 => t[..at(d)].to_string(),
        3 => {
            let i = at(d);
            let s = ["{", "}", "(", ")", "<", ">", "\"", "`", ";", "0", " ", "/*", "null", "\u{0}", "ก", "<div>", "</div>", "&&", "0px", "@media", ":"][d.roll(21)];
            format!("{}{s}{}", &t[..i], &t[i..])
        }
        4 => {
            let i = d.roll(lines.len());
            lines.iter().enumerate().filter(|(k, _)| *k != i).map(|(_, l)| format!("{l}\n")).collect()
        }
        5 => {
            let (i, j) = (d.roll(lines.len()), d.roll(lines.len()));
            let mut l = lines.clone();
            l.insert(i, lines[j]);
            l.join("\n")
        }
        _ => {
            let (i, j) = (at(d), at(d));
            format!("{}{}{}", &t[..i], &t[j..word(j)], &t[word(i)..])
        }
    }
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap() {
        let p = e.unwrap().path();
        let n = to.join(p.file_name().unwrap());
        if p.is_dir() { copy(&p, &n) } else { std::fs::write(n, std::fs::read(&p).unwrap()).unwrap() }
    }
}

fn run(app: &str, times: usize, seed: u64) {
    let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../").join(app);
    let dir = std::env::temp_dir().join(format!("recur-broken-{}-{seed}", std::process::id()));
    copy(&from, &dir);
    recur_live::STACK.store(8_000_000, std::sync::atomic::Ordering::Relaxed);
    recur_live::LOOP.store(300, std::sync::atomic::Ordering::Relaxed);
    let mut files = Vec::new();
    for e in std::fs::read_dir(dir.join("src")).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "tsx" || x == "ts" || x == "css") {
            files.push((p.clone(), std::fs::read_to_string(&p).unwrap()));
        }
    }
    let mut b = Builder::default();
    let first = b.build(&dir).unwrap_or_else(|f| panic!("{app}: {}", f.diags[0].message));
    first.start();
    let mut s = Session::with_data(first.app, (first.app.width, first.app.height), Some(dir.join("data")));
    let (mut d, mut good) = (Dice(seed * 7919 + 1), 0);
    for i in 0..times {
        let f = &files[d.roll(files.len())];
        std::fs::write(&f.0, spoil(&f.1, &mut d)).unwrap();
        match b.build(&dir) {
            Ok(b) => {
                good += 1;
                b.swap(&mut s);
                s.tick(i as f64 * 100.0);
                s.poll_native();
                s.ui_check();
            }
            Err(e) => e.diags.iter().for_each(|d| {
                assert!(!d.message.contains("recur dev cannot run this code yet"), "{}", d.message);
                d.short(&dir);
            }),
        }
        std::fs::write(&f.0, &f.1).unwrap();
    }
    println!("{app}: {good} of {times} still ran");
    let _ = std::fs::remove_dir_all(&dir);
}

macro_rules! apps {
    ($($n:ident $p:literal $s:literal;)*) => { $(#[test] fn $n() { run($p, 400, $s) })* };
}
apps! {
    todo "examples/todo" 1; weather "examples/weather" 2; board "examples/board" 3; notepad "examples/notepad" 4; list "examples/list" 5;
    language "tests/apps/language" 6; effects "tests/apps/effects" 7; rows "tests/apps/rows" 8; picking "tests/apps/picking" 9; native "tests/apps/native" 10;
}
