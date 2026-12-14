//! Unsaved work, kept beside the project while somebody types. Saving a file removes its
//! entry; what is still there when a project is opened was lost in a crash.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::{Result, fingerprint, io, write_safely};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unsaved {
    /// From the project's folder, with `/`.
    pub path: String,
    pub text: String,
    /// [`fingerprint`] of the file that was being changed.
    pub base: String,
}

fn folder(root: &Path) -> PathBuf {
    root.join(".clockcycle/recovery")
}

fn file(root: &Path, path: &str) -> PathBuf {
    folder(root).join(format!("{}.json", fingerprint(path.as_bytes())))
}

pub fn keep(root: &Path, u: &Unsaved) -> Result<()> {
    write_safely(&file(root, &u.path), &serde_json::to_vec(u).expect("plain data"))
}

pub fn forget(root: &Path, path: &str) -> Result<()> {
    let f = file(root, path);
    match std::fs::remove_file(&f) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(io(&f)(e)),
        _ => Ok(()),
    }
}

/// What was lost. Entries that are the same as the file are dropped on the way, damaged ones
/// are left alone.
pub fn lost(root: &Path) -> Result<Vec<Unsaved>> {
    let Ok(dir) = std::fs::read_dir(folder(root)) else { return Ok(Vec::new()) };
    let mut v = Vec::new();
    for e in dir.flatten() {
        let Some(u) = std::fs::read(e.path()).ok().and_then(|b| serde_json::from_slice::<Unsaved>(&b).ok()) else { continue };
        let same = crate::files::inside(root, &u.path).is_ok_and(|p| std::fs::read(p).is_ok_and(|b| b == u.text.as_bytes()));
        if same {
            forget(root, &u.path)?;
        } else {
            v.push(u);
        }
    }
    v.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsaved_work_comes_back() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        assert!(lost(r).unwrap().is_empty());
        write_safely(&r.join("src/main.rs"), b"old").unwrap();
        let mut u = Unsaved { path: "src/main.rs".into(), text: "new".into(), base: fingerprint(b"old") };
        keep(r, &u).unwrap();
        u.text = "newer".into();
        keep(r, &u).unwrap();
        assert_eq!(lost(r).unwrap(), [u.clone()]);
        forget(r, "src/main.rs").unwrap();
        forget(r, "src/main.rs").unwrap();
        assert!(lost(r).unwrap().is_empty());
        // Saved, but the IDE ended before it could forget.
        keep(r, &u).unwrap();
        write_safely(&r.join("src/main.rs"), b"newer").unwrap();
        assert!(lost(r).unwrap().is_empty());
        assert_eq!(std::fs::read_dir(folder(r)).unwrap().count(), 0);
    }

    #[test]
    fn damaged_entries_do_no_harm() {
        let d = tempfile::tempdir().unwrap();
        write_safely(&folder(d.path()).join("x.json"), b"{ \"path\"").unwrap();
        assert!(lost(d.path()).unwrap().is_empty());
        assert!(folder(d.path()).join("x.json").exists());
    }
}
