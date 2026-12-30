//! Packages from the `packages` of recur.json: components, styles and native commands.
use recur_runtime::Session;
use recur_tests::*;

fn has(s: &Session, line: &str) -> bool {
    s.text().lines().any(|l| l == line)
}

#[test]
fn components_and_modules_come_from_packages() {
    let mut s = open(&packages::APP);
    for l in ["[X]", "fmt=[Y]", "card=t:0", "hello-from-pkg=[ME]", "reply=none", "mark=../0/mark.svg"] {
        assert!(has(&s, l), "missing {l:?} in:\n{}", s.text());
    }
    s.click("KitInc");
    s.click("KitInc");
    assert!(has(&s, "card=t:2"), "{}", s.text());
}

#[test]
fn the_app_can_override_packages_and_packages_can_override_recur() {
    let s = open(&packages::APP);
    for (text, color) in [("over ui.css", 0xff111111), ("later package", 0xff222222), ("app last", 0xff333333)] {
        assert_eq!(s.text_color(text), Some(color), "{text}");
    }
}

#[test]
#[cfg_attr(feature = "live", ignore = "native commands are not run by recur-live")]
fn native_commands_come_from_packages() {
    let mut s = open(&packages::APP);
    s.click("greet");
    assert!(s.wait_native(10_000));
    assert!(has(&s, "reply=Hi, Ann!"), "{}", s.text());
    s.click("older");
    assert!(s.wait_native(10_000));
    assert!(has(&s, "reply=Now 8"), "{}", s.text());
}
