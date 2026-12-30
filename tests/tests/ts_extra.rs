use recur_tests::open;

#[test]
fn enum_array_destructuring_and_object_helpers_work() {
    let mut s = open(&recur_tests::ts_extra::APP);
    let txt = s.text();
    assert!(txt.contains("status=todo:to-do\n"), "{txt}");
    assert!(txt.contains("prio=0,1/10,11\n"), "{txt}");
    assert!(txt.contains("offs=-1,0,1\n"), "{txt}");
    assert!(txt.contains("nested=n1:x\n"), "{txt}");
    assert!(txt.contains("obj=a+b+c=15\n"), "{txt}");

    s.click("NextStatus");
    assert!(s.text().contains("status=doing:in-progress\n"), "{}", s.text());
    s.click("NextStatus");
    assert!(s.text().contains("status=done:finished\n"), "{}", s.text());

    s.click("RunAsync");
    assert!(s.text().contains("async=alpha|beta,gamma|12\n"), "{}", s.text());
}
