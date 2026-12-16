//! What the learner has done: steps read, quizzes answered, checks that failed and passed; where to go
//! on; and the badges that come of it. The IDE keeps it in `progress.json` beside its settings.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::lesson::Kind;
use crate::library::Library;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Progress {
    pub lessons: BTreeMap<String, Done>,
    /// The lesson and step the learner was at last.
    pub last: Option<Place>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Place {
    pub lesson: String,
    pub step: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Done {
    /// The steps read, by number.
    pub seen: BTreeSet<usize>,
    /// Quizzes by step: how often answered, and whether right in the end.
    pub quizzes: BTreeMap<usize, Answers>,
    /// Checks of the exercise that failed: each one opens the next hint.
    pub failed: u32,
    pub passed: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Answers {
    pub tries: u32,
    pub right: bool,
}

/// A badge, earned or still to earn.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Badge {
    pub name: String,
    /// What earns it.
    pub why: String,
    pub earned: bool,
}

/// How far a course is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CourseState {
    pub id: String,
    pub done: usize,
    pub lessons: usize,
}

impl Progress {
    fn of(&mut self, lesson: &str) -> &mut Done {
        self.lessons.entry(lesson.to_string()).or_default()
    }

    pub fn see(&mut self, lesson: &str, step: usize) {
        self.of(lesson).seen.insert(step);
        self.last = Some(Place { lesson: lesson.to_string(), step });
    }

    pub fn answer(&mut self, lesson: &str, step: usize, right: bool) {
        let a = self.of(lesson).quizzes.entry(step).or_default();
        a.tries += 1;
        a.right |= right;
    }

    pub fn checked(&mut self, lesson: &str, passed: bool) {
        let d = self.of(lesson);
        if passed {
            d.passed = true;
        } else {
            d.failed += 1;
        }
    }

    /// How many of the exercise's hints the learner may read.
    pub fn hints(&self, lesson: &str, all: usize) -> usize {
        self.lessons.get(lesson).map_or(0, |d| if d.passed { all } else { (d.failed as usize).min(all) })
    }

    /// Every step read, every quiz right, and the exercise passed.
    pub fn is_done(&self, lib: &Library, lesson: &str) -> bool {
        let (Some(d), Some((_, e))) = (self.lessons.get(lesson), lib.find(lesson)) else { return false };
        e.lesson.steps.iter().enumerate().all(|(i, s)| {
            d.seen.contains(&i)
                && match s.kind {
                    Kind::Quiz(_) => d.quizzes.get(&i).is_some_and(|a| a.right),
                    Kind::Exercise(_) => d.passed,
                    _ => true,
                }
        })
    }

    pub fn courses(&self, lib: &Library) -> Vec<CourseState> {
        lib.courses
            .iter()
            .map(|c| CourseState {
                id: c.id.clone(),
                done: c.lessons.iter().filter(|l| self.is_done(lib, &l.lesson.front.id)).count(),
                lessons: c.lessons.len(),
            })
            .collect()
    }

    /// Where "Continue" goes: the last place, or the first lesson that isn't done.
    pub fn next(&self, lib: &Library) -> Option<Place> {
        if let Some(p) = &self.last
            && lib.find(&p.lesson).is_some()
            && !self.is_done(lib, &p.lesson)
        {
            return Some(p.clone());
        }
        lib.lessons().find(|(_, l)| !self.is_done(lib, &l.lesson.front.id)).map(|(_, l)| Place { lesson: l.lesson.front.id.clone(), step: 0 })
    }

    pub fn badges(&self, lib: &Library) -> Vec<Badge> {
        let l = lib.language;
        let mut v = vec![
            Badge {
                name: l.pick("First Check", "Erster Check").into(),
                why: l.pick("An exercise passed its check", "Eine Übung hat ihren Check bestanden").into(),
                earned: self.lessons.values().any(|d| d.passed),
            },
            Badge {
                name: l.pick("Sharp Eye", "Scharfes Auge").into(),
                why: l.pick("Ten quizzes right at the first try", "Zehn Quizfragen beim ersten Versuch richtig").into(),
                earned: self.lessons.values().flat_map(|d| d.quizzes.values()).filter(|a| a.right && a.tries == 1).count() >= 10,
            },
        ];
        for c in &lib.courses {
            let all = !c.lessons.is_empty() && c.lessons.iter().all(|l| self.is_done(lib, &l.lesson.front.id));
            let why = l.pick(format!("Every lesson of \"{}\"", c.title), format!("Alle Lektionen von „{}“", c.title));
            v.push(Badge { name: c.badge.clone(), why, earned: all });
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lib() -> (tempfile::TempDir, Library) {
        let d = tempfile::tempdir().unwrap();
        let w = |p: &str, t: &str| {
            let p = d.path().join(p);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, t).unwrap();
        };
        w("a/course.toml", "title = \"A\"\nabout = \"\"\norder = 1\nbadge = \"Alpha\"\n");
        w(
            "a/01-one.md",
            "+++\nid = \"one\"\ntitle = \"One\"\nsdk = \"0.1\"\nminutes = 1\n+++\n\nRead.\n\n## Quiz\n\n```quiz\nask = \"choice\"\nquestion = \"?\"\nchoices = [\"a\", \"b\"]\nanswer = 0\nwhy = \"a\"\n```\n",
        );
        w("a/02-two.md", "+++\nid = \"two\"\ntitle = \"Two\"\nsdk = \"0.1\"\nminutes = 1\n+++\n\nRead more.\n");
        let lib = Library::open(d.path());
        assert!(lib.problems.is_empty(), "{:?}", lib.problems);
        (d, lib)
    }

    #[test]
    fn lessons_get_done_and_badges_earned() {
        let (_d, lib) = lib();
        let mut p = Progress::default();
        assert_eq!(p.next(&lib), Some(Place { lesson: "one".into(), step: 0 }));
        p.see("one", 0);
        p.see("one", 1);
        p.answer("one", 1, false);
        assert!(!p.is_done(&lib, "one"));
        p.answer("one", 1, true);
        assert!(p.is_done(&lib, "one"));
        assert_eq!(p.lessons["one"].quizzes[&1], Answers { tries: 2, right: true });
        // The last place is done: on to the next lesson.
        assert_eq!(p.next(&lib), Some(Place { lesson: "two".into(), step: 0 }));
        p.see("two", 0);
        assert_eq!(p.courses(&lib), [CourseState { id: "a".into(), done: 2, lessons: 2 }]);
        let b = p.badges(&lib);
        assert!(b.iter().any(|b| b.name == "Alpha" && b.earned));
        assert!(b.iter().any(|b| b.name == "First Check" && !b.earned));
        assert_eq!(p.next(&lib), None);
    }

    #[test]
    fn hints_open_with_failed_checks() {
        let mut p = Progress::default();
        assert_eq!(p.hints("x", 3), 0);
        p.checked("x", false);
        p.checked("x", false);
        assert_eq!(p.hints("x", 3), 2);
        p.checked("x", false);
        p.checked("x", false);
        assert_eq!(p.hints("x", 3), 3);
        p.checked("x", true);
        assert!(p.lessons["x"].passed);
    }

    #[test]
    fn old_files_still_read() {
        let p: Progress = serde_json::from_str("{\"lessons\": {\"x\": {\"passed\": true}}}").unwrap();
        assert!(p.lessons["x"].passed && p.last.is_none());
    }
}
