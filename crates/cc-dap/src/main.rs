//! A debug adapter: VS Code starts it and talks with it over standard input and output.

mod protocol;
mod server;

use std::io::{BufReader, stdin, stdout};
use std::path::{Path, PathBuf};

use server::Server;

/// The same folder as the IDE's: `identifier` in `tauri.conf.json`.
const IDENTIFIER: &str = "com.clockcycle.ide";

fn settings() -> PathBuf {
    if let Some(d) = std::env::var_os("CLOCKCYCLE_TEST") {
        return d.into();
    }
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).or(std::env::var_os("HOME").map(|h| Path::new(&h).join(".config")))
    };
    base.unwrap_or_default().join(IDENTIFIER)
}

/// The IDE's tool host: beside this program, or where it is built.
fn toolhost() -> PathBuf {
    let beside = std::env::current_exe().ok().and_then(|p| Some(cc_build::tool_host_in(p.parent()?))).unwrap_or_default();
    if beside.exists() { beside } else { cc_build::tool_host_in(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../app/src-tauri/resources")) }
}

fn main() {
    if std::env::args().any(|a| a == "--version") {
        println!("cc-dap {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    let server = Server::new(settings(), toolhost(), Box::new(stdout()));
    let mut input = BufReader::new(stdin());
    while let Ok(Some(m)) = protocol::read(&mut input) {
        if m["type"] == "request" && !server.handle(m) {
            return;
        }
    }
    // VS Code is gone without a word.
    server.end(true);
}
