//! Changes to a song, as the tracker makes them. Each one is checked as the file is read: what can't be read can't be
//! made.

use serde::{Deserialize, Serialize};

use crate::free_name;
use crate::song::{
    Effect, EffectStep, FilterStep, Instrument, Model, Note, Order, PulseStep, Row, Song, Tune, Vibrato, Video, WaveStep, frequency, orders_text, parse_note,
    parse_orders,
};

/// A song as the window shows it: rows, orderlists and steps as their text.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Shown {
    pub model: Model,
    pub video: Video,
    pub hard_restart: [u8; 2],
    pub tunes: Vec<TuneShown>,
    pub instruments: Vec<InstrumentShown>,
    pub patterns: Vec<Vec<String>>,
    pub effects: Vec<EffectShown>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TuneShown {
    pub name: String,
    pub tempo: u8,
    pub voices: [String; 3],
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstrumentShown {
    pub name: String,
    pub attack_decay: u8,
    pub sustain_release: u8,
    pub gate: u8,
    pub hard_restart: bool,
    pub wave: Vec<String>,
    pub pulse: Vec<String>,
    pub filter: Vec<String>,
    pub vibrato: Vibrato,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EffectShown {
    pub name: String,
    pub attack_decay: u8,
    pub sustain_release: u8,
    pub voice: u8,
    pub priority: u8,
    /// Each frame: control register, frequency and the pulse's high byte.
    pub steps: Vec<[u16; 3]>,
}

/// Sound effects to begin with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Preset {
    Blip,
    Coin,
    Jump,
    Laser,
    Shot,
    Explosion,
    Hit,
    PowerUp,
}

pub const PRESETS: [Preset; 8] = [Preset::Blip, Preset::Coin, Preset::Jump, Preset::Laser, Preset::Shot, Preset::Explosion, Preset::Hit, Preset::PowerUp];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
pub enum SongEdit {
    Song {
        model: Model,
        video: Video,
        hard_restart: [u8; 2],
    },
    Tune {
        index: usize,
        value: TuneShown,
    },
    /// A new one at the end, empty or a copy.
    AddTune {
        copy: Option<usize>,
    },
    RemoveTune {
        index: usize,
    },
    Pattern {
        index: usize,
        rows: Vec<String>,
    },
    /// A new one at the end, with this many empty rows, or a copy.
    AddPattern {
        copy: Option<usize>,
        rows: usize,
    },
    /// Only when no orderlist plays it; the numbers of those after it go down.
    RemovePattern {
        index: usize,
    },
    Instrument {
        index: usize,
        value: InstrumentShown,
    },
    AddInstrument {
        copy: Option<usize>,
    },
    /// Only when no row uses it; the numbers of those after it go down.
    RemoveInstrument {
        index: usize,
    },
    Effect {
        index: usize,
        value: EffectShown,
    },
    AddEffect {
        preset: Preset,
    },
    RemoveEffect {
        index: usize,
    },
}

impl Song {
    pub fn shown(&self) -> Shown {
        let lines = |v: Vec<String>| v;
        Shown {
            model: self.model,
            video: self.video,
            hard_restart: [self.hard_restart.0, self.hard_restart.1],
            tunes: self.tunes.iter().map(|t| TuneShown { name: t.name.clone(), tempo: t.tempo, voices: t.voices.clone().map(|v| orders_text(&v)) }).collect(),
            instruments: self
                .instruments
                .iter()
                .map(|i| InstrumentShown {
                    name: i.name.clone(),
                    attack_decay: i.attack_decay,
                    sustain_release: i.sustain_release,
                    gate: i.gate,
                    hard_restart: i.hard_restart,
                    wave: lines(i.wave.iter().map(WaveStep::text).collect()),
                    pulse: lines(i.pulse.iter().map(PulseStep::text).collect()),
                    filter: lines(i.filter.iter().map(FilterStep::text).collect()),
                    vibrato: i.vibrato,
                })
                .collect(),
            patterns: self.patterns.iter().map(|p| p.iter().map(Row::text).collect()).collect(),
            effects: self
                .effects
                .iter()
                .map(|e| EffectShown {
                    name: e.name.clone(),
                    attack_decay: e.attack_decay,
                    sustain_release: e.sustain_release,
                    voice: e.voice,
                    priority: e.priority,
                    steps: e.steps.iter().map(|s| [s.wave as u16, s.frequency, s.pulse as u16]).collect(),
                })
                .collect(),
        }
    }

    /// Makes the change; then the song must still be one that can be read.
    pub fn edit(&mut self, edit: SongEdit) -> Result<(), String> {
        let at = |i: usize, len: usize, what: &str| if i < len { Ok(()) } else { Err(format!("there is no {what} {i}")) };
        match edit {
            SongEdit::Song { model, video, hard_restart } => {
                (self.model, self.video, self.hard_restart) = (model, video, (hard_restart[0], hard_restart[1]));
            }
            SongEdit::Tune { index, value } => {
                at(index, self.tunes.len(), "tune")?;
                let mut voices: [Vec<Order>; 3] = Default::default();
                for (v, t) in value.voices.iter().enumerate() {
                    voices[v] = parse_orders(t).map_err(|e| format!("voice {}: {e}", v + 1))?;
                }
                self.tunes[index] = Tune { name: value.name, tempo: value.tempo, voices };
            }
            SongEdit::AddTune { copy } => {
                let mut t = match copy {
                    Some(i) => {
                        at(i, self.tunes.len(), "tune")?;
                        self.tunes[i].clone()
                    }
                    None => {
                        // Each voice its own new empty pattern.
                        let first = self.patterns.len();
                        for _ in 0..3 {
                            self.patterns.push(vec![Row::default(); 32]);
                        }
                        Tune { name: "TUNE".into(), tempo: 6, voices: std::array::from_fn(|v| vec![Order::Pattern((first + v) as u8), Order::Loop(0)]) }
                    }
                };
                t.name = free_name(&t.name, self.tunes.iter().map(|t| t.name.as_str()).chain(self.effects.iter().map(|e| e.name.as_str())));
                self.tunes.push(t);
            }
            SongEdit::RemoveTune { index } => {
                at(index, self.tunes.len(), "tune")?;
                if self.tunes.len() == 1 {
                    return Err("a song has a tune, at least one".into());
                }
                self.tunes.remove(index);
            }
            SongEdit::Pattern { index, rows } => {
                at(index, self.patterns.len(), "pattern")?;
                self.patterns[index] =
                    rows.iter().enumerate().map(|(r, t)| Row::parse(t).map_err(|e| format!("row {r:02X}: {e}"))).collect::<Result<_, _>>()?;
            }
            SongEdit::AddPattern { copy, rows } => {
                let p = match copy {
                    Some(i) => {
                        at(i, self.patterns.len(), "pattern")?;
                        self.patterns[i].clone()
                    }
                    None => vec![Row::default(); rows],
                };
                self.patterns.push(p);
            }
            SongEdit::RemovePattern { index } => {
                at(index, self.patterns.len(), "pattern")?;
                if let Some(t) = self.tunes.iter().find(|t| t.voices.iter().flatten().any(|o| *o == Order::Pattern(index as u8))) {
                    return Err(format!("pattern {index:02X} is in the orderlist of {}", t.name));
                }
                self.patterns.remove(index);
                for o in self.tunes.iter_mut().flat_map(|t| t.voices.iter_mut().flatten()) {
                    if let Order::Pattern(p) = o
                        && *p as usize > index
                    {
                        *p -= 1;
                    }
                }
            }
            SongEdit::Instrument { index, value } => {
                at(index, self.instruments.len(), "instrument")?;
                let step = |what: &str, n: usize, e: String| format!("{what} {n}: {e}");
                let wave = value.wave.iter().enumerate().map(|(n, s)| WaveStep::parse(s, n).map_err(|e| step("wave", n, e))).collect::<Result<_, _>>()?;
                let pulse = value.pulse.iter().enumerate().map(|(n, s)| PulseStep::parse(s, n).map_err(|e| step("pulse", n, e))).collect::<Result<_, _>>()?;
                let filter =
                    value.filter.iter().enumerate().map(|(n, s)| FilterStep::parse(s, n).map_err(|e| step("filter", n, e))).collect::<Result<_, _>>()?;
                self.instruments[index] = Instrument {
                    name: value.name,
                    attack_decay: value.attack_decay,
                    sustain_release: value.sustain_release,
                    gate: value.gate,
                    hard_restart: value.hard_restart,
                    wave,
                    pulse,
                    filter,
                    vibrato: value.vibrato,
                };
            }
            SongEdit::AddInstrument { copy } => {
                let mut i = match copy {
                    Some(i) => {
                        at(i, self.instruments.len(), "instrument")?;
                        self.instruments[i].clone()
                    }
                    None => Instrument::new("INSTRUMENT".into()),
                };
                i.name = free_name(&i.name, self.instruments.iter().map(|i| i.name.as_str()));
                self.instruments.push(i);
            }
            SongEdit::RemoveInstrument { index } => {
                at(index, self.instruments.len(), "instrument")?;
                let number = index as u8 + 1;
                for (p, rows) in self.patterns.iter().enumerate() {
                    if let Some(r) = rows.iter().position(|r| r.instrument == number) {
                        return Err(format!("instrument {number:02X} is used in pattern {p:02X}, row {r:02X}"));
                    }
                }
                self.instruments.remove(index);
                for r in self.patterns.iter_mut().flatten() {
                    if r.instrument > number {
                        r.instrument -= 1;
                    }
                }
            }
            SongEdit::Effect { index, value } => {
                at(index, self.effects.len(), "effect")?;
                let mut steps = vec![];
                for (n, [wave, f, pulse]) in value.steps.iter().copied().enumerate() {
                    if wave > 0xFE || pulse > 0xFF {
                        return Err(format!("step {n}: the waveform is 00 to FE, the pulse width 00 to FF"));
                    }
                    steps.push(EffectStep { wave: wave as u8, frequency: f, pulse: pulse as u8 });
                }
                self.effects[index] = Effect {
                    name: value.name,
                    attack_decay: value.attack_decay,
                    sustain_release: value.sustain_release,
                    voice: value.voice,
                    priority: value.priority,
                    steps,
                };
            }
            SongEdit::AddEffect { preset } => {
                let mut e = Effect::preset(preset, self.video);
                e.name = free_name(&e.name, self.effects.iter().map(|e| e.name.as_str()).chain(self.tunes.iter().map(|t| t.name.as_str())));
                self.effects.push(e);
            }
            SongEdit::RemoveEffect { index } => {
                at(index, self.effects.len(), "effect")?;
                self.effects.remove(index);
            }
        }
        // The reader checks everything; its words are those of the file.
        Song::read(&self.write()).map(|_| ()).map_err(|p| p.text)
    }
}

impl Effect {
    /// A sound to begin with. Ours, made from a few lines each.
    pub fn preset(kind: Preset, video: Video) -> Effect {
        let note = |n: &str| frequency(parse_note(n).expect("our own notes"), video);
        let step = |wave: u8, frequency: u16, pulse: u8| EffectStep { wave, frequency, pulse };
        // From one frequency to another in n frames, by the same factor each frame.
        let glide = |wave: u8, from: u16, to: u16, n: usize, pulse: u8| -> Vec<EffectStep> {
            (0..n).map(|i| step(wave, (from as f64 * (to as f64 / from as f64).powf(i as f64 / (n - 1).max(1) as f64)).round() as u16, pulse)).collect()
        };
        let (name, ad, sr, voice, priority, steps): (&str, u8, u8, u8, u8, Vec<EffectStep>) = match kind {
            Preset::Blip => ("BLIP", 0x00, 0xA0, 3, 0, [vec![step(0x11, note("C-6"), 0); 3], vec![step(0x10, note("C-6"), 0); 4]].concat()),
            Preset::Coin => (
                "COIN",
                0x00,
                0xA0,
                3,
                1,
                [vec![step(0x11, note("B-5"), 0); 4], vec![step(0x11, note("E-6"), 0); 10], vec![step(0x10, note("E-6"), 0)]].concat(),
            ),
            Preset::Jump => ("JUMP", 0x00, 0x90, 3, 1, [glide(0x41, note("C-4"), note("C-5"), 12, 0x08), vec![step(0x40, note("C-5"), 0); 4]].concat()),
            Preset::Laser => ("LASER", 0x00, 0xA0, 3, 2, [glide(0x21, note("E-7"), note("C-4"), 16, 0), vec![step(0x20, note("C-4"), 0); 3]].concat()),
            Preset::Shot => ("SHOT", 0x00, 0x80, 3, 2, [vec![step(0x81, 0x3000, 0); 2], glide(0x80, 0x2800, 0x1000, 8, 0)].concat()),
            Preset::Explosion => ("EXPLOSION", 0x00, 0xF9, 3, 3, [glide(0x81, 0x1800, 0x0400, 8, 0), glide(0x80, 0x0400, 0x0100, 40, 0)].concat()),
            Preset::Hit => ("HIT", 0x00, 0xA0, 3, 2, [glide(0x81, 0x0C00, 0x0600, 4, 0), vec![step(0x80, 0x0600, 0); 4]].concat()),
            Preset::PowerUp => (
                "POWER_UP",
                0x00,
                0xA0,
                3,
                1,
                ["C-5", "E-5", "G-5", "C-6", "E-5", "G-5", "C-6", "E-6", "G-5", "C-6", "E-6", "G-6"]
                    .iter()
                    .flat_map(|n| vec![step(0x11, note(n), 0); 2])
                    .chain([step(0x10, note("G-6"), 0)])
                    .collect(),
            ),
        };
        Effect { name: name.into(), attack_decay: ad, sustain_release: sr, voice, priority, steps }
    }
}

/// Moves notes by semitones; those that would leave C-0 to B-7 stay.
pub fn transpose(rows: &[String], by: i32) -> Vec<String> {
    rows.iter()
        .map(|t| match Row::parse(t) {
            Ok(mut r) => {
                if let Note::On(n) = r.note
                    && let Ok(m) = u8::try_from(n as i32 + by)
                    && m < crate::song::NOTES
                {
                    r.note = Note::On(m);
                }
                r.text()
            }
            Err(_) => t.clone(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edited(s: &Song, e: SongEdit) -> Result<Song, String> {
        let mut s = s.clone();
        s.edit(e)?;
        Ok(s)
    }

    #[test]
    fn edits() {
        let s = Song::new();
        let shown = s.shown();
        assert_eq!(shown.tunes[0].voices[1], "01 loop 0");
        assert_eq!(shown.patterns[0][0], "E-4 01 ...");
        assert_eq!(shown.instruments[0].pulse[3], "loop 1");

        let mut rows = shown.patterns[0].clone();
        rows[1] = "F#4 02 301".into();
        let t = edited(&s, SongEdit::Pattern { index: 0, rows: rows.clone() }).unwrap();
        assert_eq!(t.patterns[0][1].text(), "F#4 02 301");
        rows[1] = "F#4 09 301".into();
        assert!(edited(&s, SongEdit::Pattern { index: 0, rows }).unwrap_err().contains("no instrument 09"));

        let mut tune = shown.tunes[0].clone();
        tune.voices[2] = "02 07".into();
        assert!(edited(&s, SongEdit::Tune { index: 0, value: tune.clone() }).unwrap_err().contains("no pattern 07"));
        tune.voices[2] = "02 +3 02 loop 0".into();
        tune.tempo = 5;
        assert_eq!(edited(&s, SongEdit::Tune { index: 0, value: tune }).unwrap().tunes[0].tempo, 5);

        let t = edited(&s, SongEdit::AddTune { copy: None }).unwrap();
        assert_eq!((t.tunes[1].name.as_str(), t.patterns.len()), ("TUNE", 6));
        let t = edited(&s, SongEdit::AddTune { copy: Some(0) }).unwrap();
        assert_eq!(t.tunes[1].name, "TITLE_2");
        assert!(edited(&s, SongEdit::RemoveTune { index: 0 }).is_err());

        // A pattern that plays can't go; one that doesn't can, and the numbers after it follow.
        assert!(edited(&s, SongEdit::RemovePattern { index: 1 }).unwrap_err().contains("TITLE"));
        let mut t = edited(&s, SongEdit::AddPattern { copy: None, rows: 16 }).unwrap();
        let mut tune = t.shown().tunes[0].clone();
        tune.voices[2] = "03 loop 0".into();
        t.edit(SongEdit::Tune { index: 0, value: tune }).unwrap();
        t.edit(SongEdit::RemovePattern { index: 2 }).unwrap();
        assert_eq!(t.tunes[0].voices[2], [Order::Pattern(2), Order::Loop(0)]);

        assert!(edited(&s, SongEdit::RemoveInstrument { index: 0 }).unwrap_err().contains("pattern 00, row 00"));
        let mut t = edited(&s, SongEdit::AddInstrument { copy: Some(2) }).unwrap();
        assert_eq!(t.instruments[3].name, "DRUM_2");
        let mut i = t.shown().instruments[3].clone();
        i.wave.push("loop 9".into());
        assert!(t.clone().edit(SongEdit::Instrument { index: 3, value: i.clone() }).unwrap_err().starts_with("wave 5"));
        i.wave[5] = "loop 1".into();
        t.edit(SongEdit::Instrument { index: 3, value: i }).unwrap();
        // Instruments after one that goes are renumbered in the rows.
        let mut rows = t.shown().patterns[2].clone();
        rows[0] = "C-4 04 ...".into();
        t.edit(SongEdit::Pattern { index: 2, rows }).unwrap();
        t.edit(SongEdit::AddInstrument { copy: None }).unwrap();
        let mut rows = t.shown().patterns[2].clone();
        rows[0] = "C-4 05 ...".into();
        t.edit(SongEdit::Pattern { index: 2, rows }).unwrap();
        assert!(t.clone().edit(SongEdit::RemoveInstrument { index: 2 }).is_ok());

        for p in PRESETS {
            let t = edited(&s, SongEdit::AddEffect { preset: p }).unwrap_or_else(|e| panic!("{p:?}: {e}"));
            assert!(t.compile(None).is_ok());
        }
        let t = edited(&s, SongEdit::AddEffect { preset: Preset::Coin }).unwrap();
        assert_eq!(t.effects[1].name, "COIN_2");
        let mut e = t.shown().effects[1].clone();
        e.voice = 4;
        assert!(edited(&t, SongEdit::Effect { index: 1, value: e }).unwrap_err().contains("voice is 1, 2 or 3"));
    }

    #[test]
    fn transposed() {
        assert_eq!(transpose(&["C-4 01 ...".into(), "=== .. ...".into(), "B-7 .. ...".into()], 1), ["C#4 01 ...", "=== .. ...", "B-7 .. ..."]);
    }
}
