//! Do the lessons still fit the SDK? Each exercise is built twice, as the learner begins it (its check must
//! fail, or there is nothing to do) and with its solution (its check must pass); each program in a lesson is
//! built. With the problems the library has on its own, that is everything a lesson can get wrong.

use std::path::{Path, PathBuf};

use cc_build::{Host, Job};

use crate::library::{self, Library};

/// What a step found, for the person or for Claude.
pub type Report = Vec<String>;

/// Builds a project and gives its program, or what the compiler said.
pub fn build(host: &Host, project: &Path, job: &Job) -> Result<PathBuf, String> {
    let said = std::sync::Mutex::new(Vec::new());
    let built = host.build(project, false, job, &|e| {
        if let cc_proto::Event::Diagnostic(d) = e
            && d.level == cc_proto::Level::Error
        {
            let place = d.place.as_ref().map(|p| format!("{}:{}: ", p.file, p.line)).unwrap_or_default();
            said.lock().unwrap().push(format!("{place}{}", d.message));
        }
    });
    match built {
        Ok(b) => Ok(host.to_local(&b.prg)),
        Err(e) => {
            let said = said.into_inner().unwrap();
            Err(if said.is_empty() { e.to_string() } else { said.join("\n") })
        }
    }
}

/// Checks the lessons with these ids, or all. `on` hears each line as it comes.
pub fn check(lib: &Library, only: &[String], host: &Host, vice: &Path, job: &Job, on: &dyn Fn(&str)) -> Report {
    let mut problems: Report = lib.problems.clone();
    for p in &problems {
        on(p);
    }
    let temp = match tempfile::tempdir() {
        Ok(t) => t,
        Err(e) => return vec![format!("no folder for the projects: {e}")],
    };
    let mut say = |line: String, problem: bool| {
        on(&line);
        if problem {
            problems.push(line);
        }
    };
    for (_, e) in lib.lessons() {
        let id = &e.lesson.front.id;
        if !only.is_empty() && !only.contains(id) {
            continue;
        }
        if job.is_cancelled() {
            say("stopped".into(), true);
            break;
        }
        for (n, code) in e.lesson.programs().enumerate() {
            let name = format!("{id}-program-{}", n + 1);
            let made = host.create(temp.path(), &name, "hello", job).map_err(|x| x.to_string()).and_then(|dir| {
                library::put_files(&dir, id, &[("src/main.rs".into(), code.as_bytes().to_vec())])?;
                build(host, &dir, job)
            });
            match made {
                Ok(_) => say(format!("{}: program {} builds", e.file, n + 1), false),
                Err(x) => say(format!("{}: program {} doesn't build:\n{x}", e.file, n + 1), true),
            }
        }
        if e.lesson.exercise().is_none() {
            continue;
        }
        let files = match lib.files(id) {
            Ok(f) => f,
            Err(x) => {
                say(format!("{}: {x}", e.file), true);
                continue;
            }
        };
        let Some(check) = &files.check else { continue };
        let dir = match library::make_project(host, temp.path(), id, &files.start, job) {
            Ok(d) => d,
            Err(x) => {
                say(format!("{}: no project for the exercise: {x}", e.file), true);
                continue;
            }
        };
        let vice_dir = temp.path().join(format!("{id}-vice"));
        let _ = std::fs::create_dir_all(&vice_dir);
        // As the learner begins: it builds, and there is something left to do.
        match build(host, &dir, job).and_then(|prg| crate::run_check(vice, &prg, check, &vice_dir, crate::Language::En).map_err(|x| x.to_string())) {
            Ok(o) if o.iter().all(|o| o.ok) => say(format!("{}: the exercise's start passes its check already", e.file), true),
            Ok(_) => say(format!("{}: the exercise's start builds and fails its check", e.file), false),
            Err(x) => say(format!("{}: the exercise's start: {x}", e.file), true),
        }
        // With the solution, it passes.
        let solved = library::put_files(&dir, id, &files.solution).and_then(|()| build(host, &dir, job));
        match solved.and_then(|prg| crate::run_check(vice, &prg, check, &vice_dir, crate::Language::En).map_err(|x| x.to_string())) {
            Ok(o) if o.iter().all(|o| o.ok) => say(format!("{}: the solution passes", e.file), false),
            Ok(o) => {
                let wrong: Vec<&str> = o.iter().filter(|o| !o.ok).map(|o| o.message.as_str()).collect();
                say(format!("{}: the solution fails its check: {}", e.file, wrong.join(" ")), true);
            }
            Err(x) => say(format!("{}: the solution: {x}", e.file), true),
        }
    }
    problems
}
