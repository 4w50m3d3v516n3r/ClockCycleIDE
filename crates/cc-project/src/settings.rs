//! `project.toml`. Only what the IDE needs: what `cargo-c64` reads stays in `Cargo.toml`, so
//! that no setting exists twice.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::{Error, Result, io, write_safely};

pub const FILE: &str = "project.toml";
/// Raised when older versions of the IDE can't read the file any more. A file is `format = 2` only when it has an
/// expansion: older IDEs read the others.
pub const FORMAT: u32 = 2;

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

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Vice {
    #[serde(default)]
    pub model: Model,
    /// A RAM expansion in the cartridge port, which the SDK's `expansion::find` finds.
    #[serde(default)]
    pub expansion: Expansion,
    /// Its size in KB.
    #[serde(default = "usual_size")]
    pub expansion_size: u32,
}

impl Default for Vice {
    fn default() -> Self {
        Vice { model: Model::default(), expansion: Expansion::None, expansion_size: usual_size() }
    }
}

/// 512 KB: the SDK's tests take this size when they name none.
fn usual_size() -> u32 {
    512
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Expansion {
    #[default]
    None,
    /// Commodore's RAM Expansion Unit, 128 KB to 16 MB: its own chip copies between it and the C64.
    Reu,
    /// A GeoRAM, 64 KB to 4 MB: a page of 256 bytes of it at a time is seen at $DE00.
    Georam,
}

impl Expansion {
    /// Its name in `project.toml` and in VICE's options: `reu`, `georam`, or `None`.
    pub fn name(self) -> Option<&'static str> {
        match self {
            Expansion::None => None,
            Expansion::Reu => Some("reu"),
            Expansion::Georam => Some("georam"),
        }
    }

    /// The sizes in KB that VICE has for it.
    pub fn sizes(self) -> &'static [u32] {
        match self {
            Expansion::None => &[],
            Expansion::Reu => &[128, 256, 512, 1024, 2048, 4096, 8192, 16384],
            Expansion::Georam => &[64, 128, 256, 512, 1024, 2048, 4096],
        }
    }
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
        // Without an expansion an older IDE reads it.
        Settings { format: 1, target: Target::default(), vice: Vice::default() }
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
        let sizes = s.vice.expansion.sizes();
        if !sizes.is_empty() && !sizes.contains(&s.vice.expansion_size) {
            let list = sizes.iter().map(u32::to_string).collect::<Vec<_>>().join(", ");
            return Err(Error::Settings(cc_lang::t!("expansion-size = {}: this expansion has {list} KB", s.vice.expansion_size)));
        }
        Ok(s)
    }

    /// For a new project, with explanations. `small`: see [`Target::small`]. `expansion`: see [`Vice::expansion`], with
    /// the usual size.
    pub fn create(dir: &Path, output: &[Output], small: bool, expansion: Expansion) -> Result<()> {
        let output: Vec<&str> = output
            .iter()
            .map(|o| match o {
                Output::Prg => "\"prg\"",
                Output::D64 => "\"d64\"",
            })
            .collect();
        // An older IDE can read the file without one.
        let (format, expansion) = match expansion.name() {
            None => (1, "# expansion = \"reu\"\n# expansion-size = 512\n".to_string()),
            Some(name) => (FORMAT, format!("expansion = \"{name}\"\nexpansion-size = {}\n", usual_size())),
        };
        let text = format!(
            "# Settings for ClockCycleIDE. The disk's name and files are in Cargo.toml.\n\
             format = {format}\n\n\
             [target]\n\
             # \"prg\": a program. \"d64\": also a disk with it, which Run then starts.\n\
             output = [{}]\n\
             # true: a third smaller, but an error stops the program without saying why.\n\
             small = {small}\n\n\
             [vice]\n\
             # \"pal\" (Europe, 50 pictures per second) or \"ntsc\" (America, 60).\n\
             model = \"pal\"\n\
             # A RAM expansion in the cartridge port, for the SDK's expansion::find(): \"reu\" (128 to 16384 KB)\n\
             # or \"georam\" (64 to 4096 KB), and its size in KB. Without these lines: none.\n\
             {expansion}",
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
        Settings::create(d.path(), &[Output::Prg, Output::D64], false, Expansion::None).unwrap();
        let s = Settings::load(d.path()).unwrap();
        assert!(s.wants_disk() && s.vice.model == Model::Pal && !s.target.small && s.vice.expansion == Expansion::None);
        // Older IDEs read it: they know only format 1.
        assert!(std::fs::read_to_string(d.path().join(FILE)).unwrap().contains("format = 1\n"));
        Settings::create(d.path(), &[Output::Prg], false, Expansion::Georam).unwrap();
        let s = Settings::load(d.path()).unwrap();
        assert_eq!((s.vice.expansion, s.vice.expansion_size), (Expansion::Georam, 512));
        assert!(std::fs::read_to_string(d.path().join(FILE)).unwrap().contains("format = 2\n"));
        // Older files have no line for it.
        let old = Settings::parse("format = 1\n[target]\noutput = [\"prg\"]\n").unwrap();
        assert!(!old.target.small);
        assert!(Settings::parse("format = 1\n[target]\noutput = [\"prg\"]\nsmall = true\n").unwrap().target.small);
    }

    #[test]
    fn round_trip() {
        let s = Settings {
            format: 2,
            target: Target { output: vec![Output::D64], small: false },
            vice: Vice { model: Model::Ntsc, expansion: Expansion::Reu, expansion_size: 16384 },
        };
        assert_eq!(Settings::parse(&toml::to_string(&s).unwrap()).unwrap(), s);
        assert_eq!(Settings::parse("format = 1").unwrap(), Settings::default());
    }

    #[test]
    fn mistakes_are_named() {
        for (text, want) in [
            ("", "format = 2"),
            ("format = 1\n[vise]", "vise"),
            ("format = 1\n[vice]\nmodel = \"secam\"", "secam"),
            ("format = 1\n[target]\noutput = []", "empty"),
            ("format = 2\n[vice]\nexpansion = \"reu\"\nexpansion-size = 64", "128, 256"),
            ("format = 2\n[vice]\nexpansion = \"ram\"", "ram"),
            ("format = 3", "newer version"),
            ("format = ", "line 1"),
        ] {
            let e = Settings::parse(text).unwrap_err().to_string();
            assert!(e.contains(want), "{text:?}: {e}");
        }
    }
}
