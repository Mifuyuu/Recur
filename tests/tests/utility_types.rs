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
    assert!(txt.contains("map=x:7,2:8,\n"), "{txt}");
    assert!(txt.contains("nowhere=none|Open!\n"), "{txt}");
    assert!(txt.contains("order=2,10,b,01|2=3,3=5,10=2,b=1,01=4,|{\"2\":3,\"10\":2,\"b\":1,\"01\":4}|{\"2\":3,\"10\":2,\"b\":4}\n"), "{txt}");
    assert!(txt.contains("seats={\"2\":3,\"10\":1,\"b\":2,\"บ้าน\":4}|4\n"), "{txt}");
    assert!(txt.contains("counted={\"to\":2,\"be\":2,\"or\":1,\"not\":1}|{\"to\":2,\"be\":2,\"not\":1}\n"), "{txt}");
    assert!(txt.contains("patched={\"id\":7,\"name\":\"New\",\"bio\":\"kept\"}|{\"id\":2,\"name\":\"Grace\",\"bio\":\"added\"}|{\"x\":1,\"y\":3,\"z\":4}\n"), "{txt}");

    s.click("GoSettings");
    assert!(s.text().contains("tab=Prefs:0|Open!/Done!\n"), "{}", s.text());

    s.click("AddCarol");
    assert!(s.text().contains("scores=alice=10;team-b=20;carol=35;keys=alice,team-b,carol|vals=10,20,35\n"), "{}", s.text());

    s.click("RunAsync");
    assert!(s.text().contains("async=alice=10|team-b=20|carol=35|\n"), "{}", s.text());
}
