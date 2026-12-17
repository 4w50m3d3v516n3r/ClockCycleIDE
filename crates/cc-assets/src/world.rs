//! `*.tiles.ron`: a world of characters, tiles made of them, and maps made of tiles, with the
//! objects that live in them. Several maps share the characters and tiles.
//!
//! The SDK scrolls maps of tiles of 2 x 2 characters with one colour each (`c64::tiles`). Tiles
//! here can be bigger, as long as their sides are even: then each of their 2 x 2 blocks becomes
//! one of the SDK's tiles, and the colour belongs to a block. [`World::rules`] says what doesn't
//! fit the C64.

use std::collections::BTreeMap;
use std::fmt::Write;

use cc_vic::Color;
use serde::{Deserialize, Serialize};

use crate::{Problem, is_name};

/// A file with a higher number comes from a newer IDE.
pub const FORMAT: u32 = 1;
/// The C64 has 256 characters at a time.
pub const CHARACTERS: usize = 256;
pub const TILES: usize = 256;
/// One byte of flags for each character.
pub const FLAGS: usize = 8;
/// Tiles have 2 to 8 characters on each side, an even number.
pub const MOST_SIDE: u8 = 8;
/// The SDK's maps have up to 255 tiles of 2 x 2 characters on each side.
pub const MOST_BLOCKS: usize = 255;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct World {
    pub background: Color,
    /// For multicolour characters: the same everywhere on the screen.
    pub multicolor0: Color,
    pub multicolor1: Color,
    /// Names of the flags, such as `SOLID`: bit 0 is the first one.
    pub flags: Vec<String>,
    pub characters: Vec<Character>,
    /// In characters.
    pub tile_width: u8,
    pub tile_height: u8,
    pub tiles: Vec<Tile>,
    pub kinds: Vec<Kind>,
    pub maps: Vec<Map>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Character {
    /// 8 rows. In multicolour two bits are one dot that is twice as wide.
    pub dots: [u8; 8],
    pub multicolor: bool,
    pub flags: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tile {
    pub name: String,
    /// Row by row.
    pub characters: Vec<u8>,
    /// One for each block of 2 x 2 characters, row by row.
    pub colors: Vec<Color>,
}

/// A kind of objects in maps: enemies, things to collect, places where something happens.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kind {
    pub name: String,
    pub fields: Vec<Field>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Field {
    /// As in Rust: `speed`.
    pub name: String,
    #[serde(rename = "type")]
    pub kind: FieldKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FieldKind {
    U8,
    U16,
    Bool,
}

impl FieldKind {
    pub fn most(self) -> u16 {
        match self {
            FieldKind::U8 => 255,
            FieldKind::U16 => u16::MAX,
            FieldKind::Bool => 1,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Map {
    pub name: String,
    /// In tiles.
    pub width: u16,
    pub height: u16,
    /// Row by row: the number of a tile.
    pub cells: Vec<u8>,
    pub objects: Vec<Object>,
}

/// `x` and `y` in dots from the map's upper left corner. `values` in the order of the kind's
/// fields.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Object {
    pub kind: String,
    pub x: u16,
    pub y: u16,
    pub values: Vec<u16>,
}

impl Tile {
    pub fn new(name: String, width: u8, height: u8) -> Tile {
        Tile { name, characters: vec![0; width as usize * height as usize], colors: vec![Color::LightGray; blocks(width, height)] }
    }
}

impl Map {
    pub fn new(name: String, width: u16, height: u16) -> Map {
        Map { name, width, height, cells: vec![0; width as usize * height as usize], objects: vec![] }
    }

    pub fn at(&self, x: u16, y: u16) -> u8 {
        self.cells[y as usize * self.width as usize + x as usize]
    }
}

fn blocks(width: u8, height: u8) -> usize {
    (width as usize / 2) * (height as usize / 2)
}

impl Default for World {
    /// Everything that is needed to begin drawing: an empty character, an empty tile, a map of one
    /// screen.
    fn default() -> World {
        World {
            background: Color::Black,
            multicolor0: Color::DarkGray,
            multicolor1: Color::LightGray,
            flags: vec!["SOLID".into()],
            characters: vec![Character::default()],
            tile_width: 2,
            tile_height: 2,
            tiles: vec![Tile::new("EMPTY".into(), 2, 2)],
            kinds: vec![],
            maps: vec![Map::new("LEVEL_1".into(), 20, 12)],
        }
    }
}

/// Something that the C64 can't show as it is drawn. It doesn't stop the editor, but the build.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Rule {
    /// The tile, and the block in it, row by row; or none.
    pub tile: Option<usize>,
    pub block: Option<usize>,
    pub text: String,
}

impl World {
    /// The characters of a block, and whether all are multicolour, none, or some.
    fn block(&self, t: &Tile, b: usize) -> [u8; 4] {
        let per_row = self.tile_width as usize / 2;
        let (x, y) = (b % per_row * 2, b / per_row * 2);
        let w = self.tile_width as usize;
        [t.characters[y * w + x], t.characters[y * w + x + 1], t.characters[(y + 1) * w + x], t.characters[(y + 1) * w + x + 1]]
    }

    /// Is a block multicolour? None: some of its characters are, others not.
    pub fn block_multicolor(&self, t: &Tile, b: usize) -> Option<bool> {
        let all = self.block(t, b).map(|c| self.characters.get(c as usize).is_some_and(|c| c.multicolor));
        if all.iter().all(|m| *m == all[0]) { Some(all[0]) } else { None }
    }

    /// What can't be shown so.
    pub fn rules(&self) -> Vec<Rule> {
        let mut found = vec![];
        for (i, t) in self.tiles.iter().enumerate() {
            for (b, color) in t.colors.iter().enumerate() {
                let rule = |text: String| Rule { tile: Some(i), block: Some(b), text: format!("{}: {text}", t.name) };
                match self.block_multicolor(t, b) {
                    None => found.push(rule(cc_lang::t!(
                        "in a block of 2 x 2 characters all are multicolor or none: the C64 has one color for them, and it says that, too"
                    ))),
                    Some(true) if *color as u8 >= 8 => {
                        found.push(rule(cc_lang::t!("multicolor characters can have the first 8 colors, Black to Yellow, and not {}", color.name())))
                    }
                    _ => {}
                }
            }
        }
        found
    }
}

/// What the SDK scrolls: tiles of 2 x 2 characters with one colour each, and maps of them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Blocks {
    /// The characters (top left, top right, bottom left, bottom right) and the value for the
    /// colour RAM: 8 more for multicolour.
    pub blocks: Vec<([u8; 4], u8)>,
    /// For each map: rows of blocks.
    pub maps: Vec<Vec<Vec<u8>>>,
}

impl World {
    /// The blocks of each tile, as numbers of the SDK's tiles, row by row. Only tiles that are on a
    /// map count, and each different block once. Err: what doesn't fit.
    pub fn blocks(&self) -> Result<Blocks, Vec<Rule>> {
        let rules = self.rules();
        if !rules.is_empty() {
            return Err(rules);
        }
        let used: Vec<bool> = (0..self.tiles.len()).map(|i| self.maps.iter().any(|m| m.cells.contains(&(i as u8)))).collect();
        let mut blocks: Vec<([u8; 4], u8)> = vec![];
        let mut of_tile: Vec<Vec<u8>> = vec![];
        let mut too_many = None;
        for (i, t) in self.tiles.iter().enumerate() {
            let mut mine = vec![];
            for (b, color) in t.colors.iter().enumerate().filter(|_| used[i]) {
                let multi = self.block_multicolor(t, b) == Some(true);
                let block = (self.block(t, b), *color as u8 | if multi { 8 } else { 0 });
                let n = blocks.iter().position(|x| *x == block).unwrap_or_else(|| {
                    blocks.push(block);
                    blocks.len() - 1
                });
                if n >= TILES {
                    too_many.get_or_insert(i);
                }
                mine.push(n as u8);
            }
            of_tile.push(mine);
        }
        if let Some(i) = too_many {
            return Err(vec![Rule {
                tile: Some(i),
                block: None,
                text: cc_lang::t!(
                    "{}: the maps have {} different blocks of 2 x 2 characters, and the C64 can scroll {TILES}. Here it was too many; tiles that are alike can share blocks",
                    self.tiles[i].name,
                    blocks.len()
                ),
            }]);
        }
        let (across, down) = (self.tile_width as usize / 2, self.tile_height as usize / 2);
        let maps = self
            .maps
            .iter()
            .map(|m| {
                (0..m.height as usize * down)
                    .map(|row| {
                        (0..m.width as usize * across)
                            .map(|column| {
                                let tile = m.at((column / across) as u16, (row / down) as u16) as usize;
                                of_tile[tile][row % down * across + column % across]
                            })
                            .collect()
                    })
                    .collect()
            })
            .collect();
        Ok(Blocks { blocks, maps })
    }
}

// --- as it is in the file

#[derive(Deserialize)]
struct Head {
    format: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    #[allow(dead_code)]
    format: u32,
    background: Color,
    multicolor0: Color,
    multicolor1: Color,
    #[serde(default)]
    flags: Vec<String>,
    characters: Vec<FileCharacter>,
    tile_width: u8,
    tile_height: u8,
    tiles: Vec<FileTile>,
    #[serde(default)]
    kinds: Vec<Kind>,
    maps: Vec<FileMap>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileCharacter {
    dots: Vec<String>,
    #[serde(default)]
    flags: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileTile {
    name: String,
    characters: Vec<u8>,
    colors: Vec<Color>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileMap {
    name: String,
    rows: Vec<String>,
    #[serde(default)]
    objects: Vec<FileObject>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileObject {
    kind: String,
    x: u16,
    y: u16,
    #[serde(default)]
    values: BTreeMap<String, u16>,
}

const NORMAL: &[u8] = b".#";
const MULTI: &[u8] = b".+o#";

/// 8 rows of 8 dots, or of 4 that are twice as wide. Which, the number of dots says.
fn rows_to_character(rows: &[String]) -> Result<([u8; 8], bool), String> {
    if rows.len() != 8 {
        return Err(cc_lang::t!("a character has 8 rows, not {}", rows.len()));
    }
    let multicolor = rows[0].chars().count() == 4;
    let (signs, bits) = if multicolor { (MULTI, 2) } else { (NORMAL, 1) };
    let mut dots = [0; 8];
    for (r, row) in rows.iter().enumerate() {
        if row.chars().count() != 8 / bits {
            return Err(cc_lang::t!("the row \"{row}\" must have {} dots, as the first one", 8 / bits));
        }
        for (i, c) in row.bytes().enumerate() {
            let d = signs
                .iter()
                .position(|s| *s == c)
                .ok_or_else(|| cc_lang::t!("in the row \"{row}\" only these are allowed: {}", String::from_utf8_lossy(signs)))?;
            dots[r] |= (d as u8) << (8 - bits * (i + 1));
        }
    }
    Ok((dots, multicolor))
}

fn character_rows(c: &Character) -> impl Iterator<Item = String> {
    let (signs, bits) = if c.multicolor { (MULTI, 2) } else { (NORMAL, 1) };
    c.dots.into_iter().map(move |b| (0..8 / bits).map(|i| signs[(b >> (8 - bits * (i + 1)) & ((1 << bits) - 1)) as usize] as char).collect())
}

/// Two digits for each tile, with spaces between: `00 1F 03`.
fn cells_row(cells: &[u8]) -> String {
    cells.iter().map(|c| format!("{c:02X}")).collect::<Vec<_>>().join(" ")
}

impl World {
    pub fn read(text: &str) -> Result<World, Problem> {
        if text.trim().is_empty() {
            return Ok(World::default());
        }
        let options = ron::Options::default();
        let wrong = |e: ron::error::SpannedError| Problem { line: e.span.start.line, column: e.span.start.col, text: e.code.to_string() };
        if let Ok(h) = options.from_str::<Head>(text)
            && h.format > FORMAT
        {
            return Err(Problem { line: 1, column: 1, text: cc_lang::t!("this file comes from a newer ClockCycleIDE") });
        }
        let f: File = options.from_str(text).map_err(wrong)?;
        // The parser is done: places can only be found by looking for a name.
        let line_of = |what: &str| text.lines().position(|l| l.contains(what)).map_or(1, |i| i + 1);
        let at = |what: &str, problem: String| Problem { line: line_of(what), column: 1, text: problem };
        // The first line after `from` with `what`: names can be there twice, and then the second one is wrong.
        let after = |from: usize, what: &str| text.lines().enumerate().skip(from).find(|(_, l)| l.contains(what)).map_or(from, |(i, _)| i + 1);

        if f.flags.len() > FLAGS {
            return Err(at("flags:", cc_lang::t!("a character can have {FLAGS} flags, and here are {}", f.flags.len())));
        }
        for (i, n) in f.flags.iter().enumerate() {
            if !is_name(n) || f.flags[..i].contains(n) {
                return Err(at("flags:", cc_lang::t!("{n}: a flag's name has capital letters, digits and _, begins with a letter, and is there once")));
            }
        }
        let flag_bits = |names: &[String]| -> Result<u8, String> {
            names.iter().try_fold(0, |all, n| f.flags.iter().position(|x| x == n).map(|i| all | 1 << i).ok_or_else(|| cc_lang::t!("there is no flag {n}")))
        };
        if f.characters.is_empty() || f.characters.len() > CHARACTERS {
            return Err(at("characters:", cc_lang::t!("a world has 1 to {CHARACTERS} characters, and here are {}", f.characters.len())));
        }
        let mut characters = vec![];
        for (i, c) in f.characters.iter().enumerate() {
            // Characters have no names, but one line each.
            let problem = |e: String| Problem { line: line_of("characters:") + 1 + i, column: 1, text: format!("character {i:02X}: {e}") };
            let (dots, multicolor) = rows_to_character(&c.dots).map_err(problem)?;
            characters.push(Character { dots, multicolor, flags: flag_bits(&c.flags).map_err(problem)? });
        }
        let (w, h) = (f.tile_width, f.tile_height);
        if !(2..=MOST_SIDE).contains(&w) || !(2..=MOST_SIDE).contains(&h) || w % 2 == 1 || h % 2 == 1 {
            return Err(at("tile_width", cc_lang::t!("tiles have 2, 4, 6 or 8 characters on each side, not {w} x {h}")));
        }
        if f.tiles.is_empty() || f.tiles.len() > TILES {
            return Err(at("tiles:", cc_lang::t!("a world has 1 to {TILES} tiles, and here are {}", f.tiles.len())));
        }
        let mut tiles: Vec<Tile> = vec![];
        let mut seen = line_of("tiles:");
        for t in f.tiles {
            seen = after(seen, &format!("\"{}\"", t.name));
            let problem = |p: String| Problem { line: seen, column: 1, text: format!("{}: {p}", t.name) };
            if !is_name(&t.name) {
                return Err(problem(cc_lang::t!("a name has capital letters, digits and _, and begins with a letter")));
            }
            if tiles.iter().any(|x| x.name == t.name) {
                return Err(problem(cc_lang::t!("this name is there twice")));
            }
            if t.characters.len() != w as usize * h as usize {
                return Err(problem(cc_lang::t!("a tile has {} characters, not {}", w as usize * h as usize, t.characters.len())));
            }
            if let Some(c) = t.characters.iter().find(|c| **c as usize >= characters.len()) {
                return Err(problem(cc_lang::t!("there is no character {c}")));
            }
            if t.colors.len() != blocks(w, h) {
                return Err(problem(cc_lang::t!("a tile has {} colors, one for each block of 2 x 2 characters, not {}", blocks(w, h), t.colors.len())));
            }
            tiles.push(Tile { name: t.name, characters: t.characters, colors: t.colors });
        }
        let mut kinds: Vec<Kind> = vec![];
        let mut seen = line_of("kinds:");
        for k in f.kinds {
            seen = after(seen, &format!("\"{}\"", k.name));
            let problem = |p: &str| Problem { line: seen, column: 1, text: format!("{}: {p}", k.name) };
            if !is_name(&k.name) || kinds.iter().any(|x| x.name == k.name) {
                return Err(problem(&cc_lang::t!("a kind's name has capital letters, digits and _, begins with a letter, and is there once")));
            }
            for (i, x) in k.fields.iter().enumerate() {
                let good =
                    x.name.starts_with(|c: char| c.is_ascii_lowercase()) && x.name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
                if !good || ["x", "y"].contains(&x.name.as_str()) || k.fields[..i].iter().any(|o| o.name == x.name) {
                    return Err(problem(&cc_lang::t!("{}: a field's name has small letters, digits and _, is there once, and isn't x or y", x.name)));
                }
            }
            kinds.push(k);
        }
        let mut maps: Vec<Map> = vec![];
        let mut seen = line_of("maps:");
        for m in f.maps {
            seen = after(seen, &format!("\"{}\"", m.name));
            let problem = |p: String| Problem { line: seen, column: 1, text: format!("{}: {p}", m.name) };
            if !is_name(&m.name) || maps.iter().any(|x| x.name == m.name) {
                return Err(problem(cc_lang::t!("a name has capital letters, digits and _, begins with a letter, and is there once")));
            }
            let height = m.rows.len();
            let mut cells = vec![];
            for (r, row) in m.rows.iter().enumerate() {
                let one: Result<Vec<u8>, _> = row.split_whitespace().map(|c| u8::from_str_radix(c, 16)).collect();
                let one = one.map_err(|_| problem(cc_lang::t!("row {}: each tile is a number from 00 to FF", r + 1)))?;
                if r > 0 && one.len() != cells.len() / r {
                    return Err(problem(cc_lang::t!("row {} has {} tiles, the first one {}", r + 1, one.len(), cells.len() / r)));
                }
                if let Some(c) = one.iter().find(|c| **c as usize >= tiles.len()) {
                    return Err(problem(cc_lang::t!("row {}: there is no tile {c:02X}", r + 1)));
                }
                cells.extend(one);
            }
            let width = cells.len().checked_div(height).unwrap_or(0);
            if width == 0 {
                return Err(problem(cc_lang::t!("a map has at least one row and one column")));
            }
            let most = |side: u8| MOST_BLOCKS * 2 / side as usize;
            if width > most(w) || height > most(h) {
                return Err(problem(cc_lang::t!(
                    "with tiles of {w} x {h} characters a map can be {} x {} tiles big, not {width} x {height}",
                    most(w),
                    most(h)
                )));
            }
            let mut objects = vec![];
            for o in m.objects {
                let Some(k) = kinds.iter().find(|k| k.name == o.kind) else { return Err(problem(cc_lang::t!("there is no kind {}", o.kind))) };
                if let Some(n) = o.values.keys().find(|n| !k.fields.iter().any(|f| &f.name == *n)) {
                    return Err(problem(cc_lang::t!("{} has no field {n}", k.name)));
                }
                let values = k.fields.iter().map(|f| o.values.get(&f.name).copied().unwrap_or(0)).collect::<Vec<_>>();
                if let Some((f, v)) = k.fields.iter().zip(&values).find(|(f, v)| **v > f.kind.most()) {
                    return Err(problem(format!("{}: {} can't be {v}", k.name, f.name)));
                }
                objects.push(Object { kind: o.kind, x: o.x, y: o.y, values });
            }
            maps.push(Map { name: m.name, width: width as u16, height: height as u16, cells, objects });
        }
        // In Rust each map's objects are `MAP_KIND`.
        for m in &maps {
            if let Some((o, k)) = maps.iter().flat_map(|o| kinds.iter().map(move |k| (o, k))).find(|(o, k)| format!("{}_{}", o.name, k.name) == m.name) {
                let line = after(line_of("maps:"), &format!("\"{}\"", m.name));
                return Err(Problem {
                    line,
                    column: 1,
                    text: cc_lang::t!("{}: the objects of kind {} on map {} have this name in Rust. Give the map another one", m.name, k.name, o.name),
                });
            }
        }
        if maps.is_empty() {
            return Err(at("maps:", cc_lang::t!("a world has at least one map")));
        }
        Ok(World {
            background: f.background,
            multicolor0: f.multicolor0,
            multicolor1: f.multicolor1,
            flags: f.flags,
            characters,
            tile_width: w,
            tile_height: h,
            tiles,
            kinds,
            maps,
        })
    }

    /// Always the same text for the same world, a line for each thing: good for `git diff`.
    pub fn write(&self) -> String {
        let mut t = String::from("// Characters, tiles and maps for the C64. ClockCycleIDE's map editor writes this file.\n(\n");
        let w = &mut t;
        // Writing to a String can't fail.
        let _ = writeln!(w, "    format: {FORMAT},");
        let _ = writeln!(w, "    background: {:?},", self.background);
        let _ = writeln!(w, "    multicolor0: {:?},", self.multicolor0);
        let _ = writeln!(w, "    multicolor1: {:?},", self.multicolor1);
        let names =
            |bits: u8| self.flags.iter().enumerate().filter(|(i, _)| bits & 1 << i != 0).map(|(_, n)| format!("\"{n}\"")).collect::<Vec<_>>().join(", ");
        let _ = writeln!(w, "    flags: [{}],", names(u8::MAX));
        w.push_str("    characters: [\n");
        for (i, c) in self.characters.iter().enumerate() {
            let rows: Vec<String> = character_rows(c).map(|r| format!("\"{r}\"")).collect();
            let flags = if c.flags == 0 { String::new() } else { format!(", flags: [{}]", names(c.flags)) };
            let _ = writeln!(w, "        (dots: [{}]{flags}), // {i:02X}", rows.join(", "));
        }
        w.push_str("    ],\n");
        let _ = writeln!(w, "    tile_width: {},\n    tile_height: {},", self.tile_width, self.tile_height);
        w.push_str("    tiles: [\n");
        for (i, x) in self.tiles.iter().enumerate() {
            let chars: Vec<String> = x.characters.iter().map(u8::to_string).collect();
            let colors: Vec<String> = x.colors.iter().map(|c| format!("{c:?}")).collect();
            let _ = writeln!(w, "        (name: \"{}\", characters: [{}], colors: [{}]), // {i:02X}", x.name, chars.join(", "), colors.join(", "));
        }
        w.push_str("    ],\n");
        if !self.kinds.is_empty() {
            w.push_str("    kinds: [\n");
            for k in &self.kinds {
                let fields: Vec<String> = k.fields.iter().map(|f| format!("(name: \"{}\", type: {:?})", f.name, f.kind)).collect();
                let _ = writeln!(w, "        (name: \"{}\", fields: [{}]),", k.name, fields.join(", "));
            }
            w.push_str("    ],\n");
        }
        w.push_str("    maps: [\n");
        for m in &self.maps {
            let _ = writeln!(w, "        (\n            name: \"{}\",\n            rows: [", m.name);
            for row in m.cells.chunks(m.width as usize) {
                let _ = writeln!(w, "                \"{}\",", cells_row(row));
            }
            w.push_str("            ],\n");
            if !m.objects.is_empty() {
                w.push_str("            objects: [\n");
                for o in &m.objects {
                    let fields = &self.kinds.iter().find(|k| k.name == o.kind).map_or(&[][..], |k| &k.fields[..]);
                    let values: Vec<String> = fields.iter().zip(&o.values).map(|(f, v)| format!("\"{}\": {v}", f.name)).collect();
                    let values = if values.is_empty() { String::new() } else { format!(", values: {{{}}}", values.join(", ")) };
                    let _ = writeln!(w, "                (kind: \"{}\", x: {}, y: {}{values}),", o.kind, o.x, o.y);
                }
                w.push_str("            ],\n");
            }
            w.push_str("        ),\n");
        }
        w.push_str("    ],\n)\n");
        t
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub fn sample() -> World {
        let mut w = World { tile_width: 4, tile_height: 2, flags: vec!["SOLID".into(), "LADDER".into()], ..World::default() };
        w.characters = vec![
            Character::default(),
            Character { dots: [0xFF, 0x81, 0x81, 0x81, 0x81, 0x81, 0x81, 0xFF], multicolor: false, flags: 1 },
            Character { dots: [0b0001_1011; 8], multicolor: true, flags: 3 },
        ];
        let mut wall = Tile::new("WALL".into(), 4, 2);
        wall.characters = vec![1, 1, 2, 2, 1, 1, 2, 2];
        wall.colors = vec![Color::Brown, Color::Green];
        w.tiles = vec![Tile::new("EMPTY".into(), 4, 2), wall];
        w.kinds = vec![Kind {
            name: "ENEMY".into(),
            fields: vec![Field { name: "speed".into(), kind: FieldKind::U8 }, Field { name: "boss".into(), kind: FieldKind::Bool }],
        }];
        let mut m = Map::new("CAVE".into(), 5, 3);
        m.cells[7] = 1;
        m.objects.push(Object { kind: "ENEMY".into(), x: 40, y: 16, values: vec![3, 1] });
        w.maps = vec![m, Map::new("HALL".into(), 2, 1)];
        w
    }

    #[test]
    fn there_and_back() {
        for w in [sample(), World::default()] {
            let t = w.write();
            assert_eq!(World::read(&t), Ok(w));
            assert_eq!(World::read(&t).unwrap().write(), t);
        }
        assert_eq!(World::read("\n"), Ok(World::default()));
        let t = sample().write();
        assert!(t.contains("\"00 00 01 00 00\",") && t.contains("values: {\"speed\": 3, \"boss\": 1}"), "{t}");
        assert!(t.contains("(dots: [\".+o#\", \".+o#\", \".+o#\", \".+o#\", \".+o#\", \".+o#\", \".+o#\", \".+o#\"], flags: [\"SOLID\", \"LADDER\"]), // 02"));
    }

    #[test]
    fn mistakes_have_a_place() {
        let t = sample().write();
        let wrong = |from: &str, to: &str| World::read(&t.replacen(from, to, 1)).unwrap_err();
        let line = |what: &str| t.lines().position(|l| l.contains(what)).unwrap() + 1;
        assert_eq!(wrong("\"WALL\"", "\"EMPTY\"").line, line("\"WALL\""));
        assert!(wrong("\"00 00 01 00 00\"", "\"00 00 07 00 00\"").text.contains("there is no tile 07"));
        assert!(wrong("\"00 00 01 00 00\"", "\"00 01 00 00\"").text.contains("row 2 has 4 tiles"));
        assert!(wrong("tile_width: 4", "tile_width: 3").text.contains("2, 4, 6 or 8"));
        assert!(wrong("\"speed\": 3", "\"speed\": 300").text.contains("speed can't be 300"));
        assert!(wrong("\"speed\": 3", "\"slow\": 3").text.contains("no field slow"));
        assert!(wrong("characters: [1, 1, 2, 2", "characters: [1, 1, 9, 2").text.contains("no character 9"));
        let p = wrong("flags: [\"SOLID\"]", "flags: [\"WET\"]");
        assert_eq!((p.line, p.text.contains("character 01: there is no flag WET")), (line("// 01"), true), "{p:?}");
        assert!(wrong("format: 1", "format: 2").text.contains("newer"));
        assert!(wrong("\"HALL\"", "\"CAVE_ENEMY\"").text.contains("objects of kind ENEMY on map CAVE"));
        let p = wrong("colors: [Brown, Green]", "colors: [Brown, Pink]");
        assert_eq!(p.line, line("colors: [Brown, Green]"), "{p:?}");
        let p = wrong("\"HALL\"", "\"CAVE\"");
        assert_eq!((p.line, p.text.as_str()), (line("\"HALL\""), "CAVE: a name has capital letters, digits and _, begins with a letter, and is there once"));
    }

    #[test]
    fn tiles_become_blocks() {
        let w = sample();
        let b = w.blocks().unwrap();
        // EMPTY's two blocks are the same; WALL has two others.
        assert_eq!(b.blocks, [([0; 4], Color::LightGray as u8), ([1, 1, 1, 1], Color::Brown as u8), ([2, 2, 2, 2], Color::Green as u8 | 8)]);
        // CAVE: 5 x 3 tiles of 2 x 1 blocks, with WALL in the middle.
        assert_eq!(b.maps[0].len(), 3);
        assert_eq!(b.maps[0][1], [0, 0, 0, 0, 1, 2, 0, 0, 0, 0]);
        assert_eq!(b.maps[1], [[0; 4]]);

        // A tile that is on no map takes no room. Each of these has two blocks.
        let mut w = sample();
        let mut many = World { tile_width: 4, tile_height: 2, ..w.clone() };
        many.characters = (0..=255).map(|i| Character { dots: [i; 8], ..Character::default() }).collect();
        many.tiles = (0..=128u8).map(|i| Tile { name: format!("T{i}"), characters: vec![i; 8], colors: vec![Color::White, Color::Red] }).collect();
        many.maps = vec![Map::new("ONE".into(), 1, 1)];
        assert_eq!(many.blocks().unwrap().blocks.len(), 2);
        many.maps.push(Map { name: "ALL".into(), width: 16, height: 8, cells: (0..=127).collect(), objects: vec![] });
        assert_eq!(many.blocks().unwrap().blocks.len(), 256);
        many.maps[0].cells = vec![128];
        let e = many.blocks().unwrap_err();
        assert_eq!((e[0].tile, e[0].text.contains("258 different")), (Some(128), true), "{e:?}");
        w.tiles[1].characters[2] = 1;
        assert_eq!(w.blocks().unwrap_err(), w.rules());
    }

    #[test]
    fn what_the_c64_cannot_show() {
        let mut w = sample();
        assert_eq!(w.rules(), []);
        // Multicolour and normal characters in one block.
        w.tiles[1].characters[2] = 1;
        w.tiles[1].colors[1] = Color::LightGreen;
        let r = w.rules();
        assert_eq!(r.iter().map(|r| (r.tile, r.block)).collect::<Vec<_>>(), [(Some(1), Some(1))]);
        w.tiles[1].characters[2] = 2;
        w.tiles[1].characters[6] = 2;
        assert!(w.rules()[0].text.contains("not LightGreen"));
    }
}
