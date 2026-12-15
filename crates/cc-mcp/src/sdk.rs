//! The SDK as Claude needs to know it: its version, its commit, its crates and their public items, and
//! what has changed since the lessons were written (`courses/sdk-api.txt`). Only read: the SDK stays as it is.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::Server;

/// The file in the courses with the items the lessons were written against.
pub const SNAPSHOT: &str = "sdk-api.txt";

/// `version` of `[workspace.package]` in the SDK's `Cargo.toml`.
pub fn version(sdk: &Path) -> Option<String> {
    let t: toml::Table = std::fs::read_to_string(sdk.join("Cargo.toml")).ok()?.parse().ok()?;
    t.get("workspace")?.get("package")?.get("version")?.as_str().map(str::to_string)
}

/// The commit the SDK's folder is at, read from Git's own files.
pub fn commit(sdk: &Path) -> Option<String> {
    let git = sdk.ancestors().map(|d| d.join(".git")).find(|g| g.is_dir())?;
    let head = std::fs::read_to_string(git.join("HEAD")).ok()?;
    let Some(name) = head.trim().strip_prefix("ref: ") else { return Some(head.trim().to_string()) };
    if let Ok(h) = std::fs::read_to_string(git.join(name)) {
        return Some(h.trim().to_string());
    }
    let packed = std::fs::read_to_string(git.join("packed-refs")).ok()?;
    packed.lines().find_map(|l| l.strip_suffix(name).map(|h| h.trim().to_string()))
}

/// The crates in the SDK's folder: name and what they are for.
pub fn crates(sdk: &Path) -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = std::fs::read_dir(sdk)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|d| {
            let t: toml::Table = std::fs::read_to_string(d.path().join("Cargo.toml")).ok()?.parse().ok()?;
            let p = t.get("package")?;
            Some((p.get("name")?.as_str()?.to_string(), p.get("description").and_then(|d| d.as_str()).unwrap_or("").to_string()))
        })
        .collect();
    v.sort();
    v
}

const KINDS: [&str; 10] = ["struct", "enum", "fn", "trait", "macro", "constant", "static", "type", "union", "attr"];

/// Public items in rustdoc's pages: `doc/c64_fx/fx/struct.Copper.html` is `c64_fx::fx::Copper (struct)`.
pub fn items_in(doc: &Path) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let Ok(dirs) = std::fs::read_dir(doc) else { return found };
    for d in dirs.flatten() {
        let krate = d.path();
        if !krate.join("index.html").is_file() || matches!(d.file_name().to_str(), Some("src" | "static.files" | "trait.impl" | "type.impl")) {
            continue;
        }
        let mut stack = vec![(krate.clone(), d.file_name().to_string_lossy().into_owned())];
        while let Some((dir, path)) = stack.pop() {
            for e in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
                let name = e.file_name().to_string_lossy().into_owned();
                if e.path().is_dir() {
                    stack.push((e.path(), format!("{path}::{name}")));
                } else if let Some(page) = name.strip_suffix(".html")
                    && let Some((kind, item)) = page.split_once('.')
                    && KINDS.contains(&kind)
                {
                    found.insert(format!("{path}::{item} ({kind})"));
                }
            }
        }
    }
    found
}

/// rustdoc's pages of the SDK, built by the tool host as Help > SDK Reference does it.
pub fn doc_folder(server: &Server) -> Result<PathBuf, String> {
    let host = server.host()?;
    let page = host.doc(&cc_build::Job::default(), &|_| {}).map_err(|e| format!("the SDK's reference: {e}"))?;
    // .../doc/c64/index.html
    page.parent().and_then(Path::parent).map(Path::to_path_buf).ok_or_else(|| "rustdoc's folder wasn't where it was expected".into())
}

/// The items that the lessons were written against.
pub fn snapshot(courses: &Path) -> Option<BTreeSet<String>> {
    let t = std::fs::read_to_string(courses.join(SNAPSHOT)).ok()?;
    Some(t.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).map(str::to_string).collect())
}

pub fn write_snapshot(server: &Server) -> Result<usize, String> {
    let sdk = server.settings().sdk.ok_or("the IDE doesn't know where the SDK is")?;
    let items = items_in(&doc_folder(server)?);
    let header = format!(
        "# The SDK's public items that the lessons were written against: SDK {}, commit {}.\n# `cc-mcp api-snapshot` writes this file again; sdk_inventory compares it with the SDK as it is.\n",
        version(&sdk).unwrap_or_default(),
        commit(&sdk).unwrap_or_default()
    );
    let text = header + &items.iter().map(|i| format!("{i}\n")).collect::<String>();
    let file = server.courses()?.join(SNAPSHOT);
    std::fs::write(&file, text).map_err(|e| format!("{}: {e}", file.display()))?;
    Ok(items.len())
}

/// Does a version fit a lesson's `sdk`, as Cargo reads "0.1" or "1.2"?
pub fn fits(version: &str, wanted: &str) -> bool {
    let parts = |s: &str| s.split('.').map(|p| p.parse::<u64>().unwrap_or(0)).collect::<Vec<_>>();
    let (v, w) = (parts(version), parts(wanted.trim().trim_start_matches('^')));
    let at = |p: &[u64], i: usize| p.get(i).copied().unwrap_or(0);
    // The first number that isn't 0 must be the same; the rest at least as high.
    let first = w.iter().position(|n| *n != 0).unwrap_or(w.len().saturating_sub(1));
    (0..=first).all(|i| at(&v, i) == at(&w, i)) && (0..3).map(|i| at(&v, i)).ge((0..3).map(|i| at(&w, i)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_as_cargo_reads_them() {
        assert!(fits("0.1.0", "0.1"));
        assert!(fits("0.1.7", "0.1"));
        assert!(!fits("0.2.0", "0.1"));
        assert!(fits("1.4.0", "1.2"));
        assert!(!fits("1.1.0", "1.2"));
        assert!(!fits("2.0.0", "1.2"));
    }

    #[test]
    fn items_from_rustdocs_pages() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path();
        for f in [
            "c64_fx/index.html",
            "c64_fx/fx/struct.Copper.html",
            "c64_fx/fx/fn.sine.html",
            "c64_fx/fx/index.html",
            "c64/macro.main.html",
            "c64/index.html",
            "src/c64/lib.rs.html",
        ] {
            std::fs::create_dir_all(p.join(f).parent().unwrap()).unwrap();
            std::fs::write(p.join(f), "").unwrap();
        }
        let items: Vec<String> = items_in(p).into_iter().collect();
        assert_eq!(items, ["c64::main (macro)", "c64_fx::fx::Copper (struct)", "c64_fx::fx::sine (fn)"]);
    }

    #[test]
    fn the_sdks_own_files() {
        let d = tempfile::tempdir().unwrap();
        let sdk = d.path().join("c64-rs");
        std::fs::create_dir_all(sdk.join("c64")).unwrap();
        std::fs::create_dir_all(d.path().join(".git/refs/heads")).unwrap();
        std::fs::write(sdk.join("Cargo.toml"), "[workspace]\nmembers = [\"c64\"]\n[workspace.package]\nversion = \"0.1.0\"\n").unwrap();
        std::fs::write(sdk.join("c64/Cargo.toml"), "[package]\nname = \"c64\"\ndescription = \"the C64\"\n").unwrap();
        std::fs::write(d.path().join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
        std::fs::write(d.path().join(".git/refs/heads/main"), "abc123\n").unwrap();
        assert_eq!(version(&sdk).as_deref(), Some("0.1.0"));
        assert_eq!(commit(&sdk).as_deref(), Some("abc123"));
        assert_eq!(crates(&sdk), [("c64".to_string(), "the C64".to_string())]);
    }
}
