//! Instruments to begin with, each made for one technique of C64 music, with a short pattern that shows it. All are
//! our own: made from what the techniques are, not copied from anybody's tune. A test plays each pattern and asks the
//! analyser (`cc_sid::analyse`) whether the technique is heard; the window tells what it is and who made it known.

use serde::{Deserialize, Serialize};

use crate::song::{FilterStep, Instrument, Order, PulseStep, Row, Song, Tune, Vibrato, WaveStep};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Sound {
    /// A pulse bass with hard restart and the test bit: each note begins the same.
    HardRestartBass,
    /// A major chord from one voice.
    MajorChord,
    /// A minor chord from one voice.
    MinorChord,
    /// A pulse lead whose width moves, with a vibrato that waits.
    PulseLead,
    /// A sawtooth bass whose filter closes.
    FilterBass,
    /// Noise, then a falling tone: a bass drum from one voice.
    Kick,
    /// Noise and a pulse in turn: a snare.
    Snare,
    /// A triangle with a slow vibrato that begins after the note.
    Flute,
    /// A sawtooth lead that glides from note to note.
    GlideLead,
}

pub const SOUNDS: [Sound; 9] = [
    Sound::HardRestartBass,
    Sound::MajorChord,
    Sound::MinorChord,
    Sound::PulseLead,
    Sound::FilterBass,
    Sound::Kick,
    Sound::Snare,
    Sound::Flute,
    Sound::GlideLead,
];

fn wave(steps: &[&str]) -> Vec<WaveStep> {
    steps.iter().enumerate().map(|(n, s)| WaveStep::parse(s, n).expect("our own steps")).collect()
}
fn pulse(steps: &[&str]) -> Vec<PulseStep> {
    steps.iter().enumerate().map(|(n, s)| PulseStep::parse(s, n).expect("our own steps")).collect()
}
fn filter(steps: &[&str]) -> Vec<FilterStep> {
    steps.iter().enumerate().map(|(n, s)| FilterStep::parse(s, n).expect("our own steps")).collect()
}

/// The instrument; its demo uses it as instrument 01.
pub fn instrument(sound: Sound) -> Instrument {
    let base = |name: &str, ad: u8, sr: u8| Instrument {
        name: name.into(),
        attack_decay: ad,
        sustain_release: sr,
        gate: 2,
        hard_restart: true,
        first_wave: 0,
        wave: wave(&["41 +0"]),
        pulse: vec![],
        filter: vec![],
        vibrato: Vibrato::default(),
    };
    match sound {
        Sound::HardRestartBass => {
            Instrument { first_wave: 0x09, pulse: pulse(&["set 300", "sweep +24 40", "sweep -24 40", "loop 1"]), ..base("HR_BASS", 0x0A, 0x8A) }
        }
        Sound::MajorChord => Instrument { wave: wave(&["41 +0", "41 +4", "41 +7", "loop 0"]), pulse: pulse(&["set 600"]), ..base("MAJOR_CHORD", 0x09, 0xA8) },
        Sound::MinorChord => Instrument { wave: wave(&["41 +0", "41 +3", "41 +7", "loop 0"]), pulse: pulse(&["set 600"]), ..base("MINOR_CHORD", 0x09, 0xA8) },
        Sound::PulseLead => Instrument {
            pulse: pulse(&["set 180", "sweep +12 100", "sweep -12 100", "loop 1"]),
            vibrato: Vibrato { delay: 16, speed: 4, depth: 2 },
            ..base("PULSE_LEAD", 0x28, 0xAA)
        },
        Sound::FilterBass => Instrument { wave: wave(&["21 +0"]), filter: filter(&["set low C0 C 1", "sweep -3 50"]), ..base("FILTER_BASS", 0x08, 0x99) },
        Sound::Kick => Instrument { wave: wave(&["81 C-6", "11 C-3", "11 A-2", "11 F#2", "11 D#2", "11 C-2", "10 A#1"]), gate: 1, ..base("KICK", 0x00, 0xC9) },
        Sound::Snare => Instrument {
            wave: wave(&["81 C-7", "41 G-3", "81 A#6", "41 E-3", "81 G-6", "80 ="]),
            pulse: pulse(&["set 800"]),
            gate: 1,
            ..base("SNARE", 0x00, 0xC9)
        },
        Sound::Flute => Instrument { wave: wave(&["11 +0"]), vibrato: Vibrato { delay: 12, speed: 6, depth: 3 }, ..base("FLUTE", 0x48, 0x9A) },
        Sound::GlideLead => Instrument { wave: wave(&["21 +0"]), ..base("GLIDE_LEAD", 0x09, 0xA9) },
    }
}

fn row(t: &str) -> Row {
    Row::parse(t).expect("our own rows")
}

/// 16 rows that show the instrument, as instrument `number`.
pub fn demo(sound: Sound, number: u8) -> Vec<Row> {
    let notes: &[&str] = match sound {
        Sound::HardRestartBass => &["C-2", "", "C-2", "C-3", "", "C-2", "A#1", "", "C-2", "", "C-2", "C-3", "", "G-2", "A#2", ""],
        Sound::MajorChord => &["C-4", "", "", "", "", "", "", "", "F-4", "", "", "", "G-4", "", "", ""],
        Sound::MinorChord => &["A-3", "", "", "", "", "", "", "", "D-4", "", "", "", "E-4", "", "", ""],
        Sound::PulseLead => &["E-4", "", "", "", "", "", "G-4", "", "A-4", "", "", "", "", "", "", ""],
        Sound::FilterBass => &["A-1", "", "", "", "A-1", "", "", "", "A-1", "", "", "", "A-1", "", "", ""],
        Sound::Kick => &["C-4", "", "", "", "C-4", "", "", "", "C-4", "", "", "", "C-4", "", "C-4", ""],
        Sound::Snare => &["", "", "", "", "C-4", "", "", "", "", "", "", "", "C-4", "", "", "C-4"],
        Sound::Flute => &["D-5", "", "", "", "", "", "", "", "F-5", "", "", "", "", "", "", ""],
        Sound::GlideLead => &["C-4", "", "", "", "G-4", "", "", "", "E-4", "", "", "", "C-5", "", "", ""],
    };
    notes
        .iter()
        .enumerate()
        .map(|(r, n)| {
            if n.is_empty() {
                return Row::default();
            }
            let mut x = row(&format!("{n} {number:02X} ..."));
            // The glide: tone portamento from the second note on.
            if sound == Sound::GlideLead && r > 0 {
                x.command = Some((3, 0x20));
            }
            x
        })
        .collect()
}

/// A song with only the instrument and its demo, which loops: to listen before it is added.
pub fn demo_song(sound: Sound) -> Song {
    let mut s = Song::new();
    s.instruments = vec![instrument(sound)];
    s.patterns = vec![demo(sound, 1), vec![row("... .. ...")]];
    s.effects = vec![];
    s.tunes = vec![Tune {
        name: "DEMO".into(),
        tempo: 6,
        groove: vec![],
        voices: vec![vec![Order::Pattern(0), Order::Loop(0)], vec![Order::Pattern(1), Order::Loop(0)], vec![Order::Pattern(1), Order::Loop(0)]],
    }];
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::song::Note;
    use cc_sid::analyse::{FrameLog, Kind, analyse};

    /// The demo, played 4 times, through the analyser.
    fn heard(sound: Sound) -> Vec<Kind> {
        let song = demo_song(sound);
        let text = song.write();
        assert_eq!(Song::read(&text).unwrap(), song, "{sound:?}: the text and back");
        let c = song.compile(None).unwrap();
        let mut m = cc_sid::Machine::new(cc_sid::Model::Mos6581, cc_sid::Video::Pal, 8000);
        m.load(crate::song::ADDRESS, &c.bytes);
        m.call(c.init(), 0, 0, 0, 0, 100_000).unwrap();
        let mut log = vec![];
        for _ in 0..16 * 6 * 4 {
            m.writes.clear();
            m.call(c.play(), 0, 0, 0, 0, 19_656).unwrap();
            log.push(FrameLog { registers: m.registers[..32].try_into().unwrap(), writes: m.writes.clone(), calls: 1 });
        }
        analyse(&log).found.iter().map(|f| f.kind).collect()
    }

    #[test]
    fn each_shows_its_technique() {
        let wanted = |s: Sound| match s {
            Sound::HardRestartBass => vec![Kind::HardRestart, Kind::TestBit],
            Sound::MajorChord | Sound::MinorChord => vec![Kind::Arpeggio],
            Sound::PulseLead => vec![Kind::PulseSweep, Kind::Vibrato],
            Sound::FilterBass => vec![Kind::FilterSweep],
            Sound::Kick | Sound::Snare => vec![Kind::Drum],
            Sound::Flute => vec![Kind::Vibrato],
            Sound::GlideLead => vec![Kind::Slide],
        };
        for s in SOUNDS {
            let found = heard(s);
            for k in wanted(s) {
                assert!(found.contains(&k), "{s:?}: {k:?} isn't heard, only {found:?}");
            }
            assert!(demo(s, 1).iter().any(|r| matches!(r.note, Note::On(_))));
        }
    }
}
