//! Which SDK a project builds with: the path of the dependency `c64` in its `Cargo.toml`. The SDK's
//! template writes it when the project is made, from Setup's SDK at that time; a later change in
//! Setup doesn't reach projects that exist. Here the IDE notices that and can change the one path.

use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::{Error, Result, io, write_safely};

const CARGO: &str = "Cargo.toml";

/// A project whose SDK is another folder than Setup's.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Differs {
    /// The folder of the crate `c64` as the project's `Cargo.toml` has it.
    pub project: String,
    /// The same folder in Setup's SDK.
    pub setup: String,
}

/// The SDK that came with the IDE: the installer puts its folder `c64-rs` into `sdk` beside the IDE's program, and
/// `cc-mcp` beside it finds the same. None when the IDE was built without it.
pub fn own() -> Option<PathBuf> {
    own_beside(std::env::current_exe().ok()?.parent()?)
}

fn own_beside(programs: &Path) -> Option<PathBuf> {
    let sdk = programs.join("sdk").join("c64-rs");
    sdk.join("c64").join(CARGO).is_file().then_some(sdk)
}

/// The release that an SDK which came with the IDE was taken from (`v0.2.0`, or `v0.2.0-4-gf600fc9` four commits
/// after it), as the installer wrote it beside its `c64-rs`.
pub fn release_of(sdk: &Path) -> Option<String> {
    let text = std::fs::read_to_string(sdk.parent()?.join("version.txt")).ok()?;
    Some(text.trim().to_string()).filter(|t| !t.is_empty())
}

/// The SDK's documentation as a website: the guide, the API, the effects and the tools, in English (`en/`) and German
/// (`de/`). It is `doc` beside `c64-rs`, where the SDK's own releases put it and the IDE's installer, too; a clone of the
/// SDK's repository has none (`cargo xtask c64 --site` builds it there).
pub fn site(sdk: &Path) -> Option<PathBuf> {
    let doc = sdk.parent()?.join("doc");
    doc.join("en").join("index.html").is_file().then_some(doc)
}

/// The path of the dependency `c64` as `Cargo.toml` writes it, or `None` if it has no such path.
pub fn path_in(dir: &Path) -> Result<Option<String>> {
    let file = dir.join(CARGO);
    let text = std::fs::read_to_string(&file).map_err(io(&file))?;
    Ok(path_of(&text))
}

fn path_of(text: &str) -> Option<String> {
    let t: toml::Table = toml::from_str(text).ok()?;
    t.get("dependencies")?.get("c64")?.get("path")?.as_str().map(str::to_string)
}

/// The crate `c64` in the SDK's folder `c64-rs`, written with `/`, as the SDK's template writes it.
fn wanted(sdk: &Path) -> String {
    format!("{}/c64", sdk.to_string_lossy().replace('\\', "/").trim_end_matches('/'))
}

/// The same folder, also behind a link (`F:\src` → `E:\src`)?
fn same(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

/// `Some` if the project's SDK is another folder than `sdk`, Setup's `c64-rs`. Nothing to say if the
/// project has no path for `c64`, or if Setup's SDK has no crate `c64`: Setup shows that itself.
pub fn differs(dir: &Path, sdk: &Path) -> Result<Option<Differs>> {
    let Some(project) = path_in(dir)? else { return Ok(None) };
    let setup = sdk.join("c64");
    if !setup.is_dir() {
        return Ok(None);
    }
    let theirs = PathBuf::from(&project);
    let theirs = if theirs.is_absolute() { theirs } else { dir.join(theirs) };
    Ok((!same(&theirs, &setup)).then(|| Differs { project, setup: wanted(sdk) }))
}

/// Points the project at `sdk`, Setup's `c64-rs`: only the path in the line of `c64` changes, the rest
/// of `Cargo.toml` stays as it is.
pub fn use_sdk(dir: &Path, sdk: &Path) -> Result<()> {
    let file = dir.join(CARGO);
    let text = std::fs::read_to_string(&file).map_err(io(&file))?;
    let path = wanted(sdk);
    let changed = replace_path(&text, &path).filter(|t| path_of(t).as_deref() == Some(path.as_str()));
    let Some(changed) = changed else {
        return Err(Error::Other(cc_lang::t!("Cargo.toml: the line of c64 isn't as the IDE writes it; change its path to \"{path}\" yourself")));
    };
    write_safely(&file, changed.as_bytes())
}

/// The quoted path in `c64 = { path = "…" }` of `[dependencies]` replaced, or `None`.
fn replace_path(text: &str, path: &str) -> Option<String> {
    let mut section = "";
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        let t = line.trim_start();
        if t.starts_with('[') {
            section = t.trim_end();
        } else if section == "[dependencies]" && t.strip_prefix("c64").is_some_and(|r| r.trim_start().starts_with('=')) {
            let p = line.find("path")?;
            let rest = &line[p + 4..];
            let open = p + 4 + rest.find(['"', '\''])?;
            let quote = line[open..].chars().next()?;
            let close = open + 1 + line[open + 1..].find(quote)?;
            let quoted = format!("\"{}\"", path.replace('\\', "\\\\").replace('"', "\\\""));
            return Some(format!("{}{}{}{}", &text[..at], &line[..open], quoted, &text[at + close + 1..]));
        }
        at += line.len();
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sdk_beside_the_ide() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(own_beside(d.path()), None);
        let sdk = d.path().join("sdk").join("c64-rs");
        std::fs::create_dir_all(sdk.join("c64")).unwrap();
        std::fs::write(sdk.join("c64").join(CARGO), "[package]").unwrap();
        assert_eq!(own_beside(d.path()), Some(sdk.clone()));
        assert_eq!(release_of(&sdk), None);
        std::fs::write(d.path().join("sdk").join("version.txt"), "v0.2.0-4-gf600fc9\n").unwrap();
        assert_eq!(release_of(&sdk).as_deref(), Some("v0.2.0-4-gf600fc9"));
        assert_eq!(site(&sdk), None);
        let doc = d.path().join("sdk").join("doc");
        std::fs::create_dir_all(doc.join("en")).unwrap();
        std::fs::write(doc.join("en").join("index.html"), "<!DOCTYPE html>").unwrap();
        assert_eq!(site(&sdk), Some(doc));
    }

    const MADE: &str =
        "[package]\nname = \"x\"\n\n[dependencies]\nc64 = { path = \"F:/src/c64power/c64-rs/c64\" }\n\n# a comment\n[profile.release]\nlto = true\n";

    #[test]
    fn the_path_is_read_and_only_it_changes() {
        assert_eq!(path_of(MADE).as_deref(), Some("F:/src/c64power/c64-rs/c64"));
        let t = replace_path(MADE, "E:/sdk/c64-rs/c64").unwrap();
        assert_eq!(t, MADE.replace("F:/src/c64power/c64-rs/c64", "E:/sdk/c64-rs/c64"));
        assert_eq!(wanted(Path::new(r"E:\sdk\c64-rs\")), "E:/sdk/c64-rs/c64");
    }

    #[test]
    fn single_quotes_and_other_sections_too() {
        let t = "[dev-dependencies]\nc64 = { path = \"a\" }\n[dependencies]\nc64 = { version = \"1\", path = 'b' }\n";
        assert_eq!(replace_path(t, "c").unwrap(), "[dev-dependencies]\nc64 = { path = \"a\" }\n[dependencies]\nc64 = { version = \"1\", path = \"c\" }\n");
        assert_eq!(replace_path("[dependencies]\nc64x = { path = \"a\" }\n", "c"), None);
        assert_eq!(replace_path("[dependencies.c64]\npath = \"a\"\n", "c"), None);
    }

    #[test]
    fn a_project_on_another_sdk_is_noticed_and_changed() {
        let d = tempfile::tempdir().unwrap();
        let (old, new, project) = (d.path().join("old/c64-rs"), d.path().join("new/c64-rs"), d.path().join("game"));
        for p in [old.join("c64"), new.join("c64"), project.clone()] {
            std::fs::create_dir_all(p).unwrap();
        }
        let made = MADE.replace("F:/src/c64power/c64-rs/c64", &wanted(&old));
        std::fs::write(project.join(CARGO), &made).unwrap();
        assert_eq!(differs(&project, &old).unwrap(), None, "the same SDK");
        let d2 = differs(&project, &new).unwrap().unwrap();
        assert_eq!((d2.project, d2.setup.clone()), (wanted(&old), wanted(&new)));
        use_sdk(&project, &new).unwrap();
        assert_eq!(path_in(&project).unwrap(), Some(d2.setup));
        assert_eq!(differs(&project, &new).unwrap(), None);
        assert!(std::fs::read_to_string(project.join(CARGO)).unwrap().contains("# a comment"));
    }

    /// As on the PC where `F:\src` is a link to `E:\src`: the same SDK under two names.
    #[cfg(windows)]
    #[test]
    fn an_sdk_behind_a_link_is_the_same() {
        let d = tempfile::tempdir().unwrap();
        let (real, link, project) = (d.path().join("e"), d.path().join("f"), d.path().join("game"));
        std::fs::create_dir_all(real.join("c64-rs/c64")).unwrap();
        std::fs::create_dir_all(&project).unwrap();
        let made = std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).arg(&link).arg(&real).output().unwrap();
        assert!(made.status.success(), "{made:?}");
        std::fs::write(project.join(CARGO), MADE.replace("F:/src/c64power/c64-rs/c64", &wanted(&link.join("c64-rs")))).unwrap();
        assert_eq!(differs(&project, &real.join("c64-rs")).unwrap(), None);
        std::fs::remove_dir(&link).unwrap();
    }

    #[test]
    fn nothing_to_say_without_a_path_or_without_setups_sdk() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join(CARGO), "[dependencies]\nc64 = \"1\"\n").unwrap();
        assert_eq!(differs(d.path(), d.path()).unwrap(), None);
        std::fs::write(d.path().join(CARGO), MADE).unwrap();
        assert_eq!(differs(d.path(), &d.path().join("nowhere")).unwrap(), None);
    }
}
