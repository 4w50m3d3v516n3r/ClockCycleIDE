//! VICE as a target, through its binary monitor.

use std::net::SocketAddr;
use std::path::Path;
use std::time::Duration;

use cc_vice::monitor::{self, Monitor, bank, on};

use crate::target::{Access, Bank, Done, Error, Event, Register, Registers, Result, Screen, Stop, Target, When};

impl From<cc_vice::Error> for Error {
    fn from(e: cc_vice::Error) -> Error {
        Error::Target(e.to_string())
    }
}

/// VICE's numbers for what we need. They have been the same for years; `connect` checks them.
const NUMBERS: [(u8, &str); 8] = [(3, "PC"), (0, "A"), (1, "X"), (2, "Y"), (4, "SP"), (5, "FL"), (53, "LIN"), (54, "CYC")];

/// What VICE does when the processor meets an instruction that stops it for good.
const JAM: &str = "JAMAction";
const JAM_STOPS: i32 = 2;

pub struct Vice {
    monitor: Monitor,
    jam: i32,
}

impl Vice {
    /// `send` gets the events.
    pub fn connect(vice: &cc_vice::Vice, send: impl Fn(Event) + Send + 'static) -> Result<Vice> {
        Vice::begin(vice.monitor_with(events(send))?)
    }

    /// A VICE that the IDE hasn't started: on another computer (VICEBOOT), or with `-binarymonitor`.
    pub fn connect_to(address: SocketAddr, send: impl Fn(Event) + Send + 'static) -> Result<Vice> {
        Vice::begin(Monitor::connect_to(address, Duration::from_secs(5), events(send))?)
    }

    fn begin(mut monitor: Monitor) -> Result<Vice> {
        let names = monitor.register_names()?;
        if NUMBERS.iter().any(|(n, name)| !names.iter().any(|(m, x)| m == n && x == name)) {
            return Err(Error::Target(cc_lang::t!("this VICE has other registers than the debugger knows")));
        }
        monitor.clear_stops()?;
        let jam = monitor.setting(JAM)?;
        monitor.set_setting(JAM, JAM_STOPS)?;
        Ok(Vice { monitor, jam })
    }
}

fn events(send: impl Fn(Event) + Send + 'static) -> impl FnMut(monitor::Event) + Send + 'static {
    move |e| match e {
        monitor::Event::Stopped { pc, registers, hits } => send(Event::Stopped { registers: values(pc, &registers), hits }),
        monitor::Event::Resumed => {}
        monitor::Event::Lost => send(Event::Lost),
    }
}

fn values(pc: u16, all: &[(u8, u16)]) -> Registers {
    let get = |name: &str| {
        let n = NUMBERS.iter().find(|(_, x)| *x == name).expect("one of them").0;
        all.iter().find(|(m, _)| *m == n).map_or(0, |(_, v)| *v)
    };
    Registers { pc, a: get("A") as u8, x: get("X") as u8, y: get("Y") as u8, sp: get("SP") as u8, flags: get("FL") as u8, line: get("LIN"), cycle: get("CYC") }
}

fn bank_number(b: Bank) -> u16 {
    match b {
        Bank::Cpu => bank::CPU,
        Bank::Ram => bank::RAM,
        Bank::Rom => bank::ROM,
        Bank::Io => bank::IO,
    }
}

impl Target for Vice {
    fn halt(&mut self) -> Result<()> {
        Ok(self.monitor.ping()?)
    }

    fn resume(&mut self) -> Result<()> {
        Ok(self.monitor.resume()?)
    }

    fn advance(&mut self) -> Result<()> {
        Ok(self.monitor.advance(1)?)
    }

    fn set_register(&mut self, r: Register, value: u16) -> Result<()> {
        let n = match r {
            Register::Pc => 3,
            Register::A => 0,
            Register::X => 1,
            Register::Y => 2,
            Register::Sp => 4,
            Register::Flags => 5,
        };
        Ok(self.monitor.set_register(n, value)?)
    }

    fn read(&mut self, bank: Bank, first: u16, last: u16) -> Result<Vec<u8>> {
        Ok(self.monitor.read(bank_number(bank), first, last)?)
    }

    fn write(&mut self, bank: Bank, first: u16, data: &[u8]) -> Result<()> {
        Ok(self.monitor.write(bank_number(bank), first, data)?)
    }

    fn add_stops(&mut self, stops: &[Stop]) -> Result<Vec<u32>> {
        let stops: Vec<_> = stops
            .iter()
            .map(|s| {
                let what = match s.access {
                    Access::Execute => on::EXECUTE,
                    Access::Read => on::READ,
                    Access::Write => on::WRITE,
                    Access::Both => on::READ | on::WRITE,
                };
                // VICE reads conditions without parentheses wrongly.
                let when = match &s.when {
                    When::Always => None,
                    When::Stack(sp) => Some(format!("(SP == ${sp:02x})")),
                    When::Line(l) => Some(format!("(RL == ${l:x})")),
                    When::OtherLine(l) => Some(format!("(RL != ${l:x})")),
                    When::Text(t) => Some(t.clone()),
                };
                (s.first, s.last, what, when)
            })
            .collect();
        Ok(self.monitor.add_stops(&stops)?)
    }

    fn remove_stops(&mut self, numbers: &[u32]) -> Result<()> {
        Ok(self.monitor.remove_stops(numbers)?)
    }

    fn launch(&mut self, file: &Path) -> Result<()> {
        Ok(self.monitor.autostart(file)?)
    }

    fn history(&mut self, count: u32) -> Result<Vec<Done>> {
        let all = self.monitor.history(count)?;
        Ok(all
            .into_iter()
            .map(|e| {
                let pc = e.registers.iter().find(|(n, _)| *n == 3).map_or(0, |(_, v)| *v);
                // VICE keeps no line of the picture in its history.
                let registers = Registers { line: 0, cycle: 0, ..values(pc, &e.registers) };
                Done { registers, cycle: e.cycle, bytes: e.bytes }
            })
            .collect())
    }

    fn screen(&mut self) -> Result<Screen> {
        let s = self.monitor.screen()?;
        Ok(Screen { width: s.width, height: s.height, inner: s.inner, dots: s.dots })
    }

    fn release(&mut self) -> Result<()> {
        self.monitor.clear_stops()?;
        self.monitor.set_setting(JAM, self.jam)?;
        Ok(self.monitor.resume()?)
    }
}
