//! The project's files as the IDE shows them.

use std::path::{Component, Path, PathBuf};

use serde::Serialize;

use crate::{Error, Result, io};

/// Made by tools, not by the person.
const HIDDEN: [&str; 4] = [".git", ".clockcycle", "target", "node_modules"];
/// What a build makes: the program and its disk. Shown, but as made by the IDE.
pub const OUTPUT: &str = "build";
/// Enough for every sensible project; a wrong folder (`C:\`) must not freeze the IDE.
const MOST: usize = 5000;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Entry {
    pub name: String,
    /// From the project's folder, with `/`.
    pub path: String,
    /// Milliseconds since 1970, to notice changes by other programs. 0 for folders.
    pub modified: u64,
    /// None: a file.
    pub children: Option<Vec<Entry>>,
    /// In [`OUTPUT`]: made by a build, gone after Build > Clean.
    pub output: bool,
}

/// Folders first, then by name. Links are left out: they can lead anywhere, also in circles.
pub fn tree(root: &Path) -> Result<Vec<Entry>> {
    let mut left = MOST;
    list(root, "", &mut left)
}

fn list(dir: &Path, prefix: &str, left: &mut usize) -> Result<Vec<Entry>> {
    let mut v = Vec::new();
    for e in std::fs::read_dir(dir).map_err(io(dir))? {
        let e = e.map_err(io(dir))?;
        let name = e.file_name().to_string_lossy().into_owned();
        let Ok(kind) = e.file_type() else { continue };
        if kind.is_symlink() || (prefix.is_empty() && HIDDEN.contains(&name.as_str())) || (name.starts_with('.') && name.ends_with(".tmp")) {
            continue;
        }
        if *left == 0 {
            return Err(Error::Other(cc_lang::t!("{} has more than {MOST} files: is it really a project?", dir.display())));
        }
        *left -= 1;
        let path = format!("{prefix}{name}");
        let output = path == OUTPUT || path.starts_with(&format!("{OUTPUT}/"));
        // A folder we may not read is shown empty.
        let children = kind.is_dir().then(|| match list(&e.path(), &format!("{path}/"), left) {
            Err(Error::Io { .. }) => Ok(Vec::new()),
            r => r,
        });
        let modified = if kind.is_dir() {
            0
        } else {
            e.metadata().ok().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_millis() as u64)
        };
        v.push(Entry { name, path, modified, children: children.transpose()?, output });
    }
    v.sort_by_cached_key(|e| (e.children.is_none(), e.name.to_lowercase(), e.name.clone()));
    Ok(v)
}

/// A path from the IDE's window, made into a real one. Never outside of the project.
pub fn inside(root: &Path, path: &str) -> Result<PathBuf> {
    let p = Path::new(path);
    if path.is_empty() || !p.components().all(|c| matches!(c, Component::Normal(_))) {
        return Err(Error::Other(cc_lang::t!("\"{path}\" is no file of this project")));
    }
    Ok(root.join(p))
}

/// What is wrong with a name for a new file, for Windows as well as for Linux.
pub fn check_name(name: &str) -> Result<()> {
    let bad = |t: &str| Err(Error::Other(t.into()));
    if name.is_empty() || name.trim() != name || name.ends_with('.') {
        return bad(&cc_lang::t!("a name can't be empty, and can't begin or end with a space or end with a dot"));
    }
    if let Some(c) = name.chars().find(|c| c.is_control() || "<>:\"/\\|?*".contains(*c)) {
        return bad(&cc_lang::t!("a name can't have the character {c:?}"));
    }
    let stem = name.split('.').next().unwrap_or("").to_uppercase();
    let device = ["CON", "PRN", "AUX", "NUL"].contains(&stem.as_str())
        || (stem.len() == 4 && (stem.starts_with("COM") || stem.starts_with("LPT")) && stem.ends_with(|c: char| c.is_ascii_digit()));
    if device {
        return bad(&cc_lang::t!("Windows keeps the name {stem} for itself"));
    }
    Ok(())
}

pub fn create(root: &Path, path: &str, folder: bool) -> Result<()> {
    let p = inside(root, path)?;
    check_name(&p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())?;
    if p.exists() {
        return Err(Error::Other(cc_lang::t!("{path} exists already")));
    }
    if folder {
        return std::fs::create_dir_all(&p).map_err(io(&p));
    }
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(io(d))?;
    }
    std::fs::File::create_new(&p).map(|_| ()).map_err(io(&p))
}

pub fn rename(root: &Path, from: &str, to: &str) -> Result<()> {
    let (a, b) = (inside(root, from)?, inside(root, to)?);
    check_name(&b.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())?;
    // Windows sees no difference between a.rs and A.rs: that is a rename of the same file.
    if b.exists() && from.to_lowercase() != to.to_lowercase() {
        return Err(Error::Other(cc_lang::t!("{to} exists already")));
    }
    std::fs::rename(&a, &b).map_err(io(&a))
}

/// Into the recycle bin.
pub fn delete(root: &Path, path: &str) -> Result<()> {
    let p = inside(root, path)?;
    trash::delete(&p).map_err(|e| Error::Other(cc_lang::t!("cannot delete {path}: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tree_shows_what_the_person_made() {
        let d = tempfile::tempdir().unwrap();
        for f in ["src/main.rs", "src/b/x.rs", "Cargo.toml", "assets/a.png", "target/x/y", ".git/HEAD", "build/a.prg", "src/build/keep.rs"] {
            crate::write_safely(&d.path().join(f), b"").unwrap();
        }
        let t = tree(d.path()).unwrap();
        assert_eq!(t.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), ["assets", "build", "src", "Cargo.toml"]);
        // The build's program is there, as made by the IDE; a folder of the same name elsewhere is the person's.
        assert!(t[1].output && t[1].children.as_ref().unwrap()[0].output);
        assert_eq!(t[1].children.as_ref().unwrap()[0].path, "build/a.prg");
        let src = t[2].children.as_ref().unwrap();
        assert_eq!(src.iter().map(|e| e.path.as_str()).collect::<Vec<_>>(), ["src/b", "src/build", "src/main.rs"]);
        assert!(!t[0].output && !src[1].output);
    }

    #[test]
    fn nothing_outside_of_the_project() {
        let r = Path::new("/p");
        assert_eq!(inside(r, "src/main.rs").unwrap(), Path::new("/p/src/main.rs"));
        for bad in ["", "../x", "src/../../x", "/etc/passwd", "./x"] {
            assert!(inside(r, bad).is_err(), "{bad}");
        }
        #[cfg(windows)]
        assert!(inside(r, "C:\\x").is_err() && inside(r, "C:x").is_err());
    }

    #[test]
    fn names_that_work_everywhere() {
        for ok in ["a.rs", "Level 1.png", "compass", "über.txt"] {
            check_name(ok).unwrap();
        }
        for bad in ["", " a", "a ", "a.", "a:b", "a/b", "nul", "com1.txt", "a\n"] {
            assert!(check_name(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn create_and_rename_never_overwrite() {
        let d = tempfile::tempdir().unwrap();
        create(d.path(), "src/a.rs", false).unwrap();
        create(d.path(), "src/b.rs", false).unwrap();
        assert!(create(d.path(), "src/a.rs", false).is_err());
        assert!(rename(d.path(), "src/a.rs", "src/b.rs").is_err());
        rename(d.path(), "src/a.rs", "src/A.rs").unwrap();
        rename(d.path(), "src/A.rs", "src/c.rs").unwrap();
        assert_eq!(tree(d.path()).unwrap()[0].children.as_ref().unwrap().len(), 2);
    }
}
