//! Changes to a world of characters, tiles and maps. As for sprites, each becomes the lines of the
//! file that change (`edit::difference`).

use cc_paint::{Picture, Point, Tool};
use cc_vic::Color;
use serde::Deserialize;

use crate::world::{CHARACTERS, Character, FLAGS, Kind, MOST_BLOCKS, MOST_SIDE, Map, Object, TILES, Tile, World};
use crate::{free_name, is_name};

/// Characters, tiles and maps count from 0.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
pub enum WorldEdit {
    Colors {
        background: Color,
        multicolor0: Color,
        multicolor1: Color,
    },
    /// The names of the flags. Characters keep their bits.
    Flags {
        names: Vec<String>,
    },
    /// Row by row: 64 dots of 0 and 1, or 32 of 0 to 3 in multicolour.
    Character {
        at: usize,
        dots: Vec<u8>,
        multicolor: bool,
        flags: u8,
    },
    /// At the end, so that the numbers of the others stay.
    AddCharacter {
        copy: Option<usize>,
    },
    /// The ones behind it come one number nearer. Tiles that had it get character 0.
    RemoveCharacter {
        at: usize,
    },
    /// All tiles get the new size. What is left of them and above stays.
    TileSize {
        width: u8,
        height: u8,
    },
    Tile {
        at: usize,
        name: String,
        characters: Vec<u8>,
        colors: Vec<Color>,
    },
    AddTile {
        copy: Option<usize>,
        name: String,
    },
    /// Maps that had it get tile 0.
    RemoveTile {
        at: usize,
    },
    /// `brush`: rows of tiles. A tool draws them as a pattern that begins at the first point;
    /// with `random`, each place gets one of them by chance.
    Paint {
        map: usize,
        tool: Tool,
        points: Vec<Point>,
        brush: Vec<Vec<u8>>,
        #[serde(default)]
        random: bool,
        #[serde(default)]
        seed: u32,
    },
    AddMap {
        copy: Option<usize>,
        name: String,
        width: u16,
        height: u16,
    },
    RemoveMap {
        map: usize,
    },
    /// A new name or size. What is left of it and above stays.
    Map {
        map: usize,
        name: String,
        width: u16,
        height: u16,
    },
    /// All kinds anew. Objects of kinds that are gone go, too; values stay with their field's name.
    Kinds {
        kinds: Vec<Kind>,
    },
    /// All objects of a map anew.
    Objects {
        map: usize,
        objects: Vec<Object>,
    },
}

fn gone() -> String {
    cc_lang::t!("this isn't there any more")
}

fn name_rule() -> String {
    cc_lang::t!("A name has capital letters, digits and _, and begins with a letter.")
}

fn character(dots: &[u8], multicolor: bool, flags: u8) -> Result<Character, String> {
    let bits = if multicolor { 2 } else { 1 };
    if dots.len() != 64 / bits || dots.iter().any(|d| *d >= 1 << bits) {
        return Err(cc_lang::t!("a character has 8 rows of 8 dots, or of 4 in multicolor"));
    }
    let mut c = Character { dots: [0; 8], multicolor, flags };
    for (i, d) in dots.iter().enumerate() {
        let (row, column) = (i / (8 / bits), i % (8 / bits));
        c.dots[row] |= d << (8 - bits * (column + 1));
    }
    Ok(c)
}

/// The dots of a character, row by row, as `WorldEdit::Character` wants them.
pub fn dots(c: &Character) -> Vec<u8> {
    let bits = if c.multicolor { 2 } else { 1 };
    c.dots.iter().flat_map(|row| (0..8 / bits).map(move |i| row >> (8 - bits * (i + 1)) & ((1 << bits) - 1))).collect()
}

/// The same numbers every time, for the same place and seed.
fn chance(x: usize, y: usize, seed: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B9) ^ (y as u32).wrapping_mul(0x85EB_CA6B) ^ seed.wrapping_mul(0xC2B2_AE35);
    h ^= h >> 16;
    h = h.wrapping_mul(0x7FEB_352D);
    h ^ h >> 15
}

impl World {
    fn most(&self) -> (usize, usize) {
        (MOST_BLOCKS * 2 / self.tile_width as usize, MOST_BLOCKS * 2 / self.tile_height as usize)
    }

    fn check_map(&self, name: &str, width: u16, height: u16, other_than: Option<usize>) -> Result<(), String> {
        if !is_name(name) {
            return Err(name_rule());
        }
        if self.maps.iter().enumerate().any(|(i, m)| Some(i) != other_than && m.name == name) {
            return Err(cc_lang::t!("There is a map {name} already."));
        }
        let (w, h) = self.most();
        if width == 0 || height == 0 || width as usize > w || height as usize > h {
            return Err(cc_lang::t!("With tiles of this size a map has 1 to {w} columns and 1 to {h} rows."));
        }
        Ok(())
    }

    pub fn edit(&mut self, e: WorldEdit) -> Result<(), String> {
        match e {
            WorldEdit::Colors { background, multicolor0, multicolor1 } => {
                (self.background, self.multicolor0, self.multicolor1) = (background, multicolor0, multicolor1)
            }
            WorldEdit::Flags { names } => {
                if names.len() > FLAGS {
                    return Err(cc_lang::t!("A character can have {FLAGS} flags."));
                }
                if names.iter().enumerate().any(|(i, n)| !is_name(n) || names[..i].contains(n)) {
                    return Err(cc_lang::t!("A name has capital letters, digits and _, and begins with a letter. Each is there once."));
                }
                // Bits without a name go.
                let keep = ((1_u16 << names.len()) - 1) as u8;
                self.characters.iter_mut().for_each(|c| c.flags &= keep);
                self.flags = names;
            }
            WorldEdit::Character { at, dots, multicolor, flags } => {
                let c = character(&dots, multicolor, flags & ((1_u16 << self.flags.len()) - 1) as u8)?;
                *self.characters.get_mut(at).ok_or_else(gone)? = c;
            }
            WorldEdit::AddCharacter { copy } => {
                if self.characters.len() >= CHARACTERS {
                    return Err(cc_lang::t!("The C64 has {CHARACTERS} characters at a time."));
                }
                let new = match copy {
                    Some(i) => *self.characters.get(i).ok_or_else(gone)?,
                    None => Character::default(),
                };
                self.characters.push(new);
            }
            WorldEdit::RemoveCharacter { at } => {
                if at >= self.characters.len() || self.characters.len() == 1 {
                    return Err(gone());
                }
                self.characters.remove(at);
                for c in self.tiles.iter_mut().flat_map(|t| t.characters.iter_mut()) {
                    *c = match (*c as usize).cmp(&at) {
                        std::cmp::Ordering::Less => *c,
                        std::cmp::Ordering::Equal => 0,
                        std::cmp::Ordering::Greater => *c - 1,
                    };
                }
            }
            WorldEdit::TileSize { width, height } => {
                if !(2..=MOST_SIDE).contains(&width) || !(2..=MOST_SIDE).contains(&height) || width % 2 == 1 || height % 2 == 1 {
                    return Err(cc_lang::t!("Tiles have 2, 4, 6 or 8 characters on each side."));
                }
                let (ow, oh) = (self.tile_width as usize, self.tile_height as usize);
                let (w, h) = (width as usize, height as usize);
                for t in &mut self.tiles {
                    let at = |x: usize, y: usize, all: &[u8]| if x < ow && y < oh { all[y * ow + x] } else { 0 };
                    t.characters = (0..w * h).map(|i| at(i % w, i / w, &t.characters)).collect();
                    let (obw, bw, bh) = (ow / 2, w / 2, h / 2);
                    let color = |x: usize, y: usize, all: &[Color]| if x < obw && y < oh / 2 { all[y * obw + x] } else { Color::LightGray };
                    t.colors = (0..bw * bh).map(|i| color(i % bw, i / bw, &t.colors)).collect();
                }
                (self.tile_width, self.tile_height) = (width, height);
                // Bigger tiles: maps may be too big now.
                let (mw, mh) = self.most();
                for m in &mut self.maps {
                    if m.width as usize > mw || m.height as usize > mh {
                        resize(m, m.width.min(mw as u16), m.height.min(mh as u16));
                    }
                }
            }
            WorldEdit::Tile { at, name, characters, colors } => {
                if !is_name(&name) {
                    return Err(name_rule());
                }
                if self.tiles.iter().enumerate().any(|(i, t)| i != at && t.name == name) {
                    return Err(cc_lang::t!("There is a tile {name} already."));
                }
                let (w, h) = (self.tile_width as usize, self.tile_height as usize);
                if characters.len() != w * h || colors.len() != w * h / 4 || characters.iter().any(|c| *c as usize >= self.characters.len()) {
                    return Err(gone());
                }
                *self.tiles.get_mut(at).ok_or_else(gone)? = Tile { name, characters, colors };
            }
            WorldEdit::AddTile { copy, name } => {
                if self.tiles.len() >= TILES {
                    return Err(cc_lang::t!("A world has up to {TILES} tiles."));
                }
                let name = free_name(&name, self.tiles.iter().map(|t| t.name.as_str()));
                if !is_name(&name) {
                    return Err(name_rule());
                }
                let new = match copy {
                    Some(i) => Tile { name, ..self.tiles.get(i).ok_or_else(gone)?.clone() },
                    None => Tile::new(name, self.tile_width, self.tile_height),
                };
                self.tiles.push(new);
            }
            WorldEdit::RemoveTile { at } => {
                if at >= self.tiles.len() || self.tiles.len() == 1 {
                    return Err(gone());
                }
                self.tiles.remove(at);
                for c in self.maps.iter_mut().flat_map(|m| m.cells.iter_mut()) {
                    *c = match (*c as usize).cmp(&at) {
                        std::cmp::Ordering::Less => *c,
                        std::cmp::Ordering::Equal => 0,
                        std::cmp::Ordering::Greater => *c - 1,
                    };
                }
            }
            WorldEdit::Paint { map, tool, points, brush, random, seed } => {
                let tiles = self.tiles.len();
                let m = self.maps.get_mut(map).ok_or_else(gone)?;
                let flat: Vec<u8> = brush.iter().flatten().copied().collect();
                if flat.is_empty() || brush.iter().any(|r| r.len() != brush[0].len()) || flat.iter().any(|t| *t as usize >= tiles) {
                    return Err(gone());
                }
                paint(m, tool, &points, &brush, random.then_some(seed));
            }
            WorldEdit::AddMap { copy, name, width, height } => {
                let name = free_name(&name, self.maps.iter().map(|m| m.name.as_str()));
                self.check_map(&name, width, height, None)?;
                let mut new = match copy {
                    Some(i) => Map { name, ..self.maps.get(i).ok_or_else(gone)?.clone() },
                    None => Map::new(name, width, height),
                };
                resize(&mut new, width, height);
                self.maps.push(new);
            }
            WorldEdit::RemoveMap { map } => {
                if map >= self.maps.len() || self.maps.len() == 1 {
                    return Err(gone());
                }
                self.maps.remove(map);
            }
            WorldEdit::Map { map, name, width, height } => {
                self.check_map(&name, width, height, Some(map))?;
                let m = self.maps.get_mut(map).ok_or_else(gone)?;
                m.name = name;
                resize(m, width, height);
            }
            WorldEdit::Kinds { kinds } => {
                for (i, k) in kinds.iter().enumerate() {
                    if !is_name(&k.name) || kinds[..i].iter().any(|o| o.name == k.name) {
                        return Err(cc_lang::t!("A name has capital letters, digits and _, and begins with a letter. Each is there once."));
                    }
                    for (j, f) in k.fields.iter().enumerate() {
                        let good = f.name.starts_with(|c: char| c.is_ascii_lowercase())
                            && f.name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
                        if !good || ["x", "y"].contains(&f.name.as_str()) || k.fields[..j].iter().any(|o| o.name == f.name) {
                            return Err(cc_lang::t!("{}: a field's name has small letters, digits and _, is there once, and isn't x or y.", f.name));
                        }
                    }
                }
                let old = std::mem::replace(&mut self.kinds, kinds);
                for m in &mut self.maps {
                    m.objects.retain_mut(|o| {
                        let (Some(before), Some(now)) = (old.iter().find(|k| k.name == o.kind), self.kinds.iter().find(|k| k.name == o.kind)) else {
                            return false;
                        };
                        o.values = now
                            .fields
                            .iter()
                            .map(|f| before.fields.iter().position(|b| b.name == f.name).map_or(0, |i| o.values[i]).min(f.kind.most()))
                            .collect();
                        true
                    });
                }
            }
            WorldEdit::Objects { map, objects } => {
                for o in &objects {
                    let k = self.kinds.iter().find(|k| k.name == o.kind).ok_or_else(gone)?;
                    if o.values.len() != k.fields.len() || k.fields.iter().zip(&o.values).any(|(f, v)| *v > f.kind.most()) {
                        return Err(gone());
                    }
                }
                self.maps.get_mut(map).ok_or_else(gone)?.objects = objects;
            }
        }
        Ok(())
    }
}

/// What is left of it and above stays; new places get tile 0.
fn resize(m: &mut Map, width: u16, height: u16) {
    let (ow, oh) = (m.width as usize, m.height as usize);
    let (w, h) = (width as usize, height as usize);
    m.cells = (0..w * h).map(|i| if i % w < ow && i / w < oh { m.cells[i / w * ow + i % w] } else { 0 }).collect();
    (m.width, m.height) = (width, height);
}

fn paint(m: &mut Map, tool: Tool, points: &[Point], brush: &[Vec<u8>], random: Option<u32>) {
    paint_cells(m.width as usize, &mut m.cells, tool, points, brush, random);
}

/// What a tool does to the cells of a map, `width` wide. The window asks this while the mouse
/// moves, before it counts.
pub fn paint_cells(w: usize, cells: &mut [u8], tool: Tool, points: &[Point], brush: &[Vec<u8>], random: Option<u32>) {
    let Some(&(x0, y0)) = points.first() else { return };
    if w == 0 || brush.is_empty() || brush[0].is_empty() {
        return;
    }
    let h = cells.len() / w;
    let (bw, bh) = (brush[0].len(), brush.len());
    // Where the tool goes: the places that change in a picture of the map.
    let mut where_ = Picture::new(w, if tool == Tool::Fill { cells.to_vec() } else { vec![0; w * h] });
    let start = points.last().and_then(|p| where_.get(*p));
    let mark = if tool == Tool::Fill { start.map_or(1, |s| s ^ 1) } else { 1 };
    where_.draw(tool, points, mark);
    let mut hit: Vec<bool> = where_.dots.iter().zip(cells.iter()).map(|(now, before)| if tool == Tool::Fill { now != before } else { *now == 1 }).collect();
    // A pencil with a stamp: the stamp's whole size at each place.
    if tool == Tool::Pencil && (bw, bh) != (1, 1) && random.is_none() {
        let first = hit.clone();
        for (i, _) in first.iter().enumerate().filter(|(_, h)| **h) {
            for dy in 0..bh {
                for dx in 0..bw {
                    let (x, y) = (i % w + dx, i / w + dy);
                    if x < w && y < h {
                        hit[y * w + x] = true;
                    }
                }
            }
        }
    }
    let flat: Vec<u8> = brush.iter().flatten().copied().collect();
    for (i, cell) in cells.iter_mut().enumerate().filter(|(i, _)| hit[*i]) {
        let (x, y) = (i % w, i / w);
        *cell = match random {
            Some(seed) => flat[chance(x, y, seed) as usize % flat.len()],
            None => brush[(y as i32 - y0).rem_euclid(bh as i32) as usize][(x as i32 - x0).rem_euclid(bw as i32) as usize],
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edit::difference;
    use crate::world::tests::sample;

    fn edited(w: &World, e: WorldEdit) -> World {
        let mut w = w.clone();
        w.edit(e).unwrap();
        // Each change can be written and read again.
        assert_eq!(World::read(&w.write()).as_ref(), Ok(&w));
        w
    }

    fn rows(m: &Map) -> Vec<String> {
        m.cells.chunks(m.width as usize).map(|r| r.iter().map(|c| c.to_string()).collect()).collect()
    }

    #[test]
    fn characters() {
        let w = sample();
        let mut dots = vec![0; 32];
        dots[0] = 3;
        dots[31] = 1;
        let e = edited(&w, WorldEdit::Character { at: 0, dots: dots.clone(), multicolor: true, flags: 0xFF });
        assert_eq!(e.characters[0], Character { dots: [0xC0, 0, 0, 0, 0, 0, 0, 0x01], multicolor: true, flags: 3 });
        assert_eq!(super::dots(&e.characters[0]), dots);
        assert_eq!(super::dots(&w.characters[1]).len(), 64);
        // Only the line of the character changes.
        let c = difference(&w.write(), &e.write()).unwrap();
        assert_eq!(c.end - c.first, 1);

        let e = edited(&w, WorldEdit::AddCharacter { copy: Some(1) });
        assert_eq!(e.characters[3], w.characters[1]);
        let e = edited(&w, WorldEdit::RemoveCharacter { at: 1 });
        assert_eq!(e.tiles[1].characters, [0, 0, 1, 1, 0, 0, 1, 1], "1 was removed, and 2 became 1");
        let e = edited(&w, WorldEdit::Flags { names: vec!["SOLID".into()] });
        assert_eq!(e.characters[2].flags, 1);
        let mut x = w.clone();
        assert!(x.edit(WorldEdit::Character { at: 0, dots: vec![2; 64], multicolor: false, flags: 0 }).is_err());
        assert!(x.edit(WorldEdit::Flags { names: vec!["A".into(), "A".into()] }).is_err());
    }

    #[test]
    fn tiles() {
        let w = sample();
        let e = edited(&w, WorldEdit::TileSize { width: 2, height: 4 });
        assert_eq!(e.tiles[1].characters, [1, 1, 1, 1, 0, 0, 0, 0]);
        assert_eq!(e.tiles[1].colors, [Color::Brown, Color::LightGray]);
        let e = edited(&w, WorldEdit::AddTile { copy: Some(1), name: "WALL".into() });
        assert_eq!((e.tiles[2].name.as_str(), &e.tiles[2].characters), ("WALL_2", &w.tiles[1].characters));
        let e = edited(&w, WorldEdit::RemoveTile { at: 0 });
        assert_eq!(rows(&e.maps[0])[1], "00000", "the wall became tile 0, the empty ones too");
        let mut t = w.tiles[1].clone();
        t.characters[0] = 2;
        t.name = "STONE".into();
        let e = edited(&w, WorldEdit::Tile { at: 1, name: t.name.clone(), characters: t.characters.clone(), colors: t.colors.clone() });
        assert_eq!(e.tiles[1], t);
        let mut x = w.clone();
        assert!(x.edit(WorldEdit::Tile { at: 1, name: "EMPTY".into(), characters: t.characters, colors: t.colors }).is_err());
        assert!(x.edit(WorldEdit::TileSize { width: 3, height: 2 }).is_err());
    }

    #[test]
    fn painting() {
        let w = sample();
        let paint = |tool, points: Vec<Point>, brush: Vec<Vec<u8>>, random| {
            rows(&edited(&w, WorldEdit::Paint { map: 0, tool, points, brush, random, seed: 7 }).maps[0])
        };
        assert_eq!(paint(Tool::Pencil, vec![(0, 0), (4, 0)], vec![vec![1]], false), ["11111", "00100", "00000"]);
        assert_eq!(paint(Tool::Box, vec![(1, 0), (2, 2)], vec![vec![1]], false), ["01100", "01100", "01100"]);
        assert_eq!(paint(Tool::Fill, vec![(0, 0)], vec![vec![1]], false), ["11111", "11111", "11111"]);
        // A stamp of two tiles.
        assert_eq!(paint(Tool::Pencil, vec![(3, 2)], vec![vec![1, 0]], false), ["00000", "00100", "00010"]);
        assert_eq!(paint(Tool::Box, vec![(0, 0), (4, 0)], vec![vec![1, 0]], false), ["10101", "00100", "00000"]);
        // By chance, but the same each time.
        let r = paint(Tool::Box, vec![(0, 0), (4, 2)], vec![vec![0, 1]], true);
        assert_eq!(r, paint(Tool::Box, vec![(0, 0), (4, 2)], vec![vec![0, 1]], true));
        assert!(r.concat().contains('0') && r.concat().contains('1'), "{r:?}");
        let mut x = w.clone();
        assert!(x.edit(WorldEdit::Paint { map: 0, tool: Tool::Pencil, points: vec![(0, 0)], brush: vec![vec![9]], random: false, seed: 0 }).is_err());
    }

    #[test]
    fn maps_and_objects() {
        let w = sample();
        let e = edited(&w, WorldEdit::Map { map: 0, name: "DEEP_CAVE".into(), width: 3, height: 4 });
        assert_eq!(rows(&e.maps[0]), ["000", "001", "000", "000"]);
        let e = edited(&w, WorldEdit::AddMap { copy: Some(0), name: "CAVE".into(), width: 5, height: 3 });
        assert_eq!((e.maps[2].name.as_str(), &e.maps[2].cells), ("CAVE_2", &w.maps[0].cells));
        let e = edited(&w, WorldEdit::RemoveMap { map: 0 });
        assert_eq!(e.maps.len(), 1);
        let mut x = w.clone();
        assert!(x.edit(WorldEdit::Map { map: 0, name: "HALL".into(), width: 3, height: 3 }).is_err());
        assert!(x.edit(WorldEdit::Map { map: 0, name: "CAVE".into(), width: 300, height: 3 }).is_err());

        // A field more, one renamed: the values stay where the names are the same.
        let mut kinds = w.kinds.clone();
        kinds[0].fields.insert(0, crate::world::Field { name: "points".into(), kind: crate::world::FieldKind::U16 });
        kinds[0].fields[2].name = "large".into();
        let e = edited(&w, WorldEdit::Kinds { kinds });
        assert_eq!(e.maps[0].objects[0].values, [0, 3, 0]);
        let e = edited(&w, WorldEdit::Kinds { kinds: vec![] });
        assert!(e.maps[0].objects.is_empty());
        let o = Object { kind: "ENEMY".into(), x: 1, y: 2, values: vec![255, 1] };
        let e = edited(&w, WorldEdit::Objects { map: 1, objects: vec![o.clone()] });
        assert_eq!(e.maps[1].objects, [o]);
        assert!(x.edit(WorldEdit::Objects { map: 1, objects: vec![Object { kind: "ENEMY".into(), x: 1, y: 2, values: vec![256, 1] }] }).is_err());
    }
}
