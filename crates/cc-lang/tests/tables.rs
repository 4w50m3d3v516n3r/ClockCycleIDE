//! Every crate's `de.toml` against its source: the compiler finds a message without German, this test the German that no
//! message needs any more, and German that is still English.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// Texts that are the same in both languages.
const SAME: &[&str] = &["Orange", "orange"];

fn crates() -> Vec<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(root.join("crates")).unwrap().map(|e| e.unwrap().path()).collect();
    dirs.push(root.join("app/src-tauri"));
    dirs.push(root.join("toolhost"));
    dirs.retain(|d| d.join("de.toml").exists());
    dirs.sort();
    dirs
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries {
        let p = e.unwrap().path();
        if p.is_dir() {
            rust_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// A Rust string literal at the start of `s`, as its value, and its length in the source.
fn literal(s: &str) -> Option<(String, usize)> {
    if let Some(rest) = s.strip_prefix('r') {
        let hashes = rest.chars().take_while(|&c| c == '#').count();
        let body = rest[hashes..].strip_prefix('"')?;
        let end = body.find(&format!("\"{}", "#".repeat(hashes)))?;
        return Some((body[..end].to_string(), 1 + hashes + 1 + end + 1 + hashes));
    }
    let body = s.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = body.char_indices();
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return Some((out, i + 2)),
            '\\' => match chars.next()?.1 {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                '0' => out.push('\0'),
                '\\' => out.push('\\'),
                '"' => out.push('"'),
                '\'' => out.push('\''),
                '\n' | '\r' => {
                    // A line that goes on: the next line's spaces are not part of it.
                    for (_, w) in chars.clone() {
                        if !w.is_whitespace() {
                            break;
                        }
                        chars.next();
                    }
                }
                'u' => {
                    let hex: String = chars.by_ref().map(|(_, c)| c).skip(1).take_while(|&c| c != '}').collect();
                    out.push(char::from_u32(u32::from_str_radix(&hex, 16).ok()?)?);
                }
                other => panic!("an escape this test doesn't know: \\{other}"),
            },
            c => out.push(c),
        }
    }
    None
}

/// The texts of a crate's `t!` and `s!`.
fn used(dir: &Path) -> BTreeSet<String> {
    let mut files = Vec::new();
    rust_files(&dir.join("src"), &mut files);
    rust_files(&dir.join("tests"), &mut files);
    let mut out = BTreeSet::new();
    for f in files {
        let text = std::fs::read_to_string(&f).unwrap();
        let code: String = text.lines().filter(|l| !l.trim_start().starts_with("//")).collect::<Vec<_>>().join("\n");
        for name in ["t!(", "s!("] {
            for (at, _) in code.match_indices(name) {
                if code[..at].chars().last().is_some_and(|c| c.is_alphanumeric() || c == '_') {
                    continue;
                }
                let rest = code[at + name.len()..].trim_start();
                let (value, _) = literal(rest).unwrap_or_else(|| panic!("{}: {name} without a text", f.display()));
                out.insert(value);
            }
        }
    }
    out
}

#[test]
fn every_german_text_is_used_and_german() {
    let mut problems = Vec::new();
    let mut count = 0;
    for dir in crates() {
        let table: BTreeMap<String, String> = toml::from_str(&std::fs::read_to_string(dir.join("de.toml")).unwrap()).unwrap();
        let used = used(&dir);
        let name = dir.file_name().unwrap().to_string_lossy().to_string();
        for (en, de) in &table {
            if !used.contains(en) {
                problems.push(format!("{name}/de.toml: {en:?} is used nowhere"));
            }
            if (en == de && !SAME.contains(&en.as_str())) || de.trim().is_empty() {
                problems.push(format!("{name}/de.toml: {en:?} has no German"));
            }
        }
        count += table.len();
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    assert!(count > 0);
}

#[test]
fn literals() {
    let value = |s: &str| literal(s).map(|(v, _)| v);
    assert_eq!(value(r#""a \"b\" {c}" rest"#).as_deref(), Some("a \"b\" {c}"));
    assert_eq!(value("\"one \\\n        two\"").as_deref(), Some("one two"));
    assert_eq!(value("r#\"x \"y\"\"#,").as_deref(), Some("x \"y\""));
}

#[test]
fn both_languages() {
    let n = 3;
    assert_eq!(cc_lang::t!("{n} sprites"), "3 sprites");
    const T: cc_lang::Text = cc_lang::s!("light red");
    assert_eq!(T.get(), "light red");
    assert_eq!(T.german, "hellrot");
    cc_lang::set_german(true);
    assert_eq!(cc_lang::t!("{n} sprites"), "3 Sprites");
    assert_eq!(T.to_string(), "hellrot");
    assert_eq!(serde_json::to_string(&T).unwrap(), "\"hellrot\"");
    cc_lang::set_german(false);
}
