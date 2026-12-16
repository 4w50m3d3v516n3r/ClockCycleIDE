//! The tools, as `tools/list` describes them and `tools/call` runs them.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use cc_build::Job;
use cc_learn::library::Library;
use cc_learn::proposal;
use serde_json::{Value, json};

use crate::{Server, sdk};

type Content = Vec<Value>;

fn text(s: impl Into<String>) -> Content {
    vec![json!({ "type": "text", "text": s.into() })]
}

fn tool(name: &str, title: &str, description: &str, properties: Value, required: &[&str], read_only: bool) -> Value {
    json!({
        "name": name,
        "title": title,
        "description": description,
        "inputSchema": { "type": "object", "properties": properties, "required": required },
        "annotations": { "readOnlyHint": read_only, "destructiveHint": false, "openWorldHint": false },
    })
}

pub fn list() -> Vec<Value> {
    let project = json!({ "type": "string", "description": "The project's folder on this PC" });
    let files = json!({
        "type": "array",
        "description": "Each file's whole new text. Paths are in the courses folder, as learning_read gives them: <course>/<NN-id>.md for the lesson, <course>/<id>/... for its exercise (src/main.rs, check.toml, solution/src/main.rs).",
        "items": { "type": "object", "properties": { "path": { "type": "string" }, "text": { "type": "string" } }, "required": ["path", "text"] },
    });
    vec![
        tool(
            "sdk_inventory",
            "The SDK: version, crates, public items",
            "The C64 SDK the IDE uses: its version and commit, its crates, and how its public items differ from those the lessons were written against (courses/sdk-api.txt). Lessons whose `sdk` the version doesn't fit are named. Building the item list takes some seconds.",
            json!({ "items": { "type": "boolean", "description": "Also list every public item (long). Default false: only the differences." } }),
            &[],
            true,
        ),
        tool(
            "learning_list",
            "Courses and lessons",
            "Every course and lesson: ids, titles, files, the SDK versions they are for, exercises; problems in the courses; proposals that wait for a person.",
            json!({}),
            &[],
            true,
        ),
        tool(
            "learning_read",
            "Read a lesson",
            "A lesson's Markdown, its translations (01-x.de.md) and its exercise's files (the start, check.toml, the solution), each with its path in the courses folder. A lesson begins with TOML between +++ lines (id, title, sdk, requires, minutes); each '## ' heading is a step; ```quiz, ```exercise and ```rust program blocks make quizzes, the exercise and programs to run. Lines in other ```rust blocks must be lines of the lesson's programs.",
            json!({ "id": { "type": "string", "description": "The lesson's id" } }),
            &["id"],
            true,
        ),
        tool(
            "learning_update",
            "Propose a change to a lesson",
            "Proposes new text for a lesson's files. Nothing changes yet: the change is checked (the lesson must still parse, quizzes and checks must be valid, code in the text must be in its programs) and put aside; a person sees the difference in the IDE and accepts or rejects it. Gives the difference.",
            json!({ "id": { "type": "string", "description": "The lesson's id" }, "summary": { "type": "string", "description": "Why, in a sentence, for the person who reviews it" }, "files": files }),
            &["id", "summary", "files"],
            false,
        ),
        tool(
            "learning_create",
            "Propose a new lesson",
            "Proposes a new lesson in an existing course: its Markdown file (<course>/<NN-id>.md) and, with an exercise, its folder. Checked and put aside like learning_update.",
            json!({ "id": { "type": "string", "description": "The new lesson's id: small letters, digits and -" }, "summary": { "type": "string" }, "files": files }),
            &["id", "summary", "files"],
            false,
        ),
        tool(
            "docs_check_drift",
            "Check lessons, examples and snippets against the SDK",
            "Builds and runs what refers to the SDK: each lesson's programs, each exercise (its start must build and fail its check, its solution must pass), each example in VICE against its picture, and the code in READMEs and lessons. Takes minutes; narrow it with the arguments. Lists what broke.",
            json!({
                "lessons": { "type": "array", "items": { "type": "string" }, "description": "Only these lessons; empty: all" },
                "examples": { "type": "array", "items": { "type": "string" }, "description": "Only these examples; empty: all" },
                "parts": { "type": "array", "items": { "enum": ["snippets", "lessons", "examples"] }, "description": "What to check; default all three" },
            }),
            &[],
            true,
        ),
        tool("examples_list", "The example gallery", "The examples: name, group, level, title and what each shows.", json!({}), &[], true),
        tool(
            "examples_run",
            "Run an example in VICE",
            "Builds an example in a new project and runs it in VICE, which nobody sees, for the seconds of its test; gives the picture and whether it is the example's picture.png.",
            json!({ "name": { "type": "string" } }),
            &["name"],
            true,
        ),
        tool(
            "project_build",
            "Build a project",
            "Builds a project with the SDK: the compiler's errors and warnings, the program's size and where it is.",
            json!({ "project": project }),
            &["project"],
            true,
        ),
        tool(
            "project_run_vice",
            "Run a project in VICE",
            "Builds a project and starts it in VICE, minimised and silent unless show is true. vice_screenshot and vice_read_memory look at it; vice_stop ends it.",
            json!({ "project": project, "show": { "type": "boolean", "description": "VICE's window in front instead of minimised" } }),
            &["project"],
            true,
        ),
        tool("vice_screenshot", "What VICE shows", "The picture of the VICE that project_run_vice started, with the border, as a PNG.", json!({}), &[], true),
        tool(
            "vice_read_memory",
            "Read the C64's memory",
            "Bytes of the C64 that project_run_vice started, as the processor sees them ($D000-$DFFF: the chips). The C64 stops while it is read.",
            json!({ "address": { "type": "string", "description": "$0400, 0x400 or 1024" }, "length": { "type": "integer", "minimum": 1, "maximum": 4096 } }),
            &["address", "length"],
            true,
        ),
        tool("vice_stop", "End VICE", "Ends the VICE that project_run_vice started.", json!({}), &[], false),
        tool(
            "assets_list",
            "A project's assets",
            "The project's sprites, characters and maps, pictures and songs in assets/, with what the IDE generates for each in src/assets.rs.",
            json!({ "project": project }),
            &["project"],
            true,
        ),
        tool(
            "assets_export",
            "Export an asset",
            "Writes an asset as another program's file: a picture (.picture.ron) as png, koala, artStudio, advancedArtStudio, doodle, amica, fliGraph, afli; a sprite (.sprites.ron) as png, spd or bin by the file's extension; a song (.song.ron) as sid or prg; characters or a map (.tiles.ron) as bytes. An existing file stays unless overwrite is true.",
            json!({
                "project": project,
                "file": { "type": "string", "description": "The asset, in the project: assets/title.picture.ron" },
                "to": { "type": "string", "description": "The file to write, on this PC" },
                "format": { "type": "string", "description": "For pictures: png, koala, ...; for maps: characters or map" },
                "number": { "type": "integer", "description": "Which sprite or map, from 0" },
                "overwrite": { "type": "boolean" },
            }),
            &["project", "file", "to"],
            false,
        ),
    ]
}

fn string<'a>(args: &'a Value, key: &str) -> Result<&'a str, String> {
    args.get(key).and_then(Value::as_str).ok_or_else(|| format!("{key} is missing"))
}

fn strings(args: &Value, key: &str) -> Vec<String> {
    args.get(key).and_then(Value::as_array).map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect()).unwrap_or_default()
}

pub fn call(server: &mut Server, name: &str, args: &Value) -> Result<Content, String> {
    match name {
        "sdk_inventory" => inventory(server, args.get("items").and_then(Value::as_bool).unwrap_or(false)),
        "learning_list" => learning_list(server),
        "learning_read" => learning_read(server, string(args, "id")?),
        "learning_update" | "learning_create" => propose(server, args, name == "learning_create"),
        "docs_check_drift" => drift(server, args),
        "examples_list" => examples_list(),
        "examples_run" => examples_run(server, string(args, "name")?),
        "project_build" => project_build(server, Path::new(string(args, "project")?)).map(|(_, report)| text(report)),
        "project_run_vice" => run_vice(server, Path::new(string(args, "project")?), args.get("show").and_then(Value::as_bool).unwrap_or(false)),
        "vice_screenshot" => screenshot(server),
        "vice_read_memory" => read_memory(server, string(args, "address")?, args.get("length").and_then(Value::as_u64).unwrap_or(16)),
        "vice_stop" => Ok(text(match server.vice.take() {
            Some(mut v) => {
                v.stop();
                "VICE has ended."
            }
            None => "No VICE was running.",
        })),
        "assets_list" => assets_list(Path::new(string(args, "project")?)),
        "assets_export" => assets_export(server, args),
        _ => Err(format!("there is no tool {name}")),
    }
}

fn library(server: &Server) -> Result<Library, String> {
    Ok(Library::open(&server.courses()?))
}

fn inventory(server: &Server, all: bool) -> Result<Content, String> {
    let s = server.settings();
    let sdk = s.sdk.ok_or("the IDE doesn't know where the SDK is yet")?;
    let version = sdk::version(&sdk).unwrap_or_else(|| "?".into());
    let mut out = format!("SDK in {}\nversion {version}\ncommit {}\n\nCrates:\n", sdk.display(), sdk::commit(&sdk).unwrap_or_else(|| "?".into()));
    for (name, about) in sdk::crates(&sdk) {
        let _ = writeln!(out, "- {name}: {about}");
    }
    let lib = library(server)?;
    let unfit: Vec<String> = lib
        .lessons()
        .filter(|(_, l)| !sdk::fits(&version, &l.lesson.front.sdk))
        .map(|(_, l)| format!("{} (sdk = \"{}\")", l.lesson.front.id, l.lesson.front.sdk))
        .collect();
    let _ = writeln!(out, "\nLessons whose sdk this version doesn't fit: {}", if unfit.is_empty() { "none".into() } else { unfit.join(", ") });
    let items = sdk::items_in(&sdk::doc_folder(server)?);
    let _ = writeln!(out, "\n{} public items (structs, enums, functions, traits, macros, constants, statics, types).", items.len());
    match sdk::snapshot(&server.courses()?) {
        Some(before) => {
            let gone: Vec<&String> = before.difference(&items).collect();
            let new: Vec<&String> = items.difference(&before).collect();
            let _ = writeln!(out, "Since the lessons were written ({}): {} gone, {} new.", sdk::SNAPSHOT, gone.len(), new.len());
            for g in gone {
                let _ = writeln!(out, "- gone: {g}");
            }
            for n in new {
                let _ = writeln!(out, "+ new: {n}");
            }
        }
        None => out += "There is no courses/sdk-api.txt to compare with: `cc-mcp api-snapshot` writes it.\n",
    }
    if all {
        out += "\nAll items:\n";
        for i in &items {
            let _ = writeln!(out, "{i}");
        }
    }
    Ok(text(out))
}

fn learning_list(server: &Server) -> Result<Content, String> {
    let lib = library(server)?;
    let courses: Vec<Value> = lib
        .courses
        .iter()
        .map(|c| {
            json!({
                "id": c.id, "title": c.title, "about": c.about, "badge": c.badge,
                "lessons": c.lessons.iter().map(|l| json!({
                    "id": l.lesson.front.id, "title": l.lesson.front.title, "file": l.file, "sdk": l.lesson.front.sdk,
                    "requires": l.lesson.front.requires, "minutes": l.lesson.front.minutes, "exercise": l.lesson.exercise().is_some(),
                    "steps": l.lesson.steps.iter().map(|s| s.title.clone()).collect::<Vec<_>>(),
                })).collect::<Vec<_>>(),
            })
        })
        .collect();
    let proposals: Vec<Value> = proposal::list(&lib.root).into_iter().map(|p| json!({ "id": p.id, "lesson": p.lesson, "summary": p.summary })).collect();
    let all = json!({ "folder": lib.root, "courses": courses, "problems": lib.problems, "proposalsWaiting": proposals });
    Ok(text(serde_json::to_string_pretty(&all).unwrap_or_default()))
}

fn learning_read(server: &Server, id: &str) -> Result<Content, String> {
    let lib = library(server)?;
    let (_, e) = lib.find(id).ok_or_else(|| format!("there is no lesson \"{id}\""))?;
    let mut out = format!("=== {} ===\n{}", e.file, std::fs::read_to_string(lib.root.join(&e.file)).map_err(|x| x.to_string())?);
    // Its translations, which change with it.
    for l in cc_learn::Language::TRANSLATIONS {
        let file = e.file.replace(".md", &format!(".{}.md", l.code()));
        if let Ok(t) = std::fs::read_to_string(lib.root.join(&file)) {
            out += &format!("\n=== {file} ===\n{t}");
        }
    }
    if let Some(dir) = lib.exercise_dir(id).filter(|d| d.is_dir()) {
        let mut files = Vec::new();
        let mut stack = vec![dir.clone()];
        while let Some(d) = stack.pop() {
            for f in std::fs::read_dir(&d).into_iter().flatten().flatten() {
                if f.path().is_dir() {
                    stack.push(f.path());
                } else {
                    files.push(f.path());
                }
            }
        }
        files.sort();
        for f in files {
            let rel = f.strip_prefix(&lib.root).unwrap_or(&f).to_string_lossy().replace('\\', "/");
            match std::fs::read_to_string(&f) {
                Ok(t) => out += &format!("\n=== {rel} ===\n{t}"),
                Err(_) => out += &format!("\n=== {rel} === (not text)\n"),
            }
        }
    }
    Ok(text(out))
}

fn propose(server: &Server, args: &Value, new: bool) -> Result<Content, String> {
    let lib = library(server)?;
    let id = string(args, "id")?;
    let files: Vec<(String, String)> = args
        .get("files")
        .and_then(Value::as_array)
        .ok_or("files is missing")?
        .iter()
        .map(|f| Ok((string(f, "path")?.replace('\\', "/"), string(f, "text")?.to_string())))
        .collect::<Result<_, String>>()?;
    let (p, diff) = proposal::propose(&lib, id, args.get("summary").and_then(Value::as_str).unwrap_or(""), &files, new)?;
    Ok(text(format!(
        "Proposal {} is waiting: a person reviews it in the IDE (Help > Courses) and accepts or rejects it. Nothing has changed yet.\n\n{diff}",
        p.id
    )))
}

fn drift(server: &Server, args: &Value) -> Result<Content, String> {
    let parts = strings(args, "parts");
    let wants = |p: &str| parts.is_empty() || parts.iter().any(|x| x == p);
    let mut problems: Vec<String> = Vec::new();
    let mut fine: Vec<String> = Vec::new();
    let lib = library(server)?;
    if wants("snippets") {
        problems.extend(cc_examples::readme_problems().map_err(|e| e.to_string())?);
        // A lesson's code in the text is checked when the library is read.
        problems.extend(lib.problems.iter().cloned());
        fine.push("snippets in READMEs and lessons checked".into());
    }
    let job = Job::default();
    if wants("lessons") {
        let host = server.host()?;
        let vice = server.vice_program()?;
        let found = cc_learn::drift::check(&lib, &strings(args, "lessons"), &host, &vice, &job, &|line| eprintln!("{line}"));
        // The library's own problems are among the snippets'.
        problems.extend(found.into_iter().filter(|p| !lib.problems.contains(p)));
        fine.push("lessons built and their exercises checked in VICE".into());
    }
    if wants("examples") {
        let host = server.host()?;
        let vice = server.vice_program()?;
        let only = strings(args, "examples");
        let temp = tempfile::tempdir().map_err(|e| e.to_string())?;
        for e in cc_examples::all().map_err(|e| e.to_string())? {
            if !only.is_empty() && !only.contains(&e.name) {
                continue;
            }
            let shown = cc_examples::vice::build(&host, &e, temp.path(), &job).and_then(|f| cc_examples::vice::run(&vice, &f, &e, temp.path()));
            match shown.and_then(|png| cc_examples::vice::compare(&e, &png)) {
                Ok(()) => eprintln!("{}: as picture.png", e.name),
                Err(x) => problems.push(format!("example {}: {x}", e.name)),
            }
        }
        fine.push("examples built and compared with their pictures in VICE".into());
    }
    Ok(text(if problems.is_empty() {
        format!("Nothing broke: {}.", fine.join("; "))
    } else {
        format!("{} problems ({}):\n{}", problems.len(), fine.join("; "), problems.join("\n"))
    }))
}

fn examples_list() -> Result<Content, String> {
    let all: Vec<Value> = cc_examples::all()
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|e| json!({ "name": e.name, "group": e.group, "level": e.level, "title": e.title, "about": e.about }))
        .collect();
    Ok(text(serde_json::to_string_pretty(&all).unwrap_or_default()))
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

fn image(png: &[u8]) -> Value {
    json!({ "type": "image", "data": base64(png), "mimeType": "image/png" })
}

fn examples_run(server: &Server, name: &str) -> Result<Content, String> {
    let e = cc_examples::find(name).map_err(|e| e.to_string())?;
    let (host, vice) = (server.host()?, server.vice_program()?);
    let temp = tempfile::tempdir().map_err(|e| e.to_string())?;
    let files = cc_examples::vice::build(&host, &e, temp.path(), &Job::default())?;
    let png = cc_examples::vice::run(&vice, &files, &e, temp.path())?;
    let verdict = match cc_examples::vice::compare(&e, &png) {
        Ok(()) => format!("{}: after {} seconds VICE shows the example's picture.png, dot for dot.", e.name, e.test.seconds),
        Err(x) => format!("{}: after {} seconds VICE shows something else than picture.png: {x}.", e.name, e.test.seconds),
    };
    Ok(vec![json!({ "type": "text", "text": verdict }), image(&png)])
}

/// Builds a project: the program, and what to tell about it.
fn project_build(server: &Server, dir: &Path) -> Result<(cc_proto::Built, String), String> {
    let host = server.host()?;
    let settings = cc_project::Settings::load(dir).map_err(|e| e.to_string())?;
    // The IDE writes src/assets.rs before each build; so do we.
    cc_assets::generate::update(dir).map_err(|p| format!("assets: {p:?}"))?;
    let said = std::sync::Mutex::new(Vec::new());
    let built = host.build(dir, settings.wants_disk(), &Job::default(), &|e| {
        if let cc_proto::Event::Diagnostic(d) = e {
            let place = d.place.as_ref().map(|p| format!("{}:{}:{}: ", p.file, p.line, p.column)).unwrap_or_default();
            let level = match d.level {
                cc_proto::Level::Error => "error",
                cc_proto::Level::Warning => "warning",
                cc_proto::Level::Note => "note",
            };
            said.lock().unwrap().push(format!("{level}: {place}{}", d.message));
        }
    });
    let said = said.into_inner().unwrap();
    match built {
        Ok(b) => {
            let report = format!(
                "Built in {:.1} s: {} ({} bytes from ${:04X}), {} bytes free below ${:04X}.\n{}",
                b.milliseconds as f64 / 1000.0,
                host.to_local(&b.prg).display(),
                b.memory.file_end - b.memory.start,
                b.memory.start,
                b.memory.limit.saturating_sub(b.memory.end),
                b.memory.limit,
                said.join("\n")
            );
            Ok((b, report))
        }
        Err(e) => Err(format!("The build failed: {e}\n{}", said.join("\n"))),
    }
}

fn run_vice(server: &mut Server, dir: &Path, show: bool) -> Result<Content, String> {
    let (b, report) = project_build(server, dir)?;
    let host = server.host()?;
    let file = host.to_local(b.d64.as_ref().unwrap_or(&b.prg));
    let program = server.vice_program()?;
    let settings = cc_vice::settings_in(&server.settings_dir).map_err(|e| e.to_string())?;
    let model = match cc_project::Settings::load(dir).map_err(|e| e.to_string())?.vice.model {
        cc_project::settings::Model::Pal => cc_vice::Model::Pal,
        cc_project::settings::Model::Ntsc => cc_vice::Model::Ntsc,
    };
    if let Some(mut v) = server.vice.take() {
        v.stop();
    }
    // Minimised, it is Claude's to look at: nobody should hear it either.
    let more: &[&str] = if show { &[] } else { &["-minimized", "-sounddev", "dummy"] };
    server.vice = Some(cc_vice::Vice::start(&program, Some(&file), model, &settings, more).map_err(|e| e.to_string())?);
    Ok(text(format!("{report}\nVICE runs it{}.", if show { "" } else { ", minimised and silent" })))
}

fn monitor(server: &Server) -> Result<cc_vice::monitor::Monitor, String> {
    let v = server.vice.as_ref().ok_or("no VICE runs: start one with project_run_vice")?;
    v.monitor().map_err(|e| e.to_string())
}

fn screenshot(server: &Server) -> Result<Content, String> {
    let mut m = monitor(server)?;
    let s = m.screen().map_err(|e| e.to_string());
    let _ = m.resume();
    let s = s?;
    let png = cc_formats::colours_png(s.width as u32, &s.dots, &cc_vic::COLODORE)?;
    Ok(vec![
        json!({ "type": "text", "text": format!("{} x {} dots, the border included; the screen begins at {}, {}.", s.width, s.height, s.inner.0, s.inner.1) }),
        image(&png),
    ])
}

fn read_memory(server: &Server, address: &str, length: u64) -> Result<Content, String> {
    let first = cc_learn::lesson::number(address).and_then(|n| u16::try_from(n).ok()).ok_or_else(|| format!("{address} is no address"))?;
    let length = length.clamp(1, 4096) as u32;
    let last = (first as u32 + length - 1).min(0xFFFF) as u16;
    let mut m = monitor(server)?;
    let bytes = m.read(cc_vice::monitor::bank::CPU, first, last).map_err(|e| e.to_string());
    let _ = m.resume();
    let bytes = bytes?;
    let mut out = String::new();
    for (i, row) in bytes.chunks(16).enumerate() {
        let at = first as usize + i * 16;
        let hex: Vec<String> = row.iter().map(|b| format!("{b:02X}")).collect();
        let _ = writeln!(out, "${at:04X}: {}", hex.join(" "));
    }
    Ok(text(out))
}

fn assets_list(dir: &Path) -> Result<Content, String> {
    let assets = dir.join("assets");
    let mut out = String::new();
    if !dir.is_dir() {
        return Err(format!("{} isn't a folder", dir.display()));
    }
    let mut files: Vec<PathBuf> = std::fs::read_dir(&assets).into_iter().flatten().flatten().map(|e| e.path()).collect();
    files.sort();
    for f in files {
        let name = f.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let text = std::fs::read_to_string(&f).unwrap_or_default();
        let module = name.split('.').next().unwrap_or("");
        let what = if name.ends_with(".sprites.ron") {
            cc_assets::sheet::Sheet::read(&text)
                .map(|s| format!("{} sprites", s.sprites.len()))
                .unwrap_or_else(|p| format!("can't be read: line {}: {}", p.line, p.text))
        } else if name.ends_with(".tiles.ron") {
            cc_assets::world::World::read(&text)
                .map(|w| format!("{} maps", w.maps.len()))
                .unwrap_or_else(|p| format!("can't be read: line {}: {}", p.line, p.text))
        } else if name.ends_with(".picture.ron") {
            cc_assets::picture::Picture::read(&text)
                .map(|p| format!("a picture in {:?}", p.mode))
                .unwrap_or_else(|p| format!("can't be read: line {}: {}", p.line, p.text))
        } else if name.ends_with(".song.ron") {
            cc_assets::song::Song::read(&text)
                .map(|s| {
                    let mut t = format!("a song: {} tunes", s.tunes.len());
                    if s.speed > 1 {
                        let _ = write!(t, ", the player {} times a frame", s.speed);
                    }
                    if let Some(a) = s.second_sid {
                        let _ = write!(t, ", 6 voices with a second SID at ${a:04X}");
                    }
                    t
                })
                .unwrap_or_else(|p| format!("can't be read: line {}: {}", p.line, p.text))
        } else {
            "a file the IDE doesn't generate code for".into()
        };
        let _ = writeln!(out, "assets/{name}: {what}; in the program: assets::{module}");
    }
    if out.is_empty() {
        out = "The project has no assets.".into();
    }
    Ok(text(out))
}

fn assets_export(_server: &Server, args: &Value) -> Result<Content, String> {
    let dir = PathBuf::from(string(args, "project")?);
    let file = string(args, "file")?;
    let to = PathBuf::from(string(args, "to")?);
    if to.exists() && !args.get("overwrite").and_then(Value::as_bool).unwrap_or(false) {
        return Err(format!("{} exists already: overwrite = true replaces it", to.display()));
    }
    let n = args.get("number").and_then(Value::as_u64).unwrap_or(0) as usize;
    let source = std::fs::read_to_string(dir.join(file)).map_err(|e| format!("{file}: {e}"))?;
    let problem = |p: cc_assets::Problem| format!("{file}: line {}: {}", p.line, p.text);
    let written: Vec<(PathBuf, Vec<u8>)> = if file.ends_with(".picture.ron") {
        let p = cc_assets::picture::Picture::read(&source).map_err(problem)?;
        let format: cc_formats::bitmap::Format =
            serde_json::from_value(json!(args.get("format").and_then(Value::as_str).unwrap_or("png"))).map_err(|e| format!("format: {e}"))?;
        cc_formats::bitmap::write(&p, format, cc_assets::picture::PaletteName::default().colors(), None)?
            .into_iter()
            .map(|(ending, bytes)| {
                let path = if ending.is_empty() {
                    to.clone()
                } else {
                    let stem = to.file_stem().unwrap_or_default().to_string_lossy();
                    to.with_file_name(format!("{stem}{ending}.{}", to.extension().unwrap_or_default().to_string_lossy()))
                };
                (path, bytes)
            })
            .collect()
    } else if file.ends_with(".sprites.ron") {
        let s = cc_assets::sheet::Sheet::read(&source).map_err(problem)?;
        vec![(to.clone(), cc_formats::export(&s, n, &to.to_string_lossy())?)]
    } else if file.ends_with(".song.ron") {
        let s = cc_assets::song::Song::read(&source).map_err(problem)?;
        let ext = to.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        vec![(to.clone(), if ext == "prg" { s.prg()? } else { s.psid()? })]
    } else if file.ends_with(".tiles.ron") {
        let w = cc_assets::world::World::read(&source).map_err(problem)?;
        let part: cc_formats::tiles::Part =
            serde_json::from_value(json!(args.get("format").and_then(Value::as_str).unwrap_or("map"))).map_err(|e| format!("format: {e}"))?;
        vec![(to.clone(), cc_formats::tiles::export(&w, part, n)?)]
    } else {
        return Err(format!("{file} isn't an asset the IDE knows"));
    };
    let mut out = String::new();
    for (path, bytes) in written {
        cc_project::write_safely(&path, &bytes).map_err(|e| format!("{}: {e}", path.display()))?;
        let _ = writeln!(out, "{}: {} bytes", path.display(), bytes.len());
    }
    Ok(text(out))
}
