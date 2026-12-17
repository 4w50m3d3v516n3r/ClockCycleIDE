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
    pub title: String,
    pub author: String,
    pub released: String,
    pub model: Model,
    pub video: Video,
    pub speed: u8,
    pub second_sid: Option<u16>,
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
    #[serde(default)]
    pub groove: Vec<u8>,
    /// 3, or 6 with a second SID.
    pub voices: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstrumentShown {
    pub name: String,
    pub attack_decay: u8,
    pub sustain_release: u8,
    pub gate: u8,
    pub hard_restart: bool,
    #[serde(default)]
    pub first_wave: u8,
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
    Alarm,
    Engine,
    Teleport,
    Select,
    Kick,
    Snare,
    HiHat,
}

pub const PRESETS: [Preset; 15] = [
    Preset::Blip,
    Preset::Select,
    Preset::Coin,
    Preset::Jump,
    Preset::Laser,
    Preset::Shot,
    Preset::Explosion,
    Preset::Hit,
    Preset::PowerUp,
    Preset::Alarm,
    Preset::Engine,
    Preset::Teleport,
    Preset::Kick,
    Preset::Snare,
    Preset::HiHat,
];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
pub enum SongEdit {
    Song {
        #[serde(default)]
        title: String,
        #[serde(default)]
        author: String,
        #[serde(default)]
        released: String,
        model: Model,
        video: Video,
        /// Calls of the player in each frame; an older window doesn't send it.
        #[serde(default)]
        speed: Option<u8>,
        /// Voices 4 to 6 on a second SID at this address, or none.
        #[serde(default, rename = "secondSid")]
        second_sid: Option<u16>,
        #[serde(rename = "hardRestart")]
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
    /// A new one at the end: empty, a copy, or a preset with, if `demo`, a pattern that shows it.
    AddInstrument {
        copy: Option<usize>,
        #[serde(default)]
        preset: Option<crate::presets::Sound>,
        #[serde(default)]
        demo: bool,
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
    /// The effect, changed a little: its pitch, length and waveforms, by `amount` from 0 to 1. The same seed gives the
    /// same change.
    MutateEffect {
        index: usize,
        seed: u32,
        amount: f64,
    },
    /// A new effect at the end, from a preset changed much.
    RandomEffect {
        seed: u32,
    },
    RemoveEffect {
        index: usize,
    },
}

impl Song {
    pub fn shown(&self) -> Shown {
        let lines = |v: Vec<String>| v;
        Shown {
            title: self.title.clone(),
            author: self.author.clone(),
            released: self.released.clone(),
            model: self.model,
            video: self.video,
            speed: self.speed,
            second_sid: self.second_sid,
            hard_restart: [self.hard_restart.0, self.hard_restart.1],
            tunes: self
                .tunes
                .iter()
                .map(|t| TuneShown {
                    name: t.name.clone(),
                    tempo: t.tempo,
                    groove: t.groove.clone(),
                    voices: t.voices.iter().map(|v| orders_text(v)).collect(),
                })
                .collect(),
            instruments: self
                .instruments
                .iter()
                .map(|i| InstrumentShown {
                    name: i.name.clone(),
                    attack_decay: i.attack_decay,
                    sustain_release: i.sustain_release,
                    gate: i.gate,
                    hard_restart: i.hard_restart,
                    first_wave: i.first_wave,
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
        let at = |i: usize, len: usize, what: &str| if i < len { Ok(()) } else { Err(cc_lang::t!("there is no {what} {i}")) };
        match edit {
            SongEdit::Song { title, author, released, model, video, speed, second_sid, hard_restart } => {
                if let Some(a) = second_sid
                    && !crate::song::is_second_sid(a)
                {
                    return Err(cc_lang::t!("a second SID is at $D420 to $D7E0 or $DE00 to $DFE0, a multiple of $20, not ${a:04X}"));
                }
                // With a second SID each tune gets three more voices, on an empty pattern of their own; without it they go.
                if second_sid.is_some() != self.second_sid.is_some() {
                    let voices = crate::song::voices_of(second_sid);
                    if second_sid.is_some() {
                        if self.patterns.len() == crate::song::PATTERNS {
                            return Err(cc_lang::t!("the new voices need an empty pattern, and the song has {} already", crate::song::PATTERNS));
                        }
                        self.patterns.push(vec![Row::default(); 32]);
                    }
                    let empty = vec![Order::Pattern((self.patterns.len() - 1) as u8), Order::Loop(0)];
                    for t in &mut self.tunes {
                        t.voices.resize(voices, empty.clone());
                    }
                }
                self.second_sid = second_sid;
                if let Some(speed) = speed {
                    if !(1..=crate::song::SPEED).contains(&speed) {
                        return Err(cc_lang::t!("the speed is 1 to {} calls of the player in each frame", crate::song::SPEED));
                    }
                    self.speed = speed;
                }
                for (what, text) in [(cc_lang::t!("Title"), &title), (cc_lang::t!("Author"), &author), (cc_lang::t!("Released"), &released)] {
                    if text.chars().count() > 32 || text.chars().any(|c| c as u32 > 255 || c.is_control()) {
                        return Err(cc_lang::t!("{what}: up to 32 letters, without signs that SID files can't hold"));
                    }
                }
                (self.title, self.author, self.released) = (title, author, released);
                (self.model, self.video, self.hard_restart) = (model, video, (hard_restart[0], hard_restart[1]));
            }
            SongEdit::Tune { index, value } => {
                at(index, self.tunes.len(), &cc_lang::t!("tune"))?;
                if value.tempo == 0 || value.groove.len() == 1 || value.groove.len() > crate::song::GROOVE || value.groove.contains(&0) {
                    return Err(cc_lang::t!("the tempo is 1 to 255 frames for each row, or a groove of 2 to {} such values", crate::song::GROOVE));
                }
                if value.voices.len() != self.voices() {
                    return Err(cc_lang::t!("the tune has {} voices", self.voices()));
                }
                let mut voices = vec![];
                for (v, t) in value.voices.iter().enumerate() {
                    voices.push(parse_orders(t).map_err(|e| format!("voice {}: {e}", v + 1))?);
                }
                self.tunes[index] = Tune { name: value.name, tempo: value.tempo, groove: value.groove, voices };
            }
            SongEdit::AddTune { copy } => {
                let mut t = match copy {
                    Some(i) => {
                        at(i, self.tunes.len(), &cc_lang::t!("tune"))?;
                        self.tunes[i].clone()
                    }
                    None => {
                        // Each voice its own new empty pattern.
                        let first = self.patterns.len();
                        if first + self.voices() > crate::song::PATTERNS {
                            return Err(cc_lang::t!("a new tune needs {} empty patterns, and the song can have {}", self.voices(), crate::song::PATTERNS));
                        }
                        for _ in 0..self.voices() {
                            self.patterns.push(vec![Row::default(); 32]);
                        }
                        Tune {
                            name: "TUNE".into(),
                            tempo: 6,
                            groove: vec![],
                            voices: (0..self.voices()).map(|v| vec![Order::Pattern((first + v) as u8), Order::Loop(0)]).collect(),
                        }
                    }
                };
                t.name = free_name(&t.name, self.tunes.iter().map(|t| t.name.as_str()).chain(self.effects.iter().map(|e| e.name.as_str())));
                self.tunes.push(t);
            }
            SongEdit::RemoveTune { index } => {
                at(index, self.tunes.len(), &cc_lang::t!("tune"))?;
                if self.tunes.len() == 1 {
                    return Err(cc_lang::t!("a song has a tune, at least one"));
                }
                self.tunes.remove(index);
            }
            SongEdit::Pattern { index, rows } => {
                at(index, self.patterns.len(), &cc_lang::t!("pattern"))?;
                self.patterns[index] =
                    rows.iter().enumerate().map(|(r, t)| Row::parse(t).map_err(|e| format!("row {r:02X}: {e}"))).collect::<Result<_, _>>()?;
            }
            SongEdit::AddPattern { copy, rows } => {
                let p = match copy {
                    Some(i) => {
                        at(i, self.patterns.len(), &cc_lang::t!("pattern"))?;
                        self.patterns[i].clone()
                    }
                    None => vec![Row::default(); rows],
                };
                self.patterns.push(p);
            }
            SongEdit::RemovePattern { index } => {
                at(index, self.patterns.len(), &cc_lang::t!("pattern"))?;
                if let Some(t) = self.tunes.iter().find(|t| t.voices.iter().flatten().any(|o| *o == Order::Pattern(index as u8))) {
                    return Err(cc_lang::t!("pattern {index:02X} is in the orderlist of {}", t.name));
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
                at(index, self.instruments.len(), &cc_lang::t!("instrument"))?;
                let step = |what: &str, n: usize, e: String| format!("{what} {n}: {e}");
                let wave = value
                    .wave
                    .iter()
                    .enumerate()
                    .map(|(n, s)| WaveStep::parse(s, n).map_err(|e| step(&cc_lang::t!("wave table, step"), n, e)))
                    .collect::<Result<_, _>>()?;
                let pulse = value
                    .pulse
                    .iter()
                    .enumerate()
                    .map(|(n, s)| PulseStep::parse(s, n).map_err(|e| step(&cc_lang::t!("pulse table, step"), n, e)))
                    .collect::<Result<_, _>>()?;
                let filter = value
                    .filter
                    .iter()
                    .enumerate()
                    .map(|(n, s)| FilterStep::parse(s, n).map_err(|e| step(&cc_lang::t!("filter table, step"), n, e)))
                    .collect::<Result<_, _>>()?;
                self.instruments[index] = Instrument {
                    name: value.name,
                    attack_decay: value.attack_decay,
                    sustain_release: value.sustain_release,
                    gate: value.gate,
                    hard_restart: value.hard_restart,
                    first_wave: value.first_wave,
                    wave,
                    pulse,
                    filter,
                    vibrato: value.vibrato,
                };
            }
            SongEdit::AddInstrument { copy, preset, demo } => {
                let mut i = match (copy, preset) {
                    (Some(i), _) => {
                        at(i, self.instruments.len(), &cc_lang::t!("instrument"))?;
                        self.instruments[i].clone()
                    }
                    (None, Some(p)) => crate::presets::instrument(p),
                    (None, None) => Instrument::new("INSTRUMENT".into()),
                };
                i.name = free_name(&i.name, self.instruments.iter().map(|i| i.name.as_str()));
                self.instruments.push(i);
                if let (Some(p), true) = (preset, demo) {
                    self.patterns.push(crate::presets::demo(p, self.instruments.len() as u8));
                }
            }
            SongEdit::RemoveInstrument { index } => {
                at(index, self.instruments.len(), &cc_lang::t!("instrument"))?;
                let number = index as u8 + 1;
                for (p, rows) in self.patterns.iter().enumerate() {
                    if let Some(r) = rows.iter().position(|r| r.instrument == number) {
                        return Err(cc_lang::t!("instrument {number:02X} is used in pattern {p:02X}, row {r:02X}"));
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
                at(index, self.effects.len(), &cc_lang::t!("effect"))?;
                let mut steps = vec![];
                for (n, [wave, f, pulse]) in value.steps.iter().copied().enumerate() {
                    if wave > 0xFE || pulse > 0xFF {
                        return Err(cc_lang::t!("step {n}: the waveform is 00 to FE, the pulse width 00 to FF"));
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
                at(index, self.effects.len(), &cc_lang::t!("effect"))?;
                self.effects.remove(index);
            }
            SongEdit::MutateEffect { index, seed, amount } => {
                at(index, self.effects.len(), &cc_lang::t!("effect"))?;
                self.effects[index] = self.effects[index].mutated(seed, amount.clamp(0.0, 1.0));
            }
            SongEdit::RandomEffect { seed } => {
                let mut r = Random::new(seed);
                let preset = PRESETS[r.below(PRESETS.len())];
                let mut e = Effect::preset(preset, self.video).mutated(r.next(), 1.0);
                e.name = free_name(&format!("{}_X", e.name), self.effects.iter().map(|e| e.name.as_str()).chain(self.tunes.iter().map(|t| t.name.as_str())));
                self.effects.push(e);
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
            // Two tones in turn, three times.
            Preset::Alarm => (
                "ALARM",
                0x00,
                0xF0,
                3,
                2,
                (0..6).flat_map(|k| vec![step(0x41, note(if k % 2 == 0 { "A-5" } else { "E-5" }), 0x08); 8]).chain([step(0x40, note("E-5"), 0x08)]).collect(),
            ),
            // A low pulse that throbs: its width and pitch move a little.
            Preset::Engine => (
                "ENGINE",
                0x00,
                0xF0,
                3,
                0,
                (0..48).map(|k| step(0x41, note("C-2") + if k % 4 < 2 { 0 } else { 40 }, (2 + (k % 6)) as u8)).chain([step(0x40, note("C-2"), 0x04)]).collect(),
            ),
            // Up and down, faster each time, then high and gone.
            Preset::Teleport => (
                "TELEPORT",
                0x00,
                0xA0,
                3,
                1,
                [
                    glide(0x11, note("C-4"), note("C-6"), 10, 0),
                    glide(0x11, note("C-6"), note("C-5"), 6, 0),
                    glide(0x11, note("C-5"), note("C-7"), 8, 0),
                    vec![step(0x10, note("C-7"), 0); 3],
                ]
                .concat(),
            ),
            Preset::Select => (
                "SELECT",
                0x00,
                0xA0,
                3,
                0,
                [vec![step(0x41, note("G-5"), 0x08); 2], vec![step(0x41, note("D-6"), 0x08); 4], vec![step(0x40, note("D-6"), 0x08)]].concat(),
            ),
            // Drums for games without music: noise, then a falling tone.
            Preset::Kick => (
                "KICK",
                0x00,
                0xA0,
                3,
                1,
                [vec![step(0x81, 0x6000, 0)], glide(0x11, note("C-3"), note("C-1"), 8, 0), vec![step(0x10, note("C-1"), 0)]].concat(),
            ),
            Preset::Snare => (
                "SNARE",
                0x00,
                0xA0,
                3,
                1,
                [vec![step(0x81, 0x5000, 0), step(0x41, note("D-3"), 0x08), step(0x81, 0x4000, 0)], glide(0x80, 0x3800, 0x2800, 6, 0)].concat(),
            ),
            Preset::HiHat => ("HIHAT", 0x00, 0x80, 3, 0, [vec![step(0x81, 0xE000, 0); 2], vec![step(0x80, 0xE000, 0); 2]].concat()),
        };
        Effect { name: name.into(), attack_decay: ad, sustain_release: sr, voice, priority, steps }
    }
}

/// A small generator of numbers: the same seed, the same effect.
struct Random(u32);

impl Random {
    fn new(seed: u32) -> Random {
        Random(seed.wrapping_mul(2_654_435_761) | 1)
    }
    fn next(&mut self) -> u32 {
        // xorshift32
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
    /// From -1 to 1.
    fn signed(&mut self) -> f64 {
        self.next() as f64 / u32::MAX as f64 * 2.0 - 1.0
    }
    fn below(&mut self, n: usize) -> usize {
        self.next() as usize % n
    }
}

impl Effect {
    /// Changed by `amount` (0 to 1): up to 7 semitones higher or lower, up to 40 % longer or shorter, tones that may
    /// become other tones, and a little of the release.
    pub fn mutated(&self, seed: u32, amount: f64) -> Effect {
        let mut r = Random::new(seed);
        let pitch = 2f64.powf(r.signed() * amount * 7.0 / 12.0);
        let length = (1.0 + r.signed() * amount * 0.4).max(0.3);
        let tones = [0x11u8, 0x21, 0x41];
        let swap = (r.signed().abs() < amount * 0.5).then(|| tones[r.below(3)]);
        let n = ((self.steps.len() as f64 * length).round() as usize).clamp(1, 255);
        let steps = (0..n)
            .map(|k| {
                let from = &self.steps[(k * self.steps.len() / n).min(self.steps.len() - 1)];
                let mut wave = from.wave;
                // Noise stays noise; a tone may become another, with its gate as it was.
                if let Some(t) = swap
                    && wave & 0x80 == 0
                    && wave & 0x70 != 0
                {
                    wave = t & 0xF0 | wave & 0x0F;
                }
                let frequency = (from.frequency as f64 * pitch).round().clamp(1.0, 65535.0) as u16;
                let pulse =
                    if wave & 0x40 != 0 { (from.pulse.max(1) as f64 * (1.0 + r.signed() * amount * 0.5)).round().clamp(1.0, 15.0) as u8 } else { from.pulse };
                EffectStep { wave, frequency, pulse }
            })
            .collect();
        let release = (self.sustain_release & 0x0F) as f64 + r.signed() * amount * 3.0;
        Effect { steps, sustain_release: self.sustain_release & 0xF0 | release.round().clamp(0.0, 15.0) as u8, ..self.clone() }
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
        assert_eq!(edited(&s, SongEdit::Tune { index: 0, value: tune.clone() }).unwrap().tunes[0].tempo, 5);
        tune.groove = vec![4, 4, 6];
        assert_eq!(edited(&s, SongEdit::Tune { index: 0, value: tune.clone() }).unwrap().tunes[0].groove, [4, 4, 6]);
        tune.groove = vec![4];
        assert!(edited(&s, SongEdit::Tune { index: 0, value: tune }).unwrap_err().contains("groove of 2 to 8"));

        let t = edited(&s, SongEdit::AddTune { copy: None }).unwrap();
        assert_eq!((t.tunes[1].name.as_str(), t.patterns.len()), ("TUNE", 6));

        // A second SID: three more voices in each tune, on a new empty pattern; without it they go again.
        let settings = |second_sid, speed| SongEdit::Song {
            title: String::new(),
            author: String::new(),
            released: String::new(),
            model: s.model,
            video: s.video,
            speed: Some(speed),
            second_sid,
            hard_restart: [0, 0],
        };
        let two = edited(&s, settings(Some(0xD500), 2)).unwrap();
        assert_eq!((two.second_sid, two.speed, two.tunes[0].voices.len(), two.patterns.len()), (Some(0xD500), 2, 6, 4));
        assert_eq!(two.tunes[0].voices[5], [Order::Pattern(3), Order::Loop(0)]);
        assert_eq!(two.shown().tunes[0].voices.len(), 6);
        let t = edited(&two, SongEdit::AddTune { copy: None }).unwrap();
        assert_eq!((t.tunes[1].voices.len(), t.patterns.len()), (6, 10));
        assert_eq!(edited(&two, settings(None, 1)).unwrap().tunes[0].voices.len(), 3);
        assert!(edited(&s, settings(Some(0xD401), 1)).unwrap_err().contains("multiple of $20"));
        assert!(edited(&s, settings(None, 9)).unwrap_err().contains("1 to 8"));
        let mut tune = two.shown().tunes[0].clone();
        tune.voices.pop();
        assert!(edited(&two, SongEdit::Tune { index: 0, value: tune }).unwrap_err().contains("6 voices"));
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
        let mut t = edited(&s, SongEdit::AddInstrument { copy: Some(2), preset: None, demo: false }).unwrap();
        assert_eq!(t.instruments[3].name, "DRUM_2");
        let mut i = t.shown().instruments[3].clone();
        i.wave.push("loop 9".into());
        assert!(t.clone().edit(SongEdit::Instrument { index: 3, value: i.clone() }).unwrap_err().starts_with("wave table, step 5"));
        i.wave[5] = "loop 1".into();
        t.edit(SongEdit::Instrument { index: 3, value: i }).unwrap();
        // Instruments after one that goes are renumbered in the rows.
        let mut rows = t.shown().patterns[2].clone();
        rows[0] = "C-4 04 ...".into();
        t.edit(SongEdit::Pattern { index: 2, rows }).unwrap();
        t.edit(SongEdit::AddInstrument { copy: None, preset: None, demo: false }).unwrap();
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
    fn mutated_and_random() {
        let s = edited(&Song::new(), SongEdit::AddEffect { preset: Preset::Laser }).unwrap();
        let n = s.effects.len() - 1;
        let a = edited(&s, SongEdit::MutateEffect { index: n, seed: 7, amount: 0.5 }).unwrap();
        let b = edited(&s, SongEdit::MutateEffect { index: n, seed: 7, amount: 0.5 }).unwrap();
        assert_eq!(a, b, "the same seed, the same change");
        assert_ne!(a.effects[n], s.effects[n]);
        assert_eq!(edited(&s, SongEdit::MutateEffect { index: n, seed: 7, amount: 0.0 }).unwrap().effects[n], s.effects[n]);
        for seed in 0..50 {
            let t = edited(&s, SongEdit::RandomEffect { seed }).unwrap();
            assert!(t.compile(None).is_ok());
            assert!(t.effects.last().unwrap().name.ends_with("_X") || t.effects.last().unwrap().name.contains("_X_"));
        }
        let t = edited(&s, SongEdit::AddInstrument { copy: None, preset: Some(crate::presets::Sound::Kick), demo: true }).unwrap();
        assert_eq!(t.instruments.last().unwrap().name, "KICK");
        assert_eq!(t.patterns.len(), s.patterns.len() + 1);
        assert_eq!(t.patterns.last().unwrap()[0].instrument as usize, t.instruments.len());
    }

    #[test]
    fn transposed() {
        assert_eq!(transpose(&["C-4 01 ...".into(), "=== .. ...".into(), "B-7 .. ...".into()], 1), ["C#4 01 ...", "=== .. ...", "B-7 .. ..."]);
    }
}
