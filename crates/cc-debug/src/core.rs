//! The debugger itself. It lives on a thread of its own and gets two kinds of input: what
//! happens in the C64, and what the person wants.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::Path;
use std::rc::Rc;
use std::sync::mpsc::Receiver;
use std::time::Duration;

use cc_6502::{Flow, Instruction};
use cc_dwarf::value::Machine;
use cc_dwarf::{Frame, Program};

use crate::expression::{self, Context};
use crate::step::Plan;
use crate::target::{Abilities, Bank, Error, Event, Register, Registers, Result, Stop, Target, When, wrong};
use crate::types::{Bound, Breakpoint, Hits, Kind, Notice, Reason, Step, Stopped};

pub(crate) enum Input {
    Event(Event),
    Call(Box<dyn FnOnce(&mut Core) + Send>),
    End,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum State {
    /// The program is being loaded.
    Launching,
    Running,
    Stopped,
    Ended,
}

/// Bytes, and where they go.
pub type Pieces = Vec<(u16, Vec<u8>)>;

/// Until when the program runs.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Goal {
    /// Until a breakpoint.
    Run,
    /// Until the one place that was chosen.
    To,
    /// One instruction, also into an interrupt.
    Single,
    Instruction {
        into: bool,
    },
    /// Until another line. Without a beginning: until the person's own code.
    Line {
        from: Option<Frame>,
        into: bool,
    },
    /// Until the function has ended.
    Out {
        from: Frame,
    },
    /// The same for the function around an address, whatever comes behind it.
    OutOf {
        low: u32,
        high: u32,
    },
}

struct Armed {
    wish: Breakpoint,
    bound: Bound,
    stops: Vec<Stop>,
    numbers: Vec<u32>,
    /// What the target can't decide alone.
    condition: Option<expression::Expression>,
    /// For a line of the picture: it was reported, and the next one is not yet there. Without
    /// this, every instruction on the line would stop the program again.
    waiting: bool,
}

/// Stops of our own.
#[derive(Default)]
struct Own {
    begin: Option<u32>,
    end: Option<u32>,
    /// The SDK's function `breakpoint()`.
    call: Option<u32>,
    step: Vec<u32>,
}

pub struct Core {
    pub(crate) program: Program,
    pub(crate) target: RefCell<Box<dyn Target>>,
    pub(crate) abilities: Abilities,
    inputs: Receiver<Input>,
    pending: VecDeque<Input>,
    tell: Box<dyn Fn(Notice) + Send>,
    pub(crate) state: State,
    pub(crate) registers: Registers,
    goal: Goal,
    own: Own,
    breakpoints: Vec<Armed>,
    pausing: bool,
    /// The C64 runs one instruction and stops by itself.
    single: bool,
    loaded: bool,
    /// Stopping at the first line of the person's program.
    stop_at_start: bool,
    /// Step only through the person's own files.
    pub(crate) only_ours: bool,
    /// Go into interrupts, instruction by instruction.
    interrupts: bool,
    /// From which functions the person's code can be reached.
    reaching: RefCell<HashMap<u16, bool>>,
    /// What was read since the last stop.
    memory: RefCell<HashMap<u8, Rc<Vec<u8>>>>,
}

const WHOLE: (u16, u16) = (0, u16::MAX);
const LAST_LINE: u16 = 311;

impl Core {
    pub(crate) fn new(program: Program, target: Box<dyn Target>, inputs: Receiver<Input>, tell: Box<dyn Fn(Notice) + Send>) -> Core {
        Core {
            program,
            abilities: target.abilities(),
            target: RefCell::new(target),
            inputs,
            pending: VecDeque::new(),
            tell,
            state: State::Stopped,
            registers: Registers::default(),
            goal: Goal::Run,
            own: Own::default(),
            breakpoints: vec![],
            pausing: false,
            single: false,
            loaded: false,
            stop_at_start: false,
            only_ours: true,
            interrupts: false,
            reaching: RefCell::default(),
            memory: RefCell::default(),
        }
    }

    pub(crate) fn run(mut self) {
        loop {
            let input = match self.pending.pop_front() {
                Some(i) => i,
                None => match self.inputs.recv() {
                    Ok(i) => i,
                    Err(_) => break,
                },
            };
            match input {
                Input::Event(Event::Lost) => self.finish(&cc_lang::t!("The connection to VICE has ended.")),
                Input::Event(Event::Stopped { registers, hits }) => {
                    if let Err(e) = self.stopped(registers, hits) {
                        self.finish(&cc_lang::t!("The debugger had to end: {e}."));
                    }
                }
                Input::Call(f) => f(&mut self),
                Input::End => break,
            }
        }
        if self.state != State::Ended {
            let _ = self.target.borrow_mut().release();
        }
    }

    /// The debugger's end, for whatever reason. VICE goes on.
    fn finish(&mut self, text: &str) {
        if self.state != State::Ended {
            self.state = State::Ended;
            (self.tell)(Notice::Ended { text: text.into() });
        }
    }

    // --- what the person wants

    /// Loads the program and starts it.
    pub fn launch(&mut self, file: &Path, stop_at_start: bool) -> Result<()> {
        self.need_stop()?;
        let Some(begin) = self.program.symbol("_start").map(|s| s.address) else {
            return wrong(cc_lang::t!("the program has no beginning: it isn't from the C64 SDK"));
        };
        if !self.abilities.breakpoints {
            // Nothing can tell when it begins: it runs, and can be paused.
            self.target.get_mut().launch(file)?;
            (self.loaded, self.state) = (true, State::Running);
            (self.tell)(Notice::Running);
            return Ok(());
        }
        self.stop_at_start = stop_at_start;
        self.loaded = false;
        // It may be a new start: none of the old stops may disturb it.
        let own = std::mem::take(&mut self.own);
        let mut old: Vec<u32> = own.begin.into_iter().chain(own.end).chain(own.call).chain(own.step).collect();
        for b in &mut self.breakpoints {
            old.append(&mut b.numbers);
            b.bound.count = 0;
        }
        let t = self.target.get_mut();
        t.remove_stops(&old)?;
        self.own.begin = t.add_stops(&[Stop::at(begin, When::Always)])?.pop();
        t.launch(file)?;
        self.state = State::Launching;
        (self.tell)(Notice::Running);
        Ok(())
    }

    /// Debugs what runs already.
    pub fn attach(&mut self) -> Result<()> {
        self.need_stop()?;
        self.check_program()?;
        self.loaded = true;
        self.arm_all()?;
        self.goal = Goal::Run;
        self.go()
    }

    pub fn resume(&mut self) -> Result<()> {
        self.need_stop()?;
        self.goal = Goal::Run;
        self.go()
    }

    pub fn pause(&mut self) -> Result<()> {
        match self.state {
            State::Running => {
                self.pausing = true;
                self.target.get_mut().halt()?;
            }
            // The program isn't there yet. It stops when it begins.
            State::Launching => self.stop_at_start = true,
            State::Stopped | State::Ended => {}
        }
        Ok(())
    }

    /// Ends debugging; the program goes on without it.
    pub fn detach(&mut self) -> Result<()> {
        self.state = State::Ended;
        self.target.get_mut().release()
    }

    pub fn step(&mut self, step: Step, instruction: bool) -> Result<()> {
        self.need_stop()?;
        if !self.abilities.steps {
            return wrong(cc_lang::t!("this C64 can't go step by step"));
        }
        let pc = self.registers.pc;
        if Instruction::at(pc, |a| self.cpu(a)).flow() == Flow::Jam {
            return wrong(cc_lang::t!("the processor has crashed here. Only a new start helps"));
        }
        let place = self.program.place(pc, self.only_ours);
        self.goal = match (step, instruction) {
            (Step::Into | Step::Over, true) if self.interrupts => Goal::Single,
            (Step::Into, true) => Goal::Instruction { into: true },
            (Step::Over, true) => Goal::Instruction { into: false },
            (Step::Out, true) => match self.program.body(pc) {
                Some(r) => Goal::OutOf { low: r.low, high: r.high },
                None => Goal::Line { from: None, into: true },
            },
            (Step::Out, false) => place.map_or(Goal::Line { from: None, into: true }, |from| Goal::Out { from }),
            (s, false) => Goal::Line { from: place, into: s == Step::Into || place.is_none() },
        };
        self.advance()?;
        (self.tell)(Notice::Running);
        Ok(())
    }

    /// Until a line or an address, or until a breakpoint before it.
    pub fn run_to(&mut self, place: &Kind) -> Result<()> {
        self.need_stop()?;
        if !self.abilities.breakpoints {
            return wrong(cc_lang::t!("this C64 can't stop at a place"));
        }
        let (_, stops) = self.resolve(place)?;
        self.own.step = self.target.get_mut().add_stops(&stops)?;
        self.goal = Goal::To;
        self.go()
    }

    pub fn options(&mut self, only_ours: bool, interrupts: bool) {
        (self.only_ours, self.interrupts) = (only_ours, interrupts);
        self.reaching.borrow_mut().clear();
    }

    pub fn set_register(&mut self, r: Register, value: u16) -> Result<()> {
        self.need_stop()?;
        if r != Register::Pc && value > 255 {
            return wrong(cc_lang::t!("this register has only 8 bits: 0 to 255"));
        }
        self.target.get_mut().set_register(r, value)?;
        self.registers.set(r, value);
        Ok(())
    }

    pub fn write(&mut self, bank: Bank, first: u16, data: &[u8]) -> Result<()> {
        self.need_stop()?;
        self.target.get_mut().write(bank, first, data)?;
        self.memory.borrow_mut().clear();
        Ok(())
    }

    /// Changes the RAM, also while the program runs. `f` sees all of it and says what goes where.
    pub fn change_ram(&mut self, f: impl FnOnce(&[u8]) -> Option<Pieces>) -> Result<Option<Pieces>> {
        if !matches!(self.state, State::Running | State::Stopped) {
            return Ok(None);
        }
        self.quietly(|c| {
            let t = c.target.get_mut();
            let all = f(&t.read(Bank::Ram, 0, u16::MAX)?);
            for (at, bytes) in all.iter().flatten() {
                t.write(Bank::Ram, *at, bytes)?;
            }
            c.memory.borrow_mut().clear();
            Ok(all)
        })
    }

    /// All breakpoints anew. Gives where they are in the program. Also while it runs.
    pub fn set_breakpoints(&mut self, wishes: Vec<Breakpoint>) -> Result<Vec<Bound>> {
        self.quietly(|c| {
            let old = std::mem::take(&mut c.breakpoints);
            for w in wishes {
                let same = old.iter().find(|b| b.wish.id == w.id && b.wish.kind == w.kind && b.wish.condition == w.condition && b.wish.hits == w.hits);
                let mut armed = c.prepare(w, same.map_or(0, |b| b.bound.count));
                if !c.abilities.breakpoints && armed.wish.enabled {
                    armed.stops.clear();
                    armed.bound.problem = Some(cc_lang::t!("this C64 can't stop at breakpoints"));
                }
                c.breakpoints.push(armed);
            }
            let numbers: Vec<u32> = old.iter().flat_map(|b| b.numbers.iter().copied()).collect();
            c.target.get_mut().remove_stops(&numbers)?;
            // While the program is being loaded it would be too early.
            if c.loaded { c.arm_all() } else { Ok(()) }
        })?;
        Ok(self.bound())
    }

    pub fn bound(&self) -> Vec<Bound> {
        self.breakpoints.iter().map(|b| b.bound.clone()).collect()
    }

    fn need_stop(&self) -> Result<()> {
        if self.state == State::Stopped { Ok(()) } else { Err(Error::Running) }
    }

    // --- breakpoints

    fn prepare(&self, wish: Breakpoint, count: u32) -> Armed {
        let mut bound = Bound { id: wish.id, line: None, addresses: vec![], problem: None, count };
        let (mut stops, mut condition) = (vec![], None);
        match self.resolve(&wish.kind) {
            Ok((line, s)) => {
                bound.line = line;
                bound.addresses = s.iter().filter(|s| (s.first, s.last) != WHOLE).map(|s| s.first).collect();
                stops = s;
            }
            Err(e) => bound.problem = Some(e.to_string()),
        }
        if !wish.condition.trim().is_empty() {
            match expression::parse(&wish.condition) {
                Ok(e) => match e.for_vice().filter(|_| !matches!(wish.kind, Kind::Raster { .. })) {
                    Some(text) => stops.iter_mut().for_each(|s| s.when = When::Text(text.clone())),
                    None => condition = Some(e),
                },
                Err(e) => {
                    bound.problem = Some(cc_lang::t!("the condition is wrong: {e}"));
                    stops.clear();
                }
            }
        }
        if !wish.enabled {
            stops.clear();
        }
        Armed { wish, bound, stops, numbers: vec![], condition, waiting: false }
    }

    /// The line that it really is, and the stops for it.
    fn resolve(&self, kind: &Kind) -> Result<(Option<u32>, Vec<Stop>)> {
        match kind {
            Kind::Line { file, line } => {
                // The two must sound different: a file that isn't known at all is a hint at a wrong path.
                let Some(id) = self.program.file(file) else {
                    return wrong(cc_lang::t!("the program has no code from this file"));
                };
                let Some(spot) = self.program.bind(id, *line) else {
                    return wrong(cc_lang::t!("there is nothing in the program from this line on"));
                };
                Ok((Some(spot.line), spot.addresses.iter().map(|a| Stop::at(*a, When::Always)).collect()))
            }
            Kind::Address { address } => Ok((None, vec![Stop::at(*address, When::Always)])),
            Kind::Memory { what, access } => {
                let (first, last) = self.range(what)?;
                Ok((None, vec![Stop { first, last, access: *access, when: When::Always }]))
            }
            Kind::Raster { line } if *line > LAST_LINE => wrong(cc_lang::t!("the picture has only the lines 0 to {LAST_LINE}")),
            Kind::Raster { line } => Ok((None, vec![Stop { first: WHOLE.0, last: WHOLE.1, access: crate::Access::Execute, when: When::Line(*line) }])),
        }
    }

    /// `SCORE`, `$D020` or `$0400-$07E7`.
    fn range(&self, what: &str) -> Result<(u16, u16)> {
        let c = Context { program: &self.program, machine: self, registers: self.registers, frame: None };
        let one = |t: &str| c.addresses(&expression::parse(t)?);
        if let Some((a, b)) = what.split_once('-') {
            let (first, last) = (one(a)?.0, one(b)?.1);
            return if first <= last { Ok((first, last)) } else { wrong(cc_lang::t!("the first address must be the smaller one")) };
        }
        one(what)
    }

    fn arm_all(&mut self) -> Result<()> {
        let all: Vec<Stop> = self.breakpoints.iter().flat_map(|b| b.stops.iter().cloned()).collect();
        let mut numbers = self.target.get_mut().add_stops(&all)?.into_iter();
        for b in &mut self.breakpoints {
            b.numbers = numbers.by_ref().take(b.stops.len()).collect();
            b.waiting = false;
        }
        Ok(())
    }

    /// Does something while the program runs, which it doesn't notice.
    fn quietly<T>(&mut self, f: impl FnOnce(&mut Core) -> Result<T>) -> Result<T> {
        if self.state == State::Stopped {
            return f(self);
        }
        self.target.get_mut().halt()?;
        let (registers, hits) = self.next_stop()?;
        (self.registers, self.memory) = (registers, RefCell::default());
        let r = f(self);
        if hits.is_empty() && !self.single && !self.pausing {
            self.target.get_mut().resume()?;
        } else {
            // It has stopped by itself at the same moment.
            self.pending.push_front(Input::Event(Event::Stopped { registers, hits }));
        }
        r
    }

    /// The stop that must come now. Everything else waits.
    fn next_stop(&mut self) -> Result<(Registers, Vec<u32>)> {
        if let Some(i) = self.pending.iter().position(|i| matches!(i, Input::Event(Event::Stopped { .. })))
            && let Some(Input::Event(Event::Stopped { registers, hits })) = self.pending.remove(i)
        {
            return Ok((registers, hits));
        }
        loop {
            match self.inputs.recv_timeout(Duration::from_secs(5)) {
                Ok(Input::Event(Event::Stopped { registers, hits })) => return Ok((registers, hits)),
                Ok(i) => self.pending.push_back(i),
                Err(_) => return Err(Error::Target(cc_lang::t!("VICE doesn't stop"))),
            }
        }
    }

    // --- what happens in the C64

    fn stopped(&mut self, registers: Registers, hits: Vec<u32>) -> Result<()> {
        (self.registers, self.memory) = (registers, RefCell::default());
        match self.state {
            State::Stopped | State::Ended => return Ok(()),
            State::Launching => {
                return if self.own.begin.is_some_and(|b| hits.contains(&b)) {
                    self.begin()
                } else {
                    // Somebody else stopped it, or an old stop was still on its way.
                    self.target.get_mut().resume()
                };
            }
            State::Running => {}
        }
        if self.own.end.is_some_and(|e| hits.contains(&e)) {
            self.target.get_mut().release()?;
            self.finish(&cc_lang::t!("The program has ended."));
            return Ok(());
        }
        let mut reached = Vec::new();
        let mut text = String::new();
        for i in 0..self.breakpoints.len() {
            if !self.breakpoints[i].numbers.iter().any(|n| hits.contains(n)) {
                continue;
            }
            if self.breakpoints[i].waiting {
                self.next_picture(i, false)?;
                continue;
            }
            match self.counts(i) {
                Ok(true) => reached.push(self.breakpoints[i].wish.id),
                Ok(false) => {}
                Err(e) => {
                    text = cc_lang::t!("The condition \"{}\" can't be decided: {e}", self.breakpoints[i].wish.condition);
                    reached.push(self.breakpoints[i].wish.id);
                }
            }
        }
        if !reached.is_empty() {
            return self.publish(Reason::Breakpoint, reached, text);
        }
        if self.own.call.is_some_and(|c| hits.contains(&c)) {
            // On to the line behind the call.
            self.clear_step()?;
            self.goal = Goal::Line { from: None, into: true };
            return self.advance();
        }
        if self.pausing {
            return self.publish(Reason::Pause, vec![], text);
        }
        if hits.iter().any(|h| self.own.step.contains(h)) || (hits.is_empty() && self.single) {
            return self.step_on();
        }
        if hits.is_empty() {
            let crashed = Instruction::at(registers.pc, |a| self.cpu(a)).flow() == Flow::Jam;
            return self.publish(if crashed { Reason::Crash } else { Reason::Pause }, vec![], text);
        }
        self.run_on()
    }

    /// Is this hit one that the person wants to see?
    fn counts(&mut self, i: usize) -> Result<bool> {
        if let Some(c) = &self.breakpoints[i].condition {
            let frame = self.program.place(self.registers.pc, self.only_ours).and_then(|f| f.scope);
            if !self.context(frame).is_true(c)? {
                return Ok(false);
            }
        }
        let b = &mut self.breakpoints[i];
        b.bound.count += 1;
        let n = b.bound.count;
        Ok(match b.wish.hits {
            Hits::Always => true,
            Hits::Equal { n: want } => n == want,
            Hits::From { n: want } => n >= want,
            Hits::Every { n: want } => n.is_multiple_of(want.max(1)),
        })
    }

    /// The program is loaded and has not run yet.
    fn begin(&mut self) -> Result<()> {
        self.target.get_mut().remove_stops(&self.own.begin.take().into_iter().collect::<Vec<_>>())?;
        self.check_program()?;
        self.loaded = true;
        self.arm_all()?;
        let mut at = |name: &str| -> Result<Option<u32>> {
            let Some(a) = self.program.symbol(name).map(|s| s.address) else { return Ok(None) };
            Ok(self.target.get_mut().add_stops(&[Stop::at(a, When::Always)])?.pop())
        };
        self.own.end = at("__after_main")?;
        self.own.call = at("c64_breakpoint")?;
        self.state = State::Running;
        if self.stop_at_start {
            self.goal = Goal::Line { from: None, into: true };
            return self.advance();
        }
        self.goal = Goal::Run;
        self.run_on()
    }

    /// Is the program in the C64 the one that the debug information belongs to?
    fn check_program(&self) -> Result<()> {
        let Some((at, code)) = self.program.parts.iter().max_by_key(|p| p.1.len()) else { return Ok(()) };
        let n = code.len().min(64);
        let there: Vec<u8> = (0..n).map(|i| self.ram(at.wrapping_add(i as u16))).collect();
        if there == code[..n] { Ok(()) } else { wrong(cc_lang::t!("another program is in the C64 than the one that was built")) }
    }

    fn publish(&mut self, reason: Reason, breakpoints: Vec<u32>, text: String) -> Result<()> {
        self.clear_step()?;
        self.pausing = false;
        self.state = State::Stopped;
        let frames = self.frames();
        let frame = frames.iter().position(|f| f.ours).filter(|_| self.only_ours).unwrap_or(0);
        let stopped = Stopped { reason, breakpoints, text, registers: self.registers, frames, frame };
        (self.tell)(Notice::Breakpoints { all: self.bound() });
        (self.tell)(Notice::Stopped(stopped));
        Ok(())
    }

    fn clear_step(&mut self) -> Result<()> {
        let old = std::mem::take(&mut self.own.step);
        self.target.get_mut().remove_stops(&old)
    }

    /// From a standstill, on the person's request.
    fn go(&mut self) -> Result<()> {
        self.run_on()?;
        (self.tell)(Notice::Running);
        Ok(())
    }

    fn run_on(&mut self) -> Result<()> {
        for i in 0..self.breakpoints.len() {
            let b = &self.breakpoints[i];
            if matches!(b.wish.kind, Kind::Raster { line } if line == self.registers.line) && !b.waiting && !b.numbers.is_empty() {
                self.next_picture(i, true)?;
            }
        }
        self.memory = RefCell::default();
        self.target.get_mut().resume()?;
        self.state = State::Running;
        self.single = false;
        Ok(())
    }

    /// A breakpoint on a line of the picture: wait until the line is over, or for the line again.
    fn next_picture(&mut self, i: usize, wait: bool) -> Result<()> {
        let b = &mut self.breakpoints[i];
        let Kind::Raster { line } = b.wish.kind else { return Ok(()) };
        let when = if wait { When::OtherLine(line) } else { When::Line(line) };
        let stop = Stop { first: WHOLE.0, last: WHOLE.1, access: crate::Access::Execute, when };
        let t = self.target.get_mut();
        t.remove_stops(&std::mem::take(&mut b.numbers))?;
        b.numbers = t.add_stops(&[stop])?;
        b.waiting = wait;
        Ok(())
    }

    // --- steps

    /// One of the step's stops was reached. Is this the place?
    fn step_on(&mut self) -> Result<()> {
        self.clear_step()?;
        let pc = self.registers.pc;
        let there = match self.goal {
            Goal::Run => return self.run_on(),
            Goal::To | Goal::Single | Goal::Instruction { .. } => true,
            Goal::OutOf { .. } => !self.inside(pc),
            Goal::Line { .. } | Goal::Out { .. } => {
                let place = self.program.place(pc, self.only_ours);
                !self.inside(pc) && place.is_some_and(|f| !self.program.is_leftover(pc, &f))
            }
        };
        if there {
            return self.publish(Reason::Step, vec![], String::new());
        }
        // The function has ended, and its caller isn't the person's code: go on to the next place
        // that is, also into a function that is called from there.
        if let Goal::Line { from: Some(from), .. } | Goal::Out { from } = self.goal
            && !self.belongs(pc, &from)
            && self.program.place(pc, self.only_ours).is_none()
        {
            self.goal = Goal::Line { from: None, into: true };
        }
        self.advance()
    }

    /// Runs on until the program leaves what belongs to the step.
    fn advance(&mut self) -> Result<()> {
        if self.goal == Goal::Single {
            return self.run_one();
        }
        let known = RefCell::new(HashMap::new());
        let plan = Plan {
            read: &|a| self.cpu(a),
            inside: &|a| self.inside(a),
            enter: &|a| *known.borrow_mut().entry(a).or_insert_with(|| self.enters(a)),
            function: &|a| self.program.body(a).map(|r| r.low as u16),
        };
        let Some(places) = plan.stops(&self.registers) else {
            // BRK leads into the KERNAL; from there as from everywhere.
            if !matches!(self.goal, Goal::Instruction { .. }) {
                self.goal = Goal::Line { from: None, into: true };
            }
            return self.run_one();
        };
        let stops: Vec<Stop> = places.into_iter().map(|(a, sp)| Stop::at(a, sp.map_or(When::Always, When::Stack))).collect();
        self.own.step = self.target.get_mut().add_stops(&stops)?;
        self.run_on()
    }

    fn run_one(&mut self) -> Result<()> {
        self.target.get_mut().advance()?;
        self.state = State::Running;
        self.single = true;
        Ok(())
    }

    /// Is the address still in the function where the step began?
    fn belongs(&self, a: u16, from: &Frame) -> bool {
        match from.scope {
            Some(s) => self.program.frames(a).iter().any(|f| f.scope == Some(s)),
            None => self.program.frames(a).first().is_some_and(|f| f.scope.is_none() && f.position.file == from.position.file),
        }
    }

    fn inside(&self, a: u16) -> bool {
        match &self.goal {
            Goal::Line { from, into } => {
                let place = self.program.place(a, self.only_ours);
                let Some(from) = from else { return place.is_none() };
                if *into {
                    // An instruction that belongs to no line isn't a place to stop.
                    return place.is_none_or(|p| p == *from) || self.program.frames(a).first().is_some_and(|f| !f.has_line());
                }
                let same = if from.scope.is_some() { self.program.frames(a).into_iter().find(|f| f.scope == from.scope) } else { place };
                same.map_or(place.is_none(), |f| f.position == from.position || !f.has_line())
            }
            Goal::Out { from } => self.belongs(a, from) || self.program.place(a, self.only_ours).is_none(),
            Goal::OutOf { low, high } => (*low..*high).contains(&(a as u32)),
            _ => false,
        }
    }

    /// Does the step stop in a function that is called on its way?
    fn enters(&self, f: u16) -> bool {
        match self.goal {
            Goal::Instruction { into } => into,
            Goal::Line { into: true, .. } => {
                if let Some(r) = self.reaching.borrow().get(&f) {
                    return *r;
                }
                let r = self.reaches_ours(f);
                self.reaching.borrow_mut().insert(f, r);
                r
            }
            _ => false,
        }
    }

    /// Can a function get to the person's code, also through others? Calls through pointers can
    /// lead everywhere.
    fn reaches_ours(&self, f: u16) -> bool {
        let mut seen = HashSet::new();
        let mut todo = vec![f];
        while let Some(f) = todo.pop() {
            let Some(body) = self.program.body(f) else { continue };
            if !seen.insert(body.low) {
                continue;
            }
            if (body.low..body.high).any(|a| self.program.place(a as u16, self.only_ours).is_some()) {
                return true;
            }
            for i in self.program.instructions(body) {
                match i.flow() {
                    Flow::JumpIndirect(_) => return true,
                    Flow::Call(t) | Flow::Jump(t) | Flow::Branch(t) => todo.push(t),
                    _ => {}
                }
            }
        }
        false
    }

    // --- the stopped C64

    pub(crate) fn bank(&self, bank: Bank) -> Result<Rc<Vec<u8>>> {
        if let Some(m) = self.memory.borrow().get(&(bank as u8)) {
            return Ok(m.clone());
        }
        let m = Rc::new(self.target.borrow_mut().read(bank, 0, u16::MAX)?);
        if m.len() != 0x1_0000 {
            return Err(Error::Target(cc_lang::t!("VICE sent too little memory")));
        }
        self.memory.borrow_mut().insert(bank as u8, m.clone());
        Ok(m)
    }

    pub(crate) fn cpu(&self, a: u16) -> u8 {
        self.bank(Bank::Cpu).map_or(0, |m| m[a as usize])
    }

    pub(crate) fn ram(&self, a: u16) -> u8 {
        self.bank(Bank::Ram).map_or(0, |m| m[a as usize])
    }

    pub(crate) fn context(&self, frame: Option<u32>) -> Context<'_> {
        Context { program: &self.program, machine: self, registers: self.registers, frame }
    }
}

/// For reading variables: they are in the RAM, also under the ROMs. Only the chips' addresses
/// are read as the processor does it.
impl Drop for Core {
    fn drop(&mut self) {
        // The windows must not wait for a debugger that has crashed.
        if std::thread::panicking() {
            self.finish(&cc_lang::t!("The debugger has had an error in itself and had to end. The program runs on in VICE."));
        }
    }
}

impl Machine for Core {
    fn a(&self) -> u8 {
        self.registers.a
    }
    fn x(&self) -> u8 {
        self.registers.x
    }
    fn y(&self) -> u8 {
        self.registers.y
    }
    fn read(&self, address: u16, count: u32) -> Vec<u8> {
        (0..count).map(|i| address.wrapping_add(i as u16)).map(|a| if (0xD000..0xE000).contains(&a) { self.cpu(a) } else { self.ram(a) }).collect()
    }
}
