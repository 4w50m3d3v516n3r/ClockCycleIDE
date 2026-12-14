//! What the window can ask for. `(async)` puts a command on a thread of its own, so that the
//! window never waits.

use std::path::{Path, PathBuf};

use cc_build::wsl::{self, Wsl};
use cc_build::{Host, Job, Place};
use cc_project::recovery::{self, Unsaved};
use cc_project::settings::{Model, Output};
use cc_project::{Settings, files, fingerprint, write_safely};
use cc_proto::{Built, Event, Template};
use cc_vice::Vice;
use serde::Serialize;
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager};

use crate::State;
use crate::config::{Config, sdk_folder};

type R<T> = Result<T, String>;

fn text(e: impl std::fmt::Display) -> String {
    e.to_string()
}

type S<'a> = tauri::State<'a, State>;

/// What a person needs besides the IDE, and what is missing.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Environment {
    /// None: there is no WSL. Empty: no Linux in it. On Linux itself: always one, "".
    linux: Option<Vec<String>>,
    distro: String,
    sdk: Option<PathBuf>,
    sdk_problem: Option<String>,
    compiler: bool,
    vice: Option<cc_vice::Found>,
    vice_ok: bool,
    templates: Vec<Template>,
    /// When the Linux side of the IDE doesn't work at all.
    problem: Option<String>,
}

fn place(s: &State) -> R<Place> {
    if !cfg!(windows) {
        return Ok(Place::Native);
    }
    if let Some(d) = s.config.get().distro {
        return Ok(Place::Wsl(d));
    }
    // Asking Windows takes a while, and this is needed often.
    let mut standard = s.standard_linux.lock().unwrap();
    if let Some(d) = &*standard {
        return Ok(Place::Wsl(d.clone()));
    }
    match wsl::find() {
        Wsl::Systems(v) if !v.is_empty() => Ok(Place::Wsl(standard.insert(v[0].clone()).clone())),
        _ => Err("there is no Linux in WSL yet, which the compiler for the C64 needs".into()),
    }
}

fn tool_host(app: &AppHandle) -> R<PathBuf> {
    let p = app.path().resource_dir().map_err(text)?.join("cc-toolhost");
    if p.exists() {
        return Ok(p);
    }
    // While the IDE is being developed.
    let dev = Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/cc-toolhost");
    if dev.exists() { Ok(dev) } else { Err(format!("{} is missing: install the IDE again", p.display())) }
}

fn host(app: &AppHandle, s: &State) -> R<Host> {
    let sdk = s.config.get().sdk.ok_or("the IDE doesn't know yet where the SDK is")?;
    Ok(Host { place: place(s)?, program: tool_host(app)?, sdk })
}

fn project(s: &State) -> R<PathBuf> {
    s.project.lock().unwrap().clone().ok_or_else(|| "no project is open".into())
}

#[tauri::command(async)]
pub fn environment(app: AppHandle, s: S) -> Environment {
    let c = s.config.get();
    let linux = if cfg!(windows) {
        match wsl::find() {
            Wsl::Missing => None,
            Wsl::Systems(v) => Some(v),
        }
    } else {
        Some(vec![String::new()])
    };
    *s.standard_linux.lock().unwrap() = linux.as_ref().and_then(|v| v.first().cloned());
    let distro = c.distro.clone().or(linux.as_ref().and_then(|v| v.first().cloned())).unwrap_or_default();
    let vice = cc_vice::find(c.vice.as_deref());
    let mut e = Environment {
        vice_ok: vice.as_ref().is_some_and(cc_vice::Found::is_new_enough),
        vice,
        linux,
        distro: distro.clone(),
        sdk: c.sdk.clone(),
        sdk_problem: None,
        compiler: false,
        templates: vec![],
        problem: None,
    };
    if e.linux.as_ref().is_none_or(Vec::is_empty) {
        return e;
    }
    let check = tool_host(&app).and_then(|program| {
        let place = if cfg!(windows) { Place::Wsl(distro) } else { Place::Native };
        // The compiler can be checked also without an SDK.
        let host = Host { place, sdk: c.sdk.unwrap_or_else(|| program.clone()), program };
        host.check(&Job::default()).map_err(text)
    });
    match check {
        Ok(k) => {
            e.compiler = k.compiler;
            e.sdk_problem = if e.sdk.is_some() { k.sdk_problem } else { None };
            e.templates = k.templates;
        }
        Err(p) => e.problem = Some(p),
    }
    e
}

#[tauri::command]
pub fn config_get(s: S) -> Config {
    s.config.get()
}

/// Changes what the settings dialog can change; the list of projects stays.
#[tauri::command]
pub fn config_set(s: S, config: Config) -> R<Config> {
    s.config.change(|c| {
        *c = Config { recent: std::mem::take(&mut c.recent), sdk: config.sdk.map(|p| sdk_folder(&p)), ..config };
    })?;
    Ok(s.config.get())
}

/// Starts a job if none runs.
fn begin(s: &State) -> R<Job> {
    let mut j = s.job.lock().unwrap();
    if j.is_some() {
        return Err("something is running already".into());
    }
    Ok(j.insert(Job::default()).clone())
}

struct Ends<'a>(&'a State);

impl Drop for Ends<'_> {
    fn drop(&mut self) {
        *self.0.job.lock().unwrap() = None;
    }
}

#[tauri::command(async)]
pub fn install_compiler(app: AppHandle, s: S, on: Channel<Event>) -> R<()> {
    let program = tool_host(&app)?;
    let host = Host { place: place(&s)?, sdk: program.clone(), program };
    let job = begin(&s)?;
    let _end = Ends(&s);
    host.install(&job, &|e| _ = on.send(e)).map_err(text)
}

#[tauri::command]
pub fn cancel(s: S) {
    if let Some(j) = &*s.job.lock().unwrap() {
        j.cancel();
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Opened {
    name: String,
    dir: PathBuf,
    /// The folder as Linux sees it: the language server and the compiler use such paths.
    host_dir: String,
    tree: Vec<files::Entry>,
    lost: Vec<Unsaved>,
}

#[tauri::command(async)]
pub fn project_create(app: AppHandle, s: S, parent: PathBuf, name: String, template: String) -> R<PathBuf> {
    let host = host(&app, &s)?;
    let dir = host.create(&parent, &name, &template, &Job::default()).map_err(text)?;
    // The template for programs with files on their disk needs the disk.
    let output: &[Output] = if template == "app" { &[Output::Prg, Output::D64] } else { &[Output::Prg] };
    Settings::create(&dir, output).map_err(text)?;
    s.config.change(|c| c.projects = Some(parent))?;
    Ok(dir)
}

#[tauri::command(async)]
pub fn project_open(app: AppHandle, s: S, dir: PathBuf) -> R<Opened> {
    if !dir.join("Cargo.toml").is_file() {
        return Err(format!("{} is no project: it has no Cargo.toml", dir.display()));
    }
    Settings::load(&dir).map_err(text)?;
    let host_dir = host(&app, &s)?.to_host(&dir).map_err(text)?;
    let o = Opened {
        name: dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
        tree: files::tree(&dir).map_err(text)?,
        lost: recovery::lost(&dir).map_err(text)?,
        host_dir,
        dir: dir.clone(),
    };
    s.config.change(|c| c.remember(&dir))?;
    *s.project.lock().unwrap() = Some(dir);
    Ok(o)
}

#[tauri::command(async)]
pub fn project_close(s: S) {
    s.language.stop();
    *s.project.lock().unwrap() = None;
}

#[tauri::command(async)]
pub fn project_tree(s: S) -> R<Vec<files::Entry>> {
    files::tree(&project(&s)?).map_err(text)
}

#[tauri::command(async)]
pub fn project_settings(s: S) -> R<Settings> {
    Settings::load(&project(&s)?).map_err(text)
}

#[derive(Serialize)]
pub struct Text {
    text: String,
    /// Which contents the window has: for [`file_write`] and [`file_changed`].
    base: String,
}

/// Bigger files are no source, and the editor would get slow.
const BIGGEST: u64 = 4 << 20;

fn read(p: &Path) -> R<Text> {
    let fail = |e: std::io::Error| format!("{}: {e}", p.display());
    if std::fs::metadata(p).map_err(fail)?.len() > BIGGEST {
        return Err("this file is too big for the editor".into());
    }
    let b = std::fs::read(p).map_err(fail)?;
    let base = fingerprint(&b);
    match String::from_utf8(b) {
        Ok(text) if !text.contains('\0') => Ok(Text { text, base }),
        _ => Err("this file isn't text, and the IDE has no editor for it yet".into()),
    }
}

#[tauri::command(async)]
pub fn file_read(s: S, path: String) -> R<Text> {
    read(&files::inside(&project(&s)?, &path).map_err(text)?)
}

/// A file of the SDK or of Rust's library, to look at: `path` is Linux's.
#[tauri::command(async)]
pub fn file_read_outside(app: AppHandle, s: S, path: String) -> R<Text> {
    read(&host(&app, &s)?.to_local(&path))
}

/// Saves. `base`: the contents that were changed. None in the answer: another program has
/// changed the file since, and nothing was written. With no `base` it is written anyway.
#[tauri::command(async)]
pub fn file_write(s: S, path: String, contents: String, base: Option<String>) -> R<Option<String>> {
    let dir = project(&s)?;
    let p = files::inside(&dir, &path).map_err(text)?;
    if let Some(base) = base
        && std::fs::read(&p).is_ok_and(|b| fingerprint(&b) != base && b != contents.as_bytes())
    {
        return Ok(None);
    }
    write_safely(&p, contents.as_bytes()).map_err(text)?;
    recovery::forget(&dir, &path).map_err(text)?;
    Ok(Some(fingerprint(contents.as_bytes())))
}

/// Which of these files (path, base) have changed or gone.
#[tauri::command(async)]
pub fn file_changed(s: S, files: Vec<(String, String)>) -> R<Vec<String>> {
    let dir = project(&s)?;
    let same = |path: &str, base: &str| files::inside(&dir, path).is_ok_and(|p| std::fs::read(p).is_ok_and(|b| fingerprint(&b) == base));
    Ok(files.into_iter().filter(|(p, b)| !same(p, b)).map(|(p, _)| p).collect())
}

#[tauri::command(async)]
pub fn entry_create(s: S, path: String, folder: bool) -> R<()> {
    files::create(&project(&s)?, &path, folder).map_err(text)
}

#[tauri::command(async)]
pub fn entry_rename(s: S, from: String, to: String) -> R<()> {
    files::rename(&project(&s)?, &from, &to).map_err(text)
}

#[tauri::command(async)]
pub fn entry_delete(s: S, path: String) -> R<()> {
    files::delete(&project(&s)?, &path).map_err(text)
}

#[tauri::command(async)]
pub fn unsaved_keep(s: S, unsaved: Unsaved) -> R<()> {
    recovery::keep(&project(&s)?, &unsaved).map_err(text)
}

#[tauri::command(async)]
pub fn unsaved_forget(s: S, path: String) -> R<()> {
    recovery::forget(&project(&s)?, &path).map_err(text)
}

#[tauri::command(async)]
pub fn build(app: AppHandle, s: S, on: Channel<Event>) -> R<Built> {
    // First, so that it can be cancelled from the beginning.
    let job = begin(&s)?;
    let _end = Ends(&s);
    let (host, dir) = (host(&app, &s)?, project(&s)?);
    let settings = Settings::load(&dir).map_err(text)?;
    host.build(&dir, settings.wants_disk(), &job, &|e| _ = on.send(e)).map_err(text)
}

/// Starts what [`build`] made, in the VICE that is open already if there is one.
#[tauri::command(async)]
pub fn run(app: AppHandle, s: S, built: Built) -> R<()> {
    let (host, dir) = (host(&app, &s)?, project(&s)?);
    let c = s.config.get();
    let found = cc_vice::find(c.vice.as_deref()).ok_or("VICE wasn't found. The setup page helps with that")?;
    if !found.is_new_enough() {
        let (a, b) = found.version;
        return Err(format!("{} is VICE {a}.{b}, but the IDE needs {}.{} or newer", found.path.display(), cc_vice::NEEDED.0, cc_vice::NEEDED.1));
    }
    let model = match Settings::load(&dir).map_err(text)?.vice.model {
        Model::Pal => cc_vice::Model::Pal,
        Model::Ntsc => cc_vice::Model::Ntsc,
    };
    let file = host.to_local(built.d64.as_ref().unwrap_or(&built.prg));
    let mut vice = s.vice.lock().unwrap();
    if let Some(v) = &mut *vice {
        if v.fits(&found.path, model) {
            match v.restart(&file) {
                Ok(()) => {
                    v.show();
                    return Ok(());
                }
                // It hangs or is at its end: a new one.
                Err(_) => v.stop(),
            }
        } else {
            v.stop();
        }
    }
    // For tests, which run beside other work.
    let more = std::env::var("CLOCKCYCLE_VICE_OPTIONS").unwrap_or_default();
    let more: Vec<&str> = more.split_whitespace().collect();
    *vice = Some(Vice::start(&found.path, &file, model, &vice_settings(&s.config.dir)?, &more).map_err(text)?);
    Ok(())
}

/// VICE's settings for programs that we start. They begin as a copy of the person's own.
fn vice_settings(dir: &Path) -> R<PathBuf> {
    let ours = dir.join("vice.ini");
    if !ours.exists() {
        let theirs = if cfg!(windows) {
            std::env::var_os("APPDATA").map(|d| Path::new(&d).join("vice/vice.ini"))
        } else {
            std::env::var_os("HOME").map(|d| Path::new(&d).join(".config/vice/vicerc"))
        };
        let b = theirs.and_then(|t| std::fs::read(t).ok()).unwrap_or_default();
        write_safely(&ours, &b).map_err(text)?;
    }
    Ok(ours)
}

#[tauri::command(async)]
pub fn language_start(app: AppHandle, s: S, on: Channel<Option<String>>) -> R<LanguageServer> {
    let (host, dir) = (host(&app, &s)?, project(&s)?);
    s.language.start(&host, &dir, move |m| _ = on.send(m))?;
    Ok(LanguageServer { cargo_config: format!("{}/.cargo/config.toml", host.to_host(&host.sdk).map_err(text)?) })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LanguageServer {
    cargo_config: String,
}

/// The window sends the next message only after this one has gone, so they stay in order.
#[tauri::command(async)]
pub fn language_send(s: S, message: String) -> R<()> {
    s.language.send(&message)
}

#[tauri::command(async)]
pub fn language_stop(s: S) {
    s.language.stop();
}
