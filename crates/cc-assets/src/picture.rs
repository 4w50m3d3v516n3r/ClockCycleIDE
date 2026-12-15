//! `*.picture.ron`: a picture for the whole screen. Hires and multicolour pictures have a colour for
//! each dot, as the person sees them; the C64's bytes are made from that ([`Picture::c64_file`]).
//! PETSCII pictures have a character and a colour for each place of the text screen.
//!
//! The file has a line for each row of dots, or of characters: a change of a few dots is a change of
//! a few lines, for undo and for `git diff`.

use std::fmt::Write;

use cc_paint::{Point, Tool};
use cc_vic::bitmap::{self, CELLS, COLUMNS, HEIGHT, ROWS};
use cc_vic::{COLODORE, Color, PEPTO, Palette};
use serde::{Deserialize, Serialize};

use crate::Problem;

/// A file with a higher number comes from a newer IDE.
pub const FORMAT: u32 = 1;
/// A space: what an empty text screen has.
pub const SPACE: u8 = 0x20;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    Hires,
    #[default]
    Multicolor,
    /// The C64's own characters, 40 x 25.
    Petscii,
}

impl Mode {
    pub fn bitmap(self) -> Option<bitmap::Mode> {
        match self {
            Mode::Hires => Some(bitmap::Mode::Hires),
            Mode::Multicolor => Some(bitmap::Mode::Multicolor),
            Mode::Petscii => None,
        }
    }

    /// Dots in a row; characters for PETSCII.
    pub fn width(self) -> usize {
        self.bitmap().map_or(COLUMNS, bitmap::Mode::width)
    }

    pub fn height(self) -> usize {
        if self == Mode::Petscii { ROWS } else { HEIGHT }
    }

    /// How many times a dot is as wide as high.
    pub fn wide(self) -> usize {
        if self == Mode::Multicolor { 2 } else { 1 }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub mode: Mode,
    /// For multicolour and PETSCII. A hires picture has none on the C64; here it is the colour of
    /// an empty picture.
    pub background: Color,
    pub border: Color,
    /// PETSCII: the set with small letters and capitals, not the one with capitals and graphics.
    pub lower: bool,
    /// Bitmaps: the colour of each dot, row by row. PETSCII: the screen code of each character.
    pub dots: Vec<u8>,
    /// PETSCII: the colour of each character. Empty for bitmaps.
    pub colors: Vec<u8>,
}

impl Picture {
    /// Empty: all background. PETSCII as the C64 starts: light blue on blue.
    pub fn new(mode: Mode) -> Picture {
        match mode {
            Mode::Petscii => Picture {
                mode,
                background: Color::Blue,
                border: Color::LightBlue,
                lower: false,
                dots: vec![SPACE; CELLS],
                colors: vec![Color::LightBlue as u8; CELLS],
            },
            _ => Picture { mode, background: Color::Black, border: Color::Black, lower: false, dots: vec![0; mode.width() * HEIGHT], colors: vec![] },
        }
    }

    /// The fields with more colours than the C64 can show there.
    pub fn clashes(&self) -> Vec<usize> {
        self.mode.bitmap().map(|m| bitmap::clashes(m, self.background as u8, &self.dots)).unwrap_or_default()
    }

    /// The bytes of a file that the SDK's `Picture` shows: Koala for multicolour, Art Studio for hires.
    /// Err: the fields with too many colours; or nothing, for PETSCII.
    pub fn c64_file(&self) -> Result<Vec<u8>, Vec<usize>> {
        let Some(mode) = self.mode.bitmap() else { return Err(vec![]) };
        let b = bitmap::encode(mode, self.background as u8, &self.dots)?;
        Ok(match mode {
            // Koala Painter: at $6000, the background at the end.
            bitmap::Mode::Multicolor => [&[0x00, 0x60][..], &b.bitmap, &b.screen, &b.colors, &[self.background as u8]].concat(),
            // Art Studio: at $2000, then the border and six bytes nobody uses.
            bitmap::Mode::Hires => [&[0x00, 0x20][..], &b.bitmap, &b.screen, &[self.border as u8], &[0; 6]].concat(),
        })
    }
}

/// Colours for "the nearest one".
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PaletteName {
    #[default]
    Colodore,
    Pepto,
}

impl PaletteName {
    pub fn colors(self) -> &'static Palette {
        match self {
            PaletteName::Colodore => &COLODORE,
            PaletteName::Pepto => &PEPTO,
        }
    }
}

/// Draw also mirrored: left and right, top and bottom, or both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct Mirror {
    #[serde(default)]
    pub across: bool,
    #[serde(default)]
    pub down: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Turn {
    FlipHorizontally,
    FlipVertically,
    Clear,
}

/// Places count in dots; for PETSCII in characters.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
pub enum PictureEdit {
    /// Bitmaps: with a colour. PETSCII: with a character, a colour, or both.
    Draw {
        tool: Tool,
        points: Vec<Point>,
        color: Option<u8>,
        #[serde(default)]
        code: Option<u8>,
        #[serde(default)]
        mirror: Mirror,
    },
    /// Dots by chance, `radius` small dots around each point.
    Spray {
        points: Vec<Point>,
        color: u8,
        radius: u8,
        seed: u32,
        #[serde(default)]
        mirror: Mirror,
    },
    /// A brush, row by row, with its top left corner at each of the places. None: nothing there.
    /// PETSCII: `dots` are codes, `colors` their colours.
    Stamp {
        places: Vec<Point>,
        width: usize,
        dots: Vec<Option<u8>>,
        #[serde(default)]
        colors: Vec<u8>,
        #[serde(default)]
        palette: PaletteName,
    },
    /// In multicolour the dots of the background change with it, as on the C64.
    Colors {
        background: Color,
        border: Color,
    },
    Lower {
        on: bool,
    },
    Turn {
        turn: Turn,
    },
    /// Each field with too many colours gets the ones that look most like them.
    Fix {
        #[serde(default)]
        palette: PaletteName,
    },
}

impl Picture {
    /// The points of a stroke, and their mirror images.
    fn mirrored(&self, points: &[Point], m: Mirror) -> Vec<Vec<Point>> {
        let (w, h) = (self.mode.width() as i32, self.mode.height() as i32);
        let mut all = vec![points.to_vec()];
        if m.across {
            all.push(points.iter().map(|(x, y)| (w - 1 - x, *y)).collect());
        }
        if m.down {
            all.extend(all.clone().into_iter().map(|p| p.into_iter().map(|(x, y)| (x, h - 1 - y)).collect()));
        }
        all
    }

    pub fn edit(&mut self, e: &PictureEdit) -> Result<(), String> {
        let (w, h) = (self.mode.width(), self.mode.height());
        let bits = self.mode.bitmap();
        let check = |c: u8| if c < 16 { Ok(c) } else { Err(format!("there is no colour {c}")) };
        match e {
            PictureEdit::Draw { tool, points, color, code, mirror } => {
                let strokes = self.mirrored(points, *mirror);
                match bits {
                    Some(m) => {
                        let Some(ink) = color.map(check).transpose()? else { return Err("drawing needs a colour".into()) };
                        let old = self.dots.clone();
                        let mut p = cc_paint::Picture::new(w, std::mem::take(&mut self.dots));
                        strokes.iter().for_each(|s| p.draw(*tool, s, ink));
                        self.dots = p.dots;
                        let touched = bitmap::changed(m, &old, &self.dots);
                        bitmap::keep(m, self.background as u8, &mut self.dots, &touched, ink);
                    }
                    None => {
                        let color = color.map(check).transpose()?;
                        for s in &strokes {
                            self.characters(*tool, s, *code, color);
                        }
                    }
                }
            }
            PictureEdit::Spray { points, color, radius, seed, mirror } => {
                let ink = check(*color)?;
                let Some(m) = bits else { return Err("PETSCII pictures have no dots to spray".into()) };
                let old = self.dots.clone();
                let mut p = cc_paint::Picture::new(w, std::mem::take(&mut self.dots));
                for (i, s) in self.mirrored(points, *mirror).iter().enumerate() {
                    p.spray(s, *radius as i32, self.mode.wide(), seed.wrapping_add(i as u32 * 7919), ink);
                }
                self.dots = p.dots;
                let touched = bitmap::changed(m, &old, &self.dots);
                bitmap::keep(m, self.background as u8, &mut self.dots, &touched, ink);
            }
            PictureEdit::Stamp { places, width, dots, colors, palette } => {
                let old = self.dots.clone();
                for (i, d, (x, y)) in places.iter().flat_map(|p| dots.iter().enumerate().map(move |(i, d)| (i, d, p))) {
                    let (px, py) = (x + (i % width.max(&1)) as i32, y + (i / width.max(&1)) as i32);
                    let (Some(d), true) = (d, (0..w as i32).contains(&px) && (0..h as i32).contains(&py)) else { continue };
                    let at = py as usize * w + px as usize;
                    if bits.is_some() {
                        self.dots[at] = check(*d)?;
                    } else {
                        self.dots[at] = *d;
                        if let Some(c) = colors.get(i) {
                            self.colors[at] = check(*c)?;
                        }
                    }
                }
                if let Some(m) = bits {
                    let touched = bitmap::changed(m, &old, &self.dots);
                    bitmap::fix(m, self.background as u8, &mut self.dots, &touched, palette.colors());
                }
            }
            PictureEdit::Colors { background, border } => {
                if self.mode == Mode::Multicolor {
                    let old = self.background as u8;
                    self.dots.iter_mut().filter(|d| **d == old).for_each(|d| *d = *background as u8);
                }
                (self.background, self.border) = (*background, *border);
            }
            PictureEdit::Lower { on } => self.lower = *on,
            PictureEdit::Turn { turn } => {
                let flip = |v: &mut Vec<u8>, t: Turn| {
                    let rows: Vec<&[u8]> = v.chunks(w).collect();
                    *v = match t {
                        Turn::FlipHorizontally => rows.iter().flat_map(|r| r.iter().rev().copied()).collect(),
                        _ => rows.iter().rev().flat_map(|r| r.iter().copied()).collect(),
                    };
                };
                match turn {
                    Turn::Clear if bits.is_some() => self.dots.fill(self.background as u8),
                    Turn::Clear => self.dots.fill(SPACE),
                    t => {
                        flip(&mut self.dots, *t);
                        if !self.colors.is_empty() {
                            flip(&mut self.colors, *t);
                        }
                    }
                }
            }
            PictureEdit::Fix { palette } => {
                if let Some(m) = bits {
                    let bad = self.clashes();
                    bitmap::fix(m, self.background as u8, &mut self.dots, &bad, palette.colors());
                }
            }
        }
        Ok(())
    }

    /// A tool on the text screen: characters, colours, or both.
    fn characters(&mut self, tool: Tool, points: &[Point], code: Option<u8>, color: Option<u8>) {
        if code.is_none() && color.is_none() {
            return;
        }
        let (w, h) = (COLUMNS as i32, ROWS as i32);
        let same = |p: &Picture, i: usize, j: usize| (code.is_none() || p.dots[i] == p.dots[j]) && (color.is_none() || p.colors[i] == p.colors[j]);
        if tool == Tool::Fill {
            let Some(&(x, y)) = points.last() else { return };
            if !(0..w).contains(&x) || !(0..h).contains(&y) {
                return;
            }
            let start = (y * w + x) as usize;
            let mut seen = vec![false; CELLS];
            let mut next = vec![start];
            let mut all = vec![];
            while let Some(i) = next.pop() {
                if seen[i] || !same(self, i, start) {
                    continue;
                }
                seen[i] = true;
                all.push(i);
                let (x, y) = ((i % COLUMNS) as i32, (i / COLUMNS) as i32);
                for (nx, ny) in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                    if (0..w).contains(&nx) && (0..h).contains(&ny) {
                        next.push((ny * w + nx) as usize);
                    }
                }
            }
            for i in all {
                self.set_character(i, code, color);
            }
            return;
        }
        // The tool says where: it draws 1 on 0.
        let mut p = cc_paint::Picture::new(COLUMNS, vec![0; CELLS]);
        p.draw(tool, points, 1);
        for (i, _) in p.dots.iter().enumerate().filter(|(_, d)| **d == 1) {
            self.set_character(i, code, color);
        }
    }

    fn set_character(&mut self, i: usize, code: Option<u8>, color: Option<u8>) {
        if let Some(c) = code {
            self.dots[i] = c;
        }
        if let Some(c) = color {
            self.colors[i] = c;
        }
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
    mode: Mode,
    background: Color,
    border: Color,
    #[serde(default)]
    lower: bool,
    rows: Vec<String>,
}

const HEX: &[u8; 16] = b"0123456789ABCDEF";

fn hex(c: u8) -> Option<u8> {
    (c as char).to_digit(16).map(|d| d as u8)
}

impl Picture {
    pub fn read(text: &str) -> Result<Picture, Problem> {
        if text.trim().is_empty() {
            return Ok(Picture::new(Mode::default()));
        }
        let options = ron::Options::default();
        let wrong = |e: ron::error::SpannedError| Problem { line: e.span.start.line, column: e.span.start.col, text: e.code.to_string() };
        if let Ok(h) = options.from_str::<Head>(text)
            && h.format > FORMAT
        {
            return Err(Problem { line: 1, column: 1, text: "this file comes from a newer ClockCycleIDE".into() });
        }
        let f: File = options.from_str(text).map_err(wrong)?;
        let first = text.lines().position(|l| l.contains("rows:")).map_or(1, |i| i + 2);
        let (w, h) = (f.mode.width(), f.mode.height());
        let problem = |r: usize, text: String| Problem { line: first + r.min(h), column: 1, text };
        if f.rows.len() != h {
            return Err(problem(f.rows.len(), format!("a picture has {h} rows, and here are {}", f.rows.len())));
        }
        let mut p = Picture { mode: f.mode, background: f.background, border: f.border, lower: f.lower, dots: vec![], colors: vec![] };
        for (r, row) in f.rows.iter().enumerate() {
            let bad = |what: &str| problem(r, format!("row {}: {what}", r + 1));
            if f.mode == Mode::Petscii {
                let cells: Vec<&str> = row.split_whitespace().collect();
                if cells.len() != w {
                    return Err(bad(&format!("it has {} characters, and must have {w}", cells.len())));
                }
                for c in cells {
                    let b = c.as_bytes();
                    let (Some(a), Some(b2), Some(color), 3) =
                        (b.first().and_then(|x| hex(*x)), b.get(1).and_then(|x| hex(*x)), b.get(2).and_then(|x| hex(*x)), b.len())
                    else {
                        return Err(bad(&format!("\"{c}\" isn't a character: two digits for the code, one for the color, such as 20E")));
                    };
                    p.dots.push(a << 4 | b2);
                    p.colors.push(color);
                }
            } else {
                if row.len() != w {
                    return Err(bad(&format!("it has {} dots, and must have {w}", row.chars().count())));
                }
                for c in row.bytes() {
                    p.dots.push(hex(c).ok_or_else(|| bad("a dot is a digit from 0 to F, its color"))?);
                }
            }
        }
        Ok(p)
    }

    /// Always the same text for the same picture.
    pub fn write(&self) -> String {
        let mut t = String::from("// A picture for the C64. ClockCycleIDE's image editor writes this file.\n(\n");
        let w = &mut t;
        // Writing to a String can't fail.
        let _ = writeln!(w, "    format: {FORMAT},\n    mode: {:?},\n    background: {:?},\n    border: {:?},", self.mode, self.background, self.border);
        if self.mode == Mode::Petscii {
            let _ = writeln!(w, "    lower: {},", self.lower);
            w.push_str("    // Each character: two digits for its screen code, one for its color.\n    rows: [\n");
            for (codes, colors) in self.dots.chunks(COLUMNS).zip(self.colors.chunks(COLUMNS)) {
                let row: Vec<String> = codes.iter().zip(colors).map(|(c, k)| format!("{c:02X}{}", HEX[*k as usize & 15] as char)).collect();
                let _ = writeln!(w, "        \"{}\",", row.join(" "));
            }
        } else {
            w.push_str("    // A digit for the color of each dot: 0 Black, 1 White, 2 Red ... F LightGray.\n    rows: [\n");
            for row in self.dots.chunks(self.mode.width()) {
                let row: String = row.iter().map(|d| HEX[*d as usize & 15] as char).collect();
                let _ = writeln!(w, "        \"{row}\",");
            }
        }
        w.push_str("    ],\n)\n");
        t
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A multicolour picture with stripes, and a PETSCII one with letters.
    pub fn sample(mode: Mode) -> Picture {
        let mut p = Picture::new(mode);
        let w = mode.width();
        match mode {
            Mode::Petscii => {
                p.dots.iter_mut().enumerate().for_each(|(i, d)| *d = (i % 64) as u8);
                p.colors.iter_mut().enumerate().for_each(|(i, c)| *c = (i / 40 % 16) as u8);
            }
            _ => p.dots.iter_mut().enumerate().for_each(|(i, d)| *d = [0, 2, 7, 1][i % w / (w / 4)]),
        }
        p
    }

    #[test]
    fn there_and_back() {
        for mode in [Mode::Hires, Mode::Multicolor, Mode::Petscii] {
            let p = sample(mode);
            let t = p.write();
            assert_eq!(Picture::read(&t), Ok(p.clone()), "{mode:?}");
            assert_eq!(t.lines().count(), mode.height() + 10 + (mode == Mode::Petscii) as usize);
        }
        assert_eq!(Picture::read(" \n"), Ok(Picture::new(Mode::Multicolor)));
        let t = sample(Mode::Petscii).write();
        assert!(t.contains("        \"000 010 020 030 040 050 060 070 080 090 0A0 0B0"), "{t}");
    }

    #[test]
    fn mistakes_have_a_place() {
        let t = sample(Mode::Multicolor).write();
        let line = |what: &str| t.lines().position(|l| l.contains(what)).unwrap() + 1;
        let first = line("rows:") + 1;
        let row = t.lines().nth(first - 1).unwrap().to_string();
        let wrong = |from: &str, to: &str| Picture::read(&t.replacen(from, to, 1)).unwrap_err();
        let p = wrong(&row, &row.replacen('7', "X", 1));
        assert_eq!((p.line, p.text.as_str()), (first, "row 1: a dot is a digit from 0 to F, its color"));
        assert!(wrong(&row, &row.replacen("\"0", "\"", 1)).text.contains("it has 159 dots, and must have 160"));
        assert!(wrong("format: 1", "format: 2").text.contains("newer"));
        assert!(wrong("mode: Multicolor", "mode: Hires").text.contains("320"));
        let mut short = t.clone();
        short = short.replacen(&format!("{row}\n"), "", 1);
        assert!(Picture::read(&short).unwrap_err().text.contains("200 rows, and here are 199"));
        let t = sample(Mode::Petscii).write();
        assert!(Picture::read(&t.replacen("000 ", "00 ", 1)).unwrap_err().text.contains("\"00\" isn't a character"));
    }

    #[test]
    fn drawing_follows_the_rules() {
        let mut p = Picture::new(Mode::Hires);
        // White on black, then red in the same field: white becomes red, the field stays legal.
        p.edit(&PictureEdit::Draw { tool: Tool::Line, points: vec![(0, 0), (3, 0)], color: Some(1), code: None, mirror: Mirror::default() }).unwrap();
        p.edit(&PictureEdit::Draw { tool: Tool::Pencil, points: vec![(5, 0)], color: Some(2), code: None, mirror: Mirror { across: true, down: true } })
            .unwrap();
        assert_eq!(p.dots[..6], [2, 2, 2, 2, 0, 2]);
        // Mirrored: at the right, the bottom, and both.
        assert_eq!((p.dots[314], p.dots[199 * 320 + 5], p.dots[199 * 320 + 314]), (2, 2, 2));
        assert!(p.clashes().is_empty());
        assert!(p.edit(&PictureEdit::Draw { tool: Tool::Pencil, points: vec![(0, 0)], color: None, code: None, mirror: Mirror::default() }).is_err());
        // A brush with three colours in one field is made legal.
        p.edit(&PictureEdit::Stamp { places: vec![(8, 0)], width: 3, dots: vec![Some(1), None, Some(15)], colors: vec![], palette: PaletteName::Colodore })
            .unwrap();
        assert_eq!(p.dots[8..11], [1, 0, 1]);
        p.edit(&PictureEdit::Spray { points: vec![(100, 100)], color: 5, radius: 6, seed: 1, mirror: Mirror::default() }).unwrap();
        assert!(p.dots.contains(&5) && p.clashes().is_empty());
        p.edit(&PictureEdit::Turn { turn: Turn::FlipHorizontally }).unwrap();
        assert_eq!(p.dots[319], 2);
        p.edit(&PictureEdit::Turn { turn: Turn::Clear }).unwrap();
        assert!(p.dots.iter().all(|d| *d == 0));
    }

    #[test]
    fn the_background_of_multicolor_pictures() {
        let mut p = sample(Mode::Multicolor);
        p.edit(&PictureEdit::Colors { background: Color::Blue, border: Color::Red }).unwrap();
        assert_eq!((p.dots[0], p.dots[40], p.border), (6, 2, Color::Red));
        // Too many colours, from a text editor: fixing makes them fewer.
        p.dots[..4].copy_from_slice(&[1, 3, 4, 5]);
        assert_eq!(p.clashes(), [0]);
        assert!(p.c64_file().is_err());
        p.edit(&PictureEdit::Fix { palette: PaletteName::Pepto }).unwrap();
        assert!(p.clashes().is_empty());
        let f = p.c64_file().unwrap();
        assert_eq!((f.len(), f[1], f[10002]), (10003, 0x60, 6));
        let mut h = sample(Mode::Hires);
        h.border = Color::Yellow;
        let f = h.c64_file().unwrap();
        assert_eq!((f.len(), f[1], f[9002]), (9009, 0x20, 7));
        assert!(sample(Mode::Petscii).c64_file().is_err());
    }

    #[test]
    fn characters() {
        let mut p = Picture::new(Mode::Petscii);
        p.edit(&PictureEdit::Draw { tool: Tool::Box, points: vec![(0, 0), (1, 1)], color: Some(2), code: Some(0x51), mirror: Mirror::default() }).unwrap();
        assert_eq!((p.dots[41], p.colors[41], p.dots[2]), (0x51, 2, SPACE));
        // Only the colour; filling what has the same colour.
        p.edit(&PictureEdit::Draw { tool: Tool::Fill, points: vec![(5, 5)], color: Some(7), code: None, mirror: Mirror::default() }).unwrap();
        assert_eq!((p.colors[0], p.colors[2], p.dots[2]), (2, 7, SPACE));
        p.edit(&PictureEdit::Stamp {
            places: vec![(39, 0), (0, 24)],
            width: 2,
            dots: vec![Some(1), Some(2)],
            colors: vec![3, 3],
            palette: PaletteName::Colodore,
        })
        .unwrap();
        assert_eq!((p.dots[39], p.colors[39], p.dots[40], p.dots[961]), (1, 3, 0x51, 2));
        p.edit(&PictureEdit::Lower { on: true }).unwrap();
        p.edit(&PictureEdit::Turn { turn: Turn::FlipVertically }).unwrap();
        assert_eq!((p.lower, p.dots[24 * 40 + 39], p.colors[24 * 40 + 39]), (true, 1, 3));
    }
}
