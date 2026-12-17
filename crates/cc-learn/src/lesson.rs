//! A lesson: a Markdown file with TOML between `+++` lines at the top, then its steps. Each `## ` heading
//! begins a step; the text before the first one is the lesson's beginning.
//!
//! A step's kind comes from a block in it:
//! - ```` ```quiz ```` (TOML): a question with choices, a value to predict, or a line with a bug;
//! - ```` ```exercise ```` (TOML): the task's hints; the program and its check are in the folder named
//!   like the lesson's id;
//! - ```` ```rust program ````: a whole `src/main.rs`, which the learner can run;
//! - none of these: text to read.
//!
//! Other ```` ```rust ```` blocks show parts of a program: each line must be in one of the lesson's own
//! programs, which CI builds, so a lesson can't show code that doesn't compile.

use serde::{Deserialize, Serialize};

/// What the lines between the `+++` say.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Front {
    /// Unique in all courses; also the folder of the exercise and the name of its project.
    pub id: String,
    pub title: String,
    /// The SDK's versions the lesson is written for, as Cargo writes them: "0.1" is 0.1.0 up to 0.2.
    pub sdk: String,
    /// Lessons to do first, by id.
    #[serde(default)]
    pub requires: Vec<String>,
    /// About how long it takes.
    pub minutes: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Lesson {
    #[serde(flatten)]
    pub front: Front,
    pub steps: Vec<Step>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Step {
    pub title: String,
    /// Markdown, without the block that made the step's kind.
    pub text: String,
    pub kind: Kind,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Kind {
    Text,
    /// A whole program to run.
    Program {
        code: String,
    },
    Quiz(Quiz),
    Exercise(Exercise),
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Quiz {
    pub ask: Ask,
    pub question: String,
    /// For `choice`.
    #[serde(default)]
    pub choices: Vec<String>,
    /// For `value` and `line`: the code it is about.
    #[serde(default)]
    pub code: String,
    /// The choice (from 0), the value, or the line (from 1).
    pub answer: i64,
    /// Shown after an answer, right or wrong.
    pub why: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Ask {
    /// One of the choices is right.
    Choice,
    /// A number: what a register or a byte holds afterwards.
    Value,
    /// A line of `code` has the bug.
    Line,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Exercise {
    /// Shown one after the other, when the learner asks or a check fails.
    #[serde(default)]
    pub hints: Vec<String>,
}

impl Quiz {
    /// Is `given` right? A value may be written as 37, $25 or 0x25.
    pub fn is_right(&self, given: &str) -> bool {
        match self.ask {
            Ask::Choice | Ask::Line => given.trim().parse::<i64>() == Ok(self.answer),
            Ask::Value => number(given) == Some(self.answer),
        }
    }
}

/// 37, $25, 0x25 or %100101.
pub fn number(s: &str) -> Option<i64> {
    let s = s.trim();
    if let Some(h) = s.strip_prefix('$').or_else(|| s.strip_prefix("0x")).or_else(|| s.strip_prefix("0X")) {
        return i64::from_str_radix(h, 16).ok();
    }
    if let Some(b) = s.strip_prefix('%') {
        return i64::from_str_radix(b, 2).ok();
    }
    s.parse().ok()
}

/// Reads a lesson. The error says what is wrong and where.
pub fn parse(text: &str) -> Result<Lesson, String> {
    let text = text.replace("\r\n", "\n");
    let rest = text.strip_prefix("+++\n").ok_or_else(|| cc_lang::t!("a lesson begins with a line +++, then its settings, then +++ again"))?;
    let end = rest.find("\n+++\n").ok_or_else(|| cc_lang::t!("the settings at the top end with a line +++"))?;
    let front: Front = toml::from_str(&rest[..end]).map_err(|e| cc_lang::t!("the settings at the top: {e}"))?;
    let body = &rest[end + 5..];
    let mut steps = Vec::new();
    let (mut title, mut lines): (String, Vec<&str>) = (front.title.clone(), Vec::new());
    // The text before the first heading may be empty.
    let mut beginning = true;
    let mut fenced = false;
    for line in body.lines() {
        if line.starts_with("```") {
            fenced = !fenced;
        }
        if !fenced && let Some(h) = line.strip_prefix("## ") {
            push_step(&mut steps, title, &lines, beginning)?;
            beginning = false;
            title = h.trim().to_string();
            lines.clear();
            continue;
        }
        lines.push(line);
    }
    if fenced {
        return Err(cc_lang::t!("a block ``` isn't closed"));
    }
    push_step(&mut steps, title, &lines, beginning)?;
    if steps.is_empty() {
        return Err(cc_lang::t!("the lesson has no steps"));
    }
    Ok(Lesson { front, steps })
}

fn push_step(steps: &mut Vec<Step>, title: String, lines: &[&str], beginning: bool) -> Result<(), String> {
    if lines.iter().all(|l| l.trim().is_empty()) {
        return if beginning { Ok(()) } else { Err(cc_lang::t!("the step \"{title}\" is empty")) };
    }
    let mut kind = Kind::Text;
    let mut kept = Vec::new();
    let mut block: Option<(String, Vec<&str>)> = None;
    for line in lines {
        if let Some((info, inner)) = &mut block {
            if *line == "```" {
                let code = inner.join("\n");
                let found = match info.as_str() {
                    "quiz" => Some(Kind::Quiz(toml::from_str(&code).map_err(|e| cc_lang::t!("the quiz in \"{title}\": {e}"))?)),
                    "exercise" => Some(Kind::Exercise(toml::from_str(&code).map_err(|e| cc_lang::t!("the exercise in \"{title}\": {e}"))?)),
                    "rust program" => Some(Kind::Program { code: code + "\n" }),
                    _ => None,
                };
                match found {
                    Some(k) if kind != Kind::Text => return Err(cc_lang::t!("the step \"{title}\" has two blocks that give it a kind ({k:?})")),
                    Some(k) => {
                        // A program stays in the text, to read; quizzes and exercises are shown by the window.
                        if info == "rust program" {
                            kept.push("```rust");
                            kept.extend(inner.iter());
                            kept.push("```");
                        }
                        kind = k;
                    }
                    None => {
                        kept.push(if info.is_empty() { "```" } else { line_for(info) });
                        kept.extend(inner.iter());
                        kept.push("```");
                    }
                }
                block = None;
            } else {
                inner.push(line);
            }
        } else if let Some(info) = line.strip_prefix("```") {
            block = Some((info.trim().to_string(), Vec::new()));
        } else {
            kept.push(line);
        }
    }
    if let Kind::Quiz(q) = &kind {
        check_quiz(q).map_err(|e| cc_lang::t!("the quiz in \"{title}\": {e}"))?;
    }
    let text = kept.join("\n").trim().to_string();
    steps.push(Step { title, text, kind });
    Ok(())
}

/// The opening line of a block that stays as it was.
fn line_for(info: &str) -> &'static str {
    match info {
        "rust" => "```rust",
        "asm" | "s" => "```asm",
        "toml" => "```toml",
        "text" => "```text",
        _ => "```",
    }
}

fn check_quiz(q: &Quiz) -> Result<(), String> {
    match q.ask {
        Ask::Choice => {
            if q.choices.len() < 2 {
                return Err(cc_lang::t!("a choice needs two choices at least"));
            }
            if q.answer < 0 || q.answer as usize >= q.choices.len() {
                return Err(cc_lang::t!("the answer {} isn't one of the {} choices (they count from 0)", q.answer, q.choices.len()));
            }
        }
        Ask::Line => {
            let lines = q.code.lines().count() as i64;
            if q.answer < 1 || q.answer > lines {
                return Err(cc_lang::t!("the answer {} isn't one of the {lines} lines of the code (they count from 1)", q.answer));
            }
        }
        Ask::Value => {
            if q.code.trim().is_empty() {
                return Err(cc_lang::t!("a value is predicted for some code: code = \"\"\"...\"\"\""));
            }
        }
    }
    if q.why.trim().is_empty() {
        return Err(cc_lang::t!("why = \"...\" explains the answer"));
    }
    Ok(())
}

impl Lesson {
    /// The rust blocks that show parts of a program.
    pub fn snippets(&self) -> Vec<&str> {
        let mut found = Vec::new();
        for s in &self.steps {
            let mut inside = false;
            for line in s.text.lines() {
                if line.starts_with("```") {
                    inside = line == "```rust" && !matches!(s.kind, Kind::Program { .. });
                    continue;
                }
                if inside {
                    found.push(line);
                }
            }
        }
        found
    }

    pub fn exercise(&self) -> Option<(usize, &Exercise)> {
        self.steps.iter().enumerate().find_map(|(i, s)| if let Kind::Exercise(e) = &s.kind { Some((i, e)) } else { None })
    }

    pub fn programs(&self) -> impl Iterator<Item = &str> {
        self.steps.iter().filter_map(|s| if let Kind::Program { code } = &s.kind { Some(code.as_str()) } else { None })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LESSON: &str = "+++
id = \"hello\"
title = \"Hello\"
sdk = \"0.1\"
minutes = 10
+++

The beginning.

## A program

```rust program
fn start() {}
```

## What is red?

Think.

```quiz
ask = \"choice\"
question = \"Which number is red?\"
choices = [\"0\", \"2\"]
answer = 1
why = \"2 is red.\"
```

## Do it

```exercise
hints = [\"Look at the border.\"]
```

```rust
vic::BORDER.write(Color::Red);
```
";

    #[test]
    fn steps_and_their_kinds() {
        let l = parse(LESSON).unwrap();
        assert_eq!(l.front.id, "hello");
        let titles: Vec<&str> = l.steps.iter().map(|s| s.title.as_str()).collect();
        assert_eq!(titles, ["Hello", "A program", "What is red?", "Do it"]);
        assert_eq!(l.steps[0].kind, Kind::Text);
        assert_eq!(l.steps[1].kind, Kind::Program { code: "fn start() {}\n".into() });
        assert_eq!(l.steps[1].text, "```rust\nfn start() {}\n```");
        let Kind::Quiz(q) = &l.steps[2].kind else { panic!() };
        assert!(q.is_right("1") && !q.is_right("0"));
        assert_eq!(l.steps[2].text, "Think.");
        assert_eq!(l.exercise().unwrap().1.hints, ["Look at the border."]);
        assert_eq!(l.snippets(), ["vic::BORDER.write(Color::Red);"]);
    }

    #[test]
    fn mistakes_are_named() {
        assert!(parse("no settings").unwrap_err().contains("+++"));
        let wrong = LESSON.replace("answer = 1", "answer = 2");
        assert!(parse(&wrong).unwrap_err().contains("isn't one of the 2 choices"), "{}", parse(&wrong).unwrap_err());
        let open = LESSON.replace("```\n\n## Do it", "\n\n## Do it");
        assert!(parse(&open).is_err());
        let two = LESSON.replace("Think.", "```exercise\n```");
        assert!(parse(&two).unwrap_err().contains("two blocks"));
    }

    #[test]
    fn numbers_as_the_c64_writes_them() {
        assert_eq!(number("37"), Some(37));
        assert_eq!(number("$25"), Some(37));
        assert_eq!(number(" 0x25 "), Some(37));
        assert_eq!(number("%100101"), Some(37));
        assert_eq!(number("x"), None);
        let q = Quiz { ask: Ask::Value, question: String::new(), choices: vec![], code: "lda #5".into(), answer: 5, why: "x".into() };
        assert!(q.is_right("$05") && q.is_right("5") && !q.is_right("6"));
    }
}
