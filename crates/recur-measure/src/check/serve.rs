//! A small web server on this computer, for the parts that need one. Only this computer can reach it, so
//! the firewall has nothing to ask.
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread::spawn;
use std::time::Duration;

pub struct Say {
    pub status: &'static str,
    pub more: String,
    pub body: Vec<u8>,
    /// Hangs up after this many bytes, as a bad line does.
    pub cut: Option<usize>,
}
impl Say {
    pub fn ok(body: Vec<u8>) -> Say {
        Say { status: "200 OK", more: String::new(), body, cut: None }
    }
    pub fn no() -> Say {
        Say { status: "404 Not Found", more: String::new(), body: Vec::new(), cut: None }
    }
    pub fn moved(to: String) -> Say {
        Say { status: "302 Found", more: format!("Location: {to}\r\n"), body: Vec::new(), cut: None }
    }
}

fn talk(mut c: TcpStream, answer: &dyn Fn(&str) -> Say) {
    let _ = c.set_read_timeout(Some(Duration::from_secs(15)));
    let (mut head, mut buf) = (Vec::new(), [0u8; 1024]);
    while !head.windows(4).any(|w| w == b"\r\n\r\n") {
        match c.read(&mut buf) {
            Ok(n) if n > 0 && head.len() < 65536 => head.extend(&buf[..n]),
            _ => return,
        }
    }
    let head = String::from_utf8_lossy(&head).to_string();
    let s = answer(head.split(' ').nth(1).unwrap_or(""));
    let _ = c.write_all(format!("HTTP/1.1 {}\r\nContent-Length: {}\r\nConnection: close\r\n{}\r\n", s.status, s.body.len(), s.more).as_bytes());
    let _ = c.write_all(&s.body[..s.cut.unwrap_or(s.body.len()).min(s.body.len())]);
}

/// Answers every request, for as long as this program runs.
pub fn start(port: u16, answer: impl Fn(&str) -> Say + Send + Sync + 'static) -> std::io::Result<()> {
    let l = TcpListener::bind(("127.0.0.1", port))?;
    let answer = std::sync::Arc::new(answer);
    spawn(move || {
        for c in l.incoming().flatten() {
            let a = answer.clone();
            spawn(move || talk(c, &*a));
        }
    });
    Ok(())
}
