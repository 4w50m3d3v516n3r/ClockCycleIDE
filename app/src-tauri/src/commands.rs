//! What the window can ask for. `(async)` puts a command on a thread of its own, so that the
//! window never waits.

use std::path::{Path, PathBuf};

use cc_build::{Host, Job};
use cc_project::find::{self, Found, Search};
use cc_project::recovery::{self, Unsaved};
use cc_project::settings::{Expansion, Model, Output};
use cc_project::{Settings, files, fingerprint, write_safely};
use cc_proto::{Built, Event, Template};
use cc_vice::Vice;
use serde::{Deserialize, Serialize};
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
    /// The SDK in use: Setup's choice, else the one that came with the IDE.
    sdk: Option<PathBuf>,
    sdk_problem: Option<String>,
    /// The SDK that came with the IDE, if it did.
    sdk_own: Option<PathBuf>,
    /// The release it was taken from (`v0.2.0`).
    sdk_release: Option<String>,
    compiler: bool,
    /// Microsoft's C++ build tools, for the build scripts.
    build_tools: bool,
    vice: Option<cc_vice::Found>,
    vice_ok: bool,
    templates: Vec<Template>,
    /// When the IDE's tool host doesn't work at all.
    problem: Option<String>,
}

/// The tool host: the installer puts it beside the IDE (a "sidecar", as `cc-mcp`); while the IDE is being developed,
/// `scripts/build-toolhost.ps1` puts it into `resources`.
fn tool_host() -> R<PathBuf> {
    let exe = std::env::current_exe().map_err(text)?;
    let beside = cc_build::tool_host_in(exe.parent().unwrap_or(Path::new(".")));
    if beside.is_file() {
        return Ok(beside);
    }
    let dev = cc_build::tool_host_in(&Path::new(env!("CARGO_MANIFEST_DIR")).join("resources"));
    if dev.is_file() { Ok(dev) } else { Err(cc_lang::t!("{} is missing: install the IDE again", beside.display())) }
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

pub(crate) fn host(s: &State) -> R<Host> {
    let sdk = s.config.get().sdk_in_use().ok_or_else(|| cc_lang::t!("the IDE doesn't know yet where the SDK is"))?;
    Ok(Host { program: tool_host()?, sdk })
}

pub(crate) fn project(s: &State) -> R<PathBuf> {
    s.project.lock().unwrap().clone().ok_or_else(|| cc_lang::t!("no project is open"))
}

#[tauri::command(async)]
pub fn environment(s: S) -> Environment {
    let c = s.config.get();
    let vice = cc_vice::find(c.vice.as_deref());
    let own = cc_project::sdk::own();
    let mut e = Environment {
        vice_ok: vice.as_ref().is_some_and(cc_vice::Found::is_new_enough),
        vice,
        sdk: c.sdk_in_use(),
        sdk_problem: None,
        sdk_release: own.as_deref().and_then(cc_project::sdk::release_of),
        sdk_own: own,
        compiler: false,
        build_tools: false,
        templates: vec![],
        problem: None,
    };
    let check = tool_host().and_then(|program| {
        // The compiler can be checked also without an SDK.
        let host = Host { sdk: c.sdk_in_use().unwrap_or_else(|| program.clone()), program };
        host.check(&Job::default()).map_err(text)
    });
    match check {
        Ok(k) => {
            e.compiler = k.compiler;
            e.build_tools = k.build_tools;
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
pub fn install_compiler(s: S, on: Channel<Event>) -> R<()> {
    let program = tool_host()?;
    let host = Host { sdk: program.clone(), program };
    let job = begin(&s)?;
    let _end = Ends(&s);
    host.install(&job, &|e| _ = on.send(e)).map_err(text)
}

/// Setup: VICE from its makers' page, into the tool host's cache; then it is Setup's VICE.
#[tauri::command(async)]
pub fn install_vice(s: S, on: Channel<Event>) -> R<PathBuf> {
    let program = tool_host()?;
    let host = Host { sdk: program.clone(), program };
    let job = begin(&s)?;
    let _end = Ends(&s);
    let dir = host.install_vice(&job, &|e| _ = on.send(e)).map_err(text)?;
    s.config.change(|c| c.vice = Some(dir.clone()))?;
    Ok(dir)
}

/// Setup: Microsoft's C++ build tools, through winget.
#[tauri::command(async)]
pub fn install_build_tools(s: S, on: Channel<Event>) -> R<()> {
    let program = tool_host()?;
    let host = Host { sdk: program.clone(), program };
    let job = begin(&s)?;
    let _end = Ends(&s);
    host.install_build_tools(&job, &|e| _ = on.send(e)).map_err(text)
}

/// Help > View Help and C64 Hardware Reference: the page of a book in the browser.
#[tauri::command(async)]
pub fn help_show(app: AppHandle, book: String) -> R<()> {
    let resources = app.path().resource_dir().map_err(text)?;
    let cache = app.path().app_cache_dir().map_err(text)?.join("help");
    crate::help::show(&crate::help::write_book(&book, &resources, &cache, cc_lang::german())?)
}

/// A Markdown file in the editor as a page: `file` is where it is, for its pictures; `text` what the editor has.
#[tauri::command(async)]
pub fn markdown_html(file: PathBuf, text: String) -> String {
    crate::help::document(&text, &file)
}

/// A link to the web from a page in the editor, in the browser that Windows uses for it.
#[tauri::command(async)]
pub fn link_open(url: String) -> R<()> {
    if !(url.starts_with("https://") || url.starts_with("http://")) || url.chars().any(|c| c.is_whitespace() || c == '"') {
        return Err(cc_lang::t!("cannot open {url}"));
    }
    std::process::Command::new("explorer.exe").arg(&url).spawn().map(drop).map_err(|e| cc_lang::t!("cannot open {url}: {e}"))
}

/// Project Explorer's Open Folder in File Explorer, and a tab's Open Containing Folder: a file chosen in Windows
/// Explorer, a folder opened. `path` is the project's (with `/`), or a whole one for a file of the SDK.
#[tauri::command(async)]
pub fn reveal(s: S, path: String) -> R<()> {
    let full = match Path::new(&path).is_absolute() {
        true => PathBuf::from(&path),
        false => files::inside(&project(&s)?, &path).map_err(text)?,
    };
    if !full.exists() {
        return Err(cc_lang::t!("{} isn't there", full.display()));
    }
    if let Some(logged) = crate::help::logged(&full) {
        return logged;
    }
    show_in_explorer(&full).map_err(|e| cc_lang::t!("cannot open {}: {e}", full.display()))
}

#[cfg(windows)]
fn show_in_explorer(p: &Path) -> std::io::Result<()> {
    use std::os::windows::process::CommandExt;
    let mut c = std::process::Command::new("explorer.exe");
    let p = p.display().to_string().replace('/', "\\");
    // Explorer reads its own command line: the quotation marks must be around the path alone.
    if Path::new(&p).is_dir() {
        c.arg(&p)
    } else {
        c.raw_arg(format!("/select,\"{p}\""))
    };
    c.spawn().map(drop)
}

#[cfg(not(windows))]
fn show_in_explorer(p: &Path) -> std::io::Result<()> {
    let folder = if p.is_dir() { p } else { p.parent().unwrap_or(p) };
    std::process::Command::new("xdg-open").arg(folder).spawn().map(drop)
}

/// Where Find in Files looks.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LookIn {
    /// The project's folder, without what a build made.
    Project,
    /// Setup's SDK, to read.
    Sdk,
    /// Only the texts the window gives.
    Documents,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FindIn {
    query: find::Query,
    look_in: LookIn,
    /// The editor's texts, by the tool host's path: they count instead of what is on disk, which may be older.
    documents: Vec<(String, String)>,
}

/// Edit > Find and Replace > Find in Files. The files are named by the tool host's path, as the editor knows them.
#[tauri::command(async)]
pub fn find_in_files(s: S, find: FindIn) -> R<Found> {
    let search = Search::new(&find.query).map_err(text)?;
    let mut given: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    let (folder, named, top) = match find.look_in {
        LookIn::Documents => {
            let name = |f: &str| f.rsplit('/').next().unwrap_or(f).to_string();
            let texts = find.documents.into_iter().filter(|(f, _)| search.wants(&name(f))).map(|(f, t)| (f, Some(t)));
            return Ok(find::search(&search, texts));
        }
        LookIn::Project => {
            let dir = project(&s)?;
            let named = host(&s)?.project_to_host(&dir).map_err(text)?;
            (dir, named, &[files::OUTPUT][..])
        }
        LookIn::Sdk => {
            let sdk = s.config.get().sdk_in_use().ok_or_else(|| cc_lang::t!("the IDE doesn't know yet where the SDK is"))?;
            // As Cargo got it: with links, as rust-analyzer names the SDK's files.
            let named = host(&s)?.to_host(&sdk).map_err(text)?;
            (sdk, named, &[][..])
        }
    };
    given.extend(find.documents);
    let all = find::files(&folder, top, &search).map_err(text)?;
    let texts = all.into_iter().map(|(path, file)| {
        let name = format!("{}/{path}", named.trim_end_matches('/'));
        let t = given.remove(&name).or_else(|| find::text_of(&file));
        (name, t)
    });
    Ok(find::search(&search, texts))
}

/// What the window keeps for a project, in its folder `.clockcycle`: breakpoints and watches, bookmarks.
fn state_file(s: &State, name: &str) -> R<PathBuf> {
    if !["debug", "bookmarks"].contains(&name) {
        return Err(format!("{name}?"));
    }
    Ok(project(s)?.join(".clockcycle").join(format!("{name}.json")))
}

/// What the window kept for this project, or `null`.
#[tauri::command(async)]
pub fn project_state_load(s: S, name: String) -> R<serde_json::Value> {
    let b = std::fs::read(state_file(&s, &name)?).unwrap_or_default();
    Ok(serde_json::from_slice(&b).unwrap_or_default())
}

#[tauri::command(async)]
pub fn project_state_save(s: S, name: String, value: serde_json::Value) -> R<()> {
    write_safely(&state_file(&s, &name)?, value.to_string().as_bytes()).map_err(text)
}

/// Help > SDK Reference: the API of the SDK's website, if the SDK has one; else rustdoc's pages, built by the tool
/// host, in the browser. Its words go to Output.
#[tauri::command(async)]
pub fn sdk_reference(s: S, on: Channel<Event>) -> R<()> {
    if let Some(site) = s.config.get().sdk_in_use().and_then(|sdk| cc_project::sdk::site(&sdk)) {
        return crate::help::show(&site_page(&site, "api/index.html"));
    }
    let host = host(&s)?;
    let job = begin(&s)?;
    let _end = Ends(&s);
    let page = host.doc(&job, &|e| _ = on.send(e)).map_err(text)?;
    crate::help::show(&page)
}

/// Help > SDK Guide: the SDK's website in the browser. A clone of the SDK has none: then the one that came with the IDE.
#[tauri::command(async)]
pub fn sdk_guide(s: S) -> R<()> {
    let site = |sdk: PathBuf| cc_project::sdk::site(&sdk);
    let site = s.config.get().sdk_in_use().and_then(site).or_else(|| cc_project::sdk::own().and_then(site)).ok_or_else(|| {
        cc_lang::t!(
            "the SDK's guide is the folder doc beside c64-rs, which the IDE's installer and the SDK's releases bring. This SDK has none: choose the IDE's own in Tools > Setup, or build it in the SDK with cargo xtask c64 --site"
        )
    })?;
    crate::help::show(&site_page(&site, "index.html"))
}

/// A page of the SDK's website in the IDE's language, if the site has it there. `page` is written with `/`.
fn site_page(site: &Path, page: &str) -> PathBuf {
    let at = |language: &str| page.split('/').fold(site.join(language), |p, part| p.join(part));
    let german = at("de");
    if cc_lang::german() && german.is_file() { german } else { at("en") }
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
    /// The folder as the tool host writes it (`E:/src/game`): the language server and the compiler use such paths.
    host_dir: String,
    tree: Vec<files::Entry>,
    lost: Vec<Unsaved>,
    /// The project's SDK, if it is another folder than Setup's.
    sdk: Option<cc_project::sdk::Differs>,
}

#[tauri::command(async)]
pub fn project_create(s: S, parent: PathBuf, name: String, template: String) -> R<PathBuf> {
    let host = host(&s)?;
    let dir = host.create(&parent, &name, &template, &Job::default()).map_err(text)?;
    // The template for programs with files on their disk needs the disk.
    let output: &[Output] = if template == "app" { &[Output::Prg, Output::D64] } else { &[Output::Prg] };
    Settings::create(&dir, output, false, Expansion::None).map_err(text)?;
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
pub fn project_create_example(s: S, parent: PathBuf, name: String, example: String) -> R<PathBuf> {
    let e = cc_examples::find(&example).map_err(text)?;
    let host = host(&s)?;
    let dir = host.create(&parent, &name, "hello", &Job::default()).map_err(text)?;
    e.write_into(&dir).map_err(text)?;
    let output: &[Output] = if e.disk { &[Output::Prg, Output::D64] } else { &[Output::Prg] };
    Settings::create(&dir, output, e.small, e.expansion).map_err(text)?;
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
pub fn project_open(s: S, dir: PathBuf) -> R<Opened> {
    if !dir.join("Cargo.toml").is_file() {
        return Err(cc_lang::t!("{} is no project: it has no Cargo.toml", dir.display()));
    }
    Settings::load(&dir).map_err(text)?;
    let host_dir = host(&s)?.project_to_host(&dir).map_err(text)?;
    let o = Opened {
        name: dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
        tree: files::tree(&dir).map_err(text)?,
        lost: recovery::lost(&dir).map_err(text)?,
        sdk: s.config.get().sdk_in_use().and_then(|sdk| cc_project::sdk::differs(&dir, &sdk).ok().flatten()),
        host_dir,
        dir: dir.clone(),
    };
    s.config.change(|c| c.remember(&dir))?;
    *s.running.lock().unwrap() = None;
    *s.project.lock().unwrap() = Some(dir);
    Ok(o)
}

/// Points the open project at Setup's SDK: the path of `c64` in its `Cargo.toml`.
#[tauri::command(async)]
pub fn project_use_sdk(s: S) -> R<()> {
    let sdk = s.config.get().sdk_in_use().ok_or_else(|| cc_lang::t!("the IDE doesn't know yet where the SDK is"))?;
    cc_project::sdk::use_sdk(&project(&s)?, &sdk).map_err(text)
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
pub fn file_read_outside(s: S, path: String) -> R<Text> {
    read(&host(&s)?.to_local(&path))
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
pub fn build(s: S, on: Channel<Event>) -> R<Built> {
    // First, so that it can be cancelled from the beginning.
    let job = begin(&s)?;
    let _end = Ends(&s);
    let (host, dir) = (host(&s)?, project(&s)?);
    let settings = Settings::load(&dir).map_err(text)?;
    host.build(&dir, settings.wants_disk(), &job, &|e| _ = on.send(e)).map_err(text)
}

/// Build > Clean: the project's own compiled code and its `build` folder; the SDK stays compiled.
#[tauri::command(async)]
pub fn clean(s: S, on: Channel<Event>) -> R<()> {
    let job = begin(&s)?;
    let _end = Ends(&s);
    let (host, dir) = (host(&s)?, project(&s)?);
    host.clean(&dir, &job, &|e| _ = on.send(e)).map_err(text)
}

/// VICE, its model for this project, and the options to start it with.
pub(crate) struct Emulator {
    pub found: cc_vice::Found,
    model: cc_vice::Model,
    settings: PathBuf,
    /// Options for VICE: a second SID if a song of the project has one, its RAM expansion, the disks of drives 9 to 11,
    /// and those of the tests.
    more: Vec<String>,
    /// Disks in drives 9 to 11: VICE keeps such a disk as it was when it went in, so a VICE that is open has an old one.
    fresh: bool,
}

impl Emulator {
    /// `drives`: the disks for drives 9 to 11 that the build made (`Built::drives`).
    pub fn new(s: &State, dir: &Path, drives: &[(u8, PathBuf)]) -> R<Emulator> {
        let vice = Settings::load(dir).map_err(text)?.vice;
        let model = match vice.model {
            Model::Pal => cc_vice::Model::Pal,
            Model::Ntsc => cc_vice::Model::Ntsc,
        };
        let found = cc_vice::find_usable(s.config.get().vice.as_deref()).map_err(text)?;
        let mut more = Vice::sid_options(cc_assets::generate::second_sid(dir));
        more.extend(Vice::expansion_options(vice.expansion.name(), vice.expansion_size));
        more.extend(Vice::drive_options(&drives.iter().map(|(n, p)| (*n, p.as_path())).collect::<Vec<_>>()));
        // For tests, which run beside other work.
        more.extend(std::env::var("CLOCKCYCLE_VICE_OPTIONS").unwrap_or_default().split_whitespace().map(String::from));
        Ok(Emulator { found, model, settings: cc_vice::settings_in(&s.config.dir).map_err(text)?, more, fresh: !drives.is_empty() })
    }

    fn more(&self) -> Vec<&str> {
        self.more.iter().map(String::as_str).collect()
    }

    pub fn fits(&self, v: &mut Vice) -> bool {
        !self.fresh && v.fits(&self.found.path, self.model, &self.more())
    }

    pub fn start(&self, file: Option<&Path>) -> R<Vice> {
        Vice::start(&self.found.path, file, self.model, &self.settings, &self.more()).map_err(text)
    }
}

/// Starts what [`build`] made, in the VICE that is open already if there is one.
#[tauri::command(async)]
pub fn run(s: S, built: Built) -> R<()> {
    let (host, dir) = (host(&s)?, project(&s)?);
    let file = host.to_local(built.d64.as_ref().unwrap_or(&built.prg));
    let drives = drives_of(&host, &built);
    start_in_vice(&s, &dir, &file, &drives, Some(built.memory.symbols))
}

/// Project Explorer: a program or a disk of the project, in VICE; one of the `build` folder, or one the person put there.
#[tauri::command(async)]
pub fn program_run(s: S, path: String) -> R<()> {
    let dir = project(&s)?;
    let file = files::inside(&dir, &path).map_err(text)?;
    let kind = file.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    if !RUNS.contains(&kind.as_str()) {
        return Err(cc_lang::t!("VICE starts programs and disks ({}), not {path}", RUNS.join(", ")));
    }
    // Without its symbols: the memory map can't follow it.
    start_in_vice(&s, &dir, &file, &[], None)
}

/// What VICE can start by itself.
const RUNS: [&str; 4] = ["prg", "d64", "t64", "crt"];

/// The disks for drives 9 to 11 that a build made, on this PC.
pub(crate) fn drives_of(host: &Host, built: &Built) -> Vec<(u8, PathBuf)> {
    built.drives.iter().map(|d| (d.drive, host.to_local(&d.d64))).collect()
}

fn start_in_vice(s: &State, dir: &Path, file: &Path, drives: &[(u8, PathBuf)], symbols: Option<Vec<cc_proto::Symbol>>) -> R<()> {
    let emulator = Emulator::new(s, dir, drives)?;
    let file = file.to_path_buf();
    *s.running.lock().unwrap() = symbols;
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
pub fn language_start(s: S, on: Channel<Option<String>>) -> R<LanguageServer> {
    let (host, dir) = (host(&s)?, project(&s)?);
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
