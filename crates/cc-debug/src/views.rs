//! The views beside the variables: the chips, what the VIC shows, the processor's history, the
//! picture, and what the debug information has.

use cc_6502::Instruction;
use cc_dwarf::ScopeKind;

use crate::chips::{self, CIA2, Chip, is_rom, vic_bank};
use crate::core::Core;
use crate::inspect::readable;
use crate::target::{Abilities, Bank, Result, Screen};
use crate::types::{Executed, Graphics, Missing, Modules, SpriteShown, UnitShown};

/// Where the KERNAL notes whether the C64 is a European one.
const PAL_FLAG: u16 = 0x02A6;

impl Core {
    pub fn abilities(&self) -> Abilities {
        self.abilities
    }

    pub fn chips(&self) -> Result<Vec<Chip>> {
        self.need_memory()?;
        let io = self.bank(if self.abilities.banks { Bank::Io } else { Bank::Cpu })?;
        Ok(chips::chips(&io, self.ram(PAL_FLAG) != 0))
    }

    /// A byte as the VIC reads it: `offset` in its 16 KB.
    fn vic_byte(&self, bank: u16, offset: u16) -> Option<u8> {
        let offset = offset & 0x3FFF;
        if is_rom(bank, offset) {
            let rom = self.abilities.banks.then(|| self.bank(Bank::Rom).ok()).flatten()?;
            return Some(rom[0xD000 + (offset & 0x0FFF) as usize]);
        }
        Some(self.ram(bank + offset))
    }

    pub fn graphics(&self) -> Result<Graphics> {
        self.need_memory()?;
        let io = self.bank(if self.abilities.banks { Bank::Io } else { Bank::Cpu })?;
        let r = |a: u16| io[a as usize];
        let bank = vic_bank(r(CIA2));
        let (d011, d016, d018) = (r(0xD011), r(0xD016), r(0xD018));
        let screen = (d018 >> 4) as u16 * 0x400;
        let bitmap = d011 & 0x20 != 0;
        let characters = if bitmap { (d018 & 8) as u16 * 0x400 } else { (d018 & 0x0E) as u16 * 0x400 };
        let mut note = None;
        let mut read = |offset: u16, n: u16| -> Vec<u8> {
            (offset..offset + n)
                .map(|o| {
                    self.vic_byte(bank, o).unwrap_or_else(|| {
                        note = Some(cc_lang::t!("This C64 can't show its character ROM."));
                        0
                    })
                })
                .collect()
        };
        let text = read(screen, 1000);
        let character_bytes = read(characters, 2048);
        let sprites = (0..8u8)
            .map(|n| {
                let bit = |a: u16| r(a) & (1 << n) != 0;
                let pointer = self.vic_byte(bank, screen + 0x3F8 + n as u16).unwrap_or(0);
                let shape = pointer as u16 * 64;
                SpriteShown {
                    number: n,
                    on: bit(0xD015),
                    x: r(0xD000 + 2 * n as u16) as u16 + if bit(0xD010) { 256 } else { 0 },
                    y: r(0xD001 + 2 * n as u16),
                    pointer,
                    address: bank + shape,
                    colour: r(0xD027 + n as u16) & 15,
                    multicolour: bit(0xD01C),
                    wide: bit(0xD01D),
                    high: bit(0xD017),
                    behind: bit(0xD01B),
                    bytes: read(shape, 63),
                }
            })
            .collect();
        let colours = (0..1000).map(|i| r(0xD800 + i) & 15).collect();
        Ok(Graphics {
            bank,
            screen: bank + screen,
            characters: bank + characters,
            bitmap,
            multicolour: d016 & 0x10 != 0,
            mode: chips::mode(d011, d016).into(),
            border: r(0xD020) & 15,
            background: [0, 1, 2, 3].map(|i| r(0xD021 + i) & 15),
            sprite_multicolours: [r(0xD025) & 15, r(0xD026) & 15],
            sprites,
            rom: !bitmap && is_rom(bank, characters),
            character_bytes,
            text,
            colours,
            note,
        })
    }

    /// The last `count` instructions, the oldest first, with the lines they come from.
    pub fn history(&self, count: u32) -> Result<Vec<Executed>> {
        self.need_memory()?;
        let done = self.target.borrow_mut().history(count)?;
        let name = |a: u16| self.program.symbol_at(a).filter(|(_, n)| *n == 0).map(|(s, _)| readable(&s.name));
        Ok(done
            .into_iter()
            .map(|d| {
                let pc = d.registers.pc;
                let i = Instruction::at(pc, |a| d.bytes[a.wrapping_sub(pc) as usize % 3]);
                let place = self.program.place(pc, self.only_ours);
                Executed {
                    registers: d.registers,
                    cycle: d.cycle,
                    bytes: i.bytes().to_vec(),
                    text: i.text(name),
                    label: name(pc),
                    file: place.map(|p| self.program.files[p.position.file as usize].clone()),
                    line: place.map_or(0, |p| p.position.line),
                }
            })
            .collect())
    }

    pub fn screen(&self) -> Result<Screen> {
        self.need_memory()?;
        self.target.borrow_mut().screen()
    }

    /// What the debug information has, and what it lacks, as requests to those who could add it.
    pub fn modules(&self) -> Modules {
        let p = &self.program;
        // Rust names a crate after its first file: `…/src/main.rs/@/hello.1234-cgu.0`.
        let ours = |name: &str| p.files.iter().enumerate().any(|(i, f)| p.is_ours(i as u32) && name.starts_with(f.as_str()));
        let units: Vec<UnitShown> = p
            .units
            .iter()
            .map(|u| UnitShown {
                name: u.name.clone(),
                producer: u.producer.clone(),
                version: u.version,
                readable: u.readable,
                lines: u.lines,
                code: u.code,
                ours: ours(&u.name),
            })
            .collect();
        let code: Vec<u16> = p.symbols.iter().filter(|s| s.code).flat_map(|s| s.address..s.address.saturating_add(s.size)).collect();
        let with_line = code.iter().filter(|a| p.place(**a, false).is_some()).count();
        let lines = if code.is_empty() { 0.0 } else { with_line as f32 / code.len() as f32 };

        let mut missing = Vec::new();
        if !p.frames {
            missing.push(Missing {
                what: cc_lang::t!("How calls use the stack (.debug_frame)"),
                effect: cc_lang::t!("The call stack is worked out from the return addresses on the 6502's stack. Where that isn't sure, it says (probably)."),
                request: cc_lang::t!("llvm-mos: write .debug_frame for the 6502"),
            });
        }
        // Variables of the person's own functions that have no place.
        let mut gone: Vec<(String, Vec<&str>)> = Vec::new();
        let mut all = 0;
        for s in &p.scopes {
            let Some(r) = s.ranges.first() else { continue };
            if !p.place(r.low as u16, false).is_some_and(|f| p.is_ours(f.position.file)) {
                continue;
            }
            all += s.variables.len();
            let names: Vec<&str> = s.variables.iter().filter(|v| v.is_gone()).map(|v| v.name.as_str()).collect();
            if names.is_empty() {
                continue;
            }
            let mut owner = s;
            while matches!(owner.kind, ScopeKind::Block)
                && let Some(up) = owner.parent
            {
                owner = &p.scopes[up as usize];
            }
            let function = readable(&owner.name);
            match gone.iter_mut().find(|(f, _)| *f == function) {
                Some((_, v)) => v.extend(names),
                None => gone.push((function, names)),
            }
        }
        let count: usize = gone.iter().map(|(_, v)| v.len()).sum();
        if count > 0 {
            let list: Vec<String> = gone.iter().map(|(f, v)| format!("{f}: {}", v.join(", "))).collect();
            missing.push(Missing {
                what: cc_lang::t!("A place for {count} of {all} variables in your functions: {}", list.join("; ")),
                effect: cc_lang::t!("They show as optimised out. The compiler keeps such values in registers for a moment, or not at all."),
                request: cc_lang::t!("rustc and llvm-mos: locations for variables that live in registers, such as loop counters"),
            });
        }
        for u in units.iter().filter(|u| u.code && !u.lines) {
            missing.push(Missing {
                what: cc_lang::t!("Lines for {}", u.name),
                effect: cc_lang::t!("Its code is shown as machine code only, and steps go through it by instruction."),
                request: if u.name.ends_with(".s") || u.name.ends_with(".S") {
                    cc_lang::t!("SDK: assemble .s files with -g (the IDE adds it today: gap G-05)")
                } else {
                    cc_lang::t!("{}: write a line table", u.producer)
                },
            });
        }
        for u in units.iter().filter(|u| u.code && !u.readable && !u.name.ends_with(".s") && !u.name.ends_with(".S")) {
            missing.push(Missing {
                what: cc_lang::t!("Variables of {}", u.name),
                effect: cc_lang::t!("They aren't shown: its compiler numbers the 6502's registers differently from Rust's."),
                request: cc_lang::t!("{}: the register numbers that rustc's LLVM uses, or rustc: the new ones", u.producer),
            });
        }
        Modules { units, lines, missing }
    }
}
