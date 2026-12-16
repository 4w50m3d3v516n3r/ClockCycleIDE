//! `cc-mcp`: ClockCycleIDE's MCP server, for Claude Code and the Claude app. It speaks JSON-RPC over its
//! standard input and output (the Model Context Protocol's stdio transport) and uses the IDE's crates and the
//! IDE's settings: the same SDK, VICE and courses.
//!
//! Claude reads the SDK's inventory and the lessons, checks everything against the SDK, builds and runs
//! programs and looks at them. It changes nothing in the lessons: `learning_update` and `learning_create`
//! leave proposals, which a person accepts or rejects in the IDE (`docs/MCP.md`).
//!
//! `cc-mcp [--courses DIR] [--settings DIR] [--toolhost FILE]`
//! `cc-mcp api-snapshot`: writes the SDK's public items to `courses/sdk-api.txt`, what the lessons were written against.

mod sdk;
mod tools;

use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

/// The protocol's versions that this server speaks, the newest first.
const VERSIONS: [&str; 3] = ["2025-06-18", "2025-03-26", "2024-11-05"];

const INSTRUCTIONS: &str = "ClockCycleIDE: an IDE for Commodore 64 programs in Rust, on the C64 SDK. Its lessons are Markdown \
files with steps; exercises have a check that runs in VICE. Read a lesson with learning_read before you change it; \
courses/README.md in the courses folder describes the format of lessons, quizzes and checks. learning_update \
and learning_create don't change lessons: they leave a proposal that a person reviews in the IDE (Help > Courses). Every lesson \
is also in German (01-x.de.md, [de] in course.toml, [expect.de] in check.toml): a change to a lesson changes its translation \
in the same proposal. When the SDK changes, call sdk_inventory and docs_check_drift, then propose updates for what broke.";

/// What the IDE keeps in its settings, as far as this server needs it.
#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(default)]
pub struct Settings {
    pub sdk: Option<PathBuf>,
    pub vice: Option<PathBuf>,
    pub distro: Option<String>,
    pub projects: Option<PathBuf>,
    pub courses: Option<PathBuf>,
}

pub struct Server {
    /// The IDE's folder of settings.
    pub settings_dir: PathBuf,
    courses: Option<PathBuf>,
    toolhost: Option<PathBuf>,
    /// The VICE that `project_run_vice` started.
    pub vice: Option<cc_vice::Vice>,
}

/// The IDE's folder of settings: Tauri's for its identifier.
fn ide_settings_dir() -> PathBuf {
    const ID: &str = "com.clockcycle.ide";
    if cfg!(windows) {
        return PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join(ID);
    }
    let config =
        std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config"));
    config.join(ID)
}

/// The repository, when this program was built there: its courses and the tool host are there.
fn repository() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    exe.ancestors().find(|d| d.join("courses/basics/course.toml").is_file() && d.join("crates/cc-mcp").is_dir()).map(Path::to_path_buf)
}

impl Server {
    pub fn settings(&self) -> Settings {
        std::fs::read(self.settings_dir.join("settings.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    /// The courses: as asked, else the IDE's choice, else the repository's when this program was built there,
    /// else those the installer put beside it.
    pub fn courses(&self) -> Result<PathBuf, String> {
        if let Some(c) = self.courses.clone().or_else(|| self.settings().courses) {
            return Ok(c);
        }
        if let Some(r) = repository() {
            return Ok(r.join("courses"));
        }
        let beside = std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join("courses")));
        beside.filter(|b| b.join("basics/course.toml").is_file()).ok_or_else(|| "the courses weren't found: start cc-mcp with --courses <folder>".into())
    }

    pub fn host(&self) -> Result<cc_build::Host, String> {
        let s = self.settings();
        let sdk = s.sdk.ok_or("the IDE doesn't know where the SDK is yet: choose it in the IDE's Setup")?;
        let program = self
            .toolhost
            .clone()
            .or_else(|| std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join("cc-toolhost"))).filter(|p| p.is_file()))
            .or_else(|| repository().map(|r| r.join("app/src-tauri/resources/cc-toolhost")))
            .ok_or("the tool host wasn't found: start cc-mcp with --toolhost <file>")?;
        let place = if !cfg!(windows) {
            cc_build::Place::Native
        } else if let Some(d) = s.distro {
            cc_build::Place::Wsl(d)
        } else {
            match cc_build::wsl::find() {
                cc_build::wsl::Wsl::Systems(v) if !v.is_empty() => cc_build::Place::Wsl(v[0].clone()),
                _ => return Err("there is no Linux in WSL, which the compiler needs".into()),
            }
        };
        Ok(cc_build::Host { place, program, sdk })
    }

    pub fn vice_program(&self) -> Result<PathBuf, String> {
        cc_learn::machine::vice_program(self.settings().vice.as_deref()).map_err(|e| e.to_string())
    }

    /// One message, and the answer if it needs one.
    pub fn handle(&mut self, m: &Value) -> Option<Value> {
        let id = m.get("id").cloned();
        let method = m.get("method").and_then(Value::as_str).unwrap_or("");
        let params = m.get("params").cloned().unwrap_or(json!({}));
        // Notifications have no id and get no answer.
        let id = id?;
        let result = match method {
            "initialize" => {
                let asked = params.get("protocolVersion").and_then(Value::as_str).unwrap_or(VERSIONS[0]);
                let version = if VERSIONS.contains(&asked) { asked } else { VERSIONS[0] };
                Ok(json!({
                    "protocolVersion": version,
                    "capabilities": { "tools": {} },
                    "serverInfo": { "name": "clockcycle", "title": "ClockCycleIDE", "version": env!("CARGO_PKG_VERSION") },
                    "instructions": INSTRUCTIONS,
                }))
            }
            "ping" => Ok(json!({})),
            "tools/list" => Ok(json!({ "tools": tools::list() })),
            "tools/call" => {
                let name = params.get("name").and_then(Value::as_str).unwrap_or("");
                let args = params.get("arguments").cloned().unwrap_or(json!({}));
                Ok(match tools::call(self, name, &args) {
                    Ok(content) => json!({ "content": content, "isError": false }),
                    Err(e) => json!({ "content": [{ "type": "text", "text": e }], "isError": true }),
                })
            }
            _ => Err(json!({ "code": -32601, "message": format!("there is no method {method}") })),
        };
        Some(match result {
            Ok(r) => json!({ "jsonrpc": "2.0", "id": id, "result": r }),
            Err(e) => json!({ "jsonrpc": "2.0", "id": id, "error": e }),
        })
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mut server = Server { settings_dir: ide_settings_dir(), courses: None, toolhost: None, vice: None };
    let mut snapshot = false;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--courses" => server.courses = args.next().map(PathBuf::from),
            "--settings" => server.settings_dir = args.next().map(PathBuf::from).unwrap_or_default(),
            "--toolhost" => server.toolhost = args.next().map(PathBuf::from),
            "api-snapshot" => snapshot = true,
            "--help" | "-h" => {
                println!(
                    "cc-mcp [--courses DIR] [--settings DIR] [--toolhost FILE]\ncc-mcp api-snapshot\nAn MCP server on standard input and output: see docs/MCP.md."
                );
                return;
            }
            other => {
                eprintln!("cc-mcp: what is {other}? See cc-mcp --help.");
                std::process::exit(2);
            }
        }
    }
    if snapshot {
        match sdk::write_snapshot(&server) {
            Ok(n) => println!("{n} items"),
            Err(e) => {
                eprintln!("cc-mcp: {e}");
                std::process::exit(1);
            }
        }
        return;
    }
    let stdin = std::io::stdin();
    let mut out = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let answer = match serde_json::from_str::<Value>(&line) {
            Ok(m) => server.handle(&m),
            Err(e) => Some(json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32700, "message": e.to_string() } })),
        };
        if let Some(a) = answer
            && writeln!(out, "{a}").and_then(|()| out.flush()).is_err()
        {
            break;
        }
    }
    // Claude has gone: so does the VICE we started.
    if let Some(mut v) = server.vice.take() {
        v.stop();
    }
}
