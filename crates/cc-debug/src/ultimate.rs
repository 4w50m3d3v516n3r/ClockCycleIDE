//! An Ultimate 64 or a 1541 Ultimate over the network, through its REST API (firmware 3.11 and later;
//! the password since 3.12). It can load and start a program, pause the C64 and let it go on, and read
//! and write its memory. It has no breakpoints, no single steps and no registers: "run, look, patch".
//!
//! The routes, from the firmware's documentation (`api/api_calls`): `PUT /v1/machine:pause` and
//! `:resume`, `GET /v1/machine:readmem?address=<hex>&length=<decimal>`, `POST /v1/machine:writemem?address=<hex>`
//! with the bytes as the body, `POST /v1/runners:run_prg` with the program as the body. The password goes in
//! the header `X-Password`.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::Path;
use std::time::Duration;

use crate::target::{Abilities, Bank, Error, Event, Register, Registers, Result, Stop, Target};

const TIMEOUT: Duration = Duration::from_secs(5);
/// Bytes in one request. The documentation gives no limit for reading; this one is safe.
const PIECE: usize = 4096;

pub struct Ultimate {
    /// `host` or `host:port`.
    address: String,
    password: Option<String>,
    send: Box<dyn Fn(Event) + Send>,
    /// All 64 KB as the bus sees them, since the last pause.
    memory: Option<Vec<u8>>,
}

impl Ultimate {
    /// Asks the device who it is. `send` gets the events.
    pub fn connect(address: &str, password: Option<&str>, send: impl Fn(Event) + Send + 'static) -> Result<Ultimate> {
        let u = Ultimate {
            address: address.trim().to_string(),
            password: password.filter(|p| !p.is_empty()).map(str::to_string),
            send: Box::new(send),
            memory: None,
        };
        let answer = u.ask("GET", "/v1/version", &[])?;
        if !String::from_utf8_lossy(&answer).contains("\"version\"") {
            return Err(Error::Target(cc_lang::t!("{} doesn't answer like an Ultimate with firmware 3.11 or newer", u.address)));
        }
        Ok(u)
    }

    /// One request; gives the body of the answer.
    fn ask(&self, method: &str, path: &str, body: &[u8]) -> Result<Vec<u8>> {
        let lost = |e: std::io::Error| Error::Target(cc_lang::t!("the Ultimate at {} doesn't answer: {e}", self.address));
        let host = if self.address.contains(':') { self.address.clone() } else { format!("{}:80", self.address) };
        let at = host.to_socket_addrs().map_err(lost)?.next().ok_or_else(|| Error::Target(cc_lang::t!("there is no {}", self.address)))?;
        let mut s = TcpStream::connect_timeout(&at, TIMEOUT).map_err(lost)?;
        s.set_read_timeout(Some(TIMEOUT)).and_then(|()| s.set_write_timeout(Some(TIMEOUT))).map_err(lost)?;
        let mut head = format!("{method} {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\nContent-Length: {}\r\n", body.len());
        if !body.is_empty() {
            head.push_str("Content-Type: application/octet-stream\r\n");
        }
        if let Some(p) = &self.password {
            head.push_str(&format!("X-Password: {p}\r\n"));
        }
        head.push_str("\r\n");
        s.write_all(&[head.as_bytes(), body].concat()).map_err(lost)?;
        let mut r = BufReader::new(s);
        let mut line = String::new();
        r.read_line(&mut line).map_err(lost)?;
        let status: u16 = line.split(' ').nth(1).and_then(|c| c.parse().ok()).unwrap_or(0);
        let mut length = None;
        loop {
            line.clear();
            r.read_line(&mut line).map_err(lost)?;
            let l = line.trim_end();
            if l.is_empty() {
                break;
            }
            if let Some((k, v)) = l.split_once(':')
                && k.eq_ignore_ascii_case("content-length")
            {
                length = v.trim().parse::<usize>().ok();
            }
        }
        let mut answer = Vec::new();
        match length {
            Some(n) => {
                answer.resize(n, 0);
                r.read_exact(&mut answer).map_err(lost)?;
            }
            None => _ = r.read_to_end(&mut answer).map_err(lost)?,
        }
        match status {
            200..=299 => Ok(answer),
            403 => Err(Error::Target(cc_lang::t!("the Ultimate wants another password (its network password)"))),
            _ => Err(Error::Target(cc_lang::t!("the Ultimate refused {path}: {status} {}", String::from_utf8_lossy(&answer).trim()))),
        }
    }

    fn all(&mut self) -> Result<&[u8]> {
        if self.memory.is_none() {
            let mut m = Vec::with_capacity(0x1_0000);
            while m.len() < 0x1_0000 {
                let piece = self.ask("GET", &format!("/v1/machine:readmem?address={:04X}&length={PIECE}", m.len()), &[])?;
                if piece.is_empty() {
                    return Err(Error::Target(cc_lang::t!("the Ultimate sent no memory")));
                }
                m.extend(piece.into_iter().take(PIECE));
            }
            self.memory = Some(m);
        }
        Ok(self.memory.as_deref().expect("just read"))
    }

    fn cannot<T>(&self, what: &str) -> Result<T> {
        Err(Error::Wrong(cc_lang::t!("an Ultimate can't {what}: only run, look and change memory")))
    }
}

impl Target for Ultimate {
    fn halt(&mut self) -> Result<()> {
        self.ask("PUT", "/v1/machine:pause", &[])?;
        self.memory = None;
        // It doesn't say where the processor is.
        (self.send)(Event::Stopped { registers: Registers::default(), hits: vec![] });
        Ok(())
    }

    fn resume(&mut self) -> Result<()> {
        self.memory = None;
        self.ask("PUT", "/v1/machine:resume", &[]).map(|_| ())
    }

    fn advance(&mut self) -> Result<()> {
        self.cannot(&cc_lang::t!("go one instruction further"))
    }

    fn set_register(&mut self, _: Register, _: u16) -> Result<()> {
        self.cannot(&cc_lang::t!("change registers"))
    }

    /// What the bus sees: the banks are those that the program has switched in.
    fn read(&mut self, _: Bank, first: u16, last: u16) -> Result<Vec<u8>> {
        Ok(self.all()?[first as usize..=last as usize].to_vec())
    }

    fn write(&mut self, _: Bank, first: u16, data: &[u8]) -> Result<()> {
        self.memory = None;
        for (i, piece) in data.chunks(PIECE).enumerate() {
            let at = first as usize + i * PIECE;
            self.ask("POST", &format!("/v1/machine:writemem?address={at:04X}"), piece)?;
        }
        Ok(())
    }

    fn add_stops(&mut self, stops: &[Stop]) -> Result<Vec<u32>> {
        if stops.is_empty() { Ok(vec![]) } else { self.cannot(&cc_lang::t!("stop at breakpoints")) }
    }

    fn remove_stops(&mut self, _: &[u32]) -> Result<()> {
        Ok(())
    }

    fn launch(&mut self, file: &Path) -> Result<()> {
        if !file.extension().is_some_and(|e| e.eq_ignore_ascii_case("prg")) {
            return self.cannot(&cc_lang::t!("start disks from the IDE yet"));
        }
        let prg = std::fs::read(file).map_err(|e| Error::Target(format!("{}: {e}", file.display())))?;
        self.memory = None;
        self.ask("POST", "/v1/runners:run_prg", &prg).map(|_| ())
    }

    fn release(&mut self) -> Result<()> {
        self.resume()
    }

    fn abilities(&self) -> Abilities {
        Abilities { breakpoints: false, steps: false, registers: false, banks: false, history: false, screen: false }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    /// A pretend Ultimate: answers as the documentation says, and notes the requests.
    fn device(password: &'static str) -> (String, Arc<Mutex<Vec<String>>>) {
        let l = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let address = l.local_addr().unwrap().to_string();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = seen.clone();
        std::thread::spawn(move || {
            let mut ram: Vec<u8> = (0..0x1_0000).map(|a| (a % 251) as u8).collect();
            for s in l.incoming() {
                let mut r = BufReader::new(s.unwrap());
                let mut first = String::new();
                r.read_line(&mut first).unwrap();
                let (mut length, mut pass) = (0, String::new());
                loop {
                    let mut l = String::new();
                    r.read_line(&mut l).unwrap();
                    if l.trim().is_empty() {
                        break;
                    }
                    let (k, v) = l.split_once(':').unwrap();
                    match k.to_ascii_lowercase().as_str() {
                        "content-length" => length = v.trim().parse().unwrap(),
                        "x-password" => pass = v.trim().into(),
                        _ => {}
                    }
                }
                let mut body = vec![0; length];
                r.read_exact(&mut body).unwrap();
                let path = first.split(' ').nth(1).unwrap().to_string();
                log.lock().unwrap().push(format!("{} {path} {}", first.split(' ').next().unwrap(), body.len()));
                let query = |k: &str| path.split(['?', '&']).find_map(|p| p.strip_prefix(&format!("{k}="))).map(str::to_string);
                let (status, answer): (u16, Vec<u8>) = if pass != password {
                    (403, b"{\"errors\":[\"forbidden\"]}".to_vec())
                } else if path.starts_with("/v1/version") {
                    (200, b"{\"version\": \"0.1\", \"errors\": []}".to_vec())
                } else if path.starts_with("/v1/machine:readmem") {
                    let at = usize::from_str_radix(&query("address").unwrap(), 16).unwrap();
                    let n: usize = query("length").unwrap().parse().unwrap();
                    (200, ram[at..(at + n).min(0x1_0000)].to_vec())
                } else if path.starts_with("/v1/machine:writemem") {
                    let at = usize::from_str_radix(&query("address").unwrap(), 16).unwrap();
                    ram[at..at + body.len()].copy_from_slice(&body);
                    (200, b"{\"errors\": []}".to_vec())
                } else {
                    (200, b"{\"errors\": []}".to_vec())
                };
                let mut s = r.into_inner();
                let _ = s.write_all(format!("HTTP/1.1 {status} X\r\nContent-Length: {}\r\n\r\n", answer.len()).as_bytes());
                let _ = s.write_all(&answer);
            }
        });
        (address, seen)
    }

    #[test]
    fn run_look_patch() {
        let (address, seen) = device("secret");
        assert!(Ultimate::connect(&address, None, |_| {}).err().unwrap().to_string().contains("password"));
        let stops = Arc::new(Mutex::new(0));
        let s = stops.clone();
        let mut u = Ultimate::connect(&address, Some("secret"), move |e| *s.lock().unwrap() += matches!(e, Event::Stopped { .. }) as u32).unwrap();
        u.halt().unwrap();
        assert_eq!(*stops.lock().unwrap(), 1);
        assert_eq!(u.read(Bank::Cpu, 0xFFFE, 0xFFFF).unwrap(), [0xFFFE % 251, 0xFFFF % 251].map(|n| n as u8));
        u.write(Bank::Ram, 0xD020, &[5, 6]).unwrap();
        assert_eq!(u.read(Bank::Ram, 0xD020, 0xD021).unwrap(), [5, 6]);
        assert!(u.add_stops(&[Stop::at(0x1000, crate::When::Always)]).is_err() && u.advance().is_err());
        let prg = std::env::temp_dir().join(format!("cc-ultimate-{}.prg", std::process::id()));
        std::fs::write(&prg, [0x01, 0x08, 0x60]).unwrap();
        u.launch(&prg).unwrap();
        std::fs::remove_file(&prg).unwrap();
        u.release().unwrap();
        let seen = seen.lock().unwrap();
        assert!(seen.contains(&"PUT /v1/machine:pause 0".to_string()), "{seen:?}");
        assert!(seen.contains(&"POST /v1/machine:writemem?address=D020 2".to_string()), "{seen:?}");
        assert!(seen.contains(&"POST /v1/runners:run_prg 3".to_string()), "{seen:?}");
        assert_eq!(seen.iter().filter(|l| l.contains("readmem")).count(), 32, "64 KB in pieces, and again after the change");
        assert_eq!(seen.last().unwrap(), "PUT /v1/machine:resume 0");
    }
}
