//! Finds the values of variables in a stopped program, and writes them as Rust does.

use gimli::{EndianSlice, Evaluation, EvaluationResult, Expression, LittleEndian, Location, Operation, Value as Number};

use crate::{Place, Program, TypeId, TypeKind, Variable};

type Reader<'a> = EndianSlice<'a, LittleEndian>;

/// The stopped C64.
pub trait Machine {
    fn a(&self) -> u8;
    fn x(&self) -> u8;
    fn y(&self) -> u8;
    fn read(&self, address: u16, count: u32) -> Vec<u8>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Found {
    Value(Value),
    /// It has a value somewhere else in the program, but not at this instruction.
    NotHere,
    /// The compiler has left the variable out.
    Gone,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Value {
    /// None: the compiler has left out this part.
    pub bytes: Vec<Option<u8>>,
    /// If all of it is in the memory.
    pub address: Option<u16>,
}

impl Value {
    pub fn in_memory(m: &dyn Machine, address: u16, size: u32) -> Value {
        Value { bytes: m.read(address, size).into_iter().map(Some).collect(), address: Some(address) }
    }

    pub fn part(&self, offset: u32, size: u32) -> Value {
        let o = offset as usize;
        let bytes = (o..o + size as usize).map(|i| self.bytes.get(i).copied().flatten()).collect();
        Value { bytes, address: self.address.map(|a| a.wrapping_add(offset as u16)) }
    }

    pub fn whole(&self) -> Option<Vec<u8>> {
        self.bytes.iter().copied().collect()
    }

    pub fn unsigned(&self) -> Option<u128> {
        let b = self.whole()?;
        (b.len() <= 16).then(|| b.iter().rev().fold(0, |n, b| n << 8 | *b as u128))
    }

    pub fn signed(&self) -> Option<i128> {
        let n = self.unsigned()?;
        let shift = 128 - 8 * self.bytes.len().max(1) as u32;
        Some((n << shift) as i128 >> shift)
    }
}

/// A part of a value: a field, an element, or what a pointer points to.
#[derive(Clone, Debug)]
pub struct Child {
    pub name: String,
    pub kind: TypeId,
    pub value: Value,
}

/// So many elements of an array are shown.
const ELEMENTS: u32 = 1000;
const SHORT: usize = 80;

impl Program {
    pub fn find(&self, v: &Variable, pc: u16, m: &dyn Machine) -> Found {
        let size = v.kind.map_or(1, |k| self.kind(k).size);
        let expression = match &v.place {
            Place::Gone => return Found::Gone,
            Place::Constant(b) => {
                let mut b: Vec<_> = b.iter().copied().map(Some).collect();
                b.resize(size as usize, Some(0));
                return Found::Value(Value { bytes: b, address: None });
            }
            Place::Always(x) => x,
            Place::List(l) => match l.iter().find(|(r, _)| r.contains(pc)) {
                Some((_, x)) => x,
                None => return if l.is_empty() { Found::Gone } else { Found::NotHere },
            },
        };
        self.evaluate(expression, size, pc, m).unwrap_or(Found::Gone)
    }

    /// The 16-bit registers of the compiler are pairs in the zero page.
    fn zero_page(&self, n: u16, count: u16) -> Option<Vec<u16>> {
        (n..n + count).map(|n| self.registers.get(&u8::try_from(n).ok()?).copied()).collect()
    }

    /// Rust's LLVM 20 counts A 0, X 2, Y 4, the zero page registers from $10 in steps of 2, and
    /// pairs of them from $210. Newer compilers have other numbers.
    fn register(&self, r: u16, m: &dyn Machine) -> Option<Vec<u8>> {
        let places = match r {
            0 => return Some(vec![m.a()]),
            2 => return Some(vec![m.x()]),
            4 => return Some(vec![m.y()]),
            0x10..=0x20F if r.is_multiple_of(2) => self.zero_page((r - 0x10) / 2, 1)?,
            0x210..=0x28F => self.zero_page((r - 0x210) * 2, 2)?,
            _ => return None,
        };
        Some(places.into_iter().flat_map(|a| m.read(a, 1)).collect())
    }

    fn register_number(&self, r: gimli::Register, m: &dyn Machine) -> Option<u64> {
        Some(self.register(r.0, m)?.iter().rev().fold(0, |n, b| n << 8 | *b as u64))
    }

    fn frame_base(&self, pc: u16, m: &dyn Machine) -> Option<u64> {
        let x = &self.scopes[self.function_at(pc)? as usize].frame_base;
        match Expression(EndianSlice::new(x, LittleEndian)).operations(encoding()).next() {
            Ok(Some(Operation::Register { register })) => self.register_number(register, m),
            _ => None,
        }
    }

    fn evaluate(&self, x: &[u8], size: u32, pc: u16, m: &dyn Machine) -> Option<Found> {
        let mut e: Evaluation<Reader> = Expression(EndianSlice::new(x, LittleEndian)).evaluation(encoding());
        let mut state = e.evaluate().ok()?;
        loop {
            state = match state {
                EvaluationResult::Complete => break,
                EvaluationResult::RequiresFrameBase => e.resume_with_frame_base(self.frame_base(pc, m)?),
                EvaluationResult::RequiresRegister { register, .. } => e.resume_with_register(Number::Generic(self.register_number(register, m)?)),
                EvaluationResult::RequiresMemory { address, size, .. } => {
                    let n = m.read(address as u16, size as u32).iter().rev().fold(0, |n, b| n << 8 | *b as u64);
                    e.resume_with_memory(Number::Generic(n))
                }
                EvaluationResult::RequiresRelocatedAddress(a) => e.resume_with_relocated_address(a),
                _ => return None,
            }
            .ok()?;
        }
        let pieces = e.result();
        let mut bytes = Vec::new();
        let mut address = None;
        for p in &pieces {
            let n = p.size_in_bits.map_or(size, |b| (b / 8) as u32);
            match p.location {
                Location::Register { register } => {
                    let mut b: Vec<_> = self.register(register.0, m)?.into_iter().map(Some).collect();
                    b.resize(n as usize, None);
                    bytes.extend(b);
                }
                Location::Address { address: a } => {
                    if pieces.len() == 1 {
                        address = Some(a as u16);
                    }
                    bytes.extend(m.read(a as u16, n).into_iter().map(Some));
                }
                Location::Value { value } => {
                    let v = value.to_u64(0xFFFF).ok()?.to_le_bytes();
                    bytes.extend((0..n as usize).map(|i| Some(v.get(i).copied().unwrap_or(0))));
                }
                Location::Bytes { value } => bytes.extend(value.slice().iter().take(n as usize).copied().map(Some)),
                _ => bytes.extend(vec![None; n as usize]),
            }
        }
        if size > 0 && bytes.iter().all(Option::is_none) {
            return Some(Found::Gone);
        }
        bytes.resize(size as usize, None);
        Some(Found::Value(Value { bytes, address }))
    }

    /// One line of text, as Rust would write it.
    pub fn show(&self, kind: TypeId, v: &Value, m: &dyn Machine) -> String {
        let mut t = self.full(kind, v, m, 0);
        if t.chars().count() > SHORT {
            t = t.chars().take(SHORT - 1).collect::<String>() + "…";
        }
        t
    }

    fn full(&self, kind: TypeId, v: &Value, m: &dyn Machine, depth: u32) -> String {
        let gone = cc_lang::t!("‹optimised out›");
        let gone = gone.as_str();
        let t = self.kind(kind);
        let hex = |n: u128| format!("${n:0w$X}", w = 2 * t.size as usize);
        match &t.kind {
            TypeKind::Unsigned | TypeKind::Signed => {
                let (Some(n), Some(s)) = (v.unsigned(), v.signed()) else { return gone.into() };
                let text = if t.kind == TypeKind::Signed { s.to_string() } else { n.to_string() };
                if depth == 0 { format!("{text} ({})", hex(n)) } else { text }
            }
            TypeKind::Bool => match v.unsigned() {
                Some(0) => "false".into(),
                Some(1) => "true".into(),
                Some(n) => cc_lang::t!("{n}, which is no bool"),
                None => gone.into(),
            },
            TypeKind::Char => v.unsigned().map_or(gone.into(), |n| char::from_u32(n as u32).map_or(hex(n), |c| format!("{c:?}"))),
            TypeKind::Float => match v.whole().as_deref() {
                Some(&[a, b, c, d]) => f32::from_le_bytes([a, b, c, d]).to_string(),
                Some(b) if b.len() == 8 => f64::from_le_bytes(b.try_into().expect("8 bytes")).to_string(),
                _ => gone.into(),
            },
            TypeKind::Pointer(_) => v.unsigned().map_or(gone.into(), hex),
            TypeKind::Names(names) => match (v.unsigned(), v.signed()) {
                (Some(n), Some(s)) => names.iter().find(|(x, _)| *x == n as i128 || *x == s).map_or(hex(n), |(_, name)| name.clone()),
                _ => gone.into(),
            },
            TypeKind::Enum { .. } => match self.variant(kind, v) {
                Some((name, inner)) => match self.members(inner.kind, &inner.value) {
                    fields if fields.is_empty() => name,
                    fields => self.fields(&name, &fields, m, depth),
                },
                None => gone.into(),
            },
            TypeKind::Struct(_) if t.name == "&str" => self.text(kind, v, m).unwrap_or(gone.into()),
            TypeKind::Struct(_) if self.slice_gone(kind, v).is_some() => {
                cc_lang::t!("‹{} elements; where they are is optimised out›", self.slice_gone(kind, v).expect("just seen"))
            }
            TypeKind::Struct(_) if self.slice(kind, v).is_some() => {
                let (of, at, n) = self.slice(kind, v).expect("just seen");
                let mut parts = Vec::new();
                let mut length = 0;
                for c in self.elements(of, at, n, m) {
                    if length > SHORT || depth > 3 {
                        break;
                    }
                    let x = self.full(c.kind, &c.value, m, depth + 1);
                    length += x.len() + 2;
                    parts.push(x);
                }
                // In front: long texts are cut at the end.
                if parts.len() < n as usize { cc_lang::t!("{n} of them: [{}, …]", parts.join(", ")) } else { format!("[{}]", parts.join(", ")) }
            }
            TypeKind::Struct(_) if v.bytes.iter().all(Option::is_none) && t.size > 0 => gone.into(),
            TypeKind::Struct(_) if self.wrapper(kind, v).is_some() => {
                let (k, v) = self.wrapper(kind, v).expect("just seen");
                self.full(k, &v, m, depth)
            }
            TypeKind::Struct(_) => {
                let short = t.name.split('<').next().unwrap_or_default();
                let short = if short.starts_with('(') || short.starts_with('&') { "" } else { short };
                self.fields(short, &self.members(kind, v), m, depth)
            }
            TypeKind::Array { count, .. } => {
                let shown = self.children(kind, v, m);
                let mut parts = Vec::new();
                let mut length = 0;
                for c in &shown {
                    if length > SHORT || depth > 3 {
                        break;
                    }
                    let x = self.full(c.kind, &c.value, m, depth + 1);
                    length += x.len() + 2;
                    parts.push(x);
                }
                let more = if parts.len() < *count as usize { ", …" } else { "" };
                format!("[{}{more}]", parts.join(", "))
            }
            TypeKind::Unknown => match v.unsigned() {
                Some(n) if t.size > 0 => hex(n),
                _ => "()".into(),
            },
        }
    }

    fn fields(&self, name: &str, fields: &[Child], m: &dyn Machine, depth: u32) -> String {
        if depth > 3 {
            return format!("{name} {{ … }}").trim().into();
        }
        let tuple = fields.iter().all(|c| c.name.parse::<u32>().is_ok());
        let parts: Vec<String> = fields
            .iter()
            .map(|c| {
                let x = self.full(c.kind, &c.value, m, depth + 1);
                if tuple { x } else { format!("{}: {x}", c.name) }
            })
            .collect();
        match (parts.is_empty(), tuple) {
            (true, _) => {
                if name.is_empty() {
                    "()".into()
                } else {
                    name.into()
                }
            }
            (_, true) => format!("{name}({})", parts.join(", ")),
            _ => format!("{name} {{ {} }}", parts.join(", ")).trim().into(),
        }
    }

    /// A slice: the type of its elements, where they are and how many.
    fn slice(&self, kind: TypeId, v: &Value) -> Option<(TypeId, u16, u32)> {
        let t = self.kind(kind);
        if !(t.name.starts_with("&[") || t.name.starts_with("&mut [")) {
            return None;
        }
        let f = self.members(kind, v);
        let data = f.iter().find(|c| c.name == "data_ptr")?;
        let TypeKind::Pointer(Some(of)) = self.kind(data.kind).kind else { return None };
        let n = f.iter().find(|c| c.name == "length")?.value.unsigned()?;
        Some((of, data.value.unsigned()? as u16, n as u32))
    }

    /// A slice whose length is known, but not where it is.
    fn slice_gone(&self, kind: TypeId, v: &Value) -> Option<u128> {
        let t = self.kind(kind);
        if !(t.name.starts_with("&[") || t.name.starts_with("&mut [")) || self.slice(kind, v).is_some() {
            return None;
        }
        let f = self.members(kind, v);
        f.iter().find(|c| c.name == "length")?.value.unsigned()
    }

    fn elements(&self, of: TypeId, at: u16, n: u32, m: &dyn Machine) -> Vec<Child> {
        let size = self.kind(of).size;
        (0..n.min(ELEMENTS)).map(|i| Child { name: i.to_string(), kind: of, value: Value::in_memory(m, at.wrapping_add((i * size) as u16), size) }).collect()
    }

    fn text(&self, kind: TypeId, v: &Value, m: &dyn Machine) -> Option<String> {
        let f = self.members(kind, v);
        let (at, n) = (f.first()?.value.unsigned()?, f.get(1)?.value.unsigned()?);
        let b = m.read(at as u16, n.min(SHORT as u128) as u32);
        Some(format!("{:?}", String::from_utf8_lossy(&b)))
    }

    /// Which variant of an `enum` it is, with its data.
    fn variant(&self, kind: TypeId, v: &Value) -> Option<(String, Child)> {
        let TypeKind::Enum { number, variants } = &self.kind(kind).kind else { return None };
        let chosen = match number {
            None => variants.first(),
            Some(n) => {
                let part = v.part(n.offset, self.kind(n.of).size);
                let (u, s) = (part.unsigned()? as i128, part.signed()?);
                variants.iter().find(|(x, _)| *x == Some(u) || *x == Some(s)).or(variants.iter().find(|(x, _)| x.is_none()))
            }
        };
        let member = &chosen?.1;
        Some((member.name.clone(), Child { name: member.name.clone(), kind: member.of, value: v.part(member.offset, self.kind(member.of).size) }))
    }

    /// The name of the variant that an `enum` has now.
    pub fn variant_name(&self, kind: TypeId, v: &Value) -> Option<String> {
        match &self.kind(kind).kind {
            TypeKind::Names(names) => {
                let (u, s) = (v.unsigned()? as i128, v.signed()?);
                names.iter().find(|(n, _)| *n == u || *n == s).map(|(_, name)| name.clone())
            }
            TypeKind::Enum { .. } => self.variant(kind, v).map(|(n, _)| n),
            _ => self.wrapped(kind, v).and_then(|(k, v)| self.variant_name(k, &v)),
        }
    }

    /// For calculating with it, also through wrappers such as `Cell`.
    pub fn as_number(&self, kind: TypeId, v: &Value) -> Option<i128> {
        match &self.kind(kind).kind {
            TypeKind::Signed => v.signed(),
            TypeKind::Unsigned | TypeKind::Bool | TypeKind::Char | TypeKind::Pointer(_) | TypeKind::Names(_) => v.unsigned().map(|n| n as i128),
            _ => self.wrapped(kind, v).and_then(|(k, v)| self.as_number(k, &v)),
        }
    }

    /// `Cell`, the SDK's `ZeroPage` and the like: only what is in them is interesting.
    fn wrapper(&self, kind: TypeId, v: &Value) -> Option<(TypeId, Value)> {
        let t = self.kind(kind);
        let TypeKind::Struct(f) = &t.kind else { return None };
        if t.name.starts_with("ZeroPage<") || f.iter().any(|f| f.name == "value") { self.wrapped(kind, v) } else { None }
    }

    /// What is in a struct that has only one field with a size.
    fn wrapped(&self, kind: TypeId, v: &Value) -> Option<(TypeId, Value)> {
        let mut m = self.members(kind, v).into_iter().filter(|c| self.kind(c.kind).size > 0);
        let one = m.next()?;
        m.next().is_none().then_some((one.kind, one.value))
    }

    fn members(&self, kind: TypeId, v: &Value) -> Vec<Child> {
        match &self.kind(kind).kind {
            // Fields of tuples are `__0`, `__1` there.
            TypeKind::Struct(m) => {
                m.iter().map(|m| Child { name: m.name.trim_start_matches("__").into(), kind: m.of, value: v.part(m.offset, self.kind(m.of).size) }).collect()
            }
            _ => vec![],
        }
    }

    /// What is inside of a value, or behind a pointer.
    pub fn children(&self, kind: TypeId, v: &Value, m: &dyn Machine) -> Vec<Child> {
        if let Some((k, v)) = self.wrapper(kind, v) {
            return self.children(k, &v, m);
        }
        if let Some((of, at, n)) = self.slice(kind, v) {
            return self.elements(of, at, n, m);
        }
        match &self.kind(kind).kind {
            TypeKind::Struct(_) => self.members(kind, v),
            TypeKind::Enum { .. } => self.variant(kind, v).map_or(vec![], |(_, c)| self.members(c.kind, &c.value)),
            TypeKind::Array { of, count } => {
                let size = self.kind(*of).size;
                (0..(*count).min(ELEMENTS)).map(|i| Child { name: i.to_string(), kind: *of, value: v.part(i * size, size) }).collect()
            }
            TypeKind::Pointer(Some(to)) if self.kind(*to).size > 0 => match v.unsigned() {
                Some(a) => vec![Child { name: "*".into(), kind: *to, value: Value::in_memory(m, a as u16, self.kind(*to).size) }],
                None => vec![],
            },
            _ => vec![],
        }
    }

    pub fn has_children(&self, kind: TypeId, v: &Value) -> bool {
        if let Some((k, v)) = self.wrapper(kind, v) {
            return self.has_children(k, &v);
        }
        if let Some((_, _, n)) = self.slice(kind, v) {
            return n > 0;
        }
        match &self.kind(kind).kind {
            TypeKind::Struct(m) => !m.is_empty(),
            TypeKind::Array { count, .. } => *count > 0,
            TypeKind::Enum { .. } => self.variant(kind, v).is_some_and(|(_, c)| !self.members(c.kind, &c.value).is_empty()),
            TypeKind::Pointer(Some(to)) => self.kind(*to).size > 0 && v.unsigned().is_some(),
            _ => false,
        }
    }
}

fn encoding() -> gimli::Encoding {
    gimli::Encoding { format: gimli::Format::Dwarf32, version: 4, address_size: 4 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Member, Type};

    struct Memory(Vec<u8>);

    impl Machine for Memory {
        fn a(&self) -> u8 {
            7
        }
        fn x(&self) -> u8 {
            8
        }
        fn y(&self) -> u8 {
            9
        }
        fn read(&self, a: u16, n: u32) -> Vec<u8> {
            (0..n as usize).map(|i| self.0.get(a as usize + i).copied().unwrap_or(0)).collect()
        }
    }

    fn program() -> Program {
        let mut p = Program::empty();
        let t = |name: &str, size, kind| Type { name: name.into(), size, kind };
        let member = |name: &str, offset, of| Member { name: name.into(), offset, of };
        p.types = vec![
            t("u8", 1, TypeKind::Unsigned),
            t("i16", 2, TypeKind::Signed),
            t("bool", 1, TypeKind::Bool),
            t("Player", 4, TypeKind::Struct(vec![member("x", 0, 0), member("speed", 1, 1), member("alive", 3, 2)])),
            t("[u8; 3]", 3, TypeKind::Array { of: 0, count: 3 }),
            t("*const Player", 2, TypeKind::Pointer(Some(3))),
            t("Direction", 1, TypeKind::Names(vec![(0, "Left".into()), (1, "Right".into())])),
            t("None", 2, TypeKind::Struct(vec![])),
            t("Some", 2, TypeKind::Struct(vec![member("__0", 1, 0)])),
            t(
                "Option<u8>",
                2,
                TypeKind::Enum { number: Some(member("", 0, 0)), variants: vec![(Some(0), member("None", 0, 7)), (None, member("Some", 0, 8))] },
            ),
            t("Cell<u8>", 1, TypeKind::Struct(vec![member("value", 0, 0)])),
            t("&str", 4, TypeKind::Struct(vec![member("data_ptr", 0, 5), member("length", 2, 1)])),
            t("*const u8", 2, TypeKind::Pointer(Some(0))),
            t("&[u8]", 4, TypeKind::Struct(vec![member("data_ptr", 0, 12), member("length", 2, 1)])),
            t("(u8, bool)", 2, TypeKind::Struct(vec![member("__0", 0, 0), member("__1", 1, 2)])),
        ];
        p.registers = (0..32).map(|n| (n, n as u16 + 2)).collect();
        p
    }

    fn show(kind: TypeId, b: &[u8]) -> String {
        let memory = Memory(b"\x05\xFE\xFF\x01hello".to_vec());
        program().show(kind, &Value { bytes: b.iter().copied().map(Some).collect(), address: None }, &memory)
    }

    #[test]
    fn values_as_rust_writes_them() {
        assert_eq!(show(0, &[200]), "200 ($C8)");
        assert_eq!(show(1, &[0xFE, 0xFF]), "-2 ($FFFE)");
        assert_eq!(show(2, &[1]), "true");
        assert_eq!(show(3, &[5, 0xFE, 0xFF, 1]), "Player { x: 5, speed: -2, alive: true }");
        assert_eq!(show(4, &[1, 2, 3]), "[1, 2, 3]");
        assert_eq!(show(5, &[0, 4]), "$0400");
        assert_eq!(show(6, &[1]), "Right");
        assert_eq!(show(6, &[9]), "$09");
        assert_eq!(show(9, &[0, 0]), "None");
        assert_eq!(show(10, &[3]), "3 ($03)");
        assert_eq!(show(9, &[1, 42]), "Some(42)");
        assert_eq!(show(11, &[4, 0, 5, 0]), "\"hello\"");
        assert_eq!(show(13, &[0, 0, 3, 0]), "[5, 254, 255]");
        assert_eq!(show(13, &[0, 0, 0, 0]), "[]");
        let gone = Value { bytes: vec![None, None, Some(2), Some(0)], address: None };
        assert_eq!(program().show(13, &gone, &Memory(vec![])), "‹2 elements; where they are is optimised out›");
        assert_eq!(show(14, &[7, 0]), "(7, false)");
    }

    #[test]
    fn a_slice_opens_into_its_elements() {
        let (p, m) = (program(), Memory((0..200).collect()));
        let v = Value { bytes: [10, 0, 100, 0].map(Some).to_vec(), address: None };
        let c = p.children(13, &v, &m);
        assert_eq!((c.len(), p.show(c[2].kind, &c[2].value, &m)), (ELEMENTS.min(100) as usize, "12 ($0C)".into()));
        assert!(p.has_children(13, &v));
        assert!(p.show(13, &v, &m).starts_with("100 of them: [10, 11, "), "{}", p.show(13, &v, &m));
    }

    #[test]
    fn for_conditions() {
        let p = program();
        let v = |b: &[u8]| Value { bytes: b.iter().copied().map(Some).collect(), address: None };
        assert_eq!(p.as_number(10, &v(&[7])), Some(7));
        assert_eq!(p.as_number(1, &v(&[0xFF, 0xFF])), Some(-1));
        assert_eq!(p.as_number(3, &v(&[0; 4])), None);
        assert_eq!(p.variant_name(6, &v(&[1])).unwrap(), "Right");
        assert_eq!(p.variant_name(9, &v(&[0, 0])).unwrap(), "None");
    }

    #[test]
    fn what_is_missing_is_said() {
        let (p, m) = (program(), Memory(vec![]));
        let v = Value { bytes: vec![Some(5), None, None, Some(0)], address: None };
        assert_eq!(p.show(3, &v, &m), "Player { x: 5, speed: ‹optimised out›, alive: false }");
        assert_eq!(p.show(0, &Value { bytes: vec![None], address: None }, &m), "‹optimised out›");
    }

    #[test]
    fn behind_a_pointer() {
        let (p, m) = (program(), Memory(vec![3, 1, 0, 1]));
        let v = Value { bytes: vec![Some(0), Some(0)], address: None };
        let c = p.children(5, &v, &m);
        assert_eq!((c[0].name.as_str(), p.show(c[0].kind, &c[0].value, &m)), ("*", "Player { x: 3, speed: 1, alive: true }".into()));
    }

    #[test]
    fn values_in_registers() {
        let (p, m) = (program(), Memory((0..64).collect()));
        let v = |x: &[u8]| Variable {
            name: "v".into(),
            kind: Some(1),
            parameter: false,
            place: Place::List(vec![(crate::Range { low: 0x1000, high: 0x1010 }, x.to_vec())]),
        };
        // DW_OP_regx with rs1 (rc2 and rc3), and two pieces: A and nothing.
        let Found::Value(x) = p.find(&v(&[0x90, 0x91, 0x04]), 0x1000, &m) else { panic!() };
        assert_eq!(x.whole().unwrap(), [4, 5]);
        let Found::Value(x) = p.find(&v(&[0x50, 0x93, 1, 0x93, 1]), 0x1000, &m) else { panic!() };
        assert_eq!(x.bytes, [Some(7), None]);
        assert_eq!(p.find(&v(&[0x50]), 0x1010, &m), Found::NotHere);
    }
}
