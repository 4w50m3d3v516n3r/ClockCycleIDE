//! rust-analyzer's process. The window speaks the protocol; here its messages only get their
//! frames (`Content-Length: ...`).

use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin};
use std::sync::Mutex;

use cc_build::Host;

#[derive(Default)]
pub struct Server(Mutex<Option<Running>>);

struct Running {
    child: Child,
    stdin: ChildStdin,
}

impl Server {
    /// `on` gets every message, and None when the server has ended.
    pub fn start(&self, host: &Host, dir: &Path, on: impl Fn(Option<String>) + Send + 'static) -> Result<(), String> {
        let mut now = self.0.lock().unwrap();
        stop(now.take());
        let mut child = host.language_server(dir).map_err(|e| e.to_string())?;
        let (stdin, stdout) = (child.stdin.take().expect("piped"), child.stdout.take().expect("piped"));
        std::thread::spawn(move || {
            let mut out = BufReader::new(stdout);
            while let Some(m) = read(&mut out) {
                on(Some(m));
            }
            on(None);
        });
        *now = Some(Running { child, stdin });
        Ok(())
    }

    pub fn send(&self, message: &str) -> Result<(), String> {
        match &mut *self.0.lock().unwrap() {
            Some(r) => write!(r.stdin, "Content-Length: {}\r\n\r\n{message}", message.len()).and_then(|()| r.stdin.flush()).map_err(|e| e.to_string()),
            None => Err(cc_lang::t!("rust-analyzer doesn't run")),
        }
    }

    pub fn stop(&self) {
        stop(self.0.lock().unwrap().take());
    }
}

/// rust-analyzer ends when its input closes.
fn stop(r: Option<Running>) {
    if let Some(Running { mut child, stdin }) = r {
        drop(stdin);
        std::thread::spawn(move || child.wait());
    }
}

fn read(r: &mut impl BufRead) -> Option<String> {
    let mut length = None;
    loop {
        let mut line = String::new();
        if r.read_line(&mut line).ok()? == 0 {
            return None;
        }
        let line = line.trim_end();
        if line.is_empty() && length.is_some() {
            break;
        }
        if let Some((k, v)) = line.split_once(':')
            && k.eq_ignore_ascii_case("content-length")
        {
            length = v.trim().parse::<usize>().ok();
        }
    }
    let mut b = vec![0; length?];
    r.read_exact(&mut b).ok()?;
    String::from_utf8(b).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames() {
        let t = "Content-Length: 3\r\n\r\n{ü}Content-Type: x\r\ncontent-length: 2\r\n\r\n{}";
        let t = t.replace("th: 3", "th: 4");
        let mut r = t.as_bytes();
        assert_eq!(read(&mut r).as_deref(), Some("{ü}"));
        assert_eq!(read(&mut r).as_deref(), Some("{}"));
        assert_eq!(read(&mut r), None);
    }
}
