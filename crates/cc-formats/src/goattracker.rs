//! GoatTracker 2 songs (`.sng`, "GTS5", and "GTS3" and "GTS4" from older versions), as its readme and source describe
//! them. Reading gives our song and a report of what didn't come over; writing gives a file that GoatTracker loads.
//!
//! GoatTracker's instruments point into tables that all share, and a speed table holds the values of vibrato and
//! portamento. Our instruments have their own tables: reading follows each instrument's pointers and copies what it
//! plays; writing puts our tables one after another. A few things have no counterpart on the other side; the report
//! names them, with how often they came up.

use std::collections::{BTreeMap, HashMap};

use cc_assets::free_name;
use cc_assets::song::{FilterStep, Instrument, Model, Note, Order, Pitch, PulseStep, Row, Song, Tune, Vibrato, Video, WaveStep, frequency};

const WAVE: usize = 0;
const PULSE: usize = 1;
const FILTER: usize = 2;
const SPEED: usize = 3;
const REST: u8 = 0xBD;
const KEY_OFF: u8 = 0xBE;
const KEY_ON: u8 = 0xBF;
const FIRST_NOTE: u8 = 0x60;
const LAST_NOTE: u8 = 0xBC;
/// GoatTracker's limits.
const PATTERNS: usize = 208;
const ROWS: usize = 128;
const SONGS: usize = 32;
const TABLE: usize = 255;
/// The note for speeds that depend on one, when a pattern has none before.
const MIDDLE: u8 = 48;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GtInstrument {
    pub ad: u8,
    pub sr: u8,
    /// Pointers into the tables, from 1; 0: none.
    pub wave: u8,
    pub pulse: u8,
    pub filter: u8,
    pub vibrato: u8,
    pub vibrato_delay: u8,
    /// Frames before the next note; $80: no hard restart, $40: the gate stays on.
    pub gate: u8,
    pub first_wave: u8,
    pub name: String,
}

/// An orderlist: its entries, and where it starts again after the end.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GtOrders {
    pub entries: Vec<u8>,
    pub restart: u8,
}

/// A GoatTracker song, as the file has it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GtSong {
    pub name: String,
    pub author: String,
    pub copyright: String,
    pub orders: Vec<[GtOrders; 3]>,
    /// Instrument 1 first.
    pub instruments: Vec<GtInstrument>,
    /// Wave, pulse, filter and speed: left and right side.
    pub tables: [(Vec<u8>, Vec<u8>); 4],
    /// Rows of note, instrument, command and its value; without the end mark.
    pub patterns: Vec<Vec<[u8; 4]>>,
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn take(&mut self, n: usize) -> Result<&[u8], String> {
        let b = self.bytes.get(self.at..self.at + n).ok_or_else(|| cc_lang::t!("the file ends too early"))?;
        self.at += n;
        Ok(b)
    }
    fn byte(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }
    fn text(&mut self, n: usize) -> Result<String, String> {
        Ok(self.take(n)?.iter().take_while(|&&b| b != 0).map(|&b| b as char).collect())
    }
}

fn put_text(out: &mut Vec<u8>, t: &str, n: usize) {
    let mut b: Vec<u8> = t.chars().map(|c| if (c as u32) < 256 { c as u8 } else { b'?' }).take(n).collect();
    b.resize(n, 0);
    out.extend(b);
}

impl GtSong {
    pub fn read(bytes: &[u8]) -> Result<GtSong, String> {
        let mut r = Reader { bytes, at: 0 };
        let version = match r.take(4)? {
            b"GTS5" => 5,
            b"GTS4" => 4,
            b"GTS3" => 3,
            b"GTS2" | b"GTS!" => return Err(cc_lang::t!("this song comes from GoatTracker 2.0 or older: load and save it in a newer GoatTracker first")),
            _ => return Err(cc_lang::t!("this isn't a GoatTracker 2 song: it doesn't begin with GTS")),
        };
        let mut s = GtSong { name: r.text(32)?, author: r.text(32)?, copyright: r.text(32)?, ..GtSong::default() };
        let songs = r.byte()? as usize;
        if songs == 0 || songs > SONGS {
            return Err(cc_lang::t!("{songs} tunes: GoatTracker has 1 to {SONGS}"));
        }
        for _ in 0..songs {
            let mut voices: [GtOrders; 3] = Default::default();
            for v in &mut voices {
                // The length counts the end mark, not the place to start again.
                let length = r.byte()? as usize;
                let list = r.take(length + 1)?;
                if length == 0 || list[length - 1] != 0xFF {
                    return Err(cc_lang::t!("an orderlist doesn't end with RST"));
                }
                *v = GtOrders { entries: list[..length - 1].to_vec(), restart: list[length] };
            }
            s.orders.push(voices);
        }
        let instruments = r.byte()? as usize;
        if instruments > 63 {
            return Err(cc_lang::t!("{instruments} instruments: GoatTracker has up to 63"));
        }
        for _ in 0..instruments {
            let b = r.take(9)?.to_vec();
            let mut i = GtInstrument {
                ad: b[0],
                sr: b[1],
                wave: b[2],
                pulse: b[3],
                filter: b[4],
                vibrato: b[5],
                vibrato_delay: b[6],
                gate: b[7],
                first_wave: b[8],
                name: r.text(16)?,
            };
            // Before version 5 the first frame's high bit meant "no hard restart", and 0 "legato".
            if version < 5 {
                if i.first_wave >= 0x80 {
                    i.gate |= 0x80;
                    i.first_wave &= 0x7F;
                }
                if i.first_wave == 0 {
                    i.gate |= 0x40;
                }
            }
            s.instruments.push(i);
        }
        for table in &mut s.tables {
            let n = r.byte()? as usize;
            *table = (r.take(n)?.to_vec(), r.take(n)?.to_vec());
        }
        // Before version 4 pulse speeds had half the accuracy.
        if version < 4 {
            let (left, right) = &mut s.tables[PULSE];
            for (l, r) in left.iter().zip(right.iter_mut()) {
                if *l < 0x80 && *r != 0 {
                    *r = ((*r as i8 as i16) * 2).clamp(-128, 127) as i8 as u8;
                }
            }
        }
        let patterns = r.byte()? as usize;
        if patterns > PATTERNS {
            return Err(cc_lang::t!("{patterns} patterns: GoatTracker has up to {PATTERNS}"));
        }
        for p in 0..patterns {
            let rows = r.byte()? as usize;
            let b = r.take(rows * 4)?;
            let mut list: Vec<[u8; 4]> = b.chunks(4).map(|c| [c[0], c[1], c[2], c[3]]).collect();
            if list.pop().map(|r| r[0]) != Some(0xFF) {
                return Err(cc_lang::t!("pattern {p:02X} doesn't end with its end mark"));
            }
            s.patterns.push(list);
        }
        Ok(s)
    }

    pub fn write(&self) -> Vec<u8> {
        let mut out = b"GTS5".to_vec();
        put_text(&mut out, &self.name, 32);
        put_text(&mut out, &self.author, 32);
        put_text(&mut out, &self.copyright, 32);
        out.push(self.orders.len() as u8);
        for song in &self.orders {
            for v in song {
                out.push(v.entries.len() as u8 + 1);
                out.extend(&v.entries);
                out.extend([0xFF, v.restart]);
            }
        }
        out.push(self.instruments.len() as u8);
        for i in &self.instruments {
            out.extend([i.ad, i.sr, i.wave, i.pulse, i.filter, i.vibrato, i.vibrato_delay, i.gate, i.first_wave]);
            put_text(&mut out, &i.name, 16);
        }
        for (left, right) in &self.tables {
            out.push(left.len() as u8);
            out.extend(left);
            out.extend(right);
        }
        out.push(self.patterns.len() as u8);
        for p in &self.patterns {
            out.push(p.len() as u8 + 1);
            for row in p {
                out.extend(row);
            }
            out.extend([0xFF, 0, 0, 0]);
        }
        out
    }
}

/// What didn't come over, counted: "8XY, the wave table's pointer: 3 times".
#[derive(Default)]
pub(crate) struct Report(BTreeMap<String, usize>);

impl Report {
    pub(crate) fn note(&mut self, what: impl Into<String>) {
        *self.0.entry(what.into()).or_default() += 1;
    }
    pub(crate) fn lines(self) -> Vec<String> {
        self.0.into_iter().map(|(what, n)| if n == 1 { what } else { cc_lang::t!("{what} ({n} times)") }).collect()
    }
}

/// A name of letters, digits and _, like our names.
pub(crate) fn name_of(t: &str, fallback: &str) -> String {
    let mut n = String::new();
    for c in t.chars() {
        match c {
            'a'..='z' | 'A'..='Z' | '0'..='9' => n.push(c.to_ascii_uppercase()),
            _ if n.is_empty() || n.ends_with('_') => {}
            _ => n.push('_'),
        }
    }
    let n = n.trim_end_matches('_');
    if n.is_empty() {
        fallback.into()
    } else if n.starts_with(|c: char| c.is_ascii_digit()) {
        format!("{fallback}_{n}").chars().take(40).collect()
    } else {
        n.chars().take(40).collect()
    }
}

/// The step of the frequency between a note and the next: GoatTracker's speeds "calculated from the note".
pub(crate) fn semitone(note: u8) -> u16 {
    let n = note.min(94);
    frequency(n + 1, Video::Pal) - frequency(n, Video::Pal)
}

/// Our vibrato's depth (0 to 15) for a change of `step` each frame at `note`: the player adds depth * (high byte + 1) / 2.
pub(crate) fn depth_of(step: u16, note: u8) -> u8 {
    let high = (frequency(note, Video::Pal) >> 8) as u32 + 1;
    ((step as u32 * 2 + high / 2) / high).min(15) as u8
}

/// The change each frame that our depth gives at `note`.
fn step_of(depth: u8, note: u8) -> u16 {
    let high = (frequency(note, Video::Pal) >> 8) + 1;
    depth as u16 * high / 2
}

/// The last note of a pattern up to each row: speeds that depend on the note use it.
fn notes_by_row(rows: &[[u8; 4]]) -> Vec<u8> {
    let mut note = MIDDLE;
    rows.iter()
        .map(|r| {
            if (FIRST_NOTE..=LAST_NOTE).contains(&r[0]) {
                note = r[0] - FIRST_NOTE;
            }
            note
        })
        .collect()
}

/// A table's program from `start` (from 1) on, until it ends or comes back to a row it already has. `convert` gives a
/// row's steps and how many rows it took: 0 for a row where the program stays for ever.
fn trace<S>(
    table: &(Vec<u8>, Vec<u8>),
    start: u8,
    report: &mut Report,
    what: &str,
    mut convert: impl FnMut(u8, u8, Option<(u8, u8)>, &mut Report) -> (Vec<S>, usize),
    lp: impl Fn(usize) -> S,
) -> Vec<S> {
    let (left, right) = table;
    let mut steps: Vec<S> = vec![];
    let mut seen: HashMap<usize, usize> = HashMap::new();
    let mut row = start as usize;
    let mut jumps = 0;
    while row != 0 && row <= left.len() {
        if let Some(&n) = seen.get(&row) {
            steps.push(lp(n));
            break;
        }
        let (l, r) = (left[row - 1], right[row - 1]);
        if l == 0xFF {
            jumps += 1;
            if jumps > TABLE {
                break;
            }
            row = r as usize;
            continue;
        }
        seen.insert(row, steps.len());
        let next = left.get(row).map(|&l2| (l2, right[row]));
        let (mut s, used) = convert(l, r, next, report);
        steps.append(&mut s);
        if used == 0 {
            break;
        }
        row += used;
        if steps.len() > 200 {
            report.note(cc_lang::t!("a {what} that is too long was cut"));
            break;
        }
    }
    steps
}

/// A wave table's program from a row (from 1) on.
fn wave_program(table: &(Vec<u8>, Vec<u8>), start: u8, report: &mut Report) -> Vec<WaveStep> {
    trace(
        table,
        start,
        report,
        &cc_lang::t!("wave table"),
        |l, r, _, report| {
            let pitch = match r {
                0x80 => Pitch::Keep,
                0x00..=0x5F => Pitch::Relative(r as i8),
                0x60..=0x7F => Pitch::Relative((r | 0x80) as i8),
                0x81..=0xDF => Pitch::Absolute(r & 0x7F),
                _ => {
                    // Above B-7 GoatTracker's table has 0: the oscillator stands still.
                    report.note(cc_lang::t!("pitches above B-7, which are silent in GoatTracker, became C#0"));
                    Pitch::Absolute(1)
                }
            };
            let steps = match l {
                0x00 => vec![WaveStep::Step { wave: None, pitch }],
                0x01..=0x0F => vec![WaveStep::Wait { frames: l, pitch }],
                0x10..=0xDF => vec![WaveStep::Step { wave: Some(l), pitch }],
                0xE0 => {
                    report.note(cc_lang::t!("waveform 00 in a wave table became 08, the test bit"));
                    vec![WaveStep::Step { wave: Some(0x08), pitch }]
                }
                0xE1..=0xEF => vec![WaveStep::Step { wave: Some(l & 0x0F), pitch }],
                _ => {
                    report.note(cc_lang::t!("command {:X} in a wave table was left out", l & 0x0F));
                    vec![WaveStep::Step { wave: None, pitch: Pitch::Keep }]
                }
            };
            (steps, 1)
        },
        WaveStep::Loop,
    )
}

/// A pulse table's program from a row (from 1) on.
fn pulse_program(table: &(Vec<u8>, Vec<u8>), start: u8, report: &mut Report) -> Vec<PulseStep> {
    if start == 0 {
        return vec![];
    }
    trace(
        table,
        start,
        report,
        &cc_lang::t!("pulse table"),
        |l, r, _, _| match l {
            // A step of 0 frames never ends: the program stays there.
            0 => (vec![], 0),
            0x80.. => (vec![PulseStep::Set(((l as u16 & 0x0F) << 8) | r as u16)], 1),
            _ => (vec![PulseStep::Sweep { speed: r as i8, frames: l }], 1),
        },
        PulseStep::Loop,
    )
}

/// A filter table's program from a row (from 1) on.
fn filter_program(table: &(Vec<u8>, Vec<u8>), start: u8, report: &mut Report) -> Vec<FilterStep> {
    if start == 0 {
        return vec![];
    }
    let mut cutoff = 0;
    trace(
        table,
        start,
        report,
        &cc_lang::t!("filter table"),
        |l, r, next, report| match l {
            0x00 => {
                cutoff = r;
                (vec![FilterStep::Cutoff(r)], 1)
            }
            0x01..=0x7F => (vec![FilterStep::Sweep { speed: r as i8, frames: l }], 1),
            _ => {
                // Type, resonance and voices; the cutoff in the same frame if it comes next.
                let (c, used) = match next {
                    Some((0x00, c)) => (c, 2),
                    _ => {
                        report.note(cc_lang::t!("filter settings without a cutoff keep the last one known"));
                        (cutoff, 1)
                    }
                };
                cutoff = c;
                (vec![FilterStep::Set { kind: (l & 0x70) >> 4, cutoff: c, resonance: r >> 4, voices: r & 7 }], used)
            }
        },
        FilterStep::Loop,
    )
}

/// The commands that run on, frame by frame, until another comes: 1 to 4 in both players.
fn lasting(c: u8) -> bool {
    (1..=4).contains(&c)
}

#[derive(Debug)]
pub struct Imported {
    pub song: Song,
    /// What didn't come over, or came over only nearly.
    pub report: Vec<String>,
}

/// A GoatTracker song as ours.
pub fn import(bytes: &[u8]) -> Result<Imported, String> {
    let g = GtSong::read(bytes)?;
    let mut report = Report::default();
    let speed = |index: u8| -> Option<(u8, u8)> {
        let i = index as usize;
        (i >= 1 && i <= g.tables[SPEED].0.len()).then(|| (g.tables[SPEED].0[i - 1], g.tables[SPEED].1[i - 1]))
    };
    // A 16-bit speed of portamento, at a note.
    let portamento =
        |index: u8, note: u8| -> Option<u16> { speed(index).map(|(l, r)| if l & 0x80 != 0 { semitone(note) >> (r & 15) } else { (l as u16) << 8 | r as u16 }) };
    // Speed and depth of vibrato, at a note. In GoatTracker a direction lasts the speed table's value + 2 frames.
    let vibrato = |index: u8, note: u8| -> Option<(u8, u8)> {
        speed(index).map(|(l, r)| {
            let step = if l & 0x80 != 0 { semitone(note) >> (r & 15) } else { r as u16 };
            ((l & 0x7F).saturating_add(2), depth_of(step, note))
        })
    };

    // The note each instrument plays most: its vibrato's depth depends on it.
    let mut counts: HashMap<u8, HashMap<u8, usize>> = HashMap::new();
    for p in &g.patterns {
        let mut ins = 0;
        for r in p {
            if r[1] != 0 {
                ins = r[1];
            }
            if (FIRST_NOTE..=LAST_NOTE).contains(&r[0]) && ins != 0 {
                *counts.entry(ins).or_default().entry(r[0] - FIRST_NOTE).or_default() += 1;
            }
        }
    }
    let typical = |ins: u8| counts.get(&ins).and_then(|c| c.iter().max_by_key(|(n, k)| (**k, **n)).map(|(n, _)| *n)).unwrap_or(MIDDLE);

    // Instrument 63 with an attack/decay of 2 or more and no wave table is the song's tempo.
    let mut tempo = 6;
    let mut instruments = g.instruments.clone();
    if instruments.len() == 63 && instruments[62].ad >= 2 && instruments[62].wave == 0 {
        tempo = instruments[62].ad;
        let used = g.patterns.iter().flatten().any(|r| r[1] == 63);
        if !used {
            instruments.pop();
        }
    }
    while instruments.len() > 1
        && instruments.last() == Some(&GtInstrument::default())
        && !g.patterns.iter().flatten().any(|r| r[1] as usize == instruments.len())
    {
        instruments.pop();
    }
    if instruments.is_empty() {
        instruments.push(GtInstrument { wave: 0, ..GtInstrument::default() });
    }

    let mut ours: Vec<Instrument> = vec![];
    for (n, i) in instruments.iter().enumerate() {
        let number = n as u8 + 1;
        let name = free_name(&name_of(&i.name, &format!("INSTRUMENT_{number:02X}")), ours.iter().map(|x| x.name.as_str()));
        let mut x = Instrument::new(name);
        (x.attack_decay, x.sustain_release) = (i.ad, i.sr);
        if i.gate & 0x40 != 0 {
            (x.gate, x.hard_restart) = (0, false);
        } else {
            x.gate = (i.gate & 0x3F).min(15);
            if i.gate & 0x3F > 15 {
                report.note(cc_lang::t!("gate timers over 15 frames became 15"));
            }
            x.hard_restart = i.gate & 0x80 == 0;
        }
        x.first_wave = match i.first_wave {
            0 | 0xFE => {
                report.note(cc_lang::t!("first frames that leave the gate alone or switch it off now switch it on"));
                0xFF
            }
            w => w,
        };
        x.wave = wave_program(&g.tables[WAVE], i.wave, &mut report);
        if x.wave.is_empty() || matches!(x.wave[0], WaveStep::Loop(_)) {
            x.wave.insert(0, WaveStep::Step { wave: None, pitch: Pitch::Relative(0) });
        }
        x.pulse = pulse_program(&g.tables[PULSE], i.pulse, &mut report);
        x.filter = filter_program(&g.tables[FILTER], i.filter, &mut report);
        x.vibrato = match (i.vibrato_delay, vibrato(i.vibrato, typical(number))) {
            (0, _) | (_, None) => Vibrato::default(),
            (d, Some((speed, depth))) => Vibrato { delay: d - 1, speed, depth },
        };
        ours.push(x);
    }

    // GoatTracker's 8XY, 9XY and AXY start a table's program from a row. In ours, command D starts the programs of
    // an instrument: one for each such row, which has only that program. A pulse program that only sets a width is
    // our command 8.
    let real = ours.len();
    let width = |value: u8, report: &mut Report| match pulse_program(&g.tables[PULSE], value, report)[..] {
        [PulseStep::Set(w)] if w & 15 == 0 => Some((w >> 4) as u8),
        _ => None,
    };
    let mut helpers: HashMap<(u8, u8), u8> = HashMap::new();
    for row in g.patterns.iter().flatten() {
        let (c, v) = (row[2] & 15, row[3]);
        if !(8..=10).contains(&c) || v == 0 || helpers.contains_key(&(c, v)) || (c == 9 && width(v, &mut report).is_some()) {
            continue;
        }
        let what = ["WAVE", "PULSE", "FILTER"][c as usize - 8];
        let mut x = Instrument::new(free_name(&format!("{what}_{v:02X}"), ours.iter().map(|x| x.name.as_str())));
        (x.wave, x.pulse, x.filter) = (vec![], vec![], vec![]);
        match c {
            8 => x.wave = wave_program(&g.tables[WAVE], v, &mut report),
            9 => x.pulse = pulse_program(&g.tables[PULSE], v, &mut report),
            _ => x.filter = filter_program(&g.tables[FILTER], v, &mut report),
        }
        if x.wave.is_empty() && x.pulse.is_empty() && x.filter.is_empty() {
            continue;
        }
        if ours.len() >= cc_assets::song::INSTRUMENTS {
            report.note(cc_lang::t!("{c:X}XY: no room for more instruments, the table's pointer was left out"));
            continue;
        }
        ours.push(x);
        helpers.insert((c, v), ours.len() as u8);
    }

    // Patterns: commands that last are written again on each row in GoatTracker, once in ours.
    let mut patterns = vec![];
    for (p, rows) in g.patterns.iter().enumerate() {
        let notes = notes_by_row(rows);
        let mut active: Option<(u8, u8)> = None;
        let mut out = vec![];
        for (r, row) in rows.iter().enumerate() {
            let [n, ins, cmd, value] = *row;
            let note = match n {
                REST => Note::None,
                KEY_OFF => Note::Off,
                KEY_ON => Note::Gate,
                FIRST_NOTE..=LAST_NOTE => Note::On(n - FIRST_NOTE),
                _ => return Err(cc_lang::t!("pattern {p:02X}, row {r:02X}: the note {n:02X} is unknown")),
            };
            if ins > 63 {
                return Err(cc_lang::t!("pattern {p:02X}, row {r:02X}: there is no instrument {ins:02X}"));
            }
            let instrument = if ins as usize > real {
                report.note(cc_lang::t!("rows with an instrument that is empty lost it"));
                0
            } else {
                ins
            };
            if matches!(note, Note::On(_)) && cmd != 3 {
                active = None;
            }
            let here = notes[r];
            let mut nearly = |what: &str| report.note(what.to_string());
            let mapped: Option<(u8, u8)> = match cmd & 15 {
                0 => None,
                c @ (1 | 2) => portamento(value, here).map(|s| (c, ((s + 2) / 4).clamp(1, 255) as u8)),
                3 if value == 0 => Some((3, 0)),
                3 => portamento(value, here).map(|s| (3, ((s + 2) / 4).clamp(1, 255) as u8)),
                4 => vibrato(value, here).map(|(s, d)| (4, s.min(15) << 4 | d)),
                c @ (5..=7) => Some((c, value)),
                c @ (8..=10) if value == 0 => {
                    nearly(&cc_lang::t!("{c:X}00, which stops a table, was left out"));
                    None
                }
                9 if let Some(w) = width(value, &mut Report::default()) => Some((8, w)),
                c @ (8..=10) => match helpers.get(&(c, value)) {
                    Some(&i) => Some((13, i)),
                    None => {
                        nearly(&cc_lang::t!("{c:X}XY, a table's pointer, was left out"));
                        None
                    }
                },
                11 => Some((10, value)),
                12 => Some((9, value)),
                13 if value >> 4 == 0 => Some((12, value & 15)),
                13 => None,
                // Funktempo: frames of the rows in turn, from the speed table.
                14 if value == 0 => Some((14, 0)),
                14 => match speed(value) {
                    Some((a @ 1..=16, b @ 1..=16)) => Some((14, (a & 15) << 4 | b & 15)),
                    _ => {
                        nearly(&cc_lang::t!("EXY: funktempo with rows of more than 16 frames was left out"));
                        None
                    }
                },
                // Tempo: $80 added, for this voice only. 0 and 1: funktempo again.
                _ => match value & 0x7F {
                    0 | 1 => Some((15, value & 0x80)),
                    2 => Some((15, value & 0x80 | 3)),
                    _ => Some((15, value)),
                },
            };
            let command = match mapped {
                Some((c, v)) if lasting(c) => {
                    if active == Some((c, v)) && note == Note::None {
                        None
                    } else {
                        active = Some((c, v));
                        Some((c, v))
                    }
                }
                Some(x) => Some(x),
                None if cmd & 15 == 0 && active.is_some() => {
                    active = None;
                    Some((0, 0))
                }
                None => None,
            };
            out.push(Row { note, instrument, command });
        }
        if out.is_empty() {
            out.push(Row::default());
        }
        patterns.push(out);
    }
    if patterns.len() > cc_assets::song::PATTERNS {
        return Err(cc_lang::t!("the song has {} patterns; ours can have {}", patterns.len(), cc_assets::song::PATTERNS));
    }
    if patterns.is_empty() {
        patterns.push(vec![Row::default()]);
    }

    // Tunes
    let stem = name_of(&g.name, "TUNE");
    let mut tunes: Vec<Tune> = vec![];
    for (n, song) in g.orders.iter().enumerate() {
        let mut voices: [Vec<Order>; 3] = Default::default();
        for (v, o) in song.iter().enumerate() {
            let mut list = vec![];
            let mut at = vec![];
            let mut repeat = 1;
            for &e in &o.entries {
                at.push(list.len());
                match e {
                    0x00..=0xCF => {
                        if e as usize >= patterns.len() {
                            return Err(cc_lang::t!("tune {}, voice {}: there is no pattern {e:02X}", n + 1, v + 1));
                        }
                        for _ in 0..repeat {
                            list.push(Order::Pattern(e));
                        }
                        repeat = 1;
                    }
                    // Played once and repeated so many times: gplay.c and the relocated player do so. D0 is
                    // nothing, though the readme says 16.
                    0xD0..=0xDF => repeat = e as usize - 0xD0 + 1,
                    0xE0..=0xFE => list.push(Order::Transpose((e as i16 - 0xF0) as i8)),
                    0xFF => {}
                }
            }
            if !list.iter().any(|o| matches!(o, Order::Pattern(_))) {
                list.insert(0, Order::Pattern(0));
                report.note(cc_lang::t!("an empty orderlist got pattern 00"));
            }
            let back = at.get(o.restart as usize).copied().unwrap_or(0);
            let back = if list[back..].iter().any(|o| matches!(o, Order::Pattern(_))) { back } else { 0 };
            list.push(Order::Loop(back));
            voices[v] = list;
        }
        let wish = if n == 0 { stem.clone() } else { format!("{stem}_{}", n + 1) };
        let name = free_name(&wish, tunes.iter().map(|t| t.name.as_str()));
        tunes.push(Tune { name, tempo, groove: vec![], voices: voices.to_vec() });
    }

    let song = Song {
        title: g.name.clone(),
        author: g.author.clone(),
        released: g.copyright.clone(),
        model: Model::Mos6581,
        video: Video::Pal,
        second_sid: None,
        speed: 1,
        hard_restart: (0x0F, 0x00),
        tunes,
        instruments: ours,
        patterns,
        effects: vec![],
    };
    // What our player can't hold comes out here, with the reason.
    let text = song.write();
    let song = Song::read(&text).map_err(|p| cc_lang::t!("the song doesn't fit into ours: {}", p.text))?;
    Ok(Imported { song, report: report.lines() })
}

/// Where a program goes in one of GoatTracker's tables (from 1): where its rows already stand, or at the end.
/// `encode` gives the rows for a start (from 0), as jumps point to rows of the table.
fn gt_place(table: &mut (Vec<u8>, Vec<u8>), report: &mut Report, encode: impl Fn(usize, &mut Report) -> Vec<(u8, u8)>) -> u8 {
    let (left, right) = table;
    let mut quiet = Report::default();
    let found = (0..left.len()).find(|&start| {
        let rows = encode(start, &mut quiet);
        start + rows.len() <= left.len() && rows.iter().enumerate().all(|(k, &(l, r))| left[start + k] == l && right[start + k] == r)
    });
    let start = found.unwrap_or(left.len());
    let rows = encode(start, report);
    if found.is_none() {
        for (l, r) in rows {
            left.push(l);
            right.push(r);
        }
    }
    (start + 1).min(255) as u8
}

/// A wave step's pitch in GoatTracker's wave table.
fn gt_pitch(pitch: Pitch, report: &mut Report) -> u8 {
    match pitch {
        Pitch::Keep => 0x80,
        Pitch::Relative(x) if x < 0 => {
            if x < -32 {
                report.note(cc_lang::t!("wave steps more than 32 semitones down became -32"));
            }
            (x.max(-32) as u8) & 0x7F
        }
        Pitch::Relative(x) => {
            if x > 0x5F {
                report.note(cc_lang::t!("wave steps more than 95 semitones up became 95"));
            }
            x.min(0x5F) as u8
        }
        Pitch::Absolute(n) => 0x80 | n,
    }
}

/// Our song for GoatTracker. Errors for what can't be there at all; the report for what changes on the way.
pub fn export(song: &Song) -> Result<(Vec<u8>, Vec<String>), String> {
    let mut report = Report::default();
    let mut g = GtSong {
        name: song.title.chars().take(32).collect(),
        author: song.author.chars().take(32).collect(),
        copyright: song.released.chars().take(32).collect(),
        ..GtSong::default()
    };
    if song.tunes.len() > SONGS {
        return Err(cc_lang::t!("GoatTracker has up to {SONGS} tunes"));
    }
    if song.hard_restart != (0x0F, 0x00) {
        report.note(cc_lang::t!("GoatTracker's hard restart is 0F00, set where it packs the song"));
    }
    if !song.effects.is_empty() {
        report.note(cc_lang::t!("sound effects stay here: GoatTracker has its own"));
    }
    if song.second_sid.is_some() {
        report.note(cc_lang::t!("GoatTracker has one SID: voices 4 to 6 were left out"));
    }
    if song.speed > 1 {
        report.note(cc_lang::t!("GoatTracker's files don't say how fast a song plays: choose {} times when it packs the song", song.speed));
    }
    let mut speeds: Vec<(u8, u8)> = vec![];
    let speed_index = |entry: (u8, u8), speeds: &mut Vec<(u8, u8)>| -> Result<u8, String> {
        if let Some(i) = speeds.iter().position(|e| *e == entry) {
            return Ok(i as u8 + 1);
        }
        if speeds.len() >= TABLE {
            return Err(cc_lang::t!("the speed table would have more than 255 entries"));
        }
        speeds.push(entry);
        Ok(speeds.len() as u8)
    };

    // The note each instrument plays most, as on import.
    let mut counts: HashMap<u8, HashMap<u8, usize>> = HashMap::new();
    for p in &song.patterns {
        let mut ins = 0;
        for r in p {
            if r.instrument != 0 {
                ins = r.instrument;
            }
            if let Note::On(n) = r.note
                && ins != 0
            {
                *counts.entry(ins).or_default().entry(n).or_default() += 1;
            }
        }
    }
    let typical = |ins: u8| counts.get(&ins).and_then(|c| c.iter().max_by_key(|(n, k)| (**k, **n)).map(|(n, _)| *n)).unwrap_or(MIDDLE);

    // Instruments and their tables, one after another.
    let tables = &mut g.tables;
    for (n, i) in song.instruments.iter().enumerate() {
        let mut gi = GtInstrument { ad: i.attack_decay, sr: i.sustain_release, name: i.name.chars().take(16).collect(), ..GtInstrument::default() };
        gi.gate = if i.gate == 0 { 0xC0 | 2 } else { i.gate | if i.hard_restart { 0 } else { 0x80 } };
        gi.first_wave = match i.first_wave {
            // An instrument that only command D starts plays no notes.
            0 if !counts.contains_key(&(n as u8 + 1)) => 0x09,
            0 => {
                report.note(cc_lang::t!("instruments without a first frame begin with 09, the test bit, a frame before their wave table"));
                0x09
            }
            w => w,
        };
        // Wave: none, for an instrument whose wave program only command D starts. Programs that are already in a
        // table, also as the end of another, are used again.
        if !i.wave.is_empty() {
            gi.wave = gt_place(&mut tables[WAVE], &mut report, |start, report| {
                let mut rows: Vec<(u8, u8)> = i
                    .wave
                    .iter()
                    .map(|s| match *s {
                        WaveStep::Step { wave, pitch } => {
                            let l = match wave {
                                None => 0x00,
                                Some(w @ 0x10..=0xDF) => w,
                                Some(w @ 0x00..=0x0F) => 0xE0 | w,
                                Some(w) => {
                                    report.note(cc_lang::t!("waveform {w:02X} can't be in GoatTracker's wave table: it became {:02X}", w & 0xDF));
                                    w & 0xDF
                                }
                            };
                            (l, gt_pitch(pitch, report))
                        }
                        WaveStep::Wait { frames, pitch } => (frames, gt_pitch(pitch, report)),
                        WaveStep::Loop(to) => (0xFF, (start + to + 1) as u8),
                    })
                    .collect();
                if !matches!(i.wave.last(), Some(WaveStep::Loop(_))) {
                    rows.push((0xFF, 0));
                }
                rows
            });
        }
        if !i.pulse.is_empty() {
            gi.pulse = gt_place(&mut tables[PULSE], &mut report, |start, _| {
                let mut rows: Vec<(u8, u8)> = i
                    .pulse
                    .iter()
                    .map(|s| match *s {
                        PulseStep::Set(v) => (0x80 | (v >> 8) as u8, v as u8),
                        PulseStep::Sweep { speed, frames } => (frames, speed as u8),
                        PulseStep::Loop(to) => (0xFF, (start + to + 1) as u8),
                    })
                    .collect();
                if !matches!(i.pulse.last(), Some(PulseStep::Loop(_))) {
                    rows.push((0xFF, 0));
                }
                rows
            });
        }
        // Filter: a step that sets everything takes two rows.
        if !i.filter.is_empty() {
            gi.filter = gt_place(&mut tables[FILTER], &mut report, |start, _| {
                let mut rows_at = vec![];
                let mut at = start;
                for s in &i.filter {
                    rows_at.push(at);
                    at += if matches!(s, FilterStep::Set { .. }) { 2 } else { 1 };
                }
                let mut rows = vec![];
                for s in &i.filter {
                    match *s {
                        FilterStep::Set { kind, cutoff, resonance, voices } => rows.extend([(0x80 | kind << 4, resonance << 4 | voices), (0x00, cutoff)]),
                        FilterStep::Sweep { speed, frames } => rows.push((frames, speed as u8)),
                        FilterStep::Cutoff(c) => rows.push((0x00, c)),
                        FilterStep::Loop(to) => rows.push((0xFF, (rows_at[to] + 1) as u8)),
                    }
                }
                if !matches!(i.filter.last(), Some(FilterStep::Loop(_))) {
                    rows.push((0xFF, 0));
                }
                rows
            });
        }
        // Vibrato
        if i.vibrato.speed > 0 && i.vibrato.depth > 0 {
            let step = step_of(i.vibrato.depth, typical(n as u8 + 1));
            gi.vibrato = speed_index((i.vibrato.speed.saturating_sub(2).min(0x7F), step.min(255) as u8), &mut speeds)?;
            gi.vibrato_delay = i.vibrato.delay.saturating_add(1);
        }
        g.instruments.push(gi);
    }

    // Patterns. The width of command 8 is a small pulse program.
    let mut pulse_programs: HashMap<u8, u8> = HashMap::new();
    let mut silent = None;
    for (p, rows) in song.patterns.iter().enumerate() {
        if rows.len() > ROWS {
            return Err(cc_lang::t!("pattern {p:02X} has {} rows; GoatTracker has up to {ROWS}", rows.len()));
        }
        let mut out = vec![];
        let mut note = MIDDLE;
        let mut active: Option<[u8; 2]> = None;
        for r in rows {
            let n = match r.note {
                Note::None => REST,
                Note::Off => KEY_OFF,
                Note::Gate => KEY_ON,
                Note::On(x) if x <= LAST_NOTE - FIRST_NOTE => {
                    note = x;
                    FIRST_NOTE + x
                }
                Note::On(_) => return Err(cc_lang::t!("pattern {p:02X}: GoatTracker's highest note is G#7")),
            };
            if matches!(r.note, Note::On(_)) && r.command.map(|c| c.0) != Some(3) {
                active = None;
            }
            let command: [u8; 2] = match r.command {
                None => active.unwrap_or([0, 0]),
                Some((0, _)) => {
                    active = None;
                    [0, 0]
                }
                Some((c @ 1..=3, v)) => {
                    let c = if c == 3 && v == 0 {
                        [3, 0]
                    } else {
                        let s = v as u16 * 4;
                        [c, speed_index(((s >> 8) as u8, s as u8), &mut speeds)?]
                    };
                    active = Some(c);
                    c
                }
                Some((4, v)) => {
                    let c = [4, speed_index(((v >> 4).saturating_sub(2), step_of(v & 15, note).min(255) as u8), &mut speeds)?];
                    active = Some(c);
                    c
                }
                Some((c @ (5..=7), v)) => [c, v],
                Some((8, v)) => {
                    let width = (v as u16) << 4;
                    let index = match pulse_programs.get(&v) {
                        Some(i) => *i,
                        None => {
                            let (left, right) = &mut tables[PULSE];
                            if left.len() + 2 > TABLE {
                                return Err(cc_lang::t!("the pulse table would have more than 255 entries"));
                            }
                            left.extend([0x80 | (width >> 8) as u8, 0xFF]);
                            right.extend([width as u8, 0]);
                            let i = left.len() as u8 - 1;
                            pulse_programs.insert(v, i);
                            i
                        }
                    };
                    [9, index]
                }
                Some((9, v)) => [12, v],
                Some((10, v)) => [11, v],
                Some((11, _)) => {
                    report.note(cc_lang::t!("command B, the filter's type alone, has no counterpart in GoatTracker and was left out"));
                    [0, 0]
                }
                Some((12, v)) => [13, v & 15],
                Some((13, v)) => match (v as usize).checked_sub(1).and_then(|i| Some((song.instruments.get(i)?, g.instruments.get(i)?))) {
                    Some((i, gi)) => {
                        let programs = [(!i.wave.is_empty(), 8, gi.wave), (!i.pulse.is_empty(), 9, gi.pulse), (!i.filter.is_empty(), 10, gi.filter)];
                        let mut have = programs.iter().filter(|p| p.0);
                        match (have.next(), have.next()) {
                            (Some(&(_, c, at)), more) => {
                                if more.is_some() {
                                    report.note(cc_lang::t!("command D with more than one program became GoatTracker's 8XY, 9XY or AXY for the first"));
                                }
                                [c, at]
                            }
                            _ => [0, 0],
                        }
                    }
                    None => [0, 0],
                },
                Some((14, 0)) => [14, 0],
                Some((14, v)) => {
                    let frames = |x: u8| if x == 0 { 16 } else { x };
                    [14, speed_index((frames(v >> 4), frames(v & 15)), &mut speeds)?]
                }
                Some((15, v)) if v & 0x7F == 0 || v & 0x7F >= 3 => [15, v],
                Some((15, v)) => {
                    report.note(cc_lang::t!("tempos 1 and 2 became 3, GoatTracker's fastest"));
                    [15, v & 0x80 | 3]
                }
                Some(_) => [0, 0],
            };
            out.push([n, r.instrument, command[0], command[1]]);
        }
        g.patterns.push(out);
    }

    // Orderlists. "end" has no counterpart: the voice loops over a silent pattern.
    for (n, t) in song.tunes.iter().enumerate() {
        if t.tempo != 6 && n == 0 {
            report.note(cc_lang::t!("a tempo other than 6 is in instrument 63, as GoatTracker reads it"));
        }
        let mut voices: [GtOrders; 3] = Default::default();
        for (v, list) in t.voices.iter().take(3).enumerate() {
            let mut entries = vec![];
            let mut at = vec![];
            let mut restart = 0;
            for o in list {
                at.push(entries.len());
                match *o {
                    Order::Pattern(p) => entries.push(p),
                    Order::Transpose(x) if (-15..=14).contains(&x) => entries.push((0xF0 + x as i16) as u8),
                    Order::Transpose(_) => return Err(cc_lang::t!("{}, voice {}: GoatTracker transposes by -15 to +14", t.name, v + 1)),
                    Order::Loop(to) => restart = at[to] as u8,
                    Order::End => {
                        let s = *silent.get_or_insert_with(|| {
                            g.patterns.push(vec![[KEY_OFF, 0, 0, 0]]);
                            g.patterns.len() as u8 - 1
                        });
                        restart = entries.len() as u8;
                        entries.push(s);
                        report.note(cc_lang::t!("\"end\" became a loop over a silent pattern"));
                    }
                }
            }
            // GoatTracker wants a pattern last.
            while entries.last().is_some_and(|e| *e >= 0xD0) {
                entries.pop();
                report.note(cc_lang::t!("a transpose at the end of an orderlist was left out"));
            }
            if entries.len() > 254 {
                return Err(cc_lang::t!("{}, voice {}: GoatTracker's orderlists have up to 254 entries", t.name, v + 1));
            }
            let last = entries.len().saturating_sub(1) as u8;
            voices[v] = GtOrders { entries, restart: restart.min(last) };
        }
        g.orders.push(voices);
    }
    if g.patterns.len() > PATTERNS {
        return Err(cc_lang::t!("GoatTracker has up to {PATTERNS} patterns"));
    }
    // The tempo: instrument 63's attack/decay.
    let tempo = song.tunes[0].tempo;
    if tempo != 6 {
        if g.instruments.len() == 63 {
            report.note(cc_lang::t!("the tempo didn't fit: all 63 instruments are used"));
        } else {
            g.instruments.resize(62, GtInstrument::default());
            g.instruments.push(GtInstrument { ad: tempo.max(2), ..GtInstrument::default() });
        }
    }
    g.tables[SPEED] = (speeds.iter().map(|s| s.0).collect(), speeds.iter().map(|s| s.1).collect());
    for (t, what) in [(WAVE, cc_lang::t!("wave tables")), (PULSE, cc_lang::t!("pulse tables")), (FILTER, cc_lang::t!("filter tables"))] {
        if g.tables[t].0.len() > TABLE {
            return Err(cc_lang::t!("the instruments' {what} have more than {TABLE} rows together"));
        }
    }
    Ok((g.write(), report.lines()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A song in the form both sides share: first frames, loops, lasting commands written once.
    fn shared() -> Song {
        let mut s = Song::new();
        s.title = "TITLE".into();
        s.author = "Somebody".into();
        s.released = "2026".into();
        s.hard_restart = (0x0F, 0x00);
        s.effects.clear();
        for i in &mut s.instruments {
            i.first_wave = 0x09;
        }
        s.instruments[0].filter = vec![
            FilterStep::Set { kind: 1, cutoff: 0x20, resonance: 0xF, voices: 1 },
            FilterStep::Sweep { speed: 2, frames: 40 },
            FilterStep::Cutoff(0x30),
            FilterStep::Loop(1),
        ];
        s.patterns[0][4].command = Some((4, 0x32));
        s.patterns[0][5].command = Some((0, 0));
        s.patterns[1][1].command = Some((8, 0x48));
        s.patterns[1][4].command = Some((1, 0x10));
        s.patterns[1][5].command = Some((0, 0));
        s.patterns[2][2].command = Some((5, 0x09));
        s
    }

    #[test]
    fn there_and_back() {
        let song = shared();
        let (bytes, report) = export(&song).unwrap();
        assert!(report.is_empty(), "{report:?}");
        assert_eq!(&bytes[..4], b"GTS5");
        let g = GtSong::read(&bytes).unwrap();
        assert_eq!(g.write(), bytes, "the file itself there and back");
        let back = import(&bytes).unwrap();
        assert!(back.report.is_empty(), "{:?}", back.report);
        assert_eq!(back.song.write(), song.write());
    }

    #[test]
    fn what_changes_on_the_way() {
        let mut song = Song::new();
        song.tunes[0].voices[0] = vec![Order::Pattern(0), Order::End];
        song.patterns[0][0].command = Some((11, 0x10));
        let (bytes, report) = export(&song).unwrap();
        let text = report.join("\n");
        for part in ["first frame", "\"end\"", "command B", "sound effects", "hard restart"] {
            assert!(text.contains(part), "{part}: {text}");
        }
        // Voice 1 plays pattern 0, then the silent pattern for ever.
        let g = GtSong::read(&bytes).unwrap();
        let silent = g.patterns.len() as u8 - 1;
        assert_eq!(g.orders[0][0], GtOrders { entries: vec![0, silent], restart: 1 });
        assert_eq!(g.patterns[silent as usize], [[KEY_OFF, 0, 0, 0]]);
    }

    /// A small song of GoatTracker's own kind: shared tables, delays, a command in the wave table, repeats.
    #[test]
    fn goattracker_song() {
        let mut g = GtSong { name: "a tune".into(), ..GtSong::default() };
        // Instrument 1: wave from row 1: 41 +0, delay 2 then +12, jump back to 1. Instrument 2 starts at row 2.
        g.tables[WAVE] = (vec![0x41, 0x02, 0xF5, 0xFF], vec![0x00, 0x0C, 0x08, 0x01]);
        g.tables[PULSE] = (vec![0x88, 0x20, 0xFF, 0x84, 0xFF], vec![0x00, 0x10, 0x02, 0x00, 0x00]);
        g.tables[FILTER] = (vec![0x90, 0x00, 0xFF], vec![0xF1, 0x40, 0x00]);
        g.tables[SPEED] = (vec![0x03, 0x00], vec![0x20, 0x40]);
        g.instruments = vec![
            GtInstrument { ad: 0x09, sr: 0xA9, wave: 1, pulse: 1, filter: 1, vibrato: 1, vibrato_delay: 5, gate: 2, first_wave: 0x09, name: "lead one".into() },
            GtInstrument { ad: 0x00, sr: 0xF0, wave: 2, gate: 0x82, first_wave: 0x09, name: "2nd".into(), ..GtInstrument::default() },
        ];
        g.patterns = vec![
            vec![[FIRST_NOTE + 48, 1, 0, 0], [REST, 0, 4, 1], [REST, 0, 4, 1], [REST, 0, 0, 0], [KEY_OFF, 0, 9, 4], [FIRST_NOTE + 50, 2, 1, 2]],
            vec![[KEY_ON, 0, 0x0F, 0x05], [REST, 0, 0x0E, 0x01]],
        ];
        g.orders = vec![[
            GtOrders { entries: vec![0xD3, 0x00, 0xF2, 0x01], restart: 2 },
            GtOrders { entries: vec![0x01], restart: 0 },
            GtOrders { entries: vec![0x00], restart: 0 },
        ]];
        let i = import(&g.write()).unwrap();
        let s = &i.song;
        assert_eq!(s.tunes[0].name, "A_TUNE");
        assert_eq!(crate::goattracker::tests::orders(&s.tunes[0].voices[0]), "00 00 00 00 +2 01 loop 4");
        let lead = &s.instruments[0];
        assert_eq!(lead.name, "LEAD_ONE");
        assert_eq!(lead.wave.iter().map(WaveStep::text).collect::<Vec<_>>(), ["41 +0", "wait 2 +12", ".. =", "loop 0"]);
        assert_eq!(lead.pulse.iter().map(PulseStep::text).collect::<Vec<_>>(), ["set 800", "sweep +16 32", "loop 1"]);
        assert_eq!(lead.filter.iter().map(FilterStep::text).collect::<Vec<_>>(), ["set low 40 F 1"]);
        assert_eq!((lead.vibrato.delay, lead.vibrato.speed), (4, 5));
        assert!(lead.vibrato.depth > 0);
        assert_eq!((lead.gate, lead.hard_restart, lead.first_wave), (2, true, 0x09));
        let second = &s.instruments[1];
        assert_eq!(second.name, "INSTRUMENT_02_2ND");
        assert!(!second.hard_restart);
        // The rows: the vibrato once, then stopped; key off with a pulse width; the portamento's speed / 4.
        let rows: Vec<String> = s.patterns[0].iter().map(Row::text).collect();
        assert_eq!(rows[1].len(), 10);
        assert!(rows[1].starts_with("... .. 45"), "{rows:?}");
        assert_eq!(rows[2], "... .. ...");
        assert_eq!(rows[3], "... .. 000");
        assert_eq!(rows[4], "=== .. 840");
        assert_eq!(rows[5], "D-4 02 110");
        assert_eq!(s.patterns[1][0].text(), "+++ .. F05");
        let report = i.report.join("\n");
        for part in ["command 5 in a wave table", "funktempo"] {
            assert!(report.contains(part), "{part}: {report}");
        }
    }

    fn orders(o: &[Order]) -> String {
        cc_assets::song::orders_text(o)
    }

    #[test]
    fn wrong_files() {
        assert!(import(b"MThd").unwrap_err().contains("GTS"));
        assert!(import(b"GTS5abc").unwrap_err().contains("early"));
        assert!(import(b"GTS!").unwrap_err().contains("newer GoatTracker"));
    }
}
