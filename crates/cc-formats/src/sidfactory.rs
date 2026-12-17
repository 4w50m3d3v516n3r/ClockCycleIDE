//! SID Factory II's songs (`.sf2`): a C64 program of the driver with the song's tables, and a header in front that says
//! where everything is (SID Factory II's `driver_info.cpp`, `datasource_sequence.cpp`, `datasource_orderlist.cpp` and
//! `notes_driver11.txt`). The standard driver 11 comes over into ours, as near as ours can play it; every driver plays
//! as it is in the SID player, which calls the driver's own init and update.

use std::collections::HashMap;

use cc_assets::free_name;
use cc_assets::song::{FilterStep, Instrument, Model, Note, Order, Pitch, PulseStep, Row, Song, Tune, Vibrato, Video, WaveStep};

use crate::goattracker::{Imported, Report, depth_of, semitone};

/// Attack and decay, sustain and release.
pub(crate) type Envelope = (u8, u8);

/// The first word after the load address.
const ID: u16 = 0x1337;
/// A table's step that jumps: in the wave, pulse and filter tables, and in the tempo table.
const JUMP: u8 = 0x7F;
/// Steps of a program before it is cut.
const LONGEST: usize = 200;

#[derive(Clone, Debug)]
struct Table {
    kind: u8,
    name: String,
    column_major: bool,
    address: u16,
    columns: u16,
    rows: u16,
}

/// A song of SID Factory II, as it is in the C64's memory.
#[derive(Clone)]
pub struct Sf2 {
    memory: Vec<u8>,
    pub load: u16,
    /// The first address after the program.
    pub end: u32,
    pub driver: String,
    /// Driver 11.04: 11 and 4.
    pub version: (u8, u8),
    pub init: u16,
    pub update: u16,
    tables: Vec<Table>,
    tracks: u8,
    orders: (u16, u16),
    sequences: u8,
    sequence: (u16, u16),
}

/// The driver's texts are the C64's screen codes.
fn text(codes: &[u8]) -> String {
    codes
        .iter()
        .map(|&c| match c {
            1..=26 => (b'a' + c - 1) as char,
            0x20..=0x3F => c as char,
            0x41..=0x5A => c as char,
            _ => ' ',
        })
        .collect::<String>()
        .trim()
        .to_string()
}

impl Sf2 {
    pub fn read(bytes: &[u8]) -> Result<Sf2, String> {
        if bytes.len() < 8 {
            return Err(cc_lang::t!("this isn't a SID Factory II song: it is too short"));
        }
        let load = u16::from_le_bytes([bytes[0], bytes[1]]);
        let end = load as u32 + bytes.len() as u32 - 2;
        if end > 0x10000 {
            return Err(cc_lang::t!("this isn't a SID Factory II song: it doesn't fit into a C64"));
        }
        let mut memory = vec![0u8; 0x10000];
        memory[load as usize..end as usize].copy_from_slice(&bytes[2..]);
        let word = |a: usize| u16::from_le_bytes([memory[a & 0xFFFF], memory[(a + 1) & 0xFFFF]]);
        if word(load as usize) != ID {
            return Err(cc_lang::t!("this isn't a SID Factory II song: its header is missing"));
        }
        let mut s = Sf2 {
            load,
            end,
            driver: String::new(),
            version: (0, 0),
            init: 0,
            update: 0,
            tables: vec![],
            tracks: 0,
            orders: (0, 0),
            sequences: 0,
            sequence: (0, 0),
            memory: vec![],
        };
        let (mut common, mut music) = (false, false);
        let mut a = load as usize + 2;
        for _ in 0..32 {
            let id = memory[a];
            if id == 0xFF {
                break;
            }
            let size = memory[a + 1] as usize;
            let b = a + 2;
            let string = |from: usize| -> (String, usize) {
                let n = memory[from..].iter().take(64).position(|&c| c == 0).unwrap_or(0);
                (text(&memory[from..from + n]), from + n + 1)
            };
            match id {
                1 => {
                    let (name, c) = string(b + 3);
                    s.driver = name;
                    s.version = (memory[c + 4], memory[c + 5]);
                }
                2 => {
                    (s.init, s.update) = (word(b), word(b + 4));
                    common = true;
                }
                3 => {
                    let mut c = b;
                    while memory[c] != 0xFF && c < b + size {
                        let kind = memory[c];
                        let (name, d) = string(c + 3);
                        s.tables.push(Table { kind, name, column_major: memory[d] == 1, address: word(d + 5), columns: word(d + 7), rows: word(d + 9) });
                        c = d + 12;
                    }
                }
                5 => {
                    s.tracks = memory[b];
                    s.orders = (word(b + 1), word(b + 3));
                    s.sequences = memory[b + 5];
                    s.sequence = (word(b + 6), word(b + 8));
                    music = true;
                }
                _ => {}
            }
            a = b + size;
        }
        if !common || !music {
            return Err(cc_lang::t!("this SID Factory II song's header has no driver or no music"));
        }
        s.memory = memory;
        Ok(s)
    }

    fn byte(&self, a: usize) -> u8 {
        self.memory[a & 0xFFFF]
    }

    /// The bytes of the program, from `load` on: the driver with the song.
    pub fn program(&self) -> &[u8] {
        &self.memory[self.load as usize..self.end as usize]
    }

    fn table(&self, kind: u8, name: &str) -> Option<&Table> {
        self.tables.iter().find(|t| if kind != 0 { t.kind == kind } else { t.kind == 0 && t.name.eq_ignore_ascii_case(name) })
    }

    fn cell(&self, t: &Table, row: usize, column: usize) -> u8 {
        if row >= t.rows as usize || column >= t.columns as usize {
            return 0;
        }
        let i = if t.column_major { column * t.rows as usize + row } else { row * t.columns as usize + column };
        self.byte(t.address as usize + i)
    }

    /// A track's orderlist, unpacked: the bytes up to and with its end.
    fn orderlist(&self, track: usize) -> Vec<u8> {
        let a = self.byte(self.orders.0 as usize + track) as usize | (self.byte(self.orders.1 as usize + track) as usize) << 8;
        let mut out = vec![];
        for i in 0..256 {
            let v = self.byte(a + i);
            out.push(v);
            if v == 0xFE {
                break;
            }
            if v == 0xFF {
                out.push(self.byte(a + i + 1));
                break;
            }
        }
        out
    }

    /// A sequence's events: note, instrument, command and whether the note is tied. 0x80: none.
    fn events(&self, n: usize) -> Vec<Event> {
        let a = self.byte(self.sequence.0 as usize + n) as usize | (self.byte(self.sequence.1 as usize + n) as usize) << 8;
        let mut out = vec![];
        let mut duration = 0;
        let mut i = 0;
        while i < 256 && out.len() < 1024 {
            let mut v = self.byte(a + i);
            i += 1;
            if v == 0x7F {
                break;
            }
            let mut e = Event { note: 0, instrument: None, command: None, tied: false, filled: false };
            if v >= 0xC0 {
                e.command = Some(v & 0x3F);
                v = self.byte(a + i);
                i += 1;
            }
            if v >= 0xA0 {
                e.instrument = Some(v & 0x1F);
                v = self.byte(a + i);
                i += 1;
            }
            if v >= 0x80 {
                duration = v & 0x0F;
                e.tied = v & 0x10 != 0;
                v = self.byte(a + i);
                i += 1;
            }
            e.note = v & 0x7F;
            let hold = if e.note != 0 { 0x7E } else { 0 };
            out.push(e);
            for _ in 0..duration {
                out.push(Event { note: hold, instrument: None, command: None, tied: false, filled: true });
            }
        }
        out
    }
}

/// SID Factory II adds slides and vibrato to the pitch of the wave program; ours changes the frequency, and a step
/// with a pitch sets it again. A step whose pitch is the one before it, from wherever it is reached, keeps it.
pub(crate) fn keep_pitch(mut steps: Vec<WaveStep>) -> Vec<WaveStep> {
    let pitch = |s: &WaveStep| match s {
        WaveStep::Step { pitch, .. } | WaveStep::Wait { pitch, .. } => Some(*pitch),
        WaveStep::Loop(_) => None,
    };
    let original: Vec<Option<Pitch>> = steps.iter().map(pitch).collect();
    for i in 0..steps.len() {
        let Some(p @ Pitch::Relative(_)) = original[i] else { continue };
        // Before the first step: the note itself.
        let mut before = vec![if i == 0 { Some(Pitch::Relative(0)) } else { original[i - 1] }];
        for (j, s) in steps.iter().enumerate() {
            if matches!(s, WaveStep::Loop(n) if *n == i) {
                before.push(if j == 0 { None } else { original[j - 1] });
            }
        }
        if before.iter().all(|b| *b == Some(p)) {
            match &mut steps[i] {
                WaveStep::Step { pitch, .. } | WaveStep::Wait { pitch, .. } => *pitch = Pitch::Keep,
                WaveStep::Loop(_) => {}
            }
        }
    }
    steps
}

/// What lasts in a track from sequence to sequence: the instrument, the command and the envelope of T9.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
struct State {
    ins: Option<u8>,
    active: Option<u8>,
    adsr9: Option<(u8, u8)>,
}

#[derive(Clone, Copy, Debug)]
struct Event {
    /// 0: gate off, 1 to $6F: a note, $7E: it goes on.
    note: u8,
    instrument: Option<u8>,
    command: Option<u8>,
    tied: bool,
    /// Made from the event's duration, not written.
    filled: bool,
}

/// A signed 12-bit value.
fn signed12(high: u8, low: u8) -> i32 {
    let v = ((high as i32 & 15) << 8) | low as i32;
    if v >= 0x800 { v - 0x1000 } else { v }
}

/// Ours sweeps for at most 127 frames in a step.
pub(crate) fn split(frames: u8) -> impl Iterator<Item = u8> {
    let n = frames.div_ceil(127);
    (0..n).map(move |i| if i + 1 < n { 127 } else { frames - 127 * (n - 1) })
}

/// A program of one of driver 11's tables from a row on. `convert` gives a row's steps, or None where the program ends.
fn trace<S>(
    sf: &Sf2,
    t: &Table,
    start: u8,
    jump: (usize, usize),
    mut convert: impl FnMut(usize, &mut Vec<S>) -> bool,
    lp: impl Fn(usize) -> S,
    report: &mut Report,
) -> Vec<S> {
    let mut steps = vec![];
    let mut seen: HashMap<usize, usize> = HashMap::new();
    let mut row = start as usize;
    let mut jumps = 0;
    while row < t.rows as usize {
        if let Some(&n) = seen.get(&row) {
            steps.push(lp(n));
            break;
        }
        if sf.cell(t, row, 0) == JUMP {
            let to = sf.cell(t, row, jump.1) as usize;
            jumps += 1;
            // To itself: the program stays where it is.
            if to == row || jumps > 256 {
                break;
            }
            let _ = jump.0;
            row = to;
            continue;
        }
        seen.insert(row, steps.len());
        if !convert(row, &mut steps) {
            break;
        }
        row += 1;
        if steps.len() > LONGEST {
            report.note(cc_lang::t!("a program of the table {} that is too long was cut", t.name));
            break;
        }
    }
    steps
}

/// The things of a song that ours keeps, for each table.
struct Driver11<'a> {
    sf: &'a Sf2,
    wave: Table,
    pulse: Table,
    filter: Table,
    arp: Option<Table>,
    tempo: Option<Table>,
}

impl Driver11<'_> {
    fn wave_program(&self, start: u8, report: &mut Report) -> Vec<WaveStep> {
        let (sf, t) = (self.sf, &self.wave);
        let mut notes = |what: &str| report.note(what.to_string());
        let mut odd = vec![];
        let steps = trace(
            sf,
            t,
            start,
            (0, 1),
            |row, steps| {
                let (w, s) = (sf.cell(t, row, 0), sf.cell(t, row, 1));
                let pitch = match s {
                    // The driver adds in 7 bits: from $60 on the note goes down.
                    0..=0x5F => Pitch::Relative(s as i8),
                    0x60..=0x7F => Pitch::Relative((s as i16 - 0x80) as i8),
                    0x80 => {
                        odd.push(cc_lang::t!("wave steps with the note C-0 got C#0"));
                        Pitch::Absolute(1)
                    }
                    0x81..=0xDF if s - 0x80 < cc_assets::song::NOTES => Pitch::Absolute(s - 0x80),
                    _ => {
                        odd.push(cc_lang::t!("wave steps with a note above B-7 got the note's pitch"));
                        Pitch::Relative(0)
                    }
                };
                let wave = match w {
                    0xE0..=0xFF => {
                        odd.push(cc_lang::t!("waveforms E0 to FF, three or four at once, became silent"));
                        w & 15
                    }
                    _ => w,
                };
                steps.push(WaveStep::Step { wave: Some(wave), pitch });
                true
            },
            WaveStep::Loop,
            &mut Report::default(),
        );
        for o in odd {
            notes(&o);
        }
        keep_pitch(steps)
    }

    fn pulse_program(&self, start: u8, report: &mut Report) -> Vec<PulseStep> {
        let (sf, t) = (self.sf, &self.pulse);
        let mut odd = vec![];
        let steps = trace(
            sf,
            t,
            start,
            (0, 2),
            |row, steps| {
                let (a, b, frames) = (sf.cell(t, row, 0), sf.cell(t, row, 1), sf.cell(t, row, 2));
                if a & 0x80 != 0 {
                    steps.push(PulseStep::Set(((a as u16 & 15) << 8) | b as u16));
                    if frames > 1 {
                        steps.extend(split(frames - 1).map(|f| PulseStep::Sweep { speed: 0, frames: f }));
                    }
                    frames != 0
                } else {
                    let v = signed12(a, b);
                    if !(-128..=127).contains(&v) {
                        odd.push(cc_lang::t!("pulse sweeps of more than 127 a frame became 127"));
                    }
                    if frames == 0 {
                        return false;
                    }
                    steps.extend(split(frames).map(|f| PulseStep::Sweep { speed: v.clamp(-128, 127) as i8, frames: f }));
                    true
                }
            },
            PulseStep::Loop,
            report,
        );
        for o in odd {
            report.note(o);
        }
        steps
    }

    fn filter_program(&self, start: u8, report: &mut Report) -> Vec<FilterStep> {
        let (sf, t) = (self.sf, &self.filter);
        let mut odd = vec![];
        let steps = trace(
            sf,
            t,
            start,
            (0, 2),
            |row, steps| {
                let (a, b, c) = (sf.cell(t, row, 0), sf.cell(t, row, 1), sf.cell(t, row, 2));
                if a >= 0x80 {
                    // Passband 9 to F: low, band and high in bits 0 to 2. The cutoff has 12 bits, the SID 11 and ours 8.
                    let cutoff = (((a as u16 & 15) << 8 | b as u16) >> 4) as u8;
                    steps.push(FilterStep::Set { kind: (a >> 4) & 7, cutoff, resonance: c >> 4, voices: c & 7 });
                    true
                } else {
                    let v = signed12(a, b);
                    if v % 16 != 0 {
                        odd.push(cc_lang::t!("filter sweeps finer than ours became a little faster or slower"));
                    }
                    if c == 0 {
                        return false;
                    }
                    let speed = if v == 0 { 0 } else { (v as f64 / 16.0).round().clamp(-128.0, 127.0) as i8 };
                    let speed = if speed == 0 && v != 0 { v.signum() as i8 } else { speed };
                    steps.extend(split(c).map(|f| FilterStep::Sweep { speed, frames: f }));
                    true
                }
            },
            FilterStep::Loop,
            report,
        );
        for o in odd {
            report.note(o);
        }
        steps
    }

    /// The wave table's program from a row, with an arpeggio beside it that begins at a row of the arpeggio table and
    /// takes a step every `speed` frames. Both go on each frame: the waveform and the pitch come from the wave table,
    /// the arpeggio's semitones are added. Ours has one program: they become one, until both come back to where they
    /// were.
    fn combined(&self, wave: u8, speed: u8, start: u8, early: bool, report: &mut Report) -> Vec<WaveStep> {
        let Some(at) = &self.arp else {
            report.note(cc_lang::t!("arpeggios without an arpeggio table were left out"));
            return self.wave_program(wave, report);
        };
        let (sf, wt) = (self.sf, &self.wave);
        let speed = speed as usize;
        // A row after its jumps, and whether the program stays where it is.
        let resolve = |mut r: usize| -> (usize, bool) {
            for _ in 0..256 {
                if r >= wt.rows as usize {
                    return (r, true);
                }
                if sf.cell(wt, r, 0) != JUMP {
                    return (r, false);
                }
                let to = sf.cell(wt, r, 1) as usize;
                if to == r {
                    return (r, true);
                }
                r = to;
            }
            (r, true)
        };
        let arp_row = |mut a: usize| -> usize {
            for _ in 0..16 {
                let v = sf.cell(at, a, 0);
                if v < 0x70 {
                    return a;
                }
                a = start as usize + (v & 15) as usize;
            }
            a
        };
        let mut steps = vec![];
        let mut seen: HashMap<(usize, bool, usize, usize), usize> = HashMap::new();
        let (mut w, mut a, mut t) = (wave as usize, start as usize, 0);
        // With the oscillator's reset the note begins a frame before its row, and the arpeggio with it.
        if early {
            t += 1;
            if t >= speed {
                t = 0;
                a = arp_row(a) + 1;
            }
        }
        let mut last: Option<(u8, u8)> = None;
        loop {
            let (wr, stuck) = resolve(w);
            let ar = arp_row(a);
            if let Some(&n) = seen.get(&(wr, stuck, ar, t)) {
                steps.push(WaveStep::Loop(n));
                break;
            }
            if steps.len() >= 96 {
                report.note(cc_lang::t!("an arpeggio beside a long wave program was cut"));
                break;
            }
            seen.insert((wr, stuck, ar, t), steps.len());
            if !stuck {
                last = Some((sf.cell(wt, wr, 0), sf.cell(wt, wr, 1)));
            }
            let offset = sf.cell(at, ar, 0) as i16;
            let (wave, pitch) = match last {
                None => (None, Pitch::Relative(offset.clamp(-32, 95) as i8)),
                Some((v, s)) => {
                    let wave = if v >= 0xE0 { v & 15 } else { v };
                    let pitch = match s {
                        // The wave table's semitones, or else the arpeggio's.
                        0 => Pitch::Relative(offset.clamp(-32, 95) as i8),
                        1..=0x5F => Pitch::Relative(s as i8),
                        0x60..=0x7F => Pitch::Relative((s as i16 - 0x80) as i8),
                        0x80 => Pitch::Absolute(1),
                        _ => Pitch::Absolute((s - 0x80).min(cc_assets::song::NOTES - 1)),
                    };
                    (Some(wave), pitch)
                }
            };
            steps.push(WaveStep::Step { wave, pitch });
            w = if stuck { wr } else { wr + 1 };
            t += 1;
            if t >= speed {
                t = 0;
                a = ar + 1;
            }
        }
        keep_pitch(steps)
    }

    /// The frames of the rows from a row of the tempo table: one value, two in turn, or more (the first is kept).
    fn tempo(&self, start: u8, report: &mut Report) -> Vec<u8> {
        let Some(t) = &self.tempo else { return vec![6] };
        let mut out = vec![];
        for row in start as usize..start as usize + 16 {
            let v = self.sf.cell(t, row, 0);
            if v == JUMP {
                break;
            }
            out.push(v.saturating_add(1));
        }
        if out.is_empty() {
            out.push(6);
        }
        if out.len() > cc_assets::song::GROOVE {
            report.note(cc_lang::t!("tempo programs of more than 8 values kept their first"));
            out.truncate(1);
        }
        out
    }
}

/// A SID Factory II song as ours. Only driver 11 can come over.
pub fn import(bytes: &[u8]) -> Result<Imported, String> {
    let sf = Sf2::read(bytes)?;
    if sf.version.0 != 11 {
        return Err(cc_lang::t!(
            "this song is made for SID Factory II's driver {}.{:02}; only driver 11's songs can come into the tracker. The SID player plays it as it is.",
            sf.version.0,
            sf.version.1
        ));
    }
    let mut report = Report::default();
    let need = |kind: u8, name: &str| sf.table(kind, name).cloned().ok_or_else(|| cc_lang::t!("this song has no table {name}"));
    let instruments = need(0x80, "instruments")?;
    let commands = need(0x81, "commands")?;
    let d = Driver11 {
        sf: &sf,
        wave: need(0, "wave")?,
        pulse: need(0, "pulse")?,
        filter: need(0, "filter")?,
        arp: sf.table(0, "arp").cloned(),
        tempo: sf.table(0, "tempo").cloned(),
    };
    let hr = sf.table(0, "hr").cloned();
    let init = sf.table(0, "init").cloned();

    // The sequences, and which instruments they use.
    let sequences: Vec<Vec<Event>> = (0..sf.sequences as usize).map(|n| sf.events(n)).collect();
    let orderlists: Vec<Vec<u8>> = (0..sf.tracks.min(3) as usize).map(|t| sf.orderlist(t)).collect();
    if sf.tracks > 3 {
        report.note(cc_lang::t!("only the first three tracks came over: ours has one SID"));
    }
    let used_sequences: Vec<usize> = {
        let mut u: Vec<usize> = orderlists.iter().flat_map(|o| o.iter().take(o.len().saturating_sub(1)).filter(|&&v| v < 0x80).map(|&v| v as usize)).collect();
        u.sort_unstable();
        u.dedup();
        u
    };
    let mut used_instruments = [false; 32];
    for &s in &used_sequences {
        for e in sequences.get(s).into_iter().flatten() {
            if let Some(i) = e.instrument {
                used_instruments[i as usize] = true;
            }
        }
    }
    let last = used_instruments.iter().rposition(|&u| u).unwrap_or(0);

    // Instruments: AD, SR, flags, filter, pulse and wave table's rows.
    let mut ours: Vec<Instrument> = vec![];
    let mut hard_restart: Option<(u8, u8)> = None;
    for (n, &used) in used_instruments.iter().enumerate().take(last + 1) {
        let cell = |c: usize| sf.cell(&instruments, n, c);
        let (ad, sr, flags, filter, pulse, wave) = (cell(0), cell(1), cell(2), cell(3), cell(4), cell(5));
        let mut x = Instrument::new(format!("INSTRUMENT_{:02X}", n + 1));
        (x.attack_decay, x.sustain_release) = (ad, sr);
        if flags & 0x80 != 0 {
            (x.gate, x.hard_restart) = (2, true);
            if let Some(hr) = &hr {
                let values = (sf.cell(hr, (flags & 7) as usize, 0), sf.cell(hr, (flags & 7) as usize, 1));
                match hard_restart {
                    None => hard_restart = Some(values),
                    Some(v) if v != values && used => report.note(cc_lang::t!("instruments with other hard restart values got the first one's")),
                    _ => {}
                }
            }
        } else {
            (x.gate, x.hard_restart) = (0, false);
        }
        // The oscillator's reset: SID Factory II writes $09 in the last frame before the note's row, ours in the
        // row's first frame, which would make every note a frame later. The reset is left out.
        x.first_wave = 0;
        if flags & 0x10 != 0 {
            report.note(cc_lang::t!("the oscillator's reset before notes was left out"));
        }
        if flags & 0x08 != 0 {
            report.note(cc_lang::t!("instruments that keep their pulse program from note to note start it again"));
        }
        x.wave = d.wave_program(wave, &mut report);
        x.pulse = d.pulse_program(pulse, &mut report);
        x.filter = if flags & 0x40 != 0 { d.filter_program(filter, &mut report) } else { vec![] };
        x.vibrato = Vibrato::default();
        ours.push(x);
    }
    if ours.is_empty() {
        ours.push(Instrument::new("INSTRUMENT_01".into()));
    }
    let real = ours.len();

    // Ta, Tb and Tc start a wave, pulse or filter program. Ours starts an instrument's programs with command D: one
    // instrument for each, with only that program.
    let command = |i: u8| (sf.cell(&commands, i as usize, 0), sf.cell(&commands, i as usize, 1), sf.cell(&commands, i as usize, 2));
    let mut helpers: HashMap<u8, u8> = HashMap::new();
    let mut used_commands: Vec<u8> = used_sequences.iter().flat_map(|&s| sequences.get(s).into_iter().flatten().filter_map(|e| e.command)).collect();
    used_commands.sort_unstable();
    used_commands.dedup();
    for &c in &used_commands {
        let (t, _, y) = command(c);
        let (what, wave, pulse, filter) = match t & 15 {
            0xA => ("FILTER", vec![], vec![], d.filter_program(y, &mut report)),
            0xB => ("WAVE", d.wave_program(y, &mut report), vec![], vec![]),
            0xC => ("PULSE", vec![], d.pulse_program(y, &mut report), vec![]),
            _ => continue,
        };
        if wave.is_empty() && pulse.is_empty() && filter.is_empty() {
            continue;
        }
        if ours.len() >= cc_assets::song::INSTRUMENTS {
            report.note(cc_lang::t!("no room for more instruments: commands that start a program were left out"));
            continue;
        }
        let mut h = Instrument::new(free_name(&format!("{what}_{c:02X}"), ours.iter().map(|i| i.name.as_str())));
        (h.wave, h.pulse, h.filter) = (wave, pulse, filter);
        ours.push(h);
        helpers.insert(c, ours.len() as u8);
    }

    // An arpeggio (T3) and an envelope of its own (T8, T9) go with the instrument: in ours they are an instrument of
    // their own, made when a note needs it.
    let mut variants: HashMap<(u8, Option<u8>, Option<Envelope>), u8> = HashMap::new();
    let mut variant = |ours: &mut Vec<Instrument>, report: &mut Report, ins: u8, arp: Option<u8>, adsr: Option<Envelope>| -> u8 {
        if arp.is_none() && adsr.is_none() || ins as usize >= real {
            return ins + 1;
        }
        if let Some(&n) = variants.get(&(ins, arp, adsr)) {
            return n;
        }
        if ours.len() >= cc_assets::song::INSTRUMENTS {
            report.note(cc_lang::t!("no room for more instruments: some arpeggios and envelopes were left out"));
            return ins + 1;
        }
        let mut x = ours[ins as usize].clone();
        let mut name = x.name.clone();
        if let Some(c) = arp {
            let (_, speed, start) = command(c);
            let early = sf.cell(&instruments, ins as usize, 2) & 0x10 != 0;
            x.wave = d.combined(sf.cell(&instruments, ins as usize, 5), speed.saturating_add(1), start, early, report);
            name = format!("{name}_ARP_{c:02X}");
        }
        if let Some((ad, sr)) = adsr {
            (x.attack_decay, x.sustain_release) = (ad, sr);
            name = format!("{name}_{ad:02X}{sr:02X}");
        }
        x.name = free_name(&name, ours.iter().map(|i| i.name.as_str()));
        ours.push(x);
        let n = ours.len() as u8;
        variants.insert((ins, arp, adsr), n);
        n
    };

    // Tempo: the init table's first row points into the tempo table.
    let tempo = d.tempo(init.as_ref().map_or(0, |t| sf.cell(t, 0, 0)), &mut report);

    // Slides, vibrato and portamento: in SID Factory II a command lasts until another comes, over new notes too; in
    // ours until the next note, so it is written again with each note.
    // Ours slides in the frames between rows, theirs in each frame: faster by as much.
    let frames = tempo.iter().map(|&t| t as f64).sum::<f64>() / tempo.len().max(1) as f64;
    let faster = frames / (frames - 1.0).max(1.0);
    let effect = |c: u8, note: u8| -> Option<(u8, u8)> {
        let (t, x, y) = command(c);
        let v16 = (x as u16) << 8 | y as u16;
        let quarter = |v: u32| ((v as f64 * faster / 4.0).round() as u32).clamp(1, 255) as u8;
        match t & 15 {
            0 if v16 == 0 => Some((0, 0)),
            0 if v16 < 0x8000 => Some((1, quarter(v16 as u32))),
            0 => Some((2, quarter(0x10000 - v16 as u32))),
            1 => Some((4, x.clamp(1, 15) << 4 | depth_of(semitone(note) >> (y & 15), note))),
            2 if v16 & 0x8000 != 0 => Some((0, 0)),
            2 => Some((3, ((v16 as u32 + 2) / 4).clamp(1, 255) as u8)),
            _ => None,
        }
    };

    // A track's instrument, command and envelope go on from sequence to sequence: a sequence becomes a pattern for
    // each state it begins in.
    let advance = |events: &[Event], mut st: State| -> State {
        for e in events {
            if let Some(i) = e.instrument
                && st.ins != Some(i)
            {
                st.ins = Some(i);
                st.adsr9 = None;
            }
            if let Some(c) = e.command {
                let (t, x, y) = command(c);
                st.active = None;
                match t & 15 {
                    0..=2 if effect(c, 48) != Some((0, 0)) => st.active = Some(c),
                    3 => st.active = Some(c),
                    9 => st.adsr9 = Some((x, y)),
                    _ => {}
                }
            }
        }
        st
    };
    let mut keys: Vec<(usize, State)> = vec![];
    let mut entry_keys: Vec<HashMap<usize, (usize, State)>> = vec![];
    for o in &orderlists {
        let mut st = State::default();
        let mut here = HashMap::new();
        for (i, &x) in o.iter().enumerate() {
            if x >= 0x80 {
                if x >= 0xFE {
                    break;
                }
                continue;
            }
            let Some(events) = sequences.get(x as usize) else {
                return Err(cc_lang::t!("an orderlist plays sequence {x:02X}, which isn't there"));
            };
            here.insert(i, (x as usize, st));
            if !keys.contains(&(x as usize, st)) {
                keys.push((x as usize, st));
            }
            st = advance(events, st);
        }
        entry_keys.push(here);
    }

    // Sequences become patterns, of at most 256 rows each.
    let mut patterns: Vec<Vec<Row>> = vec![];
    let mut parts: HashMap<(usize, State), Vec<u8>> = HashMap::new();
    for &(s, start) in &keys {
        let events = &sequences[s];
        let mut rows = vec![];
        let mut note = 48u8;
        let mut gate = true;
        // SID Factory II's instrument, the command that lasts, the envelope of T9 and of T8, and our instrument.
        let mut ins: Option<u8> = start.ins;
        let mut active: Option<u8> = start.active;
        let (mut adsr9, mut adsr8): (Option<Envelope>, Option<Envelope>) = (start.adsr9, None);
        let mut ours_now = 0u8;
        for e in events {
            let mut r = Row::default();
            match e.note {
                0 if e.filled => {}
                0 => {
                    r.note = Note::Off;
                    gate = false;
                }
                0x7E => {
                    if !gate && !e.filled {
                        r.note = Note::Gate;
                        gate = true;
                    }
                }
                n @ 1..=0x6F => {
                    if n >= cc_assets::song::NOTES {
                        report.note(cc_lang::t!("notes above B-7 became B-7"));
                    }
                    note = n.min(cc_assets::song::NOTES - 1);
                    r.note = Note::On(note);
                    gate = true;
                }
                _ => report.note(cc_lang::t!("reserved notes 70 to 7D were left out")),
            }
            if let Some(i) = e.instrument
                && ins != Some(i)
            {
                ins = Some(i);
                adsr9 = None;
            }
            // The row's own command.
            let mut own: Option<(u8, u8)> = None;
            // A slide or vibrato goes on in ours until a command stops it.
            let moving = active.is_some_and(|c| command(c).0 & 15 <= 2);
            if let Some(c) = e.command {
                let (t, x, y) = command(c);
                active = None;
                match t & 15 {
                    0..=2 => {
                        own = effect(c, note);
                        if own != Some((0, 0)) {
                            active = Some(c);
                        }
                    }
                    3 => active = Some(c),
                    8 => adsr8 = Some((x, y)),
                    9 => adsr9 = Some((x, y)),
                    0xA..=0xC => own = helpers.get(&c).map(|&h| (13, h)),
                    0xD => {
                        let t = d.tempo(y, &mut report);
                        own = match t[..] {
                            [a, b] if a <= 16 && b <= 16 => Some((14, (a & 15) << 4 | (b & 15))),
                            [a, ..] => Some((15, a.clamp(1, 127))),
                            [] => None,
                        };
                    }
                    0xE => own = Some((12, y & 15)),
                    0xF => {}
                    4 => report.note(cc_lang::t!("T4, the fret slide, was left out")),
                    other => report.note(cc_lang::t!("command T{other:X} was left out")),
                }
            }
            if moving && e.command.is_some() && !active.is_some_and(|c| command(c).0 & 15 <= 2) && !matches!(r.note, Note::On(_)) {
                if own.is_none() {
                    own = Some((0, 0));
                } else {
                    report.note(cc_lang::t!("slides and vibrato went on where another command stopped them"));
                }
            }
            let arp = active.filter(|&c| command(c).0 & 15 == 3);
            if matches!(r.note, Note::On(_)) {
                let adsr = adsr8.take().or(adsr9);
                if let Some(i) = ins {
                    let n = variant(&mut ours, &mut report, i, arp, adsr);
                    if n != ours_now || e.instrument.is_some() {
                        r.instrument = n;
                        ours_now = n;
                    }
                } else if arp.is_some() || adsr.is_some() {
                    report.note(cc_lang::t!("arpeggios and envelopes at the start of a sequence without its instrument were left out"));
                }
                // Vibrato goes on over new notes; slides and portamento end there.
                let lasting = active.filter(|&c| arp.is_none() && command(c).0 & 15 == 1).and_then(|c| effect(c, note));
                // A tied note isn't played again: ours can't slide or swing it then.
                r.command = if e.tied {
                    if own.is_some_and(|o| o.0 != 3) || lasting.is_some_and(|l| l.0 != 3) {
                        report.note(cc_lang::t!("slides and vibrato stop at tied notes"));
                    }
                    Some((3, 0))
                } else {
                    own.or(lasting)
                };
            } else {
                // A command without a note: an arpeggio or an envelope begins now.
                r.command = own;
                if let (Some(c), Some(i)) = (e.command, ins) {
                    let t = command(c).0 & 15;
                    if t == 3 || t == 8 || t == 9 {
                        let n = variant(&mut ours, &mut report, i, arp, adsr8.take().or(adsr9));
                        r.command = Some((13, n));
                    }
                }
            }
            rows.push(r);
        }
        if rows.is_empty() {
            rows.push(Row::default());
        }
        let mut numbers = vec![];
        for chunk in rows.chunks(cc_assets::song::ROWS) {
            numbers.push(patterns.len() as u8);
            patterns.push(chunk.to_vec());
        }
        parts.insert((s, start), numbers);
    }
    if patterns.len() > cc_assets::song::PATTERNS {
        return Err(cc_lang::t!("the song has {} patterns of 256 rows or fewer; ours can have {}", patterns.len(), cc_assets::song::PATTERNS));
    }
    if patterns.is_empty() {
        patterns.push(vec![Row::default()]);
    }

    // Orderlists: transpositions from $A0, then sequences; $FE ends, $FF loops to an entry.
    let mut voices: [Vec<Order>; 3] = Default::default();
    for (v, o) in orderlists.iter().enumerate() {
        let mut list = vec![];
        let mut at = HashMap::new();
        let mut transposed = 0xA0u8;
        let mut ended = false;
        let mut i = 0;
        while i < o.len() {
            let x = o[i];
            at.insert(i, list.len());
            match x {
                0xFE => {
                    list.push(Order::End);
                    ended = true;
                    break;
                }
                0xFF => {
                    let to = o.get(i + 1).copied().unwrap_or(0) as usize;
                    list.push(Order::Loop(at.get(&to).copied().unwrap_or(0)));
                    ended = true;
                    break;
                }
                0x80..=0xFD => {
                    if x != transposed {
                        list.push(Order::Transpose((x as i16 - 0xA0) as i8));
                        transposed = x;
                    }
                }
                _ => {
                    for &p in entry_keys[v].get(&i).and_then(|k| parts.get(k)).into_iter().flatten() {
                        list.push(Order::Pattern(p));
                    }
                }
            }
            i += 1;
        }
        if !list.iter().any(|o| matches!(o, Order::Pattern(_))) {
            list.insert(0, Order::Pattern(0));
            report.note(cc_lang::t!("an empty orderlist got pattern 00"));
        }
        if !ended {
            list.push(Order::Loop(0));
        }
        // Ours loops only to an entry that has a pattern after it.
        if let Some(Order::Loop(n)) = list.last().copied()
            && !list[n..list.len() - 1].iter().any(|o| matches!(o, Order::Pattern(_)))
        {
            *list.last_mut().unwrap() = Order::Loop(0);
        }
        voices[v] = list;
    }
    for v in voices.iter_mut().filter(|v| v.is_empty()) {
        *v = vec![Order::Pattern(0), Order::End];
    }

    // More values in turn: a groove.
    let groove = if tempo.len() > 1 { tempo.clone() } else { vec![] };
    let song = Song {
        title: String::new(),
        author: String::new(),
        released: String::new(),
        model: Model::Mos6581,
        video: Video::Pal,
        second_sid: None,
        speed: 1,
        hard_restart: hard_restart.unwrap_or((0x0F, 0x00)),
        tunes: vec![Tune { name: "TUNE".into(), tempo: tempo[0].clamp(1, 255), groove, voices: voices.to_vec() }],
        instruments: ours,
        patterns,
        effects: vec![],
    };
    let _ = real;
    let text = song.write();
    let song = Song::read(&text).map_err(|p| cc_lang::t!("the song doesn't fit into ours: {}", p.text))?;
    Ok(Imported { song, report: report.lines() })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A small song of driver 11 made here: the header blocks, the tables and one sequence.
    pub(crate) fn sample() -> Vec<u8> {
        let load = 0x0F00u16;
        let mut m = vec![0u8; 0x1000];
        let at = |a: u16| (a - load) as usize;
        let put = |m: &mut Vec<u8>, a: u16, b: &[u8]| m[at(a)..at(a) + b.len()].copy_from_slice(b);
        let w = |v: u16| v.to_le_bytes();
        let mut h = vec![0x37, 0x13];
        // Descriptor: type, size, name, code top, code size, version.
        let mut b = vec![0, 0, 0];
        b.extend(b"D11\0");
        b.extend([0x00, 0x10, 0x00, 0x06, 11, 4]);
        h.extend([1, b.len() as u8]);
        h.extend(&b);
        // Driver common: init, stop, update, and 34 more bytes.
        let mut b = vec![];
        b.extend(w(0x1000));
        b.extend(w(0x1003));
        b.extend(w(0x1006));
        b.extend([0; 34]);
        h.extend([2, b.len() as u8]);
        h.extend(&b);
        // Tables: type, id, text size, name, layout, properties, 3 rules, address, columns, rows, visible.
        let table = |kind: u8, id: u8, name: &[u8], address: u16, columns: u16, rows: u16| {
            let mut t = vec![kind, id, 0];
            t.extend(name);
            t.push(0);
            t.extend([1, 0, 0, 0, 0]);
            t.extend(w(address));
            t.extend(w(columns));
            t.extend(w(rows));
            t.push(8);
            t
        };
        let screen = |s: &str| s.bytes().map(|c| if c.is_ascii_lowercase() { c - b'a' + 1 } else { c }).collect::<Vec<u8>>();
        let mut b = vec![];
        b.extend(table(0x81, 0, &screen("Commands"), 0x1100, 3, 64));
        b.extend(table(0x80, 1, &screen("Instruments"), 0x1200, 6, 32));
        b.extend(table(0, 2, &screen("Wave"), 0x1300, 2, 32));
        b.extend(table(0, 3, &screen("Pulse"), 0x1340, 3, 32));
        b.extend(table(0, 4, &screen("Filter"), 0x13A0, 3, 32));
        b.extend(table(0, 7, &screen("Tempo"), 0x1400, 1, 32));
        b.extend(table(0, 5, &screen("HR"), 0x1420, 2, 8));
        b.extend(table(0, 8, &screen("Init"), 0x1430, 2, 8));
        b.push(0xFF);
        h.extend([3, b.len() as u8]);
        h.extend(&b);
        // Music: 3 tracks, orderlist pointers, 2 sequences, their pointers, sizes and first addresses.
        let mut b = vec![3];
        b.extend(w(0x1500));
        b.extend(w(0x1503));
        b.push(2);
        b.extend(w(0x1506));
        b.extend(w(0x1508));
        b.extend(w(0x100));
        b.extend(w(0x1600));
        b.extend(w(0x100));
        b.extend(w(0x1900));
        h.extend([5, b.len() as u8]);
        h.extend(&b);
        h.push(0xFF);
        put(&mut m, load, &h);
        // Instrument 0: AD 09, SR A9, hard restart with HR row 0 and oscillator reset, the filter, pulse 0, wave 0.
        // Column-major: AD of all rows, then SR, ...
        for (c, v) in [0x09u8, 0xA9, 0xD0, 0, 0, 0].iter().enumerate() {
            m[at(0x1200) + c * 32] = *v;
        }
        // Wave: 41 +0, 41 +12, jump to 0.
        for (r, (a, b)) in [(0x41u8, 0u8), (0x41, 12), (0x7F, 0)].iter().enumerate() {
            m[at(0x1300) + r] = *a;
            m[at(0x1300) + 32 + r] = *b;
        }
        // Pulse: set 800 for 1 frame, add +20 for 40 frames, jump to 1.
        for (r, row) in [[0x88u8, 0x00, 0x01], [0x00, 0x20, 40], [0x7F, 0, 1]].iter().enumerate() {
            for (c, v) in row.iter().enumerate() {
                m[at(0x1340) + c * 32 + r] = *v;
            }
        }
        // Filter: low pass, cutoff $800, resonance F, voice 1; then -32 for 20 frames; then stays.
        for (r, row) in [[0x98u8, 0x00, 0xF1], [0x0F, 0xE0, 20], [0x7F, 0, 2]].iter().enumerate() {
            for (c, v) in row.iter().enumerate() {
                m[at(0x13A0) + c * 32 + r] = *v;
            }
        }
        // Tempo: 5, jump; HR: 0F 00; init: tempo row 0, volume F.
        put(&mut m, 0x1400, &[5, 0x7F]);
        put(&mut m, 0x1420, &[0x0F]);
        put(&mut m, 0x1430, &[0x00]);
        // Command 0: vibrato 4, 2. Command 1: slide up $0100.
        for (r, row) in [[1u8, 4, 2], [0, 1, 0]].iter().enumerate() {
            for (c, v) in row.iter().enumerate() {
                m[at(0x1100) + c * 64 + r] = *v;
            }
        }
        // Orderlists: track 1 plays sequence 0 transposed +2, then loops; tracks 2 and 3 play sequence 1 and end.
        put(&mut m, 0x1500, &[0x00, 0x10, 0x20]);
        put(&mut m, 0x1503, &[0x16, 0x16, 0x16]);
        put(&mut m, 0x1600, &[0xA2, 0x00, 0xFF, 0x00]);
        put(&mut m, 0x1610, &[0xA0, 0x01, 0xFE]);
        put(&mut m, 0x1620, &[0xA0, 0x01, 0xFE]);
        put(&mut m, 0x1506, &[0x00, 0x40]);
        put(&mut m, 0x1508, &[0x19, 0x19]);
        // Sequence 0: instrument 0, 4 rows C-4 (note 49 is C#4: notes count from 1 for C#0... no: n is the note).
        put(&mut m, 0x1900, &[0xA0, 0x83, 48, 0xC0, 0x81, 52, 0xC1, 0x91, 55, 0x80, 0x00, 0x7F]);
        // Sequence 1: a rest of 4 rows.
        put(&mut m, 0x1940, &[0x83, 0x00, 0x7F]);
        let mut out = w(load).to_vec();
        out.extend(&m[..at(0x1A00)]);
        out
    }

    #[test]
    fn reads_driver_11() {
        let s = Sf2::read(&sample()).unwrap();
        assert_eq!((s.version, s.init, s.update, s.tables.len()), ((11, 4), 0x1000, 0x1006, 8));
        assert_eq!(s.tables[0].name, "Commands");
        let e = s.events(0);
        assert_eq!(e.len(), 4 + 2 + 2 + 1);
        assert_eq!((e[0].note, e[0].instrument, e[1].note, e[4].command, e[6].tied), (48, Some(0), 0x7E, Some(0), true));
        assert_eq!(s.orderlist(0), [0xA2, 0x00, 0xFF, 0x00]);

        let i = import(&sample()).unwrap();
        let song = &i.song;
        let x = &song.instruments[0];
        assert_eq!((x.attack_decay, x.sustain_release, x.hard_restart, x.first_wave), (0x09, 0xA9, true, 0));
        assert_eq!(x.wave.len(), 3);
        assert!(matches!(x.wave[2], WaveStep::Loop(0)));
        assert_eq!(x.pulse[..2], [PulseStep::Set(0x800), PulseStep::Sweep { speed: 0x20, frames: 40 }]);
        assert_eq!(x.filter[..2], [FilterStep::Set { kind: 1, cutoff: 0x80, resonance: 15, voices: 1 }, FilterStep::Sweep { speed: -2, frames: 20 }]);
        assert_eq!(song.tunes[0].tempo, 6);
        assert_eq!(song.tunes[0].voices[0], [Order::Transpose(2), Order::Pattern(0), Order::Loop(0)]);
        assert_eq!(song.tunes[0].voices[1], [Order::Pattern(1), Order::End]);
        let rows: Vec<String> = song.patterns[0].iter().map(|r| r.text()).collect();
        assert_eq!(rows[..9], ["C-4 01 ...", "... .. ...", "... .. ...", "... .. ...", "E-4 .. 448", "... .. ...", "G-4 .. 300", "... .. ...", "=== .. ..."]);
        assert!(i.report.iter().any(|r| r.contains("tied")), "{:?}", i.report);
    }
}
