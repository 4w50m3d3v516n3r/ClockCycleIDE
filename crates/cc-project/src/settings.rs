//! `project.toml`. Only what the IDE needs: what `cargo-c64` reads stays in `Cargo.toml`, so
//! that no setting exists twice.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::{Error, Result, io, write_safely};

pub const FILE: &str = "project.toml";
/// Raised when older versions of the IDE can't read the file any more.
pub const FORMAT: u32 = 1;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub format: u32,
    #[serde(default)]
    pub target: Target,
    #[serde(default)]
    pub vice: Vice,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Target {
    /// What a build makes. With a disk in it, Run starts the disk.
    pub output: Vec<Output>,
    /// `cargo c64 build --small`: without the texts of error messages, and repeated code only once.
    #[serde(default)]
    pub small: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Output {
    Prg,
    D64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Vice {
    #[serde(default)]
    pub model: Model,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Model {
    #[default]
    Pal,
    Ntsc,
}

impl Default for Target {
    fn default() -> Self {
        Target { output: vec![Output::Prg], small: false }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Settings { format: FORMAT, target: Target::default(), vice: Vice::default() }
    }
}

impl Settings {
    /// The settings of the project in `dir`. A project that the IDE didn't make has none yet:
    /// it gets the usual ones.
    pub fn load(dir: &Path) -> Result<Settings> {
        let path = dir.join(FILE);
        match std::fs::read_to_string(&path) {
            Ok(t) => Settings::parse(&t),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Settings::default()),
            Err(e) => Err(io(&path)(e)),
        }
    }

    pub fn parse(text: &str) -> Result<Settings> {
        // First only the number: a newer file may have settings we don't know.
        #[derive(Deserialize)]
        struct Format {
            format: Option<u32>,
        }
        let f: Format = toml::from_str(text).map_err(|e| Error::Settings(e.to_string()))?;
        match f.format {
            None => return Err(Error::Settings(cc_lang::t!("the line \"format = {FORMAT}\" is missing"))),
            Some(0) => return Err(Error::Settings("format = 0 doesn't exist".into())),
            Some(n) if n > FORMAT => {
                return Err(Error::Settings(cc_lang::t!("it was made by a newer version of the IDE (format {n}; this one knows up to {FORMAT})")));
            }
            Some(_) => {}
        }
        let s: Settings = toml::from_str(text).map_err(|e| Error::Settings(e.to_string()))?;
        if s.target.output.is_empty() {
            return Err(Error::Settings(cc_lang::t!("output is empty: it needs \"prg\", \"d64\" or both")));
        }
        Ok(s)
    }

    /// For a new project, with explanations. `small`: see [`Target::small`].
    pub fn create(dir: &Path, output: &[Output], small: bool) -> Result<()> {
        let output: Vec<&str> = output
            .iter()
            .map(|o| match o {
                Output::Prg => "\"prg\"",
                Output::D64 => "\"d64\"",
            })
            .collect();
        let text = format!(
            "# Settings for ClockCycleIDE. The disk's name and files are in Cargo.toml.\n\
             format = {FORMAT}\n\n\
             [target]\n\
             # \"prg\": a program. \"d64\": also a disk with it, which Run then starts.\n\
             output = [{}]\n\
             # true: a third smaller, but an error stops the program without saying why.\n\
             small = {small}\n\n\
             [vice]\n\
             # \"pal\" (Europe, 50 pictures per second) or \"ntsc\" (America, 60).\n\
             model = \"pal\"\n",
            output.join(", ")
        );
        write_safely(&dir.join(FILE), text.as_bytes())
    }

    pub fn wants_disk(&self) -> bool {
        self.target.output.contains(&Output::D64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_we_create_we_can_read() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(Settings::load(d.path()).unwrap(), Settings::default());
        Settings::create(d.path(), &[Output::Prg, Output::D64], false).unwrap();
        let s = Settings::load(d.path()).unwrap();
        assert!(s.wants_disk() && s.vice.model == Model::Pal && !s.target.small);
        // Older files have no line for it.
        let old = Settings::parse("format = 1\n[target]\noutput = [\"prg\"]\n").unwrap();
        assert!(!old.target.small);
        assert!(Settings::parse("format = 1\n[target]\noutput = [\"prg\"]\nsmall = true\n").unwrap().target.small);
    }

    #[test]
    fn round_trip() {
        let s = Settings { format: 1, target: Target { output: vec![Output::D64], small: false }, vice: Vice { model: Model::Ntsc } };
        assert_eq!(Settings::parse(&toml::to_string(&s).unwrap()).unwrap(), s);
        assert_eq!(Settings::parse("format = 1").unwrap(), Settings::default());
    }

    #[test]
    fn mistakes_are_named() {
        for (text, want) in [
            ("", "format = 1"),
            ("format = 2\nnew = 3", "newer version"),
            ("format = 1\n[vise]", "vise"),
            ("format = 1\n[vice]\nmodel = \"secam\"", "secam"),
            ("format = 1\n[target]\noutput = []", "empty"),
            ("format = ", "line 1"),
        ] {
            let e = Settings::parse(text).unwrap_err().to_string();
            assert!(e.contains(want), "{text:?}: {e}");
        }
    }
}
