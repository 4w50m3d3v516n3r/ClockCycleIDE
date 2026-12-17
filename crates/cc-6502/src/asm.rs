//! A small assembler, enough for the IDE's own 6502 code (the music player): the documented instructions, labels,
//! constants, `.byte`, `.word`, `.fill` and `.align`, expressions with `+ - * / & | << >>`, `<` and `>` for the low
//! and high byte, and `*` for the current address. Two passes: an operand whose value is known in the first pass and
//! below 256 uses the zero page.

use std::collections::HashMap;

use crate::{Mode, NAMES, mode};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    /// From 1.
    pub line: usize,
    pub text: String,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "line {}: {}", self.line, self.text)
    }
}

/// What came out: the bytes from `start` on, and the value of each label and constant.
#[derive(Debug, Clone)]
pub struct Program {
    pub start: u16,
    pub bytes: Vec<u8>,
    pub labels: HashMap<String, u16>,
}

impl Program {
    pub fn label(&self, name: &str) -> u16 {
        *self.labels.get(name).unwrap_or_else(|| panic!("no label {name}"))
    }
}

/// The opcode of an instruction in a mode, if there is a documented one.
fn opcode(name: &str, m: Mode) -> Option<u8> {
    (0..=255u8).find(|&op| {
        let n = &NAMES[op as usize >> 4][(op as usize & 15) * 4..][..3];
        n.eq_ignore_ascii_case(name) && n.chars().all(|c| c.is_ascii_uppercase()) && mode(op) == m
    })
}

struct Assembler {
    labels: HashMap<String, u16>,
    /// Pass 1: which operands were known and small, by line: the zero page is used for them in pass 2, too.
    zero_page: HashMap<usize, bool>,
    pass: u8,
    pc: u16,
    out: Vec<u8>,
    line: usize,
}

impl Assembler {
    fn error<T>(&self, text: impl Into<String>) -> Result<T, Error> {
        Err(Error { line: self.line, text: text.into() })
    }

    /// The value of an expression; None in pass 1 for labels that come later.
    fn value(&self, text: &str) -> Result<Option<i64>, Error> {
        let t = text.trim();
        if t.is_empty() {
            return self.error(cc_lang::t!("a value is missing"));
        }
        if let Some(rest) = t.strip_prefix('<') {
            return Ok(self.value(rest)?.map(|v| v & 0xFF));
        }
        if let Some(rest) = t.strip_prefix('>') {
            return Ok(self.value(rest)?.map(|v| (v >> 8) & 0xFF));
        }
        // The operator with the lowest precedence, from the right; not inside brackets.
        for ops in [&["|"][..], &["&"], &["<<", ">>"], &["+", "-"], &["*", "/"]] {
            let bytes = t.as_bytes();
            let mut depth = 0;
            let mut i = t.len();
            while i > 0 {
                i -= 1;
                match bytes[i] {
                    b')' => depth += 1,
                    b'(' => depth -= 1,
                    _ => {}
                }
                if depth != 0 || i == 0 {
                    continue;
                }
                for op in ops {
                    if t[i..].starts_with(op) && !(op.len() == 1 && (t[..i].ends_with('<') || t[..i].ends_with('>'))) {
                        let left = &t[..i];
                        // `-` and `*` at the beginning, or after another operator, aren't operators.
                        if left.trim().is_empty() || left.trim_end().ends_with(['+', '-', '*', '/', '&', '|', '<', '>']) {
                            continue;
                        }
                        let (a, b) = (self.value(left)?, self.value(&t[i + op.len()..])?);
                        let (Some(a), Some(b)) = (a, b) else { return Ok(None) };
                        return Ok(Some(match *op {
                            "|" => a | b,
                            "&" => a & b,
                            "<<" => a << b,
                            ">>" => a >> b,
                            "+" => a + b,
                            "-" => a - b,
                            "*" => a * b,
                            _ if b == 0 => return self.error(cc_lang::t!("division by 0")),
                            _ => a / b,
                        }));
                    }
                }
            }
        }
        if let Some(inner) = t.strip_prefix('(').and_then(|r| r.strip_suffix(')')) {
            return self.value(inner);
        }
        if let Some(rest) = t.strip_prefix('-') {
            return Ok(self.value(rest)?.map(|v| -v));
        }
        if t == "*" {
            return Ok(Some(self.pc as i64));
        }
        let number = if let Some(h) = t.strip_prefix('$') {
            i64::from_str_radix(h, 16).ok()
        } else if let Some(b) = t.strip_prefix('%') {
            i64::from_str_radix(b, 2).ok()
        } else if t.starts_with(|c: char| c.is_ascii_digit()) {
            t.parse().ok()
        } else if t.len() == 3 && t.starts_with('\'') && t.ends_with('\'') {
            Some(t.as_bytes()[1] as i64)
        } else {
            None
        };
        if let Some(n) = number {
            return Ok(Some(n));
        }
        if !t.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.') {
            return self.error(cc_lang::t!("I don't understand {t}"));
        }
        match self.labels.get(t) {
            Some(v) => Ok(Some(*v as i64)),
            None if self.pass == 1 => Ok(None),
            None => self.error(cc_lang::t!("{t} isn't there")),
        }
    }

    fn known(&self, text: &str) -> Result<i64, Error> {
        match self.value(text)? {
            Some(v) => Ok(v),
            None if self.pass == 1 => Ok(0),
            None => self.error(cc_lang::t!("{text} has no value")),
        }
    }

    fn emit(&mut self, b: u8) {
        if self.pass == 2 {
            self.out.push(b);
        }
        self.pc = self.pc.wrapping_add(1);
    }

    fn byte(&mut self, text: &str) -> Result<(), Error> {
        let v = self.known(text)?;
        if self.pass == 2 && !(-128..=255).contains(&v) {
            return self.error(cc_lang::t!("{text} is {v}, more than a byte"));
        }
        self.emit(v as u8);
        Ok(())
    }

    fn word(&mut self, text: &str) -> Result<(), Error> {
        let v = self.known(text)?;
        if self.pass == 2 && !(-32768..=65535).contains(&v) {
            return self.error(cc_lang::t!("{text} is {v}, more than a word"));
        }
        self.emit(v as u8);
        self.emit((v >> 8) as u8);
        Ok(())
    }

    fn instruction(&mut self, name: &str, operand: &str) -> Result<(), Error> {
        let o = operand.trim();
        let upper = o.to_ascii_uppercase();
        let (m, expr): (Mode, &str) = if o.is_empty() {
            (if opcode(name, Mode::Implied).is_some() { Mode::Implied } else { Mode::Accumulator }, "")
        } else if upper == "A" {
            (Mode::Accumulator, "")
        } else if let Some(v) = o.strip_prefix('#') {
            (Mode::Immediate, v)
        } else if upper.starts_with('(') && upper.ends_with(",X)") {
            (Mode::IndirectX, &o[1..o.len() - 3])
        } else if upper.starts_with('(') && upper.ends_with("),Y") {
            (Mode::IndirectY, &o[1..o.len() - 3])
        } else if o.starts_with('(') && o.ends_with(')') && opcode(name, Mode::Indirect).is_some() {
            (Mode::Indirect, &o[1..o.len() - 1])
        } else if let Some(e) = upper.strip_suffix(",X").map(|_| &o[..o.len() - 2]) {
            (Mode::AbsoluteX, e)
        } else if let Some(e) = upper.strip_suffix(",Y").map(|_| &o[..o.len() - 2]) {
            (Mode::AbsoluteY, e)
        } else if opcode(name, Mode::Relative).is_some() {
            (Mode::Relative, o)
        } else {
            (Mode::Absolute, o)
        };
        // The zero page, where it is possible and the value small and known in pass 1.
        let small = |a: &mut Assembler| -> Result<bool, Error> {
            if a.pass == 1 {
                let s = matches!(a.value(expr)?, Some(v) if (0..256).contains(&v));
                a.zero_page.insert(a.line, s);
                Ok(s)
            } else {
                Ok(a.zero_page[&a.line])
            }
        };
        let m = match m {
            Mode::Absolute if opcode(name, Mode::ZeroPage).is_some() && small(self)? => Mode::ZeroPage,
            Mode::AbsoluteX if opcode(name, Mode::ZeroPageX).is_some() && small(self)? => Mode::ZeroPageX,
            Mode::AbsoluteY if opcode(name, Mode::ZeroPageY).is_some() && small(self)? => Mode::ZeroPageY,
            m => m,
        };
        let Some(op) = opcode(name, m) else { return self.error(cc_lang::t!("{name} has no such mode ({m:?})")) };
        self.emit(op);
        match m.size() {
            1 => {}
            2 if m == Mode::Relative => {
                let to = self.known(expr)?;
                let from = self.pc as i64 + 1;
                let d = to - from;
                if self.pass == 2 && !(-128..=127).contains(&d) {
                    return self.error(cc_lang::t!("the branch to {expr} is {d} bytes, too far"));
                }
                self.emit(d as u8);
            }
            2 => self.byte(expr)?,
            _ => self.word(expr)?,
        }
        Ok(())
    }

    fn line(&mut self, raw: &str) -> Result<(), Error> {
        let mut text = raw;
        // A comment begins with `;`, outside of quotes.
        if let Some(i) = text.find(';').filter(|&i| !text[..i].contains('\'') || text[..i].matches('\'').count().is_multiple_of(2)) {
            text = &text[..i];
        }
        let mut text = text.trim();
        // Labels: `name:`.
        while let Some(i) = text.find(':') {
            let name = text[..i].trim();
            if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.') {
                break;
            }
            self.define(name, self.pc as i64)?;
            text = text[i + 1..].trim();
        }
        if text.is_empty() {
            return Ok(());
        }
        // Constants: `name = value`.
        if let Some((name, v)) = text.split_once('=')
            && name.trim().chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            let v = self.known(v)?;
            return self.define(name.trim(), v);
        }
        let (word, rest) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
        match word.to_ascii_lowercase().as_str() {
            ".byte" | ".word" => {
                for part in split(rest) {
                    if let Some(s) = part.strip_prefix('"').and_then(|p| p.strip_suffix('"')) {
                        for b in s.bytes() {
                            self.emit(b);
                        }
                    } else if word.eq_ignore_ascii_case(".byte") {
                        self.byte(part)?;
                    } else {
                        self.word(part)?;
                    }
                }
                Ok(())
            }
            ".fill" => {
                let parts = split(rest);
                let n = self.known(parts.first().copied().unwrap_or(""))?;
                let v = parts.get(1).map(|p| self.known(p)).transpose()?.unwrap_or(0);
                for _ in 0..n {
                    self.emit(v as u8);
                }
                Ok(())
            }
            ".align" => {
                let n = self.known(rest)?.max(1) as u16;
                while !self.pc.is_multiple_of(n) {
                    self.emit(0);
                }
                Ok(())
            }
            w if w.len() == 3 => self.instruction(w, rest),
            _ => self.error(cc_lang::t!("I don't know {word}")),
        }
    }

    fn define(&mut self, name: &str, v: i64) -> Result<(), Error> {
        if self.pass == 1 && self.labels.contains_key(name) {
            return self.error(cc_lang::t!("{name} is there twice"));
        }
        self.labels.insert(name.into(), v as u16);
        Ok(())
    }
}

/// Parts separated by commas, outside of quotes.
fn split(text: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let (mut start, mut quoted) = (0, false);
    for (i, c) in text.char_indices() {
        match c {
            '"' => quoted = !quoted,
            ',' if !quoted => {
                parts.push(text[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    if !text[start..].trim().is_empty() {
        parts.push(text[start..].trim());
    }
    parts
}

/// Assembles `source` for the address `start`. `defined` are constants from outside, such as where data begins.
pub fn assemble(source: &str, start: u16, defined: &[(&str, u16)]) -> Result<Program, Error> {
    let mut a = Assembler { labels: HashMap::new(), zero_page: HashMap::new(), pass: 1, pc: start, out: Vec::new(), line: 0 };
    for (n, v) in defined {
        a.labels.insert((*n).into(), *v);
    }
    for pass in [1, 2] {
        a.pass = pass;
        a.pc = start;
        for (i, l) in source.lines().enumerate() {
            a.line = i + 1;
            a.line(l)?;
        }
    }
    Ok(Program { start, bytes: a.out, labels: a.labels })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instructions_and_modes() {
        let p = assemble(
            "zp = $fb\nstart:  lda #$0e\n  sta $d020\n  lda (zp),y\n  sta zp\n  ldx table,y\n  jmp (vector)\n  asl\n  rol a\nloop: dex\n  bne loop\n  rts\ntable: .byte 1, <start, >start, \"AB\"\nvector: .word start, *",
            0x1000,
            &[],
        )
        .unwrap();
        assert_eq!(
            p.bytes,
            [
                0xA9, 0x0E, 0x8D, 0x20, 0xD0, 0xB1, 0xFB, 0x85, 0xFB, 0xBE, 0x15, 0x10, 0x6C, 0x1A, 0x10, 0x0A, 0x2A, 0xCA, 0xD0, 0xFD, 0x60, 0x01, 0x00, 0x10,
                0x41, 0x42, 0x00, 0x10, 0x1C, 0x10
            ]
        );
        assert_eq!(p.label("loop"), 0x1011);
    }

    #[test]
    fn expressions() {
        let p = assemble("a = 3\nb = a * 4 + 1\nc = (b - 1) / 2 | $100\n .byte b, <c, >c, -1, a << 2, %101", 0, &[("d", 7)]).unwrap();
        assert_eq!(p.bytes, [13, 6, 1, 0xFF, 12, 5]);
        assert_eq!(p.label("d"), 7);
    }

    #[test]
    fn mistakes_have_their_line() {
        let e = assemble("  lda #1\n  ldx (2),y\n", 0, &[]).unwrap_err();
        assert_eq!(e.line, 2);
        assert_eq!(assemble("  bne far\n .fill 200\nfar: rts", 0, &[]).unwrap_err().line, 1);
        assert_eq!(assemble("  jmp nowhere", 0, &[]).unwrap_err().text, "nowhere isn't there");
    }

    #[test]
    fn forward_labels_stay_absolute() {
        // `later` isn't known in pass 1: absolute, also when it turns out small.
        let p = assemble("  lda later\nlater = $10\n  lda later", 0, &[]).unwrap();
        assert_eq!(p.bytes, [0xAD, 0x10, 0x00, 0xA5, 0x10]);
    }
}
