//! The debug information of a C64 program, read from the linker's ELF file.
//!
//! [`Program`] answers: which source line is at an address, also inside of inlined functions;
//! at which addresses does a line begin; which variables are there, and where is their value.

mod lines;
mod load;
pub mod value;

use std::collections::HashMap;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{}", cc_lang::t!("the program has no debug information: Cargo.toml needs debug = 2 in [profile.release]"))]
    Missing,
    #[error("{}", cc_lang::t!("the debug information can't be read: {0}", .0))]
    Broken(String),
}

pub type Result<T> = std::result::Result<T, Error>;

impl From<gimli::Error> for Error {
    fn from(e: gimli::Error) -> Error {
        Error::Broken(e.to_string())
    }
}

impl From<object::Error> for Error {
    fn from(e: object::Error) -> Error {
        Error::Broken(e.to_string())
    }
}

pub type FileId = u32;
pub type ScopeId = u32;
pub type TypeId = u32;
pub(crate) const NONE: u32 = u32::MAX;

/// Addresses from `low` to `high`, without `high`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Range {
    pub low: u32,
    pub high: u32,
}

impl Range {
    pub fn contains(&self, a: u16) -> bool {
        (self.low..self.high).contains(&(a as u32))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Position {
    pub file: FileId,
    /// 0: the compiler doesn't say which line.
    pub line: u32,
}

#[derive(Clone, Debug)]
pub enum ScopeKind {
    Function,
    /// A copy of a function inside of another one, with the place of the call.
    Inlined(Position),
    Block,
}

/// A function, one that was inlined, or a block with variables.
#[derive(Clone, Debug)]
pub struct Scope {
    pub parent: Option<ScopeId>,
    pub kind: ScopeKind,
    /// With its modules: `my_game::player::walk`.
    pub name: String,
    pub ranges: Vec<Range>,
    pub variables: Vec<Variable>,
    frame_base: Vec<u8>,
}

#[derive(Clone, Debug)]
pub struct Variable {
    pub name: String,
    pub kind: Option<TypeId>,
    pub parameter: bool,
    place: Place,
}

impl Variable {
    /// The compiler has left it out, or the debugger can't read where it is.
    pub fn is_gone(&self) -> bool {
        matches!(&self.place, Place::Gone) || matches!(&self.place, Place::List(l) if l.is_empty())
    }
}

/// Where a variable's value is. The bytes are DWARF's little programs, which compute it.
#[derive(Clone, Debug)]
enum Place {
    /// For each part of the program another one.
    List(Vec<(Range, Vec<u8>)>),
    Always(Vec<u8>),
    Constant(Vec<u8>),
    /// The compiler has left it out.
    Gone,
}

#[derive(Clone, Debug)]
pub struct Type {
    pub name: String,
    pub size: u32,
    pub kind: TypeKind,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TypeKind {
    Unsigned,
    Signed,
    Float,
    Bool,
    Char,
    Pointer(Option<TypeId>),
    Array {
        of: TypeId,
        count: u32,
    },
    Struct(Vec<Member>),
    /// An `enum` without data: value and name.
    Names(Vec<(i128, String)>),
    /// An `enum` with data: where its number is, and what each number means.
    Enum {
        number: Option<Member>,
        variants: Vec<(Option<i128>, Member)>,
    },
    Unknown,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Member {
    pub name: String,
    pub offset: u32,
    pub of: TypeId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Symbol {
    pub name: String,
    pub address: u16,
    /// 0: not known.
    pub size: u16,
    pub code: bool,
}

/// A place in the source, seen from one address: with inlined functions there are several, the
/// innermost first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    /// None: assembly.
    pub scope: Option<ScopeId>,
    pub position: Position,
}

impl Frame {
    pub fn has_line(&self) -> bool {
        self.position.file != NONE && self.position.line != 0
    }
}

/// A part that was compiled on its own: a crate of Rust, or a file of assembly.
#[derive(Clone, Debug, Default)]
pub struct Unit {
    pub name: String,
    /// The compiler, and its version.
    pub producer: String,
    /// Of DWARF.
    pub version: u16,
    /// Its variables can be read: the debugger knows its compiler's numbers for registers.
    pub readable: bool,
    /// It says from which lines its code comes.
    pub lines: bool,
    /// Some of its code is in the program: the linker has left the rest out.
    pub code: bool,
}

pub struct Program {
    /// Full paths on Linux, where the program was built.
    pub files: Vec<String>,
    pub units: Vec<Unit>,
    /// The compiler said how calls use the stack (`.debug_frame`). Without it the callers are guessed.
    pub frames: bool,
    pub scopes: Vec<Scope>,
    pub types: Vec<Type>,
    pub statics: Vec<Variable>,
    /// Sorted by address.
    pub symbols: Vec<Symbol>,
    /// What is loaded into the C64's memory.
    pub parts: Vec<(u16, Vec<u8>)>,
    /// Where the compiler's zero page registers are.
    registers: HashMap<u8, u16>,
    /// For each address: the innermost scope, and the line.
    scope_at: Vec<ScopeId>,
    line_at: Vec<Position>,
    /// Where pieces of lines begin: these are surely instructions.
    starts: Vec<bool>,
    /// Of the files: do they belong to the project?
    ours: Vec<bool>,
}

impl Program {
    /// `project`: the folder of the person's own source files, on Linux.
    pub fn load(elf: &[u8], project: &str) -> Result<Program> {
        load::load(elf, project)
    }

    pub fn is_ours(&self, file: FileId) -> bool {
        self.ours.get(file as usize).copied().unwrap_or(false)
    }

    /// The file with this path. On Windows' drives capital letters make no difference.
    pub fn file(&self, path: &str) -> Option<FileId> {
        self.files.iter().position(|f| if on_windows(path) { f.eq_ignore_ascii_case(path) } else { f == path }).map(|i| i as FileId)
    }

    /// Is there code in the program that comes from a file whose path ends so? Files whose code
    /// wasn't needed are still in the list of files.
    pub fn has_code_from(&self, end: &str) -> bool {
        let ids: Vec<FileId> = self.files.iter().enumerate().filter(|(_, f)| f.ends_with(end)).map(|(i, _)| i as FileId).collect();
        !ids.is_empty() && self.line_at.iter().any(|p| ids.contains(&p.file))
    }

    pub fn symbol(&self, name: &str) -> Option<&Symbol> {
        self.symbols.iter().find(|s| s.name == name)
    }

    /// The function or variable at an address, and how far behind its beginning that is.
    pub fn symbol_at(&self, a: u16) -> Option<(&Symbol, u16)> {
        let n = self.symbols.partition_point(|s| s.address <= a);
        let last = self.symbols[..n].last()?;
        // Several names for the same place: the one that says how big it is comes last.
        let end = match last.size {
            0 => self.symbols.get(n).map_or(0x1_0000, |s| s.address as u32),
            size => last.address as u32 + size as u32,
        };
        ((a as u32) < end).then_some((last, a - last.address))
    }

    /// The program's byte as it was loaded.
    pub fn byte(&self, a: u16) -> Option<u8> {
        self.parts.iter().find_map(|(at, b)| b.get(a.checked_sub(*at)? as usize).copied())
    }

    /// The function that really exists at an address, not an inlined one.
    pub fn function_at(&self, a: u16) -> Option<ScopeId> {
        let mut s = self.scope_at[a as usize];
        while s != NONE {
            let scope = &self.scopes[s as usize];
            if matches!(scope.kind, ScopeKind::Function) {
                return Some(s);
            }
            s = scope.parent.unwrap_or(NONE);
        }
        None
    }

    /// The addresses of the function around `a`, also of one in assembly.
    pub fn body(&self, a: u16) -> Option<Range> {
        if let Some(f) = self.function_at(a) {
            return self.scopes[f as usize].ranges.iter().find(|r| r.contains(a)).copied();
        }
        let (s, _) = self.symbol_at(a).filter(|(s, _)| s.code)?;
        let next = self.symbols.iter().find(|x| x.address > s.address).map_or(0x1_0000, |x| x.address as u32);
        Some(Range { low: s.address as u32, high: if s.size > 0 { s.address as u32 + s.size as u32 } else { next } })
    }

    /// The places in the source at an address, the innermost function first.
    pub fn frames(&self, a: u16) -> Vec<Frame> {
        let mut position = self.line_at[a as usize];
        let mut scope = self.function_like(self.scope_at[a as usize]);
        if scope == NONE {
            return if position.file == NONE { vec![] } else { vec![Frame { scope: None, position }] };
        }
        let mut v = Vec::new();
        while scope != NONE {
            v.push(Frame { scope: Some(scope), position });
            let s = &self.scopes[scope as usize];
            match s.kind {
                ScopeKind::Inlined(call) => {
                    position = call;
                    scope = self.function_like(s.parent.unwrap_or(NONE));
                }
                _ => scope = NONE,
            }
        }
        v
    }

    /// The scope itself or the innermost one around it that isn't a mere block.
    fn function_like(&self, mut s: ScopeId) -> ScopeId {
        while s != NONE && matches!(self.scopes[s as usize].kind, ScopeKind::Block) {
            s = self.scopes[s as usize].parent.unwrap_or(NONE);
        }
        s
    }

    /// The innermost place in the source that counts: in the person's own files if `only_ours`.
    pub fn place(&self, a: u16, only_ours: bool) -> Option<Frame> {
        self.frames(a).into_iter().find(|f| f.has_line() && (!only_ours || self.is_ours(f.position.file)))
    }

    /// The variables that a frame can see at an address, inner blocks first.
    pub fn variables(&self, a: u16, frame: ScopeId) -> Vec<&Variable> {
        let mut v: Vec<&Variable> = Vec::new();
        let mut s = self.scope_at[a as usize];
        while s != NONE {
            let scope = &self.scopes[s as usize];
            if self.function_like(s) == frame {
                for x in &scope.variables {
                    // An inner variable hides an outer one with the same name.
                    if !v.iter().any(|y| y.name == x.name) {
                        v.push(x);
                    }
                }
            }
            s = if s == frame { NONE } else { scope.parent.unwrap_or(NONE) };
        }
        v
    }

    pub fn kind(&self, t: TypeId) -> &Type {
        &self.types[t as usize]
    }

    /// A program that has nothing but code, lines and functions: for tests of what is built on
    /// this. Files in `/project/` are the person's own.
    pub fn for_tests(code: (u16, Vec<u8>), files: &[&str], lines: &[(Range, u32, u32)], scopes: Vec<Scope>) -> Program {
        let mut p = Program::empty();
        p.files = files.iter().map(|f| f.to_string()).collect();
        p.ours = files.iter().map(|f| f.starts_with("/project/")).collect();
        for s in scopes.iter().filter(|s| matches!(s.kind, ScopeKind::Function)) {
            let r = s.ranges[0];
            p.symbols.push(Symbol { name: s.name.clone(), address: r.low as u16, size: (r.high - r.low) as u16, code: true });
        }
        p.symbols.sort_by_key(|s| s.address);
        p.parts = vec![code];
        for (r, file, line) in lines {
            p.add_line(*r, Position { file: *file, line: *line });
        }
        p.scopes = scopes;
        p.paint();
        p
    }

    fn empty() -> Program {
        Program {
            files: vec![],
            units: vec![],
            frames: false,
            scopes: vec![],
            types: vec![],
            statics: vec![],
            symbols: vec![],
            parts: vec![],
            registers: HashMap::new(),
            scope_at: vec![NONE; 0x1_0000],
            line_at: vec![Position { file: NONE, line: 0 }; 0x1_0000],
            starts: vec![false; 0x1_0000],
            ours: vec![],
        }
    }

    fn add_line(&mut self, r: Range, p: Position) {
        for a in r.low..r.high.min(0x1_0000) {
            self.line_at[a as usize] = p;
        }
        if let Some(s) = self.starts.get_mut(r.low as usize) {
            *s = true;
        }
    }

    /// Inner scopes come behind outer ones, so they win.
    fn paint(&mut self) {
        for (i, s) in self.scopes.iter().enumerate() {
            for r in &s.ranges {
                for a in r.low..r.high.min(0x1_0000) {
                    self.scope_at[a as usize] = i as ScopeId;
                }
            }
        }
    }
}

impl Scope {
    pub fn new(name: &str, kind: ScopeKind, parent: Option<ScopeId>, ranges: Vec<Range>) -> Scope {
        Scope { parent, kind, name: name.into(), ranges, variables: vec![], frame_base: vec![] }
    }
}

/// A path on a Windows drive (`E:/…`), or one that WSL had (`/mnt/e/…`): Windows doesn't tell `Game` from `game`.
pub(crate) fn on_windows(path: &str) -> bool {
    let b = path.as_bytes();
    path.starts_with("/mnt/") || (b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':')
}
