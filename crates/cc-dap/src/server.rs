//! The requests of the Debug Adapter Protocol, answered with `cc-debug`.

use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use cc_build::{Host, Job, Place, wsl};
use cc_debug::{Access, Bank, Bound, Breakpoint, Core, Hits, Kind, Notice, Program, Reason, Register, Session, Shown, Step, Stopped};
use cc_project::settings::{Model, Output};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::protocol;

type R<T> = Result<T, String>;

fn text(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// What the IDE's settings dialog has written: the same for VS Code.
#[derive(Default, Deserialize)]
#[serde(default)]
pub struct Config {
    sdk: Option<PathBuf>,
    vice: Option<PathBuf>,
    distro: Option<String>,
}

/// From `launch.json`. What isn't there comes from the IDE's settings.
#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Launch {
    project: PathBuf,
    stop_on_entry: bool,
    just_my_code: Option<bool>,
    step_into_interrupts: bool,
    sdk: Option<PathBuf>,
    vice: Option<PathBuf>,
    linux: Option<String>,
}

/// What VS Code can open in its Variables window.
#[derive(Clone)]
enum Group {
    Locals(usize),
    Statics,
    Registers,
    Inside(String, usize),
}

/// VS Code sends breakpoints in groups, and always a whole group.
#[derive(Clone, PartialEq, Eq, Hash)]
enum Set {
    /// A file, as the compiler knows it.
    File(String),
    Functions,
    Data,
    Instructions,
}

#[derive(Default)]
struct State {
    host: Option<Host>,
    session: Option<Arc<Session>>,
    vice: Option<cc_vice::Vice>,
    /// What to start when VS Code has sent all breakpoints.
    ready: Option<(PathBuf, bool)>,
    job: Option<Job>,
    breakpoints: HashMap<Set, Vec<(Breakpoint, Option<String>)>>,
    next_id: u32,
    groups: Vec<Group>,
    stopped: Option<Stopped>,
}

pub struct Server {
    /// The folder with the IDE's settings.
    settings: PathBuf,
    toolhost: PathBuf,
    out: Mutex<(Box<dyn Write + Send>, u64)>,
    state: Mutex<State>,
}

fn file_name(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

/// `5`, `= 5`: only that hit. `>= 5`: from then on. `% 5`: every fifth.
fn hits(t: &str) -> R<Hits> {
    let t = t.trim();
    if t.is_empty() {
        return Ok(Hits::Always);
    }
    let at = t.find(|c: char| c.is_ascii_digit()).unwrap_or(t.len());
    let n: u32 = t[at..].trim().parse().ok().filter(|n| *n > 0).ok_or_else(|| format!("\"{t}\" is no hit count: write 5, >= 5 or % 5"))?;
    match t[..at].trim() {
        "" | "=" | "==" => Ok(Hits::Equal { n }),
        ">=" => Ok(Hits::From { n }),
        ">" => Ok(Hits::From { n: n + 1 }),
        "%" => Ok(Hits::Every { n }),
        x => Err(format!("\"{x}\" isn't known for hit counts: write 5, >= 5 or % 5")),
    }
}

/// VS Code has no breakpoints for lines of the picture. In its list of functions one can write
/// `raster 120` or an address.
fn function(name: &str) -> Option<Kind> {
    let t = name.trim();
    let lower = t.to_lowercase();
    if let Some(n) = lower.strip_prefix("raster").or(lower.strip_prefix("line")) {
        return n.trim().parse().ok().map(|line| Kind::Raster { line });
    }
    let hex = t.strip_prefix('$').or(t.strip_prefix("0x"))?;
    u16::from_str_radix(hex, 16).ok().map(|address| Kind::Address { address })
}

fn address(v: &Value) -> R<u16> {
    let t = v.as_str().unwrap_or_default();
    let n = t.strip_prefix("0x").and_then(|h| u32::from_str_radix(h, 16).ok()).or(t.parse().ok());
    n.and_then(|n| u16::try_from(n).ok()).ok_or_else(|| format!("\"{t}\" is no address of the C64"))
}

fn reference(a: u16) -> String {
    format!("0x{a:04x}")
}

impl Server {
    pub fn new(settings: PathBuf, toolhost: PathBuf, out: Box<dyn Write + Send>) -> Arc<Server> {
        Arc::new(Server { settings, toolhost, out: Mutex::new((out, 0)), state: Mutex::default() })
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn send(&self, mut m: Value) {
        let mut out = self.out.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        out.1 += 1;
        m["seq"] = out.1.into();
        // VS Code is gone: the next read ends the program.
        let _ = protocol::write(&mut out.0, &m);
    }

    fn event(&self, name: &str, body: Value) {
        self.send(json!({ "type": "event", "event": name, "body": body }));
    }

    fn log(&self, t: &str) {
        self.event("output", json!({ "category": "console", "output": format!("{}\n", t.trim_start_matches('\r').trim_end()) }));
    }

    fn answer(&self, request: &Value, result: R<Value>) {
        let mut m = json!({ "type": "response", "request_seq": request["seq"], "command": request["command"], "success": result.is_ok() });
        match result {
            Ok(body) => m["body"] = body,
            Err(e) => {
                m["message"] = e.clone().into();
                m["body"] = json!({ "error": { "id": 1, "format": e, "showUser": true } });
            }
        }
        self.send(m);
    }

    /// false: it is the end.
    pub fn handle(self: &Arc<Server>, request: Value) -> bool {
        let arguments = request["arguments"].clone();
        match request["command"].as_str().unwrap_or_default() {
            // Building takes a while, and somebody may want to stop it.
            "launch" => {
                let me = self.clone();
                std::thread::spawn(move || {
                    let result = me.launch(arguments);
                    let good = result.is_ok();
                    me.answer(&request, result.map(|()| Value::Null));
                    if good {
                        // Now VS Code sends its breakpoints.
                        me.event("initialized", Value::Null);
                    } else {
                        me.event("terminated", Value::Null);
                    }
                });
            }
            "disconnect" => {
                self.end(arguments["terminateDebuggee"].as_bool().unwrap_or(true));
                self.answer(&request, Ok(Value::Null));
                return false;
            }
            command => {
                let result = self.request(command, &arguments);
                self.answer(&request, result);
            }
        }
        true
    }

    /// VS Code wants to stop, or it is gone.
    pub fn end(&self, close: bool) {
        let mut s = self.state();
        if let Some(j) = s.job.take() {
            j.cancel();
        }
        let (session, vice) = (s.session.take(), s.vice.take());
        drop(s);
        if let Some(x) = session {
            let _ = x.call(Core::detach);
        }
        if close && let Some(mut v) = vice {
            v.stop();
        }
    }

    fn launch(self: &Arc<Server>, arguments: Value) -> R<()> {
        let l: Launch = serde_json::from_value(arguments).map_err(text)?;
        if !l.project.join("Cargo.toml").is_file() {
            return Err(format!("\"project\" in launch.json must be the folder of a C64 program; {} has no Cargo.toml", l.project.display()));
        }
        let c: Config = std::fs::read(self.settings.join("settings.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        let sdk = l.sdk.or(c.sdk).ok_or("The C64 SDK isn't known yet: set it up in ClockCycleIDE, or write \"sdk\" in launch.json")?;
        let place = if cfg!(windows) {
            let standard = || match wsl::find() {
                wsl::Wsl::Systems(v) => v.into_iter().next(),
                wsl::Wsl::Missing => None,
            };
            Place::Wsl(l.linux.or(c.distro).or_else(standard).ok_or("there is no Linux in WSL yet, which the compiler for the C64 needs")?)
        } else {
            Place::Native
        };
        let host = Host { place, program: self.toolhost.clone(), sdk };
        let settings = cc_project::Settings::load(&l.project).map_err(text)?;

        let job = Job::default();
        self.state().job = Some(job.clone());
        self.log(&format!("Building {} …", file_name(&l.project)));
        let wants_disk = settings.target.output.contains(&Output::D64);
        let built = host
            .build(&l.project, wants_disk, &job, &|e| match e {
                cc_proto::Event::Log { text } => self.log(&text),
                cc_proto::Event::Diagnostic(d) => self.log(&d.rendered),
                _ => {}
            })
            .map_err(text)?;
        self.log(&format!("Built in {:.1} s. Starting VICE …", built.milliseconds as f64 / 1000.0));

        let elf = host.to_local(&built.elf);
        let data = std::fs::read(&elf).map_err(|e| format!("{}: {e}", elf.display()))?;
        let program = Program::load(&data, &host.project_to_host(&l.project).map_err(text)?).map_err(text)?;
        let found = cc_vice::find_usable(l.vice.or(c.vice).as_deref()).map_err(text)?;
        let model = match settings.vice.model {
            Model::Pal => cc_vice::Model::Pal,
            Model::Ntsc => cc_vice::Model::Ntsc,
        };
        // For tests, which run beside other work.
        let more = std::env::var("CLOCKCYCLE_VICE_OPTIONS").unwrap_or_default();
        let more: Vec<&str> = more.split_whitespace().collect();
        let ini = cc_vice::settings_in(&self.settings).map_err(text)?;
        let mut vice = cc_vice::Vice::start(&found.path, None, model, &ini, &more).map_err(text)?;
        let me = self.clone();
        let session = match Session::start(program, |events| cc_debug::Vice::connect(&vice, events), move |n| me.notice(n)) {
            Ok(s) => s,
            Err(e) => {
                vice.stop();
                return Err(text(e));
            }
        };
        let (ours, interrupts) = (l.just_my_code.unwrap_or(true), l.step_into_interrupts);
        session
            .call(move |c| {
                c.options(ours, interrupts);
                Ok(())
            })
            .map_err(text)?;
        let mut s = self.state();
        if s.job.take().is_none() {
            // Somebody stopped it meanwhile.
            vice.stop();
            return Err("stopped".into());
        }
        let file = host.to_local(built.d64.as_ref().unwrap_or(&built.prg));
        (s.ready, s.host, s.session, s.vice) = (Some((file, l.stop_on_entry)), Some(host), Some(Arc::new(session)), Some(vice));
        Ok(())
    }

    /// On the debugger's thread: nothing here may ask the debugger.
    fn notice(&self, n: Notice) {
        match n {
            Notice::Running => {
                let mut s = self.state();
                s.stopped = None;
                s.groups.clear();
                drop(s);
                self.event("continued", json!({ "threadId": 1, "allThreadsContinued": true }));
            }
            Notice::Stopped(stopped) => {
                let reason = match stopped.reason {
                    Reason::Step => "step",
                    Reason::Breakpoint => "breakpoint",
                    Reason::Pause => "pause",
                    Reason::Crash => "exception",
                };
                let mut body = json!({ "reason": reason, "threadId": 1, "allThreadsStopped": true, "hitBreakpointIds": stopped.breakpoints });
                if stopped.reason == Reason::Crash {
                    body["text"] = "The processor has crashed: it met an instruction that it can't go on from".into();
                } else if !stopped.text.is_empty() {
                    self.log(&stopped.text);
                }
                let mut s = self.state();
                s.stopped = Some(stopped);
                s.groups.clear();
                drop(s);
                self.event("stopped", body);
            }
            Notice::Breakpoints { .. } => {}
            Notice::Ended { text } => {
                self.log(&text);
                self.event("terminated", Value::Null);
            }
        }
    }

    fn call<T: Send + 'static>(&self, f: impl FnOnce(&mut Core) -> cc_debug::Result<T> + Send + 'static) -> R<T> {
        // Not locked while it works: events need the state, too.
        let session = self.state().session.clone().ok_or("the program isn't running")?;
        session.call(f).map_err(text)
    }

    fn request(&self, command: &str, a: &Value) -> R<Value> {
        let granularity = a["granularity"] == "instruction";
        match command {
            "initialize" => Ok(json!({
                "supportsConfigurationDoneRequest": true,
                "supportsConditionalBreakpoints": true,
                "supportsHitConditionalBreakpoints": true,
                "supportsFunctionBreakpoints": true,
                "supportsDataBreakpoints": true,
                "supportsInstructionBreakpoints": true,
                "supportsEvaluateForHovers": true,
                "supportsSetVariable": true,
                "supportsSteppingGranularity": true,
                "supportsDisassembleRequest": true,
                "supportsReadMemoryRequest": true,
                "supportsWriteMemoryRequest": true,
                "supportTerminateDebuggee": true,
            })),
            "setBreakpoints" => self.set_breakpoints(a),
            "setFunctionBreakpoints" => {
                let all = list(a).map(|b| {
                    let name = b["name"].as_str().unwrap_or_default().to_string();
                    let known = function(&name);
                    // A function: its address.
                    (known.map_or_else(|| self.call(move |c| c.address_of(&name, 0)).map(|address| Kind::Address { address }), Ok), b)
                });
                self.set(Set::Functions, all.collect())
            }
            "setInstructionBreakpoints" => {
                let all = list(a).map(|b| {
                    let at = address(&b["instructionReference"]).map(|n| n.wrapping_add_signed(b["offset"].as_i64().unwrap_or(0) as i16));
                    (at.map(|address| Kind::Address { address }), b)
                });
                self.set(Set::Instructions, all.collect())
            }
            "dataBreakpointInfo" => self.data_info(a),
            "setDataBreakpoints" => {
                let all = list(a).map(|b| {
                    let access = match b["accessType"].as_str() {
                        Some("read") => Access::Read,
                        Some("readWrite") => Access::Both,
                        _ => Access::Write,
                    };
                    (Ok(Kind::Memory { what: b["dataId"].as_str().unwrap_or_default().into(), access }), b)
                });
                self.set(Set::Data, all.collect())
            }
            "setExceptionBreakpoints" => Ok(Value::Null),
            "configurationDone" => {
                let (file, stop) = self.state().ready.take().ok_or("the program isn't built")?;
                self.call(move |c| c.launch(&file, stop)).map(|()| Value::Null)
            }
            "threads" => Ok(json!({ "threads": [{ "id": 1, "name": "6510" }] })),
            "stackTrace" => self.stack(a),
            "scopes" => self.scopes(a),
            "variables" => self.variables(a),
            "setVariable" => self.set_variable(a),
            "evaluate" => {
                let (what, frame) = (a["expression"].as_str().unwrap_or_default().to_string(), self.frame(a));
                let v = self.call(move |c| c.evaluate(&what, frame))?;
                let mut v = self.variable(v, frame);
                v["result"] = v["value"].take();
                Ok(v)
            }
            "continue" => self.call(Core::resume).map(|()| json!({ "allThreadsContinued": true })),
            "next" => self.call(move |c| c.step(Step::Over, granularity)).map(|()| Value::Null),
            "stepIn" => self.call(move |c| c.step(Step::Into, granularity)).map(|()| Value::Null),
            "stepOut" => self.call(move |c| c.step(Step::Out, granularity)).map(|()| Value::Null),
            "pause" => self.call(Core::pause).map(|()| Value::Null),
            "disassemble" => self.disassemble(a),
            "readMemory" => {
                let first = address(&a["memoryReference"])? as i64 + a["offset"].as_i64().unwrap_or(0);
                let count = a["count"].as_u64().unwrap_or(0) as usize;
                let Ok(first) = u16::try_from(first) else { return Ok(json!({ "address": "0x0000", "unreadableBytes": count })) };
                let data = self.call(move |c| c.read(Bank::Cpu, first, count))?;
                let missing = count - data.len();
                Ok(json!({ "address": reference(first), "data": protocol::to_base64(&data), "unreadableBytes": missing }))
            }
            "writeMemory" => {
                let first = address(&a["memoryReference"])?.wrapping_add_signed(a["offset"].as_i64().unwrap_or(0) as i16);
                let data = protocol::from_base64(a["data"].as_str().unwrap_or_default()).ok_or("the data isn't base64")?;
                let n = data.len();
                self.call(move |c| c.write(Bank::Cpu, first, &data))?;
                Ok(json!({ "bytesWritten": n }))
            }
            x => Err(format!("\"{x}\" isn't supported")),
        }
    }

    // --- breakpoints

    fn set_breakpoints(&self, a: &Value) -> R<Value> {
        let path = a["source"]["path"].as_str().unwrap_or_default();
        let file = {
            let s = self.state();
            let host = s.host.as_ref().ok_or("the program isn't built")?;
            host.project_to_host(Path::new(path)).map_err(text)?
        };
        let all = list(a).map(|b| (Ok(Kind::Line { file: file.clone(), line: b["line"].as_u64().unwrap_or(0) as u32 }), b)).collect();
        self.set(Set::File(file.clone()), all)
    }

    /// Replaces a group and gives what became of it, in the same order.
    fn set(&self, set: Set, wishes: Vec<(R<Kind>, Value)>) -> R<Value> {
        let mut s = self.state();
        let new: Vec<(Breakpoint, Option<String>)> = wishes
            .into_iter()
            .map(|(kind, b)| {
                s.next_id += 1;
                let count = hits(b["hitCondition"].as_str().unwrap_or_default());
                let problem = kind.as_ref().err().or(count.as_ref().err()).cloned();
                let wish = Breakpoint {
                    id: s.next_id,
                    kind: kind.unwrap_or(Kind::Address { address: 0 }),
                    enabled: problem.is_none(),
                    condition: b["condition"].as_str().unwrap_or_default().into(),
                    hits: count.unwrap_or_default(),
                };
                (wish, problem)
            })
            .collect();
        // Those that are the same keep their number, and with it the count of their hits.
        let old = s.breakpoints.remove(&set).unwrap_or_default();
        let new: Vec<_> = new
            .into_iter()
            .map(|(mut w, p)| {
                if let Some((o, _)) = old.iter().find(|(o, _)| o.kind == w.kind && o.condition == w.condition && o.hits == w.hits) {
                    w.id = o.id;
                }
                (w, p)
            })
            .collect();
        s.breakpoints.insert(set, new.clone());
        let all: Vec<Breakpoint> = s.breakpoints.values().flatten().map(|(b, _)| b.clone()).collect();
        drop(s);
        let bound: Vec<Bound> = self.call(move |c| c.set_breakpoints(all))?;
        let shown: Vec<Value> = new
            .iter()
            .map(|(w, problem)| {
                let b = bound.iter().find(|b| b.id == w.id);
                let problem = problem.clone().or(b.and_then(|b| b.problem.clone()));
                let mut v = json!({ "id": w.id, "verified": problem.is_none() });
                if let Some(p) = problem {
                    v["message"] = p.into();
                }
                if let Some(line) = b.and_then(|b| b.line) {
                    v["line"] = line.into();
                }
                if let Some(at) = b.and_then(|b| b.addresses.first()) {
                    v["instructionReference"] = reference(*at).into();
                }
                v
            })
            .collect();
        Ok(json!({ "breakpoints": shown }))
    }

    /// Can a variable be watched?
    fn data_info(&self, a: &Value) -> R<Value> {
        let name = a["name"].as_str().unwrap_or_default().to_string();
        let group = self.group(a["variablesReference"].as_u64().unwrap_or(0));
        let frame = self.frame(a);
        let path = match group {
            Some(Group::Inside(of, _)) => match name.strip_prefix('[') {
                Some(_) => format!("{of}{name}"),
                None => format!("{of}.{name}"),
            },
            _ => name.clone(),
        };
        let v = self.call(move |c| c.evaluate(&path, frame));
        let no = |why: &str| Ok(json!({ "dataId": null, "description": why }));
        match v {
            Ok(Shown { address: Some(first), size, .. }) => {
                let last = first.saturating_add(size.max(1) as u16 - 1);
                Ok(
                    json!({ "dataId": format!("${first:04X}-${last:04X}"), "description": format!("{name} (${first:04X})"), "accessTypes": ["read", "write", "readWrite"], "canPersist": false }),
                )
            }
            Ok(_) => no("it isn't in the memory at the moment"),
            Err(e) => no(&e),
        }
    }

    // --- the stopped program

    /// VS Code's numbers of frames begin with 1. Without one: the person's own function.
    fn frame(&self, a: &Value) -> usize {
        let s = self.state();
        match a["frameId"].as_u64() {
            Some(n) if n > 0 => n as usize - 1,
            _ => s.stopped.as_ref().map_or(0, |s| s.frame),
        }
    }

    fn add_group(&self, g: Group) -> u64 {
        let mut s = self.state();
        s.groups.push(g);
        s.groups.len() as u64
    }

    fn group(&self, n: u64) -> Option<Group> {
        self.state().groups.get((n as usize).checked_sub(1)?).cloned()
    }

    fn stack(&self, a: &Value) -> R<Value> {
        let s = self.state();
        let stopped = s.stopped.as_ref().ok_or("the program runs")?;
        let host = s.host.as_ref().ok_or("the program isn't built")?;
        let all = &stopped.frames;
        // VS Code shows the first frame at once, and the person's own function is what they look
        // for. What was built into it comes from the SDK: it is the same address.
        let first = a["startFrame"].as_u64().unwrap_or(0) as usize;
        let count = a["levels"].as_u64().filter(|n| *n > 0).unwrap_or(u64::MAX) as usize;
        let shown: Vec<usize> = (stopped.frame..all.len()).collect();
        let frames: Vec<Value> = shown
            .iter()
            .skip(first)
            .take(count)
            .map(|i| {
                let f = &all[*i];
                let mut v = json!({ "id": i + 1, "name": f.name, "line": f.line, "column": if f.line > 0 { 1 } else { 0 }, "instructionPointerReference": reference(f.address) });
                if let Some(file) = &f.file {
                    let local = host.to_local(file);
                    v["source"] = json!({ "name": file_name(&local), "path": local });
                }
                if !f.ours {
                    v["presentationHint"] = "subtle".into();
                }
                if f.guess {
                    v["name"] = format!("{} (probably)", f.name).into();
                }
                v
            })
            .collect();
        Ok(json!({ "stackFrames": frames, "totalFrames": shown.len() }))
    }

    fn scopes(&self, a: &Value) -> R<Value> {
        let scope =
            |name: &str, hint: &str, g: Group| json!({ "name": name, "presentationHint": hint, "variablesReference": self.add_group(g), "expensive": false });
        Ok(json!({ "scopes": [
            scope("Locals", "locals", Group::Locals(self.frame(a))),
            scope("Static variables", "globals", Group::Statics),
            scope("Registers", "registers", Group::Registers),
        ] }))
    }

    fn variable(&self, v: Shown, frame: usize) -> Value {
        let mut x = json!({ "name": v.name, "value": v.value, "type": v.kind, "evaluateName": v.path, "variablesReference": 0 });
        if v.expandable {
            x["variablesReference"] = self.add_group(Group::Inside(v.path, frame)).into();
        }
        if let Some(a) = v.address {
            x["memoryReference"] = reference(a).into();
        }
        x
    }

    fn variables(&self, a: &Value) -> R<Value> {
        let group = self.group(a["variablesReference"].as_u64().unwrap_or(0)).ok_or("the program has run on")?;
        let (frame, all) = match group {
            // The variables of a caller can't be read: then none.
            Group::Locals(f) => (f, self.call(move |c| c.variables(f)).unwrap_or_default()),
            Group::Statics => (0, self.call(|c| c.statics())?),
            Group::Inside(path, f) => (f, self.call(move |c| c.children(&path, f))?),
            Group::Registers => {
                let s = self.state();
                let r = s.stopped.as_ref().ok_or("the program runs")?.registers;
                let one = |name: &str, value: String| json!({ "name": name, "value": value, "evaluateName": name, "variablesReference": 0 });
                let byte = |name: &str, n: u8| one(name, format!("${n:02X}"));
                let flags: String = "NV-BDIZC".chars().enumerate().map(|(i, c)| if r.flags & (128 >> i) != 0 { c } else { '.' }).collect();
                let v = [
                    byte("A", r.a),
                    byte("X", r.x),
                    byte("Y", r.y),
                    byte("SP", r.sp),
                    one("PC", format!("${:04X}", r.pc)),
                    one("FLAGS", format!("${:02X} {flags}", r.flags)),
                    one("LINE", r.line.to_string()),
                    one("CYCLE", r.cycle.to_string()),
                ];
                return Ok(json!({ "variables": v }));
            }
        };
        Ok(json!({ "variables": all.into_iter().map(|v| self.variable(v, frame)).collect::<Vec<_>>() }))
    }

    fn set_variable(&self, a: &Value) -> R<Value> {
        let (name, value) = (a["name"].as_str().unwrap_or_default().to_string(), a["value"].as_str().unwrap_or_default().to_string());
        let group = self.group(a["variablesReference"].as_u64().unwrap_or(0)).ok_or("the program has run on")?;
        let (path, frame) = match group {
            Group::Registers => {
                let r = match name.as_str() {
                    "A" => Register::A,
                    "X" => Register::X,
                    "Y" => Register::Y,
                    "SP" => Register::Sp,
                    "PC" => Register::Pc,
                    "FLAGS" => Register::Flags,
                    _ => return Err("this can't be changed".into()),
                };
                let n = self.call(move |c| {
                    let n = c.number(&value)?;
                    c.set_register(r, n)?;
                    Ok(n)
                })?;
                if let Some(s) = &mut self.state().stopped {
                    s.registers.set(r, n);
                }
                return Ok(json!({ "value": if r == Register::Pc { format!("${n:04X}") } else { format!("${n:02X}") } }));
            }
            Group::Locals(f) => (name, f),
            // The list shows the name without the crate's.
            Group::Statics => (name, 0),
            Group::Inside(of, f) => (if name.starts_with('[') { format!("{of}{name}") } else { format!("{of}.{name}") }, f),
        };
        let v = self.call(move |c| c.assign(&path, &value, frame))?;
        Ok(json!({ "value": v.value, "type": v.kind }))
    }

    fn disassemble(&self, a: &Value) -> R<Value> {
        let around = address(&a["memoryReference"])?.wrapping_add_signed(a["offset"].as_i64().unwrap_or(0) as i16);
        let offset = a["instructionOffset"].as_i64().unwrap_or(0);
        let count = a["instructionCount"].as_u64().unwrap_or(0) as usize;
        let before = (-offset).max(0) as usize;
        let skip = offset.max(0) as usize;
        let mut lines = self.call(move |c| c.disassembly(around, before, before.max(1) + skip + count))?;
        lines.drain(..skip.min(lines.len()));
        let s = self.state();
        let host = s.host.as_ref().ok_or("the program isn't built")?;
        let here = lines.iter().position(|l| l.address >= around).unwrap_or(0);
        // VS Code wants exactly as many as it has asked for, also where there are none.
        let nothing = |i: usize| json!({ "address": format!("0x{:x}", 0x1_0000 + i), "instruction": "", "presentationHint": "invalid" });
        let mut v: Vec<Value> = (0..before.saturating_sub(here)).map(nothing).collect();
        let mut last = (None, 0);
        for l in &lines {
            let bytes: Vec<String> = l.bytes.iter().map(|b| format!("{b:02X}")).collect();
            let mut x = json!({ "address": reference(l.address), "instructionBytes": bytes.join(" "), "instruction": l.text });
            if let Some(n) = &l.label {
                x["symbol"] = n.clone().into();
            }
            if let Some(file) = &l.file
                && (l.file.clone(), l.line) != last
            {
                let local = host.to_local(file);
                x["location"] = json!({ "name": file_name(&local), "path": local });
                x["line"] = l.line.into();
            }
            last = (l.file.clone(), l.line);
            v.push(x);
        }
        v.truncate(count);
        v.extend((v.len()..count).map(nothing));
        Ok(json!({ "instructions": v }))
    }
}

fn list(a: &Value) -> impl Iterator<Item = Value> {
    a["breakpoints"].as_array().cloned().unwrap_or_default().into_iter()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_of_hits() {
        assert_eq!(hits(""), Ok(Hits::Always));
        assert_eq!(hits("5"), Ok(Hits::Equal { n: 5 }));
        assert_eq!(hits(" >= 5 "), Ok(Hits::From { n: 5 }));
        assert_eq!(hits(">5"), Ok(Hits::From { n: 6 }));
        assert_eq!(hits("% 2"), Ok(Hits::Every { n: 2 }));
        assert!(hits("0").is_err() && hits("often").is_err() && hits("< 3").is_err());
    }

    #[test]
    fn places_among_the_functions() {
        assert_eq!(function("raster 120"), Some(Kind::Raster { line: 120 }));
        assert_eq!(function("$0810"), Some(Kind::Address { address: 0x810 }));
        assert_eq!(function("0xC000"), Some(Kind::Address { address: 0xC000 }));
        assert_eq!(function("draw_line"), None);
        assert_eq!(function("liner"), None);
    }

    #[test]
    fn addresses() {
        assert_eq!(address(&json!("0x0810")), Ok(0x810));
        assert_eq!(address(&json!("2064")), Ok(0x810));
        assert!(address(&json!("0x10000")).is_err() && address(&json!("x")).is_err());
    }
}
