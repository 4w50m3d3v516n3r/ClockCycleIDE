//! The processor itself: it runs machine code, instruction by instruction, and counts the cycles. Exact in the
//! cycles of each instruction, not in what happens within one; enough for a music player and the tests of the
//! IDE, not for a whole C64.

use crate::{Mode, NAMES, mode};

/// What the processor sees: 64 KB, and whatever the addresses mean.
pub trait Bus {
    fn read(&mut self, address: u16) -> u8;
    fn write(&mut self, address: u16, value: u8);
}

/// 64 KB of RAM and nothing else.
impl Bus for [u8; 65536] {
    fn read(&mut self, address: u16) -> u8 {
        self[address as usize]
    }
    fn write(&mut self, address: u16, value: u8) {
        self[address as usize] = value;
    }
}

pub const CARRY: u8 = 0x01;
pub const ZERO: u8 = 0x02;
pub const INTERRUPTS_OFF: u8 = 0x04;
pub const DECIMAL: u8 = 0x08;
pub const BREAK: u8 = 0x10;
pub const UNUSED: u8 = 0x20;
pub const OVERFLOW: u8 = 0x40;
pub const NEGATIVE: u8 = 0x80;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cpu {
    pub a: u8,
    pub x: u8,
    pub y: u8,
    /// The stack is at $0100 + s.
    pub s: u8,
    pub p: u8,
    pub pc: u16,
    /// Since the beginning.
    pub cycles: u64,
    /// A `jam` instruction stopped it; only a reset helps.
    pub jammed: bool,
}

impl Default for Cpu {
    fn default() -> Self {
        Cpu { a: 0, x: 0, y: 0, s: 0xFD, p: UNUSED | INTERRUPTS_OFF, pc: 0, cycles: 0, jammed: false }
    }
}

/// Cycles of each instruction, without crossing pages and taken branches.
pub(crate) const CYCLES: [u8; 256] = [
    7, 6, 0, 8, 3, 3, 5, 5, 3, 2, 2, 2, 4, 4, 6, 6, //
    2, 5, 0, 8, 4, 4, 6, 6, 2, 4, 2, 7, 4, 4, 7, 7, //
    6, 6, 0, 8, 3, 3, 5, 5, 4, 2, 2, 2, 4, 4, 6, 6, //
    2, 5, 0, 8, 4, 4, 6, 6, 2, 4, 2, 7, 4, 4, 7, 7, //
    6, 6, 0, 8, 3, 3, 5, 5, 3, 2, 2, 2, 3, 4, 6, 6, //
    2, 5, 0, 8, 4, 4, 6, 6, 2, 4, 2, 7, 4, 4, 7, 7, //
    6, 6, 0, 8, 3, 3, 5, 5, 4, 2, 2, 2, 5, 4, 6, 6, //
    2, 5, 0, 8, 4, 4, 6, 6, 2, 4, 2, 7, 4, 4, 7, 7, //
    2, 6, 2, 6, 3, 3, 3, 3, 2, 2, 2, 2, 4, 4, 4, 4, //
    2, 6, 0, 6, 4, 4, 4, 4, 2, 5, 2, 5, 5, 5, 5, 5, //
    2, 6, 2, 6, 3, 3, 3, 3, 2, 2, 2, 2, 4, 4, 4, 4, //
    2, 5, 0, 5, 4, 4, 4, 4, 2, 4, 2, 4, 4, 4, 4, 4, //
    2, 6, 2, 8, 3, 3, 5, 5, 2, 2, 2, 2, 4, 4, 6, 6, //
    2, 5, 0, 8, 4, 4, 6, 6, 2, 4, 2, 7, 4, 4, 7, 7, //
    2, 6, 2, 8, 3, 3, 5, 5, 2, 2, 2, 2, 4, 4, 6, 6, //
    2, 5, 0, 8, 4, 4, 6, 6, 2, 4, 2, 7, 4, 4, 7, 7, //
];

fn name(op: u8) -> &'static str {
    let op = op as usize;
    &NAMES[op >> 4][(op & 15) * 4..][..3]
}

/// Instructions that only read their operand: they take a cycle more when an index crosses a page.
pub(crate) fn reads_only(n: &str) -> bool {
    matches!(n, "LDA" | "LDX" | "LDY" | "EOR" | "AND" | "ORA" | "ADC" | "SBC" | "CMP" | "lax" | "las" | "nop")
}

impl Cpu {
    /// As after switching on: the address from $FFFC.
    pub fn reset(&mut self, bus: &mut impl Bus) {
        *self = Cpu { cycles: self.cycles + 7, ..Cpu::default() };
        self.pc = u16::from_le_bytes([bus.read(0xFFFC), bus.read(0xFFFD)]);
    }

    fn flag(&mut self, f: u8, on: bool) {
        if on { self.p |= f } else { self.p &= !f }
    }

    fn nz(&mut self, v: u8) -> u8 {
        self.flag(ZERO, v == 0);
        self.flag(NEGATIVE, v & 0x80 != 0);
        v
    }

    fn push(&mut self, bus: &mut impl Bus, v: u8) {
        bus.write(0x100 | self.s as u16, v);
        self.s = self.s.wrapping_sub(1);
    }

    fn pull(&mut self, bus: &mut impl Bus) -> u8 {
        self.s = self.s.wrapping_add(1);
        bus.read(0x100 | self.s as u16)
    }

    fn fetch(&mut self, bus: &mut impl Bus) -> u8 {
        let v = bus.read(self.pc);
        self.pc = self.pc.wrapping_add(1);
        v
    }

    fn word(&mut self, bus: &mut impl Bus) -> u16 {
        let lo = self.fetch(bus);
        u16::from_le_bytes([lo, self.fetch(bus)])
    }

    /// The operand's address, and whether an index crossed a page.
    fn address(&mut self, bus: &mut impl Bus, m: Mode) -> (u16, bool) {
        let indexed = |base: u16, i: u8| {
            let a = base.wrapping_add(i as u16);
            (a, a & 0xFF00 != base & 0xFF00)
        };
        match m {
            Mode::ZeroPage => (self.fetch(bus) as u16, false),
            Mode::ZeroPageX => (self.fetch(bus).wrapping_add(self.x) as u16, false),
            Mode::ZeroPageY => (self.fetch(bus).wrapping_add(self.y) as u16, false),
            Mode::Absolute => (self.word(bus), false),
            Mode::AbsoluteX => {
                let b = self.word(bus);
                indexed(b, self.x)
            }
            Mode::AbsoluteY => {
                let b = self.word(bus);
                indexed(b, self.y)
            }
            Mode::IndirectX => {
                let z = self.fetch(bus).wrapping_add(self.x);
                (u16::from_le_bytes([bus.read(z as u16), bus.read(z.wrapping_add(1) as u16)]), false)
            }
            Mode::IndirectY => {
                let z = self.fetch(bus);
                let b = u16::from_le_bytes([bus.read(z as u16), bus.read(z.wrapping_add(1) as u16)]);
                indexed(b, self.y)
            }
            Mode::Indirect => {
                // The 6502 doesn't carry into the high byte: JMP ($10FF) reads $10FF and $1000.
                let a = self.word(bus);
                let hi = (a & 0xFF00) | (a.wrapping_add(1) & 0xFF);
                (u16::from_le_bytes([bus.read(a), bus.read(hi)]), false)
            }
            Mode::Immediate | Mode::Relative => {
                let a = self.pc;
                self.pc = self.pc.wrapping_add(1);
                (a, false)
            }
            Mode::Implied | Mode::Accumulator => (0, false),
        }
    }

    fn adc(&mut self, v: u8) {
        let c = (self.p & CARRY) as u16;
        if self.p & DECIMAL != 0 {
            // As the NMOS 6502 does it, also the flags of invalid numbers.
            let a = self.a as u16;
            let mut lo = (a & 0x0F) + (v as u16 & 0x0F) + c;
            if lo > 9 {
                lo += 6;
            }
            let mut sum = (a & 0xF0) + (v as u16 & 0xF0) + if lo > 0x0F { 0x10 } else { 0 } + (lo & 0x0F);
            self.flag(ZERO, (a + v as u16 + c) & 0xFF == 0);
            self.flag(NEGATIVE, sum & 0x80 != 0);
            self.flag(OVERFLOW, (a ^ sum) & (v as u16 ^ sum) & 0x80 != 0);
            if sum & 0x1F0 > 0x90 {
                sum += 0x60;
            }
            self.flag(CARRY, sum > 0xFF);
            self.a = sum as u8;
        } else {
            let sum = self.a as u16 + v as u16 + c;
            self.flag(OVERFLOW, (self.a as u16 ^ sum) & (v as u16 ^ sum) & 0x80 != 0);
            self.flag(CARRY, sum > 0xFF);
            self.a = self.nz(sum as u8);
        }
    }

    fn sbc(&mut self, v: u8) {
        if self.p & DECIMAL != 0 {
            let (a, borrow) = (self.a as i16, 1 - (self.p & CARRY) as i16);
            let binary = a - v as i16 - borrow;
            let mut lo = (a & 0x0F) - (v as i16 & 0x0F) - borrow;
            let mut hi = (a >> 4) - (v as i16 >> 4);
            if lo < 0 {
                lo -= 6;
                hi -= 1;
            }
            if hi < 0 {
                hi -= 6;
            }
            self.flag(CARRY, binary >= 0);
            self.flag(OVERFLOW, (a ^ binary) & (a ^ v as i16) & 0x80 != 0);
            self.nz(binary as u8);
            self.a = ((hi << 4) | (lo & 0x0F)) as u8;
        } else {
            self.adc(!v);
        }
    }

    fn compare(&mut self, r: u8, v: u8) {
        self.flag(CARRY, r >= v);
        self.nz(r.wrapping_sub(v));
    }

    fn asl(&mut self, v: u8) -> u8 {
        self.flag(CARRY, v & 0x80 != 0);
        self.nz(v << 1)
    }
    fn lsr(&mut self, v: u8) -> u8 {
        self.flag(CARRY, v & 1 != 0);
        self.nz(v >> 1)
    }
    fn rol(&mut self, v: u8) -> u8 {
        let c = self.p & CARRY;
        self.flag(CARRY, v & 0x80 != 0);
        self.nz(v << 1 | c)
    }
    fn ror(&mut self, v: u8) -> u8 {
        let c = self.p & CARRY;
        self.flag(CARRY, v & 1 != 0);
        self.nz(v >> 1 | c << 7)
    }

    /// An interrupt: the processor saves where it was and goes to the address in `vector`.
    fn interrupt(&mut self, bus: &mut impl Bus, vector: u16, brk: bool) {
        let pc = self.pc;
        self.push(bus, (pc >> 8) as u8);
        self.push(bus, pc as u8);
        let p = self.p | UNUSED | if brk { BREAK } else { 0 };
        self.push(bus, p & if brk { 0xFF } else { !BREAK });
        self.p |= INTERRUPTS_OFF;
        self.pc = u16::from_le_bytes([bus.read(vector), bus.read(vector + 1)]);
        self.cycles += 7;
    }

    /// An IRQ, if the processor allows them now. True if it was taken.
    pub fn irq(&mut self, bus: &mut impl Bus) -> bool {
        if self.p & INTERRUPTS_OFF != 0 || self.jammed {
            return false;
        }
        self.interrupt(bus, 0xFFFE, false);
        true
    }

    pub fn nmi(&mut self, bus: &mut impl Bus) {
        if !self.jammed {
            self.interrupt(bus, 0xFFFA, false);
        }
    }

    /// One instruction. Returns its cycles; 0 if the processor is jammed.
    pub fn step(&mut self, bus: &mut impl Bus) -> u32 {
        if self.jammed {
            return 0;
        }
        let start = self.cycles;
        let op = self.fetch(bus);
        let n = name(op);
        let m = mode(op);
        let mut cycles = CYCLES[op as usize] as u32;
        let (at, crossed) = self.address(bus, m);
        if crossed && reads_only(n) && matches!(m, Mode::AbsoluteX | Mode::AbsoluteY | Mode::IndirectY) {
            cycles += 1;
        }
        let load = |cpu: &mut Cpu, bus: &mut dyn FnMut(u16) -> u8| if m == Mode::Accumulator { cpu.a } else { bus(at) };
        macro_rules! read {
            () => {
                load(self, &mut |a| bus.read(a))
            };
        }
        // Read, change, write back; for A or memory.
        macro_rules! modify {
            ($f:expr) => {{
                if m == Mode::Accumulator {
                    let v = self.a;
                    self.a = $f(self, v);
                    self.a
                } else {
                    let v = bus.read(at);
                    bus.write(at, v);
                    let r = $f(self, v);
                    bus.write(at, r);
                    r
                }
            }};
        }
        let branch = |cpu: &mut Cpu, bus: &mut dyn FnMut(u16) -> u8, taken: bool| -> u32 {
            let offset = bus(at) as i8;
            if !taken {
                return 0;
            }
            let to = cpu.pc.wrapping_add(offset as u16);
            let extra = if to & 0xFF00 != cpu.pc & 0xFF00 { 2 } else { 1 };
            cpu.pc = to;
            extra
        };
        macro_rules! branch {
            ($cond:expr) => {{
                let taken = $cond;
                cycles += branch(self, &mut |a| bus.read(a), taken);
            }};
        }
        match n {
            "LDA" => {
                let v = read!();
                self.a = self.nz(v)
            }
            "LDX" => {
                let v = read!();
                self.x = self.nz(v)
            }
            "LDY" => {
                let v = read!();
                self.y = self.nz(v)
            }
            "STA" => bus.write(at, self.a),
            "STX" => bus.write(at, self.x),
            "STY" => bus.write(at, self.y),
            "ADC" => {
                let v = read!();
                self.adc(v)
            }
            "SBC" | "sbc" => {
                let v = read!();
                self.sbc(v)
            }
            "AND" => {
                let v = read!();
                self.a = self.nz(self.a & v)
            }
            "ORA" => {
                let v = read!();
                self.a = self.nz(self.a | v)
            }
            "EOR" => {
                let v = read!();
                self.a = self.nz(self.a ^ v)
            }
            "CMP" => {
                let v = read!();
                self.compare(self.a, v)
            }
            "CPX" => {
                let v = read!();
                self.compare(self.x, v)
            }
            "CPY" => {
                let v = read!();
                self.compare(self.y, v)
            }
            "BIT" => {
                let v = read!();
                self.flag(ZERO, self.a & v == 0);
                self.p = (self.p & 0x3F) | (v & 0xC0);
            }
            "ASL" => {
                modify!(Cpu::asl);
            }
            "LSR" => {
                modify!(Cpu::lsr);
            }
            "ROL" => {
                modify!(Cpu::rol);
            }
            "ROR" => {
                modify!(Cpu::ror);
            }
            "INC" => {
                modify!(|c: &mut Cpu, v: u8| c.nz(v.wrapping_add(1)));
            }
            "DEC" => {
                modify!(|c: &mut Cpu, v: u8| c.nz(v.wrapping_sub(1)));
            }
            "INX" => self.x = self.nz(self.x.wrapping_add(1)),
            "INY" => self.y = self.nz(self.y.wrapping_add(1)),
            "DEX" => self.x = self.nz(self.x.wrapping_sub(1)),
            "DEY" => self.y = self.nz(self.y.wrapping_sub(1)),
            "TAX" => self.x = self.nz(self.a),
            "TAY" => self.y = self.nz(self.a),
            "TXA" => self.a = self.nz(self.x),
            "TYA" => self.a = self.nz(self.y),
            "TSX" => self.x = self.nz(self.s),
            "TXS" => self.s = self.x,
            "PHA" => self.push(bus, self.a),
            "PHP" => self.push(bus, self.p | BREAK | UNUSED),
            "PLA" => {
                let v = self.pull(bus);
                self.a = self.nz(v)
            }
            "PLP" => self.p = (self.pull(bus) & !BREAK) | UNUSED,
            "CLC" => self.flag(CARRY, false),
            "SEC" => self.flag(CARRY, true),
            "CLI" => self.flag(INTERRUPTS_OFF, false),
            "SEI" => self.flag(INTERRUPTS_OFF, true),
            "CLD" => self.flag(DECIMAL, false),
            "SED" => self.flag(DECIMAL, true),
            "CLV" => self.flag(OVERFLOW, false),
            "BPL" => branch!(self.p & NEGATIVE == 0),
            "BMI" => branch!(self.p & NEGATIVE != 0),
            "BVC" => branch!(self.p & OVERFLOW == 0),
            "BVS" => branch!(self.p & OVERFLOW != 0),
            "BCC" => branch!(self.p & CARRY == 0),
            "BCS" => branch!(self.p & CARRY != 0),
            "BNE" => branch!(self.p & ZERO == 0),
            "BEQ" => branch!(self.p & ZERO != 0),
            "JMP" => self.pc = at,
            "JSR" => {
                let back = self.pc.wrapping_sub(1);
                self.push(bus, (back >> 8) as u8);
                self.push(bus, back as u8);
                self.pc = at;
            }
            "RTS" => {
                let lo = self.pull(bus);
                let hi = self.pull(bus);
                self.pc = u16::from_le_bytes([lo, hi]).wrapping_add(1);
            }
            "RTI" => {
                self.p = (self.pull(bus) & !BREAK) | UNUSED;
                let lo = self.pull(bus);
                let hi = self.pull(bus);
                self.pc = u16::from_le_bytes([lo, hi]);
            }
            "BRK" => {
                self.pc = self.pc.wrapping_add(1);
                self.interrupt(bus, 0xFFFE, true);
                cycles = 0;
            }
            "NOP" | "nop" => {
                if !matches!(m, Mode::Implied) {
                    bus.read(at);
                }
            }
            // The undocumented ones that programs use; their effects are well known.
            "lax" => {
                let v = read!();
                self.a = self.nz(v);
                self.x = v;
            }
            "sax" => bus.write(at, self.a & self.x),
            "slo" => {
                let v = modify!(Cpu::asl);
                self.a = self.nz(self.a | v);
            }
            "rla" => {
                let v = modify!(Cpu::rol);
                self.a = self.nz(self.a & v);
            }
            "sre" => {
                let v = modify!(Cpu::lsr);
                self.a = self.nz(self.a ^ v);
            }
            "rra" => {
                let v = modify!(Cpu::ror);
                self.adc(v);
            }
            "dcp" => {
                let v = modify!(|_: &mut Cpu, v: u8| v.wrapping_sub(1));
                self.compare(self.a, v);
            }
            "isb" => {
                let v = modify!(|_: &mut Cpu, v: u8| v.wrapping_add(1));
                self.sbc(v);
            }
            "anc" => {
                let v = read!();
                self.a = self.nz(self.a & v);
                self.flag(CARRY, self.a & 0x80 != 0);
            }
            "asr" => {
                let v = read!();
                self.a &= v;
                self.a = self.lsr(self.a);
            }
            "arr" => {
                let t = self.a & read!();
                let c = self.p & CARRY;
                let mut r = t >> 1 | c << 7;
                if self.p & DECIMAL == 0 {
                    self.a = self.nz(r);
                    self.flag(CARRY, r & 0x40 != 0);
                    self.flag(OVERFLOW, ((r >> 6) ^ (r >> 5)) & 1 != 0);
                } else {
                    // In decimal mode it corrects the result as ADC would (64doc.txt).
                    self.flag(NEGATIVE, c != 0);
                    self.flag(ZERO, r == 0);
                    self.flag(OVERFLOW, (t ^ r) & 0x40 != 0);
                    if (t & 0x0F) + (t & 0x01) > 5 {
                        r = (r & 0xF0) | (r.wrapping_add(6) & 0x0F);
                    }
                    let high = (t as u16 & 0xF0) + (t as u16 & 0x10) > 0x50;
                    self.flag(CARRY, high);
                    self.a = if high { r.wrapping_add(0x60) } else { r };
                }
            }
            "sbx" => {
                let v = read!();
                let ax = self.a & self.x;
                self.flag(CARRY, ax >= v);
                self.x = self.nz(ax.wrapping_sub(v));
            }
            "las" => {
                let v = read!() & self.s;
                self.a = self.nz(v);
                self.x = v;
                self.s = v;
            }
            // Those that depend on the chip's temperature: the usual result.
            "ane" => {
                let v = read!();
                self.a = self.nz((self.a | 0xEE) & self.x & v);
            }
            "lxa" => {
                let v = read!();
                self.a = self.nz((self.a | 0xEE) & v);
                self.x = self.a;
            }
            "sha" | "shx" | "shy" | "shs" => {
                let hi = ((at >> 8) as u8).wrapping_add(1);
                let v = match n {
                    "sha" => self.a & self.x & hi,
                    "shx" => self.x & hi,
                    "shy" => self.y & hi,
                    _ => {
                        self.s = self.a & self.x;
                        self.s & hi
                    }
                };
                bus.write(at, v);
            }
            "jam" => {
                self.pc = self.pc.wrapping_sub(1);
                self.jammed = true;
                return 0;
            }
            other => unreachable!("{other}"),
        }
        self.cycles += cycles as u64;
        (self.cycles - start) as u32
    }

    /// Calls the routine at `address` as `JSR` would, and runs until it returns. With A, X and Y as given.
    /// Returns its cycles with those of the `JSR` and the `RTS`, or None if it hasn't returned after `limit`
    /// cycles or has jammed.
    pub fn call(&mut self, bus: &mut impl Bus, address: u16, a: u8, x: u8, y: u8, limit: u64) -> Option<u64> {
        (self.a, self.x, self.y) = (a, x, y);
        let depth = self.s;
        // A return address that is nowhere: RTS to it ends the call.
        let back = 0xFFFFu16;
        self.push(bus, (back >> 8) as u8);
        self.push(bus, back as u8);
        self.pc = address;
        let start = self.cycles;
        self.cycles += 6;
        while !(self.pc == 0 && self.s == depth) {
            if self.jammed || self.cycles - start > limit {
                self.s = depth;
                return None;
            }
            self.step(bus);
        }
        Some(self.cycles - start)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(code: &[u8], steps: usize) -> (Cpu, Box<[u8; 65536]>) {
        let mut m = Box::new([0u8; 65536]);
        m[0x1000..0x1000 + code.len()].copy_from_slice(code);
        let mut c = Cpu { pc: 0x1000, ..Cpu::default() };
        for _ in 0..steps {
            c.step(m.as_mut());
        }
        (c, m)
    }

    #[test]
    fn loads_stores_and_flags() {
        // LDA #$80, STA $2000, LDX #0, LDY $2000
        let (c, m) = run(&[0xA9, 0x80, 0x8D, 0x00, 0x20, 0xA2, 0x00, 0xAC, 0x00, 0x20], 4);
        assert_eq!((c.a, c.x, c.y, m[0x2000]), (0x80, 0, 0x80, 0x80));
        assert_eq!(c.p & (NEGATIVE | ZERO), NEGATIVE);
        assert_eq!(c.cycles, 2 + 4 + 2 + 4);
    }

    #[test]
    fn cycles_of_pages_and_branches() {
        // LDX #$FF, LDA $20F0,X (crosses), STA $20F0,X (always 5), BNE +0 (taken), BEQ (not)
        let (c, _) = run(&[0xA2, 0xFF, 0xBD, 0xF0, 0x20, 0x9D, 0xF0, 0x20, 0xD0, 0x00, 0xF0, 0x00], 5);
        assert_eq!(c.cycles, 2 + 5 + 5 + 3 + 2);
        // A taken branch to another page: 4.
        let mut m = Box::new([0u8; 65536]);
        m[0x10F0..0x10F2].copy_from_slice(&[0xD0, 0x20]);
        let mut c = Cpu { pc: 0x10F0, ..Cpu::default() };
        assert_eq!(c.step(m.as_mut()), 4);
        assert_eq!(c.pc, 0x1112);
    }

    #[test]
    fn arithmetic() {
        let mut c = Cpu { a: 0x50, ..Cpu::default() };
        c.adc(0x50);
        assert_eq!((c.a, c.p & (OVERFLOW | CARRY | NEGATIVE)), (0xA0, OVERFLOW | NEGATIVE));
        c.p |= CARRY;
        c.a = 0x50;
        c.sbc(0xB0);
        assert_eq!((c.a, c.p & (OVERFLOW | CARRY)), (0xA0, OVERFLOW));
        // Decimal: 58 + 46 + 1 = 105, 12 - 21 = 91 with a borrow.
        c.p = DECIMAL | CARRY;
        c.a = 0x58;
        c.adc(0x46);
        assert_eq!((c.a, c.p & CARRY), (0x05, CARRY));
        c.p = DECIMAL | CARRY;
        c.a = 0x12;
        c.sbc(0x21);
        assert_eq!((c.a, c.p & CARRY), (0x91, 0));
    }

    #[test]
    fn calls_and_the_stack() {
        // $1000: JSR $1010; $1010: LDA #7, PHA, PLA, TAX, RTS
        let mut m = Box::new([0u8; 65536]);
        m[0x1010..0x1016].copy_from_slice(&[0xA9, 0x07, 0x48, 0x68, 0xAA, 0x60]);
        let mut c = Cpu::default();
        assert_eq!(c.call(m.as_mut(), 0x1010, 0, 0, 0, 1000), Some(6 + 2 + 3 + 4 + 2 + 6));
        assert_eq!((c.x, c.s), (7, 0xFD));
        // A loop for ever: it gives up.
        m[0x1020..0x1023].copy_from_slice(&[0x4C, 0x20, 0x10]);
        assert_eq!(c.call(m.as_mut(), 0x1020, 0, 0, 0, 1000), None);
        assert_eq!(c.s, 0xFD);
    }

    #[test]
    fn interrupts() {
        let mut m = Box::new([0u8; 65536]);
        m[0xFFFE..].copy_from_slice(&[0x00, 0x30]);
        m[0x3000] = 0x40; // RTI
        let mut c = Cpu { pc: 0x1234, p: UNUSED, ..Cpu::default() };
        assert!(c.irq(m.as_mut()));
        assert_eq!((c.pc, c.p & INTERRUPTS_OFF), (0x3000, INTERRUPTS_OFF));
        assert!(!c.irq(m.as_mut()));
        c.step(m.as_mut());
        assert_eq!((c.pc, c.p & INTERRUPTS_OFF), (0x1234, 0));
    }

    #[test]
    fn undocumented() {
        // LAX $2000, DCP $2001, SAX $2002
        let mut m = Box::new([0u8; 65536]);
        m[0x2000] = 0x42;
        m[0x2001] = 0x43;
        m[0x1000..0x1009].copy_from_slice(&[0xAF, 0x00, 0x20, 0xCF, 0x01, 0x20, 0x8F, 0x02, 0x20]);
        let mut c = Cpu { pc: 0x1000, ..Cpu::default() };
        for _ in 0..3 {
            c.step(m.as_mut());
        }
        assert_eq!((c.a, c.x, m[0x2001], m[0x2002]), (0x42, 0x42, 0x42, 0x42));
        assert_eq!(c.p & (ZERO | CARRY), ZERO | CARRY);
        m[0x3000] = 0x02;
        let mut c = Cpu { pc: 0x3000, ..Cpu::default() };
        assert_eq!(c.step(m.as_mut()), 0);
        assert!(c.jammed && c.pc == 0x3000);
    }
}
