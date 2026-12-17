//! What the debugger needs from a C64, so that it doesn't matter which one it is. VICE is the
//! first; real machines can follow.

use std::path::Path;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Target(String),
    #[error("{0}")]
    Wrong(String),
    #[error("{}", cc_lang::t!("that works only while the program stands still"))]
    Running,
    #[error("{}", cc_lang::t!("the debugger has ended"))]
    Ended,
}

pub type Result<T> = std::result::Result<T, Error>;

pub(crate) fn wrong<T>(t: impl Into<String>) -> Result<T> {
    Err(Error::Wrong(t.into()))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Registers {
    pub pc: u16,
    pub a: u8,
    pub x: u8,
    pub y: u8,
    pub sp: u8,
    pub flags: u8,
    /// Where the picture is being drawn.
    pub line: u16,
    pub cycle: u16,
}

impl Registers {
    pub fn set(&mut self, r: Register, value: u16) {
        let v = value as u8;
        match r {
            Register::Pc => self.pc = value,
            Register::A => self.a = v,
            Register::X => self.x = v,
            Register::Y => self.y = v,
            Register::Sp => self.sp = v,
            Register::Flags => self.flags = v,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Register {
    Pc,
    A,
    X,
    Y,
    Sp,
    Flags,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Bank {
    /// What the processor sees at the moment.
    Cpu,
    Ram,
    Rom,
    /// The chips.
    Io,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Access {
    Execute,
    Read,
    Write,
    Both,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum When {
    Always,
    /// Only with this stack pointer: not in an interrupt or a deeper call.
    Stack(u8),
    /// While this line of the picture is drawn.
    Line(u16),
    OtherLine(u16),
    /// In the target's own words, from [`crate::expression::Expression::for_vice`].
    Text(String),
}

/// From `first` to `last`, both included.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stop {
    pub first: u16,
    pub last: u16,
    pub access: Access,
    pub when: When,
}

impl Stop {
    pub fn at(address: u16, when: When) -> Stop {
        Stop { first: address, last: address, access: Access::Execute, when }
    }
}

#[derive(Clone, Debug)]
pub enum Event {
    /// Also after a question to a running C64; then without `hits`.
    Stopped {
        registers: Registers,
        hits: Vec<u32>,
    },
    Lost,
}

/// What a target can do besides reading and writing memory. The windows hide the rest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Abilities {
    pub breakpoints: bool,
    /// Single instructions, and so steps.
    pub steps: bool,
    pub registers: bool,
    /// Banks of its own: RAM under the ROMs, the ROMs under the chips.
    pub banks: bool,
    pub history: bool,
    pub screen: bool,
}

impl Abilities {
    pub const ALL: Abilities = Abilities { breakpoints: true, steps: true, registers: true, banks: true, history: true, screen: true };
}

/// An instruction that the processor carried out: the registers before it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Done {
    pub registers: Registers,
    pub cycle: u64,
    pub bytes: [u8; 3],
}

/// The picture as the C64 shows it, border included.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Screen {
    pub width: u16,
    pub height: u16,
    /// Left, top, width and height of the part inside the border.
    pub inner: (u16, u16, u16, u16),
    /// A colour number for each dot, line by line.
    pub dots: Vec<u8>,
}

/// Every call stops the C64, until [`Target::resume`] or [`Target::advance`].
pub trait Target: Send {
    fn halt(&mut self) -> Result<()>;
    fn resume(&mut self) -> Result<()>;
    /// One instruction, or the first one of an interrupt. Then comes an event.
    fn advance(&mut self) -> Result<()>;
    fn set_register(&mut self, r: Register, value: u16) -> Result<()>;
    /// Both ends included.
    fn read(&mut self, bank: Bank, first: u16, last: u16) -> Result<Vec<u8>>;
    fn write(&mut self, bank: Bank, first: u16, data: &[u8]) -> Result<()>;
    fn add_stops(&mut self, stops: &[Stop]) -> Result<Vec<u32>>;
    fn remove_stops(&mut self, numbers: &[u32]) -> Result<()>;
    /// Resets the C64, then loads and starts the program. It runs from then on.
    fn launch(&mut self, file: &Path) -> Result<()>;
    /// Leaves the C64 as if there had been no debugger.
    fn release(&mut self) -> Result<()>;
    fn abilities(&self) -> Abilities {
        Abilities::ALL
    }
    /// The last `count` instructions, the oldest first.
    fn history(&mut self, _count: u32) -> Result<Vec<Done>> {
        Err(Error::Target(cc_lang::t!("this C64 keeps no history of its processor")))
    }
    fn screen(&mut self) -> Result<Screen> {
        Err(Error::Target(cc_lang::t!("this C64 can't show its picture")))
    }
}
