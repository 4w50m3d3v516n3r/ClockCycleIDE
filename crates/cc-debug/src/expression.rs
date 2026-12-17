//! What people write into the Watch window and into the conditions of breakpoints: Rust's way of
//! naming things, and the C64's way of writing numbers.
//!
//! `player.lives == 0`, `LEVEL > 3 && A == $41`, `[$D012]`, `buffer[2]`, `*pointer`

use cc_dwarf::value::{Found, Machine, Value};
use cc_dwarf::{Program, ScopeId, TypeId, TypeKind};

use crate::target::{Registers, Result, wrong};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reg {
    A,
    X,
    Y,
    Sp,
    Pc,
    Flags,
    Line,
    Cycle,
}

/// Name here, and in VICE's conditions.
const REGISTERS: [(&str, Reg, &str); 8] = [
    ("A", Reg::A, "A"),
    ("X", Reg::X, "X"),
    ("Y", Reg::Y, "Y"),
    ("SP", Reg::Sp, "SP"),
    ("PC", Reg::Pc, "PC"),
    ("FLAGS", Reg::Flags, "FL"),
    ("LINE", Reg::Line, "RL"),
    ("CYCLE", Reg::Cycle, "CY"),
];

/// Stronger ones have higher numbers, as in Rust.
const OPERATORS: [(&str, u8); 18] = [
    ("||", 1),
    ("&&", 2),
    ("==", 3),
    ("!=", 3),
    ("<=", 3),
    (">=", 3),
    ("<<", 7),
    (">>", 7),
    ("<", 3),
    (">", 3),
    ("|", 4),
    ("^", 5),
    ("&", 6),
    ("+", 8),
    ("-", 8),
    ("*", 9),
    ("/", 9),
    ("%", 9),
];

#[derive(Clone, Debug, PartialEq)]
pub enum Expression {
    Number(i128),
    Register(Reg),
    Name(String),
    /// `[address]`: the byte there.
    Memory(Box<Expression>),
    Field(Box<Expression>, String),
    Index(Box<Expression>, Box<Expression>),
    /// `*`, `-`, `!`
    Unary(char, Box<Expression>),
    Binary(&'static str, Box<Expression>, Box<Expression>),
}

struct Parser<'a> {
    rest: &'a str,
}

impl<'a> Parser<'a> {
    fn skip(&mut self) {
        self.rest = self.rest.trim_start();
    }

    fn eat(&mut self, t: &str) -> bool {
        self.skip();
        match self.rest.strip_prefix(t) {
            Some(r) => {
                self.rest = r;
                true
            }
            None => false,
        }
    }

    fn word(&mut self) -> &'a str {
        let n = self.rest.find(|c: char| !c.is_alphanumeric() && c != '_').unwrap_or(self.rest.len());
        let (w, r) = self.rest.split_at(n);
        self.rest = r;
        w
    }

    fn binary(&mut self, weakest: u8) -> Result<Expression> {
        let mut left = self.unary()?;
        loop {
            self.skip();
            let Some((op, strength)) = OPERATORS.iter().find(|(o, _)| self.rest.starts_with(o)) else { return Ok(left) };
            if *strength < weakest {
                return Ok(left);
            }
            self.rest = &self.rest[op.len()..];
            let right = self.binary(strength + 1)?;
            left = Expression::Binary(op, Box::new(left), Box::new(right));
        }
    }

    fn unary(&mut self) -> Result<Expression> {
        self.skip();
        for c in ['*', '-', '!'] {
            if self.eat(&c.to_string()) {
                return Ok(Expression::Unary(c, Box::new(self.unary()?)));
            }
        }
        let mut e = self.simple()?;
        loop {
            if self.rest.starts_with("..") {
                return Ok(e);
            }
            if self.eat(".") {
                self.skip();
                let name = self.word();
                if name.is_empty() {
                    return wrong(cc_lang::t!("behind the dot there must be the name of a field"));
                }
                e = Expression::Field(Box::new(e), name.into());
            } else if self.rest.starts_with('[') {
                self.rest = &self.rest[1..];
                let i = self.binary(0)?;
                self.close(']')?;
                e = Expression::Index(Box::new(e), Box::new(i));
            } else {
                return Ok(e);
            }
        }
    }

    fn close(&mut self, c: char) -> Result<()> {
        if self.eat(&c.to_string()) { Ok(()) } else { wrong(cc_lang::t!("a {c} is missing")) }
    }

    fn number(&mut self, digits: &str, base: u32) -> Result<Expression> {
        match i128::from_str_radix(&digits.replace('_', ""), base) {
            Ok(n) => Ok(Expression::Number(n)),
            Err(_) => wrong(cc_lang::t!("\"{digits}\" is no number")),
        }
    }

    fn simple(&mut self) -> Result<Expression> {
        self.skip();
        if self.eat("(") {
            let e = self.binary(0)?;
            self.close(')')?;
            return Ok(e);
        }
        if self.eat("[") {
            let e = self.binary(0)?;
            self.close(']')?;
            return Ok(Expression::Memory(Box::new(e)));
        }
        if let Some(r) = self.rest.strip_prefix('$') {
            self.rest = r;
            let w = self.word();
            return self.number(w, 16);
        }
        if let Some(r) = self.rest.strip_prefix('%') {
            self.rest = r;
            let w = self.word();
            return self.number(w, 2);
        }
        if let Some(r) = self.rest.strip_prefix('\'') {
            let mut c = r.chars();
            if let (Some(x), Some('\'')) = (c.next(), c.next()) {
                self.rest = c.as_str();
                return Ok(Expression::Number(x as i128));
            }
            return wrong(cc_lang::t!("a character is written like 'a'"));
        }
        let w = self.word();
        if w.starts_with(|c: char| c.is_ascii_digit()) {
            return match (w.strip_prefix("0x"), w.strip_prefix("0b")) {
                (Some(h), _) => self.number(h, 16),
                (_, Some(b)) => self.number(b, 2),
                _ => self.number(w, 10),
            };
        }
        let mut name = w.to_string();
        while self.rest.starts_with("::") {
            self.rest = &self.rest[2..];
            name = format!("{name}::{}", self.word());
        }
        match name.as_str() {
            "" if self.rest.is_empty() => wrong(cc_lang::t!("there is something missing at the end")),
            "" => wrong(cc_lang::t!("\"{}\" doesn't belong here", self.rest.chars().next().unwrap_or(' '))),
            "true" => Ok(Expression::Number(1)),
            "false" => Ok(Expression::Number(0)),
            n => Ok(REGISTERS.iter().find(|r| r.0 == n).map_or_else(|| Expression::Name(name.clone()), |r| Expression::Register(r.1))),
        }
    }
}

pub fn parse(text: &str) -> Result<Expression> {
    let mut p = Parser { rest: text };
    let e = p.binary(0)?;
    p.skip();
    match p.rest.chars().next() {
        None => Ok(e),
        Some('=') => wrong(cc_lang::t!("a comparison is written ==, not =")),
        Some(c) => wrong(cc_lang::t!("\"{c}\" doesn't belong here")),
    }
}

/// A result: a mere number, something that has a type, or bytes without one, behind a name from
/// assembly.
#[derive(Clone, Debug, PartialEq)]
pub enum Operand {
    Number(i128),
    Typed(TypeId, Value),
    Raw(Value),
}

/// The stopped program, seen from one function.
pub struct Context<'a> {
    pub program: &'a Program,
    pub machine: &'a dyn Machine,
    pub registers: Registers,
    /// The function whose variables count, if one was chosen.
    pub frame: Option<ScopeId>,
}

impl Context<'_> {
    pub fn evaluate(&self, e: &Expression) -> Result<Operand> {
        Ok(match e {
            Expression::Number(n) => Operand::Number(*n),
            Expression::Register(r) => Operand::Number(self.register(*r)),
            Expression::Name(n) => self.name(n)?,
            Expression::Memory(a) => Operand::Raw(Value::in_memory(self.machine, self.number(a)? as u16, 1)),
            Expression::Field(of, name) => self.field(of, name)?,
            Expression::Index(of, i) => {
                let (kind, v) = self.typed(of)?;
                let i = self.number(i)?;
                match self.program.kind(kind).kind {
                    TypeKind::Array { of, count } if (0..count as i128).contains(&i) => {
                        let size = self.program.kind(of).size;
                        Operand::Typed(of, v.part(i as u32 * size, size))
                    }
                    TypeKind::Array { count, .. } => return wrong(cc_lang::t!("there are only the elements 0 to {}", count as i64 - 1)),
                    TypeKind::Pointer(Some(to)) => self.behind(to, v.unsigned(), i)?,
                    _ => match self.slice(kind, &v) {
                        Some((of, at, n)) if (0..n as i128).contains(&i) => self.behind(of, Some(at), i)?,
                        Some((.., n)) => return wrong(cc_lang::t!("there are only the elements 0 to {}", n as i64 - 1)),
                        None => return wrong(cc_lang::t!("only arrays, slices and pointers have elements")),
                    },
                }
            }
            Expression::Unary('*', of) => {
                let (kind, v) = self.typed(of)?;
                match self.program.kind(kind).kind {
                    TypeKind::Pointer(Some(to)) => self.behind(to, v.unsigned(), 0)?,
                    _ => return wrong(cc_lang::t!("only a pointer or a reference can have a * in front")),
                }
            }
            Expression::Unary(op, of) => {
                let n = self.number(of)?;
                Operand::Number(if *op == '-' { -n } else { (n == 0) as i128 })
            }
            Expression::Binary(op, a, b) => Operand::Number(self.binary(op, a, b)?),
        })
    }

    pub fn is_true(&self, e: &Expression) -> Result<bool> {
        Ok(self.number(e)? != 0)
    }

    fn register(&self, r: Reg) -> i128 {
        let v = &self.registers;
        match r {
            Reg::A => v.a as i128,
            Reg::X => v.x as i128,
            Reg::Y => v.y as i128,
            Reg::Sp => v.sp as i128,
            Reg::Pc => v.pc as i128,
            Reg::Flags => v.flags as i128,
            Reg::Line => v.line as i128,
            Reg::Cycle => v.cycle as i128,
        }
    }

    fn binary(&self, op: &str, a: &Expression, b: &Expression) -> Result<i128> {
        if op == "&&" || op == "||" {
            let first = self.is_true(a)?;
            return Ok(if first == (op == "||") { first } else { self.is_true(b)? } as i128);
        }
        // `direction == Left`, as in Rust without the enum's name.
        if op == "==" || op == "!=" {
            for (x, y) in [(a, b), (b, a)] {
                if let (Expression::Name(n), Ok(Operand::Typed(k, v))) = (y, self.evaluate(x))
                    && self.name(n).is_err()
                    && let Some(is) = self.program.variant_name(k, &v)
                {
                    return Ok(((n.rsplit("::").next() == Some(is.as_str())) == (op == "==")) as i128);
                }
            }
        }
        let (x, y) = (self.number(a)?, self.number(b)?);
        let is = |b: bool| Some(b as i128);
        let r = match op {
            "==" => is(x == y),
            "!=" => is(x != y),
            "<" => is(x < y),
            ">" => is(x > y),
            "<=" => is(x <= y),
            ">=" => is(x >= y),
            "+" => x.checked_add(y),
            "-" => x.checked_sub(y),
            "*" => x.checked_mul(y),
            "/" => x.checked_div(y),
            "%" => x.checked_rem(y),
            "&" => Some(x & y),
            "|" => Some(x | y),
            "^" => Some(x ^ y),
            "<<" => u32::try_from(y).ok().and_then(|y| x.checked_shl(y)),
            _ => u32::try_from(y).ok().and_then(|y| x.checked_shr(y)),
        };
        r.map_or_else(|| wrong(cc_lang::t!("the result is no number")), Ok)
    }

    fn name(&self, n: &str) -> Result<Operand> {
        let p = self.program;
        if let Some(f) = self.frame
            && let Some(v) = p.variables(self.registers.pc, f).into_iter().find(|v| v.name == n)
        {
            return match (p.find(v, self.registers.pc, self.machine), v.kind) {
                (Found::Value(value), Some(k)) => Ok(Operand::Typed(k, value)),
                (Found::Value(value), None) => Ok(Operand::Raw(value)),
                (Found::NotHere, _) => wrong(cc_lang::t!("{n} has no value at this place")),
                (Found::Gone, _) => wrong(cc_lang::t!("the compiler has optimised {n} out")),
            };
        }
        // The shortest way to write a static is its name; with modules if there are several.
        let mut all = p.statics.iter().filter(|v| v.name == n || v.name.strip_suffix(n).is_some_and(|m| m.ends_with("::")));
        if let Some(v) = all.next() {
            return match (p.find(v, self.registers.pc, self.machine), v.kind) {
                (Found::Value(value), Some(k)) => Ok(Operand::Typed(k, value)),
                _ => wrong(cc_lang::t!("{n} has no value")),
            };
        }
        match p.symbol(n) {
            Some(s) => Ok(Operand::Raw(Value::in_memory(self.machine, s.address, 1))),
            None => wrong(cc_lang::t!("there is no {n} here")),
        }
    }

    fn behind(&self, kind: TypeId, at: Option<u128>, i: i128) -> Result<Operand> {
        let Some(at) = at else { return wrong(cc_lang::t!("the pointer was optimised out")) };
        let size = self.program.kind(kind).size;
        Ok(Operand::Typed(kind, Value::in_memory(self.machine, (at as i128 + i * size as i128) as u16, size)))
    }

    /// A slice is a pointer and a length.
    fn slice(&self, kind: TypeId, v: &Value) -> Option<(TypeId, u128, u128)> {
        let c = self.program.children(kind, v, self.machine);
        let [data, length] = &c[..] else { return None };
        if data.name != "data_ptr" {
            return None;
        }
        let TypeKind::Pointer(Some(of)) = self.program.kind(data.kind).kind else { return None };
        Some((of, data.value.unsigned()?, length.value.unsigned()?))
    }

    fn typed(&self, e: &Expression) -> Result<(TypeId, Value)> {
        match self.evaluate(e)? {
            Operand::Typed(k, v) => Ok((k, v)),
            _ => wrong(cc_lang::t!("this has no type, so there is nothing inside of it")),
        }
    }

    fn field(&self, of: &Expression, name: &str) -> Result<Operand> {
        let (mut kind, mut v) = self.typed(of)?;
        // As in Rust: a reference in front makes no difference.
        while let TypeKind::Pointer(Some(to)) = self.program.kind(kind).kind {
            let Operand::Typed(k, inner) = self.behind(to, v.unsigned(), 0)? else { break };
            (kind, v) = (k, inner);
        }
        match self.program.children(kind, &v, self.machine).into_iter().find(|c| c.name == name) {
            Some(c) => Ok(Operand::Typed(c.kind, c.value)),
            None => wrong(cc_lang::t!("{} has no field {name}", self.program.kind(kind).name)),
        }
    }

    pub fn number(&self, e: &Expression) -> Result<i128> {
        match self.evaluate(e)? {
            Operand::Number(n) => Ok(n),
            Operand::Raw(v) => v.unsigned().map_or_else(|| wrong(cc_lang::t!("it has no value here")), |n| Ok(n as i128)),
            Operand::Typed(k, v) => self.program.as_number(k, &v).map_or_else(|| wrong(cc_lang::t!("a {} is no number", self.program.kind(k).name)), Ok),
        }
    }

    /// Where something is in the memory: first and last address.
    pub fn addresses(&self, e: &Expression) -> Result<(u16, u16)> {
        let (at, size) = match self.evaluate(e)? {
            Operand::Number(n) => (u16::try_from(n).ok(), 1),
            Operand::Raw(v) => (v.address, 1),
            Operand::Typed(_, v) => (v.address, v.bytes.len()),
        };
        match at {
            Some(a) if size > 0 => Ok((a, a.saturating_add((size - 1) as u16))),
            Some(_) => wrong(cc_lang::t!("it takes no memory")),
            None => wrong(cc_lang::t!("it isn't in the memory")),
        }
    }
}

impl Expression {
    /// The same for VICE, if VICE can decide it alone, which is faster. VICE knows registers,
    /// numbers and bytes in the memory.
    pub fn for_vice(&self) -> Option<String> {
        fn value(e: &Expression) -> Option<String> {
            match e {
                Expression::Number(n) => u16::try_from(*n).ok().map(|n| format!("${n:x}")),
                Expression::Register(r) => REGISTERS.iter().find(|x| x.1 == *r).map(|x| x.2.to_string()),
                Expression::Memory(a) => match **a {
                    Expression::Number(n) => u16::try_from(n).ok().map(|n| format!("@cpu:${n:04x}")),
                    _ => None,
                },
                _ => None,
            }
        }
        let Expression::Binary(op, a, b) = self else { return None };
        match *op {
            "&&" | "||" => Some(format!("({} {op} {})", a.for_vice()?, b.for_vice()?)),
            "==" | "!=" | "<" | ">" | "<=" | ">=" => Some(format!("({} {op} {})", value(a)?, value(b)?)),
            _ => None,
        }
    }

    /// Does it need the variables of a function?
    pub fn names(&self) -> Vec<&str> {
        match self {
            Expression::Name(n) => vec![n],
            Expression::Memory(a) | Expression::Field(a, _) | Expression::Unary(_, a) => a.names(),
            Expression::Index(a, b) | Expression::Binary(_, a, b) => [a.names(), b.names()].concat(),
            _ => vec![],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cc_dwarf::Range;

    struct Memory;

    impl Machine for Memory {
        fn a(&self) -> u8 {
            0x41
        }
        fn x(&self) -> u8 {
            2
        }
        fn y(&self) -> u8 {
            3
        }
        fn read(&self, a: u16, n: u32) -> Vec<u8> {
            (0..n).map(|i| (a as u32 + i) as u8).collect()
        }
    }

    fn number(t: &str) -> std::result::Result<i128, String> {
        let program = Program::for_tests((0x1000, vec![0]), &[], &[(Range { low: 0x1000, high: 0x1001 }, 0, 1)], vec![]);
        let registers = Registers { pc: 0x1234, a: 0x41, x: 2, y: 3, sp: 0xF0, line: 100, ..Registers::default() };
        let c = Context { program: &program, machine: &Memory, registers, frame: None };
        parse(t).and_then(|e| c.number(&e)).map_err(|e| e.to_string())
    }

    #[test]
    fn calculates_as_rust_does() {
        for (t, want) in [
            ("2 + 3 * 4", 14),
            ("(2+3)*4", 20),
            ("$ff & %1010 | 0x100", 0x10A),
            ("A == $41 && X < Y", 1),
            ("A == 'A'", 1),
            ("PC >= $1000 || 1 / 0 == 1", 1),
            ("10 - 3 - 2", 5),
            ("[$D012]", 0x12),
            ("[$D000 + X] == 2", 1),
            ("!0 + -1", 0),
            ("LINE == 100", 1),
            ("1_000", 1000),
            ("1 << 4 >> 2", 4),
        ] {
            assert_eq!(number(t), Ok(want), "{t}");
        }
    }

    #[test]
    fn mistakes_in_plain_words() {
        for (t, want) in [
            ("A = 1", "=="),
            ("(1 + 2", "a ) is missing"),
            ("1 +", "missing at the end"),
            ("$xyz", "\"xyz\" is no number"),
            ("lives == 1", "there is no lives here"),
            ("1 / 0", "no number"),
            ("1 2", "doesn't belong"),
            ("", "missing"),
        ] {
            let e = number(t).unwrap_err();
            assert!(e.contains(want), "{t}: {e}");
        }
    }

    #[test]
    fn what_vice_can_do_alone() {
        let v = |t: &str| parse(t).unwrap().for_vice();
        assert_eq!(v("A == $41 && LINE >= 100").unwrap(), "((A == $41) && (RL >= $64))");
        assert_eq!(v("[$D020] != 5").unwrap(), "(@cpu:$d020 != $5)");
        assert_eq!(v("A + 1 == 2"), None);
        assert_eq!(v("lives == 2"), None);
        assert_eq!(v("A"), None);
    }
}
