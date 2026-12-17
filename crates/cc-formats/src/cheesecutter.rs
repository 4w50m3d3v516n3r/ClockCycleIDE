//! CheeseCutter 2's songs (`.ct`): "CC2" and the zlib-packed memory of the C64 with the player (JCH's NewPlayer 21 as
//! CheeseCutter changed it, `src/c64/player_v4.acme`) and the song's tables, then the song's header, names and the other
//! tunes' tracks (CheeseCutter's `src/ct/base.d`; SID Factory II's `converters/cc/source_ct.cpp`). The tune in the
//! memory comes over into ours, as near as ours can play it; the SID player plays the song as it is, with its player.

use std::collections::HashMap;
use std::io::Read;

use cc_assets::free_name;
use cc_assets::song::{FilterStep, Instrument, Model, Note, Order, Pitch, PulseStep, Row, Song, Tune, Vibrato, Video, WaveStep};

use crate::goattracker::{Imported, Report, depth_of, name_of, semitone};
use crate::sidfactory::{Envelope, keep_pitch, split};

/// A track's entries: where each begins, the transposition it sets, its sequence; and where the track loops to.
type Track = (Vec<(usize, Option<i8>, u8)>, Option<usize>);

/// Where the player begins, and its routines.
pub const LOAD: u16 = 0x0E00;
pub const INIT: u16 = 0x1000;
pub const PLAY: u16 = 0x1003;
/// The header after the memory.
const HEADER: usize = 0x10000;
const TITLE: usize = HEADER + 256 + 5;
const NAMES: usize = TITLE + 40 * 4;
/// Instruments in the player's table.
const INSTRUMENTS: usize = 48;
/// Frames of a wave program before it is cut.
const LONGEST: usize = 400;

/// Where the player keeps what, from the words at $0FA0.
#[derive(Clone, Copy)]
enum At {
    EditorFlag = 2,
    SongSets = 3,
    Arp1 = 14,
    Arp2 = 15,
    Filter = 16,
    Pulse = 17,
    Instruments = 18,
    SeqLo = 22,
    SeqHi = 23,
    Commands = 24,
    Chord = 30,
    ChordIndex = 32,
}

/// A song of CheeseCutter, as it is in the C64's memory.
#[derive(Clone)]
pub struct Ct {
    data: Vec<u8>,
    pub version: u8,
    /// Calls of the player in each frame.
    pub multiplier: u8,
    pub model: Model,
    pub video: Video,
    pub title: String,
    pub author: String,
    pub released: String,
}

/// A row of a sequence.
#[derive(Clone, Copy, Debug, Default)]
struct Event {
    instrument: Option<u8>,
    tie: bool,
    /// 0 nothing, 1 gate off, 2 gate on, else a note.
    note: u8,
    command: u8,
}

/// What goes on in a track from sequence to sequence: the instrument and a portamento.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
struct State {
    ins: Option<u8>,
    porta: Option<u8>,
}

fn text(b: &[u8]) -> String {
    b.iter().take_while(|&&c| c != 0).map(|&c| c as char).collect::<String>().trim().to_string()
}

impl Ct {
    pub fn read(bytes: &[u8]) -> Result<Ct, String> {
        if bytes.len() < 4 || &bytes[..3] != b"CC2" {
            return Err(cc_lang::t!("a CheeseCutter song begins with CC2"));
        }
        let mut data = vec![];
        flate2::read::ZlibDecoder::new(&bytes[3..]).take(0x80000).read_to_end(&mut data).map_err(|e| cc_lang::t!("the song can't be unpacked: {e}"))?;
        if data.len() < NAMES + 48 * 32 {
            return Err(cc_lang::t!("the song ends too early"));
        }
        let version = data[HEADER];
        if version < 6 {
            return Err(cc_lang::t!("this song is of CheeseCutter's version {version}; it reads songs from version 6 on"));
        }
        if version >= 128 {
            return Err(cc_lang::t!("this song is for two SIDs; ours has one"));
        }
        Ok(Ct {
            version,
            video: if data[HEADER + 1] == 0 { Video::Pal } else { Video::Ntsc },
            multiplier: data[HEADER + 2].max(1),
            model: if data[HEADER + 3] == 0 { Model::Mos6581 } else { Model::Mos8580 },
            title: text(&data[TITLE..TITLE + 32]),
            author: text(&data[TITLE + 32..TITLE + 64]),
            released: text(&data[TITLE + 64..TITLE + 96]),
            data,
        })
    }

    fn byte(&self, a: usize) -> u8 {
        self.data[a & 0xFFFF]
    }

    fn word(&self, a: usize) -> usize {
        self.byte(a) as usize | (self.byte(a + 1) as usize) << 8
    }

    fn at(&self, what: At) -> usize {
        self.word(0x0FA0 + 2 * what as usize)
    }

    /// The player and the song, from `LOAD` on, ready for `INIT` with A = 0 and `PLAY` once in each frame.
    pub fn program(&self) -> Vec<u8> {
        let mut m = self.data[..0x10000].to_vec();
        // The editor sets up the tracks itself; with the flag on the player does it.
        m[self.at(At::EditorFlag)] = 1;
        let end = (0x1000..0xD000).rev().find(|&a| m[a] != 0).unwrap_or(0x1000) + 1;
        m[LOAD as usize..end].to_vec()
    }

    /// Column `c` of instrument `n`.
    fn instrument(&self, n: usize, c: usize) -> u8 {
        self.byte(self.at(At::Instruments) + c * INSTRUMENTS + n)
    }

    /// The command table's row: the command, and its two bytes.
    fn command(&self, i: u8) -> (u8, u8, u8) {
        let a = self.at(At::Commands) + (i & 0x3F) as usize;
        (self.byte(a), self.byte(a + 0x40), self.byte(a + 0x80))
    }

    /// The tune's settings: three tracks, the speed, the voices.
    fn songset(&self, i: usize) -> u8 {
        self.byte(self.at(At::SongSets) + i)
    }

    /// A track: (where each entry begins, its transposition if it sets one, its sequence), and where it loops to.
    fn track(&self, voice: usize) -> Track {
        let start = self.songset(voice * 2) as usize | (self.songset(voice * 2 + 1) as usize) << 8;
        let mut entries = vec![];
        let mut p = 0;
        while entries.len() < 0x400 {
            let at = p;
            let mut t = self.byte(start + p);
            let mut trans = None;
            if t >= 0x80 {
                if t != 0x80 {
                    trans = Some((t as i16 - 0xA0) as i8);
                }
                p += 1;
                t = self.byte(start + p);
            }
            entries.push((at, trans, t & 0x7F));
            p += 1;
            let next = self.byte(start + p);
            if next >= 0xF0 {
                return (entries, Some(((next as usize & 7) << 8) | self.byte(start + p + 1) as usize));
            }
        }
        (entries, None)
    }

    /// A sequence's rows, as the player reads them: each event lasts its duration and the empty rows after it.
    fn sequence(&self, n: u8) -> Vec<Event> {
        let a = self.byte(self.at(At::SeqLo) + n as usize) as usize | (self.byte(self.at(At::SeqHi) + n as usize) as usize) << 8;
        let mut rows = vec![];
        let (mut duration, mut e) = (0usize, Event::default());
        let mut y = 0;
        while y < 256 {
            let b = self.byte(a + y);
            y += 1;
            match b {
                0xF0..=0xFF => duration = (b & 15) as usize,
                0xC0..=0xEF => e.instrument = Some(b - 0xC0),
                0xBF => break,
                0x5F => e.tie = true,
                _ => {
                    if b >= 0x60 {
                        e.note = b - 0x60;
                        e.command = self.byte(a + y);
                        y += 1;
                    } else {
                        e.note = b;
                    }
                    rows.push(e);
                    rows.extend(std::iter::repeat_n(Event::default(), duration));
                    e = Event::default();
                }
            }
        }
        rows
    }

    /// The wave program from a row, with the instrument's delay and a chord: frame by frame until it repeats, then as
    /// our steps.
    fn wave_program(&self, start: u8, delay: u8, chord: Option<u8>, report: &mut Report) -> Vec<WaveStep> {
        let (arp1, arp2, chords) = (self.at(At::Arp1), self.at(At::Arp2), self.at(At::Chord));
        let a1 = |y: u8| self.byte(arp1 + y as usize);
        let a2 = |y: u8| self.byte(arp2 + y as usize);
        let ch = |t: u8| self.byte(chords + t as usize);
        let mut frames: Vec<(Option<u8>, Pitch)> = vec![];
        let mut seen: HashMap<(u8, i8, Option<u8>, u8, i8), usize> = HashMap::new();
        let (mut y, mut count, mut tpos, mut trans, mut value) = (start, 0i8, chord, 0u8, 0i8);
        let mut wave: Option<u8> = None;
        let mut back = None;
        while frames.len() < LONGEST {
            let key = (y, count, tpos, trans, value);
            if let Some(&f) = seen.get(&key) {
                back = Some(f);
                break;
            }
            seen.insert(key, frames.len());
            count -= 1;
            let mut written = None;
            if count < 0 {
                count = delay as i8;
                trans = a1(y);
                let v = a2(y);
                if v >= 0x10 {
                    let w = if v >= 0xE0 { v & 15 } else { v };
                    if wave != Some(w) {
                        written = Some(w);
                        wave = Some(w);
                    }
                }
                let n = a1(y.wrapping_add(1));
                if n != 0x7E {
                    y = y.wrapping_add(1);
                    if n == 0x7F {
                        y = a2(y);
                    }
                    let v = a2(y);
                    if v != 0 && v < 0x10 {
                        count = v as i8;
                    }
                }
                if let Some(t) = tpos {
                    let c = ch(t);
                    value = if c >= 0x40 { (c | 0x80) as i8 } else { c as i8 };
                    let next = ch(t.wrapping_add(1));
                    tpos = Some(if next & 0x80 != 0 { next & 0x7F } else { t.wrapping_add(1) });
                }
            }
            let pitch = if trans & 0x80 != 0 {
                Pitch::Absolute((trans & 0x7F).clamp(1, cc_assets::song::NOTES - 1))
            } else {
                let r = trans as i16 + value as i16;
                if !(-32..=95).contains(&r) {
                    report.note(cc_lang::t!("wave steps more than 95 semitones up or 32 down became the farthest ours has"));
                }
                Pitch::Relative(r.clamp(-32, 95) as i8)
            };
            frames.push((written, pitch));
        }
        if back.is_none() {
            report.note(cc_lang::t!("a long wave program with a chord was cut"));
        }
        // A loop in which nothing changes any more: the program ends before it.
        if let Some(b) = back
            && b > 0
            && frames[b..].iter().all(|&(w, p)| w.is_none() && p == frames[b - 1].1)
        {
            frames.truncate(b);
            back = None;
        }
        // Frames in which nothing changes become waits: idle frames and then a new pitch are one step. The loop's
        // frame begins a step.
        let mut steps = vec![];
        let mut step_of = HashMap::new();
        let mut i = 0;
        while i < frames.len() {
            step_of.insert(i, steps.len());
            let (w, p) = frames[i];
            if w.is_some() {
                steps.push(WaveStep::Step { wave: w, pitch: p });
                i += 1;
                continue;
            }
            let before = if i == 0 { Pitch::Relative(0) } else { frames[i - 1].1 };
            let mut idle = 0;
            while i + idle < frames.len() && (i + idle == i || Some(i + idle) != back) && frames[i + idle] == (None, before) && idle < 15 {
                idle += 1;
            }
            let last = i + idle;
            if idle == 0 {
                steps.push(WaveStep::Step { wave: None, pitch: p });
                i += 1;
            } else if last < frames.len() && Some(last) != back && frames[last].0.is_none() {
                // Idle frames, then the next pitch.
                steps.push(WaveStep::Wait { frames: idle as u8, pitch: frames[last].1 });
                i = last + 1;
            } else if idle == 1 {
                steps.push(WaveStep::Step { wave: None, pitch: before });
                i += 1;
            } else {
                steps.push(WaveStep::Wait { frames: idle as u8 - 1, pitch: before });
                i = last;
            }
        }
        if let Some(b) = back {
            steps.push(WaveStep::Loop(step_of.get(&b).copied().unwrap_or(0)));
        }
        keep_pitch(steps)
    }

    /// The pulse program from a row; `direct`: the instrument sets the high nibble first.
    fn pulse_program(&self, start: u8, direct: Option<u8>, report: &mut Report) -> Vec<PulseStep> {
        let table = self.at(At::Pulse);
        let row = |r: u8| -> [u8; 4] { std::array::from_fn(|c| self.byte(table + (r as usize & 0x3F) * 4 + c)) };
        let mut steps = vec![];
        let mut step_of: HashMap<u8, usize> = HashMap::new();
        let mut r = start & 0x3F;
        let mut width = direct.map(|d| ((d & 15) as u16) << 8);
        loop {
            if let Some(&s) = step_of.get(&r) {
                // A loop that only waits: the program ends.
                if steps[s..].iter().all(|x| matches!(x, PulseStep::Sweep { speed: 0, .. })) {
                    steps.truncate(s);
                } else {
                    steps.push(PulseStep::Loop(s));
                }
                break;
            }
            step_of.insert(r, steps.len());
            let [d, amount, w, next] = row(r);
            let delta = if d & 0x80 != 0 { -(amount as i16) } else { amount as i16 };
            if delta.abs() > 127 {
                report.note(cc_lang::t!("pulse sweeps of more than 127 a frame became 127"));
            }
            let speed = delta.clamp(-127, 127) as i8;
            let mut frames = (d & 0x7F) + 1;
            if w != 0xFF {
                width = Some(((w & 0x0F) as u16) << 8 | (w & 0xF0) as u16);
            }
            if let Some(x) = width.take() {
                steps.push(PulseStep::Set((x as i16 + delta) as u16 & 0xFFF));
                frames -= 1;
            }
            for f in split(frames).filter(|&f| f > 0) {
                steps.push(PulseStep::Sweep { speed, frames: f });
            }
            r = match next {
                0 => (r + 1) & 0x3F,
                0x7F => 0,
                n => n & 0x3F,
            };
        }
        steps
    }

    /// The filter program from a row.
    fn filter_program(&self, start: u8, report: &mut Report) -> Vec<FilterStep> {
        let table = self.at(At::Filter);
        let row = |r: u8| -> [u8; 4] { std::array::from_fn(|c| self.byte(table + (r as usize & 0x3F) * 4 + c)) };
        let mut steps = vec![];
        let mut step_of: HashMap<u8, usize> = HashMap::new();
        let mut r = start & 0x3F;
        let mut cutoff = 0u8;
        loop {
            if let Some(&s) = step_of.get(&r) {
                if steps[s..].iter().all(|x| matches!(x, FilterStep::Sweep { speed: 0, .. })) {
                    steps.truncate(s);
                } else {
                    steps.push(FilterStep::Loop(s));
                }
                break;
            }
            step_of.insert(r, steps.len());
            let [a, b, c, next] = row(r);
            if c != 0xFF {
                cutoff = c;
            }
            if a >= 0x80 {
                // The type, the resonance and the voices; one frame.
                steps.push(FilterStep::Set { kind: (a >> 4) & 7, cutoff, resonance: b >> 4, voices: b & 7 });
            } else {
                // The first frame sets the cutoff or nothing, then each frame adds b * 2 to the 11 bits of the cutoff.
                steps.push(if c != 0xFF { FilterStep::Cutoff(c) } else { FilterStep::Sweep { speed: 0, frames: 1 } });
                let add = b as i8;
                if add % 4 != 0 {
                    report.note(cc_lang::t!("filter sweeps finer than ours became a little faster or slower"));
                }
                let speed = ((add as f32) / 4.0).round() as i8;
                for f in split(a).filter(|&f| f > 0) {
                    steps.push(FilterStep::Sweep { speed, frames: f });
                }
            }
            r = match next {
                0 => (r + 1) & 0x3F,
                0x7F => 0,
                n => n & 0x3F,
            };
        }
        steps
    }
}

/// A CheeseCutter song as ours.
pub fn import(bytes: &[u8]) -> Result<Imported, String> {
    let ct = Ct::read(bytes)?;
    let mut report = Report::default();
    if ct.multiplier > cc_assets::song::SPEED {
        report.note(cc_lang::t!("the song plays {} times in each frame; ours at most {}", ct.multiplier, cc_assets::song::SPEED));
    }
    report.note(cc_lang::t!("only the tune that was open in CheeseCutter came over"));

    // The tracks, and which sequences and instruments they use.
    let tracks: Vec<Track> = (0..3).map(|v| ct.track(v)).collect();
    let mut sequences: HashMap<u8, Vec<Event>> = HashMap::new();
    for (entries, _) in &tracks {
        for &(_, _, s) in entries {
            sequences.entry(s).or_insert_with(|| ct.sequence(s));
        }
    }
    let mut used = [false; INSTRUMENTS];
    for e in sequences.values().flatten() {
        if let Some(i) = e.instrument {
            used[i as usize] = true;
        }
    }
    let last = used.iter().rposition(|&u| u).unwrap_or(0);

    // Instruments: AD, SR, restart and wave delay, its first waveform, filter, pulse, the restart's SR, wave.
    let mut ours: Vec<Instrument> = vec![];
    let mut hard_restart: Option<(u8, u8)> = None;
    let hr_ad = ct.command(0).1;
    for n in 0..=last {
        let cell = |c: usize| ct.instrument(n, c);
        let mut x = Instrument::new(name_of(&text(&ct.data[NAMES + n * 32..NAMES + n * 32 + 32]), &format!("INSTRUMENT_{:02X}", n + 1)));
        x.name = free_name(&x.name, ours.iter().map(|i| i.name.as_str()));
        (x.attack_decay, x.sustain_release) = (cell(0), cell(1));
        let restart = cell(2);
        // The gate goes off two frames before each note; a hard restart sets the envelope, too.
        x.gate = 2;
        x.hard_restart = restart & 0x80 != 0;
        if x.hard_restart && used[n] {
            if restart & 0x20 != 0 {
                report.note(cc_lang::t!("hard restarts that set only the release kept the attack and decay of ours"));
            }
            let values = (hr_ad, cell(6));
            match hard_restart {
                None => hard_restart = Some(values),
                Some(v) if v != values => report.note(cc_lang::t!("instruments with other hard restart values got the first one's")),
                _ => {}
            }
        }
        // A soft restart leaves the waveform; else the note's first frame has the instrument's restart waveform.
        x.first_wave = if restart & 0xC0 == 0x40 { 0xFF } else { cell(3) | 1 };
        x.wave = ct.wave_program(cell(7), restart & 15, None, &mut report);
        let pulse = cell(5);
        x.pulse = match pulse {
            0 => vec![],
            0x80.. => ct.pulse_program(0, Some(pulse), &mut report),
            p => ct.pulse_program(p, None, &mut report),
        };
        x.filter = if cell(4) != 0 { ct.filter_program(cell(4), &mut report) } else { vec![] };
        x.vibrato = Vibrato::default();
        ours.push(x);
    }
    let real = ours.len();

    // Sequence commands that start a pulse or filter program: ours starts an instrument's programs with command D.
    let mut helpers: HashMap<u8, u8> = HashMap::new();
    let mut commands: Vec<u8> = sequences.values().flatten().map(|e| e.command).filter(|&c| (0x40..0x80).contains(&c)).collect();
    commands.sort_unstable();
    commands.dedup();
    for c in commands {
        if ours.len() >= cc_assets::song::INSTRUMENTS {
            report.note(cc_lang::t!("no room for more instruments: commands that start a program were left out"));
            break;
        }
        let (what, pulse, filter) = if c < 0x60 {
            ("PULSE", ct.pulse_program(c & 0x1F, None, &mut report), vec![])
        } else {
            ("FILTER", vec![], ct.filter_program(c & 0x1F, &mut report))
        };
        if pulse.is_empty() && filter.is_empty() {
            continue;
        }
        let mut h = Instrument::new(free_name(&format!("{what}_{c:02X}"), ours.iter().map(|i| i.name.as_str())));
        (h.pulse, h.filter) = (pulse, filter);
        ours.push(h);
        helpers.insert(c, ours.len() as u8);
    }

    // A chord and an envelope of its own go with the note's instrument: in ours an instrument of their own.
    let mut variants: HashMap<(u8, Option<u8>, Option<Envelope>), u8> = HashMap::new();
    let mut variant = |ours: &mut Vec<Instrument>, report: &mut Report, ins: u8, chord: Option<u8>, adsr: Option<Envelope>| -> u8 {
        if chord.is_none() && adsr.is_none() || ins as usize >= real {
            return ins + 1;
        }
        if let Some(&n) = variants.get(&(ins, chord, adsr)) {
            return n;
        }
        if ours.len() >= cc_assets::song::INSTRUMENTS {
            report.note(cc_lang::t!("no room for more instruments: some chords and envelopes were left out"));
            return ins + 1;
        }
        let mut x = ours[ins as usize].clone();
        let mut name = x.name.clone();
        if let Some(c) = chord {
            x.wave = ct.wave_program(ct.instrument(ins as usize, 7), ct.instrument(ins as usize, 2) & 15, Some(c), report);
            name = format!("{name}_CHORD_{c:02X}");
        }
        if let Some((ad, sr)) = adsr {
            (x.attack_decay, x.sustain_release) = (ad, sr);
            name = format!("{name}_{ad:02X}{sr:02X}");
        }
        x.name = free_name(&name, ours.iter().map(|i| i.name.as_str()));
        ours.push(x);
        variants.insert((ins, chord, adsr), ours.len() as u8);
        ours.len() as u8
    };

    // The speed: rows of speed + 1 frames; below 2 the values of the chord table's beginning in turn.
    let speed = ct.songset(6);
    let (tempo, groove) = if speed >= 2 {
        (speed + 1, vec![])
    } else {
        let chords = ct.at(At::Chord);
        let mut g = vec![];
        for i in 0..256 {
            let v = ct.byte(chords + i);
            if v & 0x80 != 0 {
                break;
            }
            g.push(v.max(2) + 1);
        }
        match g.len() {
            0 => (7, vec![]),
            1 => (g[0], vec![]),
            n if n <= cc_assets::song::GROOVE => (g[0], g),
            _ => {
                report.note(cc_lang::t!("swing tempos of more than 8 values kept their first"));
                (g[0], vec![])
            }
        }
    };

    // Ours slides in the frames between rows, theirs in each frame: faster by as much.
    let frames = if groove.is_empty() { tempo as f64 } else { groove.iter().map(|&g| g as f64).sum::<f64>() / groove.len() as f64 };
    let faster = frames / (frames - 1.0).max(1.0);

    // The command table's commands as ours, at a note.
    let effect = |c: u8, note: u8, report: &mut Report| -> Option<(u8, u8)> {
        let (t, x, y) = ct.command(c);
        let v16 = (x as u32) << 8 | y as u32;
        let quarter = |v: u32| ((v as f64 * faster / 4.0).round() as u32).clamp(1, 255) as u8;
        match t {
            0 => Some((1, quarter(v16))),
            1 => Some((2, quarter(v16))),
            2 => {
                if x & 15 != 0 {
                    report.note(cc_lang::t!("vibrato that grows (its feel) became even"));
                }
                Some((4, ((y >> 4) + 1).min(15) << 4 | depth_of(semitone(note) >> (y & 15), note)))
            }
            5 => Some((4, x.clamp(1, 15) << 4 | depth_of(y as u16 * 4, note))),
            7 => Some((3, quarter((x as u32 & 15) << 8 | y as u32))),
            8 => Some((0, 0)),
            3 => {
                report.note(cc_lang::t!("command 3, detune, was left out"));
                None
            }
            6 => None,
            other => {
                report.note(cc_lang::t!("command {other:X} was left out"));
                None
            }
        }
    };

    // Each track's state at the beginning of each of its entries: a sequence becomes a pattern for each.
    let mut keys: Vec<(u8, State)> = vec![];
    let mut entry_keys: Vec<Vec<(u8, State)>> = vec![];
    for (entries, _) in &tracks {
        let mut st = State::default();
        let mut here = vec![];
        for &(_, _, s) in entries {
            here.push((s, st));
            if !keys.contains(&(s, st)) {
                keys.push((s, st));
            }
            for e in &sequences[&s] {
                if let Some(i) = e.instrument {
                    st.ins = Some(i);
                }
                if (1..0x40).contains(&e.command) {
                    match ct.command(e.command).0 {
                        7 => st.porta = Some(e.command),
                        8 => st.porta = None,
                        _ => {}
                    }
                }
            }
        }
        entry_keys.push(here);
    }

    let mut patterns: Vec<Vec<Row>> = vec![];
    let mut parts: HashMap<(u8, State), Vec<u8>> = HashMap::new();
    let chord_index = ct.at(At::ChordIndex);
    for &(s, start) in &keys {
        let mut rows = vec![];
        let mut st = start;
        // Ours: the instrument that plays now, and the last note.
        let mut now = 0u8;
        let mut note = 48u8;
        for e in &sequences[&s] {
            let mut r = Row::default();
            if let Some(i) = e.instrument {
                st.ins = Some(i);
            }
            match e.note {
                0 => {}
                1 => r.note = Note::Off,
                2 => r.note = Note::Gate,
                n => {
                    if n >= cc_assets::song::NOTES {
                        report.note(cc_lang::t!("notes above B-7 became B-7"));
                    }
                    note = n.min(cc_assets::song::NOTES - 1);
                    r.note = Note::On(note);
                }
            }
            let playing = matches!(r.note, Note::On(_));
            let (mut own, mut chord, mut adsr) = (None, None, None);
            let base = st.ins.map(|i| (ct.instrument(i as usize, 0), ct.instrument(i as usize, 1)));
            match e.command {
                0 => {}
                c @ 1..=0x3F => {
                    match ct.command(c).0 {
                        4 => {
                            let (_, ad, sr) = ct.command(c);
                            adsr = Some((ad, sr));
                        }
                        7 => st.porta = Some(c),
                        8 => st.porta = None,
                        _ => {}
                    }
                    if adsr.is_none() {
                        own = effect(c, note, &mut report);
                    }
                }
                c @ 0x40..=0x7F => own = helpers.get(&c).map(|&h| (13, h)),
                c @ 0x80..=0x9F => chord = Some(ct.byte(chord_index + (c & 0x1F) as usize)),
                c @ 0xA0..=0xDF => {
                    let (ad, sr) = base.unwrap_or((0, 0));
                    let v = c & 15;
                    adsr = Some(match c >> 4 {
                        0xA => (v << 4 | ad & 15, sr),
                        0xB => (ad & 0xF0 | v, sr),
                        0xC => (ad, v << 4 | sr & 15),
                        _ => (ad, sr & 0xF0 | v),
                    });
                }
                c @ 0xE0..=0xEF => own = Some((12, c & 15)),
                c => match c & 15 {
                    0 => {}
                    1 => report.note(cc_lang::t!("swing tempo set in a sequence was left out")),
                    x => own = Some((15, x + 1)),
                },
            }
            if playing {
                if let Some(i) = st.ins {
                    let n = variant(&mut ours, &mut report, i, chord, adsr);
                    if n != now || e.instrument.is_some() {
                        r.instrument = n;
                        now = n;
                    }
                }
                let porta = st.porta.and_then(|c| effect(c, note, &mut report));
                r.command = if e.tie {
                    if own.is_some_and(|o| o.0 != 3) {
                        report.note(cc_lang::t!("slides and vibrato stop at tied notes"));
                    }
                    Some(porta.unwrap_or((3, 0)))
                } else {
                    own.or(porta)
                };
            } else {
                r.command = own;
                if let Some(i) = st.ins
                    && (chord.is_some() || adsr.is_some())
                {
                    if chord.is_some() {
                        let n = variant(&mut ours, &mut report, i, chord, None);
                        r.command = Some((13, n));
                    } else if let Some((ad, sr)) = adsr {
                        let (a, s) = base.unwrap_or((0, 0));
                        r.command = if ad != a { Some((5, ad)) } else { Some((6, sr)) };
                        if ad != a && sr != s {
                            report.note(cc_lang::t!("envelopes set between notes kept their sustain and release"));
                        }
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

    // Tracks: transpositions and sequences, then a loop.
    let mut voices: [Vec<Order>; 3] = Default::default();
    for (v, (entries, back)) in tracks.iter().enumerate() {
        let mut list = vec![];
        let mut at: HashMap<usize, usize> = HashMap::new();
        let mut transposed = 0i8;
        for (i, &(offset, trans, _)) in entries.iter().enumerate() {
            at.insert(offset, list.len());
            if let Some(t) = trans
                && t != transposed
            {
                list.push(Order::Transpose(t));
                transposed = t;
            }
            for &p in parts.get(&entry_keys[v][i]).into_iter().flatten() {
                list.push(Order::Pattern(p));
            }
        }
        let to = back.and_then(|b| at.get(&b).copied()).unwrap_or(0);
        // Ours loops only to an entry that has a pattern after it.
        let to = if list[to..].iter().any(|o| matches!(o, Order::Pattern(_))) { to } else { 0 };
        list.push(Order::Loop(to));
        voices[v] = list;
    }
    if ct.songset(7) & 7 != 7 {
        report.note(cc_lang::t!("voices that were switched off play"));
    }

    let song = Song {
        title: ct.title.clone(),
        author: ct.author.clone(),
        released: ct.released.clone(),
        model: ct.model,
        video: ct.video,
        second_sid: None,
        speed: ct.multiplier.min(cc_assets::song::SPEED),
        hard_restart: hard_restart.unwrap_or((0x0F, 0x00)),
        tunes: vec![Tune { name: "TUNE".into(), tempo, groove, voices: voices.to_vec() }],
        instruments: ours,
        patterns,
        effects: vec![],
    };
    let text = song.write();
    let song = Song::read(&text).map_err(|p| cc_lang::t!("the song doesn't fit into ours: {}", p.text))?;
    Ok(Imported { song, report: report.lines() })
}
