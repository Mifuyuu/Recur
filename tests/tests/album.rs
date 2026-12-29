//! The example that shows pictures from the web and from people's own files, and updates itself.
use recur_tests::*;
use recur_native::update::{self, Offer};

#[test]
fn keeps_pictures_and_finds_a_new_version() {
    use_helper(env!("CARGO_BIN_EXE_recur-tests"));
    // As the real service does: the first server sends on to the second one.
    let web = Server::new(|r| if r.path.starts_with("/id/") && r.path.ends_with("/1200/800.jpg") { Answer::moved(&format!("https://fastly.picsum.photos{}?hmac=x", r.path)) } else { Answer::status(404) });
    let fast = Server::new(|_| file("a.jpg").into());
    let maker = Server::new(|_| update::write(&Offer { id: "recur-album".into(), version: "1.1.0".into(), file: "a.exe".into(), size: 1 << 21, sha256: "0".repeat(64), notes: String::new() }, &[[1; 32]]).into_bytes().into());
    let routes = [("https://picsum.photos", &*web.at), ("https://fastly.picsum.photos", &*fast.at), ("http://127.0.0.1:47850", &*maker.at)];
    let d = folder();
    let open = || {
        let mut s = recur_runtime::Session::with_data(as_run(&album::APP), (820.0, 680.0), Some(d.clone()));
        routes.iter().for_each(|r| s.engine().reroute(r.0, r.1));
        assert!(s.wait_native(10_000));
        s
    };
    let mut s = open();
    assert!(s.text().contains("ยังไม่มีรูป"));
    s.click("เพิ่มรูปจากเว็บ");
    assert!(s.wait_native(10_000));
    assert!(s.text().contains("รูปจากเว็บ 1016") && !s.text().contains("..."), "{}", s.text());
    assert_eq!((web.count(), fast.count()), (1, 1), "the large and the small one are the same");

    let p = d.join("ทะเล.webp");
    std::fs::write(&p, file("a.webp")).unwrap();
    let q = p.clone();
    s.engine().set_chooser(Box::new(move |_| Some(q.clone())));
    s.click("เพิ่มรูปจากเครื่อง");
    assert!(s.wait_native(10_000));
    assert!(s.text().contains("ทะเล.webp") && !s.text().contains("..."), "{}", s.text());
    let q = d.join("หาย.webp");
    s.engine().set_chooser(Box::new(move |_| Some(q.clone())));
    s.click("เพิ่มรูปจากเครื่อง");
    assert!(s.wait_native(10_000));
    assert!(s.text().contains("เปิดรูปไม่ได้: The file was not found"), "{}", s.text());
    // This maker's key is not the one that the example knows.
    s.click("ตรวจหารุ่นใหม่");
    assert!(s.wait_native(10_000));
    assert!(s.text().contains("ตรวจไม่ได้: This update is not from the maker of the app"), "{}", s.text());
    s.close();
    drop(s);

    // The chosen file is gone, its copy is not.
    std::fs::remove_file(&p).unwrap();
    let mut s = open();
    assert!(s.text().contains("ทะเล.webp") && !s.text().contains("..."), "{}", s.text());
    s.click("ลบรูปนี้");
    assert!(s.wait_native(10_000));
    assert!(s.text().contains("รูปจากเว็บ 1016") && !d.join("files/photos/2").exists(), "{}", s.text());
    s.close();
}
