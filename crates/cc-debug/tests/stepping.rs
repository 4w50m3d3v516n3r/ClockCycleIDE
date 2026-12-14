//! The debugger with a small program on a small processor, so that it can be tested everywhere.

use std::path::Path;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use cc_debug::{Bank, Breakpoint, Event, Hits, Kind, Notice, Program, Reason, Register, Registers, Result, Session, Step, Stop, Stopped, Target, When};
use cc_dwarf::{Range, Scope, ScopeKind};

/// Knows just the instructions that are in the program below, and no interrupts.
struct Fake {
    memory: Vec<u8>,
    r: Registers,
    stops: Vec<(u32, Stop)>,
    next: u32,
    send: Box<dyn Fn(Event) + Send>,
    running: bool,
}

impl Fake {
    fn word(&self, a: u16) -> u16 {
        u16::from_le_bytes([self.memory[a as usize], self.memory[a as usize + 1]])
    }

    fn one(&mut self) {
        let (pc, sp) = (self.r.pc, 0x100 | self.r.sp as usize);
        let next = |n: u16| pc + n;
        self.r.pc = match self.memory[pc as usize] {
            0x20 => {
                let back = (pc + 2).to_le_bytes();
                (self.memory[sp - 1], self.memory[sp]) = (back[0], back[1]);
                self.r.sp -= 2;
                self.word(pc + 1)
            }
            0x60 => {
                self.r.sp += 2;
                self.word(sp as u16 + 1) + 1
            }
            0x4C => self.word(pc + 1),
            0xA2 => {
                self.r.x = self.memory[pc as usize + 1];
                next(2)
            }
            0xE8 => {
                self.r.x += 1;
                next(1)
            }
            0xE0 => {
                self.r.flags = (self.r.x == self.memory[pc as usize + 1]) as u8;
                next(2)
            }
            0xD0 if self.r.flags == 0 => next(2).wrapping_add_signed(self.memory[pc as usize + 1] as i8 as i16),
            0xD0 => next(2),
            0x8E => {
                let a = self.word(pc + 1) as usize;
                self.memory[a] = self.r.x;
                next(3)
            }
            x => panic!("the processor doesn't know ${x:02X} at ${pc:04X}"),
        };
    }

    fn report(&mut self, hits: Vec<u32>) {
        self.running = false;
        (self.send)(Event::Stopped { registers: self.r, hits });
    }
}

impl Target for Fake {
    fn halt(&mut self) -> Result<()> {
        if self.running {
            self.report(vec![]);
        }
        Ok(())
    }

    fn resume(&mut self) -> Result<()> {
        self.running = true;
        // So many without a stop: it runs until somebody halts it.
        for _ in 0..5000 {
            self.one();
            let here = |s: &Stop| {
                s.first <= self.r.pc
                    && self.r.pc <= s.last
                    && match &s.when {
                        When::Always => true,
                        When::Stack(sp) => *sp == self.r.sp,
                        x => panic!("{x:?}"),
                    }
            };
            let hits: Vec<u32> = self.stops.iter().filter(|(_, s)| here(s)).map(|(n, _)| *n).collect();
            if !hits.is_empty() {
                self.report(hits);
                break;
            }
        }
        Ok(())
    }

    fn advance(&mut self) -> Result<()> {
        self.one();
        self.report(vec![]);
        Ok(())
    }

    fn set_register(&mut self, r: Register, value: u16) -> Result<()> {
        match r {
            Register::X => self.r.x = value as u8,
            _ => panic!(),
        }
        Ok(())
    }

    fn read(&mut self, _: Bank, first: u16, last: u16) -> Result<Vec<u8>> {
        Ok(self.memory[first as usize..=last as usize].to_vec())
    }

    fn write(&mut self, _: Bank, first: u16, data: &[u8]) -> Result<()> {
        self.memory[first as usize..first as usize + data.len()].copy_from_slice(data);
        Ok(())
    }

    fn add_stops(&mut self, stops: &[Stop]) -> Result<Vec<u32>> {
        Ok(stops
            .iter()
            .map(|s| {
                self.next += 1;
                self.stops.push((self.next, s.clone()));
                self.next
            })
            .collect())
    }

    fn remove_stops(&mut self, numbers: &[u32]) -> Result<()> {
        let before = self.stops.len();
        self.stops.retain(|(n, _)| !numbers.contains(n));
        assert_eq!(before - self.stops.len(), numbers.len(), "a stop that isn't there");
        Ok(())
    }

    fn launch(&mut self, _: &Path) -> Result<()> {
        self.memory[0x1000..0x1000 + CODE.len()].copy_from_slice(CODE);
        // A JSR that leads to the beginning.
        self.memory[0x0F00..0x0F03].copy_from_slice(&[0x4C, 0x00, 0x10]);
        (self.r.pc, self.r.sp) = (0x0F00, 0xF6);
        self.resume()
    }

    fn release(&mut self) -> Result<()> {
        self.stops.clear();
        Ok(())
    }
}

#[rustfmt::skip]
const CODE: &[u8] = &[
    // 1000 _start
    0x20, 0x10, 0x10, // JSR main
    0x4C, 0x03, 0x10, // __after_main
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    // 1010 main, not ours
    0x20, 0x20, 0x10, // JSR start
    0x60,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    // 1020 start
    0xA2, 0x00,       // line 10
    0xE8,             // line 11
    0x20, 0x40, 0x10, // line 12: JSR helper
    0x20, 0x50, 0x10, // line 13: JSR library
    0xE0, 0x05,       // line 14
    0xD0, 0xF5,
    0x4C, 0x40, 0x10, // line 15: helper as the last thing
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    // 1040 helper
    0x8E, 0x00, 0x04, // line 20
    0x60,             // line 21
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    // 1050 library, not ours
    0xE0, 0x05, 0x60,
];

fn start() -> (Session, Receiver<Notice>) {
    let r = |low, high| Range { low, high };
    let f = |name: &str, low, high| Scope::new(name, ScopeKind::Function, None, vec![r(low, high)]);
    let program = Program::for_tests(
        (0x1000, CODE.to_vec()),
        &["/project/src/main.rs", "/sdk/lib.rs"],
        &[
            (r(0x1010, 0x1014), 1, 5),
            (r(0x1020, 0x1022), 0, 10),
            (r(0x1022, 0x1023), 0, 11),
            (r(0x1023, 0x1026), 0, 12),
            (r(0x1026, 0x1029), 0, 13),
            (r(0x1029, 0x102D), 0, 14),
            (r(0x102D, 0x1030), 0, 15),
            (r(0x1040, 0x1043), 0, 20),
            (r(0x1043, 0x1044), 0, 21),
            (r(0x1050, 0x1053), 1, 30),
        ],
        vec![
            f("_start", 0x1000, 0x1003),
            f("__after_main", 0x1003, 0x1006),
            f("main", 0x1010, 0x1014),
            f("game::start", 0x1020, 0x1030),
            f("game::helper", 0x1040, 0x1044),
            f("library", 0x1050, 0x1053),
        ],
    );
    let (send, notices) = channel();
    let fake = |send| Ok(Fake { memory: vec![0; 0x1_0000], r: Registers::default(), stops: vec![], next: 0, send, running: false });
    (Session::start(program, fake, move |n| _ = send.send(n)).unwrap(), notices)
}

fn stop(n: &Receiver<Notice>) -> Stopped {
    loop {
        match n.recv_timeout(Duration::from_secs(5)).expect("a stop") {
            Notice::Stopped(s) => return s,
            Notice::Ended { text } => panic!("{text}"),
            _ => {}
        }
    }
}

fn ended(n: &Receiver<Notice>) -> String {
    loop {
        match n.recv_timeout(Duration::from_secs(5)).expect("the end") {
            Notice::Ended { text } => return text,
            Notice::Stopped(s) => panic!("{s:?}"),
            _ => {}
        }
    }
}

fn at_line(line: u32) -> Kind {
    Kind::Line { file: "/project/src/main.rs".into(), line }
}

fn set(s: &Session, kind: Kind, condition: &str, hits: Hits) -> Vec<cc_debug::Bound> {
    let b = Breakpoint { id: 7, kind, enabled: true, condition: condition.into(), hits };
    s.call(|c| c.set_breakpoints(vec![b])).unwrap()
}

#[test]
fn line_by_line() {
    let (s, n) = start();
    let step = |how: Step| {
        s.call(move |c| c.step(how, false)).unwrap();
        let s = stop(&n);
        assert_eq!(s.reason, Reason::Step);
        s.frames[0].line
    };
    s.call(|c| c.launch(Path::new("x"), true)).unwrap();
    let first = stop(&n);
    let names: Vec<_> = first.frames.iter().map(|f| (&f.name[..], f.line, f.ours)).collect();
    assert_eq!(names, [("game::start", 10, true), ("main", 5, false)]);

    assert_eq!([step(Step::Over), step(Step::Over)], [11, 12]);
    assert_eq!([step(Step::Into), step(Step::Out)], [20, 13]);
    // Nothing of the person's is in the library.
    assert_eq!([step(Step::Into), step(Step::Over), step(Step::Over), step(Step::Over)], [14, 11, 12, 13]);
    // With the library's source.
    s.call(|c| {
        c.options(false, false);
        Ok(())
    })
    .unwrap();
    assert_eq!([step(Step::Into), step(Step::Out)], [30, 14]);
    s.call(|c| {
        c.options(true, false);
        Ok(())
    })
    .unwrap();

    // The last line jumps to `helper`, which returns to `main`: that is the end of the program.
    s.call(|c| c.run_to(&at_line(15))).unwrap();
    assert_eq!(stop(&n).frames[0].line, 15);
    s.call(|c| c.step(Step::Over, false)).unwrap();
    assert_eq!(ended(&n), "The program has ended.");
    assert!(s.call(|c| c.resume()).is_err());
}

#[test]
fn into_the_function_at_the_end() {
    let (s, n) = start();
    set(&s, at_line(15), "", Hits::Always);
    s.call(|c| c.launch(Path::new("x"), false)).unwrap();
    assert_eq!(stop(&n).frames[0].line, 15);
    s.call(|c| c.step(Step::Into, false)).unwrap();
    assert_eq!(stop(&n).frames[0].line, 20);
}

#[test]
fn breakpoints() {
    let (s, n) = start();
    let b = set(&s, at_line(9), "", Hits::Every { n: 2 });
    assert_eq!((b[0].line, &b[0].addresses[..]), (Some(10), &[0x1020][..]));
    // Every second time, and only then.
    set(&s, at_line(20), "", Hits::Every { n: 2 });
    s.call(|c| c.launch(Path::new("x"), false)).unwrap();
    assert_eq!(stop(&n).registers.x, 2);
    s.call(|c| c.resume()).unwrap();
    let x = stop(&n);
    assert_eq!((x.registers.x, &x.breakpoints[..], x.reason), (4, &[7][..], Reason::Breakpoint));

    // A condition that only we can decide, then one that makes no sense.
    s.call(|c| c.launch(Path::new("x"), false)).unwrap();
    set(&s, at_line(13), "[$0400] * 2 == 6 && X > 1", Hits::Always);
    let mut last = stop(&n);
    while last.breakpoints.is_empty() || last.frames[0].line != 13 {
        s.call(|c| c.resume()).unwrap();
        last = stop(&n);
    }
    assert_eq!(last.registers.x, 3);
    set(&s, at_line(13), "lives == 0", Hits::Always);
    s.call(|c| c.resume()).unwrap();
    assert!(stop(&n).text.contains("there is no lives here"));
}

#[test]
fn looking_around() {
    let (s, n) = start();
    set(&s, at_line(21), "", Hits::Always);
    s.call(|c| c.launch(Path::new("x"), false)).unwrap();
    let here = stop(&n);
    let names: Vec<_> = here.frames.iter().map(|f| (&f.name[..], f.line, f.guess)).collect();
    assert_eq!(names, [("game::helper", 21, false), ("game::start", 12, false), ("main", 5, false)]);
    let code = s.call(|c| c.disassembly(0x1040, 2, 4)).unwrap();
    let code: Vec<_> = code.iter().map(|l| (l.address, &l.text[..], l.line)).collect();
    assert_eq!(code[2..], [(0x1040, "STX $0400", 20), (0x1043, "RTS", 21)]);
    assert_eq!(s.call(|c| c.evaluate("X + 1", 0)).unwrap().value, "2 ($02)");
    s.call(|c| c.set_register(Register::X, 9)).unwrap();
    assert!(s.call(|c| c.set_register(Register::X, 300)).is_err());
    assert_eq!(s.call(|c| c.evaluate("X", 0)).unwrap().value, "9 ($09)");
    assert_eq!(s.call(|c| c.address_of("helper", 0)).unwrap(), 0x1040);
    s.call(|c| c.write(Bank::Ram, 0x0400, &[1, 2])).unwrap();
    assert_eq!(s.call(|c| c.read(Bank::Ram, 0x0400, 2)).unwrap(), [1, 2]);
}

/// The end of the program is an endless loop here, so it runs until somebody stops it.
/// Nothing is there yet to be stopped: it stops as soon as the program begins.
#[test]
fn pause_while_it_is_loaded() {
    let (s, n) = start();
    s.call(|c| c.launch(Path::new("x"), true)).unwrap();
    let first = stop(&n);
    let (s, n) = start();
    s.call(|c| {
        c.launch(Path::new("x"), false)?;
        c.pause()
    })
    .unwrap();
    let early = stop(&n);
    assert_eq!((early.registers.pc, early.reason), (first.registers.pc, first.reason));
    assert!(n.try_recv().is_err());
}

#[test]
fn pause() {
    let (s, n) = start();
    set(&s, at_line(15), "", Hits::Always);
    s.call(|c| c.launch(Path::new("x"), false)).unwrap();
    stop(&n);
    // JMP to itself instead of the last line.
    s.call(|c| c.write(Bank::Ram, 0x102D, &[0x4C, 0x2D, 0x10])).unwrap();
    s.call(|c| c.set_breakpoints(vec![])).unwrap();
    s.call(|c| c.resume()).unwrap();
    assert!(s.call(|c| c.step(Step::Over, false)).is_err());
    assert!(s.call(|c| c.evaluate("X", 0)).is_err());
    s.call(|c| c.pause()).unwrap();
    assert_eq!(stop(&n).reason, Reason::Pause);
    assert!(n.try_recv().is_err());
}
