//! The way to the compiler: the tool host (`cc-toolhost`), a program beside the IDE that runs the SDK's
//! `cargo-c64`.
//!
//! [`Host`] knows where the tool host is and how paths look on its side; [`Job`] is one run of it.

use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex};

use cc_proto::{Diagnostic, Event, Level, Outcome};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{}", cc_lang::t!("cannot start the IDE's tool host: {0}", .0))]
    Start(std::io::Error),
    /// What the tool host says is wrong.
    #[error("{0}")]
    Failed(String),
    #[error("cancelled")]
    Cancelled,
}

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Clone, Debug)]
pub struct Host {
    /// `cc-toolhost`, as a path on this PC.
    pub program: PathBuf,
    /// The SDK's folder `c64-rs`, as a path on this PC.
    pub sdk: PathBuf,
}

/// The tool host in a folder: `cc-toolhost.exe` on Windows.
pub fn tool_host_in(dir: &Path) -> PathBuf {
    dir.join(format!("cc-toolhost{}", std::env::consts::EXE_SUFFIX))
}

/// A path as the tool host, the debugger and the window write it: with `/` also on Windows (`E:/src/game`), which
/// Windows takes as well. The window puts paths together with `/`, and the compiler's `\` would get mixed in.
pub fn slashes(p: &str) -> String {
    if cfg!(windows) { p.replace('\\', "/") } else { p.to_string() }
}

impl Host {
    /// A path on this PC as the tool host sees it.
    pub fn to_host(&self, p: &Path) -> Result<String> {
        Ok(slashes(&p.display().to_string()))
    }

    /// A project's folder, or a file in it, as the compiler names it: without links. The tool host goes into this
    /// folder, so a project in `F:\src`, where `F:\src` is a link to `E:\src`, is in `E:/src` for the debug information.
    /// The editors, rust-analyzer and the debugger must use the same name, or breakpoints find no lines.
    pub fn project_to_host(&self, dir: &Path) -> Result<String> {
        self.to_host(&resolved(dir))
    }

    /// A path from the tool host as this PC writes it.
    pub fn to_local(&self, p: &str) -> PathBuf {
        if cfg!(windows) { p.replace('/', "\\").into() } else { p.into() }
    }

    /// The tool host with these arguments. Arguments go through no shell.
    fn command(&self, args: &[(&str, &str)], what: &str) -> Result<Command> {
        let mut c = Command::new(&self.program);
        c.arg(what);
        for (k, v) in args {
            c.arg(format!("--{k}")).arg(v);
        }
        // Its messages in the IDE's language. An older tool host ignores what it doesn't know.
        if cc_lang::german() {
            c.args(["--lang", "de"]);
        }
        hide_window(&mut c);
        Ok(c)
    }

    /// Runs a job to its end. `on` gets everything but the last message. `job` can cancel it
    /// from another thread.
    fn run(&self, what: &str, args: &[(&str, &str)], job: &Job, on: &(dyn Fn(Event) + Sync)) -> Result<Outcome> {
        let mut c = self.command(args, what)?;
        c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = c.spawn().map_err(Error::Start)?;
        job.begin(child.stdin.take().expect("piped"))?;
        let r = follow(&mut child, on);
        let cancelled = job.end();
        let _ = child.wait();
        match r {
            _ if cancelled => Err(Error::Cancelled),
            (Some(Event::Done { result }), _) => Ok(result),
            (Some(Event::Failed { message }), _) => Err(Error::Failed(message)),
            (_, said) if said.is_empty() => Err(Error::Failed(cc_lang::t!("the IDE's tool host ended without an answer"))),
            (_, said) => Err(Error::Failed(plain(&said).unwrap_or(said))),
        }
    }

    pub fn check(&self, job: &Job) -> Result<cc_proto::Check> {
        match self.run("check", &[("sdk", &self.to_host(&self.sdk)?)], job, &|_| {})? {
            Outcome::Check(c) if c.version == cc_proto::VERSION => Ok(c),
            Outcome::Check(c) => Err(Error::Failed(cc_lang::t!(
                "the IDE's tool host has another version (it speaks {}, the IDE {}): install the IDE again",
                c.version,
                cc_proto::VERSION
            ))),
            o => Err(unexpected(&o)),
        }
    }

    /// Downloads and installs the compiler.
    pub fn install(&self, job: &Job, on: &(dyn Fn(Event) + Sync)) -> Result<()> {
        self.run("install", &[], job, on).map(|_| ())
    }

    /// Downloads VICE from its makers' page into the tool host's cache. Gives its folder.
    pub fn install_vice(&self, job: &Job, on: &(dyn Fn(Event) + Sync)) -> Result<PathBuf> {
        match self.run("install-vice", &[], job, on)? {
            Outcome::Vice { dir } => Ok(self.to_local(&dir)),
            o => Err(unexpected(&o)),
        }
    }

    /// Installs Microsoft's C++ build tools with winget; Windows asks for administrator rights.
    pub fn install_build_tools(&self, job: &Job, on: &(dyn Fn(Event) + Sync)) -> Result<()> {
        self.run("install-build-tools", &[], job, on).map(|_| ())
    }

    /// Makes a project from one of the SDK's templates. Gives its folder.
    pub fn create(&self, parent: &Path, name: &str, template: &str, job: &Job) -> Result<PathBuf> {
        let args = [("sdk", &*self.to_host(&self.sdk)?), ("parent", &self.to_host(parent)?), ("name", name), ("template", template)];
        match self.run("new", &args, job, &|_| {})? {
            Outcome::Created { dir } => Ok(self.to_local(&dir)),
            o => Err(unexpected(&o)),
        }
    }

    /// First the Rust code for the files in `assets`, then the program, in the folder without links. Paths in the
    /// result and in the messages stay the tool host's.
    pub fn build(&self, dir: &Path, d64: bool, job: &Job, on: &(dyn Fn(Event) + Sync)) -> Result<cc_proto::Built> {
        if let Err(problems) = cc_assets::generate::update(dir) {
            let folder = self.project_to_host(dir)?;
            for p in &problems {
                let (line, column) = (p.problem.line as u32, p.problem.column as u32);
                on(Event::Diagnostic(Diagnostic {
                    level: Level::Error,
                    message: p.problem.text.clone(),
                    code: None,
                    rendered: format!("error: {}\n  --> {}:{line}:{column}", p.problem.text, p.file),
                    place: Some(cc_proto::Place { file: format!("{folder}/{}", p.file), line, column, end_line: line, end_column: column + 1 }),
                }));
            }
            return Err(Error::Failed(cc_lang::t!("there is a mistake in the files in `assets`")));
        }
        // A project without settings, or with ones the IDE can't read, is built as usual: opening it says why.
        let small = cc_project::Settings::load(dir).is_ok_and(|s| s.target.small);
        let yes = |b: bool| if b { "yes" } else { "no" };
        let args = [("sdk", &*self.to_host(&self.sdk)?), ("dir", &self.project_to_host(dir)?), ("d64", yes(d64)), ("small", yes(small))];
        match self.run("build", &args, job, on)? {
            Outcome::Built(b) => Ok(*b),
            o => Err(unexpected(&o)),
        }
    }

    /// Build > Clean: what builds made for the project. The SDK stays compiled.
    pub fn clean(&self, dir: &Path, job: &Job, on: &(dyn Fn(Event) + Sync)) -> Result<()> {
        let args = [("sdk", &*self.to_host(&self.sdk)?), ("dir", &self.project_to_host(dir)?)];
        match self.run("clean", &args, job, on)? {
            Outcome::Cleaned => Ok(()),
            o => Err(unexpected(&o)),
        }
    }

    /// The SDK's reference, from rustdoc: the page of the crate `c64`, as Windows names it.
    pub fn doc(&self, job: &Job, on: &(dyn Fn(Event) + Sync)) -> Result<PathBuf> {
        let args = [("sdk", &*self.to_host(&self.sdk)?)];
        match self.run("doc", &args, job, on)? {
            Outcome::Documented { page } => Ok(self.to_local(&page)),
            o => Err(unexpected(&o)),
        }
    }

    /// Starts rust-analyzer for a project; its standard input and output are free for the
    /// language server protocol.
    pub fn language_server(&self, dir: &Path) -> Result<Child> {
        let mut c = self.command(&[("dir", &self.project_to_host(dir)?)], "ra")?;
        c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
        c.spawn().map_err(Error::Start)
    }
}

fn unexpected(o: &Outcome) -> Error {
    Error::Failed(cc_lang::t!("the IDE's tool host gave a strange answer: {o:?}"))
}

/// On Linux: the compiler has the same need, so an older tool host wouldn't help.
fn plain(said: &str) -> Option<String> {
    said.contains("GLIBC_")
        .then(|| cc_lang::t!("this Linux is too old for the compiler: it needs Ubuntu 24.04 or newer, or another Linux from 2024 on (glibc 2.39)"))
}

/// Passes messages on until the last one. Also gives what the program said at its end on
/// standard error, for the case that there is no last message.
fn follow(child: &mut Child, on: &(dyn Fn(Event) + Sync)) -> (Option<Event>, String) {
    let (out, err) = (child.stdout.take().expect("piped"), child.stderr.take().expect("piped"));
    std::thread::scope(|s| {
        let errors = s.spawn(move || {
            let mut last = Vec::new();
            for line in lines(err) {
                if last.len() == 5 {
                    last.remove(0);
                }
                if !line.starts_with('\r') {
                    last.push(line.clone());
                }
                on(Event::Log { text: line });
            }
            last.join("\n")
        });
        let mut end = None;
        for line in lines(out) {
            match serde_json::from_str(&line) {
                Ok(e @ (Event::Done { .. } | Event::Failed { .. })) => end = Some(e),
                Ok(e) => on(e),
                Err(_) => on(Event::Log { text: line }),
            }
        }
        (end, errors.join().unwrap_or_default())
    })
}

/// Lines, also with bytes that are no text. A download's progress ends its lines with `\r`,
/// because the next one takes its place; here such a line begins with it.
fn lines(r: impl std::io::Read) -> impl Iterator<Item = String> {
    let mut bytes = BufReader::new(r).bytes().map_while(std::result::Result::ok).peekable();
    std::iter::from_fn(move || {
        let mut line = Vec::new();
        bytes.peek()?;
        let mut end = None;
        for b in bytes.by_ref() {
            if b == b'\n' || b == b'\r' {
                end = Some(b);
                break;
            }
            line.push(b);
        }
        if end == Some(b'\r') && bytes.peek() == Some(&b'\n') {
            bytes.next();
            end = None;
        }
        let t = String::from_utf8_lossy(&line).trim_end().replace('\0', "");
        Some(if end == Some(b'\r') && !t.is_empty() { format!("\r{t}") } else { t })
    })
    .filter(|t| !t.is_empty())
}

/// No black window when a program with a window starts one without.
pub fn hide_window(c: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        c.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    let _ = c;
}

/// A handle to cancel a run. The tool host ends, with everything it started, when its
/// standard input closes.
#[derive(Clone, Default)]
pub struct Job(Arc<Mutex<State>>);

#[derive(Default)]
struct State {
    stdin: Option<ChildStdin>,
    cancelled: bool,
}

impl Job {
    pub fn cancel(&self) {
        let mut s = self.0.lock().unwrap();
        s.cancelled = true;
        s.stdin = None;
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.lock().unwrap().cancelled
    }

    fn begin(&self, stdin: ChildStdin) -> Result<()> {
        let mut s = self.0.lock().unwrap();
        if s.cancelled {
            return Err(Error::Cancelled);
        }
        s.stdin = Some(stdin);
        Ok(())
    }

    fn end(&self) -> bool {
        let mut s = self.0.lock().unwrap();
        s.stdin = None;
        s.cancelled
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_of_all_kinds() {
        let v: Vec<String> = lines(&b"a\r\n\n 10%\r 20%\r\r 30%\nlast\xff"[..]).collect();
        assert_eq!(v, ["a", "\r 10%", "\r 20%", " 30%", "last\u{fffd}"]);
    }

    #[test]
    fn an_old_linux_is_called_so() {
        assert!(plain("cc-toolhost: /lib/libc.so.6: version `GLIBC_2.39' not found (required by cc-toolhost)").unwrap().contains("24.04"));
        assert_eq!(plain("something else"), None);
    }

    #[test]
    fn a_cancelled_job_does_not_begin() {
        let host = Host { program: "cc-no-such-program".into(), sdk: "x".into() };
        assert!(matches!(host.check(&Job::default()), Err(Error::Start(_))));
    }
}

/// The folder without links, if this PC can say so as a path with a drive letter; else as it is. A network share
/// (`\\?\UNC\…`) stays as it was written.
fn resolved(dir: &Path) -> PathBuf {
    let Ok(real) = std::fs::canonicalize(dir) else { return dir.to_path_buf() };
    if !cfg!(windows) {
        return real;
    }
    // Windows says `\\?\E:\…`.
    let text = real.to_string_lossy();
    match text.strip_prefix(r"\\?\") {
        Some(rest) if rest.as_bytes().get(1) == Some(&b':') => PathBuf::from(rest),
        _ => dir.to_path_buf(),
    }
}

#[cfg(test)]
mod links {
    use super::*;

    #[test]
    fn links_are_followed() {
        let base = std::env::temp_dir().join(format!("cc-build-links-{}", std::process::id()));
        let real = base.join("real");
        std::fs::create_dir_all(real.join("src")).unwrap();
        // Without links the folder stays itself, and has no `\\?\` in front.
        let plain = resolved(&real);
        assert!(!plain.to_string_lossy().starts_with(r"\\?\"), "{}", plain.display());
        assert_eq!(std::fs::canonicalize(&plain).unwrap(), std::fs::canonicalize(&real).unwrap());
        // A link: Windows allows it only in developer mode or to administrators.
        let link = base.join("link");
        #[cfg(windows)]
        let made = std::os::windows::fs::symlink_dir(&real, &link).is_ok();
        #[cfg(not(windows))]
        let made = std::os::unix::fs::symlink(&real, &link).is_ok();
        if made {
            assert_eq!(resolved(&link.join("src")), plain.join("src"));
        }
        assert_eq!(resolved(&base.join("missing")), base.join("missing"));
        let _ = std::fs::remove_dir_all(&base);
    }
}
