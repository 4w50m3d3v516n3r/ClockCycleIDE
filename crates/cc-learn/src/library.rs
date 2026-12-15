//! All courses, read from a folder at run time: the IDE's own, or the repository's, where Claude's
//! proposals go too.
//!
//! ```text
//! courses/
//!   basics/
//!     course.toml          title, about, order, badge
//!     01-hello.md          a lesson (see lesson.rs)
//!     hello/               its exercise, named by the lesson's id:
//!       src/main.rs          the program the learner begins with
//!       check.toml           what it must do (see check.rs)
//!       solution/src/main.rs one that passes
//! ```

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::check::Check;
use crate::lesson::{self, Lesson};

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CourseFile {
    title: String,
    about: String,
    order: u32,
    /// What the learner earns when every lesson is done.
    badge: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Course {
    /// Its folder.
    pub id: String,
    pub title: String,
    pub about: String,
    pub order: u32,
    pub badge: String,
    pub lessons: Vec<Entry>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub lesson: Lesson,
    /// From the library's folder, with `/`.
    pub file: String,
}

#[derive(Clone, Debug, Default)]
pub struct Library {
    pub root: PathBuf,
    pub courses: Vec<Course>,
    /// Files that couldn't be read, and lessons that contradict each other: "basics/01-hello.md: ...".
    pub problems: Vec<String>,
}

/// An exercise's files: what the learner begins with, and what passes.
#[derive(Clone, Debug, Default)]
pub struct Files {
    /// Path in the project with `/`, bytes.
    pub start: Vec<(String, Vec<u8>)>,
    /// The start with the solution's files in place of theirs.
    pub solution: Vec<(String, Vec<u8>)>,
    pub check: Option<Check>,
}

/// The file in a project that says which lesson it belongs to.
pub const MARK: &str = "lesson.toml";

impl Library {
    pub fn open(root: &Path) -> Library {
        let mut lib = Library { root: root.to_path_buf(), ..Library::default() };
        let Ok(dirs) = std::fs::read_dir(root) else {
            lib.problems.push(format!("{}: there are no courses there", root.display()));
            return lib;
        };
        let mut dirs: Vec<PathBuf> = dirs.flatten().map(|d| d.path()).filter(|p| p.join("course.toml").is_file()).collect();
        dirs.sort();
        for dir in dirs {
            let id = dir.file_name().unwrap_or_default().to_string_lossy().into_owned();
            let settings = std::fs::read_to_string(dir.join("course.toml"))
                .map_err(|e| e.to_string())
                .and_then(|t| toml::from_str::<CourseFile>(&t).map_err(|e| e.to_string()));
            let settings = match settings {
                Ok(s) => s,
                Err(e) => {
                    lib.problems.push(format!("{id}/course.toml: {e}"));
                    continue;
                }
            };
            let mut files: Vec<PathBuf> =
                std::fs::read_dir(&dir).into_iter().flatten().flatten().map(|d| d.path()).filter(|p| p.extension().is_some_and(|e| e == "md")).collect();
            files.sort();
            let mut lessons = Vec::new();
            for f in files {
                let file = format!("{id}/{}", f.file_name().unwrap_or_default().to_string_lossy());
                match std::fs::read_to_string(&f).map_err(|e| e.to_string()).and_then(|t| lesson::parse(&t)) {
                    Ok(lesson) => lessons.push(Entry { lesson, file }),
                    Err(e) => lib.problems.push(format!("{file}: {e}")),
                }
            }
            lib.courses.push(Course { id, title: settings.title, about: settings.about, order: settings.order, badge: settings.badge, lessons });
        }
        lib.courses.sort_by_key(|c| c.order);
        lib.validate();
        lib
    }

    pub fn lessons(&self) -> impl Iterator<Item = (&Course, &Entry)> {
        self.courses.iter().flat_map(|c| c.lessons.iter().map(move |l| (c, l)))
    }

    pub fn find(&self, id: &str) -> Option<(&Course, &Entry)> {
        self.lessons().find(|(_, l)| l.lesson.front.id == id)
    }

    /// The folder of a lesson's exercise.
    pub fn exercise_dir(&self, id: &str) -> Option<PathBuf> {
        let (c, _) = self.find(id)?;
        Some(self.root.join(&c.id).join(id))
    }

    pub fn files(&self, id: &str) -> Result<Files, String> {
        let dir = self.exercise_dir(id).ok_or_else(|| format!("there is no lesson \"{id}\""))?;
        files_in(&dir)
    }

    /// What doesn't fit together: ids twice, lessons required that don't exist, exercises without their
    /// files, code in the text that isn't in the lesson's programs.
    fn validate(&mut self) {
        let mut problems = Vec::new();
        let mut ids = HashSet::new();
        let all: HashSet<String> = self.lessons().map(|(_, l)| l.lesson.front.id.clone()).collect();
        for (_, e) in self.lessons() {
            let l = &e.lesson;
            let id = &l.front.id;
            if !ids.insert(id.clone()) {
                problems.push(format!("{}: the id \"{id}\" is there twice", e.file));
            }
            if !id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') || !id.starts_with(|c: char| c.is_ascii_lowercase()) {
                problems.push(format!("{}: an id is small letters, digits and -, as a project's name", e.file));
            }
            for r in &l.front.requires {
                if !all.contains(r) {
                    problems.push(format!("{}: it requires \"{r}\", which isn't a lesson", e.file));
                }
            }
            let mut programs: Vec<String> = l.programs().map(str::to_string).collect();
            if l.exercise().is_some() {
                match self.files(id) {
                    Ok(f) => {
                        if f.check.is_none() {
                            problems.push(format!("{}: its exercise has no check.toml", e.file));
                        }
                        if !f.start.iter().any(|(p, _)| p == "src/main.rs") {
                            problems.push(format!("{}: its exercise has no src/main.rs", e.file));
                        }
                        for (p, b) in f.start.iter().chain(&f.solution) {
                            if p.ends_with(".rs") {
                                programs.push(String::from_utf8_lossy(b).into_owned());
                            }
                        }
                    }
                    Err(x) => problems.push(format!("{}: {x}", e.file)),
                }
            }
            let code = |line: &str| line.split("//").next().unwrap_or("").trim().to_string();
            let lines: HashSet<String> = programs.iter().flat_map(|p| p.lines().map(code)).collect();
            for s in l.snippets() {
                let c = code(s);
                if !c.is_empty() && !c.contains("...") && !lines.contains(&c) {
                    problems.push(format!("{}: this line isn't in the lesson's programs: {c}", e.file));
                }
            }
        }
        self.problems.extend(problems);
    }
}

/// An exercise's folder: the start, the solution over it, the check.
pub fn files_in(dir: &Path) -> Result<Files, String> {
    if !dir.is_dir() {
        return Err(format!("its exercise needs the folder {}", dir.display()));
    }
    let mut start = BTreeMap::new();
    let mut solution = BTreeMap::new();
    let mut check = None;
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for f in std::fs::read_dir(&d).map_err(|e| format!("{}: {e}", d.display()))?.flatten() {
            let p = f.path();
            if p.is_dir() {
                stack.push(p);
                continue;
            }
            let rel = p.strip_prefix(dir).unwrap_or(&p).to_string_lossy().replace('\\', "/");
            let bytes = std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?;
            if rel == "check.toml" {
                let text = String::from_utf8_lossy(&bytes);
                check = Some(Check::parse(&text).map_err(|e| format!("{rel}: {e}"))?);
            } else if let Some(s) = rel.strip_prefix("solution/") {
                solution.insert(s.to_string(), bytes);
            } else {
                start.insert(rel, bytes);
            }
        }
    }
    if solution.is_empty() {
        return Err(format!("{}: the exercise has no solution/", dir.display()));
    }
    let mut both = start.clone();
    both.extend(solution);
    Ok(Files { start: start.into_iter().collect(), solution: both.into_iter().collect(), check })
}

/// Makes the exercise's project: the SDK's template "hello", then the exercise's files, and the mark that
/// says which lesson it is.
pub fn make_project(host: &cc_build::Host, parent: &Path, id: &str, files: &[(String, Vec<u8>)], job: &cc_build::Job) -> Result<PathBuf, String> {
    let dir = host.create(parent, id, "hello", job).map_err(|e| e.to_string())?;
    put_files(&dir, id, files)?;
    Ok(dir)
}

/// Puts the exercise's files into a project that the template has just made.
pub fn put_files(dir: &Path, id: &str, files: &[(String, Vec<u8>)]) -> Result<(), String> {
    let io = |p: &Path, e: std::io::Error| format!("{}: {e}", p.display());
    for (path, bytes) in files {
        let to = dir.join(path);
        if let Some(d) = to.parent() {
            std::fs::create_dir_all(d).map_err(|e| io(d, e))?;
        }
        std::fs::write(&to, bytes).map_err(|e| io(&to, e))?;
    }
    let mark = dir.join(MARK);
    std::fs::write(&mark, format!("# This project is the exercise of a lesson: Build > Check Exercise checks it.\nlesson = {id:?}\n"))
        .map_err(|e| io(&mark, e))?;
    // An exercise may bring its own, for example with `small = true`.
    if !files.iter().any(|(p, _)| p == cc_project::settings::FILE) {
        cc_project::settings::Settings::create(dir, &[cc_project::settings::Output::Prg], false).map_err(|e| e.to_string())?;
    }
    // `mod assets;` needs the file before the first build, for rust-analyzer.
    let _ = cc_assets::generate::update(dir);
    Ok(())
}

/// The lesson of a project, if it is an exercise.
pub fn lesson_of(project: &Path) -> Option<String> {
    #[derive(Deserialize)]
    struct Mark {
        lesson: String,
    }
    let text = std::fs::read_to_string(project.join(MARK)).ok()?;
    toml::from_str::<Mark>(&text).ok().map(|m| m.lesson)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(root: &Path, path: &str, text: &str) {
        let p = root.join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    const LESSON: &str = "+++\nid = \"red\"\ntitle = \"Red\"\nsdk = \"0.1\"\nminutes = 5\n+++\n\nText.\n\n## Do it\n\n```exercise\nhints = []\n```\n\n```rust\n    vic::BORDER.write(Color::Red);\n```\n";

    fn library() -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        write(r, "basics/course.toml", "title = \"Basics\"\nabout = \"x\"\norder = 1\nbadge = \"Starter\"\n");
        write(r, "basics/01-red.md", LESSON);
        write(r, "basics/red/src/main.rs", "fn start() {\n}\n");
        write(r, "basics/red/solution/src/main.rs", "fn start() {\n    vic::BORDER.write(Color::Red); // red\n}\n");
        write(r, "basics/red/check.toml", "frames = 50\n[[expect]]\nwhat = \"the border\"\nat = \"$d020\"\nmask = 15\nequals = 2\n");
        d
    }

    #[test]
    fn a_course_with_an_exercise() {
        let d = library();
        let lib = Library::open(d.path());
        assert_eq!(lib.problems, Vec::<String>::new());
        assert_eq!(lib.courses.len(), 1);
        let (c, e) = lib.find("red").unwrap();
        assert_eq!((c.id.as_str(), e.file.as_str()), ("basics", "basics/01-red.md"));
        let f = lib.files("red").unwrap();
        assert_eq!(f.start.iter().map(|(p, _)| p.as_str()).collect::<Vec<_>>(), ["src/main.rs"]);
        assert!(String::from_utf8_lossy(&f.solution[0].1).contains("Red"));
        assert_eq!(f.check.unwrap().frames, 50);
    }

    #[test]
    fn what_doesnt_fit_is_named() {
        let d = library();
        write(d.path(), "basics/02-again.md", &LESSON.replace("Color::Red", "Color::Blue").replace("\"0.1\"\n", "\"0.1\"\nrequires = [\"nothing\"]\n"));
        write(d.path(), "basics/03-broken.md", "no settings");
        let lib = Library::open(d.path());
        let all = lib.problems.join("\n");
        assert!(all.contains("basics/03-broken.md: a lesson begins"), "{all}");
        assert!(all.contains("basics/02-again.md: the id \"red\" is there twice"), "{all}");
        assert!(all.contains("requires \"nothing\""), "{all}");
        assert!(all.contains("isn't in the lesson's programs: vic::BORDER.write(Color::Blue);"), "{all}");
    }

    #[test]
    fn a_project_knows_its_lesson() {
        let d = library();
        let lib = Library::open(d.path());
        let p = tempfile::tempdir().unwrap();
        std::fs::write(p.path().join("Cargo.toml"), "[package]\nname = \"red\"\n").unwrap();
        put_files(p.path(), "red", &lib.files("red").unwrap().start).unwrap();
        assert_eq!(lesson_of(p.path()).as_deref(), Some("red"));
        assert!(p.path().join("src/main.rs").is_file());
        assert!(p.path().join("project.toml").is_file());
    }
}
