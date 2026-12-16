//! What a tune does with the SID, read from what it writes: the techniques of its player. The window shows them beside
//! a SID file, and the tracker's presets are checked with them: each must show the technique it is named after.
//!
//! The rules look at the registers after each frame and at the writes within it. They are counts, not proof: a
//! technique counts when it is found often enough to be meant.

use serde::Serialize;

use crate::c64::Player;
use crate::file::SidFile;
use crate::{Model, Video, Write};

/// One frame of a tune: the registers after it, the writes in it, and how often the player was called.
#[derive(Clone, Debug, Default)]
pub struct FrameLog {
    pub registers: [u8; 32],
    pub writes: Vec<Write>,
    pub calls: u32,
}

/// The techniques the analyser knows. Their names and what they are stand in the window's texts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    /// The gate goes off a few frames before a note, and the envelope is set to 0, so that the note begins clean.
    HardRestart,
    /// The test bit in the note's first frame: the oscillator starts again from 0.
    TestBit,
    /// Chords from one voice: the pitch jumps between notes every frame or two.
    Arpeggio,
    /// The pitch swings up and down a little.
    Vibrato,
    /// The pitch glides on in one direction.
    Slide,
    /// The pulse width moves while a pulse wave sounds.
    PulseSweep,
    /// The filter's cutoff moves.
    FilterSweep,
    /// A note begins with noise and goes on with a tone, or the other way round: drums from one voice.
    Drum,
    /// Ring modulation: bells and metal.
    RingModulation,
    /// Hard sync: a harsh, singing sound.
    Sync,
    /// Two or more waveforms at once.
    CombinedWaves,
    /// The player is called more than once a frame.
    Multispeed,
    /// Samples played through the volume register, many writes a frame.
    Samples,
}

/// How much of a technique a tune has.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Found {
    pub kind: Kind,
    /// For each voice: notes or frames, as `unit` says; for the whole chip in voice 1.
    pub voices: [u32; 3],
    pub unit: Unit,
    /// Of how many: notes or frames of the voices.
    pub of: [u32; 3],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Unit {
    Notes,
    Frames,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Analysis {
    pub frames: u32,
    /// The usual number of calls of the player in a frame.
    pub speed: u32,
    /// Notes each voice began: the gate went on.
    pub notes: [u32; 3],
    /// Frames in which each voice sounded: gate on, a waveform.
    pub sounding: [u32; 3],
    pub found: Vec<Found>,
    /// The filter's types that were used: 1 low pass, 2 band pass, 4 high pass.
    pub filter_types: u8,
    /// How many frames each waveform (bits 4 to 7 of the control register, as 0 to 15) sounded.
    pub waveforms: Vec<u32>,
}

/// A tune of a SID file (from 0), for `frames` frames.
pub fn log_sid(file: &SidFile, tune: u8, frames: usize) -> Result<Vec<FrameLog>, String> {
    let model = file.model().unwrap_or(Model::Mos6581);
    let video = file.video().unwrap_or(Video::Pal);
    // Only what is written counts here: the sound is made at the lowest rate there is.
    let mut p = Player::new(file, tune as u16 + 1, model, video, 8000)?;
    let mut out = Vec::new();
    let mut log = Vec::with_capacity(frames);
    for _ in 0..frames {
        out.clear();
        p.machine.writes.clear();
        let f = p.frame(&mut out);
        if let Some(e) = &p.broken {
            if log.is_empty() {
                return Err(e.clone());
            }
            break;
        }
        log.push(FrameLog { registers: p.machine.registers[..32].try_into().unwrap(), writes: p.machine.writes.clone(), calls: f.calls });
    }
    Ok(log)
}

/// Semitones from frequency `a` to `b`.
fn semitones(a: u16, b: u16) -> f64 {
    12.0 * (b as f64 / a as f64).log2()
}

/// A voice's registers in a frame.
#[derive(Clone, Copy)]
struct Voice {
    frequency: u16,
    pulse: u16,
    control: u8,
    sustain_release: u8,
}

fn voice(r: &[u8; 32], v: usize) -> Voice {
    let b = v * 7;
    Voice {
        frequency: u16::from_le_bytes([r[b], r[b + 1]]),
        pulse: u16::from_le_bytes([r[b + 2], r[b + 3] & 15]),
        control: r[b + 4],
        sustain_release: r[b + 6],
    }
}

fn sounds(v: Voice) -> bool {
    v.control & 1 != 0 && v.control & 0xF0 != 0 && v.control & 8 == 0 && v.frequency > 0
}

pub fn analyse(log: &[FrameLog]) -> Analysis {
    let mut a = Analysis { frames: log.len() as u32, waveforms: vec![0; 16], ..Analysis::default() };
    let mut tally: std::collections::BTreeMap<Kind, (Unit, [u32; 3])> = std::collections::BTreeMap::new();

    // The speed: the most common number of calls.
    let mut speeds = [0u32; 9];
    for f in log {
        speeds[f.calls.min(8) as usize] += 1;
    }
    a.speed = (1..9).max_by_key(|&n| (speeds[n], std::cmp::Reverse(n))).unwrap_or(1) as u32;
    if a.speed > 1 {
        let frames = speeds[2..].iter().sum::<u32>();
        tally.insert(Kind::Multispeed, (Unit::Frames, [frames, 0, 0]));
    }
    let add_frames = |tally: &mut std::collections::BTreeMap<Kind, (Unit, [u32; 3])>, kind: Kind, v: usize| {
        tally.entry(kind).or_insert((Unit::Frames, [0; 3])).1[v] += 1;
    };
    let add_note = |tally: &mut std::collections::BTreeMap<Kind, (Unit, [u32; 3])>, kind: Kind, v: usize| {
        tally.entry(kind).or_insert((Unit::Notes, [0; 3])).1[v] += 1;
    };

    for v in 0..3 {
        // The frequencies of the last frames of the note, and the direction of the last small change.
        let mut recent: Vec<u16> = vec![];
        let mut last_turn: Option<usize> = None;
        let mut direction = 0i8;
        let mut run = 0usize;
        let mut note_start = 0usize;
        for (f, frame) in log.iter().enumerate() {
            let now = voice(&frame.registers, v);
            let before = if f > 0 { voice(&log[f - 1].registers, v) } else { Voice { control: 0, ..now } };
            let wave = (now.control >> 4) as usize;
            if sounds(now) {
                a.sounding[v] += 1;
                a.waveforms[wave] += 1;
            }
            // A note begins: the gate goes on.
            if now.control & 1 == 1 && before.control & 1 == 0 {
                a.notes[v] += 1;
                note_start = f;
                recent.clear();
                last_turn = None;
                direction = 0;
                run = 0;
                // Hard restart: in the frames before, the gate was off and the envelope fast and empty.
                let earlier = f.saturating_sub(3)..f;
                if earlier.clone().any(|g| {
                    let w = voice(&log[g].registers, v);
                    w.control & 1 == 0 && w.sustain_release & 0xF0 == 0 && w.sustain_release & 0x0F <= 1
                }) && !earlier.is_empty()
                {
                    add_note(&mut tally, Kind::HardRestart, v);
                }
                if (f.saturating_sub(1)..=f).any(|g| log[g].registers[v * 7 + 4] & 8 != 0) {
                    add_note(&mut tally, Kind::TestBit, v);
                }
                // Drums: noise and a tone within the note's first frames.
                let first = &log[f..(f + 6).min(log.len())];
                let noise = first.iter().any(|g| g.registers[v * 7 + 4] & 0x80 != 0 && g.registers[v * 7 + 4] & 1 != 0);
                let tone = first.iter().any(|g| g.registers[v * 7 + 4] & 0x70 != 0 && g.registers[v * 7 + 4] & 0x80 == 0 && g.registers[v * 7 + 4] & 1 != 0);
                if noise && tone {
                    add_note(&mut tally, Kind::Drum, v);
                }
            }
            if !sounds(now) || !sounds(before) || f == note_start {
                if sounds(now) {
                    recent.push(now.frequency);
                }
                continue;
            }
            if now.control & 4 != 0 && now.control & 0x10 != 0 {
                add_frames(&mut tally, Kind::RingModulation, v);
            }
            if now.control & 2 != 0 {
                add_frames(&mut tally, Kind::Sync, v);
            }
            if (now.control & 0x70).count_ones() >= 2 || (now.control & 0x80 != 0 && now.control & 0x70 != 0) {
                add_frames(&mut tally, Kind::CombinedWaves, v);
            }
            if now.control & 0x40 != 0 && now.pulse != before.pulse {
                add_frames(&mut tally, Kind::PulseSweep, v);
            }
            if now.frequency != before.frequency && before.frequency > 0 && now.frequency > 0 {
                let d = semitones(before.frequency, now.frequency);
                let whole = (d - d.round()).abs() < 0.2 && d.abs() > 0.8;
                if whole && recent.iter().rev().take(4).any(|&r| r == now.frequency) {
                    // Back to a note of a few frames ago, by whole semitones: a chord.
                    add_frames(&mut tally, Kind::Arpeggio, v);
                } else if d.abs() < 0.8 {
                    let sign = if d > 0.0 { 1 } else { -1 };
                    if direction != 0 && sign != direction {
                        // It turned: a swing if the last turn wasn't long ago.
                        if last_turn.is_some_and(|t| f - t <= 24) {
                            add_frames(&mut tally, Kind::Vibrato, v);
                        }
                        last_turn = Some(f);
                        run = 0;
                    } else if last_turn.is_some_and(|t| f - t <= 24) {
                        add_frames(&mut tally, Kind::Vibrato, v);
                    } else {
                        run += 1;
                        if run >= 6 {
                            add_frames(&mut tally, Kind::Slide, v);
                        }
                    }
                    direction = sign;
                }
            }
            recent.push(now.frequency);
            if recent.len() > 8 {
                recent.remove(0);
            }
        }
    }

    // The filter, for the whole chip: its cutoff moves while a voice goes through it.
    let mut types = 0u8;
    for (f, frame) in log.iter().enumerate().skip(1) {
        let r = &frame.registers;
        let cutoff = |r: &[u8; 32]| (r[0x15] as u16 & 7) | (r[0x16] as u16) << 3;
        let routed = r[0x17] & 7 != 0 && r[0x18] & 0x70 != 0;
        if routed {
            types |= (r[0x18] >> 4) & 7;
            if cutoff(r) != cutoff(&log[f - 1].registers) {
                add_frames(&mut tally, Kind::FilterSweep, 0);
            }
        }
        // Samples: the volume register many times a frame.
        if frame.writes.iter().filter(|w| w.register == 0x18).count() >= 4 {
            add_frames(&mut tally, Kind::Samples, 0);
        }
    }
    a.filter_types = types;

    let frames = a.sounding;
    a.found = tally
        .into_iter()
        .map(|(kind, (unit, voices))| {
            let of = match (kind, unit) {
                (Kind::Multispeed | Kind::Samples | Kind::FilterSweep, _) => [a.frames, 0, 0],
                (_, Unit::Notes) => a.notes,
                (_, Unit::Frames) => frames,
            };
            Found { kind, voices, unit, of }
        })
        // Rare finds are chance: a technique counts in 2 % of its notes or frames, and at least 3 times.
        .filter(|f| {
            let n: u32 = f.voices.iter().sum();
            let of: u32 = f.of.iter().sum();
            n >= 3 && n * 50 >= of
        })
        .collect();
    a
}

/// The analysis of a SID file's tune (from 0): its first `seconds`.
pub fn analyse_sid(file: &SidFile, tune: u8, seconds: u32) -> Result<Analysis, String> {
    let rate = if file.video() == Some(Video::Ntsc) { 60 } else { 50 };
    Ok(analyse(&log_sid(file, tune, (seconds * rate) as usize)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A frame of voice 1: frequency, pulse width, control, and SR.
    fn frame(frequency: u16, pulse: u16, control: u8, sr: u8) -> FrameLog {
        let mut f = FrameLog { calls: 1, ..FrameLog::default() };
        f.registers[0..2].copy_from_slice(&frequency.to_le_bytes());
        f.registers[2..4].copy_from_slice(&pulse.to_le_bytes());
        f.registers[4] = control;
        f.registers[6] = sr;
        f
    }

    const C4: u16 = 0x1167;
    const E4: u16 = 0x15ED;
    const G4: u16 = 0x1A13;

    fn kinds(a: &Analysis) -> Vec<Kind> {
        a.found.iter().map(|f| f.kind).collect()
    }

    #[test]
    fn chords_and_hard_restart() {
        let mut log = vec![];
        for _ in 0..8 {
            // Two frames with the gate off and an empty envelope, then a chord of 12 frames.
            log.push(frame(C4, 0x800, 0x40, 0x00));
            log.push(frame(C4, 0x800, 0x40, 0x00));
            for k in 0..12 {
                log.push(frame([C4, E4, G4][k % 3], 0x800, 0x41, 0xA9));
            }
        }
        let a = analyse(&log);
        assert_eq!(a.notes, [8, 0, 0]);
        assert_eq!(kinds(&a), [Kind::HardRestart, Kind::Arpeggio]);
        assert_eq!(a.found[0].voices, [8, 0, 0]);
        assert_eq!(a.speed, 1);
    }

    #[test]
    fn swings_glides_and_sweeps() {
        let mut log = vec![frame(0, 0, 0, 0)];
        // A vibrato: 4 frames up, 4 down, a little each.
        for k in 0..64u16 {
            let phase = k % 8;
            let offset = if phase < 4 { phase } else { 8 - phase };
            log.push(frame(C4 + offset * 0x20, 0x400 + k * 16, 0x41, 0xA9));
        }
        let a = analyse(&log);
        assert_eq!(kinds(&a), [Kind::Vibrato, Kind::PulseSweep]);
        // A slide with drums before it: noise, then a pulse.
        let mut log = vec![frame(0, 0, 0, 0)];
        for _ in 0..4 {
            log.push(frame(0x8000, 0x800, 0x81, 0xA9));
            log.push(frame(C4, 0x800, 0x41, 0xA9));
            log.push(frame(C4, 0x800, 0x40, 0xA9));
        }
        for k in 0..40u16 {
            log.push(frame(C4 + k * 0x30, 0x800, 0x21, 0xA9));
        }
        let a = analyse(&log);
        assert_eq!(kinds(&a), [Kind::Slide, Kind::Drum]);
    }
}
