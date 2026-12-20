//! Find in Files: the text of a project's files, or of the SDK's, searched and replaced.
//!
//! Places are counted as the editor counts them: lines from 1, columns from 1 in UTF-16 units.

use std::path::{Path, PathBuf};

use regex::{Regex, RegexBuilder};
use serde::{Deserialize, Serialize};

use crate::{Error, Result};

/// Made by tools, not by the person: never searched, wherever they are.
const SKIPPED: [&str; 4] = [".git", ".clockcycle", "target", "node_modules"];
/// More would make the list useless, and the window slow.
pub const MOST_HITS: usize = 10_000;
/// Enough for the SDK and its examples.
const MOST_FILES: usize = 20_000;
/// Bigger files are no source.
const BIGGEST: u64 = 4 << 20;
/// What the list shows of a line.
const LONGEST_LINE: usize = 1000;

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Query {
    pub text: String,
    pub match_case: bool,
    pub whole_word: bool,
    pub regex: bool,
    /// File names to search, separated by `;`: `*.rs;*.s`. `!*.ron` leaves some out. Empty: all.
    pub types: String,
    /// What takes each match's place. With regular expressions `$1` and `${name}` stand for groups.
    pub replace: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hit {
    pub line: usize,
    pub column: usize,
    pub end_line: usize,
    pub end_column: usize,
    /// The line where the match begins, without its end.
    pub text: String,
    /// With a replacement: what the match becomes.
    pub replacement: Option<String>,
}

/// A file and its matches.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Hits {
    pub file: String,
    pub hits: Vec<Hit>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Found {
    pub files: Vec<Hits>,
    /// How many files were searched.
    pub searched: usize,
    /// There were more than [`MOST_HITS`]: the rest is left out.
    pub more: bool,
}

/// A search, made once for all files.
pub struct Search {
    pattern: Regex,
    whole_word: bool,
    replace: Option<(String, bool)>,
    types: Types,
}

impl Search {
    pub fn new(q: &Query) -> Result<Search> {
        if q.text.is_empty() {
            return Err(Error::Other(cc_lang::t!("there is nothing to find")));
        }
        let source = if q.regex { q.text.clone() } else { regex::escape(&q.text) };
        let pattern = RegexBuilder::new(&source)
            .case_insensitive(!q.match_case)
            .multi_line(true)
            .crlf(true)
            .build()
            .map_err(|e| Error::Other(cc_lang::t!("the regular expression is wrong: {e}")))?;
        Ok(Search { pattern, whole_word: q.whole_word, replace: q.replace.clone().map(|r| (r, q.regex)), types: Types::new(&q.types) })
    }

    /// Is a file of this name to be searched?
    pub fn wants(&self, name: &str) -> bool {
        self.types.wants(name)
    }

    /// The matches in a text, at most `most`.
    pub fn hits(&self, text: &str, most: usize) -> Vec<Hit> {
        let lines = Lines::new(text);
        let mut v = Vec::new();
        let mut from = 0;
        while v.len() < most {
            let Some(m) = self.pattern.find_at(text, from) else { break };
            if m.is_empty() || (self.whole_word && !alone(text, m.start(), m.end())) {
                // Another match may begin inside this one.
                match text[m.start()..].chars().next() {
                    Some(ch) => from = m.start() + ch.len_utf8(),
                    None => break,
                }
                continue;
            }
            let replacement = self.replace.as_ref().map(|(r, regex)| {
                let mut s = String::new();
                match self.pattern.captures_at(text, m.start()) {
                    Some(c) if *regex => c.expand(r, &mut s),
                    _ => s.push_str(r),
                }
                s
            });
            let (line, column) = lines.place(text, m.start());
            let (end_line, end_column) = lines.place(text, m.end());
            v.push(Hit { line, column, end_line, end_column, text: lines.text(text, line), replacement });
            from = m.end();
        }
        v
    }
}

/// No letter, digit or `_` right before and after.
fn alone(text: &str, start: usize, end: usize) -> bool {
    let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    !word(text[..start].chars().next_back()) && !word(text[end..].chars().next())
}

/// Where each line begins.
struct Lines(Vec<usize>);

impl Lines {
    fn new(text: &str) -> Lines {
        Lines(std::iter::once(0).chain(text.match_indices('\n').map(|(i, _)| i + 1)).collect())
    }

    /// A byte's line and column, both from 1; the column in UTF-16 units, as the editor counts.
    fn place(&self, text: &str, at: usize) -> (usize, usize) {
        let i = self.0.partition_point(|&start| start <= at) - 1;
        let column = text[self.0[i]..at].encode_utf16().count() + 1;
        (i + 1, column)
    }

    fn text(&self, text: &str, line: usize) -> String {
        let start = self.0[line - 1];
        let end = self.0.get(line).map_or(text.len(), |&next| next - 1);
        let s = text[start..end].strip_suffix('\r').unwrap_or(&text[start..end]);
        match s.char_indices().nth(LONGEST_LINE) {
            Some((cut, _)) => s[..cut].to_string(),
            None => s.to_string(),
        }
    }
}

/// Patterns of file names, as Visual Studio's "File types".
struct Types {
    wanted: Vec<String>,
    unwanted: Vec<String>,
}

impl Types {
    fn new(types: &str) -> Types {
        let (mut wanted, mut unwanted) = (Vec::new(), Vec::new());
        for p in types.split([';', ',']).map(str::trim).filter(|p| !p.is_empty()) {
            match p.strip_prefix('!') {
                Some(not) => unwanted.push(not.trim().to_lowercase()),
                None => wanted.push(p.to_lowercase()),
            }
        }
        Types { wanted, unwanted }
    }

    fn wants(&self, name: &str) -> bool {
        let name = name.to_lowercase();
        (self.wanted.is_empty() || self.wanted.iter().any(|p| matches(p, &name))) && !self.unwanted.iter().any(|p| matches(p, &name))
    }
}

/// `*` stands for any letters, `?` for one. `*.*` means every file, also one without a dot.
fn matches(pattern: &str, name: &str) -> bool {
    if pattern == "*.*" {
        return true;
    }
    let (p, n): (Vec<char>, Vec<char>) = (pattern.chars().collect(), name.chars().collect());
    // The last `*` and where in the name it began to stand for something.
    let (mut i, mut j, mut star, mut from) = (0, 0, None, 0);
    while j < n.len() {
        if i < p.len() && (p[i] == '?' || p[i] == n[j]) {
            i += 1;
            j += 1;
        } else if i < p.len() && p[i] == '*' {
            star = Some(i);
            from = j;
            i += 1;
        } else if let Some(s) = star {
            i = s + 1;
            from += 1;
            j = from;
        } else {
            return false;
        }
    }
    p[i..].iter().all(|&c| c == '*')
}

/// The files to search in a folder: (path from the folder with `/`, file). `top`: names to leave out right in it.
pub fn files(root: &Path, top: &[&str], search: &Search) -> Result<Vec<(String, PathBuf)>> {
    let mut v = Vec::new();
    walk(root, "", top, search, &mut v)?;
    Ok(v)
}

fn walk(dir: &Path, prefix: &str, top: &[&str], search: &Search, v: &mut Vec<(String, PathBuf)>) -> Result<()> {
    let Ok(all) = std::fs::read_dir(dir) else { return Ok(()) };
    let mut all: Vec<_> = all.flatten().collect();
    all.sort_by_key(|e| e.file_name());
    for e in all {
        let name = e.file_name().to_string_lossy().into_owned();
        let Ok(kind) = e.file_type() else { continue };
        if kind.is_symlink() || SKIPPED.contains(&name.as_str()) || (prefix.is_empty() && top.contains(&name.as_str())) {
            continue;
        }
        let path = format!("{prefix}{name}");
        if kind.is_dir() {
            walk(&e.path(), &format!("{path}/"), top, search, v)?;
        } else if search.wants(&name) && !(name.starts_with('.') && name.ends_with(".tmp")) {
            if v.len() == MOST_FILES {
                return Err(Error::Other(cc_lang::t!("{} has more than {MOST_FILES} files to search", dir.display())));
            }
            v.push((path, e.path()));
        }
    }
    Ok(())
}

/// A file's text, if it is text and not too big.
pub fn text_of(file: &Path) -> Option<String> {
    if std::fs::metadata(file).ok()?.len() > BIGGEST {
        return None;
    }
    String::from_utf8(std::fs::read(file).ok()?).ok().filter(|t| !t.contains('\0'))
}

/// Searches texts one after the other: (the name the window knows the file by, its text).
pub fn search(search: &Search, texts: impl IntoIterator<Item = (String, Option<String>)>) -> Found {
    let mut found = Found::default();
    let mut left = MOST_HITS;
    for (file, text) in texts {
        let Some(text) = text else { continue };
        found.searched += 1;
        if left == 0 {
            found.more |= !search.hits(&text, 1).is_empty();
            continue;
        }
        let mut hits = search.hits(&text, left + 1);
        if hits.len() > left {
            hits.truncate(left);
            found.more = true;
        }
        left -= hits.len();
        if !hits.is_empty() {
            found.files.push(Hits { file, hits });
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn query(text: &str) -> Query {
        Query { text: text.into(), ..Query::default() }
    }

    fn places(q: &Query, text: &str) -> Vec<(usize, usize, usize, usize)> {
        Search::new(q).unwrap().hits(text, 100).iter().map(|h| (h.line, h.column, h.end_line, h.end_column)).collect()
    }

    #[test]
    fn finds_text_as_the_editor_counts() {
        let text = "let a = 1;\r\nlet äb = A;\n\tlet 😀 = a;";
        assert_eq!(places(&query("a"), text), [(1, 5, 1, 6), (2, 10, 2, 11), (3, 11, 3, 12)]);
        // The emoji counts as two, as in the editor.
        assert_eq!(places(&query("="), text), [(1, 7, 1, 8), (2, 8, 2, 9), (3, 9, 3, 10)]);
        let h = Search::new(&query("äb")).unwrap().hits(text, 9);
        assert_eq!(h[0].text, "let äb = A;");
        assert_eq!(places(&Query { match_case: true, ..query("A") }, text), [(2, 10, 2, 11)]);
    }

    #[test]
    fn whole_words_also_inside_others() {
        let q = Query { whole_word: true, ..query("ab") };
        assert_eq!(places(&q, "aab ab ab_ (ab)"), [(1, 5, 1, 7), (1, 13, 1, 15)]);
        let q = Query { whole_word: true, ..query("aa") };
        assert_eq!(places(&q, "aaa aa"), [(1, 5, 1, 7)]);
    }

    #[test]
    fn regular_expressions_and_replacements() {
        let q = Query { regex: true, replace: Some("$2 = $1".into()), ..query(r"^(\w+) = (\w+)$") };
        let h = Search::new(&q).unwrap().hits("x = 1\r\ny = 2\n", 9);
        assert_eq!(h.iter().map(|h| h.replacement.clone().unwrap()).collect::<Vec<_>>(), ["1 = x", "2 = y"]);
        assert_eq!((h[0].end_line, h[0].end_column), (1, 6));
        // Without regular expressions `$1` is what it is.
        let q = Query { replace: Some("$1".into()), ..query("(") };
        assert_eq!(Search::new(&q).unwrap().hits("f(x)", 9)[0].replacement.as_deref(), Some("$1"));
        // Over two lines.
        let q = Query { regex: true, ..query(r"a\nb") };
        assert_eq!(places(&q, "xa\nbx"), [(1, 2, 2, 2)]);
        assert!(Search::new(&Query { regex: true, ..query("(") }).is_err());
        assert!(Search::new(&query("")).is_err());
        // An empty match finds nothing, and doesn't hang.
        assert_eq!(places(&Query { regex: true, ..query("x*") }, "abc x"), [(1, 5, 1, 6)]);
    }

    #[test]
    fn file_types() {
        let t = Types::new("*.rs; *.S ;!main.*");
        assert!(t.wants("lib.rs") && t.wants("irq.s") && !t.wants("main.rs") && !t.wants("a.toml"));
        let all = Types::new("");
        assert!(all.wants("Makefile") && Types::new("*.*").wants("Makefile"));
        assert!(matches("a?c*", "abcdef") && !matches("a?c", "ac") && matches("*a*b", "xaxb") && !matches("*.rs", "x.rss"));
    }

    #[test]
    fn searches_folders_but_not_what_tools_made() {
        let d = tempfile::tempdir().unwrap();
        for (path, text) in
            [("src/main.rs", "fn main() {}"), ("target/x.rs", "main"), ("build/game.prg", "main\0"), ("README.md", "the main thing"), ("src/.x.tmp", "main")]
        {
            crate::write_safely(&d.path().join(path), text.as_bytes()).unwrap();
        }
        let s = Search::new(&query("main")).unwrap();
        let all = files(d.path(), &["build"], &s).unwrap();
        assert_eq!(all.iter().map(|(p, _)| p.as_str()).collect::<Vec<_>>(), ["README.md", "src/main.rs"]);
        let found = search(&s, all.into_iter().map(|(p, f)| (p, text_of(&f))));
        assert_eq!((found.searched, found.files.len(), found.more), (2, 2, false));
        assert_eq!(found.files[1].hits[0].text, "fn main() {}");
        // A program is no text.
        assert_eq!(text_of(&d.path().join("build/game.prg")), None);
    }

    #[test]
    fn stops_at_the_most() {
        let s = Search::new(&query("x")).unwrap();
        let text = "x".repeat(MOST_HITS - 1);
        let found = search(&s, [("a".into(), Some(text)), ("b".into(), Some("xx".into())), ("c".into(), Some("x".into()))]);
        assert_eq!(found.files.iter().map(|f| f.hits.len()).sum::<usize>(), MOST_HITS);
        assert!(found.more);
        assert_eq!(found.searched, 3);
    }
}
