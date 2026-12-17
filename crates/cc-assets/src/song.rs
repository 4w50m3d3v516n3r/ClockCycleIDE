//! Songs and sound effects: `*.song.ron`. A line for each row of a pattern, so that a change is a small diff, and the
//! window edits the text as it does with code.
//!
//! What it sounds like is decided by the player (`c64/cc64-player`), which the IDE assembles with the song's tables
//! ([`Song::compile`]): the same bytes play in the tracker and in the program.

use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use crate::{Problem, is_name};

pub const FORMAT: u32 = 1;
/// C-0 to B-7.
pub const NOTES: u8 = 96;
pub const INSTRUMENTS: usize = 63;
/// 00 to 7F, and 80 to BD as the orderlist's bytes $C0 to $FD.
pub const PATTERNS: usize = 190;
pub const ROWS: usize = 256;
/// Entries of the wave, pulse and filter tables of all instruments together; the player counts them with a byte.
/// The wave table has two such pages: an instrument's steps are in one of them.
pub const TABLE: usize = 254;
pub const EFFECTS: usize = 64;
/// The most calls of the player in a frame.
pub const SPEED: u8 = 8;
/// Where the player and the song are in the C64's memory: the SDK's SidTune wants them there.
pub const ADDRESS: u16 = 0xA000;
/// The player's source, MIT OR Apache-2.0.
pub const PLAYER: &str = include_str!("../../../c64/cc64-player/player.s");
/// The program around the player for a song on its own.
const STANDALONE: &str = include_str!("../../../c64/cc64-player/standalone.s");

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Model {
    #[default]
    Mos6581,
    Mos8580,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Video {
    #[default]
    Pal,
    Ntsc,
}

impl Video {
    /// Cycles of a frame: 63 × 312 lines, 65 × 263.
    pub fn frame(self) -> u32 {
        match self {
            Video::Pal => 19_656,
            Video::Ntsc => 17_095,
        }
    }

    pub fn clock(self) -> f64 {
        match self {
            Video::Pal => 985_248.0,
            Video::Ntsc => 1_022_727.0,
        }
    }
}

/// The value of the frequency register for a note; 57 is A-4, 440 Hz.
pub fn frequency(note: u8, video: Video) -> u16 {
    let hz = 440.0 * 2f64.powf((note as f64 - 57.0) / 12.0);
    (hz * 16_777_216.0 / video.clock()).round().min(65535.0) as u16
}

const NAMES: [&str; 12] = ["C-", "C#", "D-", "D#", "E-", "F-", "F#", "G-", "G#", "A-", "A#", "B-"];

/// `C-4`, `F#2`.
pub fn note_name(n: u8) -> String {
    format!("{}{}", NAMES[n as usize % 12], n / 12)
}

pub fn parse_note(t: &str) -> Option<u8> {
    if t.len() != 3 {
        return None;
    }
    let i = NAMES.iter().position(|n| n.eq_ignore_ascii_case(&t[..2]))?;
    let octave = t[2..].parse::<u8>().ok().filter(|o| *o < 8)?;
    Some(octave * 12 + i as u8)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Note {
    #[default]
    None,
    /// The gate goes off: the note fades with its release.
    Off,
    /// The gate goes on again, without a new note: the envelope begins once more, the tables go on.
    Gate,
    On(u8),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Row {
    pub note: Note,
    /// From 1; 0: the one before.
    pub instrument: u8,
    /// A command 0 to F, and its value.
    pub command: Option<(u8, u8)>,
}

impl Row {
    /// `C-4 01 425`, `... .. ...`.
    pub fn text(&self) -> String {
        let note = match self.note {
            Note::None => "...".into(),
            Note::Off => "===".into(),
            Note::Gate => "+++".into(),
            Note::On(n) => note_name(n),
        };
        let ins = if self.instrument == 0 { "..".into() } else { format!("{:02X}", self.instrument) };
        let cmd = self.command.map_or("...".into(), |(c, v)| format!("{c:X}{v:02X}"));
        format!("{note} {ins} {cmd}")
    }

    pub fn parse(t: &str) -> Result<Row, String> {
        let parts: Vec<&str> = t.split_whitespace().collect();
        let [note, ins, cmd] = parts[..] else { return Err(cc_lang::t!("\"{t}\": a row is a note, an instrument and a command, like \"C-4 01 ...\"")) };
        let note = match note {
            "..." => Note::None,
            "===" => Note::Off,
            "+++" => Note::Gate,
            n => Note::On(parse_note(n).ok_or_else(|| cc_lang::t!("{n} isn't a note from C-0 to B-7"))?),
        };
        let instrument = match ins {
            ".." => 0,
            i => u8::from_str_radix(i, 16).ok().filter(|i| (1..=INSTRUMENTS as u8).contains(i)).ok_or_else(|| cc_lang::t!("{i}: instruments are 01 to 3F"))?,
        };
        let command = match cmd {
            "..." => None,
            c if c.len() == 3 => {
                let (k, v) = (u8::from_str_radix(&c[..1], 16), u8::from_str_radix(&c[1..], 16));
                Some((
                    k.map_err(|_| cc_lang::t!("{c}: a command is a digit 0 to F and a value 00 to FF"))?,
                    v.map_err(|_| cc_lang::t!("{c}: its value is 00 to FF"))?,
                ))
            }
            c => return Err(cc_lang::t!("{c}: a command is a digit 0 to F and a value 00 to FF")),
        };
        Ok(Row { note, instrument, command })
    }

    pub fn is_empty(&self) -> bool {
        *self == Row::default()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    Pattern(u8),
    /// Semitones for the patterns after it.
    Transpose(i8),
    /// Back to the entry with this number, from 0. Only at the end.
    Loop(usize),
    /// The voice is silent from here on. Only at the end.
    End,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tune {
    pub name: String,
    /// Frames for each row.
    pub tempo: u8,
    /// Or frames for the rows in turn, 2 to 8 values: a groove, like funktempo. Empty: none.
    pub groove: Vec<u8>,
    /// An orderlist for each voice: 3, or 6 with a second SID.
    pub voices: Vec<Vec<Order>>,
}

/// Values of a groove at most.
pub const GROOVE: usize = 8;

/// The pitch of a step of the wave table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pitch {
    /// The frequency stays as it is: glides and vibrato go on.
    Keep,
    /// Semitones from the note.
    Relative(i8),
    /// This note, whatever was played.
    Absolute(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaveStep {
    /// None: the waveform stays.
    Step {
        wave: Option<u8>,
        pitch: Pitch,
    },
    /// Nothing changes for `frames` frames (1 to 15), then the pitch: the step lasts a frame more.
    Wait {
        frames: u8,
        pitch: Pitch,
    },
    Loop(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PulseStep {
    /// The pulse width, 12 bits.
    Set(u16),
    /// Changes it each frame by `speed`, for `frames`.
    Sweep {
        speed: i8,
        frames: u8,
    },
    Loop(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterStep {
    /// `kind`: 1 low, 2 band, 4 high pass; `voices`: 1, 2 and 4 for voice 1, 2 and 3.
    Set {
        kind: u8,
        cutoff: u8,
        resonance: u8,
        voices: u8,
    },
    Sweep {
        speed: i8,
        frames: u8,
    },
    /// Only the cutoff.
    Cutoff(u8),
    Loop(usize),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Vibrato {
    /// Frames before it begins.
    pub delay: u8,
    /// Frames in each direction; 0: none.
    pub speed: u8,
    /// 0 to 15.
    pub depth: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Instrument {
    pub name: String,
    pub attack_decay: u8,
    pub sustain_release: u8,
    /// Frames before the next note when the gate goes off; 0: it stays on.
    pub gate: u8,
    /// Then also the envelope's values of the song's hard restart.
    pub hard_restart: bool,
    /// The waveform of a note's first frame, before the wave table begins: usually $09, test bit and gate, so that
    /// each note begins the same. $FF: the waveform stays, with the gate on. 0: none, the wave table begins at once.
    pub first_wave: u8,
    pub wave: Vec<WaveStep>,
    pub pulse: Vec<PulseStep>,
    pub filter: Vec<FilterStep>,
    pub vibrato: Vibrato,
}

impl Instrument {
    pub fn new(name: String) -> Instrument {
        Instrument {
            name,
            attack_decay: 0x09,
            sustain_release: 0xA0,
            gate: 2,
            hard_restart: true,
            first_wave: 0,
            wave: vec![WaveStep::Step { wave: Some(0x41), pitch: Pitch::Keep }],
            pulse: vec![PulseStep::Set(0x800)],
            filter: vec![],
            vibrato: Vibrato::default(),
        }
    }
}

/// One frame of a sound effect.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EffectStep {
    /// The control register, with its gate.
    pub wave: u8,
    pub frequency: u16,
    /// The pulse width's high 8 bits; 0: as before.
    pub pulse: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Effect {
    pub name: String,
    pub attack_decay: u8,
    pub sustain_release: u8,
    /// 1 to 3.
    pub voice: u8,
    /// One that plays is only interrupted by one with the same or a higher priority.
    pub priority: u8,
    pub steps: Vec<EffectStep>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Song {
    /// For SID files and other players; may be empty.
    pub title: String,
    pub author: String,
    pub released: String,
    pub model: Model,
    pub video: Video,
    /// The second SID's address, if the song has one: voices 4 to 6 play there.
    pub second_sid: Option<u16>,
    /// Calls of the player in each frame, 1 to [`SPEED`]: multispeed. Rows, tables and commands count calls; sound
    /// effects step once a frame.
    pub speed: u8,
    /// The envelope during hard restart.
    pub hard_restart: (u8, u8),
    pub tunes: Vec<Tune>,
    pub instruments: Vec<Instrument>,
    pub patterns: Vec<Vec<Row>>,
    pub effects: Vec<Effect>,
}

// --- the text ---------------------------------------------------------------------------------------------------

#[derive(Deserialize)]
struct Head {
    format: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    #[allow(dead_code)]
    format: u32,
    #[serde(default)]
    title: String,
    #[serde(default)]
    author: String,
    #[serde(default)]
    released: String,
    #[serde(default)]
    model: Model,
    #[serde(default)]
    video: Video,
    #[serde(default = "once")]
    speed: u8,
    /// 0: none.
    #[serde(default)]
    second_sid: u16,
    #[serde(default)]
    hard_restart: (u8, u8),
    tunes: Vec<TuneFile>,
    instruments: Vec<InstrumentFile>,
    patterns: Vec<Vec<String>>,
    #[serde(default)]
    effects: Vec<EffectFile>,
}

fn once() -> u8 {
    1
}

/// Voices of a song: 3, or 6 with a second SID.
pub fn voices_of(second_sid: Option<u16>) -> usize {
    if second_sid.is_some() { 6 } else { 3 }
}

/// Where a second SID can be: $D420 to $D7E0 and $DE00 to $DFE0, a multiple of $20 (as in SID files, version 3).
pub fn is_second_sid(address: u16) -> bool {
    address & 0x1F == 0 && ((0xD420..=0xD7E0).contains(&address) || (0xDE00..=0xDFE0).contains(&address))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TuneFile {
    name: String,
    tempo: u8,
    #[serde(default)]
    groove: Vec<u8>,
    voices: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct InstrumentFile {
    name: String,
    attack_decay: u8,
    sustain_release: u8,
    #[serde(default)]
    gate: u8,
    #[serde(default)]
    hard_restart: bool,
    #[serde(default)]
    first_wave: u8,
    #[serde(default)]
    wave: Vec<String>,
    #[serde(default)]
    pulse: Vec<String>,
    #[serde(default)]
    filter: Vec<String>,
    #[serde(default)]
    vibrato: Vibrato,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EffectFile {
    name: String,
    attack_decay: u8,
    sustain_release: u8,
    voice: u8,
    #[serde(default)]
    priority: u8,
    steps: Vec<String>,
}

fn hex(t: &str, most: u32, what: &str) -> Result<u32, String> {
    u32::from_str_radix(t, 16).ok().filter(|v| *v <= most).ok_or_else(|| cc_lang::t!("{t}: {what} is a number from 0 to {most:X}, in hex"))
}

fn signed(t: &str, what: &str) -> Result<i8, String> {
    t.parse::<i8>().map_err(|_| cc_lang::t!("{t}: {what} is a number from -128 to 127, with + or -"))
}

fn frames(t: &str) -> Result<u8, String> {
    t.parse::<u8>().ok().filter(|f| (1..=127).contains(f)).ok_or_else(|| cc_lang::t!("{t}: the frames are 1 to 127"))
}

fn step_loop(parts: &[&str], len: usize) -> Option<Result<usize, String>> {
    if parts.first() != Some(&"loop") {
        return None;
    }
    Some(match parts.get(1).and_then(|n| n.parse::<usize>().ok()) {
        Some(n) if n < len && parts.len() == 2 => Ok(n),
        _ => Err(cc_lang::t!("\"{}\": loop goes back to a step before it, counted from 0", parts.join(" "))),
    })
}

pub fn parse_orders(t: &str) -> Result<Vec<Order>, String> {
    let mut orders = vec![];
    let words: Vec<&str> = t.split_whitespace().collect();
    let mut i = 0;
    while i < words.len() {
        let w = words[i];
        let o = match w {
            "loop" => {
                i += 1;
                let n = words.get(i).and_then(|n| n.parse::<usize>().ok()).ok_or_else(|| cc_lang::t!("loop needs the number of an entry, from 0"))?;
                Order::Loop(n)
            }
            "end" => Order::End,
            w if w.starts_with(['+', '-']) => {
                Order::Transpose(w.parse::<i8>().ok().filter(|t| (-32..=31).contains(t)).ok_or_else(|| cc_lang::t!("{w}: transpose by -32 to +31"))?)
            }
            w => Order::Pattern(
                u8::from_str_radix(w, 16)
                    .ok()
                    .filter(|p| (*p as usize) < PATTERNS)
                    .ok_or_else(|| cc_lang::t!("{w}: patterns are 00 to {:02X}", PATTERNS - 1))?,
            ),
        };
        orders.push(o);
        i += 1;
    }
    for (i, o) in orders.iter().enumerate() {
        match o {
            Order::Loop(n) if i + 1 != orders.len() || *n >= i => return Err(cc_lang::t!("loop {n} must be at the end and go back to an entry before it")),
            Order::End if i + 1 != orders.len() => return Err(cc_lang::t!("end must be at the end")),
            _ => {}
        }
    }
    if !orders.iter().any(|o| matches!(o, Order::Pattern(_))) {
        return Err(cc_lang::t!("each voice needs a pattern, at least one"));
    }
    if let Some(Order::Loop(n)) = orders.last()
        && !orders[*n..].iter().any(|o| matches!(o, Order::Pattern(_)))
    {
        return Err(cc_lang::t!("loop {n} goes back to where no pattern follows"));
    }
    Ok(orders)
}

pub fn orders_text(orders: &[Order]) -> String {
    orders
        .iter()
        .map(|o| match o {
            Order::Pattern(p) => format!("{p:02X}"),
            Order::Transpose(t) => format!("{t:+}"),
            Order::Loop(n) => format!("loop {n}"),
            Order::End => "end".into(),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

impl WaveStep {
    pub fn parse(t: &str, len: usize) -> Result<WaveStep, String> {
        let parts: Vec<&str> = t.split_whitespace().collect();
        if let Some(l) = step_loop(&parts, len) {
            return l.map(WaveStep::Loop);
        }
        let pitch = |p: &str| -> Result<Pitch, String> {
            Ok(match p {
                "=" => Pitch::Keep,
                p if p.starts_with(['+', '-']) => Pitch::Relative(
                    signed(p, &cc_lang::t!("the step"))
                        .and_then(|v| if (-32..=95).contains(&v) { Ok(v) } else { Err(cc_lang::t!("{p}: -32 to +95 semitones")) })?,
                ),
                p => Pitch::Absolute(parse_note(p).filter(|n| *n > 0).ok_or_else(|| cc_lang::t!("{p}: a pitch is =, +n, -n or a note from C#0 to B-7"))?),
            })
        };
        if let ["wait", n, p] = parts[..] {
            let frames = n.parse::<u8>().ok().filter(|n| (1..=15).contains(n)).ok_or_else(|| format!("wait {n}: 1 to 15 frames"))?;
            return Ok(WaveStep::Wait { frames, pitch: pitch(p)? });
        }
        let [w, p] = parts[..] else {
            return Err(cc_lang::t!("\"{t}\": a step is a waveform and a pitch, like \"41 +0\", wait, frames and a pitch, or loop and a step"));
        };
        let wave = if w == ".." { None } else { Some(hex(w, 0xDF, &cc_lang::t!("the waveform"))? as u8) };
        Ok(WaveStep::Step { wave, pitch: pitch(p)? })
    }

    pub fn text(&self) -> String {
        let p = |pitch: &Pitch| match pitch {
            Pitch::Keep => "=".into(),
            Pitch::Relative(r) => format!("{r:+}"),
            Pitch::Absolute(n) => note_name(*n),
        };
        match self {
            WaveStep::Loop(n) => format!("loop {n}"),
            WaveStep::Wait { frames, pitch } => format!("wait {frames} {}", p(pitch)),
            WaveStep::Step { wave, pitch } => format!("{} {}", wave.map_or("..".into(), |w| format!("{w:02X}")), p(pitch)),
        }
    }
}

impl PulseStep {
    pub fn parse(t: &str, len: usize) -> Result<PulseStep, String> {
        let parts: Vec<&str> = t.split_whitespace().collect();
        if let Some(l) = step_loop(&parts, len) {
            return l.map(PulseStep::Loop);
        }
        match parts[..] {
            ["set", v] => Ok(PulseStep::Set(hex(v, 0xFFF, &cc_lang::t!("the pulse width"))? as u16)),
            ["sweep", s, f] => Ok(PulseStep::Sweep { speed: signed(s, &cc_lang::t!("the speed"))?, frames: frames(f)? }),
            _ => Err(cc_lang::t!("\"{t}\": a step is \"set 800\", \"sweep +20 30\" or \"loop 1\"")),
        }
    }

    pub fn text(&self) -> String {
        match self {
            PulseStep::Set(v) => format!("set {v:03X}"),
            PulseStep::Sweep { speed, frames } => format!("sweep {speed:+} {frames}"),
            PulseStep::Loop(n) => format!("loop {n}"),
        }
    }
}

const KINDS: [(&str, u8); 3] = [("low", 1), ("band", 2), ("high", 4)];

impl FilterStep {
    pub fn parse(t: &str, len: usize) -> Result<FilterStep, String> {
        let parts: Vec<&str> = t.split_whitespace().collect();
        if let Some(l) = step_loop(&parts, len) {
            return l.map(FilterStep::Loop);
        }
        match parts[..] {
            ["set", k, c, r, v] => {
                let mut kind = 0;
                if k != "off" {
                    for part in k.split('+') {
                        kind |= KINDS
                            .iter()
                            .find(|(n, _)| *n == part)
                            .map(|(_, b)| *b)
                            .ok_or_else(|| cc_lang::t!("{k}: the filter is low, band, high, a mix like low+high, or off"))?;
                    }
                }
                Ok(FilterStep::Set {
                    kind,
                    cutoff: hex(c, 0xFF, &cc_lang::t!("the cutoff"))? as u8,
                    resonance: hex(r, 0xF, &cc_lang::t!("the resonance"))? as u8,
                    voices: hex(v, 7, &cc_lang::t!("the voices"))? as u8,
                })
            }
            ["sweep", s, f] => Ok(FilterStep::Sweep { speed: signed(s, &cc_lang::t!("the speed"))?, frames: frames(f)? }),
            ["cutoff", c] => Ok(FilterStep::Cutoff(hex(c, 0xFF, &cc_lang::t!("the cutoff"))? as u8)),
            _ => Err(cc_lang::t!("\"{t}\": a step is \"set low 80 F 1\", \"sweep -2 40\", \"cutoff 40\" or \"loop 1\"")),
        }
    }

    pub fn text(&self) -> String {
        match self {
            FilterStep::Set { kind, cutoff, resonance, voices } => {
                let k: Vec<&str> = KINDS.iter().filter(|(_, b)| kind & b != 0).map(|(n, _)| *n).collect();
                let k = if k.is_empty() { "off".to_string() } else { k.join("+") };
                format!("set {k} {cutoff:02X} {resonance:X} {voices:X}")
            }
            FilterStep::Sweep { speed, frames } => format!("sweep {speed:+} {frames}"),
            FilterStep::Cutoff(c) => format!("cutoff {c:02X}"),
            FilterStep::Loop(n) => format!("loop {n}"),
        }
    }
}

impl EffectStep {
    pub fn parse(t: &str) -> Result<EffectStep, String> {
        let parts: Vec<&str> = t.split_whitespace().collect();
        let [w, f, p] = parts[..] else { return Err(cc_lang::t!("\"{t}\": a step is a waveform, a frequency and a pulse width, like \"41 1CD6 08\"")) };
        Ok(EffectStep {
            wave: hex(w, 0xFE, &cc_lang::t!("the waveform"))? as u8,
            frequency: hex(f, 0xFFFF, &cc_lang::t!("the frequency"))? as u16,
            pulse: hex(p, 0xFF, &cc_lang::t!("the pulse width"))? as u8,
        })
    }

    pub fn text(&self) -> String {
        format!("{:02X} {:04X} {:02X}", self.wave, self.frequency, self.pulse)
    }
}

impl Default for Song {
    fn default() -> Song {
        Song::new()
    }
}

impl Song {
    /// Its voices: 3, or 6 with a second SID.
    pub fn voices(&self) -> usize {
        voices_of(self.second_sid)
    }

    /// A song to begin with: three instruments and a few bars, so that Play has something to play. Our own.
    pub fn new() -> Song {
        let rows = |t: &[&str]| -> Vec<Row> { t.iter().map(|r| Row::parse(r).expect("our own rows")).collect() };
        let mut lead = Instrument::new("LEAD".into());
        lead.vibrato = Vibrato { delay: 10, speed: 3, depth: 2 };
        lead.pulse = vec![PulseStep::Set(0x400), PulseStep::Sweep { speed: 24, frames: 40 }, PulseStep::Sweep { speed: -24, frames: 40 }, PulseStep::Loop(1)];
        let mut bass = Instrument::new("BASS".into());
        (bass.attack_decay, bass.sustain_release) = (0x08, 0x40);
        bass.wave = vec![WaveStep::Step { wave: Some(0x41), pitch: Pitch::Relative(12) }, WaveStep::Step { wave: Some(0x41), pitch: Pitch::Relative(0) }];
        bass.pulse = vec![PulseStep::Set(0x200), PulseStep::Sweep { speed: 8, frames: 100 }];
        let mut drum = Instrument::new("DRUM".into());
        (drum.attack_decay, drum.sustain_release) = (0x00, 0xF8);
        drum.wave = vec![
            WaveStep::Step { wave: Some(0x81), pitch: Pitch::Absolute(parse_note("C-7").unwrap()) },
            WaveStep::Step { wave: Some(0x41), pitch: Pitch::Absolute(parse_note("C-3").unwrap()) },
            WaveStep::Step { wave: Some(0x41), pitch: Pitch::Absolute(parse_note("G-2").unwrap()) },
            WaveStep::Step { wave: Some(0x81), pitch: Pitch::Absolute(parse_note("D-6").unwrap()) },
            WaveStep::Step { wave: Some(0x81), pitch: Pitch::Keep },
        ];
        let melody = rows(&[
            "E-4 01 ...",
            "... .. ...",
            "G-4 .. ...",
            "... .. ...",
            "A-4 .. ...",
            "... .. ...",
            "... .. ...",
            "B-4 .. ...",
            "D-5 .. ...",
            "... .. ...",
            "B-4 .. ...",
            "... .. ...",
            "A-4 .. ...",
            "... .. ...",
            "=== .. ...",
            "... .. ...",
        ]);
        let bass_line = rows(&[
            "A-1 02 ...",
            "... .. ...",
            "=== .. ...",
            "A-1 .. ...",
            "... .. ...",
            "... .. ...",
            "A-2 .. ...",
            "=== .. ...",
            "G-1 .. ...",
            "... .. ...",
            "=== .. ...",
            "G-1 .. ...",
            "... .. ...",
            "... .. ...",
            "G-2 .. ...",
            "=== .. ...",
        ]);
        let beat = rows(&[
            "C-4 03 ...",
            "... .. ...",
            "C-4 .. ...",
            "... .. ...",
            "C-4 .. ...",
            "... .. ...",
            "C-4 .. ...",
            "C-4 .. ...",
            "C-4 .. ...",
            "... .. ...",
            "C-4 .. ...",
            "... .. ...",
            "C-4 .. ...",
            "... .. ...",
            "C-4 .. ...",
            "C-4 .. ...",
        ]);
        let tune = Tune {
            name: "TITLE".into(),
            tempo: 6,
            groove: vec![],
            voices: vec![
                vec![Order::Pattern(0), Order::Pattern(0), Order::Transpose(-2), Order::Pattern(0), Order::Transpose(0), Order::Pattern(0), Order::Loop(0)],
                vec![Order::Pattern(1), Order::Loop(0)],
                vec![Order::Pattern(2), Order::Loop(0)],
            ],
        };
        let coin = Effect {
            name: "COIN".into(),
            attack_decay: 0x00,
            sustain_release: 0xA0,
            voice: 3,
            priority: 1,
            steps: [("B-5", 4), ("E-6", 10)]
                .iter()
                .flat_map(|(n, f)| std::iter::repeat_n(EffectStep { wave: 0x11, frequency: frequency(parse_note(n).unwrap(), Video::Pal), pulse: 0 }, *f))
                .chain([EffectStep { wave: 0x10, frequency: frequency(parse_note("E-6").unwrap(), Video::Pal), pulse: 0 }])
                .collect(),
        };
        Song {
            title: String::new(),
            author: String::new(),
            released: String::new(),
            model: Model::Mos6581,
            video: Video::Pal,
            second_sid: None,
            speed: 1,
            hard_restart: (0x00, 0x00),
            tunes: vec![tune],
            instruments: vec![lead, bass, drum],
            patterns: vec![melody, bass_line, beat],
            effects: vec![coin],
        }
    }

    pub fn read(text: &str) -> Result<Song, Problem> {
        if text.trim().is_empty() {
            return Ok(Song::new());
        }
        let options = ron::Options::default();
        let wrong = |e: ron::error::SpannedError| Problem { line: e.span.start.line, column: e.span.start.col, text: e.code.to_string() };
        if let Ok(h) = options.from_str::<Head>(text)
            && h.format > FORMAT
        {
            return Err(Problem { line: 1, column: 1, text: cc_lang::t!("this file comes from a newer ClockCycleIDE") });
        }
        let f: File = options.from_str(text).map_err(wrong)?;
        let lines: Vec<&str> = text.lines().collect();
        let line_of = |from: usize, what: &str| lines.iter().enumerate().skip(from).find(|(_, l)| l.contains(what)).map_or(from + 1, |(i, _)| i + 1);
        let at = |line: usize, text: String| Problem { line, column: 1, text };

        let second_sid = (f.second_sid != 0).then_some(f.second_sid);
        if let Some(a) = second_sid
            && !is_second_sid(a)
        {
            return Err(at(line_of(0, "second_sid:"), cc_lang::t!("a second SID is at $D420 to $D7E0 or $DE00 to $DFE0, a multiple of $20, not ${a:04X}")));
        }

        // Tunes
        if f.tunes.is_empty() {
            return Err(at(line_of(0, "tunes:"), cc_lang::t!("a song file has a tune, at least one")));
        }
        let mut tunes: Vec<Tune> = vec![];
        let mut seen = line_of(0, "tunes:");
        for t in f.tunes {
            seen = line_of(seen, &format!("\"{}\"", t.name));
            if !is_name(&t.name) || tunes.iter().any(|x| x.name == t.name) {
                return Err(at(seen, cc_lang::t!("{}: a name has capital letters, digits and _, begins with a letter, and is there once", t.name)));
            }
            if t.tempo == 0 {
                return Err(at(seen, cc_lang::t!("{}: the tempo is 1 frame for each row, or more", t.name)));
            }
            if t.groove.len() == 1 || t.groove.len() > GROOVE || t.groove.contains(&0) {
                return Err(at(line_of(seen, "groove:"), cc_lang::t!("{}: a groove has 2 to {GROOVE} values of 1 frame or more", t.name)));
            }
            if t.voices.len() != voices_of(second_sid) {
                return Err(at(seen, cc_lang::t!("{}: a tune has an orderlist for each of the {} voices", t.name, voices_of(second_sid))));
            }
            let mut voices: Vec<Vec<Order>> = vec![vec![]; t.voices.len()];
            for (v, o) in t.voices.iter().enumerate() {
                let line = line_of(seen, &format!("\"{o}\""));
                voices[v] = parse_orders(o).map_err(|e| at(line, format!("{}, voice {}: {e}", t.name, v + 1)))?;
                if let Some(p) = voices[v].iter().find_map(|o| if let Order::Pattern(p) = o { (*p as usize >= f.patterns.len()).then_some(*p) } else { None }) {
                    return Err(at(line, cc_lang::t!("{}, voice {}: there is no pattern {p:02X}", t.name, v + 1)));
                }
            }
            tunes.push(Tune { name: t.name, tempo: t.tempo, groove: t.groove, voices });
        }

        // Instruments
        if f.instruments.is_empty() || f.instruments.len() > INSTRUMENTS {
            return Err(at(line_of(0, "instruments:"), cc_lang::t!("a song has 1 to {INSTRUMENTS} instruments, and here are {}", f.instruments.len())));
        }
        let mut instruments: Vec<Instrument> = vec![];
        let mut seen = line_of(0, "instruments:");
        for i in f.instruments {
            seen = line_of(seen, &format!("\"{}\"", i.name));
            let problem = |e: String| at(seen, format!("{}: {e}", i.name));
            if !is_name(&i.name) || instruments.iter().any(|x| x.name == i.name) {
                return Err(problem(cc_lang::t!("a name has capital letters, digits and _, begins with a letter, and is there once")));
            }
            if i.gate > 15 {
                return Err(problem(cc_lang::t!("the gate goes off 0 to 15 frames before the next note")));
            }
            if i.vibrato.depth > 15 {
                return Err(problem(cc_lang::t!("the vibrato's depth is 0 to 15")));
            }
            // An instrument without a wave program leaves the waveform as it is: one that command D starts.
            let wave =
                i.wave.iter().enumerate().map(|(n, s)| WaveStep::parse(s, n).map_err(|e| problem(format!("wave {n}: {e}")))).collect::<Result<Vec<_>, _>>()?;
            if wave.first().is_some_and(|w| matches!(w, WaveStep::Loop(_))) {
                return Err(problem(cc_lang::t!("the wave table begins with a step, not a loop")));
            }
            let pulse = i
                .pulse
                .iter()
                .enumerate()
                .map(|(n, s)| PulseStep::parse(s, n).map_err(|e| problem(format!("pulse {n}: {e}"))))
                .collect::<Result<Vec<_>, _>>()?;
            let filter = i
                .filter
                .iter()
                .enumerate()
                .map(|(n, s)| FilterStep::parse(s, n).map_err(|e| problem(format!("filter {n}: {e}"))))
                .collect::<Result<Vec<_>, _>>()?;
            for (what, loops) in [
                ("wave", wave.iter().map(|s| matches!(s, WaveStep::Loop(n) if matches!(wave[*n], WaveStep::Loop(_)))).collect::<Vec<_>>()),
                ("pulse", pulse.iter().map(|s| matches!(s, PulseStep::Loop(n) if matches!(pulse[*n], PulseStep::Loop(_)))).collect()),
                ("filter", filter.iter().map(|s| matches!(s, FilterStep::Loop(n) if matches!(filter[*n], FilterStep::Loop(_)))).collect()),
            ] {
                if loops.contains(&true) {
                    return Err(problem(cc_lang::t!("{what}: a loop goes to another loop")));
                }
            }
            instruments.push(Instrument {
                name: i.name,
                attack_decay: i.attack_decay,
                sustain_release: i.sustain_release,
                gate: i.gate,
                hard_restart: i.hard_restart,
                first_wave: i.first_wave,
                wave,
                pulse,
                filter,
                vibrato: i.vibrato,
            });
        }

        if !(1..=SPEED).contains(&f.speed) {
            return Err(at(line_of(0, "speed:"), cc_lang::t!("the speed is 1 to {SPEED} calls of the player in each frame")));
        }

        // Patterns
        if f.patterns.is_empty() || f.patterns.len() > PATTERNS {
            return Err(at(line_of(0, "patterns:"), cc_lang::t!("a song has 1 to {PATTERNS} patterns, and here are {}", f.patterns.len())));
        }
        let mut patterns = vec![];
        let mut seen = line_of(0, "patterns:");
        for (p, rows) in f.patterns.iter().enumerate() {
            seen = line_of(seen, &format!("// {p:02X}"));
            if rows.is_empty() || rows.len() > ROWS {
                return Err(at(seen, cc_lang::t!("pattern {p:02X} has {} rows; 1 to {ROWS} are possible", rows.len())));
            }
            let mut parsed = vec![];
            for (r, t) in rows.iter().enumerate() {
                let row = Row::parse(t).map_err(|e| at(seen + 1 + r, format!("pattern {p:02X}, row {r:02X}: {e}")))?;
                if row.instrument as usize > instruments.len() {
                    return Err(at(seen + 1 + r, cc_lang::t!("pattern {p:02X}, row {r:02X}: there is no instrument {:02X}", row.instrument)));
                }
                parsed.push(row);
            }
            patterns.push(parsed);
        }

        // Effects
        if f.effects.len() > EFFECTS {
            return Err(at(line_of(0, "effects:"), cc_lang::t!("a song has up to {EFFECTS} sound effects")));
        }
        let mut effects: Vec<Effect> = vec![];
        let mut seen = line_of(0, "effects:");
        for e in f.effects {
            seen = line_of(seen, &format!("\"{}\"", e.name));
            let problem = |t: String| at(seen, format!("{}: {t}", e.name));
            // Tunes and effects become names in Rust, side by side.
            if !is_name(&e.name) || effects.iter().any(|x| x.name == e.name) || tunes.iter().any(|x| x.name == e.name) {
                return Err(problem(cc_lang::t!("a name has capital letters, digits and _, begins with a letter, and is there once, also among the tunes")));
            }
            if !(1..=3).contains(&e.voice) {
                return Err(problem(cc_lang::t!("the voice is 1, 2 or 3")));
            }
            if e.steps.is_empty() || e.steps.len() > 250 {
                return Err(problem(cc_lang::t!("an effect has 1 to 250 steps, one for each frame")));
            }
            let steps =
                e.steps.iter().enumerate().map(|(n, s)| EffectStep::parse(s).map_err(|t| problem(format!("step {n}: {t}")))).collect::<Result<Vec<_>, _>>()?;
            effects.push(Effect {
                name: e.name,
                attack_decay: e.attack_decay,
                sustain_release: e.sustain_release,
                voice: e.voice,
                priority: e.priority,
                steps,
            });
        }
        let song = Song {
            title: f.title,
            author: f.author,
            released: f.released,
            model: f.model,
            video: f.video,
            second_sid,
            speed: f.speed,
            hard_restart: f.hard_restart,
            tunes,
            instruments,
            patterns,
            effects,
        };
        // What only shows when everything is put together: too many steps, orderlists that are too long.
        song.data().map_err(|e| at(1, e))?;
        Ok(song)
    }

    /// Always the same text for the same song.
    pub fn write(&self) -> String {
        let mut t = String::from("// Music and sound effects for the C64. ClockCycleIDE's tracker writes this file.\n(\n");
        let w = &mut t;
        let _ = writeln!(w, "    format: {FORMAT},");
        for (name, value) in [("title", &self.title), ("author", &self.author), ("released", &self.released)] {
            if !value.is_empty() {
                let _ = writeln!(w, "    {name}: {},", ron_string(value));
            }
        }
        let _ = writeln!(w, "    model: {:?},", self.model);
        let _ = writeln!(w, "    video: {:?},", self.video);
        if self.speed != 1 {
            let _ = writeln!(w, "    speed: {},", self.speed);
        }
        if let Some(a) = self.second_sid {
            let _ = writeln!(w, "    second_sid: 0x{a:04X},");
        }
        let _ = writeln!(w, "    hard_restart: (0x{:02X}, 0x{:02X}),", self.hard_restart.0, self.hard_restart.1);
        w.push_str("    tunes: [\n");
        for tune in &self.tunes {
            let _ = writeln!(w, "        (\n            name: \"{}\",\n            tempo: {},", tune.name, tune.tempo);
            if !tune.groove.is_empty() {
                let _ = writeln!(w, "            groove: [{}],", tune.groove.iter().map(|g| g.to_string()).collect::<Vec<_>>().join(", "));
            }
            w.push_str("            voices: [\n");
            for v in &tune.voices {
                let _ = writeln!(w, "                \"{}\",", orders_text(v));
            }
            w.push_str("            ],\n        ),\n");
        }
        w.push_str("    ],\n    instruments: [\n");
        let list = |steps: Vec<String>| steps.iter().map(|s| format!("\"{s}\"")).collect::<Vec<_>>().join(", ");
        for (n, i) in self.instruments.iter().enumerate() {
            let _ = writeln!(w, "        ( // {:02X}", n + 1);
            let _ = writeln!(w, "            name: \"{}\",", i.name);
            let _ = writeln!(w, "            attack_decay: 0x{:02X},", i.attack_decay);
            let _ = writeln!(w, "            sustain_release: 0x{:02X},", i.sustain_release);
            let _ = writeln!(w, "            gate: {},", i.gate);
            let _ = writeln!(w, "            hard_restart: {},", i.hard_restart);
            if i.first_wave != 0 {
                let _ = writeln!(w, "            first_wave: 0x{:02X},", i.first_wave);
            }
            let _ = writeln!(w, "            wave: [{}],", list(i.wave.iter().map(WaveStep::text).collect()));
            let _ = writeln!(w, "            pulse: [{}],", list(i.pulse.iter().map(PulseStep::text).collect()));
            let _ = writeln!(w, "            filter: [{}],", list(i.filter.iter().map(FilterStep::text).collect()));
            let v = i.vibrato;
            let _ = writeln!(w, "            vibrato: (delay: {}, speed: {}, depth: {}),", v.delay, v.speed, v.depth);
            w.push_str("        ),\n");
        }
        w.push_str("    ],\n    patterns: [\n");
        for (n, p) in self.patterns.iter().enumerate() {
            let _ = writeln!(w, "        [ // {n:02X}");
            for r in p {
                let _ = writeln!(w, "            \"{}\",", r.text());
            }
            w.push_str("        ],\n");
        }
        w.push_str("    ],\n");
        if !self.effects.is_empty() {
            w.push_str("    effects: [\n");
            for e in &self.effects {
                let _ = writeln!(w, "        (\n            name: \"{}\",", e.name);
                let _ = writeln!(w, "            attack_decay: 0x{:02X},\n            sustain_release: 0x{:02X},", e.attack_decay, e.sustain_release);
                let _ = writeln!(w, "            voice: {},\n            priority: {},\n            steps: [", e.voice, e.priority);
                for s in &e.steps {
                    let _ = writeln!(w, "                \"{}\",", s.text());
                }
                w.push_str("            ],\n        ),\n");
            }
            w.push_str("    ],\n");
        }
        w.push_str(")\n");
        t
    }
}

/// A wave step's pitch for the player: $80 stays, $81 to $DF a note, else semitones up or down (7 bits).
fn pitch_byte(pitch: &Pitch) -> u8 {
    match pitch {
        Pitch::Keep => 0x80,
        Pitch::Relative(r) if *r < 0 => (*r as u8) & 0x7F,
        Pitch::Relative(r) => *r as u8,
        Pitch::Absolute(n) => 0x80 | n,
    }
}

/// Where a program goes in a table: where it already stands, also within or at the end of others, or at the end.
/// `encode` gives its rows for a start, since loops point to places in the table.
fn place<R: PartialEq + Copy>(table: &mut Vec<R>, encode: impl Fn(usize) -> Vec<R>) -> usize {
    for start in 1..table.len() {
        let rows = encode(start);
        if table.get(start..start + rows.len()) == Some(&rows[..]) {
            return start;
        }
    }
    let start = table.len();
    let rows = encode(start);
    table.extend(rows);
    start
}

/// [`place`] in the first of the pages where the rows fit, as an index of at most [`TABLE`]: the page and the start.
fn place_paged<R: PartialEq + Copy>(pages: &mut [Vec<R>], encode: impl Fn(usize) -> Vec<R>) -> Option<(u8, usize)> {
    for (n, page) in pages.iter_mut().enumerate() {
        let mut tried = page.clone();
        let start = place(&mut tried, &encode);
        if tried.len() <= TABLE + 1 {
            *page = tried;
            return Some((n as u8, start));
        }
    }
    None
}

/// A string as RON writes it: quotes, and \\ and \" inside.
fn ron_string(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

// --- for the player ---------------------------------------------------------------------------------------------

/// For each tune and voice, where each entry of the orderlist is in its bytes.
type Offsets = Vec<Vec<Vec<usize>>>;

/// The player with a song, ready for the C64's memory at [`ADDRESS`].
#[derive(Clone, Debug)]
pub struct Compiled {
    pub bytes: Vec<u8>,
    /// The player's labels: where its variables are, for the tracker's display.
    pub labels: std::collections::HashMap<String, u16>,
    /// For each pattern, where each of its rows begins in memory; with rests, several rows begin at the same place.
    pub rows: Vec<Vec<u16>>,
    /// For each tune and voice, the orderlist's entries: where in its bytes, and their number in the song file.
    pub orders: Vec<Vec<Vec<(usize, usize)>>>,
    /// Bytes of the player itself; the rest is the song.
    pub player: usize,
    /// Calls of play in each frame.
    pub speed: u8,
    /// Where voices 4 to 6 are, if there is a second SID.
    pub second_sid: Option<u16>,
}

impl Compiled {
    pub fn label(&self, name: &str) -> u16 {
        self.labels.get(name).copied().unwrap_or_else(|| panic!("the player has no {name}"))
    }
    pub fn init(&self) -> u16 {
        ADDRESS
    }
    pub fn play(&self) -> u16 {
        ADDRESS + 3
    }
    /// 3 voices, or 6 with a second SID.
    pub fn voices(&self) -> usize {
        voices_of(self.second_sid)
    }

    /// The entry of the song file for a place in the orderlist's bytes.
    pub fn entry(&self, tune: usize, voice: usize, offset: usize) -> Option<usize> {
        self.orders.get(tune)?[voice].iter().find(|(o, _)| *o == offset).map(|(_, e)| *e)
    }
}

impl Song {
    /// The song's tables as the player's assembly text.
    fn data(&self) -> Result<(String, Offsets), String> {
        let mut s = String::new();
        let w = &mut s;
        let bytes = |w: &mut String, label: &str, b: &[u8]| {
            let _ = writeln!(w, "{label}:");
            for chunk in b.chunks(16) {
                let _ = writeln!(w, "        .byte {}", chunk.iter().map(|x| format!("${x:02x}")).collect::<Vec<_>>().join(", "));
            }
            if b.is_empty() {
                let _ = writeln!(w, "        .byte 0");
            }
        };
        let _ = writeln!(
            w,
            "songs = {}\neffects = {}\nhr_ad = ${:02x}\nhr_sr = ${:02x}\nsongspeed = {}\nciatimer = {}",
            self.tunes.len(),
            self.effects.len(),
            self.hard_restart.0,
            self.hard_restart.1,
            self.speed,
            self.video.frame() / self.speed.max(1) as u32 - 1,
        );
        bytes(w, "songtempo", &self.tunes.iter().map(|t| t.tempo).collect::<Vec<_>>());
        // Each tune's groove: where it is in `grooves`, whose first byte is 0 for the tunes without one.
        let mut grooves = vec![0u8];
        let mut at_groove = vec![];
        for t in &self.tunes {
            if t.groove.is_empty() {
                at_groove.push(0);
            } else {
                at_groove.push(grooves.len() as u8);
                grooves.push(t.groove.len() as u8);
                grooves.extend(&t.groove);
            }
        }
        bytes(w, "songgroove", &at_groove);
        bytes(w, "grooves", &grooves);
        let order_labels: Vec<String> = (0..self.voices()).flat_map(|v| (0..self.tunes.len()).map(move |s| format!("o_{v}_{s}"))).collect();
        let _ = writeln!(w, "songorder_lo: .byte {}", order_labels.iter().map(|l| format!("<{l}")).collect::<Vec<_>>().join(", "));
        let _ = writeln!(w, "songorder_hi: .byte {}", order_labels.iter().map(|l| format!(">{l}")).collect::<Vec<_>>().join(", "));
        let mut offsets: Offsets = vec![vec![vec![]; self.voices()]; self.tunes.len()];
        for v in 0..self.voices() {
            for (n, t) in self.tunes.iter().enumerate() {
                let mut b = vec![];
                let mut at = vec![];
                for o in &t.voices[v] {
                    at.push(b.len());
                    match o {
                        // 128 and above: $C0 to $FD, after the transpositions.
                        Order::Pattern(p) => b.push(if *p < 0x80 { *p } else { *p + 0x40 }),
                        Order::Transpose(x) => b.push((0xA0 + *x as i16) as u8),
                        Order::Loop(_) | Order::End => {}
                    }
                }
                match t.voices[v].last() {
                    Some(Order::End) => b.push(0xFE),
                    Some(Order::Loop(to)) => b.extend([0xFF, at[*to] as u8]),
                    _ => b.extend([0xFF, 0]),
                }
                if b.len() > 255 {
                    return Err(cc_lang::t!("{}, voice {}: the orderlist is too long", t.name, v + 1));
                }
                bytes(w, &format!("o_{v}_{n}"), &b);
                offsets[n][v] = at;
            }
        }
        let _ = writeln!(w, "patt_lo: .byte {}", (0..self.patterns.len()).map(|p| format!("<p_{p}")).collect::<Vec<_>>().join(", "));
        let _ = writeln!(w, "patt_hi: .byte {}", (0..self.patterns.len()).map(|p| format!(">p_{p}")).collect::<Vec<_>>().join(", "));
        for (n, p) in self.patterns.iter().enumerate() {
            bytes(w, &format!("p_{n}"), &pattern_bytes(p).0);
        }
        // The instruments' tables. Entry 0 means none. Steps that are already there, also as the end of another
        // instrument's program, are used again: GoatTracker's songs share theirs.
        let mut waves: [Vec<[u8; 2]>; 2] = [vec![[0, 0]], vec![[0, 0]]];
        let mut pulse: Vec<[u8; 3]> = vec![[0, 0, 0]];
        let mut filter: Vec<[u8; 3]> = vec![[0, 0, 0]];
        let mut columns: [Vec<u8>; 11] = Default::default();
        for c in &mut columns {
            c.push(0);
        }
        for i in &self.instruments {
            // Without a wave program the waveform stays: for command D, which starts an instrument's programs.
            let (page, start) = if i.wave.is_empty() {
                (0, 0)
            } else {
                place_paged(&mut waves, |start| {
                    let mut out: Vec<[u8; 2]> = i
                        .wave
                        .iter()
                        .map(|s| match s {
                            // 01 to 0F are waits in the player: E0 to EF write those waveforms.
                            WaveStep::Step { wave, pitch } => [
                                match wave.unwrap_or(0) {
                                    w @ 0x01..=0x0F => 0xE0 | w,
                                    w => w,
                                },
                                pitch_byte(pitch),
                            ],
                            WaveStep::Wait { frames, pitch } => [*frames, pitch_byte(pitch)],
                            WaveStep::Loop(n) => [0xFF, (start + n) as u8],
                        })
                        .collect();
                    if !matches!(i.wave.last(), Some(WaveStep::Loop(_))) {
                        out.push([0xFF, 0]);
                    }
                    out
                })
                .ok_or_else(|| cc_lang::t!("the instruments have more different steps in their wave tables together than ours can have, {}", 2 * TABLE))?
            };
            let pulse_start = if i.pulse.is_empty() {
                0
            } else {
                place(&mut pulse, |start| {
                    let mut out: Vec<[u8; 3]> = i
                        .pulse
                        .iter()
                        .map(|s| match s {
                            PulseStep::Set(v) => [0x80, (v >> 8) as u8, *v as u8],
                            PulseStep::Sweep { speed, frames } => [*frames, *speed as u8, 0],
                            PulseStep::Loop(n) => [0xFF, (start + n) as u8, 0],
                        })
                        .collect();
                    if !matches!(i.pulse.last(), Some(PulseStep::Loop(_))) {
                        out.push([0xFF, 0, 0]);
                    }
                    out
                })
            };
            let filter_start = if i.filter.is_empty() {
                0
            } else {
                place(&mut filter, |start| {
                    let mut out: Vec<[u8; 3]> = i
                        .filter
                        .iter()
                        .map(|s| match s {
                            FilterStep::Set { kind, cutoff, resonance, voices } => [0x80 | kind << 4, *cutoff, resonance << 4 | voices],
                            FilterStep::Sweep { speed, frames } => [*frames, *speed as u8, 0],
                            FilterStep::Cutoff(c) => [0x00, *c, 0],
                            FilterStep::Loop(n) => [0xFF, (start + n) as u8, 0],
                        })
                        .collect();
                    if !matches!(i.filter.last(), Some(FilterStep::Loop(_))) {
                        out.push([0xFF, 0, 0]);
                    }
                    out
                })
            };
            for (name, n) in [(cc_lang::t!("pulse tables"), pulse.len()), (cc_lang::t!("filter tables"), filter.len())] {
                if n > TABLE + 1 {
                    return Err(cc_lang::t!("the instruments have {} different steps in their {name} together; ours can have {TABLE}", n - 1));
                }
            }
            let v = i.vibrato;
            for (c, x) in columns.iter_mut().zip([
                i.attack_decay,
                i.sustain_release,
                start as u8,
                pulse_start as u8,
                filter_start as u8,
                v.delay,
                v.speed,
                v.depth,
                i.gate | if i.hard_restart { 0x80 } else { 0 },
                i.first_wave,
                page,
            ]) {
                c.push(x);
            }
        }
        let column = |t: &[[u8; 3]], k: usize| t.iter().map(|r| r[k]).collect::<Vec<u8>>();
        let [wave, wave2] = &waves;
        let (wave_w, wave_n): (Vec<u8>, Vec<u8>) = wave.iter().map(|r| (r[0], r[1])).unzip();
        let (pulse_k, pulse_a, pulse_b) = (column(&pulse, 0), column(&pulse, 1), column(&pulse, 2));
        let (filter_k, filter_a, filter_b) = (column(&filter, 0), column(&filter, 1), column(&filter, 2));
        for (name, c) in
            ["i_ad", "i_sr", "i_wave", "i_pulse", "i_filter", "i_vdelay", "i_vspeed", "i_vdepth", "i_gate", "i_first", "i_wpage"].iter().zip(&columns)
        {
            bytes(w, name, c);
        }
        // The second page only if it is needed; else its names are the first one's.
        if wave2.len() > 1 {
            let (w2, n2): (Vec<u8>, Vec<u8>) = wave2.iter().map(|r| (r[0], r[1])).unzip();
            bytes(w, "wave_w2", &w2);
            bytes(w, "wave_n2", &n2);
        } else {
            let _ = writeln!(w, "wave_w2 = wave_w\nwave_n2 = wave_n");
        }
        for (name, c) in [
            ("wave_w", &wave_w),
            ("wave_n", &wave_n),
            ("pulse_k", &pulse_k),
            ("pulse_a", &pulse_a),
            ("pulse_b", &pulse_b),
            ("filter_k", &filter_k),
            ("filter_a", &filter_a),
            ("filter_b", &filter_b),
        ] {
            bytes(w, name, c);
        }
        let freqs: Vec<u16> = (0..NOTES).map(|n| frequency(n, self.video)).collect();
        bytes(w, "freq_lo", &freqs.iter().map(|f| *f as u8).collect::<Vec<_>>());
        bytes(w, "freq_hi", &freqs.iter().map(|f| (f >> 8) as u8).collect::<Vec<_>>());
        let fx = |f: fn(&Effect) -> String| -> String {
            if self.effects.is_empty() { "0".into() } else { self.effects.iter().map(f).collect::<Vec<_>>().join(", ") }
        };
        let mut names = vec![];
        for (n, _) in self.effects.iter().enumerate() {
            names.push(format!("fx_{n}"));
        }
        let _ =
            writeln!(w, "fx_lo: .byte {}", if names.is_empty() { "0".into() } else { names.iter().map(|n| format!("<{n}")).collect::<Vec<_>>().join(", ") });
        let _ =
            writeln!(w, "fx_hi: .byte {}", if names.is_empty() { "0".into() } else { names.iter().map(|n| format!(">{n}")).collect::<Vec<_>>().join(", ") });
        let _ = writeln!(w, "fx_ad: .byte {}", fx(|e| e.attack_decay.to_string()));
        let _ = writeln!(w, "fx_sr: .byte {}", fx(|e| e.sustain_release.to_string()));
        let _ = writeln!(w, "fx_prio: .byte {}", fx(|e| e.priority.to_string()));
        let _ = writeln!(w, "fx_voice: .byte {}", fx(|e| (e.voice - 1).to_string()));
        for (n, e) in self.effects.iter().enumerate() {
            let mut b: Vec<u8> = e.steps.iter().flat_map(|s| [s.wave, s.frequency as u8, (s.frequency >> 8) as u8, s.pulse]).collect();
            b.push(0xFF);
            bytes(w, &format!("fx_{n}"), &b);
        }
        Ok((s, offsets))
    }

    /// The player and the song for $A000. `start`: the tune is played from here on, the place in each voice's orderlist
    /// (each voice's own entries from 0); for the tracker's "play from here".
    pub fn compile(&self, start: Option<&[usize]>) -> Result<Compiled, String> {
        // For each tune and voice, the entry of the song file for each entry played.
        let mut from: Vec<Vec<Vec<usize>>> = self.tunes.iter().map(|t| t.voices.iter().map(|v| (0..v.len()).collect()).collect()).collect();
        let song = match start {
            None => self.clone(),
            Some(at) => {
                let mut s = self.clone();
                for (t, map) in s.tunes.iter_mut().zip(&mut from) {
                    for (v, orders) in t.voices.iter_mut().enumerate() {
                        // The transposes before the place still count.
                        let from = at.get(v).copied().unwrap_or(0).min(orders.len() - 1);
                        let before: Option<i8> = orders[..from].iter().rev().find_map(|o| if let Order::Transpose(t) = o { Some(*t) } else { None });
                        let mut rest: Vec<Order> = orders[from..].to_vec();
                        let shift = from - usize::from(before.is_some());
                        if let Some(t) = before {
                            rest.insert(0, Order::Transpose(t));
                        }
                        let last = rest.len().saturating_sub(2);
                        if let Some(Order::Loop(n)) = rest.last_mut() {
                            *n = n.saturating_sub(shift).min(last);
                        }
                        if rest.iter().any(|o| matches!(o, Order::Pattern(_))) {
                            map[v] = (0..rest.len()).map(|i| if before.is_some() { (from + i).saturating_sub(1) } else { from + i }).collect();
                            *orders = rest;
                        }
                    }
                }
                s
            }
        };
        let (data, offsets) = song.data()?;
        let source =
            format!("{PLAYER}\n; --- the song -------------------------------------------------------------------------------------------------\n{data}");
        // Constants that the player's layout depends on, known before its first pass.
        let defined = [("voices", self.voices() as u16), ("sid2", self.second_sid.unwrap_or(0xD420))];
        let p = cc_6502::asm::assemble(&source, ADDRESS, &defined).map_err(|e| cc_lang::t!("the player: {e}"))?;
        // Up to the chips at $D000. Above $C000 the SDK keeps its screen when there are sprites or pictures: the memory
        // map says so.
        if ADDRESS as usize + p.bytes.len() > 0xD000 {
            return Err(cc_lang::t!("the song and its player are {} bytes; from $A000 to $CFFF there is room for 12288", p.bytes.len()));
        }
        let rows = self
            .patterns
            .iter()
            .enumerate()
            .map(|(n, pat)| {
                let base = p.label(&format!("p_{n}"));
                pattern_bytes(pat).1.iter().map(|o| base + *o as u16).collect()
            })
            .collect();
        let orders = offsets
            .iter()
            .zip(&from)
            .map(|(voices, map)| voices.iter().zip(map).map(|(offsets, entries)| offsets.iter().zip(entries).map(|(o, e)| (*o, *e)).collect()).collect())
            .collect();
        let player = (p.label("songtempo") - ADDRESS) as usize;
        Ok(Compiled { bytes: p.bytes, labels: p.labels, rows, orders, player, speed: self.speed, second_sid: self.second_sid })
    }
}

impl Song {
    /// A PSID file (version 2, "v2NG") with the player and the song: for SID players on the PC and the C64. Its name is the
    /// song's title, or the first tune's.
    pub fn psid(&self) -> Result<Vec<u8>, String> {
        self.psid_file(self.tunes.len() as u16, true)
    }

    /// The PSID file for the SDK's `SidTune::new`, which the generated code uses for multispeed: 256 tunes, so that
    /// a sound effect can start the player in silence with tune 255. Version 2 also with a second SID, which the SDK
    /// would refuse: our player writes there by itself.
    pub fn psid_for_program(&self) -> Result<Vec<u8>, String> {
        self.psid_file(256, false)
    }

    /// `second`: version 3 says where a second SID is, for players of SID files.
    fn psid_file(&self, songs: u16, second: bool) -> Result<Vec<u8>, String> {
        let c = self.compile(None)?;
        let mut h = vec![0u8; 0x7C];
        h[..4].copy_from_slice(b"PSID");
        let word = |h: &mut Vec<u8>, at: usize, v: u16| h[at..at + 2].copy_from_slice(&v.to_be_bytes());
        let v3 = second && self.second_sid.is_some();
        word(&mut h, 0x04, if v3 { 3 } else { 2 });
        word(&mut h, 0x06, 0x7C);
        // The load address: the data's first two bytes.
        word(&mut h, 0x08, 0);
        word(&mut h, 0x0A, c.init());
        word(&mut h, 0x0C, c.play());
        word(&mut h, 0x0E, songs);
        word(&mut h, 0x10, 1);
        // 0x12: each tune once a frame, at 50 or 60 Hz; with multispeed all as fast as the timer that init sets (bit 0
        // is tune 1, tunes after 32 take bit 31).
        if self.speed > 1 {
            h[0x12..0x16].fill(0xFF);
        }
        // Texts in ISO 8859-1.
        let text = |h: &mut Vec<u8>, at: usize, t: &str| {
            for (i, c) in t.chars().filter(|c| (*c as u32) < 256 && !c.is_control()).take(32).enumerate() {
                h[at + i] = c as u8;
            }
        };
        let title = if self.title.is_empty() { &self.tunes[0].name } else { &self.title };
        text(&mut h, 0x16, title);
        text(&mut h, 0x36, &self.author);
        text(&mut h, 0x56, &self.released);
        let clock: u16 = if self.video == Video::Pal { 1 } else { 2 };
        let chip: u16 = if self.model == Model::Mos6581 { 1 } else { 2 };
        // The second SID is of the same model.
        word(&mut h, 0x76, clock << 2 | chip << 4 | if v3 { chip << 6 } else { 0 });
        // Free for a player of the file: $0400 to $9FFF. The tune only takes $A000 on, and $FB to $FD.
        (h[0x78], h[0x79]) = (0x04, 0x9C);
        if v3 && let Some(a) = self.second_sid {
            h[0x7A] = (a >> 4) as u8;
        }
        h.extend_from_slice(&ADDRESS.to_le_bytes());
        h.extend_from_slice(&c.bytes);
        Ok(h)
    }

    /// A program for the C64 that plays the song on its own: LOAD and RUN. Keys 1 to 9 choose the tune.
    pub fn prg(&self) -> Result<Vec<u8>, String> {
        let c = self.compile(None)?;
        // The C64's characters after a reset: capitals, digits and signs as in ASCII.
        let petscii = |t: &str| -> Vec<u8> {
            t.chars().map(|c| c.to_ascii_uppercase()).map(|c| if (' '..='Z').contains(&c) && c != '\\' { c as u8 } else { b'?' }).take(39).collect()
        };
        let mut text = vec![0x93, 0x05, 0x0D];
        let title = if self.title.is_empty() { &self.tunes[0].name } else { &self.title };
        for line in [title.as_str(), &self.author, &self.released] {
            if !line.is_empty() {
                text.extend(petscii(line));
                text.push(0x0D);
            }
        }
        if self.tunes.len() > 1 {
            text.push(0x0D);
            text.extend(petscii(&format!("KEYS 1 TO {}: THE TUNES", self.tunes.len().min(9))));
            text.push(0x0D);
        }
        let bytes = text.iter().map(|b| b.to_string()).collect::<Vec<_>>().join(", ");
        let source = format!("{STANDALONE}\ntext:   .byte {bytes}\ntext_end:\ndata:\n");
        let p = cc_6502::asm::assemble(
            &source,
            0x0801,
            &[("song_len", c.bytes.len() as u16), ("songs", self.tunes.len().min(9) as u16), ("songspeed", self.speed as u16)],
        )
        .map_err(|e| cc_lang::t!("the program around the player: {e}"))?;
        if 0x0801 + p.bytes.len() + c.bytes.len() > ADDRESS as usize {
            return Err(cc_lang::t!("the program and the song don't fit below $A000, where the song goes"));
        }
        let mut out = 0x0801u16.to_le_bytes().to_vec();
        out.extend(p.bytes);
        out.extend(&c.bytes);
        Ok(out)
    }
}

/// A pattern for the player, and where each row begins in it.
fn pattern_bytes(rows: &[Row]) -> (Vec<u8>, Vec<usize>) {
    let mut b = vec![];
    let mut starts = vec![];
    let mut i = 0;
    while i < rows.len() {
        let r = rows[i];
        starts.push(b.len());
        if r.instrument != 0 && r.note != Note::None {
            b.push(0x80 | r.instrument);
        }
        if let Some((c, v)) = r.command {
            b.extend([0xC0 | c, v]);
        }
        match r.note {
            Note::On(n) => b.push(n),
            Note::Off => b.push(0x60),
            Note::Gate => b.push(0x7F),
            Note::None => {
                // Empty rows after it are one rest, up to 30 rows: $7F is +++.
                let mut n = 1;
                while r.command.is_none() && i + n < rows.len() && n < 30 && rows[i + n].is_empty() {
                    starts.push(starts[starts.len() - 1]);
                    n += 1;
                }
                b.push(0x60 + n as u8);
                i += n - 1;
            }
        }
        i += 1;
    }
    b.push(0xFF);
    (b, starts)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    #[test]
    fn there_and_back() {
        let s = Song::new();
        let t = s.write();
        let again = Song::read(&t).unwrap_or_else(|e| panic!("{e:?}\n{t}"));
        assert_eq!(again, s);
        assert_eq!(again.write(), t);
        assert_eq!(Song::read("").unwrap(), s);
    }

    #[test]
    fn rows_and_steps() {
        for t in ["C-4 01 ...", "... .. ...", "=== .. 3FF", "B-7 3F 0A0", "C#0 .. ..."] {
            assert_eq!(Row::parse(t).unwrap().text(), t);
        }
        assert!(Row::parse("H-4 01 ...").is_err() && Row::parse("C-8 .. ...").is_err() && Row::parse("C-4 40 ...").is_err());
        for t in ["41 +0", ".. -12", "81 C-7", "41 =", "wait 3 +12", "wait 15 =", "08 =", "loop 0"] {
            assert_eq!(WaveStep::parse(t, 2).unwrap().text(), t);
        }
        assert!(
            WaveStep::parse("loop 3", 2).is_err()
                && WaveStep::parse("wait 0 =", 2).is_err()
                && WaveStep::parse("wait 16 =", 2).is_err()
                && WaveStep::parse("E1 =", 2).is_err()
        );
        for t in ["set 800", "sweep +20 30", "sweep -128 127", "loop 1"] {
            assert_eq!(PulseStep::parse(t, 2).unwrap().text(), t);
        }
        for t in ["set low 80 F 1", "set low+high 00 0 7", "set off FF 0 0", "sweep -2 40"] {
            assert_eq!(FilterStep::parse(t, 2).unwrap().text(), t);
        }
        assert_eq!(parse_orders("00 +5 01 loop 1").unwrap(), [Order::Pattern(0), Order::Transpose(5), Order::Pattern(1), Order::Loop(1)]);
        assert!(parse_orders("00 loop 1").is_err() && parse_orders("+5").is_err() && parse_orders("end 00").is_err() && parse_orders("00 +3 loop 1").is_err());
    }

    #[test]
    fn mistakes_have_a_place() {
        let t = Song::new().write();
        let bad = t.replacen("\"E-4 01 ...\"", "\"E-4 09 ...\"", 1);
        let e = Song::read(&bad).unwrap_err();
        let line = bad.lines().position(|l| l.contains("E-4 09")).unwrap() + 1;
        assert_eq!((e.line, e.text.as_str()), (line, "pattern 00, row 00: there is no instrument 09"));
        let bad = t.replacen("\"set 400\"", "\"set 4000\"", 1);
        let e = Song::read(&bad).unwrap_err();
        assert!(e.text.starts_with("LEAD: pulse 0: 4000"), "{e:?}");
        assert_eq!(e.line, bad.lines().position(|l| l.contains("\"LEAD\"")).unwrap() + 1);
    }

    #[test]
    fn rests_are_packed() {
        let rows: Vec<Row> =
            ["C-4 01 ...", "... .. ...", "... .. ...", "=== .. ...", "... .. 105", "... .. ..."].iter().map(|r| Row::parse(r).unwrap()).collect();
        let (b, starts) = pattern_bytes(&rows);
        assert_eq!(b, [0x81, 48, 0x62, 0x60, 0xC1, 0x05, 0x61, 0x61, 0xFF]);
        assert_eq!(starts, [0, 2, 2, 3, 4, 7]);
    }

    #[test]
    fn psid() {
        let mut song = Song::new();
        let f = song.psid().unwrap();
        assert_eq!(&f[0x16..0x1C], b"TITLE\0", "the first tune's name");
        (song.title, song.author, song.released) = ("A TUNE OF OURS".into(), "Jürgen".into(), "2026 ClockCycleIDE".into());
        let f = song.psid().unwrap();
        assert_eq!(&f[..8], b"PSID\x00\x02\x00\x7C");
        assert_eq!(&f[0x0A..0x10], [0xA0, 0x00, 0xA0, 0x03, 0x00, 0x01]);
        assert_eq!(&f[0x16..0x24], b"A TUNE OF OURS");
        assert_eq!(&f[0x36..0x3C], b"J\xFCrgen");
        assert_eq!(&f[0x56..0x68], b"2026 ClockCycleIDE");
        assert_eq!(&f[0x76..0x7A], [0x00, 0x14, 0x04, 0x9C]);
        assert_eq!(&f[0x7C..0x81], [0x00, 0xA0, 0x4C, 0x19, 0xA0]);
    }

    #[test]
    fn a_program_of_its_own() {
        let mut song = Song::new();
        song.title = "Über alles".into();
        let p = song.prg().unwrap();
        let c = song.compile(None).unwrap();
        // LOAD"…",8 puts it at $0801: 10 SYS2061.
        assert_eq!(&p[..2], [0x01, 0x08]);
        assert_eq!(&p[6..11], b"\x9e2061");
        assert!(p.ends_with(&c.bytes));
        // It runs up to the loop that waits for keys: the KERNAL's routines only return here.
        let mut m = cc_sid::Machine::new(cc_sid::Model::Mos6581, cc_sid::Video::Pal, 44100);
        m.load(0x0801, &p[2..]);
        m.ram[0xFFD2] = 0x60;
        m.ram[0xFFE4] = 0x60;
        assert!(m.call(0x080D, 0, 0, 0, 0, 2_000_000).is_none(), "it waits for keys");
        // The song at $A000; only the player's state changed, as it plays.
        let state = (c.label("state") - ADDRESS) as usize..(c.label("state_end") - ADDRESS) as usize;
        let differs = (0..c.bytes.len()).filter(|i| m.ram[0xA000 + i] != c.bytes[*i] && !state.contains(i)).count();
        assert_eq!(differs, 0, "the song at $A000");
        assert_eq!(m.ram[0x01], 0x36, "BASIC's ROM switched off");
        let irq = u16::from_le_bytes([m.ram[0x314], m.ram[0x315]]);
        assert!((0x080D..0x0A00).contains(&irq), "{irq:04X}");
        assert_eq!(m.ram[c.label("volume") as usize], 15, "the player's init ran");
        // The title in capitals, what the C64 can't show as ?.
        let text = String::from_utf8_lossy(&p);
        assert!(text.contains("?BER ALLES\r"), "{text}");
    }

    #[test]
    fn it_assembles() {
        let c = Song::new().compile(None).unwrap();
        assert_eq!(&c.bytes[..3], [0x4C, 0x19, 0xA0]);
        assert_eq!(c.label("req_fx"), 0xA009);
        assert_eq!(c.label("jam_voice"), 0xA00C);
        assert!(c.bytes.len() < 4096, "{}", c.bytes.len());
        assert_eq!(c.rows[0].len(), 16);
        assert!(c.player > 1000 && c.player < c.bytes.len(), "{}", c.player);
        // Voice 1: 00 00 -2 00 +0 00 loop 0; the entries are where their bytes are.
        assert_eq!(c.orders[0][0], [(0, 0), (1, 1), (2, 2), (3, 3), (4, 4), (5, 5), (6, 6)]);
        assert_eq!(c.entry(0, 0, 3), Some(3));
        // From the 4th entry on: the transpose before it still counts.
        let c = Song::new().compile(Some(&[3, 0, 0])).unwrap();
        assert_eq!(c.orders[0][0], [(0, 2), (1, 3), (2, 4), (3, 5), (4, 6)]);
    }

    /// The player in the emulator: what it writes to the SID, frame by frame.
    struct Run {
        m: cc_sid::Machine,
        c: Compiled,
        /// For each frame the SID's registers after it, and the cycles of play.
        frames: Vec<([u8; 64], u32)>,
    }

    impl Run {
        fn new(song: &Song) -> Run {
            let c = song.compile(None).unwrap();
            let mut m = cc_sid::Machine::new(cc_sid::Model::Mos6581, cc_sid::Video::Pal, 44_100);
            m.set_second(song.second_sid);
            m.load(ADDRESS, &c.bytes);
            m.call(c.init(), 0, 0, 0, 0, 100_000).expect("init returns");
            Run { m, c, frames: vec![] }
        }

        /// Frames, each with as many calls as the song's speed.
        fn play(&mut self, frames: usize) {
            let part = 19_656 / self.c.speed as u32;
            for _ in 0..frames {
                let mut cycles = 0;
                for _ in 0..self.c.speed {
                    cycles += self.m.call(self.c.play(), 0, 0, 0, 0, part).expect("play returns within its part of the frame");
                }
                self.m.writes.clear();
                self.frames.push((self.m.registers, cycles));
            }
        }

        fn freq(&self, frame: usize, voice: usize) -> u16 {
            let r = &self.frames[frame].0;
            u16::from_le_bytes([r[voice * 7], r[voice * 7 + 1]])
        }

        fn control(&self, frame: usize, voice: usize) -> u8 {
            self.frames[frame].0[voice * 7 + 4]
        }
    }

    #[test]
    fn the_player_plays() {
        let song = Song::new();
        let note = |n: &str| frequency(parse_note(n).unwrap(), Video::Pal);
        let mut r = Run::new(&song);
        r.play(200);
        // Row 0: E-4 on voice 1, the bass an octave up in its first frame, the drum's noise.
        assert_eq!(r.freq(0, 0), note("E-4"));
        assert_eq!(r.control(0, 0), 0x41);
        assert_eq!((r.freq(0, 1), r.freq(1, 1)), (note("A-2"), note("A-1")));
        assert_eq!((r.control(0, 2), r.control(1, 2), r.freq(0, 2)), (0x81, 0x41, note("C-7")));
        assert_eq!(r.frames[0].0[24], 0x0F, "the volume");
        // Tempo 6: G-4 two rows later. Hard restart 2 frames before it: the gate off, the envelope 0.
        // (The vibrato begins after 10 frames.)
        assert_eq!((r.freq(9, 0), r.freq(12, 0)), (note("E-4"), note("G-4")));
        assert_eq!(r.control(9, 0), 0x41);
        assert_eq!((r.control(10, 0), r.control(11, 0), r.frames[10].0[5], r.frames[10].0[6]), (0x40, 0x40, 0, 0));
        assert_eq!((r.control(12, 0), r.frames[12].0[5], r.frames[12].0[6]), (0x41, 0x09, 0xA0));
        // The pulse sweeps; the vibrato begins after 10 frames.
        let pulse = |f: usize| u16::from_le_bytes([r.frames[f].0[2], r.frames[f].0[3]]);
        assert_eq!((pulse(0), pulse(1), pulse(2)), (0x400, 0x418, 0x430));
        assert_eq!(r.freq(24, 0), note("A-4"));
        // Its delay counts the frames between rows, as slides and vibrato run only in them.
        assert_eq!(r.freq(24 + 12, 0), note("A-4"));
        assert!((24 + 13..24 + 18).any(|f| r.freq(f, 0) != note("A-4")), "vibrato");
        // Key off in row 14: the gate goes off and stays so.
        assert_eq!(r.control(14 * 6 + 1, 0) & 1, 0);
        // The second time with -2: D-4.
        assert_eq!(r.freq(32 * 6 + 1, 0), note("D-4"));
        // Raster time: the most cycles in a frame.
        let most = r.frames.iter().map(|f| f.1).max().unwrap();
        assert!(most < 3000, "{most} cycles");
    }

    #[test]
    fn effects_borrow_a_voice() {
        let song = Song::new();
        let mut r = Run::new(&song);
        r.play(3);
        let req = r.c.label("req_fx");
        r.m.ram[req as usize] = 1;
        r.play(20);
        // One frame of silence on voice 3, then the coin's steps.
        assert_eq!((r.control(3, 2), r.frames[3].0[19], r.frames[3].0[20]), (0, 0, 0));
        assert_eq!((r.control(4, 2), r.freq(4, 2)), (0x11, frequency(parse_note("B-5").unwrap(), Video::Pal)));
        assert_eq!(r.freq(8, 2), frequency(parse_note("E-6").unwrap(), Video::Pal));
        assert_eq!(r.control(18, 2), 0x10);
        // Then the drum has its voice back.
        assert!([0x81, 0x41, 0x80, 0x40].contains(&(r.control(19, 2) & 0xFE)), "{:02X}", r.control(19, 2));
        assert_eq!(r.m.ram[req as usize], 0);
        // Voice 1 played all along.
        assert_eq!(r.freq(11 + 3, 0), frequency(parse_note("G-4").unwrap(), Video::Pal));
    }

    #[test]
    fn multispeed() {
        let mut fast = Song::new();
        fast.speed = 2;
        fast.tunes[0].tempo = 12;
        let text = fast.write();
        assert!(text.contains("    speed: 2,\n"), "{text}");
        assert_eq!(Song::read(&text).unwrap(), fast);
        assert!(!Song::new().write().contains("\n    speed:"), "1 isn't written");
        let e = Song::read(&text.replace("speed: 2,", "speed: 9,")).unwrap_err();
        assert!(e.text.contains("1 to 8"), "{e:?}");

        // init sets CIA 1's timer A to half a frame, and starts it.
        let mut r = Run::new(&fast);
        assert_eq!(u16::from_le_bytes([r.m.ram[0xDC04], r.m.ram[0xDC05]]), 19_656 / 2 - 1);
        assert_eq!(r.m.ram[0xDC0E], 0x11);
        assert_eq!(Run::new(&Song::new()).m.ram[0xDC0E], 0, "once a frame: the timer stays");
        // Rows of 12 calls, 2 a frame: the notes come in the same frames as with tempo 6 once a frame.
        r.play(40);
        let note = |n: &str| frequency(parse_note(n).unwrap(), Video::Pal);
        assert_eq!(r.freq(0, 0), note("E-4"));
        assert_eq!(r.freq(12, 0), note("G-4"));
        // The pulse table steps in each call: twice as far after 6 frames.
        let pulse = |r: &Run, f: usize| u16::from_le_bytes([r.frames[f].0[2], r.frames[f].0[3]]);
        let mut slow = Run::new(&Song::new());
        slow.play(40);
        assert_eq!(pulse(&r, 6) - pulse(&r, 0), 2 * (pulse(&slow, 6) - pulse(&slow, 0)));

        // A sound effect steps once a frame, as fast as at speed 1.
        let effect = |song: &Song| {
            let mut r = Run::new(song);
            r.m.call(r.c.init(), 0xFF, 0, 0, 0, 10_000).unwrap();
            r.m.ram[r.c.label("req_fx") as usize] = 1;
            r.play(20);
            (0..20).map(|f| (r.freq(f, 2), r.control(f, 2))).collect::<Vec<_>>()
        };
        assert_eq!(effect(&fast), effect(&Song::new()));

        // The SID file says so, and the generated code gives the SDK that file.
        let f = fast.psid().unwrap();
        assert_eq!(&f[0x12..0x16], [0xFF; 4]);
        assert_eq!(&Song::new().psid().unwrap()[0x12..0x16], [0; 4]);
        assert_eq!(&fast.psid_for_program().unwrap()[0x0E..0x10], [0x01, 0x00], "256 tunes");

        // The program of its own keeps CIA 1's interrupt.
        let p = fast.prg().unwrap();
        let mut m = cc_sid::Machine::new(cc_sid::Model::Mos6581, cc_sid::Video::Pal, 44100);
        m.load(0x0801, &p[2..]);
        m.ram[0xFFD2] = 0x60;
        m.ram[0xFFE4] = 0x60;
        assert!(m.call(0x080D, 0, 0, 0, 0, 2_000_000).is_none(), "it waits for keys");
        assert_eq!((m.ram[0xDC0D], m.ram[0xD01A]), (0, 0), "no raster interrupt, CIA 1's stays on");
    }

    #[test]
    fn two_sids() {
        let one = Song::new();
        let mut slow = Run::new(&one);
        slow.play(300);
        for address in [0xD420, 0xD500, 0xDE00] {
            // Voices 4 to 6 play what 1 to 3 do: the second SID's registers are the first one's, filter and volume too.
            let mut two = one.clone();
            two.second_sid = Some(address);
            let first = two.tunes[0].voices.clone();
            two.tunes[0].voices.extend(first);
            let text = two.write();
            assert!(text.contains(&format!("    second_sid: 0x{address:04X},\n")), "{text}");
            assert_eq!(Song::read(&text).unwrap(), two);
            let mut r = Run::new(&two);
            r.play(300);
            for f in 0..300 {
                assert_eq!(r.frames[f].0[..25], r.frames[f].0[32..57], "${address:04X}, frame {f}");
                assert_eq!(r.frames[f].0[..25], slow.frames[f].0[..25], "${address:04X}, frame {f}: the first SID as without the second");
            }
        }
        // An effect takes voice 3 of the first SID; the second one goes on.
        let mut two = one.clone();
        two.second_sid = Some(0xD420);
        let first = two.tunes[0].voices.clone();
        two.tunes[0].voices.extend(first);
        let mut r = Run::new(&two);
        r.play(3);
        r.m.ram[r.c.label("req_fx") as usize] = 1;
        r.play(10);
        assert_eq!(r.freq(8, 2), frequency(parse_note("E-6").unwrap(), Video::Pal));
        assert_ne!(r.frames[8].0[14..21], r.frames[8].0[32 + 14..32 + 21]);

        // Mistakes: a place where no SID can be, orderlists for 3 voices.
        let text = two.write();
        let e = Song::read(&text.replace("0xD420", "0xD410")).unwrap_err();
        assert!(e.text.contains("multiple of $20"), "{e:?}");
        let e = Song::read(&text.replace("    second_sid: 0xD420,\n", "")).unwrap_err();
        assert!(e.text.contains("each of the 3 voices"), "{e:?}");
        // The SID file says where the second SID is (version 3); the one for the SDK doesn't, which would refuse it.
        let f = two.psid().unwrap();
        assert_eq!((&f[..6], f[0x77], f[0x7A]), (&b"PSID\x00\x03"[..], 0x14 | 0x40, 0x42));
        let f = two.psid_for_program().unwrap();
        assert_eq!((f[5], f[0x7A]), (2, 0));
    }

    #[test]
    fn notes_to_try_instruments() {
        let mut r = Run::new(&Song::new());
        r.m.call(r.c.init(), 0xFF, 0, 0, 0, 10_000).unwrap();
        let (jam, ins, voice) = (r.c.label("req_jam"), r.c.label("jam_ins"), r.c.label("jam_voice"));
        r.m.ram[ins as usize] = 1;
        r.m.ram[voice as usize] = 1;
        r.m.ram[jam as usize] = parse_note("C-5").unwrap() + 1;
        r.play(2);
        assert_eq!((r.freq(0, 1), r.control(0, 1)), (frequency(parse_note("C-5").unwrap(), Video::Pal), 0x41));
        assert_eq!(r.control(0, 0) & 0xF0, 0, "voice 1 is silent");
        r.m.ram[jam as usize] = 0xFF;
        r.play(1);
        assert_eq!(r.control(2, 1), 0x40);
    }

    #[test]
    fn first_frame_and_cutoff() {
        let mut song = Song::new();
        song.instruments[0].first_wave = 0x09;
        song.instruments[0].filter = vec![FilterStep::Set { kind: 1, cutoff: 0x20, resonance: 4, voices: 1 }, FilterStep::Cutoff(0x60)];
        song.instruments[1].first_wave = 0xFF;
        let mut r = Run::new(&song);
        r.play(3);
        // Voice 1: test bit and gate first, then the wave table.
        assert_eq!((r.control(0, 0), r.control(1, 0)), (0x09, 0x41));
        // Voice 2: the waveform stays, with the gate: before the first note it is 0.
        assert_eq!((r.control(0, 1), r.control(1, 1)), (0x01, 0x41));
        // The filter: set in the first frame, only the cutoff in the second.
        assert_eq!((r.frames[0].0[0x16], r.frames[0].0[0x17], r.frames[0].0[0x18] & 0x70), (0x20, 0x41, 0x10));
        assert_eq!((r.frames[1].0[0x16], r.frames[1].0[0x17]), (0x60, 0x41));
        // The text keeps both.
        let back = Song::read(&song.write()).unwrap();
        assert_eq!(back, song);
        assert!(song.write().contains("first_wave: 0x09,") && song.write().contains("\"cutoff 60\""));
    }

    #[test]
    fn gate_again_and_long_rests() {
        // 31 empty rows: a rest of 30 and one of 1, as $7F is +++.
        let mut rows = vec![Row::parse("C-4 01 ...").unwrap()];
        rows.extend(vec![Row::default(); 31]);
        assert_eq!(pattern_bytes(&rows).0, [0x81, 48, 0x7E, 0x61, 0xFF]);
        // Key off, then +++: the gate on again, the same note, its tables not from the beginning.
        let mut song = Song::new();
        song.patterns[0] = ["C-4 01 ...", "=== .. ...", "+++ .. ...", "... .. ..."].iter().map(|r| Row::parse(r).unwrap()).collect();
        song.tunes[0].voices = vec![vec![Order::Pattern(0), Order::End], vec![Order::End], vec![Order::End]];
        song.instruments[0].hard_restart = false;
        let mut r = Run::new(&song);
        r.play(20);
        let note = frequency(parse_note("C-4").unwrap(), Video::Pal);
        assert_eq!(r.control(7, 0) & 1, 0);
        // The gate on again; the note goes on, with its vibrato.
        assert_eq!(r.control(13, 0) & 1, 1);
        assert!((r.freq(13, 0) as i32 - note as i32).abs() < 64, "{}", r.freq(13, 0));
        assert_eq!(Row::parse("+++ .. 105").unwrap().text(), "+++ .. 105");
    }

    #[test]
    fn the_wave_tables_second_page() {
        // A first instrument with 250 steps fills the first page: the others go to the second one, and the song must
        // sound as it did.
        let song = Song::new();
        let mut big = song.clone();
        let mut filler = big.instruments[0].clone();
        filler.wave = (0..250).map(|n| WaveStep::Step { wave: Some(0x41), pitch: Pitch::Relative((n % 12) as i8) }).collect();
        big.instruments.insert(0, filler);
        for row in big.patterns.iter_mut().flatten() {
            if row.instrument > 0 {
                row.instrument += 1;
            }
        }
        let c = big.compile(None).unwrap();
        assert_ne!(c.label("wave_w2"), c.label("wave_w"));
        let pages = (c.label("i_wpage") - ADDRESS) as usize;
        // None, the filler; the song's lead (1 step and its end) still fits beside it, its bass and drum don't.
        assert_eq!(&c.bytes[pages..pages + 5], [0, 0, 0, 1, 1]);
        let (mut a, mut b) = (Run::new(&song), Run::new(&big));
        a.play(300);
        b.play(300);
        for f in 0..300 {
            assert_eq!(a.frames[f].0, b.frames[f].0, "frame {f}");
        }
        // Past two pages: refused, with the reason.
        big.instruments[1].wave = big.instruments[0].wave.iter().rev().copied().collect();
        let e = big.compile(None).unwrap_err();
        assert!(e.contains("508"), "{e}");
    }

    #[test]
    fn patterns_from_128() {
        // Pattern 80 (128) is the orderlist's byte $C0.
        let mut song = Song::new();
        song.patterns.resize(PATTERNS, song.patterns[0].clone());
        song.patterns[0x80] = song.patterns[0].clone();
        song.patterns[0] = vec![Row::default(); 16];
        song.tunes[0].voices[0] = vec![Order::Pattern(0x80), Order::Loop(0)];
        let text = song.write();
        assert!(text.contains("\"80 loop 0\""), "{}", &text[..600]);
        let c = song.compile(None).unwrap();
        let o = (c.label("o_0_0") - ADDRESS) as usize;
        assert_eq!(&c.bytes[o..o + 3], [0xC0, 0xFF, 0]);
        let mut r = Run::new(&song);
        r.play(10);
        assert_eq!(r.freq(0, 0), frequency(parse_note("E-4").unwrap(), Video::Pal));
        assert!(Song::read(&text.replace("\"80 loop 0\"", "\"BE loop 0\"")).unwrap_err().text.contains("00 to BD"));
    }

    #[test]
    fn a_groove() {
        let mut song = Song::new();
        song.tunes[0].groove = vec![4, 4, 8];
        let text = song.write();
        assert!(text.contains("groove: [4, 4, 8],"), "{text}");
        assert_eq!(Song::read(&text).unwrap(), song);
        // Rows of 4, 4 and 8 frames: voice 1's notes in rows 0, 2 and 4 at frames 0, 8 and 16.
        let mut r = Run::new(&song);
        r.play(40);
        let note = |n: &str| frequency(parse_note(n).unwrap(), Video::Pal);
        assert_eq!((r.freq(7, 0), r.freq(8, 0)), (note("E-4"), note("G-4")));
        assert_eq!((r.freq(19, 0), r.freq(20, 0)), (note("G-4"), note("A-4")));
        for bad in ["groove: [4],", "groove: [4, 0],", "groove: [1, 2, 3, 4, 5, 6, 7, 8, 9],"] {
            let e = Song::read(&text.replace("groove: [4, 4, 8],", bad)).unwrap_err();
            assert!(e.text.contains("a groove has 2 to 8"), "{bad}: {e:?}");
        }
    }

    #[test]
    fn title_and_author() {
        let mut song = Song::new();
        (song.title, song.author, song.released) = ("Über \"Alles\"".into(), "Somebody".into(), "2026".into());
        let text = song.write();
        assert!(text.contains(r#"title: "Über \"Alles\"","#), "{text}");
        assert_eq!(Song::read(&text).unwrap(), song);
    }
}
