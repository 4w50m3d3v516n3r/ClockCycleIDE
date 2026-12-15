//! What the debugger and the windows tell each other.

use serde::{Deserialize, Serialize};

use crate::target::{Access, Registers};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Breakpoint {
    /// Chosen by whoever sets it.
    pub id: u32,
    #[serde(flatten)]
    pub kind: Kind,
    #[serde(default = "yes")]
    pub enabled: bool,
    /// See [`crate::expression`]. Empty: none.
    #[serde(default)]
    pub condition: String,
    #[serde(default)]
    pub hits: Hits,
}

fn yes() -> bool {
    true
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Kind {
    /// `file`: a full path on Linux, as the compiler knows it.
    Line {
        file: String,
        line: u32,
    },
    Address {
        address: u16,
    },
    /// `what`: a static variable, an address, or a range of them.
    Memory {
        what: String,
        access: Access,
    },
    /// When the picture is drawn down to this line.
    Raster {
        line: u16,
    },
}

/// Which hits count.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "rule", rename_all = "camelCase")]
pub enum Hits {
    #[default]
    Always,
    Equal {
        n: u32,
    },
    From {
        n: u32,
    },
    Every {
        n: u32,
    },
}

/// What has become of a breakpoint.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Bound {
    pub id: u32,
    /// The line that it really is.
    pub line: Option<u32>,
    pub addresses: Vec<u16>,
    /// Why it can't work.
    pub problem: Option<String>,
    /// How often it was reached.
    pub count: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Step {
    Into,
    Over,
    Out,
}

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "event", rename_all = "camelCase")]
pub enum Notice {
    Running,
    Stopped(Stopped),
    Breakpoints { all: Vec<Bound> },
    Ended { text: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Reason {
    Step,
    Breakpoint,
    Pause,
    /// The processor has met an instruction that it can't go on from.
    Crash,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stopped {
    pub reason: Reason,
    /// Which ones were reached.
    pub breakpoints: Vec<u32>,
    /// More about the reason, if there is something to say.
    pub text: String,
    pub registers: Registers,
    /// The innermost first. Never empty.
    pub frames: Vec<StackFrame>,
    /// The one to look at first: the innermost of the person's own.
    pub frame: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StackFrame {
    pub name: String,
    pub address: u16,
    pub file: Option<String>,
    pub line: u32,
    /// In the person's own files.
    pub ours: bool,
    /// The return addresses on the stack look like it, but it isn't sure.
    pub guess: bool,
}

/// A variable, a part of one, or the result of an expression.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Shown {
    pub name: String,
    /// An expression that leads to it again.
    pub path: String,
    /// The type's name.
    pub kind: String,
    pub value: String,
    pub expandable: bool,
    /// Where it is in the memory, if it is there as a whole.
    pub address: Option<u16>,
    /// How many bytes it has there.
    pub size: usize,
    /// There is no value; `value` says why.
    pub missing: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CodeLine {
    pub address: u16,
    pub bytes: Vec<u8>,
    pub text: String,
    /// A function begins here.
    pub label: Option<String>,
    pub file: Option<String>,
    pub line: u32,
}

/// An instruction from the processor's history.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Executed {
    /// The registers before it.
    pub registers: Registers,
    /// Clock cycles since the C64 was switched on.
    pub cycle: u64,
    pub bytes: Vec<u8>,
    pub text: String,
    pub label: Option<String>,
    pub file: Option<String>,
    pub line: u32,
}

/// What the VIC shows: where its memory is, the sprites, the characters.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Graphics {
    /// The VIC's 16 KB begin here.
    pub bank: u16,
    pub screen: u16,
    /// The characters, or the bitmap in a bitmap mode.
    pub characters: u16,
    pub bitmap: bool,
    pub multicolour: bool,
    pub mode: String,
    pub border: u8,
    pub background: [u8; 4],
    pub sprite_multicolours: [u8; 2],
    pub sprites: Vec<SpriteShown>,
    /// 2048 bytes: the characters as the VIC reads them.
    pub character_bytes: Vec<u8>,
    /// They come from the character ROM.
    pub rom: bool,
    /// The screen's 1000 bytes, and the colours of its places.
    pub text: Vec<u8>,
    pub colours: Vec<u8>,
    /// Something that couldn't be read.
    pub note: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpriteShown {
    pub number: u8,
    pub on: bool,
    pub x: u16,
    pub y: u8,
    /// Its shape's number, and where the shape is.
    pub pointer: u8,
    pub address: u16,
    pub colour: u8,
    pub multicolour: bool,
    pub wide: bool,
    pub high: bool,
    pub behind: bool,
    /// 63 bytes.
    pub bytes: Vec<u8>,
}

/// What the debug information has and what it lacks.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Modules {
    pub units: Vec<UnitShown>,
    /// Of the code's bytes, the share that comes from a known line.
    pub lines: f32,
    pub missing: Vec<Missing>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnitShown {
    pub name: String,
    pub producer: String,
    pub version: u16,
    pub readable: bool,
    pub lines: bool,
    /// Some of its code is in the program.
    pub code: bool,
    pub ours: bool,
}

/// Something that the debug information lacks: what it is, what it means here, and who could add it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Missing {
    pub what: String,
    pub effect: String,
    pub request: String,
}
