//! Changes to lessons that Claude proposes through the MCP server. They never go into the lessons by
//! themselves: each is a folder in `<library>/.proposals/` with the new files, checked first as the library
//! would be with them, and a person accepts or rejects it in the IDE after seeing the difference.

use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::library::Library;

pub const FOLDER: &str = ".proposals";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Proposal {
    /// Its folder's name: not in its `proposal.toml`, but in what the window gets.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    pub lesson: String,
    /// Why, in Claude's words.
    pub summary: String,
    pub files: Vec<Change>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Change {
    /// In the library, with `/`.
    pub path: String,
    /// A fingerprint of the file the proposal was made for; none for a new file. If the file has changed
    /// since, the proposal no longer fits it.
    pub base: Option<String>,
}

/// A file's fingerprint: FNV-1a, enough to see that it changed.
pub fn fingerprint(bytes: &[u8]) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h = (h ^ *b as u64).wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}")
}

/// A path that stays inside the library, and not in its proposals.
fn inside(path: &str) -> Result<PathBuf, String> {
    let p = Path::new(path);
    let fine = !path.is_empty() && p.components().all(|c| matches!(c, Component::Normal(_))) && !path.starts_with(FOLDER);
    if fine { Ok(p.to_path_buf()) } else { Err(cc_lang::t!("\"{path}\" isn't a path inside the courses")) }
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for e in std::fs::read_dir(from)?.flatten() {
        let (p, name) = (e.path(), e.file_name());
        if name == FOLDER {
            continue;
        }
        if p.is_dir() { copy_dir(&p, &to.join(&name))? } else { std::fs::copy(&p, to.join(&name)).map(|_| ())? }
    }
    Ok(())
}

/// Checks a change and puts it aside for a person. `files`: path in the library, the whole new text.
/// `new`: a lesson that doesn't exist yet. Gives the proposal and the difference, for Claude to read.
pub fn propose(lib: &Library, lesson: &str, summary: &str, files: &[(String, String)], new: bool) -> Result<(Proposal, String), String> {
    if files.is_empty() {
        return Err(cc_lang::t!("a proposal changes at least one file"));
    }
    let course = match (lib.find(lesson), new) {
        (Some(_), true) => return Err(cc_lang::t!("there is a lesson \"{lesson}\" already: use learning_update")),
        (None, false) => return Err(cc_lang::t!("there is no lesson \"{lesson}\": use learning_create for a new one")),
        (Some((c, _)), false) => Some(c.id.clone()),
        (None, true) => None,
    };
    for (path, _) in files {
        let p = inside(path)?;
        let first = p.components().next().map(|c| c.as_os_str().to_string_lossy().into_owned()).unwrap_or_default();
        if let Some(c) = &course
            && first != *c
        {
            return Err(cc_lang::t!("{path}: the lesson \"{lesson}\" is in the course \"{c}\""));
        }
        if !lib.courses.iter().any(|c| c.id == first) {
            return Err(cc_lang::t!("{path}: there is no course \"{first}\""));
        }
    }
    // The library as it would be: it must have no problem that it hasn't now.
    let place = tempfile::tempdir().map_err(|e| cc_lang::t!("can't check the change: {e}"))?;
    let temp = place.path().join("courses");
    copy_dir(&lib.root, &temp).map_err(|e| cc_lang::t!("can't copy the courses to check them: {e}"))?;
    for (path, text) in files {
        let to = temp.join(inside(path)?);
        if let Some(d) = to.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        std::fs::write(&to, text).map_err(|e| e.to_string())?;
    }
    let after = Library::open(&temp);
    let added: Vec<&String> = after.problems.iter().filter(|p| !lib.problems.contains(p)).collect();
    if !added.is_empty() {
        return Err(cc_lang::t!("the courses would have these problems:\n{}", added.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n")));
    }
    if after.find(lesson).is_none() {
        return Err(cc_lang::t!("after the change there is no lesson with the id \"{lesson}\""));
    }

    let mut changes = Vec::new();
    let mut diff = String::new();
    for (path, text) in files {
        let old = std::fs::read(lib.root.join(inside(path)?)).ok();
        diff += &unified(path, old.as_deref().map(String::from_utf8_lossy).as_deref().unwrap_or(""), text);
        changes.push(Change { path: path.clone(), base: old.as_deref().map(fingerprint) });
    }
    let dir = lib.root.join(FOLDER);
    let n = std::fs::read_dir(&dir).map(|d| d.count()).unwrap_or(0) + 1;
    let mut id = format!("{n:03}-{lesson}");
    while dir.join(&id).exists() {
        id.push('-');
    }
    let p = Proposal { id: id.clone(), lesson: lesson.to_string(), summary: summary.to_string(), files: changes };
    let place = dir.join(&id);
    for (path, text) in files {
        let to = place.join("files").join(inside(path)?);
        std::fs::create_dir_all(to.parent().expect("in files/")).map_err(|e| e.to_string())?;
        std::fs::write(&to, text).map_err(|e| e.to_string())?;
    }
    let saved = Proposal { id: String::new(), ..p.clone() };
    std::fs::write(place.join("proposal.toml"), toml::to_string(&saved).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    Ok((p, diff))
}

/// The proposals that wait, the oldest first.
pub fn list(root: &Path) -> Vec<Proposal> {
    let mut v: Vec<Proposal> = std::fs::read_dir(root.join(FOLDER))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let text = std::fs::read_to_string(e.path().join("proposal.toml")).ok()?;
            let mut p: Proposal = toml::from_str(&text).ok()?;
            p.id = e.file_name().to_string_lossy().into_owned();
            Some(p)
        })
        .collect();
    v.sort_by(|a, b| a.id.cmp(&b.id));
    v
}

fn find(root: &Path, id: &str) -> Result<Proposal, String> {
    list(root).into_iter().find(|p| p.id == id).ok_or_else(|| cc_lang::t!("there is no proposal {id}"))
}

/// A proposed file: what it is now (empty if new) and what it would become.
pub fn texts(root: &Path, id: &str, path: &str) -> Result<(String, String), String> {
    find(root, id)?;
    let p = inside(path)?;
    let now = std::fs::read_to_string(root.join(&p)).unwrap_or_default();
    let proposed = std::fs::read_to_string(root.join(FOLDER).join(id).join("files").join(&p)).map_err(|e| e.to_string())?;
    Ok((now, proposed))
}

/// Puts the files in place, if they are still as they were when Claude proposed it.
pub fn accept(root: &Path, id: &str) -> Result<(), String> {
    let p = find(root, id)?;
    for c in &p.files {
        let now = std::fs::read(root.join(inside(&c.path)?)).ok();
        if now.as_deref().map(fingerprint) != c.base {
            return Err(cc_lang::t!("{} has changed since this was proposed: reject it and ask again", c.path));
        }
    }
    for c in &p.files {
        let rel = inside(&c.path)?;
        let text = std::fs::read(root.join(FOLDER).join(id).join("files").join(&rel)).map_err(|e| e.to_string())?;
        let to = root.join(&rel);
        std::fs::create_dir_all(to.parent().unwrap_or(root)).map_err(|e| e.to_string())?;
        std::fs::write(&to, text).map_err(|e| format!("{}: {e}", to.display()))?;
    }
    reject(root, id)
}

pub fn reject(root: &Path, id: &str) -> Result<(), String> {
    find(root, id)?;
    std::fs::remove_dir_all(root.join(FOLDER).join(id)).map_err(|e| e.to_string())
}

/// The difference between two texts as `diff -u` writes it, with three lines around each change.
pub fn unified(path: &str, old: &str, new: &str) -> String {
    let a: Vec<&str> = old.lines().collect();
    let b: Vec<&str> = new.lines().collect();
    // The longest common subsequence, from the end.
    let mut lcs = vec![vec![0u32; b.len() + 1]; a.len() + 1];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            lcs[i][j] = if a[i] == b[j] { lcs[i + 1][j + 1] + 1 } else { lcs[i + 1][j].max(lcs[i][j + 1]) };
        }
    }
    // Each line: ' ', '-' or '+', with its numbers in both.
    let mut ops: Vec<(char, usize, usize)> = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < a.len() || j < b.len() {
        if i < a.len() && j < b.len() && a[i] == b[j] {
            ops.push((' ', i, j));
            i += 1;
            j += 1;
        } else if i < a.len() && (j == b.len() || lcs[i + 1][j] >= lcs[i][j + 1]) {
            // What goes, before what comes.
            ops.push(('-', i, j));
            i += 1;
        } else {
            ops.push(('+', i, j));
            j += 1;
        }
    }
    if ops.iter().all(|o| o.0 == ' ') {
        return String::new();
    }
    let mut out = format!("--- a/{path}\n+++ b/{path}\n");
    let changed: Vec<usize> = ops.iter().enumerate().filter(|(_, o)| o.0 != ' ').map(|(n, _)| n).collect();
    let mut k = 0;
    while k < changed.len() {
        let first = changed[k].saturating_sub(3);
        let mut last = changed[k];
        while k + 1 < changed.len() && changed[k + 1] <= last + 7 {
            k += 1;
            last = changed[k];
        }
        let last = (last + 3).min(ops.len() - 1);
        let hunk = &ops[first..=last];
        let (old_n, new_n) = (hunk.iter().filter(|o| o.0 != '+').count(), hunk.iter().filter(|o| o.0 != '-').count());
        let start = |n: usize, at: usize| if n == 0 { at } else { at + 1 };
        out += &format!("@@ -{},{old_n} +{},{new_n} @@\n", start(old_n, hunk[0].1), start(new_n, hunk[0].2));
        for (c, i, j) in hunk {
            out.push(*c);
            out += if *c == '+' { b[*j] } else { a[*i] };
            out.push('\n');
        }
        k += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const LESSON: &str = "+++\nid = \"one\"\ntitle = \"One\"\nsdk = \"0.1\"\nminutes = 1\n+++\n\nRead this.\n";

    fn lib() -> (tempfile::TempDir, Library) {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(d.path().join("a")).unwrap();
        std::fs::write(d.path().join("a/course.toml"), "title = \"A\"\nabout = \"\"\norder = 1\nbadge = \"B\"\n").unwrap();
        std::fs::write(d.path().join("a/01-one.md"), LESSON).unwrap();
        let lib = Library::open(d.path());
        (d, lib)
    }

    #[test]
    fn a_change_waits_for_a_person() {
        let (d, lib) = lib();
        let new = LESSON.replace("Read this.", "Read this, slowly.");
        let (p, diff) = propose(&lib, "one", "clearer", &[("a/01-one.md".into(), new.clone())], false).unwrap();
        assert!(diff.contains("-Read this.\n+Read this, slowly.\n"), "{diff}");
        // The lesson is as it was until somebody accepts.
        assert_eq!(std::fs::read_to_string(d.path().join("a/01-one.md")).unwrap(), LESSON);
        assert_eq!(list(d.path()), std::slice::from_ref(&p));
        // The window needs the id to answer; the file doesn't keep it, its folder's name is the id.
        assert_eq!(serde_json::to_value(&p).unwrap()["id"], p.id.as_str());
        let saved = std::fs::read_to_string(d.path().join(FOLDER).join(&p.id).join("proposal.toml")).unwrap();
        assert!(!saved.contains("id ="), "{saved}");
        assert_eq!(texts(d.path(), &p.id, "a/01-one.md").unwrap(), (LESSON.to_string(), new.clone()));
        // The proposals don't count as courses.
        assert!(Library::open(d.path()).problems.is_empty());
        accept(d.path(), &p.id).unwrap();
        assert_eq!(std::fs::read_to_string(d.path().join("a/01-one.md")).unwrap(), new);
        assert!(list(d.path()).is_empty());
    }

    #[test]
    fn broken_or_stale_changes_are_refused() {
        let (d, lib) = lib();
        let e = propose(&lib, "one", "", &[("a/01-one.md".into(), "no settings".into())], false).unwrap_err();
        assert!(e.contains("a lesson begins"), "{e}");
        assert!(propose(&lib, "one", "", &[("../x.md".into(), LESSON.into())], false).unwrap_err().contains("inside the courses"));
        assert!(propose(&lib, "two", "", &[("a/02-two.md".into(), LESSON.into())], false).unwrap_err().contains("learning_create"));
        assert!(propose(&lib, "one", "", &[("a/02-two.md".into(), LESSON.into())], true).unwrap_err().contains("already"));
        // A new lesson.
        let two = LESSON.replace("\"one\"", "\"two\"");
        let (p, _) = propose(&lib, "two", "", &[("a/02-two.md".into(), two)], true).unwrap();
        assert_eq!(p.files[0].base, None);
        // The lesson changed after the proposal: it no longer fits.
        let (q, _) = propose(&lib, "one", "", &[("a/01-one.md".into(), LESSON.replace("this", "that"))], false).unwrap();
        std::fs::write(d.path().join("a/01-one.md"), LESSON.replace("this", "it")).unwrap();
        assert!(accept(d.path(), &q.id).unwrap_err().contains("has changed"));
        reject(d.path(), &q.id).unwrap();
        assert_eq!(list(d.path()).len(), 1);
    }

    #[test]
    fn differences() {
        assert_eq!(unified("f", "a\nb\n", "a\nb\n"), "");
        assert_eq!(unified("f", "a\nb\nc\n", "a\nx\nc\n"), "--- a/f\n+++ b/f\n@@ -1,3 +1,3 @@\n a\n-b\n+x\n c\n");
        assert_eq!(unified("f", "", "new\n"), "--- a/f\n+++ b/f\n@@ -0,0 +1,1 @@\n+new\n");
        let old: String = (1..=20).map(|n| format!("{n}\n")).collect();
        let new = old.replace("2\n", "two\n").replace("18\n", "eighteen\n");
        let d = unified("f", &old, &new);
        assert_eq!(d.matches("@@ -").count(), 2, "{d}");
    }
}
