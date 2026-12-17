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
use cc_sid::c64::Player;
use cc_sid::file::SidFile;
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
    /// A SID file instead of a song; Play starts its tunes, from 0.
    LoadSid(Box<SidFile>),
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
    /// For each voice: 3, or 6 with a second SID.
    pub positions: Vec<Option<Position>>,
    pub raster: Raster,
    /// The SID's 25 registers as the player wrote them, and the second SID's 25 after them.
    pub registers: Vec<u8>,
    /// How loud each voice's envelope is, 0 to 255.
    pub envelopes: Vec<u8>,
    /// An effect plays.
    pub effect: bool,
    pub mute: u8,
    /// The last 20 ms of sound, for the oscilloscope.
    pub scope: Vec<i16>,
    /// Bytes of the player, and of the song.
    pub size: (usize, usize),
    /// How often the player was called in the last frame: more than once in multispeed tunes.
    pub calls: u32,
    /// The player ran away: it didn't return within a frame.
    pub error: Option<String>,
}

/// The player in the emulator.
pub struct Engine {
    machine: Machine,
    rate: u32,
    song: Option<Compiled>,
    tune: Option<u8>,
    positions: Vec<Option<Position>>,
    cycles: VecDeque<u32>,
    peak: u32,
    error: Option<String>,
    scope: Vec<i16>,
    /// A SID file and, while one of its tunes plays, its player with its own C64.
    sid: Option<Box<SidFile>>,
    player: Option<Box<Player>>,
    calls: u32,
}

impl Engine {
    pub fn new(rate: u32) -> Engine {
        Engine {
            machine: Machine::new(Model::Mos6581, Video::Pal, rate),
            rate,
            song: None,
            tune: None,
            positions: vec![None; 3],
            cycles: VecDeque::new(),
            peak: 0,
            error: None,
            scope: vec![],
            sid: None,
            player: None,
            calls: 0,
        }
    }

    pub fn rate(&self) -> u32 {
        self.rate
    }

    fn label(&self, name: &str) -> usize {
        self.song.as_ref().map_or(0, |s| s.label(name) as usize)
    }

    fn init(&mut self, tune: u8) {
        self.calls = 0;
        if let Some(f) = &self.sid {
            self.player = None;
            self.tune = None;
            self.positions = vec![None; self.song.as_ref().map_or(3, |s| s.voices())];
            self.cycles.clear();
            self.peak = 0;
            self.error = None;
            if tune == 0xFF {
                return;
            }
            let model = if f.model() == Some(Model::Mos8580) { Model::Mos8580 } else { Model::Mos6581 };
            let video = f.video().unwrap_or(Video::Pal);
            match Player::new(f, tune as u16 + 1, model, video, self.rate) {
                Ok(mut p) => {
                    p.machine.set_mute(self.machine.mute());
                    self.player = Some(Box::new(p));
                    self.tune = Some(tune);
                }
                Err(e) => self.error = Some(e),
            }
            return;
        }
        let Some(s) = &self.song else { return };
        let init = s.init();
        // A number without a tune: silence, and the player is ready for notes and effects.
        if self.machine.call(init, tune, 0, 0, 0, 100_000).is_none() {
            self.error = Some(cc_lang::t!("the player's init doesn't return"));
        }
        self.tune = (tune != 0xFF).then_some(tune);
        self.positions = vec![None; self.song.as_ref().map_or(3, |s| s.voices())];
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
                self.machine.set_second(song.second_sid);
                self.machine.ram.fill(0);
                self.machine.load(song::ADDRESS, &song.bytes);
                self.song = Some(*song);
                (self.sid, self.player) = (None, None);
                self.error = None;
                self.init(0xFF);
            }
            Command::Play(tune) => self.init(tune),
            Command::Stop => self.init(0xFF),
            Command::Jam { note, instrument, voice } if self.song.is_some() => {
                let (i, v, n) = (self.label("jam_ins"), self.label("jam_voice"), self.label("req_jam"));
                self.machine.ram[i] = instrument;
                self.machine.ram[v] = voice.min(self.song.as_ref().map_or(3, |s| s.voices()) as u8 - 1);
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
            Command::Mute(voices) => {
                self.machine.set_mute(voices);
                if let Some(p) = &mut self.player {
                    p.machine.set_mute(voices);
                }
            }
            Command::LoadSid(file) => {
                self.song = None;
                self.sid = Some(file);
                self.init(0xFF);
            }
            _ => {}
        }
    }

    /// The next frame's sound.
    pub fn frame(&mut self, out: &mut Vec<i16>) {
        let first = out.len();
        if let Some(p) = &mut self.player {
            let f = p.frame(out);
            self.calls = f.calls;
            self.cycles.push_back(f.cycles);
            if self.cycles.len() > 50 {
                self.cycles.pop_front();
            }
            self.peak = self.peak.max(f.cycles);
            if self.error.is_none() {
                self.error = p.broken.clone();
            }
        } else {
            let frame = self.machine.video().frame();
            if self.song.is_some() && self.error.is_none() {
                self.play(frame);
            }
            self.machine.render(frame, out);
        }
        // 20 ms of the newest sound
        let keep = (self.rate / 50) as usize;
        self.scope.extend_from_slice(&out[first..]);
        if self.scope.len() > keep {
            self.scope.drain(..self.scope.len() - keep);
        }
    }

    /// A frame of the song: as many calls of play as its speed, each at the beginning of its part of the frame.
    fn play(&mut self, frame: u32) {
        let Some(s) = &self.song else { return };
        let calls = s.speed.max(1) as u32;
        let part = frame / calls;
        let mut cycles = 0;
        for n in 0..calls {
            match self.call_play(n * part, part) {
                Some(c) => cycles += c,
                None => {
                    self.error = Some(cc_lang::t!("the player didn't return within its part of the frame, {part} cycles"));
                    return;
                }
            }
        }
        self.cycles.push_back(cycles);
        if self.cycles.len() > 50 {
            self.cycles.pop_front();
        }
        self.peak = self.peak.max(cycles);
        self.calls = calls;
    }

    /// One call of play at the cycle `at` of the frame, and where each voice is after it. Its cycles, or None if it
    /// takes longer than `limit`.
    fn call_play(&mut self, start: u32, limit: u32) -> Option<u32> {
        let s = self.song.as_ref()?;
        let ram = &self.machine.ram;
        let at = |name: &str| s.label(name) as usize;
        // Where each voice reads its row, if one comes in this frame, before the player moves on. Each voice has its
        // own tempo.
        let before: Vec<(bool, bool, u16, u8, u8)> = (0..s.voices())
            .map(|v| {
                (
                    ram[at("v_tick") + v] == 0,
                    ram[at("v_on") + v] != 0,
                    u16::from_le_bytes([ram[at("v_plo") + v], ram[at("v_phi") + v]]),
                    ram[at("v_rest") + v],
                    ram[at("v_opos") + v],
                )
            })
            .collect();
        let play = s.play();
        let cycles = self.machine.call(play, 0, 0, 0, start, limit)?;
        let s = self.song.as_ref()?;
        if self.tune.is_none() {
            return Some(cycles);
        }
        let tune = self.tune.unwrap_or(0) as usize;
        for (v, (row, on, address, rest, opos)) in before.into_iter().enumerate() {
            if !row {
            } else if !on {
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
        Some(cycles)
    }

    pub fn status(&self) -> Status {
        let effect = self.song.is_some() && self.machine.ram[self.label("fx_active")] != 0;
        let machine = self.player.as_ref().map_or(&self.machine, |p| &p.machine);
        Status {
            tune: self.tune,
            positions: self.positions.clone(),
            raster: Raster {
                last: self.cycles.back().copied().unwrap_or(0),
                average: if self.cycles.is_empty() { 0 } else { self.cycles.iter().sum::<u32>() / self.cycles.len() as u32 },
                peak: self.peak,
            },
            registers: if machine.second().is_some() {
                [&machine.registers[..cc_sid::REGISTERS], &machine.registers[cc_sid::SECOND as usize..][..cc_sid::REGISTERS]].concat()
            } else {
                machine.registers[..cc_sid::REGISTERS].to_vec()
            },
            envelopes: machine.envelopes(),
            effect,
            mute: self.machine.mute(),
            scope: self.scope.clone(),
            size: self.song.as_ref().map_or((0, 0), |s| (s.player, s.bytes.len() - s.player)),
            calls: self.calls,
            error: self.error.clone(),
        }
    }
}

// --- to a file ------------------------------------------------------------------------------------------------

/// Samples of the files the IDE writes.
pub const RATE: u32 = 44_100;

/// A tune of a song, until each voice comes back to where it was, or ends, then a second for the notes to fade.
/// At most `seconds`.
pub fn render_song(song: Compiled, model: song::Model, video: song::Video, tune: u8, seconds: u32) -> Result<Vec<i16>, String> {
    let voices = song.voices();
    let mut e = Engine::new(RATE);
    e.command(Command::Load { song: Box::new(song), model, video });
    e.command(Command::Play(tune));
    let frames = seconds * video_rate(video);
    let mut out = Vec::new();
    let mut seen: Vec<std::collections::HashSet<usize>> = vec![Default::default(); voices];
    let mut played = vec![false; voices];
    let mut done = vec![false; voices];
    let mut before = vec![None; voices];
    let mut tail = None;
    for f in 0..frames {
        e.frame(&mut out);
        let s = e.status();
        if let Some(error) = s.error {
            return Err(error);
        }
        for (v, p) in s.positions.iter().enumerate() {
            match p {
                Some(p) if Some(*p) != before[v] => {
                    played[v] = true;
                    if p.row == 0
                        && let Some(entry) = p.entry
                        && !seen[v].insert(entry)
                    {
                        done[v] = true;
                    }
                }
                None if played[v] => done[v] = true,
                _ => {}
            }
            before[v] = *p;
        }
        if tail.is_none() && played.iter().any(|p| *p) && (0..voices).all(|v| done[v] || !played[v]) {
            tail = Some(f + video_rate(video));
            // What comes back is the beginning again: it isn't played.
            out.truncate(out.len() - (RATE / video_rate(video)) as usize);
            e.command(Command::Stop);
        }
        if tail.is_some_and(|t| f >= t) {
            break;
        }
    }
    Ok(out)
}

/// A tune of a SID file (from 0) for `seconds`.
pub fn render_sid(file: SidFile, tune: u8, seconds: u32) -> Result<Vec<i16>, String> {
    let mut e = Engine::new(RATE);
    e.command(Command::LoadSid(Box::new(file)));
    e.command(Command::Play(tune));
    let length = (seconds * RATE) as usize;
    let mut out = Vec::with_capacity(length + RATE as usize / 50);
    while out.len() < length {
        e.frame(&mut out);
        if let Some(error) = &e.error {
            return Err(error.clone());
        }
    }
    out.truncate(length);
    Ok(out)
}

fn video_rate(video: song::Video) -> u32 {
    if video == song::Video::Ntsc { 60 } else { 50 }
}

/// Sound as a WAV file: 16 bits, one channel.
pub fn wav(samples: &[i16], rate: u32) -> Vec<u8> {
    let data = samples.len() as u32 * 2;
    let mut w = Vec::with_capacity(44 + data as usize);
    w.extend(b"RIFF");
    w.extend((36 + data).to_le_bytes());
    w.extend(b"WAVEfmt ");
    w.extend(16u32.to_le_bytes());
    w.extend(1u16.to_le_bytes());
    w.extend(1u16.to_le_bytes());
    w.extend(rate.to_le_bytes());
    w.extend((rate * 2).to_le_bytes());
    w.extend(2u16.to_le_bytes());
    w.extend(16u16.to_le_bytes());
    w.extend(b"data");
    w.extend(data.to_le_bytes());
    for s in samples {
        w.extend(s.to_le_bytes());
    }
    w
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
            Err(_) => Err(cc_lang::t!("the sound's thread ended")),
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
        let device = host.default_output_device().ok_or_else(|| cc_lang::t!("the PC has no device for sound"))?;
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
            f => return Err(cc_lang::t!("the device wants samples as {f}, which the IDE can't give yet")),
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
    fn a_second_sid_and_multispeed() {
        let mut song = Song::new();
        song.second_sid = Some(0xD420);
        let first = song.tunes[0].voices.clone();
        song.tunes[0].voices.extend(first);
        let mut e = Engine::new(RATE);
        e.command(Command::Load { song: Box::new(song.compile(None).unwrap()), model: song.model, video: song.video });
        e.command(Command::Play(0));
        let mut out = vec![];
        for _ in 0..20 {
            e.frame(&mut out);
        }
        let s = e.status();
        assert_eq!((s.registers.len(), s.positions.len(), s.envelopes.len(), s.calls), (50, 6, 6, 1));
        assert_eq!(s.registers[..25], s.registers[25..], "voices 4 to 6 play what 1 to 3 do");
        assert_eq!(s.positions[3], s.positions[0]);
        assert!(out.iter().any(|x| *x != 0));

        // Twice a frame, rows of 12 calls: after 20 frames as far as with tempo 6 once a frame.
        let mut fast = Song::new();
        (fast.speed, fast.tunes[0].tempo) = (2, 12);
        let place = |song: &Song| {
            let mut e = Engine::new(RATE);
            e.command(Command::Load { song: Box::new(song.compile(None).unwrap()), model: song.model, video: song.video });
            e.command(Command::Play(0));
            let mut out = vec![];
            for _ in 0..20 {
                e.frame(&mut out);
            }
            (e.status().positions[0], e.status().calls, out.len())
        };
        let ((a, calls, n), (b, _, m)) = (place(&fast), place(&Song::new()));
        assert_eq!((a, calls, n), (b, 2, m));
    }

    #[test]
    fn without_a_device() {
        let a = Audio::silent().unwrap();
        let song = Song::new();
        a.send(Command::Load { song: Box::new(song.compile(None).unwrap()), model: song.model, video: song.video });
        a.send(Command::Play(0));
        // The engine needs a moment to begin; what is shown waits for what is heard.
        while a.status().positions.first().copied().flatten().is_none() {
            std::thread::sleep(Duration::from_millis(5));
        }
        std::thread::sleep(Duration::from_millis(600));
        let row = a.status().positions[0].expect("voice 1 plays").row;
        assert!((4..=5).contains(&row), "row {row}");
    }

    #[test]
    fn to_a_file() {
        let song = Song::new();
        let samples = render_song(song.compile(None).unwrap(), song.model, song.video, 0, 600).unwrap();
        // The tune: voice 1 has 4 patterns of 16 rows of 6 frames, then it begins again; one second to fade.
        let seconds = samples.len() as f64 / RATE as f64;
        assert!((seconds - (64.0 * 6.0 / 50.0 + 1.0)).abs() < 0.05, "{seconds}");
        assert!(loudness(&samples[..RATE as usize]) > 500.0);
        let w = wav(&samples, RATE);
        assert_eq!(&w[..4], b"RIFF");
        assert_eq!(&w[8..16], b"WAVEfmt ");
        assert_eq!(u32::from_le_bytes(w[24..28].try_into().unwrap()), RATE);
        assert_eq!(w.len(), 44 + samples.len() * 2);
    }

    #[test]
    fn a_sid_file() {
        let song = Song::new();
        let file = SidFile::read(&song.psid().unwrap()).unwrap();
        let mut e = Engine::new(RATE);
        e.command(Command::LoadSid(Box::new(file.clone())));
        let mut out = vec![];
        e.frame(&mut out);
        assert_eq!(e.status().tune, None);
        e.command(Command::Play(0));
        for _ in 0..50 {
            out.clear();
            e.frame(&mut out);
        }
        let s = e.status();
        assert_eq!((s.tune, s.calls, s.error.as_deref()), (Some(0), 1, None));
        assert!(loudness(&out) > 500.0 && s.raster.peak > 300);
        e.command(Command::Mute(7));
        out.clear();
        for _ in 0..10 {
            e.frame(&mut out);
        }
        assert!(loudness(&out[out.len() / 2..]) < 100.0);
        assert_eq!(render_sid(file, 0, 2).unwrap().len(), 2 * RATE as usize);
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
        while a.status().positions.first().copied().flatten().is_none() {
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
