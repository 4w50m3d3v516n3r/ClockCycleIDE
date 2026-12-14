//! From a line of the source to the addresses where it begins.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use cc_6502::{Flow, Instruction};

use crate::{FileId, Frame, NONE, Program, Range, ScopeId};

/// Where a breakpoint for a line really goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spot {
    /// The line itself or the next one that the program has.
    pub line: u32,
    /// Several if the line is in the program several times, as in a generic or inlined function.
    pub addresses: Vec<u16>,
}

impl Program {
    /// The line, or the first one behind it that has instructions.
    pub fn bind(&self, file: FileId, line: u32) -> Option<Spot> {
        let mut best = u32::MAX;
        // One group for each copy of the function.
        let mut groups: BTreeMap<ScopeId, BTreeSet<u16>> = BTreeMap::new();
        for a in 0..=u16::MAX {
            if self.line_at[a as usize].file == NONE && self.scope_at[a as usize] == NONE {
                continue;
            }
            for f in self.frames(a) {
                let p = f.position;
                if p.file != file || p.line < line.max(1) || p.line > best {
                    continue;
                }
                if p.line < best {
                    best = p.line;
                    groups.clear();
                }
                groups.entry(f.scope.unwrap_or(NONE)).or_default().insert(a);
            }
        }
        let mut addresses: Vec<u16> = groups.iter().flat_map(|(scope, set)| if *scope == NONE { runs(set) } else { self.entries(set) }).collect();
        addresses.sort_unstable();
        addresses.dedup();
        (!addresses.is_empty()).then_some(Spot { line: best, addresses })
    }

    /// Where the program comes into these addresses from outside. An entry that is only reached
    /// after another one of them doesn't count: the line has begun already, and stopping at it
    /// again would only confuse.
    fn entries(&self, set: &BTreeSet<u16>) -> Vec<u16> {
        let first = *set.first().expect("not empty");
        let Some(body) = self.function_at(first).map(|f| self.scopes[f as usize].ranges.clone()) else { return runs(set) };
        let code: HashMap<u16, Instruction> = body.iter().flat_map(|r| self.instructions(*r)).map(|i| (i.address, i)).collect();
        let begin = body[0].low as u16;
        let mut returns = HashMap::new();
        let next: HashMap<u16, Vec<u16>> = code.values().map(|i| (i.address, self.successors(i, &mut returns))).collect();
        let mut entries: BTreeSet<u16> =
            next.iter().filter(|(a, _)| !set.contains(a)).flat_map(|(_, n)| n.iter().copied()).filter(|a| set.contains(a) && code.contains_key(a)).collect();
        if set.contains(&begin) {
            entries.insert(begin);
        }
        if entries.is_empty() {
            return runs(set);
        }
        let all = reachable(&next, begin, None);
        let mut kept: Vec<u16> = entries.iter().copied().collect();
        for e in &entries {
            let reach = reachable(&next, begin, Some(*e));
            // Once `e` has gone as a useless one, it can't make others useless.
            if kept.contains(e) {
                kept.retain(|k| k == e || !all.contains(k) || reach.contains(k));
            }
        }
        kept
    }

    /// Without the way behind a call that never comes back, such as one to the panic handler.
    fn successors(&self, i: &Instruction, returns: &mut HashMap<u16, bool>) -> Vec<u16> {
        match i.flow() {
            Flow::Call(t) if !self.returns(t, returns) => vec![],
            Flow::Next | Flow::Call(_) => vec![i.next()],
            Flow::Branch(t) => vec![i.next(), t],
            Flow::Jump(t) => vec![t],
            _ => vec![],
        }
    }

    fn returns(&self, f: u16, known: &mut HashMap<u16, bool>) -> bool {
        if let Some(r) = known.get(&f) {
            return *r;
        }
        let Some(body) = self.function_at(f).and_then(|_| self.body(f)) else { return true };
        // For functions that call each other: nobody has seen a way out yet.
        known.insert(f, false);
        let r = self.instructions(body).iter().any(|i| match i.flow() {
            Flow::Return | Flow::ReturnFromInterrupt | Flow::JumpIndirect(_) => true,
            Flow::Jump(t) if !body.contains(t) => self.returns(t, known),
            _ => false,
        });
        known.insert(f, r);
        r
    }

    /// Is this only a piece that the compiler has moved away from its line, such as the loading
    /// of a number? Going there step by step would look like a jump for no reason.
    pub fn is_leftover(&self, a: u16, frame: &Frame) -> bool {
        let here = |x: u16| self.frames(x).iter().any(|f| f == frame);
        let mut x = a;
        while here(x) {
            let i = Instruction::at(x, |a| self.byte(a).unwrap_or(0));
            // LDA, LDX, LDY with a number; TAX, TAY, TXA, TYA; CLC, SEC.
            if !matches!(i.bytes()[0], 0xA9 | 0xA2 | 0xA0 | 0xAA | 0xA8 | 0x8A | 0x98 | 0x18 | 0x38) {
                return false;
            }
            x = i.next();
        }
        !self.bind(frame.position.file, frame.position.line).is_some_and(|s| s.addresses.contains(&a))
    }

    /// The instructions in a range, one behind the other. Where a line begins, there is one for
    /// sure: that corrects a wrong reading behind data.
    pub fn instructions(&self, r: Range) -> Vec<Instruction> {
        self.instructions_with(r, |a| self.byte(a).unwrap_or(0))
    }

    /// The same with the bytes that are in the memory now.
    pub fn instructions_with(&self, r: Range, read: impl Fn(u16) -> u8) -> Vec<Instruction> {
        let mut v = Vec::new();
        let mut a = r.low;
        while a < r.high.min(0x1_0000) {
            let i = Instruction::at(a as u16, &read);
            let end = a + i.bytes().len() as u32;
            let sure = (a + 1..end).find(|x| self.starts.get(*x as usize).copied().unwrap_or(false));
            if sure.is_none() {
                v.push(i);
            }
            a = sure.unwrap_or(end);
        }
        v
    }

    /// Is this surely the first byte of an instruction?
    pub fn is_start(&self, a: u16) -> bool {
        self.starts[a as usize] || self.symbols.binary_search_by(|s| s.address.cmp(&a)).is_ok_and(|i| self.symbols[i].code)
    }
}

/// The first address of each piece without a gap.
fn runs(set: &BTreeSet<u16>) -> Vec<u16> {
    set.iter().copied().filter(|a| a.checked_sub(1).is_none_or(|b| !set.contains(&b))).collect()
}

fn reachable(next: &HashMap<u16, Vec<u16>>, begin: u16, without: Option<u16>) -> BTreeSet<u16> {
    let mut seen = BTreeSet::new();
    let mut todo = vec![begin];
    while let Some(a) = todo.pop() {
        if Some(a) == without || !seen.insert(a) {
            continue;
        }
        todo.extend(next.get(&a).into_iter().flatten());
    }
    seen
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Position, Scope, ScopeKind};

    const R: fn(u32, u32) -> Range = |low, high| Range { low, high };

    /// A loop whose head the compiler has put into two places, a function of the SDK that was
    /// inlined, and a comment.
    fn program() -> Program {
        let code = vec![
            0xA2, 0x05, // 1000 LDX #5        line 10: for
            0xA9, 0x06, // 1002 LDA #6        inlined, called in line 11
            0x8D, 0x20, 0xD0, // 1004 STA $D020
            0xCA, // 1007 DEX                 line 10 again
            0xD0, 0xF8, // 1008 BNE 1002
            0x60, // 100A RTS                 line 14
        ];
        let call = Position { file: 0, line: 11 };
        Program::for_tests(
            (0x1000, code),
            &["/project/src/main.rs", "/sdk/reg.rs"],
            &[(R(0x1000, 0x1002), 0, 10), (R(0x1002, 0x1007), 1, 224), (R(0x1007, 0x100A), 0, 10), (R(0x100A, 0x100B), 0, 14)],
            vec![
                Scope::new("start", ScopeKind::Function, None, vec![R(0x1000, 0x100B)]),
                Scope::new("write", ScopeKind::Inlined(call), Some(0), vec![R(0x1002, 0x1007)]),
            ],
        )
    }

    #[test]
    fn a_line_begins_once() {
        let p = program();
        let at = |line| p.bind(0, line).map(|s| (s.line, s.addresses));
        assert_eq!(at(10), Some((10, vec![0x1000])));
        // Only known as the place of a call.
        assert_eq!(at(11), Some((11, vec![0x1002])));
        assert_eq!(at(12), Some((14, vec![0x100A])));
        assert_eq!(at(15), None);
        assert_eq!(p.bind(1, 224).unwrap().addresses, [0x1002]);
    }

    #[test]
    fn places_from_the_inside_out() {
        let p = program();
        assert_eq!(p.frames(0x1004).iter().map(|f| f.position.line).collect::<Vec<_>>(), [224, 11]);
        assert_eq!(p.place(0x1004, true).unwrap().position, Position { file: 0, line: 11 });
        assert_eq!(p.place(0x1004, false).unwrap().position, Position { file: 1, line: 224 });
        assert_eq!(p.place(0x2000, false), None);
        assert_eq!(p.symbol_at(0x1004).map(|(s, n)| (s.name.as_str(), n)), Some(("start", 4)));
    }
}
