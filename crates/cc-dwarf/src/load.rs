//! Takes everything out of the ELF file at once; the programs are small.

use std::collections::HashMap;

use gimli::{AttributeValue as Value, DebugInfoOffset, EndianSlice, LittleEndian, Section, Unit, UnitOffset};
use object::{Object, ObjectSection, ObjectSymbol, SectionFlags, SectionKind, SymbolKind};

use crate::{Error, FileId, Member, NONE, Place, Position, Program, Range, Result, Scope, ScopeId, ScopeKind, Symbol, Type, TypeId, TypeKind, Variable};

type Reader<'a> = EndianSlice<'a, LittleEndian>;
type Dwarf<'a> = gimli::Dwarf<Reader<'a>>;
type Entry<'a, 'u> = gimli::DebuggingInformationEntry<'u, 'u, Reader<'a>>;

pub fn load(elf: &[u8], project: &str) -> Result<Program> {
    let file = object::File::parse(elf)?;
    let dwarf: Dwarf = gimli::Dwarf::load(|id| {
        let data = file.section_by_name(id.name()).and_then(|s| s.data().ok()).unwrap_or(&[]);
        Ok::<_, Error>(EndianSlice::new(data, LittleEndian))
    })?;
    if dwarf.debug_info.reader().is_empty() {
        return Err(Error::Missing);
    }
    let mut p = Program::empty();
    p.frames = file.section_by_name(".debug_frame").or_else(|| file.section_by_name(".eh_frame")).is_some_and(|s| s.size() > 0);
    for s in file.sections() {
        let SectionFlags::Elf { sh_flags } = s.flags() else { continue };
        if sh_flags & object::elf::SHF_ALLOC as u64 == 0 || s.size() == 0 || s.kind() == SectionKind::UninitializedData {
            continue;
        }
        if let (Ok(at), Ok(data)) = (u16::try_from(s.address()), s.data()) {
            p.parts.push((at, data.to_vec()));
        }
    }
    symbols(&file, &mut p);
    let mut l = Loader { dwarf: &dwarf, p, files: HashMap::new(), types: HashMap::new(), names: HashMap::new(), declared: HashMap::new(), rows: 0 };
    l.run()?;
    let mut p = l.p;
    let project = format!("{}/", project.trim_end_matches('/'));
    let inside = |f: &String| {
        if crate::on_windows(&project) { f.get(..project.len()).is_some_and(|s| s.eq_ignore_ascii_case(&project)) } else { f.starts_with(&project) }
    };
    p.ours = p.files.iter().map(inside).collect();
    p.paint();
    Ok(p)
}

fn symbols(file: &object::File, p: &mut Program) {
    let code: Vec<_> = file.sections().filter(|s| s.kind() == SectionKind::Text).map(|s| s.index()).collect();
    for s in file.symbols() {
        let (Ok(name), Ok(address)) = (s.name(), u16::try_from(s.address())) else { continue };
        if let Some(n) = name.strip_prefix("__rc").and_then(|n| n.parse().ok()) {
            p.registers.insert(n, address);
        } else if let (Some(section), false) = (s.section_index(), name.is_empty() || matches!(s.kind(), SymbolKind::Section | SymbolKind::File)) {
            p.symbols.push(Symbol { name: name.into(), address, size: s.size() as u16, code: code.contains(&section) });
        }
    }
    p.symbols.sort_by(|a, b| a.address.cmp(&b.address).then(a.size.cmp(&b.size)));
}

struct Loader<'a, 'd> {
    dwarf: &'d Dwarf<'a>,
    p: Program,
    files: HashMap<String, FileId>,
    /// By their place in the debug information.
    types: HashMap<DebugInfoOffset, TypeId>,
    /// Functions and variables that others refer to: name and type.
    names: HashMap<DebugInfoOffset, (String, Option<DebugInfoOffset>)>,
    /// Those without a name of their own, and where it is: methods are declared in their type.
    declared: HashMap<DebugInfoOffset, DebugInfoOffset>,
    /// Lines of the unit being read that have code in the program.
    rows: usize,
}

impl<'a> Loader<'a, '_> {
    fn run(&mut self) -> Result<()> {
        let mut units = Vec::new();
        let mut headers = self.dwarf.units();
        while let Some(h) = headers.next()? {
            units.push(self.dwarf.unit(h)?);
        }
        // First names and types: others refer to them, also from unit to unit.
        for u in &units {
            self.names_and_types(u)?;
        }
        for u in &units {
            let files = self.lines(u)?;
            self.scopes(u, &files)?;
        }
        for t in 0..self.p.types.len() {
            complete_array(&mut self.p.types, t, 0);
        }
        Ok(())
    }

    fn text(&self, u: &Unit<Reader<'a>>, e: &Entry<'a, '_>, what: gimli::DwAt) -> Option<String> {
        let v = e.attr_value(what).ok()??;
        Some(self.dwarf.attr_string(u, v).ok()?.to_string_lossy().into_owned())
    }

    fn names_and_types(&mut self, u: &Unit<Reader<'a>>) -> Result<()> {
        let mut path: Vec<(isize, String)> = Vec::new();
        let mut depth = 0;
        let mut entries = u.entries();
        while let Some((delta, e)) = entries.next_dfs()? {
            depth += delta;
            while path.last().is_some_and(|(d, _)| *d >= depth) {
                path.pop();
            }
            let at = global(u, e.offset());
            match e.tag() {
                gimli::DW_TAG_namespace => path.push((depth, self.text(u, e, gimli::DW_AT_name).unwrap_or_default())),
                gimli::DW_TAG_subprogram => {
                    let Some(name) = self.text(u, e, gimli::DW_AT_name) else {
                        if let Some(d) = reference(u, e, gimli::DW_AT_specification) {
                            self.declared.insert(at, d);
                        }
                        continue;
                    };
                    let mut full: Vec<&str> = path.iter().map(|(_, n)| n.as_str()).filter(|n| !n.starts_with("{impl") && *n != "_").collect();
                    full.push(&name);
                    self.names.insert(at, (full.join("::"), None));
                    // A function in a function has its name in front.
                    path.push((depth, name));
                }
                gimli::DW_TAG_variable | gimli::DW_TAG_formal_parameter => {
                    if let Some(name) = self.text(u, e, gimli::DW_AT_name) {
                        self.names.insert(at, (name, reference(u, e, gimli::DW_AT_type)));
                    }
                }
                tag if is_type(tag) => {
                    let t = self.simple_type(u, e);
                    // Methods stand in their type.
                    path.push((depth, t.name.split('<').next().unwrap_or_default().to_string()));
                    self.types.insert(at, self.p.types.len() as TypeId);
                    self.p.types.push(t);
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Name and size. What needs other types comes in [`Self::complete_type`], when all are known.
    fn simple_type(&self, u: &Unit<Reader<'a>>, e: &Entry<'a, '_>) -> Type {
        let kind = match (e.tag(), e.attr_value(gimli::DW_AT_encoding)) {
            (gimli::DW_TAG_base_type, Ok(Some(Value::Encoding(k)))) => match k {
                gimli::DW_ATE_boolean => TypeKind::Bool,
                gimli::DW_ATE_signed | gimli::DW_ATE_signed_char => TypeKind::Signed,
                gimli::DW_ATE_float => TypeKind::Float,
                gimli::DW_ATE_UTF => TypeKind::Char,
                _ => TypeKind::Unsigned,
            },
            _ => TypeKind::Unknown,
        };
        Type { name: self.text(u, e, gimli::DW_AT_name).unwrap_or_default(), size: number(e, gimli::DW_AT_byte_size).unwrap_or(0) as u32, kind }
    }

    fn type_of(&self, u: &Unit<Reader<'a>>, e: &Entry<'a, '_>) -> Option<TypeId> {
        self.types.get(&reference(u, e, gimli::DW_AT_type)?).copied()
    }

    fn member(&self, u: &Unit<Reader<'a>>, e: &Entry<'a, '_>) -> Option<Member> {
        Some(Member {
            name: self.text(u, e, gimli::DW_AT_name).unwrap_or_default(),
            offset: number(e, gimli::DW_AT_data_member_location).unwrap_or(0) as u32,
            of: self.type_of(u, e)?,
        })
    }

    fn complete_type(&mut self, u: &Unit<Reader<'a>>, at: UnitOffset) -> Result<()> {
        let Some(&id) = self.types.get(&global(u, at)) else { return Ok(()) };
        let mut tree = u.entries_tree(Some(at))?;
        let root = tree.root()?;
        let of = self.type_of(u, root.entry());
        let tag = root.entry().tag();
        let mut children = root.children();
        let mut size = None;
        let kind = match tag {
            gimli::DW_TAG_pointer_type => {
                size = Some(2);
                TypeKind::Pointer(of)
            }
            gimli::DW_TAG_array_type => {
                let Some(of) = of else { return Ok(()) };
                let mut count = 0;
                while let Some(c) = children.next()? {
                    if c.entry().tag() == gimli::DW_TAG_subrange_type {
                        count = number(c.entry(), gimli::DW_AT_count).or(number(c.entry(), gimli::DW_AT_upper_bound).map(|n| n + 1)).unwrap_or(0) as u32;
                    }
                }
                TypeKind::Array { of, count }
            }
            gimli::DW_TAG_enumeration_type => {
                let mut names = Vec::new();
                while let Some(c) = children.next()? {
                    if let (Some(n), Some(v)) = (self.text(u, c.entry(), gimli::DW_AT_name), constant(c.entry(), gimli::DW_AT_const_value)) {
                        names.push((v, n));
                    }
                }
                TypeKind::Names(names)
            }
            gimli::DW_TAG_structure_type | gimli::DW_TAG_union_type => {
                let mut members = Vec::new();
                let mut choice = None;
                while let Some(c) = children.next()? {
                    match c.entry().tag() {
                        gimli::DW_TAG_member => members.extend(self.member(u, c.entry())),
                        gimli::DW_TAG_variant_part => {
                            let wanted = reference(u, c.entry(), gimli::DW_AT_discr);
                            let (mut number, mut variants) = (None, Vec::new());
                            let mut parts = c.children();
                            while let Some(v) = parts.next()? {
                                if Some(global(u, v.entry().offset())) == wanted {
                                    number = self.member(u, v.entry());
                                } else if v.entry().tag() == gimli::DW_TAG_variant {
                                    let value = constant(v.entry(), gimli::DW_AT_discr_value);
                                    let mut inner = v.children();
                                    while let Some(m) = inner.next()? {
                                        variants.extend(self.member(u, m.entry()).map(|m| (value, m)));
                                    }
                                }
                            }
                            choice = Some(TypeKind::Enum { number, variants });
                        }
                        _ => {}
                    }
                }
                choice.unwrap_or(TypeKind::Struct(members))
            }
            _ => return Ok(()),
        };
        let t = &mut self.p.types[id as usize];
        t.kind = kind;
        t.size = size.unwrap_or(t.size);
        Ok(())
    }

    /// The table of lines. Gives the numbers of its files.
    fn lines(&mut self, u: &Unit<Reader<'a>>) -> Result<Vec<FileId>> {
        let mut files = Vec::new();
        self.rows = 0;
        let Some(program) = u.line_program.clone() else { return Ok(files) };
        let folder = u.comp_dir.map(|d| d.to_string_lossy().into_owned()).unwrap_or_default();
        let header = program.header().clone();
        // Version 5 counts from 0, the older ones from 1.
        if header.version() < 5 {
            files.push(NONE);
        }
        for f in header.file_names() {
            let dir = f.directory(&header).and_then(|d| self.dwarf.attr_string(u, d).ok()).map(|d| d.to_string_lossy().into_owned()).unwrap_or_default();
            let name = self.dwarf.attr_string(u, f.path_name())?.to_string_lossy().into_owned();
            let path = absolute(&folder, &dir, &name);
            let next = self.files.len() as FileId;
            let id = *self.files.entry(path.clone()).or_insert(next);
            if id == next {
                self.p.files.push(path);
            }
            files.push(id);
        }
        let mut rows = program.rows();
        let mut before: Option<(u32, Position)> = None;
        let mut begins = true;
        let mut dropped = false;
        while let Some((_, row)) = rows.next_row()? {
            let a = row.address() as u32;
            if begins {
                // What the linker has left out is at address 0.
                dropped = a == 0;
            }
            begins = row.end_sequence();
            if dropped {
                continue;
            }
            if let Some((low, position)) = before.take()
                && a > low
            {
                self.p.add_line(Range { low, high: a }, position);
                self.rows += 1;
            }
            if !row.end_sequence() {
                let file = files.get(row.file_index() as usize).copied().unwrap_or(NONE);
                before = Some((a, Position { file, line: row.line().map_or(0, |l| l.get() as u32) }));
            }
        }
        Ok(files)
    }

    fn scopes(&mut self, u: &Unit<Reader<'a>>, files: &[FileId]) -> Result<()> {
        let mut producer = String::new();
        // The numbers of registers depend on the compiler; only Rust's are known here.
        let mut known = false;
        let mut open: Vec<(isize, Option<ScopeId>)> = Vec::new();
        let mut depth = 0;
        let mut types = Vec::new();
        let mut entries = u.entries();
        while let Some((delta, e)) = entries.next_dfs()? {
            depth += delta;
            while open.last().is_some_and(|(d, _)| *d >= depth) {
                open.pop();
            }
            let parent = open.last().and_then(|(_, s)| *s);
            match e.tag() {
                gimli::DW_TAG_compile_unit => {
                    producer = self.text(u, e, gimli::DW_AT_producer).unwrap_or(producer);
                    known = producer.contains("rustc");
                    let name = self.text(u, e, gimli::DW_AT_name).unwrap_or_default();
                    let folder = u.comp_dir.map(|d| d.to_string_lossy().into_owned()).unwrap_or_default();
                    self.p.units.push(crate::Unit {
                        name: if folder.is_empty() { name } else { absolute(&folder, "", &name) },
                        producer: producer.clone(),
                        version: u.header.version(),
                        readable: known,
                        lines: self.rows > 0,
                        code: self.rows > 0,
                    });
                }
                tag if is_type(tag) => types.push(e.offset()),
                gimli::DW_TAG_subprogram | gimli::DW_TAG_inlined_subroutine | gimli::DW_TAG_lexical_block => {
                    let mut ranges = Vec::new();
                    let mut it = self.dwarf.die_ranges(u, e)?;
                    while let Some(r) = it.next()? {
                        if r.begin != 0 && r.begin < r.end {
                            ranges.push(Range { low: r.begin as u32, high: r.end as u32 });
                        }
                    }
                    if ranges.is_empty() || (e.tag() != gimli::DW_TAG_subprogram && parent.is_none()) {
                        open.push((depth, None));
                        continue;
                    }
                    let kind = match e.tag() {
                        gimli::DW_TAG_subprogram => ScopeKind::Function,
                        gimli::DW_TAG_inlined_subroutine => {
                            let file = number(e, gimli::DW_AT_call_file).and_then(|f| files.get(f as usize).copied()).unwrap_or(NONE);
                            ScopeKind::Inlined(Position { file, line: number(e, gimli::DW_AT_call_line).unwrap_or(0) as u32 })
                        }
                        _ => ScopeKind::Block,
                    };
                    let frame_base = match e.attr_value(gimli::DW_AT_frame_base)? {
                        Some(Value::Exprloc(x)) if known => x.0.slice().to_vec(),
                        _ => vec![],
                    };
                    let name = self.name(u, e).map(|n| n.0).unwrap_or_default();
                    open.push((depth, Some(self.p.scopes.len() as ScopeId)));
                    if let Some(unit) = self.p.units.last_mut() {
                        unit.code = true;
                    }
                    self.p.scopes.push(Scope { parent, kind, name, ranges, variables: vec![], frame_base });
                }
                gimli::DW_TAG_variable | gimli::DW_TAG_formal_parameter => {
                    let Some((name, kind)) = self.name(u, e) else { continue };
                    let kind = kind.and_then(|k| self.types.get(&k).copied());
                    let place = if known { self.place(u, e)? } else { Place::Gone };
                    let mut v = Variable { name, kind, parameter: e.tag() == gimli::DW_TAG_formal_parameter, place };
                    let address = match &v.place {
                        Place::Always(x) if x.first() == Some(&gimli::constants::DW_OP_addr.0) => Some(x[1..].iter().any(|b| *b != 0)),
                        _ => None,
                    };
                    match (address, parent) {
                        // A static, also in a function. Not those that the linker has left out, and
                        // not the tables for dynamic calls.
                        (Some(true), _) if !v.name.contains("{vtable}") => {
                            if let Some(m) = self.module(u, e) {
                                v.name = format!("{m}::{}", v.name);
                            }
                            self.p.statics.push(v);
                        }
                        (None, Some(s)) => self.p.scopes[s as usize].variables.push(v),
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        for t in types {
            self.complete_type(u, t)?;
        }
        Ok(())
    }

    /// Name and type, also when they stand at the original of an inlined copy.
    fn name(&self, u: &Unit<Reader<'a>>, e: &Entry<'a, '_>) -> Option<(String, Option<DebugInfoOffset>)> {
        if let Some(n) = self.names.get(&global(u, e.offset())) {
            return Some(n.clone());
        }
        let origin = reference(u, e, gimli::DW_AT_abstract_origin).or(reference(u, e, gimli::DW_AT_specification))?;
        self.names.get(&origin).or_else(|| self.names.get(self.declared.get(&origin)?)).cloned()
    }

    /// The modules around a static, from the name that the linker has for it.
    fn module(&self, u: &Unit<Reader<'a>>, e: &Entry<'a, '_>) -> Option<String> {
        module(&self.text(u, e, gimli::DW_AT_linkage_name)?)
    }

    fn place(&self, u: &Unit<Reader<'a>>, e: &Entry<'a, '_>) -> Result<Place> {
        if let Some(v) = e.attr_value(gimli::DW_AT_const_value)? {
            return Ok(match v {
                Value::Block(b) => Place::Constant(b.slice().to_vec()),
                v => v.sdata_value().map_or(Place::Gone, |n| Place::Constant(n.to_le_bytes().to_vec())),
            });
        }
        Ok(match e.attr_value(gimli::DW_AT_location)? {
            None => Place::Gone,
            Some(Value::Exprloc(x)) => Place::Always(x.0.slice().to_vec()),
            Some(v) => {
                let mut list = Vec::new();
                if let Some(mut it) = self.dwarf.attr_locations(u, v)? {
                    while let Some(l) = it.next()? {
                        list.push((Range { low: l.range.begin as u32, high: l.range.end as u32 }, l.data.0.slice().to_vec()));
                    }
                }
                Place::List(list)
            }
        })
    }
}

fn module(linker: &str) -> Option<String> {
    let mut rest = linker.strip_prefix("_ZN")?;
    let mut parts = Vec::new();
    while let Some(n) = rest.find(|c: char| !c.is_ascii_digit()).filter(|n| *n > 0) {
        let len: usize = rest[..n].parse().ok()?;
        parts.push(rest.get(n..n + len)?);
        rest = &rest[n + len..];
    }
    // The last two are the name itself and a number that makes it unique.
    (parts.len() > 2).then(|| parts[..parts.len() - 2].join("::"))
}

fn is_type(t: gimli::DwTag) -> bool {
    matches!(
        t,
        gimli::DW_TAG_base_type
            | gimli::DW_TAG_pointer_type
            | gimli::DW_TAG_structure_type
            | gimli::DW_TAG_union_type
            | gimli::DW_TAG_array_type
            | gimli::DW_TAG_enumeration_type
            | gimli::DW_TAG_subroutine_type
    )
}

fn global(u: &Unit<Reader>, o: UnitOffset) -> DebugInfoOffset {
    o.to_debug_info_offset(&u.header).expect("a unit of .debug_info")
}

fn reference(u: &Unit<Reader>, e: &Entry, what: gimli::DwAt) -> Option<DebugInfoOffset> {
    match e.attr_value(what).ok()?? {
        Value::UnitRef(o) => Some(global(u, o)),
        Value::DebugInfoRef(o) => Some(o),
        _ => None,
    }
}

fn number(e: &Entry, what: gimli::DwAt) -> Option<u64> {
    match e.attr_value(what).ok()?? {
        Value::FileIndex(n) => Some(n),
        v => v.udata_value(),
    }
}

fn constant(e: &Entry, what: gimli::DwAt) -> Option<i128> {
    match e.attr_value(what).ok()?? {
        Value::Udata(n) => Some(n as i128),
        v => v.sdata_value().map(i128::from),
    }
}

/// The full path, with `/`. The compiler on Windows writes `E:\\src\\game` and `src\\main.rs`: that becomes
/// `E:/src/game/src/main.rs`, as the IDE writes paths.
fn absolute(folder: &str, dir: &str, name: &str) -> String {
    let mut root = "/".to_string();
    let mut v: Vec<String> = Vec::new();
    for part in [folder, dir, name] {
        let part = part.replace('\\', "/");
        let rest = match drive(&part) {
            Some(d) => {
                root = format!("{d}/");
                v.clear();
                &part[2..]
            }
            None if part.starts_with('/') => {
                root = "/".into();
                v.clear();
                &part[..]
            }
            None => &part[..],
        };
        for p in rest.split('/') {
            match p {
                "" | "." => {}
                ".." => _ = v.pop(),
                p => v.push(p.into()),
            }
        }
    }
    format!("{root}{}", v.join("/"))
}

/// `E:` of `E:/…`.
fn drive(p: &str) -> Option<&str> {
    let b = p.as_bytes();
    (b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':').then(|| &p[..2])
}

/// The compiler gives arrays no size and no name.
fn complete_array(types: &mut [Type], t: usize, depth: u32) {
    let TypeKind::Array { of, count } = types[t].kind else { return };
    // Only a damaged file has an array of itself.
    if depth < 16 {
        complete_array(types, of as usize, depth + 1);
    }
    types[t].size = types[of as usize].size.saturating_mul(count).min(0x1_0000);
    if types[t].name.is_empty() {
        types[t].name = format!("[{}; {count}]", types[of as usize].name);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths() {
        assert_eq!(absolute("/a/b", "src", "main.rs"), "/a/b/src/main.rs");
        assert_eq!(absolute("/a/b", "/sdk/c64/src", "lib.rs"), "/sdk/c64/src/lib.rs");
        assert_eq!(absolute("/a/b", "", "../c/./x.s"), "/a/c/x.s");
        assert_eq!(absolute("/a", "src", "/x/y.s"), "/x/y.s");
        // As the compiler on Windows writes them.
        assert_eq!(absolute(r"E:\src\game", "src", r"src\main.rs"), "E:/src/game/src/src/main.rs");
        assert_eq!(absolute(r"E:\src\game", r"F:\sdk\c64", r"src\lib.rs"), "F:/sdk/c64/src/lib.rs");
        assert_eq!(absolute(r"E:\a", "", r"..\b\x.s"), "E:/b/x.s");
        assert_eq!(absolute(r"E:\", "", "x.s"), "E:/x.s");
    }

    #[test]
    fn modules() {
        assert_eq!(module("_ZN3c646screen6COLUMN17h2e2691ee85baee3fE").unwrap(), "c64::screen");
        assert_eq!(module("c64_kernal_config"), None);
    }

    #[test]
    fn arrays_of_arrays() {
        let array = |of, count| Type { name: String::new(), size: 0, kind: TypeKind::Array { of, count } };
        let mut types = [array(1, 3), array(2, 5), Type { name: "u16".into(), size: 2, kind: TypeKind::Unsigned }];
        (0..3).for_each(|t| complete_array(&mut types, t, 0));
        assert_eq!((types[0].size, &types[0].name[..]), (30, "[[u16; 5]; 3]"));
        assert_eq!((types[1].size, &types[1].name[..]), (10, "[u16; 5]"));
    }

    #[test]
    fn what_is_no_program() {
        assert!(load(b"nothing", "/x").is_err());
    }
}
