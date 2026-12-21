//! The IDE's own settings: for this person on this PC, for all projects.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

const RECENT: usize = 12;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Config {
    /// The SDK's folder `c64-rs`. None: the one that came with the IDE, if there is one ([`Config::sdk_in_use`]).
    pub sdk: Option<PathBuf>,
    /// VICE, if not the newest one in the PATH.
    pub vice: Option<PathBuf>,
    /// Where new projects go.
    pub projects: Option<PathBuf>,
    /// The projects opened last, the newest first.
    pub recent: Vec<PathBuf>,
    /// The IDE opens the last project when it starts.
    pub open_last: bool,
    /// Tools > Options > Text Editor.
    pub editor: Editor,
    /// The courses, if not the IDE's own: for those who write lessons, the repository's.
    pub courses: Option<PathBuf>,
    /// "en" or "de"; none: Windows' language. It changes when the IDE starts next.
    pub language: Option<String>,
}

/// How the editor shows and indents text.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Editor {
    /// None: Cascadia Code, or what Windows has instead.
    pub font: Option<String>,
    pub font_size: u32,
    pub tab_size: u32,
    /// Spaces for Tab, not the character.
    pub insert_spaces: bool,
    /// A file that is indented otherwise keeps its way (Visual Studio's "adaptive formatting").
    pub adaptive: bool,
    pub word_wrap: bool,
    pub line_numbers: bool,
    pub whitespace: bool,
    /// A small picture of the whole file beside the scroll bar.
    pub map: bool,
    /// A line at this column; 0: none.
    pub guide: u32,
}

impl Default for Editor {
    fn default() -> Editor {
        Editor {
            font: None,
            font_size: 14,
            tab_size: 4,
            insert_spaces: true,
            adaptive: true,
            word_wrap: false,
            line_numbers: true,
            whitespace: false,
            map: false,
            guide: 100,
        }
    }
}

impl Config {
    /// The SDK that the IDE builds with: the one chosen in Setup, else the one that came with the IDE.
    pub fn sdk_in_use(&self) -> Option<PathBuf> {
        self.sdk.clone().or_else(cc_project::sdk::own)
    }

    pub fn remember(&mut self, project: &Path) {
        self.recent.retain(|p| p != project);
        self.recent.insert(0, project.to_path_buf());
        self.recent.truncate(RECENT);
    }
}

pub struct Store {
    pub dir: PathBuf,
    now: Mutex<Config>,
}

impl Store {
    /// Damaged settings are put aside, not deleted, and the IDE starts with the usual ones.
    pub fn open(dir: &Path) -> Store {
        let file = dir.join("settings.json");
        let now = match std::fs::read(&file) {
            Ok(b) => serde_json::from_slice(&b).unwrap_or_else(|_| {
                let _ = std::fs::rename(&file, dir.join("settings.damaged.json"));
                Config::default()
            }),
            Err(_) => Config::default(),
        };
        Store { dir: dir.to_path_buf(), now: Mutex::new(now) }
    }

    pub fn get(&self) -> Config {
        self.now.lock().unwrap().clone()
    }

    pub fn change(&self, f: impl FnOnce(&mut Config)) -> Result<(), String> {
        let mut c = self.now.lock().unwrap();
        f(&mut c);
        let b = serde_json::to_vec_pretty(&*c).map_err(|e| e.to_string())?;
        cc_project::write_safely(&self.dir.join("settings.json"), &b).map_err(|e| e.to_string())
    }
}

/// People choose the SDK's whole folder as well as `c64-rs` in it.
pub fn sdk_folder(chosen: &Path) -> PathBuf {
    let inner = chosen.join("c64-rs");
    if inner.join("c64/Cargo.toml").exists() { inner } else { chosen.to_path_buf() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_stay() {
        let d = tempfile::tempdir().unwrap();
        let s = Store::open(d.path());
        assert_eq!(s.get(), Config::default());
        s.change(|c| {
            for i in 0..20 {
                c.remember(Path::new(&format!("/p{}", i % 15)));
            }
        })
        .unwrap();
        let c = Store::open(d.path()).get();
        assert_eq!(c.recent.len(), RECENT);
        assert_eq!(c.recent[0], Path::new("/p4"));
    }

    #[test]
    fn older_settings_get_the_editors_usual_ones() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("settings.json"), r#"{ "fontSize": 18, "editor": { "tabSize": 2 } }"#).unwrap();
        let c = Store::open(d.path()).get();
        assert_eq!(c.editor, Editor { tab_size: 2, ..Editor::default() });
        assert!(!c.open_last);
    }

    #[test]
    fn damaged_settings_are_kept_aside() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("settings.json"), "{ \"sdk\":").unwrap();
        assert_eq!(Store::open(d.path()).get(), Config::default());
        assert!(d.path().join("settings.damaged.json").exists());
    }

    #[test]
    fn both_folders_of_the_sdk() {
        let d = tempfile::tempdir().unwrap();
        cc_project::write_safely(&d.path().join("c64-rs/c64/Cargo.toml"), b"").unwrap();
        let want = d.path().join("c64-rs");
        assert_eq!(sdk_folder(d.path()), want);
        assert_eq!(sdk_folder(&want), want);
    }
}
