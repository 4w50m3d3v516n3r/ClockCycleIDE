//! Compiled programs and everything between: outside of the projects, in `%LOCALAPPDATA%\clockcycle`
//! (on Linux `~/.cache/clockcycle`, and `$CLOCKCYCLE_CACHE` for tests). Some hundred megabytes for each
//! project, so what nobody uses any more goes away by itself. rust-analyzer is here, too.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crate::R;

const DAY: Duration = Duration::from_secs(24 * 60 * 60);
/// A project that is still there but wasn't opened for so long.
const UNUSED: u32 = 60;
/// Its first line is the project's folder, and its age tells when it was used.
const MARK: &str = ".project";

pub fn folder() -> R<PathBuf> {
    if let Some(p) = std::env::var_os("CLOCKCYCLE_CACHE") {
        return Ok(p.into());
    }
    if cfg!(windows) {
        let local = std::env::var_os("LOCALAPPDATA").ok_or_else(|| cc_lang::t!("the environment variable LOCALAPPDATA isn't set"))?;
        return Ok(Path::new(&local).join("clockcycle"));
    }
    let home = std::env::var_os("HOME").ok_or_else(|| cc_lang::t!("the environment variable HOME isn't set"))?;
    Ok(Path::new(&home).join(".cache/clockcycle"))
}

fn target(project: &Path) -> R<PathBuf> {
    let name = project.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    // FNV-1a: stays the same with every version of Rust, unlike std's hasher.
    let hash = project.to_string_lossy().bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3));
    Ok(folder()?.join("target").join(format!("{name}-{hash:016x}")))
}

/// Tells cargo to use the project's own folder here.
pub fn use_for(project: &Path, sub: &str) -> R<()> {
    let dir = target(project)?;
    // Without the mark it is only not known what it belongs to.
    let _ = std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(dir.join(MARK), project.to_string_lossy().as_bytes()));
    // SAFETY: the program has only this thread yet.
    unsafe { std::env::set_var("CARGO_TARGET_DIR", dir.join(sub)) };
    Ok(())
}

pub fn clean() {
    if let Ok(f) = folder() {
        clean_in(&f.join("target"), SystemTime::now());
    }
}

/// Projects that are gone lose their folder after a day: a drive may only be switched off.
fn clean_in(all: &Path, now: SystemTime) {
    for e in std::fs::read_dir(all).into_iter().flatten().flatten() {
        let dir = e.path();
        // A link leads to something that isn't ours.
        if !e.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        let mark = dir.join(MARK);
        let there = std::fs::read_to_string(&mark).is_ok_and(|p| Path::new(&p).is_dir());
        let used = std::fs::metadata(&mark).or_else(|_| std::fs::metadata(&dir)).and_then(|m| m.modified());
        let Ok(age) = used.map(|u| now.duration_since(u).unwrap_or_default()) else { continue };
        if age > if there { DAY * UNUSED } else { DAY } {
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_project_has_its_own_folder() {
        let t = |p: &str| target(Path::new(p)).unwrap();
        assert_ne!(t("/a/game"), t("/b/game"));
        assert_eq!(t("/a/game"), t("/a/game"));
        assert!(t("/a/game").file_name().unwrap().to_str().unwrap().starts_with("game-"));
    }

    #[test]
    fn what_nobody_uses_goes_away() {
        let tmp = std::env::temp_dir().join(format!("cc-cache-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let project = tmp.join("project");
        std::fs::create_dir_all(&project).unwrap();
        let all = tmp.join("target");
        for (name, belongs_to) in [("kept", project.to_str().unwrap()), ("gone", "/no/such/folder"), ("old", "")] {
            std::fs::create_dir_all(all.join(name).join("program")).unwrap();
            if !belongs_to.is_empty() {
                std::fs::write(all.join(name).join(MARK), belongs_to).unwrap();
            }
        }
        let left = || {
            let mut v: Vec<_> = std::fs::read_dir(&all).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
            v.sort();
            v
        };
        clean_in(&all, SystemTime::now());
        assert_eq!(left(), ["gone", "kept", "old"]);
        clean_in(&all, SystemTime::now() + DAY * 2);
        assert_eq!(left(), ["kept"]);
        clean_in(&all, SystemTime::now() + DAY * 61);
        assert!(left().is_empty() && project.is_dir());
        std::fs::remove_dir_all(&tmp).unwrap();
    }
}
