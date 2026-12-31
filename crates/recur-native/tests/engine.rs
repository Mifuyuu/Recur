//! Permissions, limits, cancelling and closing.
use recur_native::*;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering::SeqCst};
use std::sync::Arc;
use std::time::{Duration, Instant};

fn folder() -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    std::env::temp_dir().join(format!("recur-engine-{}-{}", std::process::id(), N.fetch_add(1, SeqCst)))
}
fn engine(permissions: &'static [&'static str]) -> (Engine, PathBuf) {
    let d = folder();
    (Engine::new(Setup { id: "test-app", permissions, limit: 1 << 20, net_limit: 1 << 20, encrypt: false, data: Some(d.clone()) }), d)
}
fn any<T: Send + 'static>(v: T) -> Box<dyn std::any::Any + Send> {
    Box::new(v)
}
fn write(n: &str, t: &str) -> FileOp {
    FileOp::Write { name: n.into(), text: t.into(), data: false }
}
fn read(n: &str) -> FileOp {
    FileOp::Read { name: n.into(), parse: None }
}
/// Waits for the end of one task and returns its events (as numbers) and its answer.
fn finish(e: &Engine, id: u64) -> (Vec<f64>, Result<Answer, Failure>) {
    let start = Instant::now();
    let mut events = Vec::new();
    while start.elapsed() < Duration::from_secs(20) {
        for (i, n) in e.poll(16).0 {
            match n {
                Note::Event(v) if i == id => events.push(*v.downcast::<f64>().unwrap()),
                Note::End(r) if i == id => return (events, r),
                _ => {}
            }
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    panic!("no answer");
}
fn code(e: &Engine, id: u64) -> &'static str {
    finish(e, id).1.err().map_or("ok", |f| f.code)
}
const ALL: &[&str] = &["files:read", "files:write", "command:slow", "command:echo"];

fn slow(ms: f64, job: &Job<f64>) -> Result<f64, Failure> {
    let start = Instant::now();
    while start.elapsed().as_secs_f64() * 1e3 < ms {
        job.check()?;
        std::thread::sleep(Duration::from_millis(1));
    }
    Ok(ms)
}
fn deaf(ms: f64, _: &Job<f64>) -> Result<f64, Failure> {
    std::thread::sleep(Duration::from_millis(ms as u64));
    Ok(ms)
}
fn echo(t: String, _: &Job<f64>) -> Result<String, Failure> {
    Ok(t)
}

#[test]
fn nothing_is_allowed_unless_declared() {
    let (e, d) = engine(&[]);
    for op in [read("a"), write("a", "x"), FileOp::Delete { name: "a".into() }, FileOp::List] {
        let id = e.file(op);
        assert_eq!(code(&e, id), "denied");
    }
    let id = e.work("slow", 1.0, slow, any, any);
    assert_eq!(code(&e, id), "denied");
    e.close(Duration::from_secs(1), Duration::from_secs(1));
    assert!(!d.join("test-app/files").exists(), "refusals must not even create the folder");
    let log = std::fs::read_to_string(d.join("test-app/logs/app.log")).unwrap();
    assert!(log.contains("refused write: denied needs files:write") && log.contains("refused slow: denied"), "{log}");
}

#[test]
fn each_right_allows_only_its_own() {
    let (r, _) = engine(&["files:read"]);
    assert_eq!(code(&r, r.file(read("a"))), "not_found");
    assert_eq!(code(&r, r.file(FileOp::List)), "ok");
    assert_eq!(code(&r, r.file(write("a", "x"))), "denied");
    assert_eq!(code(&r, r.file(FileOp::Delete { name: "a".into() })), "denied");
    let (w, _) = engine(&["files:write", "command:slowly", "command:", "slow", "command:slow "]);
    assert_eq!(code(&w, w.file(write("a", "x"))), "ok");
    assert_eq!(code(&w, w.file(read("a"))), "denied");
    // Names that only look alike.
    assert_eq!(code(&w, w.work("slow", 1.0, slow, any, any)), "denied");
    let (x, _) = engine(&["files:*", "FILES:READ", "files", "*", "command:*"]);
    assert_eq!(code(&x, x.file(read("a"))), "denied");
    assert_eq!(code(&x, x.work("slow", 1.0, slow, any, any)), "denied");
}

#[test]
fn an_app_without_a_proper_id_has_no_folder() {
    for id in ["", "..", "../x", "a/b", "C:x", "con", "Todo", "a..b", "ab", "todo ", "/tmp"] {
        let e = Engine::new(Setup { id, permissions: ALL, limit: 100, net_limit: 100, encrypt: false, data: Some(folder()) });
        assert_eq!(code(&e, e.file(write("a", "x"))), "unavailable", "{id:?}");
    }
}

#[test]
fn oversized_input_output_and_files() {
    let (e, _) = engine(ALL);
    let big = "x".repeat((1 << 20) + 1);
    assert_eq!(code(&e, e.file(write("a", &big))), "too_large");
    assert_eq!(code(&e, e.work("echo", big, echo, any, any)), "too_large");
    fn grow(n: f64, _: &Job<f64>) -> Result<Vec<f64>, Failure> {
        Ok(vec![0.0; n as usize])
    }
    assert_eq!(code(&e, e.work("echo", 1e6, grow, any, any)), "too_large");
    fn loud(_: f64, job: &Job<String>) -> Result<f64, Failure> {
        job.send("x".repeat(2 << 20))?;
        Ok(1.0)
    }
    assert_eq!(code(&e, e.work("echo", 1.0, loud, any, any)), "too_large");
    assert_eq!(code(&e, e.work("echo", "ok".to_string(), echo, any, any)), "ok");
}

#[test]
fn full_queues_say_so_at_once() {
    let (e, _) = engine(ALL);
    let start = Instant::now();
    let ids: Vec<u64> = (0..WORK_WAITING + 10).map(|_| e.work("slow", 60_000.0, slow, any, any)).collect();
    assert!(start.elapsed() < Duration::from_millis(500), "asking must never wait");
    let codes = |n: Vec<(u64, Note)>| n.into_iter().filter_map(|(i, n)| if let Note::End(Err(f)) = n { Some((i, f.code)) } else { None }).collect::<Vec<_>>();
    assert_eq!(codes(e.poll(1000).0), ids[WORK_WAITING..].iter().map(|i| (*i, "busy")).collect::<Vec<_>>());
    ids.iter().for_each(|id| e.cancel(*id));
    let mut ended = 0;
    let start = Instant::now();
    while !e.is_quiet() {
        ended += codes(e.poll(1000).0).iter().filter(|c| c.1 == "cancelled").count();
        assert!(start.elapsed() < Duration::from_secs(5));
    }
    assert_eq!(ended, WORK_WAITING, "every task gets exactly one answer");
    assert_eq!(code(&e, e.work("slow", 1.0, slow, any, any)), "ok");
}

#[test]
fn only_a_few_run_at_once() {
    static NOW: AtomicUsize = AtomicUsize::new(0);
    static MOST: AtomicUsize = AtomicUsize::new(0);
    fn count(_: f64, _: &Job<f64>) -> Result<f64, Failure> {
        MOST.fetch_max(NOW.fetch_add(1, SeqCst) + 1, SeqCst);
        std::thread::sleep(Duration::from_millis(5));
        NOW.fetch_sub(1, SeqCst);
        Ok(0.0)
    }
    let (e, _) = engine(ALL);
    let ids: Vec<u64> = (0..20).map(|_| e.work("slow", 0.0, count, any, any)).collect();
    let (mut done, start) = (0, Instant::now());
    while done < ids.len() {
        done += e.poll(100).0.len();
        assert!(start.elapsed() < Duration::from_secs(10));
    }
    assert_eq!(MOST.load(SeqCst), WORK_RUNNING);
}

#[test]
fn events_arrive_in_order_and_wait_for_the_window() {
    static SENT: AtomicUsize = AtomicUsize::new(0);
    fn chatty(n: f64, job: &Job<f64>) -> Result<f64, Failure> {
        for i in 0..n as usize {
            job.send(i as f64)?;
            SENT.store(i + 1, SeqCst);
        }
        Ok(n)
    }
    let (e, _) = engine(ALL);
    let id = e.work("slow", 1000.0, chatty, any, any);
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(SENT.load(SeqCst), EVENTS_WAITING, "the task waits instead of piling up events");
    let (events, r) = finish(&e, id);
    assert!(r.is_ok());
    assert_eq!(events, (0..1000).map(|i| i as f64).collect::<Vec<_>>());
    // A task that is waiting like that can still be cancelled.
    let id = e.work("slow", 1000.0, chatty, any, any);
    std::thread::sleep(Duration::from_millis(50));
    e.cancel(id);
    assert_eq!(code(&e, id), "cancelled");
}

#[test]
fn progress_keeps_only_the_newest() {
    fn progress(n: f64, job: &Job<f64>) -> Result<f64, Failure> {
        for i in 0..n as usize {
            job.latest(i as f64)?;
        }
        Ok(n)
    }
    let (e, _) = engine(ALL);
    let id = e.work("slow", 200_000.0, progress, any, any);
    std::thread::sleep(Duration::from_millis(300));
    let (events, r) = finish(&e, id);
    assert!(r.is_ok());
    assert!(events.len() < 1000, "{}", events.len());
    assert_eq!(events.last(), Some(&199_999.0), "the newest one is never lost");
    assert!(events.windows(2).all(|w| w[0] < w[1]));
}

#[test]
fn a_flood_wakes_the_window_once_until_it_looks() {
    let (e, _) = engine(ALL);
    let n = Arc::new(AtomicUsize::new(0));
    let m = n.clone();
    e.set_wake(move || {
        m.fetch_add(1, SeqCst);
    });
    fn progress(n: f64, job: &Job<f64>) -> Result<f64, Failure> {
        for i in 0..n as usize {
            job.latest(i as f64)?;
        }
        Ok(n)
    }
    let id = e.work("slow", 100_000.0, progress, any, any);
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(n.load(SeqCst), 1);
    assert_eq!(code(&e, id), "ok");
}

#[test]
fn saves_keep_their_order_and_the_newest_wins() {
    let (e, d) = engine(ALL);
    let ids: Vec<u64> = (0..5000).map(|i| e.file(write("a", &format!("version {i}")))).collect();
    let r = e.file(read("a"));
    let mut ends = std::collections::HashMap::new();
    let start = Instant::now();
    while ends.len() < ids.len() + 1 {
        for (id, n) in e.poll(1000).0 {
            if let Note::End(r) = n {
                assert!(ends.insert(id, r).is_none(), "two answers for one save");
            }
        }
        assert!(start.elapsed() < Duration::from_secs(20));
    }
    // Asked for after the last save, so it sees the last save.
    assert!(matches!(&ends[&r], Ok(Answer::Text(t, _)) if t == "version 4999"));
    assert!(ends[&ids[4999]].is_ok());
    // Those overtaken by very many newer ones hear that the disk is behind; nobody is left waiting.
    assert!(ids.iter().all(|i| ends[i].as_ref().err().map_or(true, |f| f.code == "busy")));
    assert_eq!(std::fs::read_to_string(d.join("test-app/files/a")).unwrap(), "version 4999");
}

#[test]
fn a_command_that_panics_ends_with_an_answer() {
    fn broken(_: f64, _: &Job<f64>) -> Result<f64, Failure> {
        panic!("on purpose")
    }
    let (e, _) = engine(ALL);
    assert_eq!(code(&e, e.work("slow", 1.0, broken, any, any)), "crashed");
    assert_eq!(code(&e, e.work("slow", 1.0, slow, any, any)), "ok");
}

#[test]
fn closing_finishes_saves_and_stops_the_rest() {
    let (e, d) = engine(ALL);
    (0..10).for_each(|_| {
        e.work("slow", 60_000.0, slow, any, any);
    });
    (0..100).for_each(|i| {
        e.file(write(&format!("f{i}"), "kept"));
    });
    let start = Instant::now();
    // A shared computer can need many seconds for a hundred saves. What counts is that it goes when they are done, not when the time is up.
    assert_eq!(e.close(Duration::from_secs(60), Duration::from_secs(2)), Left::default());
    assert!(start.elapsed() < Duration::from_secs(30), "{:?}", start.elapsed());
    for i in 0..100 {
        assert_eq!(std::fs::read_to_string(d.join(format!("test-app/files/f{i}"))).unwrap(), "kept");
    }
    // Nothing is said and nothing starts afterwards.
    assert!(e.poll(1000).0.is_empty());
    assert_eq!(code(&e, e.file(write("late", "x"))), "closing");
    assert!(!d.join("test-app/files/late").exists());
}

#[test]
fn closing_does_not_wait_for_ever() {
    let (e, d) = engine(ALL);
    e.work("slow", 3_000.0, deaf, any, any);
    std::thread::sleep(Duration::from_millis(50));
    let start = Instant::now();
    assert_eq!(e.close(Duration::from_secs(5), Duration::from_millis(300)), Left { writes: 0, tasks: vec!["slow"] });
    assert!(start.elapsed() < Duration::from_secs(1));
    assert!(std::fs::read_to_string(d.join("test-app/logs/app.log")).unwrap().contains("slow did not stop"));
}

#[test]
fn the_log_never_holds_names_contents_or_places() {
    let (e, d) = engine(ALL);
    e.file(write("ชื่อลูกค้า-สมชาย.txt", "เลขบัตร 1101700230708"));
    let id = e.file(read("../สมชาย"));
    assert_eq!(code(&e, id), "bad_name");
    fn leaky(t: String, _: &Job<f64>) -> Result<f64, Failure> {
        Err(Failure::new("no_match", format!("ไม่พบ {t}")))
    }
    let id = e.work("echo", "สมชาย 081-234-5678".to_string(), leaky, any, any);
    assert_eq!(finish(&e, id).1.err().unwrap().message, "ไม่พบ สมชาย 081-234-5678", "the window does get the message");
    std::fs::create_dir_all(d.join("test-app/files/สมชาย")).unwrap();
    let id = e.file(read("สมชาย"));
    assert_eq!(code(&e, id), "bad_name");
    e.log("info", "one\nline\u{7}only");
    e.close(Duration::from_secs(1), Duration::from_secs(1));
    let log = std::fs::read_to_string(d.join("test-app/logs/app.log")).unwrap();
    for w in ["สมชาย", "1101700230708", "081", "ลูกค้า", &d.display().to_string()] {
        assert!(!log.contains(w), "{w} in:\n{log}");
    }
    assert!(log.contains("echo failed: no_match") && log.contains("info one line only") && log.contains("refused read: bad_name"), "{log}");
}

#[test]
fn the_log_has_a_limit() {
    let (e, d) = engine(ALL);
    let line = "x".repeat(400);
    for _ in 0..30 {
        (0..150).for_each(|_| e.log("info", &line));
        std::thread::sleep(Duration::from_millis(4));
    }
    e.close(Duration::from_secs(1), Duration::from_secs(1));
    let total: u64 = std::fs::read_dir(d.join("test-app/logs")).unwrap().map(|f| f.unwrap().metadata().unwrap().len()).sum();
    assert!(total < 800_000, "{total}");
}

#[test]
fn threads_leave_when_there_is_nothing_to_do() {
    if !cfg!(target_os = "linux") {
        return;
    }
    // In a program of its own, since other tests have threads too.
    if std::env::var_os("RECUR_ALONE").is_none() {
        let o = std::process::Command::new(std::env::current_exe().unwrap()).args(["threads_leave", "--nocapture"]).env("RECUR_ALONE", "1").output().unwrap();
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stdout));
        return;
    }
    let threads = || std::fs::read_dir("/proc/self/task").unwrap().count();
    let before = threads();
    let (e, _) = engine(ALL);
    assert_eq!(threads(), before, "no threads before there is something to do");
    let id = e.file(write("a", "x"));
    assert_eq!(code(&e, id), "ok");
    let id = e.work("slow", 1.0, slow, any, any);
    assert_eq!(code(&e, id), "ok");
    assert_eq!(threads(), before + 2);
    std::thread::sleep(Duration::from_millis(5500));
    assert_eq!(threads(), before);
    let id = e.file(read("a"));
    assert_eq!(code(&e, id), "ok");
}
