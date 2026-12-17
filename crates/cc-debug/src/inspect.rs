//! What the windows show of the stopped program.

use cc_6502::Instruction;
use cc_dwarf::Range;
use cc_dwarf::value::Found;

use crate::core::{Core, State};
use crate::expression::{self, Operand};
use crate::target::{Bank, Error, Result, wrong};
use crate::types::{CodeLine, Shown, StackFrame};

/// As many callers as are looked for.
const CALLERS: usize = 24;

/// The compiler's name for a function or a static, as a person writes it.
pub(crate) fn readable(name: &str) -> String {
    format!("{:#}", rustc_demangle::demangle(name))
}

impl Core {
    pub(crate) fn need_memory(&self) -> Result<()> {
        // The first read shows whether VICE still answers.
        match self.state {
            State::Stopped => self.bank(Bank::Cpu).map(|_| ()),
            State::Ended => Err(Error::Ended),
            _ => Err(Error::Running),
        }
    }

    /// The functions that the program is in. Debug information for this doesn't exist: the
    /// callers come from the return addresses on the stack.
    pub fn frames(&self) -> Vec<StackFrame> {
        if !self.abilities.registers {
            let name = cc_lang::t!("(this C64 doesn't tell where its processor is)");
            return vec![StackFrame { name, address: 0, file: None, line: 0, ours: false, guess: true }];
        }
        let mut v = Vec::new();
        self.add_frames(self.registers.pc, false, &mut v);
        let mut at = self.registers.pc;
        let mut sp = self.registers.sp as u16 + 1;
        let main = self.program.symbol("main").map(|s| s.address as u32);
        // What calls `main` only prepares the C64.
        while v.len() < CALLERS && (main.is_none() || self.program.body(at).map(|r| r.low) != main) {
            let Some((call, place, sure)) = self.caller(at, sp) else { break };
            self.add_frames(call, !sure, &mut v);
            (at, sp) = (call, place + 2);
        }
        v
    }

    fn add_frames(&self, a: u16, guess: bool, v: &mut Vec<StackFrame>) {
        let p = &self.program;
        let before = v.len();
        for f in p.frames(a) {
            let name = match f.scope {
                Some(s) => p.scopes[s as usize].name.clone(),
                None => self.name_at(a),
            };
            let file = f.has_line().then(|| p.files[f.position.file as usize].clone());
            v.push(StackFrame {
                name,
                address: a,
                ours: file.is_some() && p.is_ours(f.position.file),
                line: if file.is_some() { f.position.line } else { 0 },
                file,
                guess,
            });
        }
        if v.len() == before {
            v.push(StackFrame { name: self.name_at(a), address: a, file: None, line: 0, ours: false, guess });
        }
    }

    fn name_at(&self, a: u16) -> String {
        match self.program.symbol_at(a) {
            Some((s, 0)) => readable(&s.name),
            Some((s, n)) => format!("{}+{n}", readable(&s.name)),
            None => match a {
                0xA000..=0xBFFF if self.cpu(a) != self.ram(a) => format!("BASIC ${a:04X}"),
                0xE000..=0xFFFF if self.cpu(a) != self.ram(a) => format!("KERNAL ${a:04X}"),
                _ => format!("${a:04X}"),
            },
        }
    }

    /// The JSR that led to `at`, the place of its return address on the stack, and whether it
    /// surely is one.
    fn caller(&self, at: u16, from: u16) -> Option<(u16, u16, bool)> {
        let begin = self.program.body(at).map(|r| r.low as u16);
        let mut guess = None;
        for place in from..0xFF {
            let call = u16::from_le_bytes([self.ram(0x100 | place), self.ram(0x100 | (place + 1))]).wrapping_sub(2);
            if self.cpu(call) != 0x20 {
                continue;
            }
            let to = u16::from_le_bytes([self.cpu(call.wrapping_add(1)), self.cpu(call.wrapping_add(2))]);
            if begin == Some(to) {
                return Some((call, place, true));
            }
            // A jump at the end of another function, a call through a pointer, or an interrupt.
            if guess.is_none() && self.program.body(call).is_some() {
                guess = Some((call, place, false));
            }
        }
        guess
    }

    /// The scope of a frame of the innermost function. The callers' registers are gone.
    fn scope(&self, frame: usize) -> Result<Option<u32>> {
        let frames = self.program.frames(self.registers.pc);
        match frames.get(frame) {
            Some(f) => Ok(f.scope),
            None if frame == 0 => Ok(None),
            None => wrong(cc_lang::t!("the variables of a caller can't be shown: the compiler doesn't say where it keeps them during the call")),
        }
    }

    pub fn variables(&self, frame: usize) -> Result<Vec<Shown>> {
        self.need_memory()?;
        let Some(scope) = self.scope(frame)? else { return Ok(vec![]) };
        let all = self.program.variables(self.registers.pc, scope);
        Ok(all
            .into_iter()
            .filter(|v| !v.name.is_empty())
            .map(|v| {
                let kind = v.kind.map(|k| self.program.kind(k).name.clone()).unwrap_or_default();
                let missing = |why: &str| Shown {
                    name: v.name.clone(),
                    path: v.name.clone(),
                    kind: kind.clone(),
                    value: why.into(),
                    expandable: false,
                    address: None,
                    size: 0,
                    missing: true,
                };
                match (self.program.find(v, self.registers.pc, self), v.kind) {
                    (Found::Value(x), Some(k)) => self.shown(&v.name, &v.name, &Operand::Typed(k, x)),
                    (Found::Value(x), None) => self.shown(&v.name, &v.name, &Operand::Raw(x)),
                    (Found::NotHere, _) => missing(&cc_lang::t!("not available here")),
                    (Found::Gone, _) => missing(&cc_lang::t!("optimised out")),
                }
            })
            .collect())
    }

    /// Static variables: the person's own, or all.
    pub fn statics(&self) -> Result<Vec<Shown>> {
        self.need_memory()?;
        let p = &self.program;
        // A crate's name is the first part of its functions' names.
        let ours = (0..=u16::MAX).find_map(|a| p.frames(a).into_iter().find(|f| f.has_line() && p.is_ours(f.position.file))?.scope);
        let own = ours.map(|s| p.scopes[s as usize].name.split("::").next().unwrap_or_default().to_string() + "::").unwrap_or_default();
        let mut v: Vec<Shown> = p
            .statics
            .iter()
            .filter(|v| !self.only_ours || (!own.is_empty() && v.name.starts_with(&own)))
            .filter_map(|v| {
                let Found::Value(x) = p.find(v, self.registers.pc, self) else { return None };
                Some(self.shown(v.name.strip_prefix(&own).unwrap_or(&v.name), &v.name, &Operand::Typed(v.kind?, x)))
            })
            .collect();
        v.sort_by(|a, b| a.name.cmp(&b.name));
        v.dedup();
        Ok(v)
    }

    fn shown(&self, name: &str, path: &str, o: &Operand) -> Shown {
        let size = match o {
            Operand::Number(_) => 0,
            Operand::Raw(v) | Operand::Typed(_, v) => v.bytes.len(),
        };
        let (kind, value, expandable, address) = match o {
            Operand::Number(n) => (String::new(), if *n < 0 { n.to_string() } else { format!("{n} (${n:02X})") }, false, None),
            Operand::Raw(v) => (String::new(), v.unsigned().map_or(cc_lang::t!("optimised out"), |n| format!("{n} (${n:02X})")), false, v.address),
            Operand::Typed(k, v) => (self.program.kind(*k).name.clone(), self.program.show(*k, v, self), self.program.has_children(*k, v), v.address),
        };
        Shown { name: name.into(), path: path.into(), kind, value, expandable, address, size, missing: false }
    }

    fn operand(&self, text: &str, frame: usize) -> Result<Operand> {
        self.need_memory()?;
        self.context(self.scope(frame).unwrap_or(None)).evaluate(&expression::parse(text)?)
    }

    pub fn evaluate(&self, text: &str, frame: usize) -> Result<Shown> {
        Ok(self.shown(text, text, &self.operand(text, frame)?))
    }

    /// The parts of what [`Core::evaluate`] gives.
    pub fn children(&self, path: &str, frame: usize) -> Result<Vec<Shown>> {
        let Operand::Typed(k, v) = self.operand(path, frame)? else { return Ok(vec![]) };
        let simple = path.chars().all(|c| c.is_alphanumeric() || "_:.[]".contains(c));
        let of = if simple { path.to_string() } else { format!("({path})") };
        let children = self.program.children(k, &v, self);
        Ok(children
            .into_iter()
            .map(|c| {
                let (name, path) = match c.name.as_str() {
                    "*" => (format!("*{path}"), format!("*{of}")),
                    // An element or a field of a tuple.
                    n if n.starts_with(|c: char| c.is_ascii_digit()) && matches!(self.program.kind(k).kind, cc_dwarf::TypeKind::Array { .. }) => {
                        (format!("[{n}]"), format!("{of}[{n}]"))
                    }
                    n => (n.to_string(), format!("{of}.{n}")),
                };
                self.shown(&name, &path, &Operand::Typed(c.kind, c.value))
            })
            .collect())
    }

    /// Changes a variable that is a number, and gives it back.
    pub fn assign(&mut self, path: &str, text: &str, frame: usize) -> Result<Shown> {
        let (at, size, signed) = match self.operand(path, frame)? {
            Operand::Number(_) => return wrong(cc_lang::t!("this can't be changed")),
            Operand::Raw(v) => (v.address, v.bytes.len(), false),
            Operand::Typed(k, v) if self.program.as_number(k, &v).is_some() => {
                (v.address, v.bytes.len(), matches!(self.program.kind(k).kind, cc_dwarf::TypeKind::Signed))
            }
            Operand::Typed(..) => return wrong(cc_lang::t!("only numbers can be changed. Open it and change its parts")),
        };
        let Some(at) = at else { return wrong(cc_lang::t!("it isn't in the memory at the moment, so it can't be changed")) };
        let n = self.context(self.scope(frame).unwrap_or(None)).number(&expression::parse(text)?)?;
        let bits = 8 * size as u32;
        let (least, most) = if signed { (-(1i128 << (bits - 1)), (1i128 << (bits - 1)) - 1) } else { (0, (1i128 << bits) - 1) };
        if !(least..=most).contains(&n) {
            return wrong(cc_lang::t!("it can be {least} to {most}"));
        }
        self.write(if (0xD000..0xE000).contains(&at) { Bank::Cpu } else { Bank::Ram }, at, &n.to_le_bytes()[..size])?;
        self.evaluate(path, frame)
    }

    pub fn read(&self, bank: Bank, first: u16, count: usize) -> Result<Vec<u8>> {
        self.need_memory()?;
        Ok(self.bank(bank)?.iter().copied().skip(first as usize).take(count).collect())
    }

    /// The value of an expression that fits in 16 bits.
    pub fn number(&self, text: &str) -> Result<u16> {
        self.need_memory()?;
        let n = self.context(None).number(&expression::parse(text)?)?;
        u16::try_from(n).map_err(|_| Error::Wrong(format!("{n} isn't between 0 and 65535")))
    }

    /// Where something is: for "go to address".
    pub fn address_of(&self, text: &str, frame: usize) -> Result<u16> {
        self.need_memory()?;
        let c = self.context(self.scope(frame).unwrap_or(None));
        let e = expression::parse(text)?;
        if let expression::Expression::Name(n) = &e
            && let Some(s) =
                self.program.symbols.iter().find(|s| s.code && (s.name == *n || readable(&s.name) == *n || readable(&s.name).ends_with(&format!("::{n}"))))
        {
            return Ok(s.address);
        }
        Ok(c.addresses(&e)?.0)
    }

    /// `before` instructions, the one at `around`, and the ones behind it.
    pub fn disassembly(&self, around: u16, before: usize, count: usize) -> Result<Vec<CodeLine>> {
        self.need_memory()?;
        let read = |a: u16| self.cpu(a);
        // Reading backwards is guessing, unless a sure place comes before. Three bytes are the
        // longest instruction.
        let far = around.saturating_sub(3 * before as u16 + 3);
        let sure = (far..=around).find(|a| self.program.is_start(*a)).unwrap_or(around);
        let mut v = Vec::new();
        let unsure =
            (far..sure).find(|a| self.program.instructions_with(Range { low: *a as u32, high: sure as u32 }, read).last().is_some_and(|i| i.next() == sure));
        if let Some(from) = unsure {
            v = self.program.instructions_with(Range { low: from as u32, high: sure as u32 }, read);
        }
        v.extend(self.program.instructions_with(Range { low: sure as u32, high: around as u32 }, read));
        let skip = v.len().saturating_sub(before);
        v.drain(..skip);
        let room = v.len() + (count - before.min(count)).max(1);
        let mut a = around as u32;
        while v.len() < room && a < 0x1_0000 {
            let i = Instruction::at(a as u16, read);
            a += i.bytes().len() as u32;
            v.push(i);
        }
        let name = |a: u16| self.program.symbol_at(a).filter(|(_, n)| *n == 0).map(|(s, _)| readable(&s.name));
        Ok(v.iter()
            .map(|i| {
                let place = self.program.place(i.address, self.only_ours);
                CodeLine {
                    address: i.address,
                    bytes: i.bytes().to_vec(),
                    text: i.text(name),
                    label: name(i.address),
                    file: place.map(|p| self.program.files[p.position.file as usize].clone()),
                    line: place.map_or(0, |p| p.position.line),
                }
            })
            .collect())
    }
}
