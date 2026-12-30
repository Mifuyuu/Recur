//! Clipboard (`readClipboard`/`writeClipboard`), `openUrl`, HTTP response headers, and HTTP error bodies.
use recur_runtime::{App, Session};
use recur_tests::*;
use std::sync::{Arc, Mutex};

const API: &str = "https://api.example.com";

fn out(s: &Session) -> String {
    s.text().lines().find_map(|l| l.strip_prefix("out:")).unwrap_or("").trim().to_string()
}

fn set_url(s: &mut Session, url: &str) {
    s.click_field("url");
    s.press("ctrl+a");
    s.set_clipboard(url);
    s.press("ctrl+v");
}

#[test]
fn clipboard_read_write_and_permissions() {
    let mut s = open(&native_extra::APP);
    s.set_clipboard("initial-text");
    s.click("ClipReadCb");
    assert_eq!(out(&s), "cb:initial-text");

    s.click("ClipWriteCb");
    assert_eq!(out(&s), "wrote-cb");
    assert_eq!(s.clipboard_text(), "from-cb");

    s.click("ClipAsync");
    assert_eq!(out(&s), "clip:copied-async");
    assert_eq!(s.clipboard_text(), "copied-async");

    s.click("ClipCancel");
    s.tick(1_000.0);
    assert_eq!(out(&s), "err:cancelled");
    assert_eq!(s.clipboard_text(), "copied-async");

    // Without clipboard permissions, runtime refuses both read and write.
    let denied = App { permissions: &[], ..native_extra::APP };
    let mut s2 = open(&denied);
    s2.set_clipboard("secret");
    s2.click("ClipReadCb");
    assert_eq!(out(&s2), "err:denied");
    s2.click("ClipWriteCb");
    assert_eq!(out(&s2), "err:denied");
    assert_eq!(s2.clipboard_text(), "secret");
}

#[test]
fn open_url_validates_origin_and_scheme() {
    let mut s = open(&native_extra::APP);
    let opened: Arc<Mutex<Vec<String>>> = Arc::default();
    let seen = opened.clone();
    s.engine().set_url_opener(Box::new(move |u| {
        seen.lock().unwrap().push(u.to_string());
        Ok(())
    }));

    // Declared origin succeeds and preserves path, query, and #fragment.
    s.click("OpenLink");
    assert!(s.wait_native(5_000));
    assert_eq!(out(&s), "opened");
    assert_eq!(*opened.lock().unwrap(), vec!["https://docs.example.com/guide?v=1#intro"]);

    // Undeclared origin is denied.
    set_url(&mut s, "https://evil.example.com/phish");
    s.click("OpenLink");
    assert!(s.wait_native(5_000));
    assert_eq!(out(&s), "open-err:denied");

    // Dangerous or non-https schemes are rejected as bad_address.
    for bad in ["javascript:alert(1)", "file:///etc/passwd", "data:text/html,hi", "http://docs.example.com/"] {
        set_url(&mut s, bad);
        s.click("OpenLink");
        assert!(s.wait_native(5_000));
        assert_eq!(out(&s), "open-err:bad_address", "url: {bad}");
    }
    assert_eq!(opened.lock().unwrap().len(), 1);

    // Without open: permission, even the declared URL is denied.
    let no_open = App { permissions: &[], ..native_extra::APP };
    let mut s2 = open(&no_open);
    s2.click("OpenLink");
    assert!(s2.wait_native(5_000));
    assert_eq!(out(&s2), "open-err:denied");
}

#[test]
fn network_response_headers_and_error_body() {
    let server = Server::new(|r| match r.path.as_str() {
        "/headers" => Answer::with_headers("hello", "X-Custom-Tag: Recur-OK\r\nETag: \"v42\"\r\n"),
        "/fail" => Answer::error(422, r#"{"error":"invalid_input"}"#),
        _ => Answer::status(404),
    });
    let mut s = open_routed(&native_extra::APP, &[(API, &server.at)]);

    s.click("FetchHeaders");
    assert!(s.wait_native(10_000));
    assert_eq!(out(&s), "hdr:hello|Recur-OK|\"v42\"|200");

    s.click("FetchErrCb");
    assert!(s.wait_native(10_000));
    assert_eq!(out(&s), "err-cb:http:422:{\"error\":\"invalid_input\"}");

    s.click("FetchErrAsync");
    assert!(s.wait_native(10_000));
    assert_eq!(out(&s), "err-async:http:422:{\"error\":\"invalid_input\"}");
}
