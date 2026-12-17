//! Characters and maps from and for other programs: character sets as bytes, and pictures that
//! become characters, tiles and a map.

use std::collections::HashMap;

use cc_assets::free_name;
use cc_assets::world::{CHARACTERS, Character, MOST_BLOCKS, TILES, Tile, World};
use cc_vic::Color;

use crate::{kind, picture};

/// What files can have. `.64c` and `.prg` have the address they belong to before the bytes.
pub const EXTENSIONS: [&str; 5] = ["png", "bin", "64c", "chr", "prg"];

/// What a world gives away.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Part {
    /// 8 bytes for each character.
    Characters,
    /// A byte for each tile of the map, row by row.
    Map,
}

/// Puts what the file has into the world: a set of characters in place of the first ones, or a
/// picture as the map `map`, with the characters and tiles it needs behind those there are.
pub fn import(world: &mut World, map: usize, file: &str, data: &[u8]) -> Result<(), String> {
    match kind(file).as_str() {
        "bin" | "64c" | "chr" | "prg" => characters(world, data),
        "png" => from_picture(world, map, data),
        _ => Err(cc_lang::t!("these files can be read: {}", EXTENSIONS.join(", "))),
    }
}

pub fn export(world: &World, part: Part, map: usize) -> Result<Vec<u8>, String> {
    Ok(match part {
        Part::Characters => world.characters.iter().flat_map(|c| c.dots).collect(),
        Part::Map => world.maps.get(map).ok_or_else(|| cc_lang::t!("this map isn't there any more"))?.cells.clone(),
    })
}

fn characters(world: &mut World, data: &[u8]) -> Result<(), String> {
    // The address in front of the bytes, as the SDK's `Characters::from_file` takes it.
    let bytes = if data.len() % 8 == 2 { &data[2..] } else { data };
    if bytes.is_empty() || bytes.len() % 8 != 0 || bytes.len() > CHARACTERS * 8 {
        return Err(cc_lang::t!(
            "a set of characters has 8 bytes for each, up to {CHARACTERS}, and perhaps 2 more at the beginning. This file has {}",
            data.len()
        ));
    }
    for (i, dots) in bytes.as_chunks::<8>().0.iter().copied().enumerate() {
        match world.characters.get_mut(i) {
            Some(c) => c.dots = dots,
            None => world.characters.push(Character { dots, ..Character::default() }),
        }
    }
    Ok(())
}

/// The picture's characters must each have one color besides the background, and the blocks of
/// 2 x 2 characters one, as the C64 scrolls them.
fn from_picture(world: &mut World, map: usize, data: &[u8]) -> Result<(), String> {
    let (w, h, dots) = picture::colors(data)?;
    let (tw, th) = (world.tile_width as usize * 8, world.tile_height as usize * 8);
    if w % tw != 0 || h % th != 0 {
        return Err(cc_lang::t!("with tiles of {tw} x {th} dots, the picture must be a multiple of that. It has {w} x {h} dots"));
    }
    let (columns, rows) = (w / tw, h / th);
    let (most_c, most_r) = (MOST_BLOCKS * 2 / world.tile_width as usize, MOST_BLOCKS * 2 / world.tile_height as usize);
    if columns > most_c || rows > most_r {
        return Err(cc_lang::t!("a map can have up to {most_c} x {most_r} tiles of this size, and the picture has {columns} x {rows}"));
    }
    if map >= world.maps.len() {
        return Err(cc_lang::t!("this map isn't there any more"));
    }
    // The background is the color that is there most.
    let mut count: HashMap<Color, usize> = HashMap::new();
    dots.iter().flatten().for_each(|c| *count.entry(*c).or_default() += 1);
    let background = count.into_iter().max_by_key(|(c, n)| (*n, std::cmp::Reverse(*c as u8))).map_or(world.background, |(c, _)| c);
    let dot = |x: usize, y: usize| dots[y * w + x].unwrap_or(background);

    // Each character: its dots, and its color if it has dots.
    let (across, down) = (w / 8, h / 8);
    let mut grid: Vec<([u8; 8], Option<Color>)> = vec![];
    for row in 0..down {
        for column in 0..across {
            let mut c = ([0; 8], None);
            for y in 0..8 {
                for x in 0..8 {
                    let d = dot(column * 8 + x, row * 8 + y);
                    if d == background {
                        continue;
                    }
                    if c.1.is_some_and(|o| o != d) {
                        return Err(cc_lang::t!(
                            "the character in column {column}, row {row} (dots {}, {}) has more than one color besides the background. A character has one; pictures in multicolor can't be read yet",
                            column * 8,
                            row * 8
                        ));
                    }
                    c.1 = Some(d);
                    c.0[y] |= 0x80 >> x;
                }
            }
            grid.push(c);
        }
    }
    // The characters that are new, behind the others.
    let mut numbers = vec![];
    for (dots, _) in &grid {
        let n = match world.characters.iter().position(|c| !c.multicolor && c.dots == *dots) {
            Some(n) => n,
            None => {
                if world.characters.len() == CHARACTERS {
                    return Err(cc_lang::t!("the picture needs more than the {CHARACTERS} characters that the C64 has, with those that are there already"));
                }
                world.characters.push(Character { dots: *dots, ..Character::default() });
                world.characters.len() - 1
            }
        };
        numbers.push(n as u8);
    }
    // The tiles, with a color for each block.
    let (cw, ch) = (world.tile_width as usize, world.tile_height as usize);
    let mut cells = vec![];
    for r in 0..rows {
        for c in 0..columns {
            let mut tile = Tile { name: String::new(), characters: vec![], colors: vec![] };
            for y in 0..ch {
                for x in 0..cw {
                    tile.characters.push(numbers[(r * ch + y) * across + c * cw + x]);
                }
            }
            for by in 0..ch / 2 {
                for bx in 0..cw / 2 {
                    let at = |x: usize, y: usize| grid[(r * ch + by * 2 + y) * across + c * cw + bx * 2 + x].1;
                    let mut colors = [at(0, 0), at(1, 0), at(0, 1), at(1, 1)].into_iter().flatten();
                    let first = colors.next();
                    if let Some(other) = colors.find(|o| Some(*o) != first) {
                        return Err(cc_lang::t!(
                            "the block of 2 x 2 characters at dots {}, {} has {} and {}: the C64 scrolls blocks with one color",
                            (c * cw + bx * 2) * 8,
                            (r * ch + by * 2) * 8,
                            first.map_or_else(String::new, Color::name),
                            other.name()
                        ));
                    }
                    tile.colors.push(first.unwrap_or(Color::LightGray));
                }
            }
            // Blocks without dots can take any color: one of a tile that is there already.
            let same = |t: &Tile| {
                t.characters == tile.characters && t.colors.iter().zip(&tile.colors).enumerate().all(|(b, (a, x))| a == x || block_is_empty(world, &tile, b))
            };
            let n = match world.tiles.iter().position(same) {
                Some(n) => n,
                None => {
                    if world.tiles.len() == TILES {
                        return Err(cc_lang::t!("the picture needs more than {TILES} different tiles, with those that are there already"));
                    }
                    tile.name = free_name("TILE_1", world.tiles.iter().map(|t| t.name.as_str()));
                    world.tiles.push(tile);
                    world.tiles.len() - 1
                }
            };
            cells.push(n as u8);
        }
    }
    world.background = background;
    let m = &mut world.maps[map];
    (m.width, m.height, m.cells) = (columns as u16, rows as u16, cells);
    Ok(())
}

/// No dots in the block's characters.
fn block_is_empty(w: &World, t: &Tile, b: usize) -> bool {
    let per_row = w.tile_width as usize / 2;
    let (x, y) = (b % per_row * 2, b / per_row * 2);
    let tw = w.tile_width as usize;
    [(x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1)].iter().all(|(x, y)| w.characters[t.characters[y * tw + x] as usize].dots == [0; 8])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(w: u32, h: u32, dot: impl Fn(u32, u32) -> [u8; 3]) -> Vec<u8> {
        let mut out = vec![];
        let mut e = png::Encoder::new(&mut out, w, h);
        e.set_color(png::ColorType::Rgb);
        let mut wr = e.write_header().unwrap();
        let data: Vec<u8> = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).flat_map(|(x, y)| dot(x, y)).collect();
        wr.write_image_data(&data).unwrap();
        drop(wr);
        out
    }

    fn rgb(c: Color) -> [u8; 3] {
        cc_vic::COLODORE[c as usize]
    }

    #[test]
    fn sets_of_characters() {
        let mut w = World::default();
        let mut file = vec![0x00, 0x30];
        file.extend((0..16).map(|i| i as u8));
        import(&mut w, 0, "font.64c", &file).unwrap();
        assert_eq!(w.characters.len(), 2);
        assert_eq!(w.characters[1].dots, [8, 9, 10, 11, 12, 13, 14, 15]);
        assert_eq!(export(&w, Part::Characters, 0).unwrap(), file[2..]);
        assert!(import(&mut w, 0, "x.bin", &[1, 2, 3]).unwrap_err().contains("8 bytes"));
        assert!(import(&mut w, 0, "x.doc", &[]).unwrap_err().contains("png, bin"));
    }

    #[test]
    fn a_picture_becomes_a_map() {
        // 4 x 2 tiles of 2 x 2 characters: green walls in the first row, the rest empty and blue.
        let picture = png(64, 32, |x, y| {
            if y < 16 && x < 32 && (x % 16 + y) % 3 == 0 {
                rgb(Color::Green)
            } else if y < 16 && x >= 32 && x % 2 == 0 {
                rgb(Color::Yellow)
            } else {
                rgb(Color::Blue)
            }
        });
        let mut w = World::default();
        import(&mut w, 0, "level.png", &picture).unwrap();
        assert_eq!(w.background, Color::Blue);
        let m = &w.maps[0];
        assert_eq!((m.width, m.height), (4, 2));
        assert_eq!(m.cells, [1, 1, 2, 2, 0, 0, 0, 0], "the empty tile that was there, and two new ones");
        assert_eq!(w.tiles[1].colors, [Color::Green]);
        assert_eq!((w.tiles[2].name.as_str(), w.tiles[2].colors.as_slice()), ("TILE_2", &[Color::Yellow][..]));
        assert_eq!(w.characters[w.tiles[2].characters[0] as usize].dots, [0xAA; 8]);
        assert_eq!(export(&w, Part::Map, 0).unwrap(), m.cells);
        assert_eq!(World::read(&w.write()), Ok(w.clone()));

        // Two colors in one block.
        let two = png(16, 16, |x, y| {
            if x == 0 && y == 0 {
                rgb(Color::Red)
            } else if x == 15 && y == 15 {
                rgb(Color::Green)
            } else {
                rgb(Color::Black)
            }
        });
        assert!(import(&mut World::default(), 0, "two.png", &two).unwrap_err().contains("has Red and Green"), "two colors");
        let odd = png(20, 16, |_, _| rgb(Color::Black));
        assert!(import(&mut World::default(), 0, "odd.png", &odd).unwrap_err().contains("multiple"));
    }
}
