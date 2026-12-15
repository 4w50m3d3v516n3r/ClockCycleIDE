//! The C64's processor (6510): its 256 instructions, also the undocumented ones, as text and
//! with the places where they lead. `cpu` runs them.

pub mod asm;
pub mod cpu;
pub mod timing;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Implied,
    Accumulator,
    Immediate,
    ZeroPage,
    ZeroPageX,
    ZeroPageY,
    Absolute,
    AbsoluteX,
    AbsoluteY,
    Indirect,
    /// `($12,X)`
    IndirectX,
    /// `($12),Y`
    IndirectY,
    Relative,
}

use Mode::*;

impl Mode {
    /// Bytes with the instruction's own.
    pub fn size(self) -> u16 {
        match self {
            Implied | Accumulator => 1,
            Absolute | AbsoluteX | AbsoluteY | Indirect => 3,
            _ => 2,
        }
    }
}

/// Names in the order of their numbers; undocumented ones in small letters. The names are those
/// that VICE uses.
const NAMES: [&str; 16] = [
    "BRK ORA jam slo nop ORA ASL slo PHP ORA ASL anc nop ORA ASL slo",
    "BPL ORA jam slo nop ORA ASL slo CLC ORA nop slo nop ORA ASL slo",
    "JSR AND jam rla BIT AND ROL rla PLP AND ROL anc BIT AND ROL rla",
    "BMI AND jam rla nop AND ROL rla SEC AND nop rla nop AND ROL rla",
    "RTI EOR jam sre nop EOR LSR sre PHA EOR LSR asr JMP EOR LSR sre",
    "BVC EOR jam sre nop EOR LSR sre CLI EOR nop sre nop EOR LSR sre",
    "RTS ADC jam rra nop ADC ROR rra PLA ADC ROR arr JMP ADC ROR rra",
    "BVS ADC jam rra nop ADC ROR rra SEI ADC nop rra nop ADC ROR rra",
    "nop STA nop sax STY STA STX sax DEY nop TXA ane STY STA STX sax",
    "BCC STA jam sha STY STA STX sax TYA STA TXS shs shy STA shx sha",
    "LDY LDA LDX lax LDY LDA LDX lax TAY LDA TAX lxa LDY LDA LDX lax",
    "BCS LDA jam lax LDY LDA LDX lax CLV LDA TSX las LDY LDA LDX lax",
    "CPY CMP nop dcp CPY CMP DEC dcp INY CMP DEX sbx CPY CMP DEC dcp",
    "BNE CMP jam dcp nop CMP DEC dcp CLD CMP nop dcp nop CMP DEC dcp",
    "CPX SBC nop isb CPX SBC INC isb INX SBC NOP sbc CPX SBC INC isb",
    "BEQ SBC jam isb nop SBC INC isb SED SBC nop isb nop SBC INC isb",
];

fn mode(op: u8) -> Mode {
    match op {
        0x20 => return Absolute,
        0x6C => return Indirect,
        0x00 | 0x40 | 0x60 => return Implied,
        0x0A | 0x2A | 0x4A | 0x6A => return Accumulator,
        0x96 | 0x97 | 0xB6 | 0xB7 => return ZeroPageY,
        0x9E | 0x9F | 0xBE | 0xBF => return AbsoluteY,
        _ => {}
    }
    let upper = op & 0x10 != 0;
    match (op & 0x0F, upper) {
        (0x0, false) => Immediate,
        (0x0, true) => Relative,
        (0x1 | 0x3, false) => IndirectX,
        (0x1 | 0x3, true) => IndirectY,
        (0x2, _) => {
            if op >= 0x80 && !upper {
                Immediate
            } else {
                Implied
            }
        }
        (0x4..=0x7, false) => ZeroPage,
        (0x4..=0x7, true) => ZeroPageX,
        (0x9 | 0xB, false) => Immediate,
        (0x9 | 0xB, true) => AbsoluteY,
        (0xC..=0xF, false) => Absolute,
        (0xC..=0xF, true) => AbsoluteX,
        _ => Implied,
    }
}

/// What comes after an instruction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flow {
    Next,
    /// There, or the next one.
    Branch(u16),
    Jump(u16),
    /// The address there has the address.
    JumpIndirect(u16),
    Call(u16),
    Return,
    ReturnFromInterrupt,
    Break,
    /// The processor stops for good.
    Jam,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Instruction {
    pub address: u16,
    bytes: [u8; 3],
}

impl Instruction {
    /// The one at `address`; `read` gives the memory.
    pub fn at(address: u16, read: impl Fn(u16) -> u8) -> Instruction {
        Instruction { address, bytes: [read(address), read(address.wrapping_add(1)), read(address.wrapping_add(2))] }
    }

    pub fn mode(&self) -> Mode {
        mode(self.bytes[0])
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes[..self.mode().size() as usize]
    }

    /// The address behind it.
    pub fn next(&self) -> u16 {
        self.address.wrapping_add(self.mode().size())
    }

    /// Three letters; small ones: not in the processor's documentation.
    pub fn name(&self) -> &'static str {
        let op = self.bytes[0] as usize;
        &NAMES[op >> 4][(op & 15) * 4..][..3]
    }

    fn word(&self) -> u16 {
        u16::from_le_bytes([self.bytes[1], self.bytes[2]])
    }

    fn branch(&self) -> u16 {
        self.next().wrapping_add(self.bytes[1] as i8 as u16)
    }

    pub fn flow(&self) -> Flow {
        match self.bytes[0] {
            0x00 => Flow::Break,
            0x20 => Flow::Call(self.word()),
            0x40 => Flow::ReturnFromInterrupt,
            0x4C => Flow::Jump(self.word()),
            0x60 => Flow::Return,
            0x6C => Flow::JumpIndirect(self.word()),
            _ if self.mode() == Relative => Flow::Branch(self.branch()),
            _ if self.name() == "jam" => Flow::Jam,
            _ => Flow::Next,
        }
    }

    /// How the stack pointer changes, without calls and returns. None: nobody knows.
    pub fn stack(&self) -> Option<i8> {
        match self.bytes[0] {
            0x08 | 0x48 => Some(-1),
            0x28 | 0x68 => Some(1),
            // TXS, and SHS, which nobody uses.
            0x9A | 0x9B => None,
            _ => Some(0),
        }
    }

    /// The address that it names, if it names one.
    pub fn operand(&self) -> Option<u16> {
        match self.mode() {
            Implied | Accumulator | Immediate => None,
            Relative => Some(self.branch()),
            m if m.size() == 3 => Some(self.word()),
            _ => Some(self.bytes[1] as u16),
        }
    }

    /// As text. `name` can give names to addresses.
    pub fn text(&self, name: impl Fn(u16) -> Option<String>) -> String {
        let n = self.name();
        let operand = match self.operand() {
            Some(a) => name(a).unwrap_or_else(|| if self.mode().size() == 3 || self.mode() == Relative { format!("${a:04X}") } else { format!("${a:02X}") }),
            None => String::new(),
        };
        match self.mode() {
            Implied => n.into(),
            Accumulator => format!("{n} A"),
            Immediate => format!("{n} #${:02X}", self.bytes[1]),
            ZeroPage | Absolute | Relative => format!("{n} {operand}"),
            ZeroPageX | AbsoluteX => format!("{n} {operand},X"),
            ZeroPageY | AbsoluteY => format!("{n} {operand},Y"),
            Indirect => format!("{n} ({operand})"),
            IndirectX => format!("{n} ({operand},X)"),
            IndirectY => format!("{n} ({operand}),Y"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(address: u16, bytes: &[u8]) -> Instruction {
        Instruction::at(address, |a| bytes.get(a.wrapping_sub(address) as usize).copied().unwrap_or(0))
    }

    fn text(bytes: &[u8]) -> String {
        at(0x1000, bytes).text(|_| None)
    }

    #[test]
    fn texts() {
        for (bytes, want) in [
            (&[0xA9, 0x0E][..], "LDA #$0E"),
            (&[0x8D, 0x20, 0xD0], "STA $D020"),
            (&[0x0A], "ASL A"),
            (&[0xB1, 0xFB], "LDA ($FB),Y"),
            (&[0xA1, 0xFB], "LDA ($FB,X)"),
            (&[0x6C, 0x14, 0x03], "JMP ($0314)"),
            (&[0xD0, 0xFE], "BNE $1000"),
            (&[0x10, 0x02], "BPL $1004"),
            (&[0xB6, 0x10], "LDX $10,Y"),
            (&[0xBE, 0x00, 0x20], "LDX $2000,Y"),
            (&[0x9D, 0x00, 0x04], "STA $0400,X"),
            (&[0xA2, 0x00], "LDX #$00"),
            (&[0x82, 0x00], "nop #$00"),
            (&[0xEA], "NOP"),
            (&[0xBF, 0x00, 0x20], "lax $2000,Y"),
        ] {
            assert_eq!(text(bytes), want);
        }
        assert_eq!(at(0x1000, &[0x20, 0xD2, 0xFF]).text(|a| (a == 0xFFD2).then(|| "CHROUT".into())), "JSR CHROUT");
    }

    /// The documented instructions are 151, and their lengths add up to what the manual says.
    #[test]
    fn the_whole_table() {
        let all: Vec<Instruction> = (0..=255).map(|b| at(0, &[b])).collect();
        let known: Vec<_> = all.iter().filter(|i| i.name().chars().all(char::is_uppercase)).collect();
        assert_eq!(known.len(), 151);
        let count = |n: usize| known.iter().filter(|i| i.bytes().len() == n).count();
        assert_eq!((count(1), count(2), count(3)), (29, 74, 48));
        assert_eq!(all.iter().filter(|i| i.flow() == Flow::Jam).count(), 12);
        assert_eq!(all.iter().filter(|i| matches!(i.flow(), Flow::Branch(_))).count(), 8);
    }

    #[test]
    fn where_they_lead() {
        assert_eq!(at(0x1000, &[0xD0, 0x80]).flow(), Flow::Branch(0x0F82));
        assert_eq!(at(0x1000, &[0x20, 0x00, 0x20]).flow(), Flow::Call(0x2000));
        assert_eq!(at(0xFFFF, &[0xEA]).next(), 0);
    }
}
