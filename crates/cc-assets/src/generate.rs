//! `src/assets.rs`: Rust code made from the files in `assets`. It is part of the project, so the
//! program also builds without the IDE. It uses only the SDK's public API.

use std::fmt::Write;
use std::path::{Path, PathBuf};

use crate::sheet::{Sheet, Sprite};
use crate::{Problem, write_safely};

pub const FOLDER: &str = "assets";
pub const CODE: &str = "src/assets.rs";
pub const SPRITES: &str = ".sprites.ron";

/// The first line: so we know that the file is ours.
const MARK: &str = "// Made by ClockCycleIDE from the files in the folder `assets`. Don't change it: the next build writes it anew.";
const RUNTIME: &str = include_str!("runtime.rs.txt");

/// Something is wrong in one of the project's files. The path counts from its folder, with `/`.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{file}: {problem}")]
pub struct FileProblem {
    pub file: String,
    pub problem: Problem,
}

struct Source {
    module: String,
    file: String,
    sheet: Sheet,
}

/// All shapes with the end of their names in the program, such as `::ships::RUN_SHAPES`.
pub fn shapes(project: &Path) -> Vec<(String, Vec<cc_vic::sprite::Shape>)> {
    let mut files = vec![];
    find(&project.join(FOLDER), "", &mut files);
    let mut all = vec![];
    for (name, path) in files {
        let Some(sheet) = std::fs::read_to_string(path).ok().and_then(|t| Sheet::read(&t).ok()) else { continue };
        for s in sheet.sprites {
            let name = format!("::{}::{}", module(&name), s.name);
            if s.overlay.is_some() {
                all.push((format!("{name}_OVERLAY"), s.frames.iter().map(|f| f.overlay).collect()));
            }
            all.push((format!("{name}_SHAPES"), s.frames.iter().map(|f| f.shape).collect()));
        }
    }
    all
}

/// Brings `src/assets.rs` up to date. true: it has changed.
pub fn update(project: &Path) -> Result<bool, Vec<FileProblem>> {
    let code = project.join(CODE);
    let old = std::fs::read_to_string(&code).ok();
    let ours = old.as_ref().is_some_and(|t| t.starts_with(MARK));
    let mut files = vec![];
    find(&project.join(FOLDER), "", &mut files);
    if files.is_empty() && !ours {
        return Ok(false);
    }
    let problem = |file: &str, text: String| FileProblem { file: file.into(), problem: Problem { line: 1, column: 1, text } };
    if old.is_some() && !ours {
        return Err(vec![problem(
            CODE,
            "the IDE writes the code for the files in `assets` into a file with this name, but this one isn't from the IDE. Give it another name".into(),
        )]);
    }
    let (mut sources, mut problems) = (Vec::<Source>::new(), vec![]);
    for (name, path) in files {
        let file = format!("{FOLDER}/{name}");
        let module = module(&name);
        if let Some(s) = sources.iter().find(|s| s.module == module) {
            problems.push(problem(&file, format!("its name in Rust is `{module}`, and {} has the same one", s.file)));
            continue;
        }
        match std::fs::read_to_string(&path) {
            Ok(t) => match Sheet::read(&t) {
                Ok(sheet) => sources.push(Source { module, file, sheet }),
                Err(p) => problems.push(FileProblem { file, problem: p }),
            },
            Err(e) => problems.push(problem(&file, e.to_string())),
        }
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    let new = write(&sources);
    // Git may have written it with \r\n.
    if old.is_some_and(|o| o.replace("\r\n", "\n") == new) {
        return Ok(false);
    }
    write_safely(&code, new.as_bytes()).map_err(|e| vec![problem(CODE, e.to_string())])?;
    Ok(true)
}

/// All sources in the folder and below, in an order that doesn't depend on the disk.
fn find(dir: &Path, prefix: &str, all: &mut Vec<(String, PathBuf)>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(std::fs::DirEntry::file_name);
    for e in entries {
        let name = format!("{prefix}{}", e.file_name().to_string_lossy());
        match e.file_type() {
            Ok(k) if k.is_dir() => find(&e.path(), &format!("{name}/"), all),
            Ok(k) if k.is_file() && name.ends_with(SPRITES) && !e.file_name().to_string_lossy().starts_with('.') => all.push((name, e.path())),
            _ => {}
        }
    }
}

/// `level 1/Enemies.sprites.ron` -> `level_1_enemies`
fn module(name: &str) -> String {
    let m = crate::to_name(name.strip_suffix(SPRITES).unwrap_or(name)).to_lowercase();
    // Words that mean something in Rust, and what the file itself has.
    const TAKEN: &str = " as async await box break const continue crate do dyn else enum extern false final fn for gen if impl in let loop macro match mod move mut override priv pub ref return self static struct super trait true try type typeof unsafe unsized use virtual where while yield abstract become ";
    if TAKEN.contains(&format!(" {m} ")) { format!("{m}_") } else { m }
}

fn write(sources: &[Source]) -> String {
    let mut t = format!(
        "{MARK}\n// You may use this code under the MIT license or the Apache License 2.0, as you like.\n#![allow(dead_code)]\n#![cfg_attr(rustfmt, rustfmt::skip)]\n\nuse c64::gfx::{{Actor, Shapes}};\nuse c64::vic::{{self, Color, Sprite}};\n\n"
    );
    let w = &mut t;
    // Writing to a String can't fail.
    for s in sources {
        let _ = writeln!(w, "/// From `{}`.\npub mod {} {{", s.file, s.module);
        if !s.sheet.sprites.is_empty() {
            w.push_str("    use super::{Art, Color, Play};\n");
        }
        for x in &s.sheet.sprites {
            sprite(w, x, &s.sheet);
        }
        w.push_str("}\n\n");
    }
    w.push_str(RUNTIME);
    t
}

fn sprite(w: &mut String, s: &Sprite, sheet: &Sheet) {
    let size = match (s.wide, s.tall) {
        (false, false) => "",
        (true, false) => ", twice as wide",
        (false, true) => ", twice as high",
        (true, true) => ", twice as large",
    };
    let n = s.frames.len();
    let frames = if n == 1 { "1 frame".to_string() } else { format!("{n} frames") };
    let _ = writeln!(w, "\n    /// {frames}{size}{}.", if s.overlay.is_some() { ", with an overlay: it takes two sprites" } else { "" });
    let _ = writeln!(w, "    pub static {}: Art = Art {{\n        shapes: &{}_SHAPES,", s.name, s.name);
    let _ = writeln!(w, "        overlay: &{},", if s.overlay.is_some() { format!("{}_OVERLAY", s.name) } else { "[]".into() });
    let _ = writeln!(w, "        color: Color::{:?},\n        overlay_color: Color::{:?},", s.color, s.overlay.unwrap_or_default());
    let multi = if s.multicolor { format!("Some((Color::{:?}, Color::{:?}))", sheet.multicolor0, sheet.multicolor1) } else { "None".into() };
    let _ = writeln!(
        w,
        "        multicolor: {multi},\n        wide: {},\n        tall: {},\n        hold: {},\n        play: Play::{:?},\n    }};",
        s.wide, s.tall, s.hold, s.play
    );
    table(w, &format!("{}_SHAPES", s.name), s.frames.iter().map(|f| &f.shape));
    if s.overlay.is_some() {
        table(w, &format!("{}_OVERLAY", s.name), s.frames.iter().map(|f| &f.overlay));
    }
}

fn table<'a>(w: &mut String, name: &str, all: impl ExactSizeIterator<Item = &'a [u8; 63]>) {
    let _ = writeln!(w, "    pub static {name}: [[u8; 63]; {}] = [", all.len());
    for s in all {
        let bytes: Vec<String> = s.iter().map(|b| format!("0x{b:02X}")).collect();
        let _ = writeln!(w, "        [{}],", bytes.join(", "));
    }
    w.push_str("    ];\n");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sheet::tests::sample;

    #[test]
    fn names_of_modules() {
        assert_eq!(module("sprites.sprites.ron"), "sprites");
        assert_eq!(module("level 1/Enemies.sprites.ron"), "level_1_enemies");
        assert_eq!(module("type.sprites.ron"), "type_");
    }

    #[test]
    fn only_what_has_changed_is_written() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path();
        assert_eq!(update(p), Ok(false), "nothing to do");
        std::fs::create_dir_all(p.join("assets/more")).unwrap();
        std::fs::write(p.join("assets/game.sprites.ron"), sample().write()).unwrap();
        std::fs::write(p.join("assets/more/x.sprites.ron"), Sheet::default().write()).unwrap();
        std::fs::write(p.join("assets/notes.txt"), "mine").unwrap();
        assert_eq!((update(p), update(p)), (Ok(true), Ok(false)));
        let t = std::fs::read_to_string(p.join(CODE)).unwrap();
        assert!(t.contains("pub mod game {") && t.contains("pub mod more_x {"));
        assert!(t.contains("pub static RUN: Art") && t.contains("pub static RUN_OVERLAY: [[u8; 63]; 3]") && !t.contains("BALL_OVERLAY"));
        assert!(t.contains("multicolor: Some((Color::LightRed, Color::Brown))"));
        // Without assets an old one becomes empty, or the program wouldn't compile.
        std::fs::remove_dir_all(p.join("assets")).unwrap();
        assert_eq!(update(p), Ok(true));
        assert!(!std::fs::read_to_string(p.join(CODE)).unwrap().contains("pub mod"));
    }

    #[test]
    fn a_file_of_the_person_stays() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path();
        std::fs::create_dir_all(p.join("src")).unwrap();
        std::fs::create_dir_all(p.join("assets")).unwrap();
        std::fs::write(p.join(CODE), "mine").unwrap();
        assert_eq!(update(p), Ok(false));
        std::fs::write(p.join("assets/a.sprites.ron"), "").unwrap();
        assert_eq!(update(p).unwrap_err()[0].file, CODE);
        assert_eq!(std::fs::read_to_string(p.join(CODE)).unwrap(), "mine");
    }

    #[test]
    fn every_mistake_is_told() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path();
        std::fs::create_dir_all(p.join("assets")).unwrap();
        std::fs::write(p.join("assets/a.sprites.ron"), "(\nx").unwrap();
        std::fs::write(p.join("assets/b-c.sprites.ron"), "").unwrap();
        std::fs::write(p.join("assets/b_c.sprites.ron"), "").unwrap();
        let e = update(p).unwrap_err();
        assert_eq!(e.iter().map(|e| e.file.as_str()).collect::<Vec<_>>(), ["assets/a.sprites.ron", "assets/b_c.sprites.ron"]);
        assert!(!p.join(CODE).exists());
    }
}
