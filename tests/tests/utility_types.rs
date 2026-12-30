use recur_tests::open;

#[test]
fn utility_types_record_and_object_entries_work() {
    let mut s = open(&recur_tests::utility_types::APP);
    let txt = s.text();
    assert!(txt.contains("util=1:Ada|2:Grace|dev|Ada|name\n"), "{txt}");
    assert!(txt.contains("tab=Home:3|Open!/Done!\n"), "{txt}");
    assert!(txt.contains("labels=home:Home;search:Find;settings:Prefs;\n"), "{txt}");
    assert!(txt.contains("scores=alice=10;team-b=20;keys=alice,team-b|vals=10,20\n"), "{txt}");
    assert!(txt.contains("json=10,20\n"), "{txt}");
    assert!(txt.contains("map=x:7,y:8,\n"), "{txt}");

    s.click("GoSettings");
    assert!(s.text().contains("tab=Prefs:0|Open!/Done!\n"), "{}", s.text());

    s.click("AddCarol");
    assert!(s.text().contains("scores=alice=10;team-b=20;carol=35;keys=alice,team-b,carol|vals=10,20,35\n"), "{}", s.text());

    s.click("RunAsync");
    assert!(s.text().contains("async=alice=10|team-b=20|carol=35|\n"), "{}", s.text());
}
