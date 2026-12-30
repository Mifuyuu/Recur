use recur_tests::open;

#[test]
fn set_map_and_json_work_end_to_end() {
    let mut s = open(&recur_tests::collections::APP);
    let txt = s.text();
    assert!(txt.contains("set=2:b-a:b,a:ba:BA\n"), "{txt}");
    assert!(txt.contains("numset=3:true:true\n"), "{txt}");
    assert!(txt.contains("map=2:alice,bob:10,20:alice=10;bob=20;:-1\n"), "{txt}");
    assert!(txt.contains("json={\"name\":\"Ada\",\"age\":36}|Ada:36|G|true:true:1+2+3\n"), "{txt}");

    // Toggle "c" into and out of Set<string> state via new Set(old).
    s.click("ToggleC");
    assert!(s.text().contains("set=3:b-a-c:b,a,c:bac:BAC\n"), "{}", s.text());
    s.click("ToggleC");
    assert!(s.text().contains("set=2:b-a:b,a:ba:BA\n"), "{}", s.text());

    // Update and insert in Map<string, number> state via new Map(old), preserving insertion order.
    s.click("BumpBob");
    assert!(s.text().contains("map=3:alice,bob,cara:10,25,30:alice=10;bob=25;cara=30;:-1\n"), "{}", s.text());

    // Clear Map state.
    s.click("ClearScores");
    assert!(s.text().contains("map=0::::-1\n"), "{}", s.text());
}

#[test]
fn loops_see_what_they_change_themselves() {
    let mut s = open(&recur_tests::collections::APP);
    // What Node makes of the same function.
    assert!(s.text().contains("walks=136811,1,3,11ad139a1z7:\n"), "{}", s.text());
    s.click("WalkLater");
    for i in 1..20 {
        s.tick(i as f64 * 10.0);
    }
    assert!(s.text().contains(":xzw\n"), "{}", s.text());
}
