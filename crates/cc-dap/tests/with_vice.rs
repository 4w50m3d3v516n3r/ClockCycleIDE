//! Talks with the debug adapter as VS Code does, with a real program in a real VICE. Only on
//! request: `scripts/check.ps1 -All`.

use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use cc_build::{Host, Job, Place};
use serde_json::{Value, json};

struct Client {
    child: Child,
    input: ChildStdin,
    messages: Receiver<Value>,
    waiting: Vec<Value>,
    seq: u64,
}

impl Client {
    fn new(settings: &Path) -> Client {
        let mut child = Command::new(env!("CARGO_BIN_EXE_cc-dap"))
            .env("CLOCKCYCLE_TEST", settings)
            .env("CLOCKCYCLE_VICE_OPTIONS", "-minimized -sounddev dummy")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let (input, output) = (child.stdin.take().unwrap(), child.stdout.take().unwrap());
        let (send, messages) = channel();
        std::thread::spawn(move || {
            let mut r = BufReader::new(output);
            loop {
                let mut line = String::new();
                if r.read_line(&mut line).unwrap_or(0) == 0 {
                    return;
                }
                let n: usize = line.trim().strip_prefix("Content-Length: ").unwrap().parse().unwrap();
                let mut b = vec![0; n + 2];
                r.read_exact(&mut b).unwrap();
                let _ = send.send(serde_json::from_slice(&b[2..]).unwrap());
            }
        });
        Client { child, input, messages, waiting: vec![], seq: 0 }
    }

    fn send(&mut self, command: &str, arguments: Value) -> u64 {
        self.seq += 1;
        let b = json!({ "type": "request", "seq": self.seq, "command": command, "arguments": arguments }).to_string();
        write!(self.input, "Content-Length: {}\r\n\r\n{b}", b.len()).unwrap();
        self.seq
    }

    #[track_caller]
    fn wait(&mut self, what: &str, f: impl Fn(&Value) -> bool) -> Value {
        let until = Instant::now() + Duration::from_secs(150);
        loop {
            if let Some(i) = self.waiting.iter().position(&f) {
                return self.waiting.remove(i);
            }
            match self.messages.recv_timeout(until.saturating_duration_since(Instant::now())) {
                Ok(m) => self.waiting.push(m),
                Err(e) => panic!("{what}: {e}. There was: {:#?}", self.waiting),
            }
        }
    }

    #[track_caller]
    fn try_ask(&mut self, command: &str, arguments: Value) -> Result<Value, String> {
        let n = self.send(command, arguments);
        let mut m = self.wait(command, |m| m["request_seq"] == n);
        if m["success"] == true { Ok(m["body"].take()) } else { Err(m["message"].as_str().unwrap().into()) }
    }

    #[track_caller]
    fn ask(&mut self, command: &str, arguments: Value) -> Value {
        self.try_ask(command, arguments).unwrap()
    }

    #[track_caller]
    fn event(&mut self, name: &str) -> Value {
        self.wait(name, |m| m["event"] == name)["body"].take()
    }

    /// The reason, and the line of the first frame.
    #[track_caller]
    fn stop(&mut self) -> (String, u64) {
        let reason = self.event("stopped")["reason"].as_str().unwrap().to_string();
        let frames = self.ask("stackTrace", json!({ "threadId": 1, "startFrame": 0, "levels": 20 }));
        (reason, frames["stackFrames"][0]["line"].as_u64().unwrap())
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        // Without its input it ends, and VICE with it.
        let until = Instant::now() + Duration::from_secs(15);
        self.send("disconnect", json!({ "terminateDebuggee": true }));
        while Instant::now() < until {
            if matches!(self.child.try_wait(), Ok(Some(_))) {
                return;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let _ = self.child.kill();
        eprintln!("the debug adapter didn't end by itself");
    }
}

#[test]
#[ignore = "needs the SDK, its compiler and VICE"]
fn as_vs_code_does_it() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap();
    let place = if cfg!(windows) { Place::Wsl(std::env::var("CC_DISTRO").unwrap_or("Ubuntu-24.04".into())) } else { Place::Native };
    let sdk = std::env::var_os("CC_SDK").map(PathBuf::from).unwrap_or(root.parent().unwrap().join("c64power/c64-rs"));
    let host = Host { place, program: root.join("app/src-tauri/resources/cc-toolhost"), sdk: sdk.clone() };
    let dir = tempfile::tempdir().unwrap();
    let project = host.create(dir.path(), "dap-test", "hello", &Job::default()).unwrap();
    let from = root.join("crates/cc-debug/testdata");
    std::fs::create_dir(project.join("asm")).unwrap();
    for (a, b) in [("main.rs", "src/main.rs"), ("build.rs", "build.rs"), ("asm/double.s", "asm/double.s")] {
        std::fs::copy(from.join(a), project.join(b)).unwrap();
    }
    let settings = dir.path().join("settings");
    std::fs::create_dir(&settings).unwrap();
    std::fs::write(settings.join("settings.json"), json!({ "sdk": sdk, "vice": std::env::var_os("CC_VICE").map(PathBuf::from) }).to_string()).unwrap();
    let main = project.join("src/main.rs");
    let asm = project.join("asm/double.s");

    // --- the order in which VS Code sends its requests
    let mut c = Client::new(&settings);
    assert_eq!(c.ask("initialize", json!({ "adapterID": "c64", "linesStartAt1": true }))["supportsConfigurationDoneRequest"], true);
    assert!(c.try_ask("threads", json!({})).is_ok());
    c.ask("launch", json!({ "type": "c64", "request": "launch", "project": project, "stopOnEntry": false }));
    c.event("initialized");
    let b = c.ask("setBreakpoints", json!({ "source": { "path": main }, "breakpoints": [{ "line": 52 }, { "line": 2000 }] }));
    assert_eq!((&b["breakpoints"][0]["verified"], &b["breakpoints"][0]["line"], &b["breakpoints"][1]["verified"]), (&json!(true), &json!(52), &json!(false)));
    let f = c.ask("setFunctionBreakpoints", json!({ "breakpoints": [{ "name": "no_such_function" }] }));
    assert_eq!(f["breakpoints"][0]["verified"], false);
    c.ask("configurationDone", json!({}));
    assert_eq!(c.stop(), ("breakpoint".into(), 52));

    // --- what VS Code shows after a stop
    let frames = c.ask("stackTrace", json!({ "threadId": 1, "startFrame": 0, "levels": 1 }));
    let frame = &frames["stackFrames"][0];
    assert!(frame["name"].as_str().unwrap().ends_with("start"), "{frames}");
    let same = |a: &Value, b: &Path| a.as_str().unwrap().replace('/', "\\").eq_ignore_ascii_case(&b.display().to_string().replace('/', "\\"));
    assert!(same(&frame["source"]["path"], &main), "{frame}");
    let id = frame["id"].clone();
    let scopes = c.ask("scopes", json!({ "frameId": id }));
    let names: Vec<_> = scopes["scopes"].as_array().unwrap().iter().map(|s| s["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["Locals", "Static variables", "Registers"]);
    let statics = scopes["scopes"][1]["variablesReference"].clone();
    let all = c.ask("variables", json!({ "variablesReference": statics }));
    let player = all["variables"].as_array().unwrap().iter().find(|v| v["name"] == "PLAYER").unwrap().clone();
    let inside = c.ask("variables", json!({ "variablesReference": player["variablesReference"] }));
    assert_eq!(inside["variables"][1]["name"], "lives");
    let set = c.ask("setVariable", json!({ "variablesReference": player["variablesReference"], "name": "lives", "value": "9" }));
    assert_eq!(set["value"], "9 ($0009)");
    assert_eq!(c.ask("evaluate", json!({ "expression": "PLAYER.lives * 2", "frameId": id, "context": "watch" }))["result"], "18 ($12)");
    let registers = c.ask("variables", json!({ "variablesReference": scopes["scopes"][2]["variablesReference"] }));
    assert_eq!(registers["variables"][4]["name"], "PC");
    assert!(c.try_ask("evaluate", json!({ "expression": "nothing", "frameId": id })).is_err());

    // --- steps: by line into the function and the assembly, by instruction, and out
    c.ask("stepIn", json!({ "threadId": 1 }));
    assert_eq!(c.stop(), ("step".into(), 40));
    c.ask("setBreakpoints", json!({ "source": { "path": asm }, "breakpoints": [{ "line": 6 }] }));
    c.ask("continue", json!({ "threadId": 1 }));
    assert_eq!(c.stop(), ("breakpoint".into(), 6));
    c.ask("next", json!({ "threadId": 1, "granularity": "instruction" }));
    assert_eq!(c.stop(), ("step".into(), 7));
    c.ask("stepOut", json!({ "threadId": 1 }));
    assert_eq!(c.stop(), ("step".into(), 40));

    // --- machine code and memory
    let at = c.ask("stackTrace", json!({ "threadId": 1 }))["stackFrames"][0]["instructionPointerReference"].clone();
    let code = c.ask("disassemble", json!({ "memoryReference": at, "offset": 0, "instructionOffset": -20, "instructionCount": 50 }));
    let code = code["instructions"].as_array().unwrap();
    assert_eq!((code.len(), &code[20]["address"]), (50, &at));
    let far = c.ask("disassemble", json!({ "memoryReference": "0x0002", "instructionOffset": -10, "instructionCount": 12 }));
    assert_eq!((far["instructions"].as_array().unwrap().len(), &far["instructions"][10]["address"]), (12, &json!("0x0002")));
    c.ask("writeMemory", json!({ "memoryReference": "0x0400", "data": "AQID" }));
    assert_eq!(c.ask("readMemory", json!({ "memoryReference": "0x0400", "count": 3 }))["data"], "AQID");

    // --- more kinds of breakpoints: data, a line of the picture, a function, a count
    c.ask("setBreakpoints", json!({ "source": { "path": asm }, "breakpoints": [] }));
    c.ask("setBreakpoints", json!({ "source": { "path": main }, "breakpoints": [] }));
    let info = c.ask("dataBreakpointInfo", json!({ "name": "SCORE" }));
    c.ask("setDataBreakpoints", json!({ "breakpoints": [{ "dataId": info["dataId"], "accessType": "write" }] }));
    c.ask("continue", json!({ "threadId": 1 }));
    assert_eq!(c.stop().0, "breakpoint");
    c.ask("setDataBreakpoints", json!({ "breakpoints": [] }));
    c.ask("setFunctionBreakpoints", json!({ "breakpoints": [{ "name": "raster 150" }] }));
    c.ask("continue", json!({ "threadId": 1 }));
    c.stop();
    assert_eq!(c.ask("evaluate", json!({ "expression": "LINE" }))["result"], "150 ($96)");
    let f = c.ask("setFunctionBreakpoints", json!({ "breakpoints": [{ "name": "add_points", "hitCondition": "% 3" }] }));
    assert_eq!(f["breakpoints"][0]["verified"], true, "{f}");
    c.ask("continue", json!({ "threadId": 1 }));
    assert_eq!(c.stop(), ("breakpoint".into(), 40));
    c.ask("setFunctionBreakpoints", json!({ "breakpoints": [] }));

    // --- it runs, and somebody pauses it
    c.ask("continue", json!({ "threadId": 1 }));
    std::thread::sleep(Duration::from_millis(300));
    c.ask("pause", json!({ "threadId": 1 }));
    assert_eq!(c.stop().0, "pause");
}
