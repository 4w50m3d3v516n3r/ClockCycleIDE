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

/// Runs a built program in VICE and checks it. `dir`: for VICE's files.
pub fn run_check(vice: &std::path::Path, program: &std::path::Path, check: &check::Check, dir: &std::path::Path) -> Result<Vec<check::Outcome>> {
    let mut m = machine::Machine::start(vice, program, None, &check.keys, dir)?;
    let outcomes = check.run(&mut m);
    m.stop();
    outcomes
}
