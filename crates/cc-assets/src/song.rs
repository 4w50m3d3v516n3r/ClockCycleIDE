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
pub const PATTERNS: usize = 128;
pub const ROWS: usize = 256;
/// Entries of the wave, pulse and filter tables of all instruments together; the player counts them with a byte.
pub const TABLE: usize = 254;
pub const EFFECTS: usize = 64;
/// Where the player and the song are in the C64's memory: the SDK's SidTune wants them there.
pub const ADDRESS: u16 = 0xA000;
/// The player's source, MIT OR Apache-2.0.
pub const PLAYER: &str = include_str!("../../../c64/cc64-player/player.s");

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
            Note::On(n) => note_name(n),
        };
        let ins = if self.instrument == 0 { "..".into() } else { format!("{:02X}", self.instrument) };
        let cmd = self.command.map_or("...".into(), |(c, v)| format!("{c:X}{v:02X}"));
        format!("{note} {ins} {cmd}")
    }

    pub fn parse(t: &str) -> Result<Row, String> {
        let parts: Vec<&str> = t.split_whitespace().collect();
        let [note, ins, cmd] = parts[..] else { return Err(format!("\"{t}\": a row is a note, an instrument and a command, like \"C-4 01 ...\"")) };
        let note = match note {
            "..." => Note::None,
            "===" => Note::Off,
            n => Note::On(parse_note(n).ok_or_else(|| format!("{n} isn't a note from C-0 to B-7"))?),
        };
        let instrument = match ins {
            ".." => 0,
            i => u8::from_str_radix(i, 16).ok().filter(|i| (1..=INSTRUMENTS as u8).contains(i)).ok_or_else(|| format!("{i}: instruments are 01 to 3F"))?,
        };
        let command = match cmd {
            "..." => None,
            c if c.len() == 3 => {
                let (k, v) = (u8::from_str_radix(&c[..1], 16), u8::from_str_radix(&c[1..], 16));
                Some((k.map_err(|_| format!("{c}: a command is a digit 0 to F and a value 00 to FF"))?, v.map_err(|_| format!("{c}: its value is 00 to FF"))?))
            }
            c => return Err(format!("{c}: a command is a digit 0 to F and a value 00 to FF")),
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
    pub voices: [Vec<Order>; 3],
}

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
    pub model: Model,
    pub video: Video,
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
    model: Model,
    #[serde(default)]
    video: Video,
    #[serde(default)]
    hard_restart: (u8, u8),
    tunes: Vec<TuneFile>,
    instruments: Vec<InstrumentFile>,
    patterns: Vec<Vec<String>>,
    #[serde(default)]
    effects: Vec<EffectFile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TuneFile {
    name: String,
    tempo: u8,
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
    u32::from_str_radix(t, 16).ok().filter(|v| *v <= most).ok_or_else(|| format!("{t}: {what} is a number from 0 to {most:X}, in hex"))
}

fn signed(t: &str, what: &str) -> Result<i8, String> {
    t.parse::<i8>().map_err(|_| format!("{t}: {what} is a number from -128 to 127, with + or -"))
}

fn frames(t: &str) -> Result<u8, String> {
    t.parse::<u8>().ok().filter(|f| (1..=127).contains(f)).ok_or_else(|| format!("{t}: the frames are 1 to 127"))
}

fn step_loop(parts: &[&str], len: usize) -> Option<Result<usize, String>> {
    if parts.first() != Some(&"loop") {
        return None;
    }
    Some(match parts.get(1).and_then(|n| n.parse::<usize>().ok()) {
        Some(n) if n < len && parts.len() == 2 => Ok(n),
        _ => Err(format!("\"{}\": loop goes back to a step before it, counted from 0", parts.join(" "))),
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
                let n = words.get(i).and_then(|n| n.parse::<usize>().ok()).ok_or("loop needs the number of an entry, from 0")?;
                Order::Loop(n)
            }
            "end" => Order::End,
            w if w.starts_with(['+', '-']) => {
                Order::Transpose(w.parse::<i8>().ok().filter(|t| (-32..=31).contains(t)).ok_or_else(|| format!("{w}: transpose by -32 to +31"))?)
            }
            w => Order::Pattern(u8::from_str_radix(w, 16).ok().filter(|p| (*p as usize) < PATTERNS).ok_or_else(|| format!("{w}: patterns are 00 to 7F"))?),
        };
        orders.push(o);
        i += 1;
    }
    for (i, o) in orders.iter().enumerate() {
        match o {
            Order::Loop(n) if i + 1 != orders.len() || *n >= i => return Err(format!("loop {n} must be at the end and go back to an entry before it")),
            Order::End if i + 1 != orders.len() => return Err("end must be at the end".into()),
            _ => {}
        }
    }
    if !orders.iter().any(|o| matches!(o, Order::Pattern(_))) {
        return Err("each voice needs a pattern, at least one".into());
    }
    if let Some(Order::Loop(n)) = orders.last()
        && !orders[*n..].iter().any(|o| matches!(o, Order::Pattern(_)))
    {
        return Err(format!("loop {n} goes back to where no pattern follows"));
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
        let [w, p] = parts[..] else { return Err(format!("\"{t}\": a step is a waveform and a pitch, like \"41 +0\", or loop and a step")) };
        let wave = if w == ".." { None } else { Some(hex(w, 0xFE, "the waveform")? as u8) };
        let pitch = match p {
            "=" => Pitch::Keep,
            p if p.starts_with(['+', '-']) => {
                Pitch::Relative(signed(p, "the step").and_then(|v| if (-32..=95).contains(&v) { Ok(v) } else { Err(format!("{p}: -32 to +95 semitones")) })?)
            }
            p => Pitch::Absolute(parse_note(p).filter(|n| *n > 0).ok_or_else(|| format!("{p}: a pitch is =, +n, -n or a note from C#0 to B-7"))?),
        };
        Ok(WaveStep::Step { wave, pitch })
    }

    pub fn text(&self) -> String {
        match self {
            WaveStep::Loop(n) => format!("loop {n}"),
            WaveStep::Step { wave, pitch } => {
                let w = wave.map_or("..".into(), |w| format!("{w:02X}"));
                let p = match pitch {
                    Pitch::Keep => "=".into(),
                    Pitch::Relative(r) => format!("{r:+}"),
                    Pitch::Absolute(n) => note_name(*n),
                };
                format!("{w} {p}")
            }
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
            ["set", v] => Ok(PulseStep::Set(hex(v, 0xFFF, "the pulse width")? as u16)),
            ["sweep", s, f] => Ok(PulseStep::Sweep { speed: signed(s, "the speed")?, frames: frames(f)? }),
            _ => Err(format!("\"{t}\": a step is \"set 800\", \"sweep +20 30\" or \"loop 1\"")),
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
                            .ok_or_else(|| format!("{k}: the filter is low, band, high, a mix like low+high, or off"))?;
                    }
                }
                Ok(FilterStep::Set {
                    kind,
                    cutoff: hex(c, 0xFF, "the cutoff")? as u8,
                    resonance: hex(r, 0xF, "the resonance")? as u8,
                    voices: hex(v, 7, "the voices")? as u8,
                })
            }
            ["sweep", s, f] => Ok(FilterStep::Sweep { speed: signed(s, "the speed")?, frames: frames(f)? }),
            _ => Err(format!("\"{t}\": a step is \"set low 80 F 1\", \"sweep -2 40\" or \"loop 1\"")),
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
            FilterStep::Loop(n) => format!("loop {n}"),
        }
    }
}

impl EffectStep {
    pub fn parse(t: &str) -> Result<EffectStep, String> {
        let parts: Vec<&str> = t.split_whitespace().collect();
        let [w, f, p] = parts[..] else { return Err(format!("\"{t}\": a step is a waveform, a frequency and a pulse width, like \"41 1CD6 08\"")) };
        Ok(EffectStep {
            wave: hex(w, 0xFE, "the waveform")? as u8,
            frequency: hex(f, 0xFFFF, "the frequency")? as u16,
            pulse: hex(p, 0xFF, "the pulse width")? as u8,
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
            WaveStep::Step { wave: Some(0x80), pitch: Pitch::Absolute(parse_note("D-6").unwrap()) },
            WaveStep::Step { wave: Some(0x80), pitch: Pitch::Keep },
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
            voices: [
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
            model: Model::Mos6581,
            video: Video::Pal,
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
            return Err(Problem { line: 1, column: 1, text: "this file comes from a newer ClockCycleIDE".into() });
        }
        let f: File = options.from_str(text).map_err(wrong)?;
        let lines: Vec<&str> = text.lines().collect();
        let line_of = |from: usize, what: &str| lines.iter().enumerate().skip(from).find(|(_, l)| l.contains(what)).map_or(from + 1, |(i, _)| i + 1);
        let at = |line: usize, text: String| Problem { line, column: 1, text };

        // Tunes
        if f.tunes.is_empty() {
            return Err(at(line_of(0, "tunes:"), "a song file has a tune, at least one".into()));
        }
        let mut tunes: Vec<Tune> = vec![];
        let mut seen = line_of(0, "tunes:");
        for t in f.tunes {
            seen = line_of(seen, &format!("\"{}\"", t.name));
            if !is_name(&t.name) || tunes.iter().any(|x| x.name == t.name) {
                return Err(at(seen, format!("{}: a name has capital letters, digits and _, begins with a letter, and is there once", t.name)));
            }
            if t.tempo == 0 {
                return Err(at(seen, format!("{}: the tempo is 1 frame for each row, or more", t.name)));
            }
            if t.voices.len() != 3 {
                return Err(at(seen, format!("{}: a tune has an orderlist for each of the 3 voices", t.name)));
            }
            let mut voices: [Vec<Order>; 3] = Default::default();
            for (v, o) in t.voices.iter().enumerate() {
                let line = line_of(seen, &format!("\"{o}\""));
                voices[v] = parse_orders(o).map_err(|e| at(line, format!("{}, voice {}: {e}", t.name, v + 1)))?;
                if let Some(p) = voices[v].iter().find_map(|o| if let Order::Pattern(p) = o { (*p as usize >= f.patterns.len()).then_some(*p) } else { None }) {
                    return Err(at(line, format!("{}, voice {}: there is no pattern {p:02X}", t.name, v + 1)));
                }
            }
            tunes.push(Tune { name: t.name, tempo: t.tempo, voices });
        }

        // Instruments
        if f.instruments.is_empty() || f.instruments.len() > INSTRUMENTS {
            return Err(at(line_of(0, "instruments:"), format!("a song has 1 to {INSTRUMENTS} instruments, and here are {}", f.instruments.len())));
        }
        let mut instruments: Vec<Instrument> = vec![];
        let mut seen = line_of(0, "instruments:");
        for i in f.instruments {
            seen = line_of(seen, &format!("\"{}\"", i.name));
            let problem = |e: String| at(seen, format!("{}: {e}", i.name));
            if !is_name(&i.name) || instruments.iter().any(|x| x.name == i.name) {
                return Err(problem("a name has capital letters, digits and _, begins with a letter, and is there once".into()));
            }
            if i.gate > 15 {
                return Err(problem("the gate goes off 0 to 15 frames before the next note".into()));
            }
            if i.vibrato.depth > 15 {
                return Err(problem("the vibrato's depth is 0 to 15".into()));
            }
            let steps = |list: &[String], what: &str| -> Result<(), Problem> {
                if list.is_empty() && what == "wave" {
                    return Err(problem("the wave table needs a step, at least one".into()));
                }
                Ok(())
            };
            steps(&i.wave, "wave")?;
            let wave =
                i.wave.iter().enumerate().map(|(n, s)| WaveStep::parse(s, n).map_err(|e| problem(format!("wave {n}: {e}")))).collect::<Result<Vec<_>, _>>()?;
            if wave.first().is_some_and(|w| matches!(w, WaveStep::Loop(_))) {
                return Err(problem("the wave table begins with a step, not a loop".into()));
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
                    return Err(problem(format!("{what}: a loop goes to another loop")));
                }
            }
            instruments.push(Instrument {
                name: i.name,
                attack_decay: i.attack_decay,
                sustain_release: i.sustain_release,
                gate: i.gate,
                hard_restart: i.hard_restart,
                wave,
                pulse,
                filter,
                vibrato: i.vibrato,
            });
        }

        // Patterns
        if f.patterns.is_empty() || f.patterns.len() > PATTERNS {
            return Err(at(line_of(0, "patterns:"), format!("a song has 1 to {PATTERNS} patterns, and here are {}", f.patterns.len())));
        }
        let mut patterns = vec![];
        let mut seen = line_of(0, "patterns:");
        for (p, rows) in f.patterns.iter().enumerate() {
            seen = line_of(seen, &format!("// {p:02X}"));
            if rows.is_empty() || rows.len() > ROWS {
                return Err(at(seen, format!("pattern {p:02X} has {} rows; 1 to {ROWS} are possible", rows.len())));
            }
            let mut parsed = vec![];
            for (r, t) in rows.iter().enumerate() {
                let row = Row::parse(t).map_err(|e| at(seen + 1 + r, format!("pattern {p:02X}, row {r:02X}: {e}")))?;
                if row.instrument as usize > instruments.len() {
                    return Err(at(seen + 1 + r, format!("pattern {p:02X}, row {r:02X}: there is no instrument {:02X}", row.instrument)));
                }
                parsed.push(row);
            }
            patterns.push(parsed);
        }

        // Effects
        if f.effects.len() > EFFECTS {
            return Err(at(line_of(0, "effects:"), format!("a song has up to {EFFECTS} sound effects")));
        }
        let mut effects: Vec<Effect> = vec![];
        let mut seen = line_of(0, "effects:");
        for e in f.effects {
            seen = line_of(seen, &format!("\"{}\"", e.name));
            let problem = |t: String| at(seen, format!("{}: {t}", e.name));
            // Tunes and effects become names in Rust, side by side.
            if !is_name(&e.name) || effects.iter().any(|x| x.name == e.name) || tunes.iter().any(|x| x.name == e.name) {
                return Err(problem("a name has capital letters, digits and _, begins with a letter, and is there once, also among the tunes".into()));
            }
            if !(1..=3).contains(&e.voice) {
                return Err(problem("the voice is 1, 2 or 3".into()));
            }
            if e.steps.is_empty() || e.steps.len() > 250 {
                return Err(problem("an effect has 1 to 250 steps, one for each frame".into()));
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
        let song = Song { model: f.model, video: f.video, hard_restart: f.hard_restart, tunes, instruments, patterns, effects };
        // What only shows when everything is put together: too many steps, orderlists that are too long.
        song.data().map_err(|e| at(1, e))?;
        Ok(song)
    }

    /// Always the same text for the same song.
    pub fn write(&self) -> String {
        let mut t = String::from("// Music and sound effects for the C64. ClockCycleIDE's tracker writes this file.\n(\n");
        let w = &mut t;
        let _ = writeln!(w, "    format: {FORMAT},");
        let _ = writeln!(w, "    model: {:?},", self.model);
        let _ = writeln!(w, "    video: {:?},", self.video);
        let _ = writeln!(w, "    hard_restart: (0x{:02X}, 0x{:02X}),", self.hard_restart.0, self.hard_restart.1);
        w.push_str("    tunes: [\n");
        for tune in &self.tunes {
            let _ = writeln!(w, "        (\n            name: \"{}\",\n            tempo: {},\n            voices: [", tune.name, tune.tempo);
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

// --- for the player ---------------------------------------------------------------------------------------------

/// For each tune and voice, where each entry of the orderlist is in its bytes.
type Offsets = Vec<[Vec<usize>; 3]>;

/// The player with a song, ready for the C64's memory at [`ADDRESS`].
#[derive(Clone, Debug)]
pub struct Compiled {
    pub bytes: Vec<u8>,
    /// The player's labels: where its variables are, for the tracker's display.
    pub labels: std::collections::HashMap<String, u16>,
    /// For each pattern, where each of its rows begins in memory; with rests, several rows begin at the same place.
    pub rows: Vec<Vec<u16>>,
    /// For each tune and voice, the orderlist's entries: where in its bytes, and their number in the song file.
    pub orders: Vec<[Vec<(usize, usize)>; 3]>,
    /// Bytes of the player itself; the rest is the song.
    pub player: usize,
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
            "songs = {}\neffects = {}\nhr_ad = ${:02x}\nhr_sr = ${:02x}",
            self.tunes.len(),
            self.effects.len(),
            self.hard_restart.0,
            self.hard_restart.1
        );
        bytes(w, "songtempo", &self.tunes.iter().map(|t| t.tempo).collect::<Vec<_>>());
        let order_labels: Vec<String> = (0..3).flat_map(|v| (0..self.tunes.len()).map(move |s| format!("o_{v}_{s}"))).collect();
        let _ = writeln!(w, "songorder_lo: .byte {}", order_labels.iter().map(|l| format!("<{l}")).collect::<Vec<_>>().join(", "));
        let _ = writeln!(w, "songorder_hi: .byte {}", order_labels.iter().map(|l| format!(">{l}")).collect::<Vec<_>>().join(", "));
        let mut offsets: Offsets = vec![Default::default(); self.tunes.len()];
        for v in 0..3 {
            for (n, t) in self.tunes.iter().enumerate() {
                let mut b = vec![];
                let mut at = vec![];
                for o in &t.voices[v] {
                    at.push(b.len());
                    match o {
                        Order::Pattern(p) => b.push(*p),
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
                    return Err(format!("{}, voice {}: the orderlist is too long", t.name, v + 1));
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
        // The instruments' tables, one after another; entry 0 means none.
        let (mut wave_w, mut wave_n) = (vec![0u8], vec![0u8]);
        let (mut pulse_k, mut pulse_a, mut pulse_b) = (vec![0u8], vec![0u8], vec![0u8]);
        let (mut filter_k, mut filter_a, mut filter_b) = (vec![0u8], vec![0u8], vec![0u8]);
        let mut columns: [Vec<u8>; 10] = Default::default();
        for c in &mut columns {
            c.push(0);
        }
        for i in &self.instruments {
            let start = wave_w.len() as u8;
            for s in &i.wave {
                match s {
                    WaveStep::Step { wave, pitch } => {
                        wave_w.push(wave.unwrap_or(0));
                        wave_n.push(match pitch {
                            Pitch::Keep => 0x80,
                            Pitch::Relative(r) if *r < 0 => (*r as u8) & 0x7F,
                            Pitch::Relative(r) => *r as u8,
                            Pitch::Absolute(n) => 0x80 | n,
                        });
                    }
                    WaveStep::Loop(n) => {
                        wave_w.push(0xFF);
                        wave_n.push(start + *n as u8);
                    }
                }
            }
            if !matches!(i.wave.last(), Some(WaveStep::Loop(_))) {
                wave_w.push(0xFF);
                wave_n.push(0);
            }
            let pulse_start = if i.pulse.is_empty() { 0 } else { pulse_k.len() as u8 };
            for s in &i.pulse {
                let (k, a, b) = match s {
                    PulseStep::Set(v) => (0x80, (v >> 8) as u8, *v as u8),
                    PulseStep::Sweep { speed, frames } => (*frames, *speed as u8, 0),
                    PulseStep::Loop(n) => (0xFF, pulse_start + *n as u8, 0),
                };
                pulse_k.push(k);
                pulse_a.push(a);
                pulse_b.push(b);
            }
            if !i.pulse.is_empty() && !matches!(i.pulse.last(), Some(PulseStep::Loop(_))) {
                pulse_k.extend([0xFF]);
                pulse_a.push(0);
                pulse_b.push(0);
            }
            let filter_start = if i.filter.is_empty() { 0 } else { filter_k.len() as u8 };
            for s in &i.filter {
                let (k, a, b) = match s {
                    FilterStep::Set { kind, cutoff, resonance, voices } => (0x80 | kind << 4, *cutoff, resonance << 4 | voices),
                    FilterStep::Sweep { speed, frames } => (*frames, *speed as u8, 0),
                    FilterStep::Loop(n) => (0xFF, filter_start + *n as u8, 0),
                };
                filter_k.push(k);
                filter_a.push(a);
                filter_b.push(b);
            }
            if !i.filter.is_empty() && !matches!(i.filter.last(), Some(FilterStep::Loop(_))) {
                filter_k.push(0xFF);
                filter_a.push(0);
                filter_b.push(0);
            }
            if wave_w.len() > TABLE + 1 || pulse_k.len() > TABLE + 1 || filter_k.len() > TABLE + 1 {
                return Err(format!("the instruments have more than {TABLE} steps in their wave, pulse or filter tables together"));
            }
            let v = i.vibrato;
            for (c, x) in columns.iter_mut().zip([
                i.attack_decay,
                i.sustain_release,
                start,
                pulse_start,
                filter_start,
                v.delay,
                v.speed,
                v.depth,
                i.gate | if i.hard_restart { 0x80 } else { 0 },
                0,
            ]) {
                c.push(x);
            }
        }
        for (name, c) in ["i_ad", "i_sr", "i_wave", "i_pulse", "i_filter", "i_vdelay", "i_vspeed", "i_vdepth", "i_gate"].iter().zip(&columns) {
            bytes(w, name, c);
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
    pub fn compile(&self, start: Option<[usize; 3]>) -> Result<Compiled, String> {
        // For each tune and voice, the entry of the song file for each entry played.
        let mut from: Vec<[Vec<usize>; 3]> = self.tunes.iter().map(|t| t.voices.clone().map(|v| (0..v.len()).collect())).collect();
        let song = match start {
            None => self.clone(),
            Some(at) => {
                let mut s = self.clone();
                for (t, map) in s.tunes.iter_mut().zip(&mut from) {
                    for (v, orders) in t.voices.iter_mut().enumerate() {
                        // The transposes before the place still count.
                        let from = at[v].min(orders.len() - 1);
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
        let p = cc_6502::asm::assemble(&source, ADDRESS, &[]).map_err(|e| format!("the player: {e}"))?;
        if ADDRESS as usize + p.bytes.len() > 0xC000 {
            return Err(format!("the song and its player are {} bytes; from $A000 there is room for 8192", p.bytes.len()));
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
        let orders =
            offsets.iter().zip(&from).map(|(voices, map)| std::array::from_fn(|v| voices[v].iter().zip(&map[v]).map(|(o, e)| (*o, *e)).collect())).collect();
        let player = (p.label("songtempo") - ADDRESS) as usize;
        Ok(Compiled { bytes: p.bytes, labels: p.labels, rows, orders, player })
    }
}

impl Song {
    /// A PSID file, version 2: SID players on the PC and on the C64 play it. `title` and `author` are cut to 32 characters.
    pub fn psid(&self, title: &str, author: &str) -> Result<Vec<u8>, String> {
        let c = self.compile(None)?;
        let mut h = vec![0u8; 0x7C];
        h[..4].copy_from_slice(b"PSID");
        let word = |h: &mut Vec<u8>, at: usize, v: u16| h[at..at + 2].copy_from_slice(&v.to_be_bytes());
        word(&mut h, 0x04, 2);
        word(&mut h, 0x06, 0x7C);
        // The load address: the data's first two bytes.
        word(&mut h, 0x08, 0);
        word(&mut h, 0x0A, c.init());
        word(&mut h, 0x0C, c.play());
        word(&mut h, 0x0E, self.tunes.len() as u16);
        word(&mut h, 0x10, 1);
        // 0x12: each tune at 50 or 60 Hz, as the video's frame.
        let text = |h: &mut Vec<u8>, at: usize, t: &str| {
            for (i, b) in t.bytes().filter(|b| (0x20..0x7F).contains(b)).take(32).enumerate() {
                h[at + i] = b;
            }
        };
        text(&mut h, 0x16, title);
        text(&mut h, 0x36, author);
        text(&mut h, 0x56, "");
        let clock: u16 = if self.video == Video::Pal { 1 } else { 2 };
        let chip: u16 = if self.model == Model::Mos6581 { 1 } else { 2 };
        word(&mut h, 0x76, clock << 2 | chip << 4);
        h.extend_from_slice(&ADDRESS.to_le_bytes());
        h.extend_from_slice(&c.bytes);
        Ok(h)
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
            Note::None => {
                // Empty rows after it are one rest, up to 31 rows.
                let mut n = 1;
                while r.command.is_none() && i + n < rows.len() && n < 31 && rows[i + n].is_empty() {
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
        for t in ["41 +0", ".. -12", "81 C-7", "41 =", "loop 0"] {
            assert_eq!(WaveStep::parse(t, 2).unwrap().text(), t);
        }
        assert!(WaveStep::parse("loop 3", 2).is_err());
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
        let f = Song::new().psid("A TUNE OF OURS", "ClockCycleIDE").unwrap();
        assert_eq!(&f[..8], b"PSID\x00\x02\x00\x7C");
        assert_eq!(&f[0x0A..0x10], [0xA0, 0x00, 0xA0, 0x03, 0x00, 0x01]);
        assert_eq!(&f[0x16..0x24], b"A TUNE OF OURS");
        assert_eq!(&f[0x76..0x78], [0x00, 0x14]);
        assert_eq!(&f[0x7C..0x81], [0x00, 0xA0, 0x4C, 0x10, 0xA0]);
    }

    #[test]
    fn it_assembles() {
        let c = Song::new().compile(None).unwrap();
        assert_eq!(&c.bytes[..3], [0x4C, 0x10, 0xA0]);
        assert_eq!(c.label("req_fx"), 0xA009);
        assert_eq!(c.label("jam_voice"), 0xA00C);
        assert!(c.bytes.len() < 4096, "{}", c.bytes.len());
        assert_eq!(c.rows[0].len(), 16);
        assert!(c.player > 1000 && c.player < c.bytes.len(), "{}", c.player);
        // Voice 1: 00 00 -2 00 +0 00 loop 0; the entries are where their bytes are.
        assert_eq!(c.orders[0][0], [(0, 0), (1, 1), (2, 2), (3, 3), (4, 4), (5, 5), (6, 6)]);
        assert_eq!(c.entry(0, 0, 3), Some(3));
        // From the 4th entry on: the transpose before it still counts.
        let c = Song::new().compile(Some([3, 0, 0])).unwrap();
        assert_eq!(c.orders[0][0], [(0, 2), (1, 3), (2, 4), (3, 5), (4, 6)]);
    }

    /// The player in the emulator: what it writes to the SID, frame by frame.
    struct Run {
        m: cc_sid::Machine,
        c: Compiled,
        /// For each frame the SID's registers after it, and the cycles of play.
        frames: Vec<([u8; 32], u32)>,
    }

    impl Run {
        fn new(song: &Song) -> Run {
            let c = song.compile(None).unwrap();
            let mut m = cc_sid::Machine::new(cc_sid::Model::Mos6581, cc_sid::Video::Pal, 44_100);
            m.load(ADDRESS, &c.bytes);
            m.call(c.init(), 0, 0, 0, 0, 100_000).expect("init returns");
            Run { m, c, frames: vec![] }
        }

        fn play(&mut self, frames: usize) {
            for _ in 0..frames {
                let cycles = self.m.call(self.c.play(), 0, 0, 0, 0, 19_656).expect("play returns within a frame");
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
        assert_ne!(r.freq(24 + 12, 0), note("A-4"), "vibrato");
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
}
