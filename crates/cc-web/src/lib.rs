//! The editors' engine in the window, as WebAssembly. One function: a question and an answer,
//! both JSON. Nothing is remembered here; the file's text is in the window.

use cc_assets::edit::{Change, Edit, difference};
use cc_assets::picture::{Mode, Picture as Image, PictureEdit};
use cc_assets::sheet::{Sheet, Sprite};
use cc_assets::song::Song;
use cc_assets::song_edit::SongEdit;
use cc_assets::world::World;
use cc_assets::world_edit::{WorldEdit, paint_cells};
use cc_paint::{Picture, Point, Tool, Turn};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "ask", rename_all = "camelCase")]
enum Question {
    /// Messages in German or English from now on.
    Language {
        german: bool,
    },
    /// What is in a file?
    Read {
        text: String,
    },
    /// Which lines change?
    Edit {
        text: String,
        edit: Edit,
    },
    Draw {
        width: usize,
        dots: String,
        tool: Tool,
        points: Vec<Point>,
        dot: u8,
    },
    Turn {
        width: usize,
        dots: String,
        turn: Turn,
        wide: usize,
    },
    Name {
        text: String,
    },
    /// The same for a world of characters, tiles and maps.
    ReadWorld {
        text: String,
    },
    EditWorld {
        text: String,
        edit: WorldEdit,
    },
    /// Music and sound effects.
    ReadSong {
        text: String,
    },
    EditSong {
        text: String,
        edit: SongEdit,
    },
    /// The text of a song with only an instrument of the library and its demo, to listen to it.
    PresetSong {
        sound: cc_assets::presets::Sound,
    },
    /// A picture for the whole screen.
    ReadPicture {
        text: String,
    },
    EditPicture {
        text: String,
        edit: PictureEdit,
        /// The layer it changes, from the bottom; without one the top.
        #[serde(default = "top")]
        layer: usize,
    },
    /// What a tool would do to a picture, while the mouse moves: without its text, which is long.
    DrawPicture {
        picture: ShownPicture,
        edit: PictureEdit,
    },
    /// A brush turned: dots row by row, None where nothing is.
    TurnBrush {
        width: usize,
        dots: Vec<Option<u8>>,
        #[serde(default)]
        colors: Vec<u8>,
        turn: BrushTurn,
        wide: usize,
    },
    /// A brush of colours in another size: each new dot gets the colour nearest to the mean of the old ones it
    /// covers; where most of them are empty, it is empty. PETSCII brushes take the nearest place instead.
    ScaleBrush {
        width: usize,
        dots: Vec<Option<u8>>,
        #[serde(default)]
        colors: Vec<u8>,
        #[serde(rename = "newWidth")]
        new_width: usize,
        #[serde(rename = "newHeight")]
        new_height: usize,
        #[serde(default)]
        palette: cc_assets::picture::PaletteName,
    },
    /// The cycles of each line of a `.s` file, for the editor's margin: `[least, most, "text"]` or null.
    /// `includes`: the texts of the files it includes, by the names in its `.include` lines.
    Cycles {
        text: String,
        #[serde(default)]
        includes: std::collections::HashMap<String, String>,
    },
    /// What a tool would do to a map's cells, while the mouse moves.
    Paint {
        width: usize,
        cells: Vec<u8>,
        tool: Tool,
        points: Vec<Point>,
        brush: Vec<Vec<u8>>,
        #[serde(default)]
        random: bool,
        #[serde(default)]
        seed: u32,
    },
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
enum BrushTurn {
    FlipHorizontally,
    FlipVertically,
    /// A quarter, clockwise.
    Quarter,
}

/// A picture as the window has it: dots and colours as hexadecimal digits, two for each PETSCII code.
#[derive(Serialize, Deserialize)]
struct ShownPicture {
    mode: Mode,
    /// Colours as the chip counts them.
    background: u8,
    border: u8,
    lower: bool,
    dots: String,
    colors: String,
    /// FLI: the background of each line, a digit for each.
    #[serde(default)]
    backgrounds: String,
    /// Characters: the colours all fields share besides the background.
    #[serde(default)]
    shared: Vec<u8>,
    /// Characters: how many shapes the picture has; the set has room for 256, ECM 64.
    #[serde(default, skip_deserializing)]
    shapes: usize,
    /// The layers from the bottom up, without their dots: `dots` is what they show. Empty: the picture has one.
    #[serde(default, skip_deserializing)]
    layers: Vec<ShownLayer>,
    /// Where the C64 can't show the colours: fields of 8 x 8 screen dots, in FLI and AFLI pieces of a line, 8 x 1.
    /// By their number, 40 in each row of them.
    #[serde(default, skip_deserializing)]
    clashes: Vec<usize>,
    #[serde(default, skip_deserializing, rename = "clashHeight")]
    clash_height: usize,
}

const HEX: &[u8; 16] = b"0123456789ABCDEF";

fn to_hex(values: &[u8], two: bool) -> String {
    let mut s = String::with_capacity(values.len() * if two { 2 } else { 1 });
    for v in values {
        if two {
            s.push(HEX[(v >> 4) as usize] as char);
        }
        s.push(HEX[(v & 15) as usize] as char);
    }
    s
}

fn from_hex(text: &str, two: bool) -> Vec<u8> {
    let digit = |b: u8| (b as char).to_digit(16).unwrap_or(0) as u8;
    if two { text.as_bytes().chunks(2).map(|p| digit(p[0]) << 4 | p.get(1).map_or(0, |b| digit(*b))).collect() } else { text.bytes().map(digit).collect() }
}

#[derive(Serialize, Default)]
struct ShownLayer {
    name: String,
    hidden: bool,
}

fn top() -> usize {
    usize::MAX
}

fn shown_picture(p: &Image) -> ShownPicture {
    let petscii = p.mode == Mode::Petscii;
    ShownPicture {
        mode: p.mode,
        background: p.background as u8,
        border: p.border as u8,
        lower: p.lower,
        dots: to_hex(&p.dots, petscii),
        colors: to_hex(&p.colors, false),
        backgrounds: to_hex(&p.backgrounds, false),
        shared: p.shared.clone(),
        shapes: p.mode.chars().map_or(0, |k| cc_vic::chars::used(k, &p.char_colors(), &p.dots)),
        layers: p.layers.iter().map(|l| ShownLayer { name: l.name.clone(), hidden: l.hidden }).collect(),
        clashes: p.clashes(),
        clash_height: p.mode.clash_height(),
    }
}

fn from_shown(s: ShownPicture) -> Result<Image, Value> {
    let petscii = s.mode == Mode::Petscii;
    let color = cc_vic::Color::from_nibble;
    let p = Image {
        mode: s.mode,
        background: color(s.background),
        border: color(s.border),
        lower: s.lower,
        dots: from_hex(&s.dots, petscii),
        colors: from_hex(&s.colors, false),
        backgrounds: from_hex(&s.backgrounds, false),
        shared: s.shared.iter().map(|c| c & 15).collect(),
        layers: vec![],
    };
    let size = s.mode.width() * s.mode.height() * s.mode.frames();
    if p.dots.len() != size
        || (petscii && p.colors.len() != size)
        || (s.mode.line_backgrounds() && p.backgrounds.len() != s.mode.height())
        || s.mode.chars().is_some_and(|k| p.shared.len() != k.shared())
    {
        return Err(json!({ "text": cc_lang::t!("this picture has the wrong number of dots") }));
    }
    Ok(p)
}

/// Turns a brush; it stays in its own box, which turns with it.
fn turn_brush(width: usize, dots: &[Option<u8>], colors: &[u8], turn: BrushTurn, wide: usize) -> Value {
    let w = width.max(1);
    let h = dots.len().div_ceil(w);
    let at = |x: usize, y: usize| y * w + x;
    let (nw, order): (usize, Vec<usize>) = match turn {
        BrushTurn::FlipHorizontally => (w, (0..h).flat_map(|y| (0..w).rev().map(move |x| at(x, y))).collect()),
        BrushTurn::FlipVertically => (w, (0..h).rev().flat_map(|y| (0..w).map(move |x| at(x, y))).collect()),
        BrushTurn::Quarter => {
            // In small square dots, so that wide dots turn as the eye sees them.
            let wide = wide.max(1);
            let (sw, sh) = (w * wide, h);
            // Turned: sh small dots across, sw down; then back into wide dots.
            let nw = sh.div_ceil(wide);
            let order = (0..sw).flat_map(|ny| (0..nw).map(move |nx| (nx, ny))).map(|(nx, ny)| {
                let (sx, sy) = ((nx * wide).min(sh - 1), ny);
                // Clockwise: the new column is the old row from the bottom, the new row the old column.
                let (ox, oy) = (sy, sh - 1 - sx);
                at(ox / wide, oy)
            });
            (nw, order.collect())
        }
    };
    let dots: Vec<Option<u8>> = order.iter().map(|i| dots.get(*i).copied().flatten()).collect();
    let colors: Vec<u8> = if colors.is_empty() { vec![] } else { order.iter().map(|i| colors.get(*i).copied().unwrap_or(0)).collect() };
    json!({ "width": nw, "dots": dots, "colors": colors })
}

fn scale_brush(width: usize, dots: &[Option<u8>], colors: &[u8], (nw, nh): (usize, usize), palette: &cc_vic::Palette) -> Value {
    let w = width.max(1);
    let h = dots.len().div_ceil(w).max(1);
    let (nw, nh) = (nw.clamp(1, 320), nh.clamp(1, 200));
    let lab = palette.map(cc_vic::oklab);
    let petscii = !colors.is_empty();
    let mut new_dots = Vec::with_capacity(nw * nh);
    let mut new_colors = Vec::with_capacity(if petscii { nw * nh } else { 0 });
    for y in 0..nh {
        for x in 0..nw {
            // The old dots under the new one: at least the one at its middle.
            let (x0, x1) = (x * w / nw, ((x + 1) * w).div_ceil(nw).max(x * w / nw + 1).min(w));
            let (y0, y1) = (y * h / nh, ((y + 1) * h).div_ceil(nh).max(y * h / nh + 1).min(h));
            if petscii {
                let i = ((y0 + y1) / 2) * w + (x0 + x1) / 2;
                new_dots.push(dots.get(i).copied().flatten());
                new_colors.push(colors.get(i).copied().unwrap_or(0));
                continue;
            }
            let under: Vec<Option<u8>> = (y0..y1).flat_map(|oy| (x0..x1).map(move |ox| oy * w + ox)).map(|i| dots.get(i).copied().flatten()).collect();
            let full: Vec<u8> = under.iter().flatten().copied().collect();
            if full.len() * 2 < under.len() || full.is_empty() {
                new_dots.push(None);
                continue;
            }
            let mean = full.iter().fold([0.0f32; 3], |m, c| {
                let l = lab[*c as usize & 15];
                [m[0] + l[0], m[1] + l[1], m[2] + l[2]]
            });
            let mean = mean.map(|v| v / full.len() as f32);
            let distance = |c: usize| (0..3).map(|k| (lab[c][k] - mean[k]).powi(2)).sum::<f32>();
            let best = (0..16).min_by(|a, b| distance(*a).total_cmp(&distance(*b))).unwrap_or(0);
            new_dots.push(Some(best as u8));
        }
    }
    json!({ "width": nw, "dots": new_dots, "colors": new_colors })
}

/// Dots go over the border as digits: short, and quick to read.
fn digits(dots: &[u8]) -> String {
    dots.iter().map(|d| (b'0' + d.min(&9)) as char).collect()
}

fn dots(digits: &str) -> Vec<u8> {
    digits.bytes().map(|b| b.saturating_sub(b'0')).collect()
}

#[derive(Serialize)]
struct Shown {
    name: String,
    color: u8,
    multicolor: bool,
    wide: bool,
    tall: bool,
    hold: u8,
    play: cc_assets::sheet::Play,
    overlay: Option<u8>,
    frames: Vec<[String; 2]>,
    /// Each frame's own hold; null: the sprite's.
    holds: Vec<Option<u8>>,
}

fn shown(s: &Sprite) -> Shown {
    use cc_vic::sprite::dots;
    let frames = s.frames.iter().map(|f| [digits(&dots(&f.shape, s.multicolor)), digits(&dots(&f.overlay, false))]).collect();
    Shown {
        name: s.name.clone(),
        color: s.color as u8,
        multicolor: s.multicolor,
        wide: s.wide,
        tall: s.tall,
        hold: s.hold,
        play: s.play,
        overlay: s.overlay.map(|c| c as u8),
        frames,
        holds: s.frames.iter().map(|f| f.hold).collect(),
    }
}

fn change(old: &str, new: &Sheet) -> Option<Change> {
    difference(old, &new.write())
}

fn read_song(text: &str) -> Result<Song, Value> {
    Song::read(text).map_err(|p| json!({ "text": p.text, "line": p.line, "column": p.column }))
}

fn answer(q: Question) -> Result<Value, Value> {
    let read = |t: &str| Sheet::read(t).map_err(|p| json!({ "text": p.text, "line": p.line, "column": p.column }));
    Ok(match q {
        Question::Read { text } => {
            let s = read(&text)?;
            json!({
                "background": s.background as u8,
                "multicolor0": s.multicolor0 as u8,
                "multicolor1": s.multicolor1 as u8,
                "sprites": s.sprites.iter().map(shown).collect::<Vec<_>>(),
                "stage": s.stage,
                "needed": cc_assets::stage::needed(&s),
                "crowded": cc_assets::stage::crowded(&s),
            })
        }
        Question::Edit { text, edit } => {
            let mut s = read(&text)?;
            s.edit(edit).map_err(|e| json!({ "text": e }))?;
            json!(change(&text, &s))
        }
        Question::Draw { width, dots: d, tool, points, dot } => {
            let mut p = Picture::new(width, dots(&d));
            p.draw(tool, &points, dot);
            json!(digits(&p.dots))
        }
        Question::Turn { width, dots: d, turn, wide } => {
            let mut p = Picture::new(width, dots(&d));
            p.turn(turn, wide);
            json!(digits(&p.dots))
        }
        Question::Language { german } => {
            cc_lang::set_german(german);
            Value::Null
        }
        Question::Name { text } => json!(cc_assets::to_name(&text)),
        Question::Cycles { text, includes } => {
            json!(
                cc_6502::timing::of_lines_with(&text, &|name| includes.get(name).cloned())
                    .iter()
                    .map(|c| c.map(|c| json!([c.least, c.most(), c.to_string()])))
                    .collect::<Vec<_>>()
            )
        }
        Question::ReadWorld { text } => {
            let w = read_world(&text)?;
            world(&w)
        }
        Question::EditWorld { text, edit } => {
            let mut w = read_world(&text)?;
            w.edit(edit).map_err(|e| json!({ "text": e }))?;
            json!(difference(&text, &w.write()))
        }
        Question::ReadSong { text } => json!(read_song(&text)?.shown()),
        Question::EditSong { text, edit } => {
            let mut s = read_song(&text)?;
            s.edit(edit).map_err(|e| json!({ "text": e }))?;
            json!(difference(&text, &s.write()))
        }
        Question::PresetSong { sound } => json!(cc_assets::presets::demo_song(sound).write()),
        Question::ReadPicture { text } => json!(shown_picture(&read_picture(&text)?)),
        Question::EditPicture { text, edit, layer } => {
            let mut p = read_picture(&text)?;
            p.edit_in(&edit, layer).map_err(|e| json!({ "text": e }))?;
            json!(difference(&text, &p.write()))
        }
        Question::DrawPicture { picture, edit } => {
            let mut p = from_shown(picture)?;
            p.edit(&edit).map_err(|e| json!({ "text": e }))?;
            json!(shown_picture(&p))
        }
        Question::TurnBrush { width, dots, colors, turn, wide } => turn_brush(width, &dots, &colors, turn, wide),
        Question::ScaleBrush { width, dots, colors, new_width, new_height, palette } => {
            scale_brush(width, &dots, &colors, (new_width, new_height), palette.colors())
        }
        Question::Paint { width, mut cells, tool, points, brush, random, seed } => {
            paint_cells(width, &mut cells, tool, &points, &brush, random.then_some(seed));
            json!(cells)
        }
    })
}

fn read_picture(t: &str) -> Result<Image, Value> {
    Image::read(t).map_err(|p| json!({ "text": p.text, "line": p.line, "column": p.column }))
}

fn read_world(t: &str) -> Result<World, Value> {
    World::read(t).map_err(|p| json!({ "text": p.text, "line": p.line, "column": p.column }))
}

/// Everything, in numbers: colours as the chip counts them, dots as digits.
fn world(w: &World) -> Value {
    let blocks = w.blocks();
    json!({
        "background": w.background as u8,
        "multicolor0": w.multicolor0 as u8,
        "multicolor1": w.multicolor1 as u8,
        "flags": w.flags,
        "characters": w.characters.iter().map(|c| json!({
            "dots": digits(&cc_assets::world_edit::dots(c)),
            "multicolor": c.multicolor,
            "flags": c.flags,
        })).collect::<Vec<_>>(),
        "tileWidth": w.tile_width,
        "tileHeight": w.tile_height,
        "tiles": w.tiles.iter().map(|t| json!({
            "name": t.name,
            "characters": t.characters,
            "colors": t.colors.iter().map(|c| *c as u8).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "kinds": w.kinds,
        "maps": w.maps,
        "rules": blocks.as_ref().err().cloned().unwrap_or_default(),
        "blocks": blocks.ok().map(|b| b.blocks.len()),
    })
}

/// `{"ok": …}` or `{"error": {"text", "line", "column"}}`.
pub fn ask(question: &[u8]) -> Vec<u8> {
    let a = serde_json::from_slice(question).map_err(|e| json!({ "text": e.to_string() })).and_then(answer);
    match a {
        Ok(v) => json!({ "ok": v }),
        Err(e) => json!({ "error": e }),
    }
    .to_string()
    .into_bytes()
}

/// Room for a question of so many bytes. The window writes it there and calls [`answer_to`].
#[unsafe(no_mangle)]
pub extern "C" fn room(bytes: usize) -> *mut u8 {
    Box::into_raw(vec![0_u8; bytes].into_boxed_slice()).cast()
}

/// Takes the question back and gives the answer: where it is in the upper half, its length in
/// the lower. The window gives it back with [`done`].
///
/// # Safety
/// `at` comes from [`room`] with the same number of bytes, and is used once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn answer_to(at: *mut u8, bytes: usize) -> u64 {
    // SAFETY: as promised above.
    let question = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(at, bytes)) };
    let a = ask(&question).into_boxed_slice();
    let n = a.len() as u64;
    (Box::into_raw(a).cast::<u8>() as u64) << 32 | n
}

/// # Safety
/// `at` and `bytes` come from [`answer_to`], and are used once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn done(at: *mut u8, bytes: usize) {
    // SAFETY: as promised above.
    drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(at, bytes)) });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get(q: Value) -> Value {
        serde_json::from_slice(&ask(q.to_string().as_bytes())).unwrap()
    }

    #[test]
    fn questions_and_answers() {
        let empty = Sheet::default().write();
        let c = get(json!({ "ask": "edit", "text": empty, "edit": { "op": "addSprite", "at": 0, "copy": null, "name": "SHIP" } }));
        let (first, new) = (c["ok"]["first"].as_u64().unwrap() as usize, c["ok"]["text"].as_str().unwrap());
        let mut lines: Vec<&str> = empty.split_inclusive('\n').collect();
        lines.insert(first, new);
        let s = get(json!({ "ask": "read", "text": lines.concat() }));
        assert_eq!(s["ok"]["sprites"][0]["name"], "SHIP");
        assert_eq!(s["ok"]["sprites"][0]["frames"][0][0].as_str().unwrap().len(), 504);
        assert_eq!(get(json!({ "ask": "draw", "width": 3, "dots": "000", "tool": "line", "points": [[0, 0], [1, 0]], "dot": 2 })), json!({ "ok": "220" }));
        assert_eq!(get(json!({ "ask": "turn", "width": 3, "dots": "120", "turn": "right", "wide": 1 })), json!({ "ok": "012" }));
        assert_eq!(get(json!({ "ask": "read", "text": "(" }))["error"]["line"], 1);
        assert!(get(json!({ "ask": "what" }))["error"]["text"].is_string());
        // A brush half as big: its colours come from the palette, ours or one of VICE's.
        let brush = json!({ "ask": "scaleBrush", "width": 2, "dots": [1, 1, 1, 1], "colors": [], "newWidth": 1, "newHeight": 1 });
        let grey: Vec<[u8; 3]> = (0..16).map(|i| [i * 17; 3]).collect();
        for palette in [json!("pepto"), json!({ "colors": grey })] {
            let mut q = brush.clone();
            q["palette"] = palette;
            assert_eq!(get(q)["ok"]["dots"], json!([1]));
        }

        let empty = World::default().write();
        let w = get(json!({ "ask": "readWorld", "text": empty }));
        assert_eq!(w["ok"]["characters"][0]["dots"].as_str().unwrap().len(), 64);
        assert_eq!((w["ok"]["maps"][0]["width"].as_u64(), w["ok"]["blocks"].as_u64()), (Some(20), Some(1)));
        let c = get(json!({ "ask": "editWorld", "text": empty, "edit": { "op": "addTile", "copy": null, "name": "WALL" } }));
        assert!(c["ok"]["text"].as_str().unwrap().contains("\"WALL\""), "{c}");
        let p = get(json!({ "ask": "paint", "width": 3, "cells": [0, 0, 0, 0, 0, 0], "tool": "box", "points": [[1, 0], [2, 1]], "brush": [[5]] }));
        assert_eq!(p["ok"], json!([0, 5, 5, 0, 5, 5]));
        assert!(get(json!({ "ask": "editWorld", "text": empty, "edit": { "op": "removeMap", "map": 0 } }))["error"]["text"].is_string());
    }

    #[test]
    fn cycles_for_the_margin() {
        let c = get(json!({ "ask": "cycles", "text": "loop:\n  lda table,x ; why\n  bne loop" }));
        assert_eq!(c["ok"], json!([null, [4, 5, "4+"], [2, 4, "2/3"]]));
    }

    #[test]
    fn songs() {
        let text = Song::new().write();
        let shown = get(json!({ "ask": "readSong", "text": text }));
        assert_eq!(shown["ok"]["patterns"][0][0], "E-4 01 ...");
        assert_eq!(shown["ok"]["model"], "Mos6581");
        let mut rows = shown["ok"]["patterns"][0].clone();
        rows[0] = json!("F-4 01 ...");
        let c = get(json!({ "ask": "editSong", "text": text, "edit": { "op": "pattern", "index": 0, "rows": rows } }));
        assert_eq!(c["ok"]["text"].as_str().unwrap().trim(), "\"F-4 01 ...\",");
        let e = get(json!({ "ask": "editSong", "text": text, "edit": { "op": "addEffect", "preset": "explosion" } }));
        assert!(e["ok"]["text"].as_str().unwrap().contains("EXPLOSION"));
        assert!(get(json!({ "ask": "readSong", "text": "(" }))["error"]["line"].is_number());
        assert!(get(json!({ "ask": "presetSong", "sound": "majorChord" }))["ok"].as_str().unwrap().contains("MAJOR_CHORD"));
    }

    #[test]
    fn pictures() {
        let empty = Image::new(Mode::Hires).write();
        let p = get(json!({ "ask": "readPicture", "text": empty }));
        assert_eq!((p["ok"]["mode"].as_str(), p["ok"]["dots"].as_str().unwrap().len(), p["ok"]["background"].as_u64()), (Some("Hires"), 64000, Some(0)));
        let draw = json!({ "op": "draw", "tool": "line", "points": [[0, 0], [2, 0]], "color": 10 });
        let c = get(json!({ "ask": "editPicture", "text": empty, "edit": draw }));
        assert!(c["ok"]["text"].as_str().unwrap().starts_with("        \"AAA000"), "{c}");
        let mut shown = p["ok"].clone();
        let d = get(json!({ "ask": "drawPicture", "picture": shown, "edit": draw }));
        assert!(d["ok"]["dots"].as_str().unwrap().starts_with("AAA0"));
        shown["dots"] = json!("00");
        assert!(get(json!({ "ask": "drawPicture", "picture": shown, "edit": draw }))["error"]["text"].is_string());

        let t = get(json!({ "ask": "readPicture", "text": Image::new(Mode::Petscii).write() }));
        assert_eq!((&t["ok"]["dots"].as_str().unwrap()[..4], t["ok"]["colors"].as_str().unwrap().len()), ("2020", 1000));
        let d = get(
            json!({ "ask": "drawPicture", "picture": t["ok"], "edit": { "op": "draw", "tool": "pencil", "points": [[1, 0]], "code": 255, "color": null } }),
        );
        assert_eq!(&d["ok"]["dots"].as_str().unwrap()[..6], "20FF20");

        // FLI: a background for each line, and clashes in pieces of a line.
        let f = get(json!({ "ask": "readPicture", "text": Image::new(Mode::Fli).write() }));
        assert_eq!(
            (f["ok"]["backgrounds"].as_str().unwrap().len(), f["ok"]["clashHeight"].as_u64(), f["ok"]["dots"].as_str().unwrap().len()),
            (200, Some(1), 32000)
        );
        let three = json!({ "op": "draw", "tool": "line", "points": [[20, 5], [23, 5]], "color": 3 });
        let mut g = get(json!({ "ask": "drawPicture", "picture": f["ok"], "edit": three }))["ok"].clone();
        for (x, c) in [(21, 4), (22, 5)] {
            g = get(json!({ "ask": "drawPicture", "picture": g, "edit": { "op": "draw", "tool": "pencil", "points": [[x, 5]], "color": c } }))["ok"].clone();
        }
        // Drawing follows the rules: the piece keeps 3 colours besides the line's background, the last one drawn among them.
        assert_eq!(g["clashes"], json!([]));
        let piece = &g["dots"].as_str().unwrap()[5 * 160 + 20..][..4];
        assert!(piece.contains('5') && piece.chars().collect::<std::collections::HashSet<_>>().len() <= 3, "{piece}");
        let mut wrong = f["ok"].clone();
        wrong["backgrounds"] = json!("0");
        assert!(get(json!({ "ask": "drawPicture", "picture": wrong, "edit": three }))["error"]["text"].is_string());
    }

    #[test]
    fn brushes_scale() {
        let scale = |w: usize, dots: Vec<Option<u8>>, nw: usize, nh: usize| {
            get(json!({ "ask": "scaleBrush", "width": w, "dots": dots, "newWidth": nw, "newHeight": nh }))["ok"].clone()
        };
        // Twice as big: each dot four times.
        let b = scale(2, vec![Some(1), None, Some(2), Some(6)], 4, 4);
        assert_eq!(b["width"], 4);
        assert_eq!(b["dots"], json!([1, 1, null, null, 1, 1, null, null, 2, 2, 6, 6, 2, 2, 6, 6]));
        // Half as big: black and white become a grey; mostly empty stays empty.
        let b = scale(2, vec![Some(0), Some(1), Some(1), Some(0)], 1, 1);
        assert!([11, 12].contains(&b["dots"][0].as_u64().unwrap()), "{b}");
        assert_eq!(scale(2, vec![Some(0), None, None, None], 1, 1)["dots"], json!([null]));
        // PETSCII: the codes stay as they are, with their colours.
        let b = get(json!({ "ask": "scaleBrush", "width": 2, "dots": [1, 2], "colors": [3, 4], "newWidth": 4, "newHeight": 1 }))["ok"].clone();
        assert_eq!((b["dots"].clone(), b["colors"].clone()), (json!([1, 1, 2, 2]), json!([3, 3, 4, 4])));
    }

    #[test]
    fn brushes_turn() {
        let turn = |w: usize, dots: Vec<Option<u8>>, turn: &str, wide: usize| {
            get(json!({ "ask": "turnBrush", "width": w, "dots": dots, "turn": turn, "wide": wide }))["ok"].clone()
        };
        // 1 2 3        4 1
        // 4 5 .   ->   5 2
        //              . 3
        let b = turn(3, vec![Some(1), Some(2), Some(3), Some(4), Some(5), None], "quarter", 1);
        assert_eq!((b["width"].clone(), b["dots"].clone()), (json!(2), json!([4, 1, 5, 2, null, 3])));
        let b = turn(3, vec![Some(1), Some(2), Some(3), Some(4), Some(5), None], "flipHorizontally", 1);
        assert_eq!(b["dots"], json!([3, 2, 1, null, 5, 4]));
        // Two wide dots side by side, one row: upright, four rows of one wide dot.
        let b = turn(2, vec![Some(1), Some(2)], "quarter", 2);
        assert_eq!((b["width"].clone(), b["dots"].clone()), (json!(1), json!([1, 1, 2, 2])));
    }
}
