//! A project on disk: `project.toml` with the IDE's settings, the files, the SDK it builds with, and the journal that
//! brings unsaved work back after a crash.

pub mod files;
pub mod find;
pub mod recovery;
pub mod sdk;
pub mod settings;

use std::path::{Path, PathBuf};

pub use settings::Settings;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{path}: {source}")]
    Io { path: PathBuf, source: std::io::Error },
    #[error("project.toml: {0}")]
    Settings(String),
    #[error("{0}")]
    Other(String),
}

pub type Result<T> = std::result::Result<T, Error>;

pub(crate) fn io(path: &Path) -> impl FnOnce(std::io::Error) -> Error {
    let path = path.to_path_buf();
    |source| Error::Io { path, source }
}

/// Writes a file so that a crash or a power cut leaves either the old or the new contents,
/// never half of it.
pub fn write_safely(path: &Path, data: &[u8]) -> Result<()> {
    use std::io::Write;
    let dir = path.parent().ok_or_else(|| Error::Other(cc_lang::t!("{} is no file", path.display())))?;
    std::fs::create_dir_all(dir).map_err(io(dir))?;
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let temp = dir.join(format!(".{name}.{}.tmp", std::process::id()));
    let done = std::fs::File::create(&temp).and_then(|mut f| f.write_all(data).and_then(|()| f.sync_all())).and_then(|()| std::fs::rename(&temp, path));
    if done.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    done.map_err(io(path))
}

/// A number for a file's contents, to notice changes by other programs. Not for security.
pub fn fingerprint(data: &[u8]) -> String {
    let h = data.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ *b as u64).wrapping_mul(0x0100_0000_01b3));
    format!("{h:016x}-{}", data.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writing_replaces_and_leaves_nothing_behind() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("sub/a.txt");
        write_safely(&f, b"one").unwrap();
        write_safely(&f, b"two").unwrap();
        assert_eq!(std::fs::read(&f).unwrap(), b"two");
        assert_eq!(std::fs::read_dir(f.parent().unwrap()).unwrap().count(), 1);
    }

    #[test]
    fn fingerprints_differ() {
        assert_eq!(fingerprint(b"a"), fingerprint(b"a"));
        assert_ne!(fingerprint(b"a"), fingerprint(b"b"));
        assert_ne!(fingerprint(b""), fingerprint(b"\0"));
    }
}
