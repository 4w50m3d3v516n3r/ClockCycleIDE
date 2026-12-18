//! The debugger with a real program in a real VICE. Needs what a user needs, so it runs only on
//! request: `scripts/check.ps1 -All`. The variables are those of cc-build's `end_to_end.rs`.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use cc_build::{Host, Job};
use cc_debug::{Access, Bank, Bound, Breakpoint, Hits, Kind, Notice, Program, Reason, Result, Session, Step, Stopped};
use cc_vice::Model;

/// Ends VICE also when something fails before the debugger is there.
struct Emulator(cc_vice::Vice);

impl Drop for Emulator {
    fn drop(&mut self) {
        self.0.stop();
    }
}

struct Debugger {
    session: Session,
    notices: Receiver<Notice>,
    _vice: Emulator,
    main: String,
    /// The frame that the last stop chose.
    frame: Cell<usize>,
    prg: PathBuf,
    _dir: tempfile::TempDir,
}

impl Drop for Debugger {
    fn drop(&mut self) {
        // First the debugger, so that VICE listens to others again.
        let _ = self.session.call(|c| c.detach());
    }
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap().to_path_buf()
}

impl Debugger {
    fn new() -> Debugger {
        let sdk = std::env::var_os("CC_SDK").map(PathBuf::from).unwrap_or(root().parent().unwrap().join("c64power/c64-rs"));
        let host = Host { program: cc_build::tool_host_in(&root().join("app/src-tauri/resources")), sdk };
        let dir = tempfile::tempdir().unwrap();
        let project = host.create(dir.path(), "debug-test", "hello", &Job::default()).unwrap();
        let from = root().join("crates/cc-debug/testdata");
        std::fs::create_dir(project.join("asm")).unwrap();
        for (a, b) in [("main.rs", "src/main.rs"), ("build.rs", "build.rs"), ("asm/double.s", "asm/double.s")] {
            std::fs::copy(from.join(a), project.join(b)).unwrap();
        }
        let built = host.build(&project, false, &Job::default(), &|e| println!("{e:?}")).unwrap();
        let linux = host.project_to_host(&project).unwrap();
        let program = Program::load(&std::fs::read(host.to_local(&built.elf)).unwrap(), &linux).unwrap();
        let found = cc_vice::find(std::env::var_os("CC_VICE").map(PathBuf::from).as_deref()).expect("a VICE");
        let vice = Emulator(cc_vice::Vice::start(&found.path, None, Model::Pal, &dir.path().join("vicerc"), &["-minimized", "-sounddev", "dummy"]).unwrap());
        let (send, notices) = channel();
        // As a VICE that the IDE hasn't started is reached: by its address.
        let address = std::net::SocketAddr::from(([127, 0, 0, 1], vice.0.port()));
        let session = Session::start(program, |events| cc_debug::Vice::connect_to(address, events), move |n| _ = send.send(n)).unwrap();
        Debugger { session, notices, _vice: vice, frame: Cell::new(0), main: format!("{linux}/src/main.rs"), prg: host.to_local(&built.prg), _dir: dir }
    }

    fn launch(&self, stop: bool) {
        let prg = self.prg.clone();
        self.session.call(move |c| c.launch(&prg, stop)).unwrap();
    }

    /// Waits for the next stop.
    #[track_caller]
    fn stop(&self) -> Stopped {
        let until = Instant::now() + Duration::from_secs(40);
        loop {
            match self.notices.recv_timeout(until.saturating_duration_since(Instant::now())).expect("a stop") {
                Notice::Stopped(s) => {
                    self.frame.set(s.frame);
                    return s;
                }
                Notice::Ended { text } => panic!("{text}"),
                _ => {}
            }
        }
    }

    #[track_caller]
    fn at(&self, reason: Reason, line: u32) -> Stopped {
        let s = self.stop();
        let f = s.frames.iter().find(|f| f.ours).unwrap_or_else(|| panic!("{s:?}"));
        assert_eq!((s.reason, f.line), (reason, line), "{s:#?}");
        s
    }

    #[track_caller]
    fn step(&self, step: Step, line: u32) -> Stopped {
        self.session.call(move |c| c.step(step, false)).unwrap();
        self.at(Reason::Step, line)
    }

    fn go(&self) {
        self.session.call(|c| c.resume()).unwrap();
    }

    fn line(&self, line: u32) -> Kind {
        Kind::Line { file: self.main.clone(), line }
    }

    #[track_caller]
    fn set(&self, all: Vec<(Kind, &str, Hits)>) -> Vec<Bound> {
        let all =
            all.into_iter().zip(1..).map(|((kind, condition, hits), id)| Breakpoint { id, kind, enabled: true, condition: condition.into(), hits }).collect();
        self.session.call(move |c| c.set_breakpoints(all)).unwrap()
    }

    fn value(&self, what: &str) -> Result<String> {
        let (what, frame) = (what.to_string(), self.frame.get());
        self.session.call(move |c| c.evaluate(&what, frame)).map(|s| s.value)
    }
}

#[test]
#[ignore = "needs the SDK, its compiler and VICE"]
fn a_program_with_everything() {
    let d = Debugger::new();
    let none = Hits::Always;

    // --- the first line, and line by line from there
    d.launch(true);
    let s = d.at(Reason::Step, 46);
    assert!(s.frames[0].name.ends_with("start") || s.frames.iter().any(|f| f.name.ends_with("::start")), "{s:?}");
    d.step(Step::Over, 47);
    d.step(Step::Over, 48);
    let mut lines = Vec::new();
    for _ in 0..12 {
        d.session.call(|c| c.step(Step::Over, false)).unwrap();
        lines.push(d.stop().frames.iter().find(|f| f.ours).unwrap().line);
    }
    println!("lines from 48 on: {lines:?}");
    assert!(lines.windows(2).all(|w| w[0] != w[1]), "{lines:?}");
    assert!(lines.iter().all(|l| (49..=58).contains(l)), "not in the interrupt: {lines:?}");
    assert!(lines.contains(&52) && lines.contains(&57) && lines.contains(&58));

    // --- a breakpoint on a line, into a function, into assembly, and out again
    let b = d.set(vec![(d.line(52), "", none)]);
    assert_eq!((b[0].line, b[0].addresses.len(), &b[0].problem), (Some(52), 1, &None));
    d.go();
    assert_eq!(d.at(Reason::Breakpoint, 52).breakpoints, [1]);
    let s = d.step(Step::Into, 40);
    assert!(s.frames[0].name.ends_with("add_points"), "{s:?}");
    assert!(s.frames.iter().any(|f| f.line == 52 && !f.guess), "the caller: {s:?}");
    let mut s = d.step(Step::Into, 5);
    for _ in 0..3 {
        if s.frames[0].file.as_ref().is_some_and(|f| f.ends_with("asm/double.s")) {
            break;
        }
        s = d.step(Step::Into, 5);
    }
    assert!(s.frames[0].name.starts_with("double"), "{s:?}");
    d.step(Step::Over, 6);
    d.step(Step::Out, 40);
    d.step(Step::Out, 52);

    // --- variables
    d.set(vec![(d.line(42), "", none)]);
    d.go();
    d.at(Reason::Breakpoint, 42);
    let frame = d.frame.get();
    let locals = d.session.call(move |c| c.variables(frame)).unwrap();
    println!("{locals:#?}");
    let get = |n: &str| locals.iter().find(|v| v.name == n).unwrap();
    assert!(locals.iter().any(|v| v.name == "points") && locals.iter().any(|v| v.name == "sum"));
    let statics = d.session.call(|c| c.statics()).unwrap();
    println!("{statics:#?}");
    let score = statics.iter().find(|v| v.name == "SCORE").unwrap();
    // The compiler adds directly in SCORE, so `sum` has no place of its own. That is said.
    assert!(!get("twice").missing && get("sum").missing && get("sum").value.contains("optimised out"));
    assert_eq!(d.value("twice * 2 + 1").unwrap().split(' ').next().unwrap().parse::<u32>().unwrap(), number(&d, "twice").unwrap() * 2 + 1);
    let player = d.session.call(|c| c.children("PLAYER", 0)).unwrap();
    assert_eq!(player.iter().map(|v| &v.path[..]).collect::<Vec<_>>(), ["PLAYER.x", "PLAYER.lives", "PLAYER.direction"]);
    assert_eq!(d.value("PLAYER.lives").unwrap(), "3 ($0003)");
    assert_eq!(d.value("PLAYER.lives + 1 == 4").unwrap(), "1 ($01)");
    assert!(!score.expandable);
    let lines = statics.iter().find(|v| v.name == "LINES").unwrap();
    assert!(lines.value.contains("line: 100") && lines.kind == "[Raster; 1]", "{lines:?}");
    assert_eq!(d.value("PLAYER").unwrap().split(" {").next(), Some("Player"));
    assert!(d.value("nothing").unwrap_err().to_string().contains("there is no nothing here"));
    let at = score.address.unwrap();
    d.session.call(|c| c.assign("SCORE", "$1234", 0)).unwrap();
    assert_eq!(d.session.call(move |c| c.read(Bank::Ram, at, 2)).unwrap(), [0x34, 0x12]);
    assert_eq!(d.value("SCORE").unwrap(), "4660 ($1234)");

    // --- the values of Rust in a function that runs, and what can't be shown says why. The compiler
    // gives `moves` no place at all, and the others places only inside the loop.
    let b = d.set(vec![(d.line(77), "", none)]);
    d.go();
    d.at(Reason::Breakpoint, b[0].line.unwrap());
    let frame = d.frame.get();
    let locals = d.session.call(move |c| c.variables(frame)).unwrap();
    println!("{locals:#?}");
    let get = |n: &str| locals.iter().find(|v| v.name == n).unwrap_or_else(|| panic!("no {n}: {locals:?}"));
    let total = get("total");
    assert!(!total.missing && total.kind == "u8", "a local of a running function can be seen: {total:?}");
    // `best` has its value but not the byte that says Some or None; `pair` has a place only before the loop.
    for v in ["best", "pair"].map(get) {
        assert!(v.value.contains("optimised out") || v.value.contains("not available here"), "the gap is said: {v:?}");
    }
    let moves = get("moves");
    assert!(moves.missing && moves.value.contains("optimised out"), "{moves:?}");
    let statics = d.session.call(|c| c.statics()).unwrap();
    let path = statics.iter().find(|v| v.name.ends_with("PATH")).unwrap_or_else(|| panic!("{statics:#?}"));
    assert_eq!(path.value, "[Stand, Walk { dx: 1, steps: 3 }]", "{path:?}");
    let parts = d.session.call(|c| c.children("PATH", 0)).unwrap();
    assert_eq!(parts.iter().map(|v| v.name.as_str()).collect::<Vec<_>>(), ["0", "1"]);

    // --- the chips, what the VIC shows, the processor's history, the picture, the debug information
    let chips = d.session.call(|c| c.chips()).unwrap();
    assert_eq!(chips.iter().map(|c| c.name).collect::<Vec<_>>(), ["VIC-II", "SID", "CIA 1", "CIA 2"]);
    let d011 = chips[0].rows.iter().find(|r| r.address == 0xD011).unwrap();
    assert!(d011.meaning.starts_with("text; screen on, 25 rows"), "{d011:?}");
    let g = d.session.call(|c| c.graphics()).unwrap();
    assert_eq!((g.mode.as_str(), g.sprites.len(), g.text.len(), g.character_bytes.len()), ("text", 8, 1000, 2048));
    assert!(g.character_bytes.iter().any(|b| *b != 0) && g.note.is_none(), "the characters are there: {:?}", g.note);
    // Far enough back for the call of `weigh`: with Rust 1.100 it runs more than 64 instructions before line 77.
    let history = d.session.call(|c| c.history(512)).unwrap();
    assert_eq!(history.len(), 512);
    assert!(history.windows(2).all(|w| w[0].cycle < w[1].cycle), "the oldest first");
    let calls: Vec<_> = history.iter().filter(|e| e.text.starts_with("JSR")).map(|e| &e.text).collect();
    assert!(calls.iter().any(|t| t.contains("weigh")), "{calls:#?}");
    let screen = d.session.call(|c| c.screen()).unwrap();
    assert_eq!(screen.dots.len(), screen.width as usize * screen.height as usize);
    assert!(screen.dots.iter().all(|c| *c < 16) && screen.inner.2 == 320 && screen.inner.3 == 200, "{:?}", screen.inner);
    let modules = d.session.call(|c| Ok(c.modules())).unwrap();
    println!("{modules:#?}");
    assert!(modules.units.iter().any(|u| u.ours && u.readable && u.lines), "{:?}", modules.units);
    assert!(modules.units.iter().any(|u| u.name.ends_with("asm/double.s") && u.lines), "the .s file has lines (G-05)");
    assert!(modules.lines > 0.5);
    assert!(!modules.missing.iter().any(|m| m.what.starts_with("Lines for")), "only parts without code lack lines here: {:#?}", modules.missing);
    assert!(modules.missing.iter().any(|m| m.what.contains("weigh: moves")), "the gap is named: {:#?}", modules.missing);
    assert!(d.session.call(|c| Ok(c.abilities())).unwrap() == cc_debug::Abilities::ALL);

    // --- conditions: ours, and those that VICE can decide alone
    d.session.call(|c| c.assign("SCORE", "0", 0)).unwrap();
    d.set(vec![(d.line(42), "SCORE > 300 && twice != 0", none)]);
    d.go();
    d.at(Reason::Breakpoint, 42);
    let n: u32 = d.value("SCORE").unwrap().split(' ').next().unwrap().parse().unwrap();
    assert!((301..556).contains(&n), "{n}");
    d.set(vec![(Kind::Address { address: symbol(&d, "double") }, "A == $40", none)]);
    d.go();
    let s = d.at(Reason::Breakpoint, 5);
    assert_eq!(s.registers.a, 0x40);
    let b = d.set(vec![(d.line(42), "SCORE >", none), (d.line(2000), "", none)]);
    assert!(b[0].problem.as_ref().unwrap().contains("condition is wrong") && b[1].problem.is_some());

    // --- counting
    d.set(vec![(d.line(51), "", Hits::Equal { n: 5 })]);
    let x = number(&d, "TICKS");
    d.go();
    d.at(Reason::Breakpoint, 52);
    let b = d.session.call(|c| Ok(c.bound())).unwrap();
    assert_eq!(b[0].count, 5);
    assert!(x.is_some());

    // --- memory
    d.set(vec![(Kind::Memory { what: "SCORE".into(), access: Access::Write }, "", none)]);
    d.go();
    let s = d.stop();
    assert_eq!((s.reason, &s.breakpoints[..]), (Reason::Breakpoint, &[1][..]));
    assert!(s.frames.iter().any(|f| f.ours && f.name.ends_with("add_points")), "{s:?}");

    // --- lines of the picture: once for each picture
    d.set(vec![(Kind::Raster { line: 150 }, "", none)]);
    let mut pictures = Vec::new();
    for _ in 0..5 {
        d.go();
        let s = d.stop();
        assert_eq!(s.registers.line, 150);
        pictures.push(number(&d, "TICKS").unwrap());
    }
    assert!(pictures.windows(2).all(|w| w[1] == (w[0] + 1) % 256), "{pictures:?}");
    // Steps on such a line don't get stuck on it.
    for _ in 0..40 {
        d.session.call(|c| c.step(Step::Over, true)).unwrap();
        d.stop();
    }

    // --- instruction by instruction: never in the interrupt, unless somebody wants it
    d.set(vec![]);
    let handler = symbol(&d, "tick");
    let mut seen = false;
    for i in 0..1500 {
        d.session.call(|c| c.step(Step::Into, true)).unwrap();
        let s = d.stop();
        seen |= s.registers.pc == handler;
        assert!(!seen, "after {i} steps");
    }
    d.set(vec![(Kind::Address { address: handler }, "", none)]);
    d.go();
    let s = d.at(Reason::Breakpoint, 35);
    assert_eq!(s.registers.pc, handler);

    // --- pause, also with a change of the breakpoints while it runs
    d.set(vec![]);
    d.go();
    std::thread::sleep(Duration::from_millis(300));
    d.set(vec![(d.line(52), "SCORE == 1 && points == 0", none)]);
    assert!(d.session.call(|c| c.step(Step::Over, false)).is_err(), "it runs");
    d.session.call(|c| c.pause()).unwrap();
    // The condition names something that line 52 doesn't know: that stops, too, and says so.
    let s = d.stop();
    assert!(s.reason == Reason::Pause || s.text.contains("can't be decided"), "{s:?}");
    d.set(vec![]);

    // --- code
    let pc = d.session.call(|c| c.address_of("add_points", 0)).unwrap();
    let code = d.session.call(move |c| c.disassembly(pc, 4, 20)).unwrap();
    for l in &code {
        println!("{:04X} {:<28} {:?} {}", l.address, l.text, l.label, l.line);
    }
    assert_eq!(code.len(), 20);
    assert_eq!(code[4].address, pc);
    assert!(code[4].label.as_ref().unwrap().ends_with("add_points"));
    assert!(code.iter().any(|l| l.text == "JSR double"));

    // --- the processor crashes
    d.session
        .call(|c| {
            let pc = c.address_of("PC", 0)?;
            c.write(Bank::Ram, pc, &[0x02])
        })
        .unwrap();
    d.go();
    assert_eq!(d.stop().reason, Reason::Crash);
    assert!(d.session.call(|c| c.step(Step::Over, false)).is_err());

    // --- and from the beginning, without a stop
    d.launch(false);
    std::thread::sleep(Duration::from_millis(200));
    d.set(vec![(d.line(57), "", none)]);
    d.at(Reason::Breakpoint, 57);
}

fn number(d: &Debugger, what: &str) -> Option<u32> {
    d.value(what).ok()?.split(' ').next()?.parse().ok()
}

fn symbol(d: &Debugger, name: &str) -> u16 {
    let name = name.to_string();
    d.session.call(move |c| c.address_of(&name, 0)).unwrap()
}
