use recur_tests::open;

#[test]
fn discriminated_unions_narrowing_and_exhaustiveness_work() {
    let mut s = open(&recur_tests::unions::APP);
    let txt = s.text();
    assert!(txt.contains("counter=10:init\n"), "{txt}");
    assert!(txt.contains("res=OK:hello(v1)|T:hello\n"), "{txt}");
    assert!(txt.contains("jsx-ok=hello\n"), "{txt}");
    assert!(txt.contains("load=#1:idle|busy-or-idle:1\n"), "{txt}");
    assert!(txt.contains("replies=ok:yes|fail:no|retry:5\n"), "{txt}");
    assert!(txt.contains("expr=13\n"), "{txt}");
    assert!(txt.contains("nullish=maybe-other|maybe-not-load\n"), "{txt}");

    s.click("Add5");
    assert!(s.text().contains("counter=15:init\n"), "{}", s.text());
    s.click("Label");
    assert!(s.text().contains("counter=15:hi\n"), "{}", s.text());
    s.click("Reset");
    assert!(s.text().contains("counter=0:clean\n"), "{}", s.text());

    s.click("FailRes");
    let txt = s.text();
    assert!(txt.contains("res=ERR:bad|F:bad\n"), "{txt}");
    assert!(!txt.contains("jsx-ok="), "{txt}");

    s.click("ToLoad");
    assert!(s.text().contains("load=#1:loading(50)|busy-or-idle:1\n"), "{}", s.text());
    s.click("ToReady");
    assert!(s.text().contains("load=#2:ready[a,b]|done:2\n"), "{}", s.text());

    s.click("SetMaybeReady");
    assert!(s.text().contains("nullish=maybe-ready:x+y|maybe-not-load\n"), "{}", s.text());
    s.click("SetMaybeLoad");
    assert!(s.text().contains("nullish=maybe-other|maybe-load:80\n"), "{}", s.text());

    s.click("RunAsync");
    assert!(s.text().contains("async=add:9|reset:0\n"), "{}", s.text());
}
