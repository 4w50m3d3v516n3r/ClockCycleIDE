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

pub(crate) type R<T> = Result<T, String>;

pub(crate) fn text(e: impl std::fmt::Display) -> String {
    e.to_string()
}

pub(crate) type S<'a> = tauri::State<'a, State>;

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
        _ => Err(cc_lang::t!("there is no Linux in WSL yet, which the compiler for the C64 needs")),
    }
}

fn tool_host(app: &AppHandle) -> R<PathBuf> {
    let p = app.path().resource_dir().map_err(text)?.join("cc-toolhost");
    if p.exists() {
        return Ok(p);
    }
    // While the IDE is being developed.
    let dev = Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/cc-toolhost");
    if dev.exists() { Ok(dev) } else { Err(cc_lang::t!("{} is missing: install the IDE again", p.display())) }
}

/// The MCP server for Claude, and what to give Claude so that it starts it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpServer {
    path: PathBuf,
    claude_code: String,
    claude_desktop: String,
}

/// The window says which language it speaks: lessons, checks, messages and Help follow it.
#[tauri::command]
pub fn language_set(s: S, code: String) {
    let language = cc_learn::Language::from_code(&code);
    cc_lang::set_german(language == cc_learn::Language::De);
    *s.ui_language.lock().unwrap() = language;
}

/// Tools > Connect Claude: the installer puts `cc-mcp` beside the IDE; while the IDE is being developed it is in `target`.
#[tauri::command]
pub fn mcp_server() -> R<McpServer> {
    let exe = std::env::current_exe().map_err(text)?;
    let name = if cfg!(windows) { "cc-mcp.exe" } else { "cc-mcp" };
    let path = exe
        .parent()
        .map(|d| d.join(name))
        .filter(|p| p.is_file())
        .or_else(|| Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/release").join(name)).filter(|p| p.is_file()))
        .ok_or_else(|| cc_lang::t!("cc-mcp is missing: install the IDE again (while developing: cargo build --release -p cc-mcp)"))?;
    let path = dunce(path);
    let desktop = serde_json::json!({ "mcpServers": { "clockcycle": { "command": path, "args": [] } } });
    Ok(McpServer {
        claude_code: format!("claude mcp add clockcycle -- \"{}\"", path.display()),
        claude_desktop: serde_json::to_string_pretty(&desktop).map_err(text)?,
        path,
    })
}

/// Without `..` and without Windows' `\\?\`, as a person would write it.
fn dunce(p: PathBuf) -> PathBuf {
    let p = p.canonicalize().unwrap_or(p);
    match p.to_str().and_then(|s| s.strip_prefix(r"\\?\")) {
        Some(s) if !s.starts_with("UNC") => PathBuf::from(s),
        _ => p,
    }
}

pub(crate) fn host(app: &AppHandle, s: &State) -> R<Host> {
    let sdk = s.config.get().sdk.ok_or_else(|| cc_lang::t!("the IDE doesn't know yet where the SDK is"))?;
    Ok(Host { place: place(s)?, program: tool_host(app)?, sdk })
}

pub(crate) fn project(s: &State) -> R<PathBuf> {
    s.project.lock().unwrap().clone().ok_or_else(|| cc_lang::t!("no project is open"))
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
        return Err(cc_lang::t!("something is running already"));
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

/// Help > View Help and C64 Hardware Reference: the page of a book in the browser.
#[tauri::command(async)]
pub fn help_show(app: AppHandle, book: String) -> R<()> {
    let resources = app.path().resource_dir().map_err(text)?;
    let cache = app.path().app_cache_dir().map_err(text)?.join("help");
    crate::help::show(&crate::help::write_book(&book, &resources, &cache, cc_lang::german())?)
}

/// Help > SDK Reference: rustdoc's pages, built by the tool host, in the browser. Its words go to Output.
#[tauri::command(async)]
pub fn sdk_reference(app: AppHandle, s: S, on: Channel<Event>) -> R<()> {
    let host = host(&app, &s)?;
    let job = begin(&s)?;
    let _end = Ends(&s);
    let page = host.doc(&job, &|e| _ = on.send(e)).map_err(text)?;
    crate::help::show(&page)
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
    Settings::create(&dir, output, false).map_err(text)?;
    s.config.change(|c| c.projects = Some(parent))?;
    Ok(dir)
}

/// An example of the gallery, as the window shows it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExampleShown {
    name: String,
    group: cc_examples::Group,
    title: String,
    about: String,
    level: u8,
    /// A PNG in base64, as the templates' pictures.
    picture: String,
}

#[tauri::command(async)]
pub fn examples_list() -> R<Vec<ExampleShown>> {
    let all = cc_examples::all().map_err(text)?;
    Ok(all
        .into_iter()
        .map(|e| ExampleShown {
            picture: e.picture().map(base64).unwrap_or_default(),
            title: e.title_shown().to_string(),
            about: e.about_shown().to_string(),
            name: e.name,
            group: e.group,
            level: e.level,
        })
        .collect())
}

/// A new project with an example in it: the SDK's template "hello", then the example's files.
#[tauri::command(async)]
pub fn project_create_example(app: AppHandle, s: S, parent: PathBuf, name: String, example: String) -> R<PathBuf> {
    let e = cc_examples::find(&example).map_err(text)?;
    let host = host(&app, &s)?;
    let dir = host.create(&parent, &name, "hello", &Job::default()).map_err(text)?;
    e.write_into(&dir).map_err(text)?;
    let output: &[Output] = if e.disk { &[Output::Prg, Output::D64] } else { &[Output::Prg] };
    Settings::create(&dir, output, e.small).map_err(text)?;
    // `mod assets;` needs the file before the first build, for rust-analyzer.
    let _ = cc_assets::generate::update(&dir);
    s.config.change(|c| c.projects = Some(parent))?;
    Ok(dir)
}

fn base64(bytes: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            out.push(if i <= c.len() { ABC[(n >> (18 - 6 * i)) as usize & 63] as char } else { '=' });
        }
    }
    out
}

#[tauri::command(async)]
pub fn project_open(app: AppHandle, s: S, dir: PathBuf) -> R<Opened> {
    if !dir.join("Cargo.toml").is_file() {
        return Err(cc_lang::t!("{} is no project: it has no Cargo.toml", dir.display()));
    }
    Settings::load(&dir).map_err(text)?;
    let host_dir = host(&app, &s)?.project_to_host(&dir).map_err(text)?;
    let o = Opened {
        name: dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
        tree: files::tree(&dir).map_err(text)?,
        lost: recovery::lost(&dir).map_err(text)?,
        host_dir,
        dir: dir.clone(),
    };
    s.config.change(|c| c.remember(&dir))?;
    *s.running.lock().unwrap() = None;
    *s.project.lock().unwrap() = Some(dir);
    Ok(o)
}

#[tauri::command(async)]
pub fn project_close(s: S) {
    s.language.stop();
    *s.running.lock().unwrap() = None;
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
        return Err(cc_lang::t!("this file is too big for the editor"));
    }
    let b = std::fs::read(p).map_err(fail)?;
    let base = fingerprint(&b);
    match String::from_utf8(b) {
        Ok(text) if !text.contains('\0') => Ok(Text { text, base }),
        _ => Err(cc_lang::t!("this file isn't text, and the IDE has no editor for it yet")),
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

/// VICE, its model for this project, and the options to start it with.
pub(crate) struct Emulator {
    pub found: cc_vice::Found,
    model: cc_vice::Model,
    settings: PathBuf,
    /// Options for VICE: a second SID if a song of the project has one, and those of the tests.
    more: Vec<String>,
}

impl Emulator {
    pub fn new(s: &State, dir: &Path) -> R<Emulator> {
        let model = match Settings::load(dir).map_err(text)?.vice.model {
            Model::Pal => cc_vice::Model::Pal,
            Model::Ntsc => cc_vice::Model::Ntsc,
        };
        let found = cc_vice::find_usable(s.config.get().vice.as_deref()).map_err(text)?;
        let mut more = Vice::sid_options(cc_assets::generate::second_sid(dir));
        // For tests, which run beside other work.
        more.extend(std::env::var("CLOCKCYCLE_VICE_OPTIONS").unwrap_or_default().split_whitespace().map(String::from));
        Ok(Emulator { found, model, settings: cc_vice::settings_in(&s.config.dir).map_err(text)?, more })
    }

    fn more(&self) -> Vec<&str> {
        self.more.iter().map(String::as_str).collect()
    }

    pub fn fits(&self, v: &mut Vice) -> bool {
        v.fits(&self.found.path, self.model, &self.more())
    }

    pub fn start(&self, file: Option<&Path>) -> R<Vice> {
        Vice::start(&self.found.path, file, self.model, &self.settings, &self.more()).map_err(text)
    }
}

/// Starts what [`build`] made, in the VICE that is open already if there is one.
#[tauri::command(async)]
pub fn run(app: AppHandle, s: S, built: Built) -> R<()> {
    let (host, dir) = (host(&app, &s)?, project(&s)?);
    let emulator = Emulator::new(&s, &dir)?;
    let file = host.to_local(built.d64.as_ref().unwrap_or(&built.prg));
    *s.running.lock().unwrap() = Some(built.memory.symbols);
    let mut vice = s.vice.lock().unwrap();
    if let Some(mut v) = vice.take() {
        // Else it hangs, is at its end, or another C64 is needed: a new one.
        if emulator.fits(&mut v) && v.restart(&file).is_ok() {
            v.show();
            *vice = Some(v);
            return Ok(());
        }
        v.stop();
    }
    *vice = Some(emulator.start(Some(&file))?);
    Ok(())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_as_everywhere() {
        assert_eq!([base64(b""), base64(b"M"), base64(b"Ma"), base64(b"Man"), base64(b"Many")], ["", "TQ==", "TWE=", "TWFu", "TWFueQ=="]);
    }

    #[test]
    fn the_gallery_has_its_pictures() {
        let all = examples_list().unwrap();
        assert!(all.iter().all(|e| e.picture.starts_with("iVBOR")), "every example has a PNG");
    }
}
