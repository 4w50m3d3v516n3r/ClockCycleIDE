//! How many cycles each line of a `.s` file takes: for the editor's margin, where cycle-exact code is
//! written. The syntax is that of llvm-mos (the SDK's assembly): `lda #$00`, `sta mos16(table),x`,
//! `bne .Lloop`, `; comments`, labels with a colon.
//!
//! What a line can't say is decided as the assembler does: an address is in the zero page if it is a
//! number below 256, one of llvm-mos' registers (`__rc0` ...), `mos8(...)`, a name declared with
//! `.zeropage`, a label in a section whose name begins with `.zp`, or a constant of this file or of a file it
//! includes that is one of those, also plus or minus a number (`LEN = __rc8`, `sta LEN+1`). Everything else is
//! an absolute address. An address from a macro's argument (`lda \from`) can be either: such a line shows nothing.

use std::collections::{HashMap, HashSet};

use crate::cpu::{CYCLES, reads_only};
use crate::{Mode, NAMES, mode};

/// The cycles of one instruction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cycles {
    /// Without a branch taken or a page crossed.
    pub least: u8,
    pub kind: Kind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Always the same.
    Fixed,
    /// One more when the index crosses a page: `lda table,x`.
    PageCross,
    /// A branch: one more when it is taken, another when it goes to another page.
    Branch,
}

impl Cycles {
    /// The most it can take.
    pub fn most(&self) -> u8 {
        match self.kind {
            Kind::Fixed => self.least,
            Kind::PageCross => self.least + 1,
            Kind::Branch => self.least + 2,
        }
    }
}

impl std::fmt::Display for Cycles {
    /// As the SDK's comments write them: `4`, `4+` (a page crossed), `2/3` (a branch).
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.kind {
            Kind::Fixed => write!(f, "{}", self.least),
            Kind::PageCross => write!(f, "{}+", self.least),
            Kind::Branch => write!(f, "{}/{}", self.least, self.least + 1),
        }
    }
}

const BRANCHES: [&str; 8] = ["bpl", "bmi", "bvc", "bvs", "bcc", "bcs", "bne", "beq"];

/// The cycles of each line; None where there is no instruction.
pub fn of_lines(text: &str) -> Vec<Option<Cycles>> {
    of_lines_with(text, &|_| None)
}

/// As [`of_lines`], with the constants of the files that the text includes. `included` gives a file's text
/// by the name in its `.include` line, also for the files those include, or None (a file the build makes,
/// say: its names stay unknown). The file's own constants come last and win.
pub fn of_lines_with(text: &str, included: &dyn Fn(&str) -> Option<String>) -> Vec<Option<Cycles>> {
    let mut found = Constants::new();
    gather(text, included, &mut found, &mut HashSet::new(), 0);
    text.lines().map(|l| of_line(l, &found)).collect()
}

/// The names in a text's `.include "…"` lines, as written.
pub fn includes(text: &str) -> Vec<String> {
    let name = |l: &str| {
        let rest = l.split(';').next()?.trim().strip_prefix(".include")?.trim_start();
        Some(rest.strip_prefix('"')?.split_once('"')?.0.to_string())
    };
    text.lines().filter_map(name).collect()
}

fn gather(text: &str, included: &dyn Fn(&str) -> Option<String>, found: &mut Constants, seen: &mut HashSet<String>, depth: u8) {
    if depth < 8 {
        for name in includes(text) {
            if seen.insert(name.clone())
                && let Some(t) = included(&name)
            {
                gather(&t, included, found, seen, depth + 1);
            }
        }
    }
    found.extend(constants(text));
}

/// The values of `name = value`, `.set name, value` and `.equ name, value`, as written; names in the
/// zero page as `__zp`.
fn constants(text: &str) -> HashMap<String, String> {
    let mut found = HashMap::new();
    let mut zero_page_section = false;
    for line in text.lines() {
        let whole = line.split(';').next().unwrap_or("").trim();
        if let Some(rest) = whole.strip_prefix(".section") {
            zero_page_section = rest.trim_start().starts_with(".zp");
        } else if [".text", ".data", ".bss", ".rodata"].contains(&whole) {
            zero_page_section = false;
        }
        if let Some(names) = whole.strip_prefix(".zeropage") {
            for name in names.split(',').map(str::trim).filter(|n| !n.is_empty()) {
                found.insert(name.to_ascii_lowercase(), "__zp".to_string());
            }
            continue;
        }
        if zero_page_section
            && let Some((label, _)) = whole.split_once(':')
            && !label.is_empty()
            && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.')
        {
            found.insert(label.to_ascii_lowercase(), "__zp".to_string());
        }
        let code = code(line);
        let pair = if let Some((name, value)) = code.split_once('=') {
            Some((name.trim(), value.trim()))
        } else {
            let rest = code.strip_prefix(".set").or_else(|| code.strip_prefix(".equ"));
            rest.and_then(|r| r.split_once(',')).map(|(n, v)| (n.trim(), v.trim()))
        };
        if let Some((name, value)) = pair
            && !name.is_empty()
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.')
        {
            found.insert(name.to_ascii_lowercase(), value.to_ascii_lowercase().replace(char::is_whitespace, ""));
        }
    }
    found
}

/// The line without its comment and its label.
fn code(line: &str) -> &str {
    let line = line.split(';').next().unwrap_or("").trim();
    match line.split_once(':') {
        // A label first; `::` doesn't occur in this syntax.
        Some((label, rest)) if !label.contains(char::is_whitespace) && !label.contains('(') => rest.trim(),
        _ => line,
    }
}

/// `$12`, `0x12`, `%101`, `18`.
fn number(s: &str) -> Option<u32> {
    let s = s.trim();
    if let Some(h) = s.strip_prefix('$').or_else(|| s.strip_prefix("0x")) {
        u32::from_str_radix(h, 16).ok()
    } else if let Some(b) = s.strip_prefix('%').or_else(|| s.strip_prefix("0b")) {
        u32::from_str_radix(b, 2).ok()
    } else {
        s.parse().ok()
    }
}

type Constants = HashMap<String, String>;

/// What an address expression is, as far as the zero page goes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Value {
    Number(i64),
    /// A register of llvm-mos, or `mos8(...)`: in the zero page, whatever its number.
    ZeroPage,
    Unknown,
}

/// Sums and differences of numbers, registers and constants; anything else is Unknown.
fn value(expr: &str, constants: &Constants, depth: u8) -> Value {
    if depth > 8 || expr.is_empty() {
        return Value::Unknown;
    }
    if expr.starts_with("mos8(") && expr.ends_with(')') {
        return Value::ZeroPage;
    }
    let mut total = Value::Number(0);
    let mut sign = 1;
    let mut rest = expr;
    loop {
        let end = rest.find(['+', '-']).filter(|&i| i > 0).unwrap_or(rest.len());
        let term = &rest[..end];
        let v = if let Some(n) = number(term) {
            Value::Number(n as i64)
        } else if term.starts_with("__rc") || term.starts_with("__zp") {
            Value::ZeroPage
        } else if let Some(c) = constants.get(term) {
            value(c, constants, depth + 1)
        } else {
            Value::Unknown
        };
        total = match (total, v) {
            (Value::Number(a), Value::Number(b)) => Value::Number(a + sign * b),
            // A register and a small offset: still the zero page.
            (Value::ZeroPage, Value::Number(_)) | (Value::Number(_), Value::ZeroPage) => Value::ZeroPage,
            _ => return Value::Unknown,
        };
        if end == rest.len() {
            return total;
        }
        sign = if rest[end..].starts_with('-') { -1 } else { 1 };
        rest = &rest[end + 1..];
    }
}

fn of_line(line: &str, constants: &Constants) -> Option<Cycles> {
    let code = code(line);
    if code.is_empty() || code.starts_with('.') || code.contains('=') {
        return None;
    }
    let (name, operand) = match code.split_once(char::is_whitespace) {
        Some((n, o)) => (n, o.trim()),
        None => (code, ""),
    };
    let name = name.to_ascii_lowercase();
    if name.len() != 3 || (operand.contains('\\') && !operand.starts_with('#')) {
        return None;
    }
    let m = mode_of(&name, operand, constants);
    let op = opcode(&name, m).or_else(|| match m {
        // No zero page form: the absolute one.
        Mode::ZeroPage => opcode(&name, Mode::Absolute),
        Mode::ZeroPageX => opcode(&name, Mode::AbsoluteX),
        Mode::ZeroPageY => opcode(&name, Mode::AbsoluteY),
        Mode::Implied => opcode(&name, Mode::Accumulator),
        _ => None,
    })?;
    let least = CYCLES[op as usize];
    let kind = match mode(op) {
        Mode::Relative => Kind::Branch,
        Mode::AbsoluteX | Mode::AbsoluteY | Mode::IndirectY if reads_only(name_of(op)) => Kind::PageCross,
        _ => Kind::Fixed,
    };
    Some(Cycles { least, kind })
}

fn name_of(op: u8) -> &'static str {
    &NAMES[op as usize >> 4][(op as usize & 15) * 4..][..3]
}

/// The documented instruction first, then an undocumented one.
fn opcode(name: &str, m: Mode) -> Option<u8> {
    let find = |documented: bool| {
        (0..=255u8).find(|&op| {
            let n = name_of(op);
            n.eq_ignore_ascii_case(name) && n.chars().all(|c| c.is_ascii_uppercase()) == documented && mode(op) == m
        })
    };
    find(true).or_else(|| find(false))
}

fn mode_of(name: &str, operand: &str, constants: &Constants) -> Mode {
    let o: String = operand.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_ascii_lowercase();
    if BRANCHES.contains(&name) {
        return Mode::Relative;
    }
    if o.is_empty() {
        return Mode::Implied;
    }
    if o == "a" {
        return Mode::Accumulator;
    }
    if o.starts_with('#') {
        return Mode::Immediate;
    }
    if o.starts_with('(') {
        if o.ends_with(",x)") {
            return Mode::IndirectX;
        }
        if o.ends_with("),y") {
            return Mode::IndirectY;
        }
        // `(a)` alone is JMP's; an expression in brackets with an index after it is not indirect.
        if o.ends_with(')') && !o.contains("),") {
            return if name == "jmp" { Mode::Indirect } else { address(&o, constants) };
        }
    }
    if let Some(base) = o.strip_suffix(",x") {
        return if address(base, constants) == Mode::ZeroPage { Mode::ZeroPageX } else { Mode::AbsoluteX };
    }
    if let Some(base) = o.strip_suffix(",y") {
        return if address(base, constants) == Mode::ZeroPage { Mode::ZeroPageY } else { Mode::AbsoluteY };
    }
    address(&o, constants)
}

/// ZeroPage or Absolute, for an address without an index.
fn address(o: &str, constants: &Constants) -> Mode {
    let zero = match value(o, constants, 0) {
        Value::ZeroPage => true,
        Value::Number(n) => (0..256).contains(&n),
        Value::Unknown => false,
    };
    if zero { Mode::ZeroPage } else { Mode::Absolute }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown(text: &str) -> Vec<String> {
        of_lines(text).iter().map(|c| c.map(|c| c.to_string()).unwrap_or_default()).collect()
    }

    #[test]
    fn as_the_sdk_comments_count() {
        // Lines as the SDK writes them, with the counts in their comments.
        let text = "        sta     __rc6           ; 3
        ldx     __rc6           ; 3
        beq     .Lafter         ; 2/3
        lda     __rc2           ; 3
        sec                     ; 2
        sbc     #8              ; 2
        jsr     .Lnew_is_l      ; 24
        rts                     ; 6
        asl     a               ; 2
        rol     __rc11          ; 5";
        let want: Vec<String> = text.lines().map(|l| l.split(';').nth(1).unwrap().trim().to_string()).collect();
        let mut got = shown(text);
        // A call counts as its JSR: what happens there is another line's.
        got[6] = "24".into();
        assert_eq!(got, want);
        assert_eq!(shown("jsr .Lnew_is_l")[0], "6");
    }

    #[test]
    fn modes_from_the_text() {
        let text = "start:  lda #$00
        sta $d020
        sta $10
        lda table,x
        lda $10,x
        lda (__rc2),y
        sta (__rc2),y
        ldx __rc4,y
        jmp (vector)
        inc mos16(counter)
        inc mos8(counter)
        lsr
        .byte 1, 2
        ; only a comment

LIMIT = $20
        lda LIMIT
        lda limit2
LEN = __rc8
AT = LEN
        sta LEN+1
        inc AT
        lda AT-1,x
        lda mos16(LEN)
        .zeropage ptr
        lda ptr
        .section .zp.bss.mine,\"aw\",@nobits
here:   .zero 2
        .text
        inc here+1
        lda \\from
        lda #\\n";
        let got = shown(text);
        assert_eq!(
            got,
            [
                "2", "4", "3", "4+", "4", "5+", "6", "4", "5", "6", "5", "2", "", "", "", "", "3", "4", "", "", "3", "5", "4", "4", "", "3", "", "", "", "5",
                "", "2"
            ]
        );
    }

    #[test]
    fn names_from_an_included_file() {
        // As the SDK's RAM disk drive: the KERNAL's variables in drive.inc beside it, a file the build makes
        // (imag.inc) that isn't there, and a name of the file's own that wins.
        let text = "        .include \"imag.inc\"
        .include \"drive.inc\"   ; the names
        .set    fa, $1234
        lda     la
        lda     fa
        sta     status";
        let included = |name: &str| (name == "drive.inc").then(|| ".set la, $b8\n.include \"more.inc\"\n.set fa, $ba".to_string());
        let more = |name: &str| if name == "more.inc" { Some("status = $90".to_string()) } else { included(name) };
        assert_eq!(includes(text), ["imag.inc", "drive.inc"]);
        let got: Vec<String> = of_lines_with(text, &more).iter().map(|c| c.map(|c| c.to_string()).unwrap_or_default()).collect();
        assert_eq!(got[3..], ["3", "4", "3"]);
        // Without them, absolute.
        assert_eq!(shown(text)[3..], ["4", "4", "4"]);
    }

    #[test]
    fn a_sum_has_a_range() {
        let c = of_lines("bne x\nlda t,y\nnop");
        let least: u32 = c.iter().flatten().map(|c| c.least as u32).sum();
        let most: u32 = c.iter().flatten().map(|c| c.most() as u32).sum();
        assert_eq!((least, most), (8, 11));
    }

    #[test]
    fn undocumented_ones() {
        assert_eq!(shown("lax $10\nsax $1234"), ["3", "4"]);
    }
}
