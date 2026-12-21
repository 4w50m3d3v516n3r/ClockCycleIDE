//! The example gallery: complete projects in `examples/` that open, build and run in VICE.
//!
//! Each example is a folder `examples/<group>/<name>/` with an `example.toml`, a `README.md` and its German `README.de.md`, its
//! sources and assets, and `picture.png`: what VICE shows after `test.seconds`. `tests/vice.rs`
//! builds every example with the SDK and compares that picture dot for dot.
//!
//! The IDE makes a project from an example as `cargo c64 new` makes one from a template, and then
//! puts the example's files into it: the SDK's own `Cargo.toml` stays, with the example's disk in it.

use std::path::Path;

use cc_project::settings::Expansion;
use serde::Deserialize;

pub mod vice;

include!(concat!(env!("OUT_DIR"), "/files.rs"));

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}: {1}")]
    Setting(String, String),
    #[error("{}", cc_lang::t!("there is no example \"{0}\"", .0))]
    Unknown(String),
    #[error("{0}: {1}")]
    Io(String, std::io::Error),
    #[error("{}", cc_lang::t!("the SDK's Cargo.toml has no line disk-name = \"...\" any more"))]
    NoDiskName,
    #[error("{}", cc_lang::t!("the new project's Cargo.toml has no line debug = 2"))]
    NoDebugLine,
}

pub type Result<T> = std::result::Result<T, Error>;

/// The README in German, beside `README.md`.
const README_DE: &str = "README.de.md";
/// The README's drawings. German ones, where a drawing has words, are in `pictures/de/` under the same name.
pub const PICTURES: &str = "pictures/";

/// The files of `pictures/` that a README shows: `![...](pictures/...)`.
pub fn pictures_of(readme: &str) -> Vec<&str> {
    readme.split("](").skip(1).filter_map(|l| l.split([')', ' ']).next()).filter(|l| l.starts_with(PICTURES)).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Group {
    /// The SDK's basics, one after the other.
    Basics,
    /// Tricks of the demo scene.
    Effects,
    /// Programs with menus, windows, forms and lists: the SDK's `ui`.
    Ui,
}

impl Group {
    fn parse(s: &str) -> Option<Group> {
        [Group::Basics, Group::Effects, Group::Ui].into_iter().find(|g| g.folder() == s)
    }

    /// Its folder in `examples/`.
    pub fn folder(self) -> &'static str {
        match self {
            Group::Basics => "basics",
            Group::Effects => "effects",
            Group::Ui => "ui",
        }
    }
}

/// How the test runs the example.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Test {
    /// Emulated seconds from switching on to the picture.
    pub seconds: f64,
    /// Typed after the program has started (VICE's `-keybuf`; `\n` is RETURN).
    #[serde(default)]
    pub keys: String,
}

/// The disk that the build makes, as `[package.metadata.c64]` of `Cargo.toml` has it.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Disk {
    pub name: String,
    #[serde(default)]
    pub files: Vec<DiskFile>,
    /// Empty disks for these drives too, 9 to 11, each in a 1541 of its own.
    #[serde(default)]
    pub drives: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiskFile {
    /// In the project.
    pub path: String,
    /// On the disk.
    pub name: String,
    /// data, text, prg, seq or usr.
    #[serde(rename = "type")]
    pub kind: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Settings {
    title: String,
    about: String,
    order: u32,
    level: u8,
    disk: Option<Disk>,
    #[serde(default)]
    small: bool,
    /// A RAM expansion in VICE, as `project.toml` gets it.
    #[serde(default)]
    expansion: Expansion,
    /// `false`: `debug = false` in `Cargo.toml`. Debug information leaves the SDK's small build less to shrink.
    #[serde(default = "yes")]
    debug: bool,
    test: Test,
    /// The title and the line about it in German.
    de: German,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct German {
    pub title: String,
    pub about: String,
}

#[derive(Clone, Debug)]
pub struct Example {
    /// The folder's name, also the new project's name.
    pub name: String,
    pub group: Group,
    pub title: String,
    pub about: String,
    /// `title` and `about` in German.
    pub de: German,
    pub order: u32,
    /// 1 easy, 2 harder, 3 for those who know the C64 well.
    pub level: u8,
    /// The build makes a disk too, and VICE starts it.
    pub disk: bool,
    /// Its name and files.
    pub disk_layout: Option<Disk>,
    /// `small = true` in `project.toml`: built without the texts of errors.
    pub small: bool,
    /// The RAM expansion that VICE gets: `expansion` in `project.toml`.
    pub expansion: Expansion,
    /// Built with debug information, as every new project is.
    pub debug: bool,
    pub test: Test,
    /// Path in the example, bytes.
    files: Vec<(String, &'static [u8])>,
}

/// Every example, the basics first, each group in its order.
pub fn all() -> Result<Vec<Example>> {
    let mut found: Vec<Example> = Vec::new();
    for (path, bytes) in FILES {
        let mut parts = path.splitn(3, '/');
        let (Some(group), Some(name), Some(rest)) = (parts.next(), parts.next(), parts.next()) else { continue };
        let Some(group) = Group::parse(group) else { continue };
        if rest == "example.toml" {
            let text = std::str::from_utf8(bytes).map_err(|e| Error::Setting(path.to_string(), e.to_string()))?;
            let s: Settings = toml::from_str(text).map_err(|e| Error::Setting(path.to_string(), e.to_string()))?;
            found.push(Example {
                name: name.to_string(),
                group,
                title: s.title,
                about: s.about,
                de: s.de,
                order: s.order,
                level: s.level,
                disk: s.disk.is_some(),
                disk_layout: s.disk,
                small: s.small,
                expansion: s.expansion,
                debug: s.debug,
                test: s.test,
                files: Vec::new(),
            });
        }
    }
    for e in &mut found {
        let prefix = format!("{}/{}/", e.group.folder(), e.name);
        e.files = FILES.iter().filter_map(|(p, b)| p.strip_prefix(&prefix).map(|p| (p.to_string(), *b))).collect();
    }
    found.sort_by_key(|e| (e.group, e.order));
    Ok(found)
}

fn yes() -> bool {
    true
}

pub fn find(name: &str) -> Result<Example> {
    all()?.into_iter().find(|e| e.name == name).ok_or_else(|| Error::Unknown(name.to_string()))
}

impl Example {
    fn file(&self, name: &str) -> Option<&'static [u8]> {
        self.files.iter().find(|(p, _)| p == name).map(|(_, b)| *b)
    }

    /// What VICE shows, as a PNG of 384 × 272.
    pub fn picture(&self) -> Option<&'static [u8]> {
        self.file("picture.png")
    }

    /// The second SID that a song of the example needs, if one does: VICE must have it.
    pub fn second_sid(&self) -> Option<u16> {
        self.files
            .iter()
            .filter(|(p, _)| p.ends_with(cc_assets::generate::SONG))
            .find_map(|(_, b)| cc_assets::song::Song::read(std::str::from_utf8(b).ok()?).ok()?.second_sid)
    }

    /// The title in the IDE's language.
    pub fn title_shown(&self) -> &str {
        if cc_lang::german() { &self.de.title } else { &self.title }
    }

    /// The line about it in the IDE's language.
    pub fn about_shown(&self) -> &str {
        if cc_lang::german() { &self.de.about } else { &self.about }
    }

    /// `README.md`, or in German `README.de.md`.
    pub fn readme_in(&self, german: bool) -> &'static str {
        self.file(if german { README_DE } else { "README.md" }).and_then(|b| std::str::from_utf8(b).ok()).unwrap_or("")
    }

    /// The README in the IDE's language.
    pub fn readme(&self) -> &'static str {
        self.readme_in(cc_lang::german())
    }

    /// The paths of its files, without the gallery's own. The project gets one `README.md`, in the IDE's language,
    /// and of `pictures/` what it shows.
    pub fn files(&self) -> impl Iterator<Item = (&str, &'static [u8])> {
        let text = self.readme();
        let shown = pictures_of(text);
        self.files
            .iter()
            .filter(move |(p, _)| p != "example.toml" && p != README_DE && (!p.starts_with(PICTURES) || shown.contains(&p.as_str())))
            .map(move |(p, b)| (p.as_str(), if p == "README.md" { text.as_bytes() } else { *b }))
    }

    /// Every file in `pictures/`.
    pub fn diagrams(&self) -> impl Iterator<Item = (&str, &'static [u8])> {
        self.files.iter().filter(|(p, _)| p.starts_with(PICTURES)).map(|(p, b)| (p.as_str(), *b))
    }

    /// Puts the example into a project that `cargo c64 new` has just made.
    pub fn write_into(&self, project: &Path) -> Result<()> {
        let io = |p: &Path| {
            let p = p.display().to_string();
            move |e| Error::Io(p, e)
        };
        // The template's program goes: the example brings its own.
        if self.files().any(|(p, _)| p == "src/main.rs") {
            let main = project.join("src/main.rs");
            std::fs::remove_file(&main).map_err(io(&main))?;
        }
        for (path, bytes) in self.files() {
            let to = project.join(path);
            if let Some(dir) = to.parent() {
                std::fs::create_dir_all(dir).map_err(io(dir))?;
            }
            std::fs::write(&to, bytes).map_err(io(&to))?;
        }
        let manifest = project.join("Cargo.toml");
        let mut text = std::fs::read_to_string(&manifest).map_err(io(&manifest))?;
        if let Some(disk) = &self.disk_layout {
            text = with_disk(&text, disk)?;
        }
        if !self.debug {
            text = without_debug(&text)?;
        }
        std::fs::write(&manifest, text).map_err(io(&manifest))?;
        Ok(())
    }
}

/// The project's `Cargo.toml` with `debug = false`: with `small = true`, the SDK finds less to shrink in a program with
/// debug information, and the program may not fit.
fn without_debug(manifest: &str) -> Result<String> {
    const LINE: &str = "\ndebug = 2\n";
    if !manifest.contains(LINE) {
        return Err(Error::NoDebugLine);
    }
    Ok(manifest.replacen(
        LINE,
        "\n# Off: with debug information the SDK's small build finds less to shrink, and this program\n\
         # doesn't fit any more. The debugger shows no lines of it.\ndebug = false\n",
        1,
    ))
}

/// The SDK's `Cargo.toml` with the disk's name in its line, and the files behind everything.
fn with_disk(manifest: &str, disk: &Disk) -> Result<String> {
    let mut found = false;
    let mut out: Vec<String> = manifest
        .lines()
        .map(|l| {
            if !found && l.trim_start().starts_with("disk-name") {
                found = true;
                format!("disk-name = {:?}", disk.name)
            } else {
                l.to_string()
            }
        })
        .collect();
    if !found {
        return Err(Error::NoDiskName);
    }
    while out.last().is_some_and(|l| l.trim().is_empty()) {
        out.pop();
    }
    for f in &disk.files {
        out.push(String::new());
        out.push("[[package.metadata.c64.files]]".into());
        out.push(format!("path = {:?}", f.path));
        out.push(format!("name = {:?}", f.name));
        out.push(format!("type = {:?}", f.kind));
    }
    for d in &disk.drives {
        out.push(String::new());
        out.push("[[package.metadata.c64.disks]]".into());
        out.push(format!("drive = {d}"));
    }
    Ok(out.join("\n") + "\n")
}

/// A README's Rust is cut out of the example's code, which the VICE test compiles: each of its lines must be
/// there, so it can't say something the program doesn't. Comments may differ; `...` leaves something out.
/// Gives the lines that aren't.
pub fn readme_problems() -> Result<Vec<String>> {
    let code = |line: &str| line.split("//").next().unwrap_or("").trim().to_string();
    let mut wrong = Vec::new();
    for e in all()? {
        let source: String =
            e.files().filter(|(p, _)| p.starts_with("src/") && p.ends_with(".rs")).map(|(_, bytes)| String::from_utf8_lossy(bytes).into_owned()).collect();
        let lines: std::collections::HashSet<String> = source.lines().map(code).collect();
        for (german, file) in [(false, "README.md"), (true, README_DE)] {
            let mut rust = false;
            for line in e.readme_in(german).lines() {
                if line.starts_with("```") {
                    rust = line == "```rust";
                    continue;
                }
                let c = code(line);
                if rust && !c.is_empty() && !c.contains("...") && !lines.contains(&c) {
                    wrong.push(format!("{}/{file}: this line isn't in the program: {c}", e.name));
                }
            }
        }
    }
    Ok(wrong)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_example_is_complete() {
        let all = all().unwrap();
        assert!(all.iter().filter(|e| e.group == Group::Basics).count() >= 1);
        let mut names = std::collections::HashSet::new();
        for e in &all {
            assert!(names.insert(&e.name), "{} twice", e.name);
            assert!(cc_name(&e.name), "{}: a project's name is small letters, digits and -", e.name);
            assert!((1..=3).contains(&e.level), "{}: level", e.name);
            assert!(e.readme_in(false).starts_with("# "), "{}: README.md begins with its title", e.name);
            assert!(e.readme_in(true).starts_with("# "), "{}: README.de.md begins with its title", e.name);
            assert!(e.files().any(|(p, _)| p == "src/main.rs"), "{}: src/main.rs", e.name);
            // The shop writes its first records on two disks, at a 1541's speed.
            assert!(e.test.seconds > 0.5 && e.test.seconds < 200.0, "{}: seconds", e.name);
            let picture = e.picture().unwrap_or_else(|| panic!("{}: picture.png (CC_EXAMPLES_BLESS=1 in tests/vice.rs makes it)", e.name));
            assert_eq!(&picture[1..4], b"PNG", "{}", e.name);
            for f in e.disk_layout.iter().flat_map(|d| &d.files) {
                assert!(e.files().any(|(p, _)| p == f.path), "{}: {} for the disk isn't there", e.name, f.path);
            }
            assert!(e.disk_layout.iter().flat_map(|d| &d.drives).all(|d| (9..=11).contains(d)), "{}: drives are 9 to 11", e.name);
        }
        // In the order of the gallery, and each place once.
        for w in all.windows(2) {
            assert!((w[0].group, w[0].order) < (w[1].group, w[1].order), "{} and {}", w[0].name, w[1].name);
        }
    }

    /// The German README has the English one's headings, code and picture, and links to German READMEs.
    #[test]
    fn every_readme_is_translated() {
        // Heading levels, and each code block's language and code without comments.
        fn outline(text: &str) -> (Vec<usize>, Vec<String>, usize) {
            let (mut headings, mut code, mut fenced) = (Vec::new(), Vec::new(), false);
            for line in text.lines() {
                if line.starts_with("```") {
                    fenced = !fenced;
                    code.push(line.to_string());
                } else if fenced && !code.last().is_some_and(|f| f == "```text") {
                    let c = line.split("//").next().unwrap_or("").trim();
                    if !c.is_empty() {
                        code.push(c.to_string());
                    }
                } else if !fenced && line.starts_with('#') {
                    headings.push(line.bytes().take_while(|&b| b == b'#').count());
                }
            }
            (headings, code, text.matches("](picture.png)").count())
        }
        for e in all().unwrap() {
            let (en, de) = (e.readme_in(false), e.readme_in(true));
            assert!(!de.is_empty(), "{}: README.de.md", e.name);
            assert_eq!(outline(en), outline(de), "{}: README.de.md has README.md's headings, code and picture", e.name);
            assert!(!de.contains("/README.md)"), "{}: README.de.md links to another example's README.de.md", e.name);
            assert_eq!(en.matches("/README.md)").count(), de.matches("/README.de.md)").count(), "{}: the same links", e.name);
        }
    }

    #[test]
    fn a_project_gets_one_readme() {
        for e in all().unwrap() {
            let readmes: Vec<_> = e.files().filter(|(p, _)| p.starts_with("README")).collect();
            assert_eq!(readmes, [("README.md", e.readme().as_bytes())], "{}", e.name);
            let mut shown = pictures_of(e.readme());
            shown.sort_unstable();
            shown.dedup();
            let given: Vec<&str> = e.files().map(|(p, _)| p).filter(|p| p.starts_with(PICTURES)).collect();
            assert_eq!(given, shown, "{}: the project gets the drawings its README shows", e.name);
        }
    }

    /// Each drawing is shown by a README, each one shown is there, and the German README shows the same ones,
    /// from `pictures/de/` where they have words. Each is an SVG that a browser and GitHub show: whole, and
    /// without scripts or anything from elsewhere.
    #[test]
    fn every_drawing_is_shown_and_whole() {
        for e in all().unwrap() {
            let (mut en, de) = (pictures_of(e.readme_in(false)), pictures_of(e.readme_in(true)));
            let mut de_as_en: Vec<String> = de.iter().map(|p| p.replacen("pictures/de/", PICTURES, 1)).collect();
            en.sort_unstable();
            de_as_en.sort_unstable();
            assert_eq!(en, de_as_en, "{}: README.de.md shows README.md's drawings", e.name);
            let files: Vec<(&str, &[u8])> = e.diagrams().collect();
            for p in en.iter().chain(&de) {
                assert!(files.iter().any(|(f, _)| f == p), "{}: {p} isn't there", e.name);
            }
            for (path, bytes) in files {
                assert!(en.contains(&path) || de.contains(&path), "{}: no README shows {path}", e.name);
                assert!(path.ends_with(".svg"), "{}: {path}: drawings are SVG", e.name);
                let text = std::str::from_utf8(bytes).unwrap_or_else(|_| panic!("{}: {path} isn't UTF-8", e.name));
                if let Err(why) = svg_problem(text) {
                    panic!("{}: {path}: {why}", e.name);
                }
            }
        }
    }

    /// What is wrong with an SVG, if anything: its tags must close in order.
    fn svg_problem(text: &str) -> std::result::Result<(), String> {
        let start = text.trim_start();
        let start = if start.starts_with("<?xml") { start[start.find("?>").ok_or("<?xml without ?>")? + 2..].trim_start() } else { start };
        if !start.starts_with("<svg") || !start.contains("xmlns=\"http://www.w3.org/2000/svg\"") || !start[..start.find('>').unwrap_or(0)].contains("viewBox") {
            return Err("it must begin with <svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=...>".into());
        }
        for bad in ["<script", "<foreignObject", "href=\"http", "href='http", "url(http", "@import", "javascript:"] {
            if text.contains(bad) {
                return Err(format!("{bad} isn't allowed"));
            }
        }
        let mut open: Vec<&str> = Vec::new();
        let mut rest = start;
        while let Some(at) = rest.find('<') {
            rest = &rest[at..];
            for (begin, end) in [("<!--", "-->"), ("<![CDATA[", "]]>")] {
                if rest.starts_with(begin) {
                    rest = &rest[rest.find(end).ok_or(format!("{begin} without {end}"))? + end.len()..];
                }
            }
            if !rest.starts_with('<') {
                continue;
            }
            let end = rest.find('>').ok_or("a tag without >")?;
            let tag = &rest[1..end];
            rest = &rest[end + 1..];
            if let Some(name) = tag.strip_prefix('/') {
                let name = name.trim();
                match open.pop() {
                    Some(o) if o == name => {}
                    o => return Err(format!("</{name}> closes {o:?}")),
                }
            } else if !tag.ends_with('/') {
                open.push(tag.split(|c: char| c.is_whitespace()).next().unwrap_or(""));
            }
            if tag.matches('"').count() % 2 == 1 {
                return Err(format!("<{tag}>: a quotation mark too few"));
            }
        }
        if open.is_empty() { Ok(()) } else { Err(format!("{open:?} aren't closed")) }
    }

    #[test]
    fn a_broken_drawing_is_found() {
        let ok = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><!-- <a> --><g><rect x="1"/><text>a &lt; b</text></g></svg>"#;
        assert_eq!(svg_problem(ok), Ok(()));
        assert!(svg_problem(&ok.replace("</g>", "")).is_err());
        assert!(svg_problem(&ok.replace("x=\"1\"", "x=\"1")).is_err());
        assert!(svg_problem(&ok.replace("<g>", "<g><script>x()</script>")).is_err());
        assert!(svg_problem(&ok.replace(" viewBox=\"0 0 10 10\"", "")).is_err());
    }

    #[test]
    fn readme_code_is_the_programs() {
        let wrong = readme_problems().unwrap();
        assert!(wrong.is_empty(), "lines in README.md that the program doesn't have:\n{}", wrong.join("\n"));
    }

    fn cc_name(n: &str) -> bool {
        !n.is_empty() && n.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') && n.as_bytes()[0].is_ascii_lowercase()
    }

    #[test]
    fn an_example_goes_into_a_new_project() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path();
        std::fs::create_dir(p.join("src")).unwrap();
        std::fs::write(p.join("src/main.rs"), "// the template's").unwrap();
        std::fs::write(p.join("Cargo.toml"), "[package]\nname = \"x\"\n\n[package.metadata.c64]\ndisk-name = \"x\"\n\n[workspace]\n\n").unwrap();
        let mut e = all().unwrap().remove(0);
        e.disk_layout = Some(Disk {
            name: "levels".into(),
            files: vec![DiskFile { path: "levels/1.txt".into(), name: "level1".into(), kind: "data".into() }],
            drives: vec![9],
        });
        e.write_into(p).unwrap();
        assert_ne!(std::fs::read_to_string(p.join("src/main.rs")).unwrap(), "// the template's");
        assert!(p.join("README.md").is_file());
        let manifest = std::fs::read_to_string(p.join("Cargo.toml")).unwrap();
        assert_eq!(
            manifest,
            "[package]\nname = \"x\"\n\n[package.metadata.c64]\ndisk-name = \"levels\"\n\n[workspace]\n\n[[package.metadata.c64.files]]\npath = \"levels/1.txt\"\nname = \"level1\"\ntype = \"data\"\n\n[[package.metadata.c64.disks]]\ndrive = 9\n"
        );
        toml::from_str::<toml::Table>(&manifest).unwrap();
    }
}
