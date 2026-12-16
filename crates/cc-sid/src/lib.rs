//! The C64's sound chip through reSID, and a small machine for players: 64 KB of RAM, a 6502, and the SID at $D400.
//! A routine runs; what it writes to the SID is recorded with its cycle, and the sound follows these writes in their
//! time. `c64` adds what SID files need: interrupts, timers and banking. `analyse` tells a tune's techniques from what
//! it writes.

pub mod analyse;
pub mod c64;
pub mod file;

use cc_6502::cpu::{Bus, Cpu};
use resid::{ChipModel, SamplingMethod};
use serde::{Deserialize, Serialize};

/// Cycles per second of the processor.
pub const PAL_CLOCK: u32 = 985_248;
pub const NTSC_CLOCK: u32 = 1_022_727;
/// Cycles between two pictures: 312 lines of 63 cycles, and 263 of 65.
pub const PAL_FRAME: u32 = 312 * 63;
pub const NTSC_FRAME: u32 = 263 * 65;
/// Where the SID's registers begin, and how many a player writes.
pub const SID: u16 = 0xD400;
pub const REGISTERS: usize = 25;
/// A write's register from this on is one of the second SID's: [`Machine::set_second`].
pub const SECOND: u8 = 32;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Model {
    /// The first SID, in most C64s until 1987: its filter is warm and different in every chip.
    #[default]
    Mos6581,
    /// The newer one, in the C64C: cleaner, and its filter is the same in all.
    Mos8580,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Video {
    #[default]
    Pal,
    Ntsc,
}

impl Video {
    pub fn clock(self) -> u32 {
        match self {
            Video::Pal => PAL_CLOCK,
            Video::Ntsc => NTSC_CLOCK,
        }
    }
    pub fn frame(self) -> u32 {
        match self {
            Video::Pal => PAL_FRAME,
            Video::Ntsc => NTSC_FRAME,
        }
    }
}

/// A write to the SID: the cycle within the call that did it, the register (0 to 24, and 32 on for the second SID) and the
/// value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Write {
    pub cycle: u32,
    pub register: u8,
    pub value: u8,
}

/// The memory as the player sees it: the SID's writes are kept apart.
struct Memory<'a> {
    ram: &'a mut [u8; 65536],
    writes: &'a mut Vec<Write>,
    shadow: &'a mut [u8; 64],
    /// The second SID's address.
    second: Option<u16>,
}

impl Memory<'_> {
    /// The register of the SID at `address`, if one is there: the second SID's from [`SECOND`] on.
    fn register(&self, address: u16) -> Option<u8> {
        if self.second.is_some_and(|s| address & 0xFFE0 == s) {
            Some(SECOND + (address & 0x1F) as u8)
        } else if address & 0xFC00 == SID {
            Some((address & 0x1F) as u8)
        } else {
            None
        }
    }
}

impl Bus for Memory<'_> {
    fn read(&mut self, address: u16) -> u8 {
        if self.register(address).is_some() {
            // The SID's registers can't be read back, except the last four; the player doesn't need them.
            return 0;
        }
        self.ram[address as usize]
    }
    fn write(&mut self, address: u16, value: u8) {
        if let Some(register) = self.register(address) {
            self.shadow[register as usize] = value;
            // The time comes after the instruction: Machine::call.
            self.writes.push(Write { cycle: u32::MAX, register, value });
        } else {
            self.ram[address as usize] = value;
        }
    }
}

pub struct Machine {
    pub cpu: Cpu,
    pub ram: Box<[u8; 65536]>,
    /// What the last calls wrote, in order; `render` takes them.
    pub writes: Vec<Write>,
    /// The last value of each register: the second SID's from [`SECOND`] on.
    pub registers: [u8; 64],
    sid: resid::Sid,
    /// The second SID and its address.
    second: Option<(resid::Sid, u16)>,
    /// Voices that are silent, 1, 2, 4 and on for the second SID's.
    mute: u8,
    model: Model,
    video: Video,
    rate: u32,
}

impl Machine {
    /// `rate`: samples per second of the sound.
    pub fn new(model: Model, video: Video, rate: u32) -> Machine {
        let mut m = Machine {
            cpu: Cpu::default(),
            ram: Box::new([0; 65536]),
            writes: Vec::with_capacity(256),
            registers: [0; 64],
            sid: resid::Sid::new(ChipModel::Mos6581),
            second: None,
            mute: 0,
            model,
            video,
            rate,
        };
        m.set_chip(model, video);
        m
    }

    /// Another SID or another C64: the sound begins anew.
    pub fn set_chip(&mut self, model: Model, video: Video) {
        let chip = || {
            let mut sid = resid::Sid::new(match model {
                Model::Mos6581 => ChipModel::Mos6581,
                Model::Mos8580 => ChipModel::Mos8580,
            });
            sid.set_sampling_parameters(SamplingMethod::ResampleFast, video.clock(), self.rate);
            sid
        };
        self.sid = chip();
        if let Some((sid, _)) = &mut self.second {
            *sid = chip();
        }
        (self.model, self.video) = (model, video);
        for r in (0..REGISTERS as u8).chain(SECOND..SECOND + REGISTERS as u8) {
            self.send_to_chip(r, self.registers[r as usize]);
        }
    }

    /// A second SID at `address` ($D420 to $D7E0 or $DE00 to $DFE0), or none. Of the same model; it begins silent.
    pub fn set_second(&mut self, address: Option<u16>) {
        if self.second.as_ref().map(|s| s.1) == address {
            return;
        }
        self.registers[SECOND as usize..].fill(0);
        self.second = address.map(|a| (resid::Sid::new(ChipModel::Mos6581), a));
        self.set_chip(self.model, self.video);
    }

    pub fn second(&self) -> Option<u16> {
        self.second.as_ref().map(|s| s.1)
    }

    /// A register's value to the chip it belongs to, as it is heard.
    fn send_to_chip(&mut self, register: u8, value: u8) {
        let heard = self.heard(register, value);
        if register >= SECOND {
            if let Some((sid, _)) = &mut self.second {
                sid.write(register - SECOND, heard);
            }
        } else {
            self.sid.write(register, heard);
        }
    }

    /// Voices to silence: 1, 2 and 4 for voice 1, 2 and 3, 8, 16 and 32 for those of the second SID. The player goes
    /// on; only its control register is kept from the chip.
    pub fn set_mute(&mut self, voices: u8) {
        self.mute = voices & 63;
        for r in [4, 11, 18, SECOND + 4, SECOND + 11, SECOND + 18] {
            self.send_to_chip(r, self.registers[r as usize]);
        }
    }

    pub fn mute(&self) -> u8 {
        self.mute
    }

    fn heard(&self, register: u8, value: u8) -> u8 {
        let (r, first) = if register >= SECOND { (register - SECOND, 3) } else { (register, 0) };
        if r < 21 && r % 7 == 4 && self.mute & (1 << (first + r / 7)) != 0 { 0 } else { value }
    }

    /// How loud each voice's envelope is, 0 to 255: 3 voices, or 6 with a second SID.
    pub fn envelopes(&self) -> Vec<u8> {
        let mut e = self.sid.read_state().envelope_counter.to_vec();
        if let Some((sid, _)) = &self.second {
            e.extend(sid.read_state().envelope_counter);
        }
        e
    }

    pub fn model(&self) -> Model {
        self.model
    }
    pub fn video(&self) -> Video {
        self.video
    }

    /// Puts bytes into the memory.
    pub fn load(&mut self, address: u16, bytes: &[u8]) {
        let end = (address as usize + bytes.len()).min(65536);
        self.ram[address as usize..end].copy_from_slice(&bytes[..end - address as usize]);
    }

    /// Calls a routine as `JSR` does, at the cycle `at` of the time since the last `render`. Returns its cycles, or None
    /// if it didn't return within `limit` cycles. Its writes are in `writes`, each with its cycle.
    pub fn call(&mut self, address: u16, a: u8, x: u8, y: u8, at: u32, limit: u32) -> Option<u32> {
        let depth = self.cpu.s;
        let first = self.writes.len();
        (self.cpu.a, self.cpu.x, self.cpu.y) = (a, x, y);
        // JSR from nowhere: the RTS back to $0000 ends it.
        let second = self.second();
        let mut memory = Memory { ram: &mut self.ram, writes: &mut self.writes, shadow: &mut self.registers, second };
        memory.write(0x100 | self.cpu.s as u16, 0xFF);
        memory.write(0x100 | self.cpu.s.wrapping_sub(1) as u16, 0xFF);
        self.cpu.s = self.cpu.s.wrapping_sub(2);
        self.cpu.pc = address;
        let mut cycles = 6;
        while !(self.cpu.pc == 0 && self.cpu.s == depth) {
            if self.cpu.jammed || cycles > limit {
                self.cpu.s = depth;
                self.cpu.jammed = false;
                return None;
            }
            let before = memory.writes.len();
            cycles += self.cpu.step(&mut memory);
            for w in &mut memory.writes[before..] {
                w.cycle = at + cycles;
            }
        }
        for w in &mut self.writes[first..] {
            w.cycle = w.cycle.min(at + cycles);
        }
        Some(cycles)
    }

    /// The sound of the next `cycles`, with the writes in their time: their cycles count from the beginning of this
    /// time. Those after it stay for the next call. Samples go behind those in `out`.
    pub fn render(&mut self, cycles: u32, out: &mut Vec<i16>) {
        let mut buffer = [0i16; 1024];
        let mut done = 0;
        let writes = std::mem::take(&mut self.writes);
        let mut later = Vec::new();
        for w in writes {
            let at = w.cycle;
            if at > cycles {
                later.push(Write { cycle: at - cycles, ..w });
                continue;
            }
            self.run(at.saturating_sub(done), &mut buffer, out);
            done = done.max(at);
            self.send_to_chip(w.register, w.value);
        }
        self.run(cycles - done, &mut buffer, out);
        self.writes = later;
    }

    /// Both SIDs run in step: the same cycles give the same samples, mixed half and half.
    fn run(&mut self, mut delta: u32, buffer: &mut [i16], out: &mut Vec<i16>) {
        let mut other = [0i16; 1024];
        while delta > 0 {
            let (n, left) = self.sid.sample(delta, buffer, 1);
            match &mut self.second {
                None => out.extend_from_slice(&buffer[..n]),
                Some((sid, _)) => {
                    let (m, _) = sid.sample(delta, &mut other, 1);
                    out.extend(buffer[..n].iter().zip(&other[..m]).map(|(a, b)| ((*a as i32 + *b as i32) / 2) as i16));
                }
            }
            delta = left;
        }
    }

    /// Silence at once, as after switching on.
    pub fn quiet(&mut self) {
        self.sid.reset();
        if let Some((sid, _)) = &mut self.second {
            sid.reset();
        }
        self.registers = [0; 64];
        self.writes.clear();
    }
}

/// The frequency register of a note for a voice: `note` 0 is C-0, 48 is C-4, A-4 (57) is 440 Hz.
pub fn frequency(note: u8, video: Video) -> u16 {
    let hz = 440.0 * 2f64.powf((note as f64 - 57.0) / 12.0);
    (hz * 16_777_216.0 / video.clock() as f64).round().min(65535.0) as u16
}

#[cfg(test)]
mod tests {
    use super::*;

    /// LDA #v, STA $D4rr for each pair, RTS.
    fn program(writes: &[(u8, u8)]) -> Vec<u8> {
        let mut code: Vec<u8> = writes.iter().flat_map(|&(r, v)| [0xA9, v, 0x8D, r, 0xD4]).collect();
        code.push(0x60);
        code
    }

    /// Around the middle: the output has an offset also when it is silent.
    fn loudness(samples: &[i16]) -> f64 {
        let middle = samples.iter().map(|&s| s as f64).sum::<f64>() / samples.len() as f64;
        (samples.iter().map(|&s| (s as f64 - middle).powi(2)).sum::<f64>() / samples.len() as f64).sqrt()
    }

    #[test]
    fn voices_can_be_silent() {
        let mut m = Machine::new(Model::Mos8580, Video::Pal, 48_000);
        let f = frequency(57, Video::Pal);
        m.load(0x1000, &program(&[(0, f as u8), (1, (f >> 8) as u8), (5, 0x00), (6, 0xF0), (24, 0x0F), (4, 0x21)]));
        m.call(0x1000, 0, 0, 0, 0, 10_000).unwrap();
        m.set_mute(1);
        let mut out = Vec::new();
        for _ in 0..25 {
            m.render(PAL_FRAME, &mut out);
        }
        assert!(loudness(&out[12_000..]) < 50.0, "{}", loudness(&out[12_000..]));
        m.set_mute(0);
        assert_eq!(m.envelopes()[0], 0);
        out.clear();
        for _ in 0..25 {
            m.render(PAL_FRAME, &mut out);
        }
        assert!(loudness(&out[12_000..]) > 1000.0);
        assert_eq!(m.envelopes(), [255, 0, 0]);
    }

    #[test]
    fn a_tone_and_its_writes() {
        let mut m = Machine::new(Model::Mos8580, Video::Pal, 48_000);
        let f = frequency(57, Video::Pal);
        // Voice 1: A-4, attack 0, sustain 15, a triangle; volume 15.
        let code = program(&[(0, f as u8), (1, (f >> 8) as u8), (5, 0x00), (6, 0xF0), (24, 0x0F), (4, 0x11)]);
        m.load(0x1000, &code);
        let cycles = m.call(0x1000, 0, 0, 0, 0, 10_000).unwrap();
        assert_eq!(cycles, 6 + 6 * 6 + 6);
        assert_eq!(m.writes.len(), 6);
        assert_eq!(m.writes[0], Write { cycle: 6 + 6, register: 0, value: f as u8 });
        assert_eq!(m.registers[4], 0x11);
        let mut out = Vec::new();
        for _ in 0..50 {
            m.render(PAL_FRAME, &mut out);
        }
        // 50 PAL frames are 0.9975 seconds.
        let want = 50.0 * PAL_FRAME as f64 / PAL_CLOCK as f64 * 48_000.0;
        assert!((out.len() as f64 - want).abs() < 2.0, "{} instead of {want}", out.len());
        assert!(loudness(&out[24_000..]) > 1000.0, "it sounds");
        // 440 times a second up and down: count where it crosses its middle.
        let tail = &out[24_000..];
        let middle = tail.iter().map(|&s| s as f64).sum::<f64>() / tail.len() as f64;
        let crossings = tail.windows(2).filter(|w| (w[0] as f64) < middle && (w[1] as f64) >= middle).count();
        assert!((crossings as i32 - 220).abs() <= 3, "{crossings} times in half a second");
        // The gate off: after the release it is quiet.
        m.load(0x1000, &program(&[(4, 0x10)]));
        m.call(0x1000, 0, 0, 0, 0, 100).unwrap();
        let mut rest = Vec::new();
        for _ in 0..50 {
            m.render(PAL_FRAME, &mut rest);
        }
        assert!(loudness(&rest[40_000..]) < loudness(&out[24_000..]) / 20.0);
    }

    #[test]
    fn notes() {
        assert_eq!(frequency(57, Video::Pal), 7493);
        assert_eq!(frequency(57 + 12, Video::Pal), 14_985);
        assert!(frequency(57, Video::Ntsc) < frequency(57, Video::Pal));
    }

    #[test]
    fn routines_that_never_end() {
        let mut m = Machine::new(Model::Mos6581, Video::Pal, 44_100);
        m.load(0x1000, &[0x4C, 0x00, 0x10]);
        assert_eq!(m.call(0x1000, 0, 0, 0, 0, 1000), None);
        m.load(0x1000, &[0x60]);
        assert_eq!(m.call(0x1000, 0, 0, 0, 0, 1000), Some(12));
    }
}
