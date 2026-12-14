//! Where to put stops so that the program runs exactly one step.
//!
//! Stepping instruction by instruction would be slow in loops and would lead into interrupts.
//! So the debugger looks at the code from the current place on, follows every way through the
//! part that belongs to the step, and puts a stop wherever a way leaves it. Then the program
//! runs at full speed. Each stop knows the stack pointer that belongs to it: an interrupt or a
//! deeper call of the same function has another one and runs through.

use std::collections::HashMap;

use cc_6502::{Flow, Instruction};

use crate::target::Registers;

/// More than any function of a C64 program has. What is behind gets a stop, too.
const MOST: usize = 6000;

pub struct Plan<'a> {
    pub read: &'a dyn Fn(u16) -> u8,
    /// Does an address belong to the step?
    pub inside: &'a dyn Fn(u16) -> bool,
    /// Does the step go into the function at this address when it is called?
    pub enter: &'a dyn Fn(u16) -> bool,
    /// Where the function around an address begins.
    pub function: &'a dyn Fn(u16) -> Option<u16>,
}

/// An address, and the stack pointer if it is known.
pub type Place = (u16, Option<u8>);

impl Plan<'_> {
    fn word(&self, a: u16) -> u16 {
        u16::from_le_bytes([(self.read)(a), (self.read)(a.wrapping_add(1))])
    }

    fn pull(&self, sp: u8, n: u8) -> u8 {
        (self.read)(0x100 | sp.wrapping_add(n) as u16)
    }

    /// The processor reads the second half of the address from the same page.
    fn indirect(&self, a: u16) -> u16 {
        let high = (a & 0xFF00) | (a.wrapping_add(1) & 0xFF);
        u16::from_le_bytes([(self.read)(a), (self.read)(high)])
    }

    /// Many calls go through a jump like `JMP ($0014)`.
    fn is_trampoline(&self, a: u16) -> bool {
        (self.read)(a) == 0x6C
    }

    /// None: the instruction can only be run alone (BRK), or not at all.
    pub fn stops(&self, r: &Registers) -> Option<Vec<Place>> {
        let sp = Some(r.sp);
        let i = Instruction::at(r.pc, self.read);
        let mut found: HashMap<u16, Option<u8>> = HashMap::new();
        let mut todo: Vec<Place> = match i.flow() {
            Flow::Break | Flow::Jam => return None,
            Flow::Return => {
                let back = u16::from_le_bytes([self.pull(r.sp, 1), self.pull(r.sp, 2)]).wrapping_add(1);
                vec![(back, Some(r.sp.wrapping_add(2)))]
            }
            Flow::ReturnFromInterrupt => {
                let back = u16::from_le_bytes([self.pull(r.sp, 2), self.pull(r.sp, 3)]);
                vec![(back, Some(r.sp.wrapping_add(3)))]
            }
            Flow::JumpIndirect(a) => vec![(self.indirect(a), sp)],
            Flow::Call(t) => {
                let real = if self.is_trampoline(t) { self.indirect(self.word(t.wrapping_add(1))) } else { t };
                if (self.enter)(real) {
                    return Some(vec![(real, Some(r.sp.wrapping_sub(2)))]);
                }
                vec![(i.next(), sp)]
            }
            _ => self.ways(&i, sp, r.sp, &mut found),
        };
        let mut seen: HashMap<u16, Option<u8>> = HashMap::new();
        while let Some((a, sp)) = todo.pop() {
            match seen.get(&a) {
                Some(s) if *s == sp || s.is_none() => continue,
                // Two ways with different stacks: then the stack tells nothing.
                Some(_) => _ = seen.insert(a, None),
                None => _ = seen.insert(a, sp),
            }
            let sp = seen[&a];
            if !(self.inside)(a) || seen.len() > MOST {
                found.insert(a, sp);
                continue;
            }
            let i = Instruction::at(a, self.read);
            match i.flow() {
                // Where these lead is known only when the program is there.
                Flow::Return | Flow::ReturnFromInterrupt | Flow::JumpIndirect(_) | Flow::Break | Flow::Jam => _ = found.insert(a, sp),
                Flow::Call(t) if self.is_trampoline(t) && (self.enter)(t) => _ = found.insert(a, sp),
                _ => todo.extend(self.ways(&i, sp, r.sp, &mut found)),
            }
        }
        let mut v: Vec<Place> = found.into_iter().collect();
        v.sort_unstable();
        Some(v)
    }

    /// `now`: the stack pointer at this moment. What is above it on the stack won't change.
    fn ways(&self, i: &Instruction, sp: Option<u8>, now: u8, found: &mut HashMap<u16, Option<u8>>) -> Vec<Place> {
        let after = sp.and_then(|s| Some(s.wrapping_add_signed(i.stack()?)));
        match i.flow() {
            Flow::Branch(t) => vec![(i.next(), after), (t, after)],
            Flow::Jump(t) => {
                // A call at the end of a function: the compiler jumps, and the other function
                // returns to our caller.
                let call = (self.function)(t) == Some(t) && (self.function)(i.address) != Some(t);
                if let Some(s) = sp.filter(|s| call && *s >= now && *s < 0xFE)
                    && !(self.enter)(t)
                {
                    let back = u16::from_le_bytes([self.pull(s, 1), self.pull(s, 2)]).wrapping_add(1);
                    found.insert(back, Some(s + 2));
                    return vec![];
                }
                vec![(t, after)]
            }
            Flow::Call(t) => {
                if (self.enter)(t) {
                    found.insert(t, sp.map(|s| s.wrapping_sub(2)));
                }
                vec![(i.next(), after)]
            }
            _ => vec![(i.next(), after)],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan(code: &[u8], pc: u16, inside: std::ops::Range<u16>, into: bool) -> Option<Vec<Place>> {
        let read = |a: u16| match a {
            0x1F6 => 0x33,
            0x1F7 => 0x12,
            0x1F8 => 0x33,
            a => code.get(a.wrapping_sub(0x1000) as usize).copied().unwrap_or(0),
        };
        Plan { read: &read, inside: &|a| inside.contains(&a), enter: &|a| into && a == 0x2000, function: &|a| Some(a & 0xF000) }.stops(&Registers {
            pc,
            sp: 0xF5,
            ..Registers::default()
        })
    }

    const CODE: &[u8] = &[
        0x48, // 1000 PHA
        0x20, 0x00, 0x20, // 1001 JSR $2000
        0xCA, // 1004 DEX
        0xD0, 0xFA, // 1005 BNE $1001
        0x68, // 1007 PLA
        0xF0, 0x03, // 1008 BEQ $100D
        0x4C, 0x00, 0x30, // 100A JMP $3000
        0x60, // 100D RTS
    ];

    #[test]
    fn every_way_out_has_a_stop() {
        // A whole line with a loop in it. The pushed byte is off the stack again at its end.
        assert_eq!(plan(CODE, 0x1000, 0x1000..0x1008, false).unwrap(), [(0x1008, Some(0xF5))]);
        assert_eq!(plan(CODE, 0x1001, 0x1000..0x1007, false).unwrap(), [(0x1007, Some(0xF5))]);
        assert_eq!(plan(CODE, 0x1000, 0x1000..0x1007, false).unwrap(), [(0x1007, Some(0xF4))]);
        assert_eq!(plan(CODE, 0x1007, 0x1000..0x1100, false).unwrap(), [(0x100D, Some(0xF6)), (0x3313, Some(0xF8))]);
    }

    #[test]
    fn a_jump_to_another_function_is_a_call() {
        assert_eq!(plan(CODE, 0x100A, 0x1000..0x1100, false).unwrap(), [(0x1234, Some(0xF7))]);
        assert_eq!(plan(&[0x4C, 0x00, 0x20], 0x1000, 0x1000..0x1100, true).unwrap(), [(0x2000, Some(0xF5))]);
    }

    #[test]
    fn into_a_call_or_over_it() {
        assert_eq!(plan(CODE, 0x1001, 0..0, true).unwrap(), [(0x2000, Some(0xF3))]);
        assert_eq!(plan(CODE, 0x1001, 0..0, false).unwrap(), [(0x1004, Some(0xF5))]);
        assert_eq!(plan(CODE, 0x1000, 0x1000..0x1007, true).unwrap(), [(0x1007, Some(0xF4)), (0x2000, Some(0xF2))]);
    }

    #[test]
    fn back_to_the_caller() {
        assert_eq!(plan(CODE, 0x100D, 0x1000..0x100E, false).unwrap(), [(0x1234, Some(0xF7))]);
        assert_eq!(plan(&[0x40], 0x1000, 0..0, false).unwrap(), [(0x3312, Some(0xF8))]);
        assert_eq!(plan(&[0x00], 0x1000, 0..0, false), None);
        assert_eq!(plan(&[0x02], 0x1000, 0..0, false), None);
    }
}
