//! VICE's binary monitor, version 2 of its protocol (VICE's manual, chapter "Binary monitor").
//!
//! Every command stops the C64 until [`Monitor::resume`].

use std::io::{Read, Write};
use std::net::{Shutdown, SocketAddr, TcpStream};
use std::path::Path;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::{Duration, Instant};

use crate::{Error, Result};

const STX: u8 = 2;
const API: u8 = 2;
/// What VICE tells on its own has this number instead of a command's.
const EVENT: u32 = u32::MAX;

mod cmd {
    pub const MEM_GET: u8 = 0x01;
    pub const MEM_SET: u8 = 0x02;
    pub const CHECKPOINT_INFO: u8 = 0x11;
    pub const CHECKPOINT_SET: u8 = 0x12;
    pub const CHECKPOINT_DELETE: u8 = 0x13;
    pub const CHECKPOINT_LIST: u8 = 0x14;
    pub const CONDITION_SET: u8 = 0x22;
    pub const REGISTERS_GET: u8 = 0x31;
    pub const REGISTERS_SET: u8 = 0x32;
    pub const RESOURCE_GET: u8 = 0x51;
    pub const RESOURCE_SET: u8 = 0x52;
    pub const STOPPED: u8 = 0x62;
    pub const RESUMED: u8 = 0x63;
    pub const ADVANCE: u8 = 0x71;
    pub const KEYBOARD_FEED: u8 = 0x72;
    pub const PING: u8 = 0x81;
    pub const REGISTERS_AVAILABLE: u8 = 0x83;
    pub const DISPLAY_GET: u8 = 0x84;
    pub const VICE_INFO: u8 = 0x85;
    pub const CPU_HISTORY: u8 = 0x86;
    pub const EXIT: u8 = 0xAA;
    pub const QUIT: u8 = 0xBB;
    pub const AUTOSTART: u8 = 0xDD;
}

/// What happens in VICE while nobody asks.
#[derive(Debug)]
pub enum Event {
    /// The C64 stands still, also because of a question. `hits`: the checkpoints that stopped it.
    Stopped {
        pc: u16,
        registers: Vec<(u8, u16)>,
        hits: Vec<u32>,
    },
    Resumed,
    /// VICE has ended, or the connection has.
    Lost,
}

/// An instruction from the processor's history: the registers before it, by VICE's numbers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Executed {
    pub registers: Vec<(u8, u16)>,
    /// Clock cycles since the C64 was switched on.
    pub cycle: u64,
    /// The instruction; bytes after its length are whatever came next.
    pub bytes: [u8; 3],
}

fn executed(b: &[u8]) -> Option<Vec<Executed>> {
    let count = u32::from_le_bytes(b.get(..4)?.try_into().ok()?) as usize;
    let mut at = 4;
    let mut all = Vec::with_capacity(count);
    for _ in 0..count {
        let size = *b.get(at)? as usize;
        let e = b.get(at + 1..at + 1 + size)?;
        at += 1 + size;
        let n = u16::from_le_bytes(e.get(..2)?.try_into().ok()?) as usize;
        let mut registers = Vec::with_capacity(n);
        let mut r = 2;
        for _ in 0..n {
            let len = *e.get(r)? as usize;
            let item = e.get(r + 1..r + 1 + len)?;
            registers.push((*item.first()?, u16::from_le_bytes(item.get(1..3)?.try_into().ok()?)));
            r += 1 + len;
        }
        let cycle = u64::from_le_bytes(e.get(r..r + 8)?.try_into().ok()?);
        let len = *e.get(r + 8)? as usize;
        let code = e.get(r + 9..r + 9 + len)?;
        all.push(Executed { registers, cycle, bytes: [*code.first()?, *code.get(1)?, *code.get(2)?] });
    }
    Some(all)
}

/// VICE's picture, border included.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Screen {
    pub width: u16,
    pub height: u16,
    /// Where the inner part, without the border, is.
    pub inner: (u16, u16, u16, u16),
    /// A colour number for each dot, line by line.
    pub dots: Vec<u8>,
}

fn screen(b: &[u8]) -> Option<Screen> {
    let word = |o: usize| b.get(o..o + 2).map(|w| u16::from_le_bytes([w[0], w[1]]));
    let info = u32::from_le_bytes(b.get(..4)?.try_into().ok()?) as usize;
    let (width, height) = (word(4)?, word(6)?);
    // VICE 3.10 gives the whole frame, and on PAL (312 lines) says that the inner part begins a line lower than it
    // does: the first line of a bitmap (line 51 of the C64) is in the line above. On NTSC (263 or 262 lines) it is
    // right (`cc-formats/tests/viewer.rs` compares every dot of both).
    let top = word(10)?;
    let inner = (word(8)?, if height > 263 { top.saturating_sub(1) } else { top }, word(12)?, word(14)?);
    if *b.get(16)? != 8 {
        return None;
    }
    let len = u32::from_le_bytes(b.get(4 + info..8 + info)?.try_into().ok()?) as usize;
    // VICE 3.10 counts the answer without this length's 4 bytes, so the last 4 dots don't come. They
    // are in the border's corner.
    let mut dots = b.get(8 + info..(8 + info + len).min(b.len()))?.to_vec();
    if dots.len() + 4 < len || len != width as usize * height as usize {
        return None;
    }
    let last = dots.last().copied().unwrap_or(0);
    dots.resize(len, last);
    Some(Screen { width, height, inner, dots })
}

/// What a checkpoint waits for.
pub mod on {
    pub const READ: u8 = 1;
    pub const WRITE: u8 = 2;
    pub const EXECUTE: u8 = 4;
}

/// Banks of the memory, by VICE's numbers.
pub mod bank {
    /// As the processor sees it at the moment.
    pub const CPU: u16 = 0;
    pub const RAM: u16 = 1;
    pub const ROM: u16 = 2;
    pub const IO: u16 = 3;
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
    answers: Receiver<Message>,
}

/// The first message in `b` and its length. None: there must come more.
fn parse(b: &[u8]) -> Result<Option<(Message, usize)>> {
    if b.first().is_some_and(|c| *c != STX) {
        return Err(Error::Vice(cc_lang::t!("the answer isn't from VICE's binary monitor")));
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

/// Reads everything that VICE sends, until the connection ends.
fn listen(mut stream: TcpStream, answers: Sender<Message>, mut on: impl FnMut(Event)) {
    let mut received = Vec::new();
    let mut part = [0; 16384];
    let (mut hits, mut registers) = (Vec::new(), Vec::new());
    loop {
        match stream.read(&mut part) {
            Ok(0) => break,
            Ok(n) => received.extend_from_slice(&part[..n]),
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        }
        let mut done = 0;
        while let Ok(Some((m, n))) = parse(&received[done..]) {
            done += n;
            if m.id != EVENT {
                if answers.send(m).is_err() {
                    return;
                }
                continue;
            }
            match (m.kind, &m.body[..]) {
                (cmd::CHECKPOINT_INFO, [a, b, c, d, 1, ..]) => hits.push(u32::from_le_bytes([*a, *b, *c, *d])),
                (cmd::REGISTERS_GET, body) => registers = register_values(body),
                (cmd::STOPPED, [a, b, ..]) => {
                    let (hits, registers) = (std::mem::take(&mut hits), std::mem::take(&mut registers));
                    on(Event::Stopped { pc: u16::from_le_bytes([*a, *b]), registers, hits });
                }
                (cmd::RESUMED, _) => on(Event::Resumed),
                _ => {}
            }
        }
        if parse(&received[done..]).is_err() {
            break;
        }
        received.drain(..done);
    }
    on(Event::Lost);
}

/// Lists in VICE's messages: a number of items, each with its length.
fn items(body: &[u8]) -> impl Iterator<Item = &[u8]> {
    let mut rest = body.get(2..).unwrap_or(&[]);
    std::iter::from_fn(move || {
        let (n, r) = rest.split_first()?;
        let item = r.get(..*n as usize)?;
        rest = &r[*n as usize..];
        Some(item)
    })
}

fn register_values(body: &[u8]) -> Vec<(u8, u16)> {
    items(body).filter_map(|i| if let [id, a, b, ..] = i { Some((*id, u16::from_le_bytes([*a, *b]))) } else { None }).collect()
}

impl Drop for Monitor {
    fn drop(&mut self) {
        let _ = self.stream.shutdown(Shutdown::Both);
    }
}

impl Monitor {
    pub fn connect(port: u16, timeout: Duration) -> Result<Monitor> {
        Monitor::connect_with(port, timeout, |_| {})
    }

    /// `on` hears what happens, on a thread of its own.
    pub fn connect_with(port: u16, timeout: Duration, on: impl FnMut(Event) + Send + 'static) -> Result<Monitor> {
        Monitor::connect_to(SocketAddr::from(([127, 0, 0, 1], port)), timeout, on)
    }

    /// A VICE on another computer, or one that somebody else has started with `-binarymonitor`.
    pub fn connect_to(address: SocketAddr, timeout: Duration, on: impl FnMut(Event) + Send + 'static) -> Result<Monitor> {
        let stream = TcpStream::connect_timeout(&address, timeout).map_err(Error::Lost)?;
        stream.set_nodelay(true).and_then(|()| stream.set_write_timeout(Some(timeout))).map_err(Error::Lost)?;
        let reader = stream.try_clone().map_err(Error::Lost)?;
        let (send, answers) = channel();
        std::thread::spawn(move || listen(reader, send, on));
        Ok(Monitor { stream, timeout, next_id: 1, answers })
    }

    /// Sends a command and gives all messages that answer it.
    fn ask(&mut self, command: u8, body: &[u8]) -> Result<Vec<Message>> {
        self.ask_all(&[(command, body.to_vec())]).map(|mut v| v.remove(0))
    }

    /// Sends several commands at once, which saves the ways there and back.
    fn ask_all(&mut self, commands: &[(u8, Vec<u8>)]) -> Result<Vec<Vec<Message>>> {
        let first = self.next_id;
        self.next_id += commands.len() as u32;
        let all: Vec<u8> = commands.iter().zip(first..).flat_map(|((c, body), id)| request(id, *c, body)).collect();
        self.stream.write_all(&all).map_err(Error::Lost)?;
        let until = Instant::now() + self.timeout;
        let mut problem = None;
        let mut v = Vec::new();
        for ((command, _), id) in commands.iter().zip(first..) {
            let mut answer = Vec::new();
            loop {
                let m = match self.answers.recv_timeout(until.saturating_duration_since(Instant::now())) {
                    Ok(m) => m,
                    Err(RecvTimeoutError::Timeout) => return Err(Error::Silent),
                    Err(RecvTimeoutError::Disconnected) => return Err(Error::Lost(std::io::ErrorKind::UnexpectedEof.into())),
                };
                // Late answers to a question that was given up.
                if m.id != id {
                    continue;
                }
                let failed = m.error != 0;
                if failed {
                    problem = problem.or(Some(Error::Refused { command: *command, error: m.error }));
                }
                // Only this one has several messages; its last has the command's own kind.
                let last = failed || *command != cmd::CHECKPOINT_LIST || m.kind == *command;
                answer.push(m);
                if last {
                    break;
                }
            }
            v.push(answer);
        }
        problem.map_or(Ok(v), Err)
    }

    /// The last message of the answer.
    fn one(&mut self, command: u8, body: &[u8]) -> Result<Vec<u8>> {
        Ok(self.ask(command, body)?.pop().ok_or(Error::Silent)?.body)
    }

    /// Stops the C64, as every command does.
    pub fn ping(&mut self) -> Result<()> {
        self.ask(cmd::PING, &[]).map(|_| ())
    }

    /// Runs this many instructions and stops again; interrupts come in between.
    pub fn advance(&mut self, count: u16) -> Result<()> {
        self.ask(cmd::ADVANCE, &[&[0][..], &count.to_le_bytes()].concat()).map(|_| ())
    }

    /// Numbers, names of the registers.
    pub fn register_names(&mut self) -> Result<Vec<(u8, String)>> {
        let b = self.one(cmd::REGISTERS_AVAILABLE, &[0])?;
        Ok(items(&b).filter_map(|i| Some((*i.first()?, String::from_utf8_lossy(i.get(3..)?).into_owned()))).collect())
    }

    pub fn registers(&mut self) -> Result<Vec<(u8, u16)>> {
        self.one(cmd::REGISTERS_GET, &[0]).map(|b| register_values(&b))
    }

    pub fn set_register(&mut self, number: u8, value: u16) -> Result<()> {
        let v = value.to_le_bytes();
        self.ask(cmd::REGISTERS_SET, &[0, 1, 0, 3, number, v[0], v[1]]).map(|_| ())
    }

    /// Sets checkpoints: first and last address, what they wait for (see [`on`]), and a condition
    /// in VICE's words. Gives their numbers.
    pub fn add_stops(&mut self, stops: &[(u16, u16, u8, Option<String>)]) -> Result<Vec<u32>> {
        let commands: Vec<_> = stops
            .iter()
            .map(|(first, last, what, _)| {
                let (f, l) = (first.to_le_bytes(), last.to_le_bytes());
                (cmd::CHECKPOINT_SET, vec![f[0], f[1], l[0], l[1], 1, 1, *what, 0])
            })
            .collect();
        let mut numbers = Vec::new();
        for a in self.ask_all(&commands)? {
            let b = a.last().and_then(|m| m.body.first_chunk::<4>()).ok_or(Error::Silent)?;
            numbers.push(u32::from_le_bytes(*b));
        }
        let conditions: Vec<_> = stops
            .iter()
            .zip(&numbers)
            .filter_map(|((.., c), n)| {
                let c = c.as_ref()?;
                Some((cmd::CONDITION_SET, [&n.to_le_bytes()[..], &[c.len() as u8], c.as_bytes()].concat()))
            })
            .collect();
        if let Err(e) = self.ask_all(&conditions) {
            let _ = self.remove_stops(&numbers);
            return Err(e);
        }
        Ok(numbers)
    }

    /// Gives a checkpoint another condition and lets the C64 go on, in one way there and back.
    pub fn resume_with_condition(&mut self, number: u32, condition: &str) -> Result<()> {
        let set = [&number.to_le_bytes()[..], &[condition.len() as u8], condition.as_bytes()].concat();
        self.ask_all(&[(cmd::CONDITION_SET, set), (cmd::EXIT, Vec::new())]).map(|_| ())
    }

    pub fn remove_stops(&mut self, numbers: &[u32]) -> Result<()> {
        self.ask_all(&numbers.iter().map(|n| (cmd::CHECKPOINT_DELETE, n.to_le_bytes().to_vec())).collect::<Vec<_>>()).map(|_| ())
    }

    /// The time in clock cycles since the C64 was switched on.
    pub fn clock(&mut self) -> Result<u64> {
        let b = self.one(cmd::CPU_HISTORY, &[0, 1, 0, 0, 0])?;
        // The entry ends with the clock, the length and four bytes of the instruction.
        let at = b.len().checked_sub(13).ok_or_else(|| Error::Vice(cc_lang::t!("VICE has no history of the processor")))?;
        Ok(u64::from_le_bytes(b[at..at + 8].try_into().expect("8 bytes")))
    }

    /// The last `count` instructions the processor carried out, the oldest first. New in VICE 3.10.
    pub fn history(&mut self, count: u32) -> Result<Vec<Executed>> {
        let b = self.one(cmd::CPU_HISTORY, &[&[0][..], &count.to_le_bytes()].concat())?;
        executed(&b).ok_or_else(|| Error::Vice(cc_lang::t!("VICE's history of the processor has a form the IDE doesn't know")))
    }

    /// What VICE shows at the moment, with the border, as colour numbers 0 to 15.
    pub fn screen(&mut self) -> Result<Screen> {
        let b = self.one(cmd::DISPLAY_GET, &[1, 0])?;
        screen(&b)
            .ok_or_else(|| Error::Vice(cc_lang::t!("VICE's picture has a form the IDE doesn't know: {} bytes, beginning {:?}", b.len(), &b[..b.len().min(24)])))
    }

    /// One of VICE's own settings that is a number.
    pub fn setting(&mut self, name: &str) -> Result<i32> {
        let b = self.one(cmd::RESOURCE_GET, &[&[name.len() as u8], name.as_bytes()].concat())?;
        match b[..] {
            [1, 4, a, b, c, d] => Ok(i32::from_le_bytes([a, b, c, d])),
            _ => Err(Error::Vice(cc_lang::t!("VICE's setting {name} is no number"))),
        }
    }

    pub fn set_setting(&mut self, name: &str, value: i32) -> Result<()> {
        self.ask(cmd::RESOURCE_SET, &[&[1, name.len() as u8], name.as_bytes(), &[4], &value.to_le_bytes()].concat()).map(|_| ())
    }

    pub fn resume(&mut self) -> Result<()> {
        self.ask(cmd::EXIT, &[]).map(|_| ())
    }

    pub fn quit(&mut self) -> Result<()> {
        self.ask(cmd::QUIT, &[]).map(|_| ())
    }

    /// For example (3, 10).
    pub fn version(&mut self) -> Result<(u32, u32)> {
        match self.one(cmd::VICE_INFO, &[])?[..] {
            [n, major, minor, ..] if n >= 2 => Ok((major as u32, minor as u32)),
            _ => Err(Error::Vice(cc_lang::t!("VICE didn't tell its version"))),
        }
    }

    /// Reads RAM from `first` to `last`, both included, also under ROMs and chips.
    pub fn read_ram(&mut self, first: u16, last: u16) -> Result<Vec<u8>> {
        self.read(bank::RAM, first, last)
    }

    /// Reads as the processor does, so that a chip computes what it answers: VICE's reads without side effects
    /// give 0 for the SID's voice 3 (`$D41B`, `$D41C`). Careful: other chips notice it, a CIA forgets its interrupts.
    pub fn read_as_processor(&mut self, bank: u16, first: u16, last: u16) -> Result<Vec<u8>> {
        let body = [&[1], &first.to_le_bytes()[..], &last.to_le_bytes(), &[0], &bank.to_le_bytes()].concat();
        let b = self.one(cmd::MEM_GET, &body)?;
        b.get(2..).map(<[u8]>::to_vec).ok_or_else(|| Error::Vice(cc_lang::t!("VICE sent no memory")))
    }

    /// Reads without side effects: chips don't notice it.
    pub fn read(&mut self, bank: u16, first: u16, last: u16) -> Result<Vec<u8>> {
        // The length of an answer has only 16 bits.
        if first == 0 && last == u16::MAX {
            let mut v = self.read(bank, 0, 0x7FFF)?;
            v.extend(self.read(bank, 0x8000, last)?);
            return Ok(v);
        }
        let body = [&[0], &first.to_le_bytes()[..], &last.to_le_bytes(), &[0], &bank.to_le_bytes()].concat();
        let b = self.one(cmd::MEM_GET, &body)?;
        b.get(2..).map(<[u8]>::to_vec).ok_or_else(|| Error::Vice(cc_lang::t!("VICE sent no memory")))
    }

    /// Writes as the processor would: a chip notices it.
    pub fn write(&mut self, bank: u16, first: u16, data: &[u8]) -> Result<()> {
        if data.is_empty() {
            return Ok(());
        }
        let last = first.saturating_add((data.len() - 1) as u16);
        let body = [&[1], &first.to_le_bytes()[..], &last.to_le_bytes(), &[0], &bank.to_le_bytes(), data].concat();
        self.ask(cmd::MEM_SET, &body).map(|_| ())
    }

    /// Types on the C64's keyboard, in its own character set: `b"BOB\r"` types `bob` and RETURN.
    pub fn type_keys(&mut self, petscii: &[u8]) -> Result<()> {
        let len = u8::try_from(petscii.len()).map_err(|_| Error::Vice(cc_lang::t!("too much to type at once")))?;
        self.ask(cmd::KEYBOARD_FEED, &[&[len], petscii].concat()).map(|_| ())
    }

    /// Resets the C64, then loads and starts a program or the first one of a disk. The C64 runs
    /// after this command. A `resume` would stop it once more and let it go again.
    pub fn autostart(&mut self, file: &Path) -> Result<()> {
        let name = file.display().to_string().into_bytes();
        let len = u8::try_from(name.len()).map_err(|_| Error::Vice(cc_lang::t!("VICE can't start {}: the path is too long", file.display())))?;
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

    /// As VICE 3.10 sends them (`monitor_binary.c`).
    #[test]
    fn history_and_picture() {
        let mut b = 2u32.to_le_bytes().to_vec();
        for (pc, cycle) in [(0x1000u16, 100u64), (0x1002, 102)] {
            let mut e = 2u16.to_le_bytes().to_vec();
            e.extend([3, 3, pc as u8, (pc >> 8) as u8, 3, 0, 0x42, 0]);
            e.extend(cycle.to_le_bytes());
            e.extend([4, 0xA9, 0x42, 0x60, 0xFF]);
            b.push(e.len() as u8);
            b.extend(e);
        }
        let h = executed(&b).unwrap();
        assert_eq!(h[1], Executed { registers: vec![(3, 0x1002), (0, 0x42)], cycle: 102, bytes: [0xA9, 0x42, 0x60] });
        assert_eq!(executed(&b[..b.len() - 1]), None);

        let mut p = 13u32.to_le_bytes().to_vec();
        // A small frame, as NTSC's: the inner part's top as VICE says it.
        for w in [4u16, 2, 1, 1, 2, 2] {
            p.extend(w.to_le_bytes());
        }
        p.push(8);
        p.extend(8u32.to_le_bytes());
        p.extend([0, 1, 2, 3, 4, 5, 6, 7]);
        let s = screen(&p).unwrap();
        assert_eq!((s.width, s.height, s.inner, s.dots[5]), (4, 2, (1, 1, 2, 2), 5));
        // As VICE 3.10 really sends it: 4 bytes short.
        let s = screen(&p[..p.len() - 4]).unwrap();
        assert_eq!(s.dots, [0, 1, 2, 3, 3, 3, 3, 3]);
        assert_eq!(screen(&p[..p.len() - 5]), None);
        // PAL's frame of 312 lines: VICE says 51, the bitmap begins in 50.
        let mut p = 13u32.to_le_bytes().to_vec();
        for w in [1u16, 312, 0, 51, 1, 200] {
            p.extend(w.to_le_bytes());
        }
        p.push(8);
        p.extend(312u32.to_le_bytes());
        p.extend([0; 312]);
        assert_eq!(screen(&p).unwrap().inner, (0, 50, 1, 200));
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
            s.write_all(&answer(cmd::CHECKPOINT_INFO, 0, EVENT, &[9, 0, 0, 0, 1, 0, 8])).unwrap();
            s.write_all(&answer(cmd::REGISTERS_GET, 0, EVENT, &[2, 0, 3, 3, 0x0D, 8, 3, 0, 7, 0])).unwrap();
            s.write_all(&answer(cmd::STOPPED, 0, EVENT, &[0x0D, 8])).unwrap();
            s.write_all(&answer(cmd::VICE_INFO, 0, 1, &[4, 3, 10, 0, 0])).unwrap();
            s.read_exact(&mut b).unwrap();
            s.write_all(&answer(cmd::EXIT, 0x8F, 2, &[])).unwrap();
        });
        let (send, events) = channel();
        let mut m = Monitor::connect_with(port, Duration::from_secs(5), move |e| _ = send.send(e)).unwrap();
        assert_eq!(m.version().unwrap(), (3, 10));
        assert!(matches!(m.resume(), Err(Error::Refused { command: cmd::EXIT, error: 0x8F })));
        assert!(matches!(m.resume(), Err(Error::Lost(_))));
        server.join().unwrap();
        let Event::Stopped { pc, registers, hits } = events.recv().unwrap() else { panic!() };
        assert_eq!((pc, registers, hits), (0x080D, vec![(3, 0x080D), (0, 7)], vec![9]));
        assert!(matches!(events.recv().unwrap(), Event::Lost));
    }
}
