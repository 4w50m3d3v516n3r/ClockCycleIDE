//! What the tool host (`cc-toolhost`, a Linux program) tells the IDE: one JSON object per line
//! on its standard output. The IDE starts it anew for every job; a job is cancelled by closing
//! its standard input.
//!
//! All paths here are the tool host's: Linux paths, also for files on a Windows drive
//! (`/mnt/c/...`).

use serde::{Deserialize, Serialize};

/// Raised with every change that an older program wouldn't understand.
pub const VERSION: u32 = 4;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "camelCase")]
pub enum Event {
    /// A line for the output panel. With `\r` at its beginning: progress, the next line takes its
    /// place.
    Log { text: String },
    /// Something the compiler found.
    Diagnostic(Diagnostic),
    /// The last message of a job that worked.
    Done { result: Outcome },
    /// The last message of a job that didn't: a sentence for the person at the keyboard.
    Failed { message: String },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Outcome {
    Check(Check),
    Installed,
    Created {
        dir: String,
    },
    Built(Box<Built>),
    /// What a build made is gone: the project's own compiled code and its `build` folder; the SDK's stays.
    Cleaned,
    /// The SDK's reference is built: the page of its crate `c64`, as the tool host names it.
    Documented {
        page: String,
    },
    /// VICE is downloaded and unpacked: its folder, as the tool host names it.
    Vice {
        dir: String,
    },
}

/// What the IDE needs to know before it can build something.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Check {
    pub version: u32,
    /// The compiler for the C64 is installed.
    pub compiler: bool,
    /// What builds the build scripts for the PC is there: on Windows Microsoft's C++ build tools with the Windows SDK,
    /// on Linux a C compiler (`cc`). Every program of the SDK has one.
    pub build_tools: bool,
    /// Why the SDK can't be used, if it can't.
    pub sdk_problem: Option<String>,
    pub templates: Vec<Template>,
    /// For the language server: the settings file that the SDK itself is built with.
    pub cargo_config: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Template {
    pub name: String,
    pub about: String,
    /// What it looks like on the C64, as PNG file in base 64. Empty: no picture.
    pub picture: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Level {
    Error,
    Warning,
    Note,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Diagnostic {
    pub level: Level,
    pub message: String,
    /// The compiler's number for it, such as `E0425`.
    pub code: Option<String>,
    /// As the compiler shows it in a terminal, with the source lines.
    pub rendered: String,
    pub place: Option<Place>,
}

/// Lines and columns begin with 1; the end is behind the last character.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Place {
    pub file: String,
    pub line: u32,
    pub column: u32,
    pub end_line: u32,
    pub end_column: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Built {
    pub name: String,
    /// In the project's `build` folder.
    pub prg: String,
    pub d64: Option<String>,
    /// The disks for drives 9 to 11 that the project's `Cargo.toml` asks for, beside drive 8's. Tool hosts before them
    /// made only drive 8's.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub drives: Vec<DriveDisk>,
    /// The linker's file with symbols and debug information.
    pub elf: String,
    pub memory: Memory,
    pub milliseconds: u64,
}

/// A disk for a drive other than 8.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DriveDisk {
    /// 9 to 11.
    pub drive: u8,
    /// In the project's `build` folder.
    pub d64: String,
}

/// Where the compiler's stack begins without `stack_top`: tool hosts from before it know only this one.
fn stack_top() -> u32 {
    0xD000
}

/// Where the program is in the C64's memory. Ends are the address behind the last byte.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Memory {
    pub start: u32,
    /// End of what is loaded.
    pub file_end: u32,
    /// End of the variables behind it.
    pub end: u32,
    /// The program must end here.
    pub limit: u32,
    /// Where the stack begins: $D000, or what `c64::main!(start, stack_top = ..)` chose.
    #[serde(default = "stack_top")]
    pub stack_top: u32,
    /// Bytes from $E000 on.
    pub high: u32,
    pub zero_page: u32,
    pub zero_page_size: u32,
    /// Bytes per crate, largest first.
    pub parts: Vec<Part>,
    /// Functions and tables, largest first.
    pub symbols: Vec<Symbol>,
    /// What is too big, if something is.
    pub problem: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Part {
    pub name: String,
    pub size: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Symbol {
    pub name: String,
    pub address: u32,
    pub size: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_survive_the_way_through_json() {
        for e in [
            Event::Log { text: "a \"quoted\"\nline".into() },
            Event::Failed { message: "no".into() },
            Event::Done { result: Outcome::Created { dir: "/mnt/c/x".into() } },
            Event::Diagnostic(Diagnostic {
                level: Level::Warning,
                message: "unused".into(),
                code: None,
                rendered: String::new(),
                place: Some(Place { file: "/a/b.rs".into(), line: 1, column: 2, end_line: 1, end_column: 3 }),
            }),
        ] {
            let line = serde_json::to_string(&e).unwrap();
            assert!(!line.contains('\n'), "{line}");
            assert_eq!(serde_json::from_str::<Event>(&line).unwrap(), e);
        }
    }
}
