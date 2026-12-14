//! VICE's binary monitor, version 2 of its protocol (VICE's manual, chapter "Binary monitor").
//!
//! Every command stops the C64 until [`Monitor::resume`].

use std::io::{ErrorKind, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::Path;
use std::time::{Duration, Instant};

use crate::{Error, Result};

const STX: u8 = 2;
const API: u8 = 2;

mod cmd {
    pub const MEM_GET: u8 = 0x01;
    pub const CHECKPOINT_INFO: u8 = 0x11;
    pub const CHECKPOINT_DELETE: u8 = 0x13;
    pub const CHECKPOINT_LIST: u8 = 0x14;
    pub const KEYBOARD_FEED: u8 = 0x72;
    pub const VICE_INFO: u8 = 0x85;
    pub const EXIT: u8 = 0xAA;
    pub const QUIT: u8 = 0xBB;
    pub const AUTOSTART: u8 = 0xDD;
}

#[derive(Debug, PartialEq, Eq)]
struct Message {
    kind: u8,
    error: u8,
    id: u32,
    body: Vec<u8>,
}

pub struct Monitor {
    stream: TcpStream,
    timeout: Duration,
    next_id: u32,
    received: Vec<u8>,
}

/// The first message in `b` and its length. None: there must come more.
fn parse(b: &[u8]) -> Result<Option<(Message, usize)>> {
    if b.first().is_some_and(|c| *c != STX) {
        return Err(Error::Vice("the answer isn't from VICE's binary monitor".into()));
    }
    let word = |o: usize| b.get(o..o + 4).map(|w| u32::from_le_bytes([w[0], w[1], w[2], w[3]]));
    let (Some(len), Some(id)) = (word(2), word(8)) else { return Ok(None) };
    let end = 12 + len as usize;
    Ok(b.get(12..end).map(|body| (Message { kind: b[6], error: b[7], id, body: body.to_vec() }, end)))
}

fn request(id: u32, command: u8, body: &[u8]) -> Vec<u8> {
    let mut m = vec![STX, API];
    m.extend((body.len() as u32).to_le_bytes());
    m.extend(id.to_le_bytes());
    m.push(command);
    m.extend(body);
    m
}

impl Monitor {
    pub fn connect(port: u16, timeout: Duration) -> Result<Monitor> {
        let stream = TcpStream::connect_timeout(&SocketAddr::from(([127, 0, 0, 1], port)), timeout).map_err(Error::Lost)?;
        stream.set_nodelay(true).and_then(|()| stream.set_write_timeout(Some(timeout))).map_err(Error::Lost)?;
        Ok(Monitor { stream, timeout, next_id: 1, received: Vec::new() })
    }

    fn receive(&mut self, until: Instant) -> Result<Message> {
        loop {
            if let Some((m, n)) = parse(&self.received)? {
                self.received.drain(..n);
                return Ok(m);
            }
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(Error::Silent);
            }
            self.stream.set_read_timeout(Some(left)).map_err(Error::Lost)?;
            let mut part = [0; 4096];
            match self.stream.read(&mut part) {
                Ok(0) => return Err(Error::Lost(ErrorKind::UnexpectedEof.into())),
                Ok(n) => self.received.extend_from_slice(&part[..n]),
                Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted) => {}
                Err(e) => return Err(Error::Lost(e)),
            }
        }
    }

    /// Sends a command and gives all messages that answer it; the last has the command's number.
    fn ask(&mut self, command: u8, body: &[u8]) -> Result<Vec<Message>> {
        let id = self.next_id;
        self.next_id += 1;
        self.stream.write_all(&request(id, command, body)).map_err(Error::Lost)?;
        let until = Instant::now() + self.timeout;
        let mut v = Vec::new();
        loop {
            let m = self.receive(until)?;
            // Others are what VICE reports on its own.
            if m.id != id {
                continue;
            }
            if m.error != 0 {
                return Err(Error::Refused { command, error: m.error });
            }
            let last = m.kind == command;
            v.push(m);
            if last {
                return Ok(v);
            }
        }
    }

    pub fn resume(&mut self) -> Result<()> {
        self.ask(cmd::EXIT, &[]).map(|_| ())
    }

    pub fn quit(&mut self) -> Result<()> {
        self.ask(cmd::QUIT, &[]).map(|_| ())
    }

    /// For example (3, 10).
    pub fn version(&mut self) -> Result<(u32, u32)> {
        let m = self.ask(cmd::VICE_INFO, &[])?.pop().ok_or(Error::Silent)?;
        match m.body[..] {
            [n, major, minor, ..] if n >= 2 => Ok((major as u32, minor as u32)),
            _ => Err(Error::Vice("VICE didn't tell its version".into())),
        }
    }

    /// Reads RAM from `first` to `last`, both included, also under ROMs and chips.
    pub fn read_ram(&mut self, first: u16, last: u16) -> Result<Vec<u8>> {
        let body = [&[0], &first.to_le_bytes()[..], &last.to_le_bytes(), &[0, 1, 0]].concat();
        let m = self.ask(cmd::MEM_GET, &body)?.pop().ok_or(Error::Silent)?;
        m.body.get(2..).map(<[u8]>::to_vec).ok_or_else(|| Error::Vice("VICE sent no memory".into()))
    }

    /// Types on the C64's keyboard, in its own character set: `b"BOB\r"` types `bob` and RETURN.
    pub fn type_keys(&mut self, petscii: &[u8]) -> Result<()> {
        let len = u8::try_from(petscii.len()).map_err(|_| Error::Vice("too much to type at once".into()))?;
        self.ask(cmd::KEYBOARD_FEED, &[&[len], petscii].concat()).map(|_| ())
    }

    /// Resets the C64, then loads and starts a program or the first one of a disk.
    pub fn autostart(&mut self, file: &Path) -> Result<()> {
        let name = file.display().to_string().into_bytes();
        let len = u8::try_from(name.len()).map_err(|_| Error::Vice(format!("VICE can't start {}: the path is too long", file.display())))?;
        self.ask(cmd::AUTOSTART, &[&[1, 0, 0, len], &name[..]].concat()).map(|_| ())
    }

    /// Takes all breakpoints away: they stay in VICE when a connection ends.
    pub fn clear_stops(&mut self) -> Result<()> {
        for m in self.ask(cmd::CHECKPOINT_LIST, &[])? {
            if let (cmd::CHECKPOINT_INFO, Some(number)) = (m.kind, m.body.get(..4)) {
                let number = number.to_vec();
                self.ask(cmd::CHECKPOINT_DELETE, &number)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A request and an answer have the same beginning, but the answer has an error number.
    fn answer(kind: u8, error: u8, id: u32, body: &[u8]) -> Vec<u8> {
        let mut m = vec![STX, API];
        m.extend((body.len() as u32).to_le_bytes());
        m.extend([kind, error]);
        m.extend(id.to_le_bytes());
        m.extend(body);
        m
    }

    #[test]
    fn messages_in_pieces() {
        let b = answer(0x85, 0, 7, &[4, 3, 10, 0, 0]);
        for n in 0..b.len() {
            assert_eq!(parse(&b[..n]).unwrap(), None, "{n}");
        }
        let (m, n) = parse(&[&b[..], &[2, 2]].concat()).unwrap().unwrap();
        assert_eq!((m.kind, m.id, n), (0x85, 7, b.len()));
        assert!(parse(b"HTTP/1.1").is_err());
    }

    /// Events and answers to others come in between; errors are told.
    #[test]
    fn a_conversation() {
        let l = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = l.local_addr().unwrap().port();
        let server = std::thread::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            let mut b = [0; 11];
            s.read_exact(&mut b).unwrap();
            assert_eq!(b[..], request(1, cmd::VICE_INFO, &[])[..]);
            s.write_all(&answer(0x62, 0, u32::MAX, &[0, 0])).unwrap();
            s.write_all(&answer(cmd::VICE_INFO, 0, 1, &[4, 3, 10, 0, 0])).unwrap();
            s.read_exact(&mut b).unwrap();
            s.write_all(&answer(cmd::EXIT, 0x8F, 2, &[])).unwrap();
        });
        let mut m = Monitor::connect(port, Duration::from_secs(5)).unwrap();
        assert_eq!(m.version().unwrap(), (3, 10));
        assert!(matches!(m.resume(), Err(Error::Refused { command: cmd::EXIT, error: 0x8F })));
        assert!(matches!(m.resume(), Err(Error::Lost(_))));
        server.join().unwrap();
    }
}
