//! Help > Courses: the lessons, the learner's progress, the exercises and their checks, and the changes
//! that Claude proposes through the MCP server.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use cc_build::Job;
use cc_learn::lesson::{Ask, Kind};
use cc_learn::library::{self, Library};
use cc_learn::progress::{Badge, CourseState, Done, Place, Progress};
use cc_learn::proposal::{self, Proposal};
use serde::Serialize;
use tauri::{AppHandle, Manager};

use crate::commands::{R, S, host, project, text};
use crate::help::fragment;

#[derive(Default)]
pub struct Learning {
    progress: Mutex<Option<Progress>>,
}

/// Where the courses are: the folder chosen in Tools > Options, else the IDE's own.
pub fn courses_dir(app: &AppHandle, s: &crate::State) -> PathBuf {
    if let Some(d) = s.config.get().courses {
        return d;
    }
    let own = app.path().resource_dir().map(|r| r.join("courses")).unwrap_or_default();
    if own.join("basics/course.toml").exists() {
        return own;
    }
    // While the IDE is being developed.
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../courses")
}

fn progress_file(s: &crate::State) -> PathBuf {
    s.config.dir.join("progress.json")
}

/// Changes the progress and keeps it.
fn with_progress<T>(s: &crate::State, f: impl FnOnce(&mut Progress) -> T) -> R<T> {
    let mut p = s.learning.progress.lock().unwrap();
    let p = p.get_or_insert_with(|| std::fs::read(progress_file(s)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default());
    let out = f(p);
    let bytes = serde_json::to_vec_pretty(p).map_err(text)?;
    cc_project::write_safely(&progress_file(s), &bytes).map_err(text)?;
    Ok(out)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CourseShown {
    id: String,
    title: String,
    about: String,
    badge: String,
    lessons: Vec<LessonEntry>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LessonEntry {
    id: String,
    title: String,
    minutes: u32,
    done: bool,
    exercise: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryShown {
    folder: PathBuf,
    courses: Vec<CourseShown>,
    states: Vec<CourseState>,
    badges: Vec<Badge>,
    /// Where "Continue" goes.
    next: Option<Place>,
    problems: Vec<String>,
    proposals: Vec<Proposal>,
}

#[tauri::command(async)]
pub fn learn_library(app: AppHandle, s: S) -> R<LibraryShown> {
    let folder = courses_dir(&app, &s);
    let lib = Library::open_in(&folder, *s.ui_language.lock().unwrap());
    let (states, badges, next, done) = with_progress(&s, |p| {
        let done: Vec<String> = lib.lessons().filter(|(_, l)| p.is_done(&lib, &l.lesson.front.id)).map(|(_, l)| l.lesson.front.id.clone()).collect();
        (p.courses(&lib), p.badges(&lib), p.next(&lib), done)
    })?;
    let courses = lib
        .courses
        .iter()
        .map(|c| CourseShown {
            id: c.id.clone(),
            title: c.title.clone(),
            about: c.about.clone(),
            badge: c.badge.clone(),
            lessons: c
                .lessons
                .iter()
                .map(|l| LessonEntry {
                    id: l.lesson.front.id.clone(),
                    title: l.lesson.front.title.clone(),
                    minutes: l.lesson.front.minutes,
                    done: done.contains(&l.lesson.front.id),
                    exercise: l.lesson.exercise().is_some(),
                })
                .collect(),
        })
        .collect();
    Ok(LibraryShown { proposals: proposal::list(&folder), folder, courses, states, badges, next, problems: lib.problems })
}

/// A step as the window shows it: the text as HTML; the quiz without its answer.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StepShown {
    title: String,
    html: String,
    kind: &'static str,
    ask: Option<Ask>,
    question: Option<String>,
    choices: Vec<String>,
    code: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LessonShown {
    id: String,
    title: String,
    course: String,
    course_title: String,
    minutes: u32,
    requires: Vec<String>,
    steps: Vec<StepShown>,
    done: Done,
    /// The hints the learner may read now.
    hints: Vec<String>,
    /// All of them.
    hint_count: usize,
    previous: Option<String>,
    next: Option<String>,
}

fn library(app: &AppHandle, s: &crate::State) -> Library {
    Library::open_in(&courses_dir(app, s), *s.ui_language.lock().unwrap())
}

fn shown(lib: &Library, id: &str, p: &Progress) -> R<LessonShown> {
    let (c, e) = lib.find(id).ok_or_else(|| cc_lang::t!("there is no lesson \"{id}\""))?;
    let l = &e.lesson;
    let steps = l
        .steps
        .iter()
        .map(|st| {
            let (kind, ask, question, choices, code) = match &st.kind {
                Kind::Text => ("text", None, None, Vec::new(), None),
                Kind::Program { code } => ("program", None, None, Vec::new(), Some(code.clone())),
                Kind::Quiz(q) => ("quiz", Some(q.ask), Some(q.question.clone()), q.choices.clone(), (!q.code.is_empty()).then(|| q.code.clone())),
                Kind::Exercise(_) => ("exercise", None, None, Vec::new(), None),
            };
            StepShown { title: st.title.clone(), html: fragment(&st.text), kind, ask, question, choices, code }
        })
        .collect();
    let all_hints = l.exercise().map(|(_, x)| x.hints.clone()).unwrap_or_default();
    let open = p.hints(id, all_hints.len());
    let order: Vec<&str> = lib.lessons().map(|(_, l)| l.lesson.front.id.as_str()).collect();
    let at = order.iter().position(|x| *x == id).unwrap_or(0);
    Ok(LessonShown {
        id: id.to_string(),
        title: l.front.title.clone(),
        course: c.id.clone(),
        course_title: c.title.clone(),
        minutes: l.front.minutes,
        requires: l.front.requires.clone(),
        steps,
        done: p.lessons.get(id).cloned().unwrap_or_default(),
        hints: all_hints[..open].to_vec(),
        hint_count: all_hints.len(),
        previous: at.checked_sub(1).map(|i| order[i].to_string()),
        next: order.get(at + 1).map(|x| x.to_string()),
    })
}

#[tauri::command(async)]
pub fn learn_lesson(app: AppHandle, s: S, id: String) -> R<LessonShown> {
    let lib = library(&app, &s);
    let p = with_progress(&s, |p| p.clone())?;
    shown(&lib, &id, &p)
}

/// The learner is at this step: it counts as read, and "Continue" comes back here.
#[tauri::command(async)]
pub fn learn_see(s: S, id: String, step: usize) -> R<()> {
    with_progress(&s, |p| p.see(&id, step))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Answered {
    right: bool,
    why: String,
}

#[tauri::command(async)]
pub fn learn_answer(app: AppHandle, s: S, id: String, step: usize, given: String) -> R<Answered> {
    let lib = library(&app, &s);
    let (_, e) = lib.find(&id).ok_or_else(|| cc_lang::t!("there is no lesson \"{id}\""))?;
    let Some(Kind::Quiz(q)) = e.lesson.steps.get(step).map(|st| &st.kind) else { return Err(cc_lang::t!("step {step} of \"{id}\" is no quiz")) };
    let right = q.is_right(&given);
    with_progress(&s, |p| p.answer(&id, step, right))?;
    Ok(Answered { right, why: q.why.clone() })
}

/// Where new projects go: the folder of the last one, else Documents\ClockCycleIDE.
fn projects_dir(app: &AppHandle, s: &crate::State) -> R<PathBuf> {
    match s.config.get().projects {
        Some(p) => Ok(p),
        None => Ok(app.path().document_dir().map_err(text)?.join("ClockCycleIDE")),
    }
}

/// The exercise's project: the one made before, or a new one.
#[tauri::command(async)]
pub fn learn_exercise(app: AppHandle, s: S, id: String) -> R<PathBuf> {
    let parent = projects_dir(&app, &s)?;
    for n in 1.. {
        let name = if n == 1 { id.clone() } else { format!("{id}-{n}") };
        let dir = parent.join(&name);
        if library::lesson_of(&dir).as_deref() == Some(id.as_str()) {
            return Ok(dir);
        }
        if dir.exists() {
            continue;
        }
        let lib = library(&app, &s);
        let files = lib.files(&id)?;
        std::fs::create_dir_all(&parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        let host = host(&app, &s)?;
        let dir = host.create(&parent, &name, "hello", &Job::default()).map_err(text)?;
        library::put_files(&dir, &id, &files.start)?;
        return Ok(dir);
    }
    unreachable!("there is always a free name")
}

/// A program of a lesson as a project of its own, to run and change.
#[tauri::command(async)]
pub fn learn_program(app: AppHandle, s: S, id: String, step: usize) -> R<PathBuf> {
    let lib = library(&app, &s);
    let (_, e) = lib.find(&id).ok_or_else(|| cc_lang::t!("there is no lesson \"{id}\""))?;
    let Some(Kind::Program { code }) = e.lesson.steps.get(step).map(|st| &st.kind) else { return Err(cc_lang::t!("step {step} of \"{id}\" has no program")) };
    let parent = projects_dir(&app, &s)?;
    std::fs::create_dir_all(&parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    let name =
        (1..).map(|n| if n == 1 { format!("{id}-program") } else { format!("{id}-program-{n}") }).find(|n| !parent.join(n).exists()).expect("a free name");
    let host = host(&app, &s)?;
    let dir = host.create(&parent, &name, "hello", &Job::default()).map_err(text)?;
    std::fs::write(dir.join("src/main.rs"), code).map_err(text)?;
    Ok(dir)
}

/// The lesson of the open project, if it is an exercise.
#[tauri::command(async)]
pub fn learn_project_lesson(s: S) -> Option<String> {
    library::lesson_of(&project(&s).ok()?)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Checked {
    lesson: String,
    passed: bool,
    outcomes: Vec<cc_learn::check::Outcome>,
    /// The hints the learner may read now; a failed check opens one more.
    hints: Vec<String>,
    /// Badges that this check earned.
    badges: Vec<String>,
}

/// Build > Check Exercise, after the build: the program runs in a VICE nobody sees, and its memory is compared
/// with what the lesson asks.
#[tauri::command(async)]
pub fn learn_check(app: AppHandle, s: S, built: cc_proto::Built) -> R<Checked> {
    let dir = project(&s)?;
    let id = library::lesson_of(&dir).ok_or_else(|| cc_lang::t!("this project isn't the exercise of a lesson"))?;
    let lib = library(&app, &s);
    let files = lib.files(&id)?;
    let check = files.check.ok_or_else(|| cc_lang::t!("the exercise has no check"))?;
    let vice = cc_learn::machine::vice_program(s.config.get().vice.as_deref()).map_err(text)?;
    let host = host(&app, &s)?;
    let temp = tempfile::tempdir().map_err(text)?;
    let outcomes = cc_learn::run_check(&vice, &host.to_local(&built.prg), &check, temp.path(), lib.language).map_err(text)?;
    let passed = outcomes.iter().all(|o| o.ok);
    let all_hints = lib.find(&id).and_then(|(_, e)| e.lesson.exercise().map(|(_, x)| x.hints.clone())).unwrap_or_default();
    let (hints, badges) = with_progress(&s, |p| {
        let before: Vec<String> = p.badges(&lib).into_iter().filter(|b| b.earned).map(|b| b.name).collect();
        p.checked(&id, passed);
        let earned = p.badges(&lib).into_iter().filter(|b| b.earned && !before.contains(&b.name)).map(|b| b.name).collect();
        (all_hints[..p.hints(&id, all_hints.len())].to_vec(), earned)
    })?;
    Ok(Checked { lesson: id, passed, outcomes, hints, badges })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProposedFile {
    path: String,
    now: String,
    proposed: String,
}

#[tauri::command(async)]
pub fn learn_proposal(app: AppHandle, s: S, id: String) -> R<Vec<ProposedFile>> {
    let root = courses_dir(&app, &s);
    let p = proposal::list(&root).into_iter().find(|p| p.id == id).ok_or_else(|| cc_lang::t!("there is no proposal {id}"))?;
    p.files
        .iter()
        .map(|f| {
            let (now, proposed) = proposal::texts(&root, &id, &f.path)?;
            Ok(ProposedFile { path: f.path.clone(), now, proposed })
        })
        .collect()
}

#[tauri::command(async)]
pub fn learn_decide(app: AppHandle, s: S, id: String, accept: bool) -> R<()> {
    let root = courses_dir(&app, &s);
    if accept { proposal::accept(&root, &id) } else { proposal::reject(&root, &id) }
}
