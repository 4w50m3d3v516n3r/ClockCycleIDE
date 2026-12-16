//! The learning module: courses of lessons, each a Markdown file with steps (text, programs to run,
//! quizzes, exercises), and the checker, which builds an exercise and runs it in VICE to see whether
//! it does what the lesson asks.

pub mod check;
pub mod drift;
pub mod lesson;
pub mod library;
pub mod machine;
pub mod progress;
pub mod proposal;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Vice(String),
    #[error(transparent)]
    Monitor(#[from] cc_vice::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

/// The language a learner reads. English is the original: every lesson has it. A translation is a file beside it
/// (`01-hello.de.md`), and the texts of `course.toml` and `check.toml` have a table for it (`[de]`, `[expect.de]`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    En,
    De,
}

impl Language {
    /// The translations there are.
    pub const TRANSLATIONS: [Language; 1] = [Language::De];

    /// From a code as "de", "de-DE" or "en-US"; what isn't known is English.
    pub fn from_code(code: &str) -> Language {
        if code.get(..2).is_some_and(|c| c.eq_ignore_ascii_case("de")) { Language::De } else { Language::En }
    }

    pub fn code(self) -> &'static str {
        match self {
            Language::En => "en",
            Language::De => "de",
        }
    }

    /// One of two texts.
    pub(crate) fn pick<T>(self, en: T, de: T) -> T {
        match self {
            Language::En => en,
            Language::De => de,
        }
    }
}

/// Runs a built program in VICE and checks it. `dir`: for VICE's files.
pub fn run_check(
    vice: &std::path::Path,
    program: &std::path::Path,
    check: &check::Check,
    dir: &std::path::Path,
    language: Language,
) -> Result<Vec<check::Outcome>> {
    let mut m = machine::Machine::start(vice, program, None, &check.keys, dir)?;
    let outcomes = check.run(&mut m, language);
    m.stop();
    outcomes
}
