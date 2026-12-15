//! The server as Claude meets it: a program that speaks JSON-RPC on its standard input and output.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use serde_json::{Value, json};

struct Claude {
    child: Child,
    to: ChildStdin,
    from: BufReader<ChildStdout>,
    next: u64,
}

impl Claude {
    fn start(courses: &Path, settings: &Path) -> Claude {
        let mut child = Command::new(env!("CARGO_BIN_EXE_cc-mcp"))
            .arg("--courses")
            .arg(courses)
            .arg("--settings")
            .arg(settings)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let to = child.stdin.take().unwrap();
        let from = BufReader::new(child.stdout.take().unwrap());
        Claude { child, to, from, next: 1 }
    }

    fn send(&mut self, m: Value) {
        writeln!(self.to, "{m}").unwrap();
        self.to.flush().unwrap();
    }

    fn ask(&mut self, method: &str, params: Value) -> Value {
        let id = self.next;
        self.next += 1;
        self.send(json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }));
        let mut line = String::new();
        self.from.read_line(&mut line).unwrap();
        let answer: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(answer["id"], id, "{answer}");
        answer
    }

    /// A tool's text, and whether it failed.
    fn call(&mut self, name: &str, arguments: Value) -> (String, bool) {
        let a = self.ask("tools/call", json!({ "name": name, "arguments": arguments }));
        let r = &a["result"];
        (r["content"][0]["text"].as_str().unwrap_or("").to_string(), r["isError"].as_bool().unwrap())
    }
}

impl Drop for Claude {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        if e.path().is_dir() {
            copy(&e.path(), &to.join(e.file_name()));
        } else {
            std::fs::copy(e.path(), to.join(e.file_name())).unwrap();
        }
    }
}

fn courses() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../courses")
}

#[test]
fn claude_proposes_a_change_to_a_lesson() {
    let temp = tempfile::tempdir().unwrap();
    let lessons = temp.path().join("courses");
    copy(&courses(), &lessons);
    let _ = std::fs::remove_dir_all(lessons.join(".proposals"));
    let mut c = Claude::start(&lessons, temp.path());

    let hello = c.ask("initialize", json!({ "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "test", "version": "1" } }));
    assert_eq!(hello["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(hello["result"]["serverInfo"]["name"], "clockcycle");
    c.send(json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }));
    // A version the server doesn't know gets its newest.
    assert_eq!(c.ask("initialize", json!({ "protocolVersion": "1999-01-01" }))["result"]["protocolVersion"], "2025-06-18");

    let tools = c.ask("tools/list", json!({}));
    let names: Vec<&str> = tools["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
    for want in [
        "sdk_inventory",
        "learning_list",
        "learning_read",
        "learning_update",
        "learning_create",
        "docs_check_drift",
        "examples_list",
        "examples_run",
        "project_build",
        "project_run_vice",
        "vice_screenshot",
        "vice_read_memory",
        "assets_list",
        "assets_export",
    ] {
        assert!(names.contains(&want), "{want} is missing: {names:?}");
    }
    for t in tools["result"]["tools"].as_array().unwrap() {
        assert_eq!(t["inputSchema"]["type"], "object", "{}", t["name"]);
    }

    let (list, failed) = c.call("learning_list", json!({}));
    assert!(!failed && list.contains("\"first-program\""), "{list}");
    let (lesson, failed) = c.call("learning_read", json!({ "id": "first-program" }));
    assert!(!failed, "{lesson}");
    assert!(lesson.contains("=== basics/01-first-program.md ===") && lesson.contains("=== basics/first-program/check.toml ==="), "{lesson}");

    // Claude changes a sentence: the proposal waits, the lesson stays.
    let file = lessons.join("basics/01-first-program.md");
    let before = std::fs::read_to_string(&file).unwrap();
    let after = before.replace("This is all of it.", "This is the whole program.");
    let (answer, failed) = c.call(
        "learning_update",
        json!({ "id": "first-program", "summary": "a plainer sentence", "files": [{ "path": "basics/01-first-program.md", "text": after }] }),
    );
    assert!(!failed, "{answer}");
    assert!(answer.contains("-This is all of it.") && answer.contains("+This is the whole program."), "{answer}");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), before);
    let waiting = cc_learn::proposal::list(&lessons);
    assert_eq!(waiting.len(), 1);
    assert_eq!(waiting[0].summary, "a plainer sentence");

    // A change that breaks the lesson is refused, with the reason.
    let (answer, failed) =
        c.call("learning_update", json!({ "id": "first-program", "summary": "", "files": [{ "path": "basics/01-first-program.md", "text": "oops" }] }));
    assert!(failed && answer.contains("a lesson begins"), "{answer}");
    let (answer, failed) =
        c.call("learning_update", json!({ "id": "first-program", "summary": "", "files": [{ "path": "../../outside.md", "text": before }] }));
    assert!(failed && answer.contains("inside the courses"), "{answer}");

    // What the person does in the IDE.
    cc_learn::proposal::accept(&lessons, &waiting[0].id).unwrap();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), after);

    let unknown = c.ask("nothing/here", json!({}));
    assert_eq!(unknown["error"]["code"], -32601);
}

/// The tools that need the SDK, its compiler and VICE, as Claude uses them. `CC_VICE`: VICE 3.10's folder,
/// `CC_SDK`: the SDK's `c64-rs`.
#[test]
#[ignore = "needs the SDK, its compiler and VICE"]
fn claude_builds_runs_and_looks() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let sdk = std::env::var_os("CC_SDK").map(PathBuf::from).unwrap_or(root.join("../c64power/c64-rs"));
    let vice = std::env::var_os("CC_VICE").map(PathBuf::from);
    let temp = tempfile::tempdir().unwrap();
    let settings = json!({ "sdk": sdk, "vice": vice });
    std::fs::write(temp.path().join("settings.json"), settings.to_string()).unwrap();
    // The first lesson's solution, as a project.
    let place = if cfg!(windows) { cc_build::Place::Wsl(std::env::var("CC_DISTRO").unwrap_or("Ubuntu-24.04".into())) } else { cc_build::Place::Native };
    let host = cc_build::Host { place, program: root.join("app/src-tauri/resources/cc-toolhost"), sdk };
    let lib = cc_learn::library::Library::open(&courses());
    let files = lib.files("first-program").unwrap();
    let project = cc_learn::library::make_project(&host, temp.path(), "first-program", &files.solution, &cc_build::Job::default()).unwrap();
    let mut c = Claude::start(&courses(), temp.path());
    c.ask("initialize", json!({ "protocolVersion": "2025-06-18" }));

    let (built, failed) = c.call("project_build", json!({ "project": project }));
    assert!(!failed && built.starts_with("Built in"), "{built}");
    let (ran, failed) = c.call("project_run_vice", json!({ "project": project }));
    assert!(!failed, "{ran}");
    // The program needs a moment after VICE has started: the KERNAL first.
    let mut border = String::new();
    for _ in 0..50 {
        std::thread::sleep(std::time::Duration::from_millis(200));
        border = c.call("vice_read_memory", json!({ "address": "$d020", "length": 2 })).0;
        if border.starts_with("$D020: F2 F0") {
            break;
        }
    }
    assert!(border.starts_with("$D020: F2 F0"), "the border and background: {border}");
    let shot = c.ask("tools/call", json!({ "name": "vice_screenshot", "arguments": {} }));
    assert_eq!(shot["result"]["content"][1]["type"], "image", "{shot}");
    assert_eq!(shot["result"]["content"][1]["mimeType"], "image/png");
    let (stopped, _) = c.call("vice_stop", json!({}));
    assert_eq!(stopped, "VICE has ended.");

    let (example, failed) = c.call("examples_run", json!({ "name": "hello" }));
    assert!(!failed && example.contains("dot for dot"), "{example}");
    let (inventory, failed) = c.call("sdk_inventory", json!({}));
    assert!(!failed && inventory.contains("public items") && inventory.contains("- c64:"), "{inventory}");
    let (assets, failed) = c.call("assets_list", json!({ "project": project }));
    assert!(!failed && assets == "The project has no assets.", "{assets}");
}
