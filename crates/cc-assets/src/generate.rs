//! `src/assets.rs`: Rust code made from the files in `assets`. It is part of the project, so the
//! program also builds without the IDE. It uses only the SDK's public API.

use std::fmt::Write;
use std::path::{Path, PathBuf};

use crate::picture::{Mode, Picture};
use crate::sheet::{Sheet, Sprite};
use crate::song::Song;
use crate::world::World;
use crate::{Problem, write_safely};

pub const FOLDER: &str = "assets";
pub const CODE: &str = "src/assets.rs";
pub const SPRITES: &str = ".sprites.ron";
pub const TILES: &str = ".tiles.ron";
pub const PICTURE: &str = ".picture.ron";
pub const SONG: &str = ".song.ron";
/// The files that become code.
const KINDS: [&str; 4] = [SPRITES, TILES, PICTURE, SONG];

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
    what: What,
}

enum What {
    Sprites(Sheet),
    Tiles(World, crate::world::Blocks),
    /// With the bytes of its file for the SDK; none for PETSCII.
    Picture(Picture, Vec<u8>),
    /// With the player and the song as bytes.
    Song(Song, Vec<u8>),
}

/// All shapes with the end of their names in the program, such as `::ships::RUN_SHAPES`.
pub fn shapes(project: &Path) -> Vec<(String, Vec<cc_vic::sprite::Shape>)> {
    let mut files = vec![];
    find(&project.join(FOLDER), "", &mut files);
    let mut all = vec![];
    for (name, path) in files {
        if !name.ends_with(SPRITES) {
            continue;
        }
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
            cc_lang::t!("the IDE writes the code for the files in `assets` into a file with this name, but this one isn't from the IDE. Give it another name"),
        )]);
    }
    let (mut sources, mut problems) = (Vec::<Source>::new(), vec![]);
    for (name, path) in files {
        let file = format!("{FOLDER}/{name}");
        let module = module(&name);
        if let Some(s) = sources.iter().find(|s| s.module == module) {
            problems.push(problem(&file, cc_lang::t!("its name in Rust is `{module}`, and {} has the same one", s.file)));
            continue;
        }
        let text = match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) => {
                problems.push(problem(&file, e.to_string()));
                continue;
            }
        };
        let what = if name.ends_with(SPRITES) {
            Sheet::read(&text).map(What::Sprites).map_err(|p| vec![p])
        } else if name.ends_with(PICTURE) {
            picture(&text)
        } else if name.ends_with(SONG) {
            song(&text)
        } else {
            tiles(&text)
        };
        match what {
            Ok(what) => sources.push(Source { module, file, what }),
            Err(p) => problems.extend(p.into_iter().map(|p| FileProblem { file: file.clone(), problem: p })),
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

/// The second SID that a song of the project's `assets` needs, if one does: VICE must have it. The first one found, in the
/// order of the files' names; a song that can't be read has none.
pub fn second_sid(project: &Path) -> Option<u16> {
    let mut all = vec![];
    find(&project.join(FOLDER), "", &mut all);
    all.iter().filter(|(name, _)| name.ends_with(SONG)).find_map(|(_, path)| Song::read(&std::fs::read_to_string(path).ok()?).ok()?.second_sid)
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
            Ok(k) if k.is_file() && KINDS.iter().any(|x| name.ends_with(x)) && !e.file_name().to_string_lossy().starts_with('.') => all.push((name, e.path())),
            _ => {}
        }
    }
}

/// `level 1/Enemies.sprites.ron` -> `level_1_enemies`
fn module(name: &str) -> String {
    let stem = KINDS.iter().find_map(|k| name.strip_suffix(k)).unwrap_or(name);
    let m = crate::to_name(stem).to_lowercase();
    // Words that mean something in Rust, and what the file itself has.
    const TAKEN: &str = " as async await box break const continue crate do dyn else enum extern false final fn for gen if impl in let loop macro match mod move mut override priv pub ref return self static struct super trait true try type typeof unsafe unsized use virtual where while yield abstract become ";
    if TAKEN.contains(&format!(" {m} ")) { format!("{m}_") } else { m }
}

fn write(sources: &[Source]) -> String {
    let mut t = format!(
        "{MARK}\n// You may use this code under the MIT license or the Apache License 2.0, as you like.\n#![allow(dead_code)]\n#![cfg_attr(rustfmt, rustfmt::skip)]\n\nuse c64::color_ram;\nuse c64::fx;\nuse c64::gfx::{{self, Actor, Characters, Picture, Shapes}};\nuse c64::irq;\nuse c64::mem::{{self, VideoLayout}};\nuse c64::sound::{{self, SidTune}};\nuse c64::tiles::{{Map, Tiles, View}};\nuse c64::vic::{{self, Color, Sprite}};\n\n"
    );
    let w = &mut t;
    // Writing to a String can't fail.
    for s in sources {
        let _ = writeln!(w, "/// From `{}`.\npub mod {} {{", s.file, s.module);
        match &s.what {
            What::Sprites(sheet) => {
                if !sheet.sprites.is_empty() {
                    w.push_str("    use super::{Art, Color, Play};\n");
                }
                for x in &sheet.sprites {
                    sprite(w, x, sheet);
                }
            }
            What::Tiles(world, blocks) => level(w, world, blocks),
            What::Picture(p, file) => picture_code(w, p, file),
            What::Song(song, file) => song_code(w, song, file),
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
        "        multicolor: {multi},\n        wide: {},\n        tall: {},\n        hold: {},\n        holds: &[{}],\n        play: Play::{:?},\n    }};",
        s.wide,
        s.tall,
        s.hold,
        // Only when a frame has its own.
        if s.frames.iter().any(|f| f.hold.is_some()) {
            s.frames.iter().map(|f| f.hold.unwrap_or(s.hold).to_string()).collect::<Vec<_>>().join(", ")
        } else {
            String::new()
        },
        s.play
    );
    table(w, &format!("{}_SHAPES", s.name), s.frames.iter().map(|f| &f.shape));
    if s.overlay.is_some() {
        table(w, &format!("{}_OVERLAY", s.name), s.frames.iter().map(|f| &f.overlay));
    }
}

/// A file of tiles, and what the C64 makes of it. The mistakes have the line of the tile.
fn tiles(text: &str) -> Result<What, Vec<Problem>> {
    let world = World::read(text).map_err(|p| vec![p])?;
    let blocks = world.blocks().map_err(|rules| {
        let line = |name: &str| text.lines().position(|l| l.contains(&format!("\"{name}\""))).map_or(1, |i| i + 1);
        rules.into_iter().map(|r| Problem { line: r.tile.map_or(1, |t| line(&world.tiles[t].name)), column: 1, text: r.text }).collect::<Vec<_>>()
    })?;
    Ok(What::Tiles(world, blocks))
}

/// A picture, and the bytes the SDK shows. Fields with too many colours stop the build, at their row.
fn picture(text: &str) -> Result<What, Vec<Problem>> {
    let p = Picture::read(text).map_err(|p| vec![p])?;
    // IFLI: the SDK can't show it yet (its fx has FLI and AFLI). Export makes it a program of its own.
    if matches!(p.mode, Mode::Petscii | Mode::Ifli) {
        return Ok(What::Picture(p, vec![]));
    }
    let file = match p.mode.chars() {
        Some(_) => p.char_bytes().map(|_| vec![]),
        None => p.c64_file(),
    };
    match file {
        Ok(file) => Ok(What::Picture(p, file)),
        Err(bad) => {
            let first = text.lines().position(|l| l.contains("rows:")).map_or(1, |i| i + 2);
            let cell = bad[0];
            let (column, row) = (cell % cc_vic::bitmap::COLUMNS, cell / cc_vic::bitmap::COLUMNS);
            let text = if let Some(k) = p.mode.chars() {
                let fields = if bad.len() == 1 { cc_lang::t!("1 field has") } else { cc_lang::t!("{} fields have", bad.len()) };
                cc_lang::t!(
                    "{fields} colors that the C64 can't show there, or shapes for which its set of {} characters has no more room, the first in column {column}, row {row} (counted from 0). The image editor's Fix Colors makes them right",
                    k.most()
                )
            } else if p.mode.fli().is_some() {
                let pieces = if bad.len() == 1 { cc_lang::t!("1 piece of a line has") } else { cc_lang::t!("{} pieces of lines have", bad.len()) };
                cc_lang::t!(
                    "{pieces} colors that the C64 can't show there, the first in column {column} of line {row} (counted from 0). The image editor's Fix Colors makes them right"
                )
            } else {
                let fields = if bad.len() == 1 { cc_lang::t!("1 field has") } else { cc_lang::t!("{} fields have", bad.len()) };
                cc_lang::t!(
                    "{fields} more colors than the C64 can show there, the first in column {column}, row {row} (counted from 0). The image editor's Fix Colors makes them right"
                )
            };
            Err(vec![Problem { line: first + row * p.mode.clash_height(), column: 1, text }])
        }
    }
}

/// A song and its player, for $A000.
fn song(text: &str) -> Result<What, Vec<Problem>> {
    let song = Song::read(text).map_err(|p| vec![p])?;
    let wrong = |e| vec![Problem { line: 1, column: 1, text: e }];
    // Multispeed needs the PSID's header: with it the SDK keeps the timer that the player's init sets.
    let file = if song.speed > 1 {
        song.psid_for_program().map_err(wrong)?
    } else {
        let c = song.compile(None).map_err(wrong)?;
        crate::song::ADDRESS.to_le_bytes().iter().chain(&c.bytes).copied().collect()
    };
    Ok(What::Song(song, file))
}

fn song_code(w: &mut String, song: &Song, file: &[u8]) {
    // Names with _ can't be those of tunes and effects.
    if song.speed > 1 {
        let _ = writeln!(w, "    /// The player and the music for ${:04X}, called {} times a frame: a SID file.", crate::song::ADDRESS, song.speed);
        w.push_str("    static _PLAYER: super::SidTune = super::SidTune::new(&_BYTES);\n");
    } else {
        let _ = writeln!(w, "    /// The player and the music, a program for ${:04X}.", crate::song::ADDRESS);
        w.push_str("    static _PLAYER: super::SidTune = super::SidTune::from_prg(&_BYTES);\n");
    }
    for (n, t) in song.tunes.iter().enumerate() {
        let _ = writeln!(w, "    pub static {}: super::Song = super::Song {{ tune: &_PLAYER, number: {} }};", t.name, n + 1);
    }
    for (n, e) in song.effects.iter().enumerate() {
        let _ = writeln!(
            w,
            "    /// On voice {}.\n    pub static {}: super::SoundEffect = super::SoundEffect {{ tune: &_PLAYER, number: {} }};",
            e.voice,
            e.name,
            n + 1
        );
    }
    let _ = writeln!(w, "    static _BYTES: [u8; {}] = [", file.len());
    for row in file.chunks(40) {
        let _ = writeln!(w, "        {},", row.iter().map(|b| format!("0x{b:02X}")).collect::<Vec<_>>().join(", "));
    }
    w.push_str("    ];\n");
}

fn picture_code(w: &mut String, p: &Picture, file: &[u8]) {
    let bytes = |w: &mut String, name: &str, all: &[u8]| {
        let _ = writeln!(w, "    static {name}: [u8; {}] = [", all.len());
        for row in all.chunks(40) {
            let _ = writeln!(w, "        {},", row.iter().map(|b| format!("0x{b:02X}")).collect::<Vec<_>>().join(", "));
        }
        w.push_str("    ];\n");
    };
    match p.mode {
        Mode::Petscii => {
            let set = if p.lower { "small letters and capitals" } else { "capitals and graphics" };
            let _ = writeln!(
                w,
                "\n    /// 40 x 25 characters of the C64's own set with {set}.\n    pub static PICTURE: super::Petscii = super::Petscii {{ codes: &CODES, colors: &COLORS, background: super::Color::{:?}, border: super::Color::{:?}, lower: {} }};",
                p.background, p.border, p.lower
            );
            bytes(w, "CODES", &p.dots);
            bytes(w, "COLORS", &p.colors);
        }
        Mode::Ifli => {
            let _ = writeln!(w, "\n    // IFLI: the SDK can't show it yet, so there is no PICTURE. Image > Export makes it a program of its own.");
        }
        Mode::Fli | Mode::Afli => {
            let what = if p.mode == Mode::Fli {
                "FLI, 160 x 200 dots with colors for every line: an FLI Graph 2.2 file"
            } else {
                "AFLI, 320 x 200 dots with colors for every line: an AFLI-editor file"
            };
            let _ = writeln!(
                w,
                "\n    /// {what}. The program needs `c64::main!(start, stack_top = 0xC000)`.\n    pub static PICTURE: super::FliPicture = super::FliPicture {{ picture: super::fx::Fli::new(&FILE), border: super::Color::{:?} }};",
                p.border
            );
            bytes(w, "FILE", file);
        }
        Mode::Characters | Mode::MulticolorCharacters | Mode::Ecm => {
            let e = p.char_bytes().expect("picture() checked it");
            let (what, mode) = match p.mode {
                Mode::Characters => ("Characters of its own, 320 x 200 dots", "Text"),
                Mode::MulticolorCharacters => ("Multicolor characters of its own, 160 x 200 dots", "MulticolorText"),
                _ => ("Characters of its own on four backgrounds (ECM), 320 x 200 dots", "ExtendedColorText"),
            };
            let shared: Vec<String> =
                (0..3).map(|i| format!("super::Color::{:?}", cc_vic::Color::from_nibble(p.shared.get(i).copied().unwrap_or(0)))).collect();
            let _ = writeln!(
                w,
                "\n    /// {what}: {} characters.\n    pub static PICTURE: super::CharPicture = super::CharPicture {{ set: &SET, codes: &CODES, colors: &COLORS, kind: super::vic::Mode::{mode}, background: super::Color::{:?}, shared: [{}], border: super::Color::{:?} }};",
                e.set.len() / 8,
                p.background,
                shared.join(", "),
                p.border
            );
            bytes(w, "SET", &e.set);
            bytes(w, "CODES", &e.screen);
            bytes(w, "COLORS", &e.colors);
        }
        mode => {
            let what = if mode == Mode::Hires { "Hires, 320 x 200 dots: an Art Studio file" } else { "Multicolor, 160 x 200 dots: a Koala file" };
            let _ = writeln!(
                w,
                "\n    /// {what}.\n    pub static PICTURE: super::Bitmap = super::Bitmap {{ picture: super::Picture::new(&FILE), border: super::Color::{:?} }};",
                p.border
            );
            bytes(w, "FILE", file);
        }
    }
}

/// `BIG_BOSS` -> `BigBoss`
fn type_name(name: &str) -> String {
    name.split('_').filter(|p| !p.is_empty()).map(|p| p[..1].to_string() + &p[1..].to_lowercase()).collect()
}

/// Names in the module of a file of tiles: each map, its objects of each kind (`CAVE_ENEMY`), a
/// struct for each kind (`Enemy`), the module `flags`; the rest is in the module `made`.
fn level(w: &mut String, world: &World, blocks: &crate::world::Blocks) {
    let n = blocks.blocks.len();
    if !world.flags.is_empty() {
        w.push_str("\n    /// The flags of the characters, for `flags_at`.\n    pub mod flags {\n");
        for (i, f) in world.flags.iter().enumerate() {
            let _ = writeln!(w, "        pub const {f}: u8 = 0x{:02X};", 1 << i);
        }
        w.push_str("    }\n");
    }
    for k in &world.kinds {
        let fields: Vec<String> = k
            .fields
            .iter()
            .map(|f| {
                let t = match f.kind {
                    crate::world::FieldKind::U8 => "u8",
                    crate::world::FieldKind::U16 => "u16",
                    crate::world::FieldKind::Bool => "bool",
                };
                format!(", pub {}: {t}", f.name)
            })
            .collect();
        let _ = writeln!(
            w,
            "\n    /// Objects of the kind {}. `x` and `y` in dots from the map's top left corner.\n    #[derive(Clone, Copy, Debug, PartialEq, Eq)]\n    pub struct {} {{ pub x: u16, pub y: u16{} }}",
            k.name,
            type_name(&k.name),
            fields.join("")
        );
    }
    for (m, cells) in world.maps.iter().zip(&blocks.maps) {
        let (wd, ht) = (cells[0].len(), cells.len());
        let _ = writeln!(
            w,
            "\n    /// {} x {} tiles, {} x {} dots.\n    pub static {}: super::Level<{n}> = super::Level {{ look: &made::LOOK, tiles: &made::TILES, flags: &made::FLAGS, map: super::Map::new(&made::{}) }};",
            m.width,
            m.height,
            wd * 16,
            ht * 16,
            m.name,
            m.name
        );
        for k in &world.kinds {
            let mine: Vec<String> = m
                .objects
                .iter()
                .filter(|o| o.kind == k.name)
                .map(|o| {
                    let values: Vec<String> = k
                        .fields
                        .iter()
                        .zip(&o.values)
                        .map(|(f, v)| if f.kind == crate::world::FieldKind::Bool { format!(", {}: {}", f.name, *v != 0) } else { format!(", {}: {v}", f.name) })
                        .collect();
                    format!("        {} {{ x: {}, y: {}{} }},\n", type_name(&k.name), o.x, o.y, values.join(""))
                })
                .collect();
            let _ = writeln!(w, "    pub static {}_{}: [{}; {}] = [\n{}    ];", m.name, k.name, type_name(&k.name), mine.len(), mine.join(""));
        }
    }
    w.push_str("\n    mod made {\n        use super::super::{Color, Look, Tiles};\n        use c64::tiles::Tile;\n\n");
    let multi = world.characters.iter().any(|c| c.multicolor);
    let multi = if multi { format!("Some((Color::{:?}, Color::{:?}))", world.multicolor0, world.multicolor1) } else { "None".into() };
    let _ = writeln!(w, "        pub static LOOK: Look = Look {{ characters: &CHARACTERS, background: Color::{:?}, multicolor: {multi} }};", world.background);
    let _ = writeln!(w, "        static CHARACTERS: [u8; {}] = [", world.characters.len() * 8);
    for (i, c) in world.characters.iter().enumerate() {
        let bytes: Vec<String> = c.dots.iter().map(|b| format!("0x{b:02X}")).collect();
        let _ = writeln!(w, "            {}, // {i:02X}", bytes.join(", "));
    }
    w.push_str("        ];\n");
    let _ = writeln!(w, "        /// Blocks of 2 x 2 characters: the tiles of the SDK.\n        pub static TILES: Tiles<{n}> = Tiles::new([");
    for (chars, color) in &blocks.blocks {
        let _ =
            writeln!(w, "            Tile::new([{}, {}, {}, {}], Color::{:?}),", chars[0], chars[1], chars[2], chars[3], cc_vic::Color::from_nibble(*color));
    }
    w.push_str("        ]);\n");
    let _ = writeln!(w, "        /// The flags of each block's characters.\n        pub static FLAGS: [[u8; 4]; {n}] = [");
    for (chars, _) in &blocks.blocks {
        let f = chars.map(|c| world.characters[c as usize].flags);
        let _ = writeln!(w, "            [{}, {}, {}, {}],", f[0], f[1], f[2], f[3]);
    }
    w.push_str("        ];\n");
    for (m, cells) in world.maps.iter().zip(&blocks.maps) {
        let _ = writeln!(w, "        pub static {}: [[u8; {}]; {}] = [", m.name, cells[0].len(), cells.len());
        for row in cells {
            let _ = writeln!(w, "            [{}],", row.iter().map(u8::to_string).collect::<Vec<_>>().join(", "));
        }
        w.push_str("        ];\n");
    }
    w.push_str("    }\n");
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
    fn maps_become_code() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path();
        std::fs::create_dir_all(p.join("assets")).unwrap();
        std::fs::write(p.join("assets/world.tiles.ron"), crate::world::tests::sample().write()).unwrap();
        assert_eq!(update(p), Ok(true));
        let t = std::fs::read_to_string(p.join(CODE)).unwrap();
        assert!(t.contains("pub mod world {"), "{t}");
        assert!(t.contains("        pub const LADDER: u8 = 0x02;"));
        assert!(t.contains("    pub struct Enemy { pub x: u16, pub y: u16, pub speed: u8, pub boss: bool }"));
        assert!(t.contains("    /// 5 x 3 tiles, 160 x 48 dots.\n    pub static CAVE: super::Level<3> = super::Level { look: &made::LOOK, tiles: &made::TILES, flags: &made::FLAGS, map: super::Map::new(&made::CAVE) };"));
        assert!(t.contains("    pub static CAVE_ENEMY: [Enemy; 1] = [\n        Enemy { x: 40, y: 16, speed: 3, boss: true },\n    ];"));
        assert!(t.contains("    pub static HALL_ENEMY: [Enemy; 0] = [\n    ];"));
        assert!(t.contains("multicolor: Some((Color::DarkGray, Color::LightGray))"));
        assert!(t.contains("            Tile::new([2, 2, 2, 2], Color::LightGreen),"));
        assert!(t.contains("            [3, 3, 3, 3],"));
        assert!(
            t.contains("        pub static CAVE: [[u8; 10]; 3] = [\n            [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],\n            [0, 0, 0, 0, 1, 2, 0, 0, 0, 0],")
        );
        assert_eq!(type_name("BIG_BOSS_2"), "BigBoss2");

        // What the C64 can't show stops the build, at the tile.
        let mut w = crate::world::tests::sample();
        w.tiles[1].characters[2] = 1;
        std::fs::write(p.join("assets/world.tiles.ron"), w.write()).unwrap();
        let e = update(p).unwrap_err();
        let line = w.write().lines().position(|l| l.contains("\"WALL\"")).unwrap() + 1;
        assert_eq!((e[0].file.as_str(), e[0].problem.line), ("assets/world.tiles.ron", line));
    }

    #[test]
    fn songs_become_code() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path();
        std::fs::create_dir_all(p.join("assets")).unwrap();
        std::fs::write(p.join("assets/music.song.ron"), Song::new().write()).unwrap();
        assert_eq!(second_sid(p), None);
        assert!(update(p).unwrap());
        let t = std::fs::read_to_string(p.join(CODE)).unwrap();
        assert!(t.contains("pub mod music {"), "{t}");
        assert!(t.contains("    static _PLAYER: super::SidTune = super::SidTune::from_prg(&_BYTES);"));
        assert!(t.contains("    pub static TITLE: super::Song = super::Song { tune: &_PLAYER, number: 1 };"));
        assert!(t.contains("    pub static COIN: super::SoundEffect = super::SoundEffect { tune: &_PLAYER, number: 1 };"));
        assert!(t.contains("        0x00, 0xA0, 0x4C, 0x19, 0xA0,"), "the load address, then the player");
        // The player's place for requests is where the runtime looks.
        assert_eq!(Song::new().compile(None).unwrap().label("req_fx"), 0xA009);
        assert!(RUNTIME.contains("const REQUEST: u16 = 0xA009;"));
        // A mistake in the song stops the build, at its line.
        let text = Song::new().write().replacen("tempo: 6", "tempo: 0", 1);
        std::fs::write(p.join("assets/music.song.ron"), &text).unwrap();
        let e = update(p).unwrap_err();
        assert_eq!(e[0].problem.line, text.lines().position(|l| l.contains("\"TITLE\"")).unwrap() + 1, "{e:?}");
    }

    #[test]
    fn pictures_become_code() {
        use crate::picture::tests::sample;
        let d = tempfile::tempdir().unwrap();
        let p = d.path();
        std::fs::create_dir_all(p.join("assets")).unwrap();
        std::fs::write(p.join("assets/title.picture.ron"), sample(Mode::Multicolor).write()).unwrap();
        std::fs::write(p.join("assets/logo.picture.ron"), sample(Mode::Petscii).write()).unwrap();
        assert_eq!(update(p), Ok(true));
        let t = std::fs::read_to_string(p.join(CODE)).unwrap();
        assert!(t.contains("pub mod title {") && t.contains("pub mod logo {"), "{t}");
        assert!(t.contains("    pub static PICTURE: super::Bitmap = super::Bitmap { picture: super::Picture::new(&FILE), border: super::Color::Black };"));
        assert!(t.contains("    static FILE: [u8; 10003] = [\n        0x00, 0x60, "));
        assert!(
            t.contains("super::Petscii { codes: &CODES, colors: &COLORS, background: super::Color::Blue, border: super::Color::LightBlue, lower: false };")
        );
        assert!(t.contains("    static COLORS: [u8; 1000] = ["));

        // Too many colours stop the build, at the row of the first field.
        let mut bad = sample(Mode::Hires);
        bad.dots[3 * 8 * 320 + 9 * 8..][..3].copy_from_slice(&[4, 5, 6]);
        let text = bad.write();
        std::fs::write(p.join("assets/title.picture.ron"), &text).unwrap();
        let e = update(p).unwrap_err();
        let first = text.lines().position(|l| l.contains("rows:")).unwrap() + 2;
        assert_eq!(
            (e[0].problem.line, e[0].problem.text.contains("1 field has more colors than the C64 can show there, the first in column 9, row 3")),
            (first + 24, true),
            "{e:?}"
        );

        // Characters: their set, the codes and the colours; too many shapes stop the build.
        std::fs::write(p.join("assets/title.picture.ron"), sample(Mode::MulticolorCharacters).write()).unwrap();
        assert_eq!(update(p), Ok(true));
        let t = std::fs::read_to_string(p.join(CODE)).unwrap();
        assert!(
            t.contains("super::CharPicture { set: &SET, codes: &CODES, colors: &COLORS, kind: super::vic::Mode::MulticolorText, background: super::Color::Black, shared: [super::Color::Gray, super::Color::LightGray, super::Color::Black], border: super::Color::Black };"),
            "{t}"
        );
        assert!(t.contains("    static CODES: [u8; 1000] = [") && t.contains("    static SET: [u8; "));
        let mut bad = sample(Mode::Ecm);
        let mut seed = 7_u32;
        for d in bad.dots.iter_mut() {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            *d = (seed >> 16 & 1) as u8;
        }
        std::fs::write(p.join("assets/title.picture.ron"), bad.write()).unwrap();
        let e = update(p).unwrap_err();
        assert!(e[0].problem.text.contains("its set of 64 characters has no more room"), "{e:?}");

        // FLI: the SDK's fx::Fli with an FLI Graph file; a wrong piece is found at its line.
        std::fs::write(p.join("assets/title.picture.ron"), sample(Mode::Fli).write()).unwrap();
        std::fs::write(p.join("assets/sharp.picture.ron"), sample(Mode::Afli).write()).unwrap();
        assert_eq!(update(p), Ok(true));
        let t = std::fs::read_to_string(p.join(CODE)).unwrap();
        assert!(t.contains("pub static PICTURE: super::FliPicture = super::FliPicture { picture: super::fx::Fli::new(&FILE), border: super::Color::Black };"));
        assert!(t.contains("    static FILE: [u8; 17474] = [\n        0x00, 0x3B, ") && t.contains("    static FILE: [u8; 16386] = [\n        0x00, 0x40, "));
        let mut bad = sample(Mode::Fli);
        bad.dots[37 * 160 + 21] = 3;
        bad.dots[37 * 160 + 22] = 4;
        // Three of its own are allowed (two of the line, the colour RAM's): a fourth isn't.
        bad.dots[37 * 160 + 23] = 5;
        let text = bad.write();
        std::fs::write(p.join("assets/title.picture.ron"), &text).unwrap();
        let e = update(p).unwrap_err();
        let first = text.lines().position(|l| l.contains("rows:")).unwrap() + 2;
        assert_eq!(
            (e[0].problem.line, e[0].problem.text.contains("1 piece of a line has colors that the C64 can't show there, the first in column 5 of line 37")),
            (first + 37, true),
            "{e:?}"
        );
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
