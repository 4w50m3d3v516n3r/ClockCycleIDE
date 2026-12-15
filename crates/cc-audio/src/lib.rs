//! Plays songs as the C64 does: the 6502 player (`c64/cc64-player`) with the song's tables runs in the emulator once per
//! frame, and reSID turns what it writes into sound. What you hear is what the program will play.
//!
//! [`Engine`] does the work and is tested without sound; [`Audio`] gives it a thread and the PC's speakers. The window
//! asks for [`Status`] to show where the voices are, and how much of a frame the player needs.

mod midi;

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cc_assets::song::{self, Compiled};
use cc_sid::{Machine, Model, Video};
use serde::Serialize;

pub use midi::{Midi, MidiNote, midi_inputs};

/// What the window wants.
#[derive(Debug)]
pub enum Command {
    /// A song to play: the player and its tables, for the chip and the video standard of the song. What plays stops.
    Load {
        song: Box<Compiled>,
        model: song::Model,
        video: song::Video,
    },
    /// A tune of the loaded song, from 0.
    Play(u8),
    Stop,
    /// A note from 0 with an instrument from 1 on a voice from 0, to try it.
    Jam {
        note: u8,
        instrument: u8,
        voice: u8,
    },
    /// The jammed note's gate goes off.
    Release,
    /// A sound effect from 1.
    Effect(u8),
    /// Voices to silence: 1, 2 and 4.
    Mute(u8),
}

/// Where a voice is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Position {
    /// The entry of its orderlist, from 0.
    pub entry: Option<usize>,
    pub pattern: usize,
    pub row: usize,
}

/// Cycles of the player's routine in a frame. A PAL frame has 19,656, a raster line 63.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Raster {
    pub last: u32,
    /// Over the last 50 frames.
    pub average: u32,
    /// Since the tune began.
    pub peak: u32,
}

/// What is heard now.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    /// The tune that plays, from 0.
    pub tune: Option<u8>,
    pub positions: [Option<Position>; 3],
    pub raster: Raster,
    /// The SID's 25 registers as the player wrote them.
    pub registers: Vec<u8>,
    /// How loud each voice's envelope is, 0 to 255.
    pub envelopes: [u8; 3],
    /// An effect plays.
    pub effect: bool,
    pub mute: u8,
    /// The last 20 ms of sound, for the oscilloscope.
    pub scope: Vec<i16>,
    /// Bytes of the player, and of the song.
    pub size: (usize, usize),
    /// The player ran away: it didn't return within a frame.
    pub error: Option<String>,
}

/// The player in the emulator.
pub struct Engine {
    machine: Machine,
    rate: u32,
    song: Option<Compiled>,
    tune: Option<u8>,
    positions: [Option<Position>; 3],
    cycles: VecDeque<u32>,
    peak: u32,
    error: Option<String>,
    scope: Vec<i16>,
}

impl Engine {
    pub fn new(rate: u32) -> Engine {
        Engine {
            machine: Machine::new(Model::Mos6581, Video::Pal, rate),
            rate,
            song: None,
            tune: None,
            positions: [None; 3],
            cycles: VecDeque::new(),
            peak: 0,
            error: None,
            scope: vec![],
        }
    }

    pub fn rate(&self) -> u32 {
        self.rate
    }

    fn label(&self, name: &str) -> usize {
        self.song.as_ref().map_or(0, |s| s.label(name) as usize)
    }

    fn init(&mut self, tune: u8) {
        let Some(s) = &self.song else { return };
        let init = s.init();
        // A number without a tune: silence, and the player is ready for notes and effects.
        if self.machine.call(init, tune, 0, 0, 0, 100_000).is_none() {
            self.error = Some("the player's init doesn't return".into());
        }
        self.tune = (tune != 0xFF).then_some(tune);
        self.positions = [None; 3];
        self.cycles.clear();
        self.peak = 0;
    }

    pub fn command(&mut self, c: Command) {
        match c {
            Command::Load { song, model, video } => {
                let model = if model == song::Model::Mos8580 { Model::Mos8580 } else { Model::Mos6581 };
                let video = if video == song::Video::Ntsc { Video::Ntsc } else { Video::Pal };
                if (model, video) != (self.machine.model(), self.machine.video()) {
                    self.machine.set_chip(model, video);
                }
                self.machine.ram.fill(0);
                self.machine.load(song::ADDRESS, &song.bytes);
                self.song = Some(*song);
                self.error = None;
                self.init(0xFF);
            }
            Command::Play(tune) => self.init(tune),
            Command::Stop => self.init(0xFF),
            Command::Jam { note, instrument, voice } if self.song.is_some() => {
                let (i, v, n) = (self.label("jam_ins"), self.label("jam_voice"), self.label("req_jam"));
                self.machine.ram[i] = instrument;
                self.machine.ram[v] = voice.min(2);
                self.machine.ram[n] = note.min(song::NOTES - 1) + 1;
            }
            Command::Release if self.song.is_some() => {
                let n = self.label("req_jam");
                self.machine.ram[n] = 0xFF;
            }
            Command::Effect(e) if self.song.is_some() => {
                let n = self.label("req_fx");
                self.machine.ram[n] = e;
            }
            Command::Mute(voices) => self.machine.set_mute(voices),
            _ => {}
        }
    }

    /// The next frame's sound.
    pub fn frame(&mut self, out: &mut Vec<i16>) {
        let frame = self.machine.video().frame();
        let first = out.len();
        if self.song.is_some() && self.error.is_none() {
            self.play(frame);
        }
        self.machine.render(frame, out);
        // 20 ms of the newest sound
        let keep = (self.rate / 50) as usize;
        self.scope.extend_from_slice(&out[first..]);
        if self.scope.len() > keep {
            self.scope.drain(..self.scope.len() - keep);
        }
    }

    fn play(&mut self, frame: u32) {
        let Some(s) = &self.song else { return };
        let ram = &self.machine.ram;
        let at = |name: &str| s.label(name) as usize;
        // A row comes in this frame: where each voice reads it, before the player moves on.
        let rows = ram[at("tick")] == 0 && self.tune.is_some();
        let before: [(bool, u16, u8, u8); 3] = std::array::from_fn(|v| {
            (ram[at("v_on") + v] != 0, u16::from_le_bytes([ram[at("v_plo") + v], ram[at("v_phi") + v]]), ram[at("v_rest") + v], ram[at("v_opos") + v])
        });
        let play = s.play();
        let Some(cycles) = self.machine.call(play, 0, 0, 0, 0, frame) else {
            self.error = Some(format!("the player didn't return within a frame, {frame} cycles"));
            return;
        };
        self.cycles.push_back(cycles);
        if self.cycles.len() > 50 {
            self.cycles.pop_front();
        }
        self.peak = self.peak.max(cycles);
        if !rows {
            return;
        }
        let tune = self.tune.unwrap_or(0) as usize;
        for (v, (on, address, rest, opos)) in before.into_iter().enumerate() {
            if !on {
                self.positions[v] = None;
            } else if rest > 0 {
                if let Some(p) = &mut self.positions[v] {
                    p.row += 1;
                }
            } else if let Some((pattern, row)) = s.rows.iter().enumerate().find_map(|(p, r)| r.iter().position(|a| *a == address).map(|r| (p, r))) {
                let entry = if row == 0 { s.entry(tune, v, opos.wrapping_sub(1) as usize) } else { self.positions[v].and_then(|p| p.entry) };
                self.positions[v] = Some(Position { entry, pattern, row });
            }
        }
    }

    pub fn status(&self) -> Status {
        let effect = self.song.is_some() && self.machine.ram[self.label("fx_active")] != 0;
        Status {
            tune: self.tune,
            positions: self.positions,
            raster: Raster {
                last: self.cycles.back().copied().unwrap_or(0),
                average: if self.cycles.is_empty() { 0 } else { self.cycles.iter().sum::<u32>() / self.cycles.len() as u32 },
                peak: self.peak,
            },
            registers: self.machine.registers[..cc_sid::REGISTERS].to_vec(),
            envelopes: self.machine.envelopes(),
            effect,
            mute: self.machine.mute(),
            scope: self.scope.clone(),
            size: self.song.as_ref().map_or((0, 0), |s| (s.player, s.bytes.len() - s.player)),
            error: self.error.clone(),
        }
    }
}

// --- the speakers -----------------------------------------------------------------------------------------------

struct Shared {
    /// Samples the device has taken.
    played: AtomicU64,
    /// What was true when the sample at that number began; the oldest first.
    history: Mutex<VecDeque<(u64, Status)>>,
}

/// The engine on its own thread, with the PC's default output. Ends when dropped.
pub struct Audio {
    commands: Sender<Option<Command>>,
    shared: Arc<Shared>,
    thread: Option<std::thread::JoinHandle<()>>,
}

/// Sound that waits for the device: 60 ms, three frames.
const AHEAD: f64 = 0.06;

impl Audio {
    /// With the PC's default output.
    pub fn start() -> Result<Audio, String> {
        Audio::begin(false)
    }

    /// Without a device, as fast as one: for tests on a PC where somebody works.
    pub fn silent() -> Result<Audio, String> {
        Audio::begin(true)
    }

    fn begin(silent: bool) -> Result<Audio, String> {
        let shared = Arc::new(Shared { played: AtomicU64::new(0), history: Mutex::new(VecDeque::new()) });
        let (commands, receive) = channel();
        let (ready, started) = channel();
        let s = shared.clone();
        let thread = std::thread::Builder::new().name("music".into()).spawn(move || run(receive, s, ready, silent)).map_err(|e| e.to_string())?;
        match started.recv() {
            Ok(Ok(())) => Ok(Audio { commands, shared, thread: Some(thread) }),
            Ok(Err(e)) => {
                let _ = thread.join();
                Err(e)
            }
            Err(_) => Err("the sound's thread ended".into()),
        }
    }

    pub fn send(&self, c: Command) {
        let _ = self.commands.send(Some(c));
    }

    /// What is heard now: the newest state whose sound has reached the device.
    pub fn status(&self) -> Status {
        let played = self.shared.played.load(Ordering::Relaxed);
        let h = self.shared.history.lock().unwrap();
        h.iter().rev().find(|(at, _)| *at <= played).or(h.front()).map(|(_, s)| s.clone()).unwrap_or_default()
    }
}

impl Drop for Audio {
    fn drop(&mut self) {
        let _ = self.commands.send(None);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// Takes the samples as a device would, 48,000 a second, and throws them away. Ends with the producer.
fn nowhere(shared: Arc<Shared>) -> (rtrb::Producer<i16>, u32) {
    const RATE: u32 = 48_000;
    let (producer, mut consumer) = rtrb::RingBuffer::<i16>::new(RATE as usize / 4);
    std::thread::spawn(move || {
        let begin = std::time::Instant::now();
        let mut taken: u64 = 0;
        while !consumer.is_abandoned() {
            std::thread::sleep(Duration::from_millis(10));
            let due = (begin.elapsed().as_secs_f64() * RATE as f64) as u64;
            while taken < due {
                if consumer.pop().is_ok() {
                    shared.played.fetch_add(1, Ordering::Relaxed);
                }
                taken += 1;
            }
        }
    });
    (producer, RATE)
}

fn run(commands: Receiver<Option<Command>>, shared: Arc<Shared>, ready: Sender<Result<(), String>>, silent: bool) {
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    let host = cpal::default_host();
    let start = || -> Result<_, String> {
        if silent {
            let (producer, rate) = nowhere(shared.clone());
            return Ok((None, producer, rate));
        }
        let device = host.default_output_device().ok_or("the PC has no device for sound")?;
        let config = device.default_output_config().map_err(|e| e.to_string())?;
        let (format, config) = (config.sample_format(), config.config());
        let (rate, channels) = (config.sample_rate, config.channels as usize);
        let (producer, mut consumer) = rtrb::RingBuffer::<i16>::new(rate as usize / 4);
        let played = shared.clone();
        // Only what came from the engine counts: while it is late, the device plays silence, and what is shown waits.
        let mut next = move || -> i16 { consumer.pop().inspect(|_| _ = played.played.fetch_add(1, Ordering::Relaxed)).unwrap_or(0) };
        let failed = |e: cpal::Error| eprintln!("sound: {e}");
        let stream = match format {
            cpal::SampleFormat::F32 => device.build_output_stream(
                config,
                move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                    for frame in data.chunks_mut(channels) {
                        frame.fill(next() as f32 / 32768.0);
                    }
                },
                failed,
                None,
            ),
            cpal::SampleFormat::I16 => device.build_output_stream(
                config,
                move |data: &mut [i16], _: &cpal::OutputCallbackInfo| {
                    for frame in data.chunks_mut(channels) {
                        frame.fill(next());
                    }
                },
                failed,
                None,
            ),
            f => return Err(format!("the device wants samples as {f}, which the IDE can't give yet")),
        }
        .map_err(|e| e.to_string())?;
        stream.play().map_err(|e| e.to_string())?;
        Ok((Some(stream), producer, rate))
    };
    let (_stream, mut producer, rate) = match start() {
        Ok(s) => {
            let _ = ready.send(Ok(()));
            s
        }
        Err(e) => {
            let _ = ready.send(Err(e));
            return;
        }
    };
    let mut engine = Engine::new(rate);
    let mut buffer = Vec::with_capacity(2048);
    let mut made: u64 = 0;
    let capacity = producer.buffer().capacity();
    let ahead = (rate as f64 * AHEAD) as usize;
    loop {
        match commands.recv_timeout(Duration::from_millis(4)) {
            Ok(Some(c)) => {
                engine.command(c);
                while let Ok(c) = commands.try_recv() {
                    match c {
                        Some(c) => engine.command(c),
                        None => return,
                    }
                }
            }
            Ok(None) | Err(RecvTimeoutError::Disconnected) => return,
            Err(RecvTimeoutError::Timeout) => {}
        }
        // The device took less than was made while the PC was busy: what is waiting counts.
        while capacity - producer.slots() < ahead {
            buffer.clear();
            engine.frame(&mut buffer);
            let status = engine.status();
            let n = buffer.len().min(producer.slots());
            if let Ok(chunk) = producer.write_chunk_uninit(n) {
                chunk.fill_from_iter(buffer.iter().copied());
            }
            let mut h = shared.history.lock().unwrap();
            h.push_back((made, status));
            while h.len() > 10 {
                h.pop_front();
            }
            made += n as u64;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cc_assets::song::Song;

    fn engine() -> (Engine, Song) {
        let song = Song::new();
        let mut e = Engine::new(44_100);
        e.command(Command::Load { song: Box::new(song.compile(None).unwrap()), model: song.model, video: song.video });
        (e, song)
    }

    fn loudness(samples: &[i16]) -> f64 {
        let middle = samples.iter().map(|&s| s as f64).sum::<f64>() / samples.len() as f64;
        (samples.iter().map(|&s| (s as f64 - middle).powi(2)).sum::<f64>() / samples.len() as f64).sqrt()
    }

    #[test]
    fn it_plays_and_tells_where() {
        let (mut e, _) = engine();
        let mut out = vec![];
        for _ in 0..10 {
            e.frame(&mut out);
        }
        assert!(loudness(&out[out.len() / 2..]) < 50.0, "silence before Play: {}", loudness(&out[out.len() / 2..]));
        e.command(Command::Play(0));
        let mut seen = vec![];
        for _ in 0..(16 * 6 * 2 + 1) {
            out.clear();
            e.frame(&mut out);
            seen.push(e.status());
        }
        assert!(loudness(&out) > 500.0);
        let s = &seen[0];
        assert_eq!(
            s.positions,
            [
                Some(Position { entry: Some(0), pattern: 0, row: 0 }),
                Some(Position { entry: Some(0), pattern: 1, row: 0 }),
                Some(Position { entry: Some(0), pattern: 2, row: 0 })
            ]
        );
        // Rows 1 and 2 of the melody are one rest: they count, too.
        assert_eq!(seen[6].positions[0].unwrap().row, 1);
        assert_eq!(seen[12].positions[0].unwrap().row, 2);
        assert_eq!(seen[15 * 6].positions[0].unwrap().row, 15);
        assert_eq!(seen[16 * 6].positions[0], Some(Position { entry: Some(1), pattern: 0, row: 0 }));
        // The bass's pattern again: its orderlist loops to entry 0.
        assert_eq!(seen[16 * 6].positions[1], Some(Position { entry: Some(0), pattern: 1, row: 0 }));
        // The third time voice 1 has a transpose before its pattern: entry 3.
        assert_eq!(seen[32 * 6].positions[0].unwrap().entry, Some(3));
        let r = seen.last().unwrap().raster;
        assert!(r.average > 300 && r.average <= r.peak && r.peak < 3000, "{r:?}");
        assert_eq!(s.registers.len(), 25);
        assert_eq!(seen[10].scope.len(), 44_100 / 50);
        assert!(s.size.0 > 1000 && s.size.1 > 100, "{:?}", s.size);
        e.command(Command::Stop);
        assert_eq!(e.status().tune, None);
        assert_eq!(e.status().positions, [None; 3]);
    }

    #[test]
    fn notes_effects_and_silent_voices() {
        let (mut e, _) = engine();
        let mut out = vec![];
        e.command(Command::Jam { note: 48, instrument: 1, voice: 0 });
        for _ in 0..25 {
            e.frame(&mut out);
        }
        assert!(loudness(&out[out.len() / 2..]) > 500.0);
        assert!(e.status().envelopes[0] > 100);
        e.command(Command::Mute(1));
        out.clear();
        for _ in 0..10 {
            e.frame(&mut out);
        }
        assert!(loudness(&out[out.len() / 2..]) < 100.0, "{}", loudness(&out[out.len() / 2..]));
        assert_eq!(e.status().mute, 1);
        e.command(Command::Mute(0));
        e.command(Command::Release);
        for _ in 0..3 {
            e.frame(&mut out);
        }
        assert_eq!(e.status().registers[4] & 1, 0, "the gate is off");
        e.command(Command::Effect(1));
        e.frame(&mut out);
        e.frame(&mut out);
        assert!(e.status().effect);
        for _ in 0..20 {
            e.frame(&mut out);
        }
        assert!(!e.status().effect);
    }

    #[test]
    fn a_player_that_runs_away() {
        let (mut e, _) = engine();
        // An endless loop where play begins.
        let play = e.song.as_ref().unwrap().play() as usize;
        e.machine.ram[play..play + 3].copy_from_slice(&[0x4C, play as u8, (play >> 8) as u8]);
        let mut out = vec![];
        e.frame(&mut out);
        assert!(e.status().error.is_some());
        assert!(out.len().abs_diff(882) < 4, "the sound goes on");
    }

    #[test]
    fn without_a_device() {
        let a = Audio::silent().unwrap();
        let song = Song::new();
        a.send(Command::Load { song: Box::new(song.compile(None).unwrap()), model: song.model, video: song.video });
        a.send(Command::Play(0));
        // The engine needs a moment to begin; what is shown waits for what is heard.
        while a.status().positions[0].is_none() {
            std::thread::sleep(Duration::from_millis(5));
        }
        std::thread::sleep(Duration::from_millis(600));
        let row = a.status().positions[0].expect("voice 1 plays").row;
        assert!((4..=5).contains(&row), "row {row}");
    }

    /// With the PC's sound device, all voices silent: somebody works at this PC.
    #[test]
    #[ignore = "needs a sound device"]
    fn with_the_device() {
        let a = Audio::start().unwrap();
        let song = Song::new();
        a.send(Command::Mute(7));
        a.send(Command::Load { song: Box::new(song.compile(None).unwrap()), model: song.model, video: song.video });
        a.send(Command::Play(0));
        while a.status().positions[0].is_none() {
            std::thread::sleep(Duration::from_millis(5));
        }
        std::thread::sleep(Duration::from_millis(1300));
        let s = a.status();
        // 1.3 s are 65 frames, more than 10 rows: what is shown follows what is heard.
        let row = s.positions[0].expect("voice 1 plays").row;
        assert!((10..=11).contains(&row), "row {row}");
        assert_eq!(s.mute, 7);
        drop(a);
    }
}
