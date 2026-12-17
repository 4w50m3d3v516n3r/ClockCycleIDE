//! Enough of a C64 for SID files: banking with $01, the timers and interrupts of both CIAs, the VIC's raster line and
//! its interrupt, and the KERNAL's entry points for interrupts. The KERNAL itself is Commodore's and not here: its
//! other routines return at once, so a tune that needs them goes wrong, and BASIC is missing. Only the first SID
//! is heard.
//!
//! A PSID's play routine is called at its speed; an RSID, or a PSID without a play address, runs on its own and is
//! driven by its interrupts.

use crate::file::SidFile;
use crate::{Machine, Model, SID, Video, Write};
use cc_6502::cpu::{Bus, INTERRUPTS_OFF};

/// Cycles each line of the picture: PAL and NTSC.
fn line_cycles(video: Video) -> u32 {
    match video {
        Video::Pal => 63,
        Video::Ntsc => 65,
    }
}

/// The values of CIA 1's timer A after the KERNAL's start: 60 interrupts a second.
fn kernal_timer(video: Video) -> u16 {
    match video {
        Video::Pal => 0x4025,
        Video::Ntsc => 0x4295,
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Timer {
    latch: u16,
    counter: u16,
    running: bool,
    one_shot: bool,
}

impl Timer {
    /// `cycles` pass: how often it ran out.
    fn advance(&mut self, cycles: u32) -> u32 {
        if !self.running {
            return 0;
        }
        let counter = self.counter as u32;
        if cycles <= counter {
            self.counter = (counter - cycles) as u16;
            return 0;
        }
        let period = self.latch as u32 + 1;
        let after = cycles - counter - 1;
        if self.one_shot {
            self.running = false;
            self.counter = self.latch;
            return 1;
        }
        self.counter = (self.latch as u32 - after % period) as u16;
        1 + after / period
    }

    fn until(&self) -> Option<u32> {
        self.running.then_some(self.counter as u32 + 1)
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Cia {
    a: Timer,
    b: Timer,
    cra: u8,
    crb: u8,
    /// The interrupts it may give, and those that happened.
    mask: u8,
    data: u8,
}

impl Cia {
    fn advance(&mut self, cycles: u32) {
        if self.a.advance(cycles) > 0 {
            self.data |= 1;
        }
        if self.b.advance(cycles) > 0 {
            self.data |= 2;
        }
    }

    fn pending(&self) -> bool {
        self.data & self.mask & 0x1F != 0
    }

    fn until(&self) -> u32 {
        let mut n = u32::MAX;
        if self.mask & 1 != 0 {
            n = n.min(self.a.until().unwrap_or(u32::MAX));
        }
        if self.mask & 2 != 0 {
            n = n.min(self.b.until().unwrap_or(u32::MAX));
        }
        n
    }

    fn read(&mut self, register: u16) -> u8 {
        match register & 15 {
            0 | 1 => 0xFF, // no keys, no joystick
            4 => self.a.counter as u8,
            5 => (self.a.counter >> 8) as u8,
            6 => self.b.counter as u8,
            7 => (self.b.counter >> 8) as u8,
            13 => {
                let v = self.data | if self.pending() { 0x80 } else { 0 };
                self.data = 0;
                v
            }
            14 => self.cra,
            15 => self.crb,
            _ => 0,
        }
    }

    fn write(&mut self, register: u16, value: u8) {
        let set_latch = |t: &mut Timer, low: bool| {
            t.latch = if low { t.latch & 0xFF00 | value as u16 } else { t.latch & 0xFF | (value as u16) << 8 };
            if !low && !t.running {
                t.counter = t.latch;
            }
        };
        let control = |t: &mut Timer| {
            t.running = value & 1 != 0;
            t.one_shot = value & 8 != 0;
            if value & 0x10 != 0 {
                t.counter = t.latch;
            }
        };
        match register & 15 {
            4 => set_latch(&mut self.a, true),
            5 => set_latch(&mut self.a, false),
            6 => set_latch(&mut self.b, true),
            7 => set_latch(&mut self.b, false),
            13 => {
                if value & 0x80 != 0 {
                    self.mask |= value & 0x1F;
                } else {
                    self.mask &= !value;
                }
            }
            14 => {
                control(&mut self.a);
                self.cra = value & !0x10;
            }
            15 => {
                control(&mut self.b);
                self.crb = value & !0x10;
            }
            _ => {}
        }
    }
}

/// What isn't memory.
struct Io {
    video: Video,
    cia1: Cia,
    cia2: Cia,
    /// The VIC's registers as written, its interrupts and the line that gives one.
    vic: [u8; 64],
    vic_mask: u8,
    vic_flags: u8,
    compare: u16,
    /// The cycle within the frame.
    now: u32,
    nmi_before: bool,
}

impl Io {
    fn line(&self) -> u16 {
        (self.now / line_cycles(self.video)) as u16
    }

    fn advance(&mut self, cycles: u32) {
        let before = self.line();
        self.cia1.advance(cycles);
        self.cia2.advance(cycles);
        self.now += cycles;
        let frame = self.video.frame();
        let wrapped = self.now >= frame;
        self.now %= frame;
        let after = self.line();
        let crossed = if wrapped { self.compare > before || self.compare <= after } else { self.compare > before && self.compare <= after };
        if crossed {
            self.vic_flags |= 1;
        }
    }

    fn irq(&self) -> bool {
        self.cia1.pending() || self.vic_flags & self.vic_mask & 15 != 0
    }

    /// True once, when CIA 2's interrupt begins: NMI reacts to the edge.
    fn nmi(&mut self) -> bool {
        let now = self.cia2.pending();
        let edge = now && !self.nmi_before;
        self.nmi_before = now;
        edge
    }

    /// Cycles until something may happen.
    fn until(&self) -> u32 {
        let mut n = self.cia1.until().min(self.cia2.until());
        if self.vic_mask & 1 != 0 {
            n = n.min(line_cycles(self.video));
        }
        n.max(1)
    }

    fn read(&mut self, address: u16) -> u8 {
        match address & 0xFF00 {
            0xD000..=0xD300 => {
                let r = address & 0x3F;
                match r {
                    0x11 => self.vic[0x11] & 0x7F | ((self.line() >> 1) & 0x80) as u8,
                    0x12 => self.line() as u8,
                    0x19 => self.vic_flags | 0x70 | if self.vic_flags & self.vic_mask & 15 != 0 { 0x80 } else { 0 },
                    0x1A => self.vic_mask | 0xF0,
                    _ => self.vic[r as usize],
                }
            }
            0xDC00 => self.cia1.read(address),
            0xDD00 => self.cia2.read(address),
            _ => 0,
        }
    }

    fn write(&mut self, address: u16, value: u8) {
        match address & 0xFF00 {
            0xD000..=0xD300 => {
                let r = (address & 0x3F) as usize;
                self.vic[r] = value;
                match r {
                    0x11 => self.compare = self.compare & 0xFF | ((value as u16 & 0x80) << 1),
                    0x12 => self.compare = self.compare & 0x100 | value as u16,
                    0x19 => self.vic_flags &= !value,
                    0x1A => self.vic_mask = value & 15,
                    _ => {}
                }
            }
            0xDC00 => self.cia1.write(address, value),
            0xDD00 => self.cia2.write(address, value),
            _ => {}
        }
    }
}

/// Our own KERNAL: only what interrupts need, and RTS everywhere else.
fn kernal() -> Box<[u8; 8192]> {
    let mut rom = Box::new([0x60u8; 8192]);
    let mut put = |address: u16, bytes: &[u8]| {
        let at = (address - 0xE000) as usize;
        rom[at..at + bytes.len()].copy_from_slice(bytes);
    };
    // IRQ and BRK: save A, X and Y, then through $0314 or $0316.
    put(0xFF48, &[0x48, 0x8A, 0x48, 0x98, 0x48, 0xBA, 0xBD, 0x04, 0x01, 0x29, 0x10, 0xF0, 0x03, 0x6C, 0x16, 0x03, 0x6C, 0x14, 0x03]);
    // The end of the KERNAL's interrupt: acknowledge CIA 1, then Y, X and A back.
    put(0xEA31, &[0xAD, 0x0D, 0xDC, 0x4C, 0x81, 0xEA]);
    put(0xEA7E, &[0xAD, 0x0D, 0xDC]);
    put(0xEA81, &[0x68, 0xA8, 0x68, 0xAA, 0x68, 0x40]);
    // NMI: through $0318; its end.
    put(0xFE43, &[0x78, 0x6C, 0x18, 0x03]);
    put(0xFE47, &[0x40]);
    put(0xFEBC, &[0x68, 0xA8, 0x68, 0xAA, 0x68, 0x40]);
    put(0xFFFA, &[0x43, 0xFE, 0xE2, 0xFC, 0x48, 0xFF]);
    rom
}

/// The memory as the C64 shows it, through $01.
struct Board<'a> {
    ram: &'a mut [u8; 65536],
    rom: &'a [u8; 8192],
    io: &'a mut Io,
    writes: &'a mut Vec<Write>,
    shadow: &'a mut [u8; 64],
}

impl Board<'_> {
    fn port(&self) -> u8 {
        self.ram[1] | !self.ram[0]
    }
    fn io_visible(&self) -> bool {
        let p = self.port();
        p & 4 != 0 && p & 3 != 0
    }
}

impl Bus for Board<'_> {
    fn read(&mut self, address: u16) -> u8 {
        match address {
            0xD000..=0xDFFF if self.io_visible() => {
                if address & 0xFC00 == SID || address >= 0xDE00 {
                    0
                } else if !(0xD800..0xDC00).contains(&address) {
                    self.io.read(address)
                } else {
                    self.ram[address as usize] | 0xF0
                }
            }
            0xE000..=0xFFFF if self.port() & 2 != 0 => self.rom[(address - 0xE000) as usize],
            _ => self.ram[address as usize],
        }
    }

    fn write(&mut self, address: u16, value: u8) {
        if (0xD000..=0xDFFF).contains(&address) && self.io_visible() {
            if address & 0xFC00 == SID {
                let register = (address & 0x1F) as u8;
                self.shadow[register as usize] = value;
                self.writes.push(Write { cycle: u32::MAX, register, value });
            } else if (0xD800..0xDC00).contains(&address) {
                self.ram[address as usize] = value;
            } else {
                self.io.write(address, value);
            }
        } else {
            self.ram[address as usize] = value;
        }
    }
}

/// What a frame took.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Frame {
    /// Cycles of the tune's code, not of waiting.
    pub cycles: u32,
    /// How often play was called, or an interrupt came.
    pub calls: u32,
}

/// A SID file that plays.
pub struct Player {
    pub machine: Machine,
    io: Io,
    rom: Box<[u8; 8192]>,
    /// A PSID's play routine: where, every how many cycles, when next (from the frame's start), and $01 for it.
    play: Option<(u16, u32, u32, u8)>,
    /// The stack when nothing runs.
    depth: u8,
    pub song: u16,
    /// The tune stopped the processor, or init didn't return.
    pub broken: Option<String>,
    /// Cycles of the last frame's last instruction that belong to this one.
    carry: u32,
}

/// $01 for a PSID's routine at `address`, so that it is visible.
fn bank(address: u16) -> u8 {
    match address {
        0xA000..=0xCFFF => 0x36,
        0xD000..=0xDFFF => 0x34,
        0xE000..=0xFFFF => 0x35,
        _ => 0x37,
    }
}

impl Player {
    /// Loads the tune and calls its init for `song` (from 1).
    pub fn new(file: &SidFile, song: u16, model: Model, video: Video, rate: u32) -> Result<Player, String> {
        if file.mus() {
            return Err(cc_lang::t!("this SID file is for Compute!'s Sidplayer, which isn't here"));
        }
        if file.basic() {
            return Err(cc_lang::t!("this tune needs C64 BASIC, which isn't here"));
        }
        let song = song.clamp(1, file.songs);
        let mut machine = Machine::new(model, video, rate);
        machine.load(file.load, &file.data);
        let ram = &mut machine.ram;
        ram[0] = 0x2F;
        ram[1] = 0x37;
        // The KERNAL's vectors.
        ram[0x314..0x31A].copy_from_slice(&[0x31, 0xEA, 0x81, 0xEA, 0x47, 0xFE]);
        let mut io =
            Io { video, cia1: Cia::default(), cia2: Cia::default(), vic: [0; 64], vic_mask: 0, vic_flags: 0, compare: 0x137, now: 0, nmi_before: false };
        let interrupts = file.rsid || file.play == 0;
        if interrupts || file.timer(song) {
            // As after the KERNAL's start: CIA 1 gives 60 interrupts a second.
            io.cia1.write(0xDC04, kernal_timer(video) as u8);
            io.cia1.write(0xDC05, (kernal_timer(video) >> 8) as u8);
            io.cia1.write(0xDC0D, 0x81);
            io.cia1.write(0xDC0E, 0x11);
        }
        let mut p = Player { machine, io, rom: kernal(), play: None, depth: 0, song, broken: None, carry: 0 };
        p.machine.cpu.p |= INTERRUPTS_OFF;
        if !file.rsid {
            p.machine.ram[1] = bank(file.init);
        }
        p.depth = p.machine.cpu.s;
        p.enter(file.init, (song - 1) as u8);
        if !interrupts {
            // A PSID's init must return.
            let mut cycles = 0u32;
            while !p.idle() {
                let c = p.step(0);
                cycles += c;
                if c == 0 || cycles > 50 * video.frame() {
                    return Err(cc_lang::t!("the tune's init doesn't return"));
                }
            }
            p.machine.writes.iter_mut().for_each(|w| w.cycle = 0);
            let period = if file.timer(song) {
                let t = p.io.cia1.a.latch;
                if t == 0 { kernal_timer(video) as u32 + 1 } else { t as u32 + 1 }
            } else {
                video.frame()
            };
            // A PSID's play is called by the player, not by an interrupt.
            p.io.cia1.mask = 0;
            p.play = Some((file.play, period, 0, bank(file.play)));
        }
        p.io.now = 0;
        Ok(p)
    }

    /// Nothing runs: the processor waits for the next call or interrupt.
    fn idle(&self) -> bool {
        self.machine.cpu.pc == 0 && self.machine.cpu.s == self.depth
    }

    /// As JSR from nowhere: RTS goes back to idle.
    fn enter(&mut self, address: u16, a: u8) {
        let cpu = &mut self.machine.cpu;
        cpu.a = a;
        cpu.x = 0;
        cpu.y = 0;
        let s = cpu.s;
        self.machine.ram[0x100 | s as usize] = 0xFF;
        self.machine.ram[0x100 | s.wrapping_sub(1) as usize] = 0xFF;
        let cpu = &mut self.machine.cpu;
        cpu.s = s.wrapping_sub(2);
        cpu.pc = address;
    }

    /// One instruction at cycle `t` of the frame; its cycles, the writes stamped with the cycle after it.
    fn step(&mut self, t: u32) -> u32 {
        let m = &mut self.machine;
        let before = m.writes.len();
        let mut board = Board { ram: &mut m.ram, rom: &self.rom, io: &mut self.io, writes: &mut m.writes, shadow: &mut m.registers };
        let cycles = m.cpu.step(&mut board);
        let at = t + cycles;
        for w in &mut m.writes[before..] {
            w.cycle = at;
        }
        self.io.advance(cycles);
        cycles
    }

    fn interrupt(&mut self) -> bool {
        let m = &mut self.machine;
        let mut board = Board { ram: &mut m.ram, rom: &self.rom, io: &mut self.io, writes: &mut m.writes, shadow: &mut m.registers };
        if board.io.nmi() {
            m.cpu.nmi(&mut board);
            self.io.advance(7);
            return true;
        }
        if board.io.irq() && m.cpu.irq(&mut board) {
            self.io.advance(7);
            return true;
        }
        false
    }

    /// One picture's time of the tune, its sound behind `out`.
    pub fn frame(&mut self, out: &mut Vec<i16>) -> Frame {
        let length = self.io.video.frame();
        let mut done = Frame::default();
        let mut t = self.carry;
        let interrupts = self.play.is_none();
        while t < length && self.broken.is_none() {
            if let Some((play, period, next, port)) = self.play
                && t >= next
                && self.idle()
            {
                self.machine.ram[1] = port;
                self.enter(play, 0);
                self.play = Some((play, period, next + period, port));
                done.calls += 1;
            }
            if self.idle() {
                if interrupts {
                    self.machine.cpu.p &= !INTERRUPTS_OFF;
                    if self.interrupt() {
                        done.calls += 1;
                        t += 7;
                        continue;
                    }
                }
                let mut wait = (length - t).min(self.io.until());
                if let Some((_, _, next, _)) = self.play {
                    wait = wait.min(next.saturating_sub(t).max(1));
                }
                self.io.advance(wait);
                t += wait;
                continue;
            }
            if self.interrupt() {
                done.calls += 1;
                t += 7;
            }
            let c = self.step(t);
            if c == 0 {
                self.broken = Some(cc_lang::t!("the tune stopped the processor at ${:04X}", self.machine.cpu.pc));
                break;
            }
            t += c;
            done.cycles += c;
        }
        if let Some((play, period, next, port)) = self.play {
            self.play = Some((play, period, next.saturating_sub(length), port));
        }
        self.carry = t.saturating_sub(length);
        self.machine.render(length, out);
        done
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cc_6502::asm::assemble;

    fn file(code: &str, load: u16, init: u16, play: u16, rsid: bool, speed: u32) -> SidFile {
        let a = assemble(code, load, &[]).unwrap();
        SidFile {
            rsid,
            version: 2,
            load,
            init,
            play,
            songs: 2,
            start: 1,
            speed,
            name: String::new(),
            author: String::new(),
            released: String::new(),
            flags: 0,
            start_page: 0,
            pages: 0,
            second_sid: 0,
            third_sid: 0,
            data: a.bytes,
        }
    }

    /// Writes to $D400 in each of `frames`.
    fn writes(p: &mut Player, frames: usize) -> Vec<usize> {
        let mut out = vec![];
        (0..frames)
            .map(|_| {
                p.frame(&mut out);
                p.machine.registers[0] as usize
            })
            .collect()
    }

    #[test]
    fn psid_play_each_frame() {
        // init stores the song; play counts up in $D400.
        let f = file("init: sta $c000\n rts\nplay: inc $c001\n lda $c001\n sta $d400\n rts", 0x1000, 0x1000, 0x1004, false, 0);
        let mut p = Player::new(&f, 2, Model::Mos6581, Video::Pal, 44100).unwrap();
        assert_eq!(p.machine.ram[0xC000], 1);
        assert_eq!(writes(&mut p, 4), [1, 2, 3, 4]);
    }

    #[test]
    fn psid_with_its_own_timer() {
        // init sets CIA 1's timer to a quarter of a picture: play is called 4 times each frame.
        let quarter = PAL_QUARTER - 1;
        let code = format!("init: lda #<{quarter}\n sta $dc04\n lda #>{quarter}\n sta $dc05\n rts\nplay: inc $c001\n lda $c001\n sta $d400\n rts");
        let f = file(&code, 0x1000, 0x1000, 0x100B, false, 0b1);
        let mut p = Player::new(&f, 1, Model::Mos6581, Video::Pal, 44100).unwrap();
        let w = writes(&mut p, 3);
        assert_eq!(w, [4, 8, 12]);
    }
    const PAL_QUARTER: u32 = 312 * 63 / 4;

    #[test]
    fn rsid_by_interrupts() {
        // init points $0314 at its routine, CIA 1 at twice a frame, and waits for ever.
        let half = 312 * 63 / 2 - 1;
        let code = format!(
            "init: sei\n lda #<irq\n sta $0314\n lda #>irq\n sta $0315\n lda #<{half}\n sta $dc04\n lda #>{half}\n sta $dc05\n lda #$11\n sta $dc0e\n cli\nwait: jmp wait\nirq: inc $c001\n lda $c001\n sta $d400\n jmp $ea31"
        );
        let f = file(&code, 0x0900, 0x0900, 0, true, 0);
        let mut p = Player::new(&f, 1, Model::Mos6581, Video::Pal, 44100).unwrap();
        let w = writes(&mut p, 4);
        assert!(w.windows(2).all(|x| x[1] - x[0] == 2), "{w:?}");
        assert!(p.broken.is_none());
    }

    #[test]
    fn raster_interrupt_under_the_kernal() {
        // The KERNAL switched off ($01 = $35): the vector at $FFFE, an interrupt of the VIC at line $80.
        let code = "init: sei\n lda #$35\n sta $01\n lda #<irq\n sta $fffe\n lda #>irq\n sta $ffff\n lda #$7f\n sta $dc0d\n lda #$80\n sta $d012\n lda $d011\n and #$7f\n sta $d011\n lda #1\n sta $d01a\n cli\n rts\nirq: pha\n inc $c001\n lda $c001\n sta $d400\n lda #1\n sta $d019\n pla\n rti";
        let f = file(code, 0x0900, 0x0900, 0, false, 0);
        let mut p = Player::new(&f, 1, Model::Mos6581, Video::Pal, 44100).unwrap();
        assert_eq!(writes(&mut p, 3), [1, 2, 3]);
    }

    #[test]
    fn init_that_never_returns() {
        let f = file("init: jmp init\nplay: rts", 0x1000, 0x1000, 0x1003, false, 0);
        assert!(Player::new(&f, 1, Model::Mos6581, Video::Pal, 44100).err().unwrap().contains("doesn't return"));
    }

    #[test]
    fn timers() {
        let mut t = Timer { latch: 9, counter: 3, running: true, one_shot: false };
        assert_eq!(t.advance(3), 0);
        assert_eq!(t.counter, 0);
        assert_eq!(t.advance(1), 1);
        assert_eq!(t.counter, 9);
        assert_eq!(t.advance(25), 2);
        assert_eq!(t.counter, 4);
    }
}
