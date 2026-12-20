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
use cc_vic::{chars, fli};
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
    /// Colours for every line: multicolour with a background for each line, and hires.
    Fli,
    Afli,
    /// Two FLI pictures that the C64 shows in turn, the second one hires dot further right: their colours mix.
    /// They share the colour RAM and the backgrounds of the lines.
    Ifli,
    /// Characters of the picture's own, up to 256: one colour in each field on the background.
    Characters,
    /// The same with dots twice as wide: the background, two shared colours and one of the first eight in each field.
    MulticolorCharacters,
    /// Extended colour mode: 64 characters, each field on one of four backgrounds.
    Ecm,
}

impl Mode {
    pub fn bitmap(self) -> Option<bitmap::Mode> {
        match self {
            Mode::Hires => Some(bitmap::Mode::Hires),
            Mode::Multicolor => Some(bitmap::Mode::Multicolor),
            _ => None,
        }
    }

    pub fn fli(self) -> Option<fli::Kind> {
        match self {
            Mode::Fli | Mode::Ifli => Some(fli::Kind::Fli),
            Mode::Afli => Some(fli::Kind::Afli),
            _ => None,
        }
    }

    /// How many pictures `dots` has, one after the other: IFLI two.
    pub fn frames(self) -> usize {
        if self == Mode::Ifli { 2 } else { 1 }
    }

    /// A background for each line.
    pub fn line_backgrounds(self) -> bool {
        matches!(self, Mode::Fli | Mode::Ifli)
    }

    pub fn chars(self) -> Option<chars::Kind> {
        match self {
            Mode::Characters => Some(chars::Kind::Hires),
            Mode::MulticolorCharacters => Some(chars::Kind::Multicolor),
            Mode::Ecm => Some(chars::Kind::Ecm),
            _ => None,
        }
    }

    /// Dots in a row; characters for PETSCII.
    pub fn width(self) -> usize {
        match (self.bitmap(), self.fli(), self.chars()) {
            (Some(m), _, _) => m.width(),
            (_, Some(k), _) => k.width(),
            (_, _, Some(k)) => k.width(),
            _ => COLUMNS,
        }
    }

    pub fn height(self) -> usize {
        if self == Mode::Petscii { ROWS } else { HEIGHT }
    }

    /// How many times a dot is as wide as high.
    pub fn wide(self) -> usize {
        if matches!(self, Mode::Multicolor | Mode::Fli | Mode::Ifli | Mode::MulticolorCharacters) { 2 } else { 1 }
    }

    /// The height of what [`Picture::clashes`] counts: fields of 8 lines, or pieces of one (FLI).
    pub fn clash_height(self) -> usize {
        if self.fli().is_some() { 1 } else { 8 }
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
    /// FLI: the background of each of the 200 lines. Empty for the others.
    pub backgrounds: Vec<u8>,
    /// Characters: the colours that all fields share besides the background. Multicolour: two; ECM: the three other
    /// backgrounds. Empty for the others.
    pub shared: Vec<u8>,
    /// Empty, or the picture's layers from the bottom up: the first is the picture's own, with every dot, the others
    /// have [`CLEAR`] where the ones below show. `dots` is then what is seen: the shown layers, one over the other.
    pub layers: Vec<Layer>,
}

/// A dot of a layer that shows the layers below.
pub const CLEAR: u8 = 0xFF;
/// The colour that draws [`CLEAR`] on a layer, in place of one of the 16.
pub const CLEAR_INK: u8 = 16;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layer {
    pub name: String,
    pub hidden: bool,
    pub dots: Vec<u8>,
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
                backgrounds: vec![],
                shared: vec![],
                layers: vec![],
            },
            _ => {
                let mut p = Picture {
                    mode,
                    background: Color::Black,
                    border: Color::Black,
                    lower: false,
                    dots: vec![0; mode.width() * HEIGHT * mode.frames()],
                    colors: vec![],
                    backgrounds: if mode.line_backgrounds() { vec![0; HEIGHT] } else { vec![] },
                    shared: match mode {
                        Mode::MulticolorCharacters => vec![Color::Gray as u8, Color::LightGray as u8],
                        Mode::Ecm => vec![Color::DarkGray as u8, Color::Blue as u8, Color::Brown as u8],
                        _ => vec![],
                    },
                    layers: vec![],
                };
                p.mend();
                p
            }
        }
    }

    /// FLI and AFLI: the dots of the bug as the C64 shows them.
    fn mend(&mut self) {
        if let Some(k) = self.mode.fli() {
            fli::mend_bug(k, &self.backgrounds, &mut self.dots);
        }
    }

    /// The fields with more colours than the C64 can show there; for FLI and AFLI the pieces of a line (40
    /// in each line, [`Mode::clash_height`]).
    pub fn clashes(&self) -> Vec<usize> {
        match (self.mode.bitmap(), self.mode.fli(), self.mode.chars()) {
            (Some(m), _, _) => bitmap::clashes(m, self.background as u8, &self.dots),
            (_, Some(k), _) => fli::clashes(k, &self.backgrounds, &self.dots),
            (_, _, Some(k)) => chars::clashes(k, &self.char_colors(), &self.dots),
            _ => vec![],
        }
    }

    /// Characters: the background, then the shared colours.
    pub fn char_colors(&self) -> Vec<u8> {
        [&[self.background as u8][..], &self.shared].concat()
    }

    /// Characters: the set, the codes and the colours. Err: fields whose colours don't fit, or whose characters are too
    /// many; or nothing, for the other modes.
    pub fn char_bytes(&self) -> Result<chars::Encoded, Vec<usize>> {
        let Some(k) = self.mode.chars() else { return Err(vec![]) };
        chars::encode(k, &self.char_colors(), &self.dots)
    }

    /// After a change from `old`: fields with too many colours keep `ink` (drawing) or get the nearest ones.
    fn follow_rules(&mut self, old: &[u8], ink: Option<u8>, palette: &Palette) {
        match (self.mode.bitmap(), self.mode.fli()) {
            (Some(m), _) => {
                let touched = bitmap::changed(m, old, &self.dots);
                match ink {
                    Some(ink) => bitmap::keep(m, self.background as u8, &mut self.dots, &touched, ink),
                    None => bitmap::fix(m, self.background as u8, &mut self.dots, &touched, palette),
                }
            }
            (_, Some(k)) => {
                let touched = fli::changed(k, old, &self.dots);
                match ink {
                    Some(ink) => fli::keep(k, &self.backgrounds, &mut self.dots, &touched, ink),
                    None => fli::fix(k, &self.backgrounds, &mut self.dots, &touched, palette),
                }
            }
            _ => {
                if let Some(k) = self.mode.chars() {
                    let (touched, colors) = (chars::changed(k, old, &self.dots), self.char_colors());
                    match ink {
                        Some(ink) => chars::keep(k, &colors, &mut self.dots, &touched, ink, palette),
                        None => chars::fix(k, &colors, &mut self.dots, &touched, palette),
                    }
                }
            }
        }
    }

    /// The bytes of a file that the SDK's `Picture` shows: Koala for multicolour, Art Studio for hires.
    /// Err: the fields with too many colours; or nothing, for PETSCII.
    /// FLI: FLI Graph 2.2, AFLI: AFLI-editor 2.0, which the SDK's `fx::Fli` shows.
    pub fn c64_file(&self) -> Result<Vec<u8>, Vec<usize>> {
        if self.mode == Mode::Ifli {
            return Err(vec![]);
        }
        if let Some(k) = self.mode.fli() {
            return fli::encode(k, &self.backgrounds, &self.dots).map(|b| fli::file(k, &b));
        }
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

/// Colours for "the nearest one": ours, or those of a palette of VICE (`{"colors": [[r, g, b], …]}`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PaletteName {
    #[default]
    Colodore,
    Pepto,
    Colors(Palette),
}

impl PaletteName {
    pub fn colors(&self) -> &Palette {
        match self {
            PaletteName::Colodore => &COLODORE,
            PaletteName::Pepto => &PEPTO,
            PaletteName::Colors(c) => c,
        }
    }
}

/// Draw also mirrored: left and right, top and bottom, or both. `wrap`: what goes out on one side comes in on the
/// other, for pictures that are tiles without seams.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct Mirror {
    #[serde(default)]
    pub across: bool,
    #[serde(default)]
    pub down: bool,
    #[serde(default)]
    pub wrap: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Turn {
    FlipHorizontally,
    FlipVertically,
    Clear,
}

/// How a bitmap's tools draw: how thick, and which of the dots they reach get the colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Pen {
    /// 1 to 5 dots across.
    pub size: u8,
    /// Else square.
    pub round: bool,
    pub pattern: Pattern,
}

impl Default for Pen {
    fn default() -> Pen {
        Pen { size: 1, round: true, pattern: Pattern::Solid }
    }
}

/// Of the dots that a tool reaches, those that get its colour; the others stay as they were.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Pattern {
    #[default]
    Solid,
    /// Every other dot, as on a chessboard.
    Half,
    /// One of four.
    Quarter,
    /// Three of four.
    ThreeQuarters,
    /// Every other row.
    Rows,
    /// Every other column.
    Columns,
}

impl Pattern {
    pub fn has(self, x: usize, y: usize) -> bool {
        match self {
            Pattern::Solid => true,
            Pattern::Half => (x + y).is_multiple_of(2),
            Pattern::Quarter => x.is_multiple_of(2) && y.is_multiple_of(2),
            Pattern::ThreeQuarters => x.is_multiple_of(2) || y.is_multiple_of(2),
            Pattern::Rows => y.is_multiple_of(2),
            Pattern::Columns => x.is_multiple_of(2),
        }
    }
}

/// A dot that no colour has: what a tool reached, before the pen decides what it gets.
const REACHED: u8 = 0xFE;

/// Each picture of `v` (IFLI has two) with each dot from the place `from` gives for it: flipped, or shifted around
/// its edges.
fn rearranged(v: &[u8], w: usize, frames: usize, from: impl Fn(usize, usize, usize) -> (usize, usize)) -> Vec<u8> {
    let size = v.len() / frames.max(1);
    let h = size / w.max(1);
    v.chunks(size.max(1)).flat_map(|p| (0..size).map(move |i| (i % w, i / w)).map(|(x, y)| from(x, y, h)).map(|(x, y)| p[y * w + x])).collect()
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
        /// Colours that stay as they are: the stencil.
        #[serde(default)]
        stencil: Vec<u8>,
        /// Bitmaps: how thick, and with which pattern.
        #[serde(default)]
        pen: Pen,
    },
    /// Every dot of the colour `from` gets `to`, within `area` (left, top, right, bottom) or everywhere. Then the
    /// C64's rules, which keep `to` where they can.
    Replace {
        from: u8,
        to: u8,
        #[serde(default)]
        area: Option<[usize; 4]>,
    },
    /// The picture moves by so many dots, right and down; what goes out on one side comes in on the other.
    Shift {
        x: i32,
        y: i32,
    },
    /// Dots by chance, `radius` small dots around each point.
    Spray {
        points: Vec<Point>,
        color: u8,
        radius: u8,
        seed: u32,
        #[serde(default)]
        mirror: Mirror,
        #[serde(default)]
        stencil: Vec<u8>,
    },
    /// The area that has the colour of the first point there: from `from` to `to`, over the colours whose
    /// brightness lies between theirs, darkest or brightest first as they are.
    Gradient {
        shape: cc_paint::Shape,
        points: Vec<Point>,
        from: u8,
        to: u8,
        #[serde(default)]
        dither: cc_paint::Dither,
        #[serde(default)]
        palette: PaletteName,
        #[serde(default)]
        mirror: Mirror,
        #[serde(default)]
        stencil: Vec<u8>,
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
        #[serde(default)]
        stencil: Vec<u8>,
    },
    /// In multicolour and with characters the dots of the background change with it, as on the C64. FLI: all lines
    /// get it.
    Colors {
        background: Color,
        border: Color,
    },
    /// Characters: the shared colours; their dots change with them.
    Shared {
        colors: Vec<Color>,
    },
    /// FLI: the lines `from` to `to` get this background; their dots of the old one change with it.
    LineBackgrounds {
        from: usize,
        to: usize,
        color: Color,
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
    /// A new empty layer over `above` (0: the picture's own).
    AddLayer {
        above: usize,
        name: String,
    },
    DeleteLayer {
        layer: usize,
    },
    /// The layer goes to the place `to`, the others move up or down.
    MoveLayer {
        layer: usize,
        to: usize,
    },
    ShowLayer {
        layer: usize,
        on: bool,
    },
    RenameLayer {
        layer: usize,
        name: String,
    },
    /// The layer's dots go into the one below it, and it is gone.
    MergeDown {
        layer: usize,
    },
}

/// What the C64's rules need after a drawing: the dots before it, the colour drawn, the palette that judges.
type Later = (Vec<u8>, Option<u8>, Palette);

impl Picture {
    /// The points of a stroke, and their mirror images.
    /// Where a dot of a flip or a shift comes from, in a picture `w` by `h`.
    fn moved(e: &PictureEdit) -> impl Fn(usize, usize, usize, usize) -> (usize, usize) + use<> {
        let (across, down, dx, dy) = match e {
            PictureEdit::Turn { turn: Turn::FlipHorizontally } => (true, false, 0, 0),
            PictureEdit::Turn { turn: Turn::FlipVertically } => (false, true, 0, 0),
            PictureEdit::Shift { x, y } => (false, false, *x, *y),
            _ => (false, false, 0, 0),
        };
        move |x, y, w, h| {
            let (x, y) = (if across { w - 1 - x } else { x }, if down { h - 1 - y } else { y });
            ((x as i32 - dx).rem_euclid(w as i32) as usize, (y as i32 - dy).rem_euclid(h as i32) as usize)
        }
    }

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

    /// The colours from `from` to `to` in the order of their brightness, with all between them.
    pub fn ramp(from: u8, to: u8, palette: &Palette) -> Vec<u8> {
        let light = |c: u8| cc_vic::oklab(palette[c as usize & 15])[0];
        let mut all: Vec<u8> = (0..16).collect();
        all.sort_by(|a, b| light(*a).total_cmp(&light(*b)).then(a.cmp(b)));
        let (i, j) = (all.iter().position(|c| *c == from & 15).unwrap_or(0), all.iter().position(|c| *c == to & 15).unwrap_or(0));
        if i <= j { all[i..=j].to_vec() } else { all[j..=i].iter().rev().copied().collect() }
    }

    /// Dots of the colours of the stencil stay as they were.
    fn keep_stencil(&mut self, old: &[u8], stencil: &[u8]) {
        if stencil.is_empty() || self.mode == Mode::Petscii {
            return;
        }
        for (d, o) in self.dots.iter_mut().zip(old) {
            if stencil.contains(o) {
                *d = *o;
            }
        }
    }

    /// A change of the picture, on its only layer, or on the top one.
    pub fn edit(&mut self, e: &PictureEdit) -> Result<(), String> {
        self.edit_in(e, usize::MAX)
    }

    /// A change of the picture on one of its layers (counted from the bottom, 0 is the picture's own). The C64's rules
    /// apply to what is seen; where they change a dot, it changes in the layer that is seen there.
    pub fn edit_in(&mut self, e: &PictureEdit, layer: usize) -> Result<(), String> {
        if let Some(done) = self.layer_edit(e) {
            return done;
        }
        if self.layers.is_empty() {
            let painting = matches!(
                e,
                PictureEdit::Draw { .. } | PictureEdit::Spray { .. } | PictureEdit::Gradient { .. } | PictureEdit::Stamp { .. } | PictureEdit::Replace { .. }
            );
            let later = if self.mode == Mode::Ifli && painting { self.paint_frames(e, layer)? } else { self.paint(e, false)? };
            if let Some((old, ink, palette)) = later {
                self.follow_rules(&old, ink, &palette);
            }
            return Ok(());
        }
        let layer = layer.min(self.layers.len() - 1);
        let before = self.dots.clone();
        let (background, backgrounds, shared) = (self.background as u8, self.backgrounds.clone(), self.shared.clone());
        match e {
            PictureEdit::Draw { .. } | PictureEdit::Spray { .. } | PictureEdit::Gradient { .. } | PictureEdit::Stamp { .. } | PictureEdit::Replace { .. } => {
                let Some((_, ink, palette)) = self.paint(e, layer > 0)? else { return Ok(()) };
                // What the tool changed goes into the layer, then the rules see all layers.
                let dots = &mut self.layers[layer].dots;
                for (d, (now, was)) in dots.iter_mut().zip(self.dots.iter().zip(&before)) {
                    if now != was {
                        *d = if *now == CLEAR_INK { CLEAR } else { *now };
                    }
                }
                self.compose();
                let seen = self.dots.clone();
                self.follow_rules(&before, ink.filter(|c| *c < 16), &palette);
                self.store(&seen);
            }
            PictureEdit::Turn { turn: Turn::Clear } => {
                match layer {
                    0 => {
                        self.dots.clone_from(&self.layers[0].dots);
                        self.paint(e, false)?;
                        self.layers[0].dots.clone_from(&self.dots);
                    }
                    _ => self.layers[layer].dots.fill(CLEAR),
                }
                self.compose();
            }
            PictureEdit::Turn { .. } | PictureEdit::Shift { .. } => {
                self.paint(e, false)?;
                let (w, frames) = (self.mode.width(), self.mode.frames());
                let from = Picture::moved(e);
                for l in &mut self.layers {
                    l.dots = rearranged(&l.dots, w, frames, |x, y, h| from(x, y, w, h));
                }
                self.compose();
                let seen = self.dots.clone();
                self.follow_rules(&before, None, &COLODORE);
                self.store(&seen);
            }
            // Colours that change with their dots, as on the C64: in every layer.
            PictureEdit::Colors { .. } | PictureEdit::LineBackgrounds { .. } | PictureEdit::Shared { .. } => {
                self.paint(e, false)?;
                let w = self.mode.width();
                let multicolor = self.mode == Mode::Multicolor || self.mode.chars().is_some();
                let new_background = self.background as u8;
                let (new_backgrounds, new_shared) = (self.backgrounds.clone(), self.shared.clone());
                for l in &mut self.layers {
                    for (i, d) in l.dots.iter_mut().enumerate().filter(|(_, d)| **d != CLEAR) {
                        let y = i / w;
                        if let (Some(a), Some(b)) = (backgrounds.get(y), new_backgrounds.get(y)) {
                            if *d == *a {
                                *d = *b;
                                continue;
                            }
                        } else if multicolor && *d == background {
                            *d = new_background;
                            continue;
                        }
                        if let Some(k) = shared.iter().position(|c| c == d) {
                            *d = new_shared[k];
                        }
                    }
                }
                self.compose();
                let seen = self.dots.clone();
                self.follow_rules(&before, None, &COLODORE);
                self.store(&seen);
            }
            _ => {
                self.paint(e, false)?;
                self.store(&before);
            }
        }
        Ok(())
    }

    /// IFLI: the tool on each picture by itself, so that a fill stays in one. `which`: 1 the first, 2 the second,
    /// else both.
    fn paint_frames(&mut self, e: &PictureEdit, which: usize) -> Result<Option<Later>, String> {
        let size = self.mode.width() * HEIGHT;
        let old = self.dots.clone();
        let mut later = None;
        for f in (0..2).filter(|f| !matches!((which, f), (1, 1) | (2, 0))) {
            let mut one = Picture::new(Mode::Fli);
            one.dots = self.dots[f * size..(f + 1) * size].to_vec();
            one.backgrounds.clone_from(&self.backgrounds);
            if let Some((_, ink, palette)) = one.paint(e, false)? {
                later = Some((old.clone(), ink, palette));
            }
            self.dots[f * size..(f + 1) * size].copy_from_slice(&one.dots);
        }
        Ok(later)
    }

    /// Edits of the layers themselves; None for the others.
    fn layer_edit(&mut self, e: &PictureEdit) -> Option<Result<(), String>> {
        let n = self.layers.len().max(1);
        let upper = |layer: usize| match layer {
            0 => Err(cc_lang::t!("the picture's own layer stays at the bottom")),
            l if l >= n => Err(cc_lang::t!("the picture has no layer {l}")),
            l => Ok(l),
        };
        let done = match e {
            PictureEdit::AddLayer { above, name } => {
                if matches!(self.mode, Mode::Petscii | Mode::Ifli) {
                    return Some(Err(cc_lang::t!("{} pictures have no layers", if self.mode == Mode::Ifli { "IFLI" } else { "PETSCII" })));
                }
                if self.layers.is_empty() {
                    self.layers.push(Layer { name: String::new(), hidden: false, dots: self.dots.clone() });
                }
                let at = (*above + 1).min(self.layers.len());
                self.layers.insert(at, Layer { name: name.clone(), hidden: false, dots: vec![CLEAR; self.dots.len()] });
                Ok(())
            }
            PictureEdit::DeleteLayer { layer } => upper(*layer).map(|l| {
                self.layers.remove(l);
            }),
            PictureEdit::MoveLayer { layer, to } => upper(*layer).and_then(|l| {
                let to = upper(*to)?;
                let moved = self.layers.remove(l);
                self.layers.insert(to, moved);
                Ok(())
            }),
            PictureEdit::ShowLayer { layer, on } => upper(*layer).map(|l| self.layers[l].hidden = !*on),
            PictureEdit::RenameLayer { layer, name } => upper(*layer).map(|l| self.layers[l].name.clone_from(name)),
            PictureEdit::MergeDown { layer } => upper(*layer).map(|l| {
                let top = self.layers.remove(l);
                let below = &mut self.layers[l - 1].dots;
                for (b, d) in below.iter_mut().zip(&top.dots).filter(|(_, d)| **d != CLEAR) {
                    *b = *d;
                }
            }),
            _ => return None,
        };
        if done.is_ok() {
            self.compose();
            // With the picture's own layer alone, it has none.
            if self.layers.len() == 1 {
                self.layers.clear();
            }
        }
        Some(done)
    }

    /// `dots` from the shown layers, one over the other.
    fn compose(&mut self) {
        let Some((first, rest)) = self.layers.split_first() else { return };
        self.dots.clone_from(&first.dots);
        for l in rest.iter().filter(|l| !l.hidden) {
            for (d, l) in self.dots.iter_mut().zip(&l.dots).filter(|(_, l)| **l != CLEAR) {
                *d = *l;
            }
        }
        self.mend();
    }

    /// Dots that changed in `dots` since `seen` change in the layer that is seen there.
    fn store(&mut self, seen: &[u8]) {
        for (i, (now, was)) in self.dots.iter().zip(seen).enumerate() {
            if now == was {
                continue;
            }
            let top = (0..self.layers.len()).rev().find(|l| *l == 0 || (!self.layers[*l].hidden && self.layers[*l].dots[i] != CLEAR));
            if let Some(top) = top {
                self.layers[top].dots[i] = *now;
            }
        }
    }

    /// The change itself. A drawing gives what the rules need, and they come after it. `clear`: on a layer, where
    /// [`CLEAR_INK`] draws.
    fn paint(&mut self, e: &PictureEdit, clear: bool) -> Result<Option<Later>, String> {
        let (w, h) = (self.mode.width(), self.mode.height());
        // Dots that are colours: all but PETSCII.
        let bits = self.mode != Mode::Petscii;
        let check = |c: u8| if c < 16 { Ok(c) } else { Err(cc_lang::t!("there is no colour {c}")) };
        let ink_check = |c: u8| if c < 16 || (clear && c == CLEAR_INK) { Ok(c) } else { Err(cc_lang::t!("there is no colour {c}")) };
        match e {
            PictureEdit::Draw { tool, points, color, code, mirror, stencil, pen } => {
                let strokes = self.mirrored(points, *mirror);
                match bits {
                    true => {
                        let Some(ink) = color.map(ink_check).transpose()? else { return Err(cc_lang::t!("drawing needs a colour")) };
                        let old = self.dots.clone();
                        let mut p = cc_paint::Picture::new(w, std::mem::take(&mut self.dots)).wrapping(mirror.wrap);
                        // What the tool reaches first, then what the pen makes of it.
                        strokes.iter().for_each(|s| p.draw(*tool, s, REACHED));
                        let reached: Vec<usize> = (0..p.dots.len()).filter(|i| p.dots[*i] == REACHED).collect();
                        p.dots.clone_from(&old);
                        // A fill reaches an area: a thicker pen would spill over its edge.
                        let size = if *tool == Tool::Fill { 1 } else { pen.size.clamp(1, 5) as i32 };
                        let r = (size - 1) as f32 / 2.0;
                        for i in reached {
                            let (x, y) = ((i % w) as i32, (i / w) as i32);
                            for (dx, dy) in (0..size).flat_map(|a| (0..size).map(move |b| (a, b))) {
                                let (ox, oy) = (dx - (size - 1) / 2, dy - (size - 1) / 2);
                                // Round as the dots are counted: the corners stay out.
                                let (fx, fy) = (dx as f32 - r, dy as f32 - r);
                                if pen.round && size > 2 && fx * fx + fy * fy > (r + 0.5) * (r + 0.5) {
                                    continue;
                                }
                                let at = (x + ox, y + oy);
                                let (sx, sy) = if mirror.wrap { (at.0.rem_euclid(w as i32), at.1.rem_euclid(h as i32)) } else { at };
                                if (0..w as i32).contains(&sx) && (0..h as i32).contains(&sy) && pen.pattern.has(sx as usize, sy as usize) {
                                    p.set((sx, sy), ink);
                                }
                            }
                        }
                        self.dots = p.dots;
                        self.keep_stencil(&old, stencil);
                        return Ok(Some((old, Some(ink), COLODORE)));
                    }
                    false => {
                        let color = color.map(check).transpose()?;
                        for s in &strokes {
                            self.characters(*tool, s, *code, color);
                        }
                    }
                }
            }
            PictureEdit::Spray { points, color, radius, seed, mirror, stencil } => {
                let ink = ink_check(*color)?;
                if !bits {
                    return Err(cc_lang::t!("PETSCII pictures have no dots to spray"));
                }
                let old = self.dots.clone();
                let mut p = cc_paint::Picture::new(w, std::mem::take(&mut self.dots)).wrapping(mirror.wrap);
                for (i, s) in self.mirrored(points, *mirror).iter().enumerate() {
                    p.spray(s, *radius as i32, self.mode.wide(), seed.wrapping_add(i as u32 * 7919), ink);
                }
                self.dots = p.dots;
                self.keep_stencil(&old, stencil);
                return Ok(Some((old, Some(ink), COLODORE)));
            }
            PictureEdit::Gradient { shape, points, from, to, dither, palette, mirror, stencil } => {
                let (from, to) = (check(*from)?, check(*to)?);
                if !bits {
                    return Err(cc_lang::t!("PETSCII pictures have no dots for a gradient"));
                }
                let (Some(&a), Some(&b)) = (points.first(), points.last()) else { return Ok(None) };
                let old = self.dots.clone();
                let ramp = Picture::ramp(from, to, palette.colors());
                for s in self.mirrored(&[a, b], *mirror) {
                    let mut p = cc_paint::Picture::new(w, std::mem::take(&mut self.dots)).wrapping(mirror.wrap);
                    p.gradient(&cc_paint::Gradient { shape: *shape, from: s[0], to: s[1], ramp: ramp.clone(), dither: *dither, wide: self.mode.wide() });
                    self.dots = p.dots;
                }
                self.keep_stencil(&old, stencil);
                return Ok(Some((old, None, *palette.colors())));
            }
            PictureEdit::Stamp { places, width, dots, colors, palette, stencil } => {
                let old = self.dots.clone();
                for (i, d, (x, y)) in places.iter().flat_map(|p| dots.iter().enumerate().map(move |(i, d)| (i, d, p))) {
                    let (px, py) = (x + (i % width.max(&1)) as i32, y + (i / width.max(&1)) as i32);
                    let (Some(d), true) = (d, (0..w as i32).contains(&px) && (0..h as i32).contains(&py)) else { continue };
                    let at = py as usize * w + px as usize;
                    if bits {
                        self.dots[at] = check(*d)?;
                    } else {
                        self.dots[at] = *d;
                        if let Some(c) = colors.get(i) {
                            self.colors[at] = check(*c)?;
                        }
                    }
                }
                self.keep_stencil(&old, stencil);
                return Ok(Some((old, None, *palette.colors())));
            }
            PictureEdit::Colors { background, border } => {
                if self.mode == Mode::Multicolor || self.mode.chars().is_some() {
                    let old = self.background as u8;
                    self.dots.iter_mut().filter(|d| **d == old).for_each(|d| *d = *background as u8);
                }
                if self.mode.line_backgrounds() {
                    self.line_backgrounds(0, HEIGHT - 1, *background);
                }
                (self.background, self.border) = (*background, *border);
            }
            PictureEdit::LineBackgrounds { from, to, color } => {
                if !self.mode.line_backgrounds() {
                    return Err(cc_lang::t!("only FLI and IFLI pictures have a background for each line"));
                }
                let (from, to) = ((*from).min(*to), (*from).max(*to));
                if to >= HEIGHT {
                    return Err(cc_lang::t!("a picture has the lines 0 to {}", HEIGHT - 1));
                }
                self.line_backgrounds(from, to, *color);
            }
            PictureEdit::Shared { colors } => {
                let Some(k) = self.mode.chars() else { return Err(cc_lang::t!("only pictures of characters have shared colours")) };
                if colors.len() != k.shared() {
                    return Err(cc_lang::t!("this picture has {} shared colours", k.shared()));
                }
                let old = self.dots.clone();
                let new: Vec<u8> = colors.iter().map(|c| *c as u8).collect();
                // Dots of the old colours that are no field's own get the new ones, as on the C64.
                for (from, to) in self.shared.iter().zip(&new) {
                    self.dots.iter_mut().filter(|d| **d == *from).for_each(|d| *d = *to);
                }
                self.shared = new;
                self.follow_rules(&old, None, &COLODORE);
            }
            PictureEdit::Lower { on } => self.lower = *on,
            PictureEdit::Shift { y: dy, .. } => {
                // IFLI: each picture by itself.
                let (frames, from) = (self.mode.frames(), Picture::moved(e));
                let old = self.dots.clone();
                self.dots = rearranged(&self.dots, w, frames, |x, y, h| from(x, y, w, h));
                if !self.colors.is_empty() {
                    self.colors = rearranged(&self.colors, w, 1, |x, y, h| from(x, y, w, h));
                }
                if !self.backgrounds.is_empty() {
                    let n = self.backgrounds.len();
                    self.backgrounds.rotate_right(dy.rem_euclid(n as i32) as usize);
                }
                self.mend();
                if bits {
                    // Shifted by a dot, a field gets the colours of two: the rules decide.
                    return Ok(Some((old, None, COLODORE)));
                }
            }
            PictureEdit::Replace { from, to, area } => {
                let (from, to) = (check(*from)?, check(*to)?);
                if !bits {
                    return Err(cc_lang::t!("PETSCII pictures have colours for characters, not for dots"));
                }
                let old = self.dots.clone();
                let [x0, y0, x1, y1] = area.unwrap_or([0, 0, w - 1, h - 1]);
                for (i, d) in self.dots.iter_mut().enumerate() {
                    let (x, y) = (i % w, i / w % h);
                    if *d == from && (x0..=x1).contains(&x) && (y0..=y1).contains(&y) {
                        *d = to;
                    }
                }
                return Ok(Some((old, Some(to), COLODORE)));
            }
            PictureEdit::Turn { turn } => {
                // IFLI: each picture by itself.
                let frames = self.mode.frames();
                let from = Picture::moved(e);
                let flip = |v: &mut Vec<u8>| *v = rearranged(v, w, frames, |x, y, h| from(x, y, w, h));
                match turn {
                    Turn::Clear if self.mode.line_backgrounds() => {
                        for (y, row) in self.dots.chunks_mut(w).enumerate() {
                            row.fill(self.backgrounds[y % HEIGHT]);
                        }
                    }
                    Turn::Clear if bits => self.dots.fill(self.background as u8),
                    Turn::Clear => self.dots.fill(SPACE),
                    t => {
                        let old = self.dots.clone();
                        flip(&mut self.dots);
                        if !self.colors.is_empty() {
                            flip(&mut self.colors);
                        }
                        if *t == Turn::FlipVertically {
                            self.backgrounds.reverse();
                        }
                        // What comes into the bug or the last lines must follow their rules.
                        if self.mode.fli().is_some() {
                            self.mend();
                            self.follow_rules(&old, None, &COLODORE);
                        }
                    }
                }
                self.mend();
            }
            PictureEdit::Fix { palette } => {
                let all: Vec<usize> = (0..CELLS).collect();
                match (self.mode.bitmap(), self.mode.fli()) {
                    (Some(m), _) => {
                        let bad = self.clashes();
                        bitmap::fix(m, self.background as u8, &mut self.dots, &bad, palette.colors());
                    }
                    (_, Some(k)) => fli::fix(k, &self.backgrounds, &mut self.dots, &all, palette.colors()),
                    _ => {
                        // Characters: the colours first, then fewer shapes, so that the set has room for all.
                        if let Some(k) = self.mode.chars() {
                            let colors = self.char_colors();
                            chars::fix(k, &colors, &mut self.dots, &all, palette.colors());
                            chars::reduce(k, &colors, &mut self.dots, palette.colors());
                        }
                    }
                }
            }
            _ => {}
        }
        Ok(None)
    }

    /// FLI: new backgrounds for lines; their dots of the old background change with it, as on the C64.
    fn line_backgrounds(&mut self, from: usize, to: usize, color: Color) {
        let w = self.mode.width();
        for y in from..=to {
            let old = self.backgrounds[y];
            for picture in 0..self.mode.frames() {
                let at = picture * w * HEIGHT + y * w;
                self.dots[at..at + w].iter_mut().filter(|d| **d == old).for_each(|d| *d = color as u8);
            }
            self.backgrounds[y] = color as u8;
        }
        // A dot of the new colour that was a colour of its own: now it is the background. Nothing to do.
        self.mend();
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
    /// FLI: a digit for the background of each line.
    #[serde(default)]
    backgrounds: String,
    /// Characters: the colours all fields share besides the background.
    #[serde(default)]
    shared: Vec<Color>,
    rows: Vec<String>,
    /// IFLI: the rows of the second picture.
    #[serde(default)]
    second: Vec<String>,
    /// Over the picture, from the bottom up.
    #[serde(default)]
    layers: Vec<FileLayer>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileLayer {
    name: String,
    #[serde(default)]
    hidden: bool,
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
            return Err(Problem { line: 1, column: 1, text: cc_lang::t!("this file comes from a newer ClockCycleIDE") });
        }
        let f: File = options.from_str(text).map_err(wrong)?;
        let first = text.lines().position(|l| l.contains("rows:")).map_or(1, |i| i + 2);
        let (w, h) = (f.mode.width(), f.mode.height());
        let problem = |r: usize, text: String| Problem { line: first + r.min(h), column: 1, text };
        if f.rows.len() != h {
            return Err(problem(f.rows.len(), cc_lang::t!("a picture has {h} rows, and here are {}", f.rows.len())));
        }
        let mut p = Picture {
            mode: f.mode,
            background: f.background,
            border: f.border,
            lower: f.lower,
            dots: vec![],
            colors: vec![],
            backgrounds: vec![],
            shared: vec![],
            layers: vec![],
        };
        if let Some(k) = f.mode.chars() {
            if f.shared.len() != k.shared() {
                let line = text.lines().position(|l| l.contains("shared:")).map_or(1, |i| i + 1);
                return Err(Problem {
                    line,
                    column: 1,
                    text: cc_lang::t!("{:?} pictures have {} shared colors, here are {}", f.mode, k.shared(), f.shared.len()),
                });
            }
            p.shared = f.shared.iter().map(|c| *c as u8).collect();
        }
        if f.mode.line_backgrounds() {
            let line = text.lines().position(|l| l.contains("backgrounds:")).map_or(1, |i| i + 1);
            let wrong = |text: String| Problem { line, column: 1, text };
            if f.backgrounds.is_empty() {
                let name = if f.mode == Mode::Ifli { "IFLI" } else { "FLI" };
                return Err(wrong(cc_lang::t!("an {name} picture needs `backgrounds`: a digit for each of its 200 lines")));
            }
            p.backgrounds = f
                .backgrounds
                .bytes()
                .map(hex)
                .collect::<Option<Vec<u8>>>()
                .ok_or_else(|| wrong(cc_lang::t!("a background is a digit from 0 to F, its color")))?;
            if p.backgrounds.len() != h {
                return Err(wrong(cc_lang::t!("an FLI picture has a background for each of its {h} lines, and here are {}", p.backgrounds.len())));
            }
        }
        for (r, row) in f.rows.iter().enumerate() {
            let bad = |what: &str| problem(r, format!("row {}: {what}", r + 1));
            if f.mode == Mode::Petscii {
                let cells: Vec<&str> = row.split_whitespace().collect();
                if cells.len() != w {
                    return Err(bad(&cc_lang::t!("it has {} characters, and must have {w}", cells.len())));
                }
                for c in cells {
                    let b = c.as_bytes();
                    let (Some(a), Some(b2), Some(color), 3) =
                        (b.first().and_then(|x| hex(*x)), b.get(1).and_then(|x| hex(*x)), b.get(2).and_then(|x| hex(*x)), b.len())
                    else {
                        return Err(bad(&cc_lang::t!("\"{c}\" isn't a character: two digits for the code, one for the color, such as 20E")));
                    };
                    p.dots.push(a << 4 | b2);
                    p.colors.push(color);
                }
            } else {
                if row.len() != w {
                    return Err(bad(&cc_lang::t!("it has {} dots, and must have {w}", row.chars().count())));
                }
                for c in row.bytes() {
                    p.dots.push(hex(c).ok_or_else(|| bad(&cc_lang::t!("a dot is a digit from 0 to F, its color")))?);
                }
            }
        }
        if f.mode == Mode::Ifli {
            let first = text.lines().position(|l| l.trim_start().starts_with("second:")).map_or(1, |i| i + 2);
            let problem = |r: usize, text: String| Problem { line: first + r.min(h), column: 1, text };
            if f.second.len() != h {
                return Err(problem(f.second.len(), cc_lang::t!("an IFLI picture has {h} rows in `second`, and here are {}", f.second.len())));
            }
            for (r, row) in f.second.iter().enumerate() {
                let bad = |what: &str| problem(r, cc_lang::t!("row {} of the second picture: {what}", r + 1));
                if row.len() != w {
                    return Err(bad(&cc_lang::t!("it has {} dots, and must have {w}", row.chars().count())));
                }
                for c in row.bytes() {
                    p.dots.push(hex(c).ok_or_else(|| bad(&cc_lang::t!("a dot is a digit from 0 to F, its color")))?);
                }
            }
        } else if !f.second.is_empty() {
            let line = text.lines().position(|l| l.trim_start().starts_with("second:")).map_or(1, |i| i + 1);
            return Err(Problem { line, column: 1, text: cc_lang::t!("only IFLI pictures have a second one") });
        }
        if !f.layers.is_empty() {
            if f.mode == Mode::Petscii {
                let line = text.lines().position(|l| l.contains("layers:")).map_or(1, |i| i + 1);
                return Err(Problem { line, column: 1, text: cc_lang::t!("PETSCII pictures have no layers") });
            }
            p.layers.push(Layer { name: String::new(), hidden: false, dots: p.dots.clone() });
            // Each layer's rows begin after the n-th `rows:` of the text.
            let starts: Vec<usize> = text.lines().enumerate().filter(|(_, l)| l.trim_start().starts_with("rows:")).map(|(i, _)| i + 2).collect();
            for (n, l) in f.layers.iter().enumerate() {
                let first = starts.get(n + 1).copied().unwrap_or(1);
                let problem = |r: usize, text: String| Problem { line: first + r.min(h), column: 1, text };
                if l.rows.len() != h {
                    return Err(problem(l.rows.len(), cc_lang::t!("the layer {:?} has {} rows, and must have {h}", l.name, l.rows.len())));
                }
                let mut dots = Vec::with_capacity(w * h);
                for (r, row) in l.rows.iter().enumerate() {
                    let bad = |what: &str| problem(r, cc_lang::t!("row {} of the layer {:?}: {what}", r + 1, l.name));
                    if row.len() != w {
                        return Err(bad(&cc_lang::t!("it has {} dots, and must have {w}", row.chars().count())));
                    }
                    for c in row.bytes() {
                        dots.push(if c == b'.' {
                            CLEAR
                        } else {
                            hex(c).ok_or_else(|| bad(&cc_lang::t!("a dot is a digit from 0 to F, its color, or . for none")))?
                        });
                    }
                }
                p.layers.push(Layer { name: l.name.clone(), hidden: l.hidden, dots });
            }
            p.compose();
        }
        Ok(p)
    }

    /// Always the same text for the same picture.
    pub fn write(&self) -> String {
        let mut t = String::from("// A picture for the C64. ClockCycleIDE's image editor writes this file.\n(\n");
        let w = &mut t;
        // Writing to a String can't fail.
        let _ = writeln!(w, "    format: {FORMAT},\n    mode: {:?},\n    background: {:?},\n    border: {:?},", self.mode, self.background, self.border);
        if self.mode.line_backgrounds() {
            let digits: String = self.backgrounds.iter().map(|d| HEX[*d as usize & 15] as char).collect();
            let _ = writeln!(w, "    // The background of each line, from the top.\n    backgrounds: \"{digits}\",");
        }
        if !self.shared.is_empty() {
            let names: Vec<String> = self.shared.iter().map(|c| format!("{:?}", Color::from_nibble(*c))).collect();
            let what = if self.mode == Mode::Ecm { "The other three backgrounds" } else { "The colors that all fields share" };
            let _ = writeln!(w, "    // {what}.\n    shared: [{}],", names.join(", "));
        }
        if self.mode == Mode::Petscii {
            let _ = writeln!(w, "    lower: {},", self.lower);
            w.push_str("    // Each character: two digits for its screen code, one for its color.\n    rows: [\n");
            for (codes, colors) in self.dots.chunks(COLUMNS).zip(self.colors.chunks(COLUMNS)) {
                let row: Vec<String> = codes.iter().zip(colors).map(|(c, k)| format!("{c:02X}{}", HEX[*k as usize & 15] as char)).collect();
                let _ = writeln!(w, "        \"{}\",", row.join(" "));
            }
        } else {
            w.push_str("    // A digit for the color of each dot: 0 Black, 1 White, 2 Red ... F LightGray.\n    rows: [\n");
            let own = self.layers.first().map_or(&self.dots, |l| &l.dots);
            let (first, second) = own.split_at(own.len().min(self.mode.width() * HEIGHT));
            let rows = |w: &mut String, dots: &[u8]| {
                for row in dots.chunks(self.mode.width()) {
                    let row: String = row.iter().map(|d| HEX[*d as usize & 15] as char).collect();
                    let _ = writeln!(w, "        \"{row}\",");
                }
            };
            rows(w, first);
            if !second.is_empty() {
                w.push_str("    ],\n    // IFLI: the second picture, which the C64 shows a dot further right in every other frame.\n    second: [\n");
                rows(w, second);
            }
        }
        w.push_str("    ],\n");
        if self.layers.len() > 1 {
            w.push_str("    // Over the picture, from the bottom up: . shows what is below.\n    layers: [\n");
            for l in &self.layers[1..] {
                let _ = writeln!(w, "        (\n            name: {:?},", l.name);
                if l.hidden {
                    w.push_str("            hidden: true,\n");
                }
                w.push_str("            rows: [\n");
                for row in l.dots.chunks(self.mode.width()) {
                    let row: String = row.iter().map(|d| if *d == CLEAR { '.' } else { HEX[*d as usize & 15] as char }).collect();
                    let _ = writeln!(w, "                \"{row}\",");
                }
                w.push_str("            ],\n        ),\n");
            }
            w.push_str("    ],\n");
        }
        w.push_str(")\n");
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
        if mode == Mode::Fli {
            p.backgrounds = (0..HEIGHT).map(|y| [0, 6, 11][y % 3]).collect();
        }
        // Characters: diagonal lines in the first quarter, on the background.
        if mode.chars().is_some() {
            for y in 0..HEIGHT {
                for x in (0..w / 4).filter(|x| (x + y) % mode.chars().unwrap().cell_width() == 0) {
                    p.dots[y * w + x] = 5;
                }
            }
        }
        p.mend();
        p
    }

    #[test]
    fn there_and_back() {
        let all = [Mode::Hires, Mode::Multicolor, Mode::Petscii, Mode::Fli, Mode::Afli, Mode::Characters, Mode::MulticolorCharacters, Mode::Ecm];
        for mode in all {
            let p = sample(mode);
            let t = p.write();
            assert_eq!(Picture::read(&t), Ok(p.clone()), "{mode:?}");
            let more = (mode == Mode::Petscii) as usize + 2 * (mode == Mode::Fli || !p.shared.is_empty()) as usize;
            assert_eq!(t.lines().count(), mode.height() + 10 + more, "{mode:?}");
        }
        let t = sample(Mode::Ecm).write();
        assert!(t.contains("    // The other three backgrounds.\n    shared: [DarkGray, Blue, Brown],"), "{t}");
        let wrong = Picture::read(&t.replacen("[DarkGray, Blue, Brown]", "[DarkGray]", 1)).unwrap_err();
        assert_eq!(wrong.text, "Ecm pictures have 3 shared colors, here are 1");
        assert_eq!(wrong.line, t.lines().position(|l| l.contains("shared:")).unwrap() + 1);
        let t = sample(Mode::Fli).write();
        assert!(t.contains("    backgrounds: \"06B06B"), "{t}");
        assert_eq!(Picture::read(" \n"), Ok(Picture::new(Mode::Multicolor)));
        let t = sample(Mode::Petscii).write();
        assert!(t.contains("        \"000 010 020 030 040 050 060 070 080 090 0A0 0B0"), "{t}");
    }

    #[test]
    fn layers() {
        let mut p = sample(Mode::Multicolor);
        let flat = p.clone();
        let draw = |p: &mut Picture, layer: usize, color: u8, points: Vec<Point>| {
            let e =
                PictureEdit::Draw { tool: Tool::Line, points, color: Some(color), code: None, mirror: Mirror::default(), stencil: vec![], pen: Pen::default() };
            p.edit_in(&e, layer).unwrap();
        };
        p.edit(&PictureEdit::AddLayer { above: 0, name: "Sun".into() }).unwrap();
        assert_eq!((p.layers.len(), &p.dots), (2, &flat.dots));
        // On the layer: seen, and only there; the picture's own stays.
        draw(&mut p, 1, 6, vec![(0, 5), (159, 5)]);
        assert!(p.dots[5 * 160..6 * 160].iter().all(|d| *d == 6));
        assert_eq!(p.layers[0].dots, flat.dots);
        assert!(p.layers[1].dots[5 * 160..6 * 160].iter().all(|d| *d == 6) && p.layers[1].dots[..5 * 160].iter().all(|d| *d == CLEAR));
        assert_eq!(p.clashes(), Vec::<usize>::new());
        // The file has them, and gives them back.
        let t = p.write();
        assert!(t.contains("    layers: [\n        (\n            name: \"Sun\",\n            rows: [\n                \"....."), "{t}");
        assert_eq!(Picture::read(&t), Ok(p.clone()));
        // Hidden: the picture is as before, and the file says so.
        p.edit(&PictureEdit::ShowLayer { layer: 1, on: false }).unwrap();
        assert_eq!(p.dots, flat.dots);
        assert!(p.write().contains("            hidden: true,\n"));
        assert_eq!(Picture::read(&p.write()), Ok(p.clone()));
        p.edit(&PictureEdit::ShowLayer { layer: 1, on: true }).unwrap();
        // Drawn below the layer: kept there, but the layer is seen.
        draw(&mut p, 0, 1, vec![(10, 5), (20, 5)]);
        assert_eq!((p.dots[5 * 160 + 15], p.layers[0].dots[5 * 160 + 15]), (6, 1));
        // The clear colour on the layer shows what is below.
        draw(&mut p, 1, CLEAR_INK, vec![(10, 5), (20, 5)]);
        assert_eq!((p.dots[5 * 160 + 15], p.layers[1].dots[5 * 160 + 15]), (1, CLEAR));
        assert!(
            p.edit_in(
                &PictureEdit::Draw {
                    tool: Tool::Pencil,
                    points: vec![(0, 0)],
                    color: Some(CLEAR_INK),
                    code: None,
                    mirror: Mirror::default(),
                    stencil: vec![],
                    pen: Pen::default()
                },
                0
            )
            .is_err()
        );
        // The background's dots change in every layer.
        p.edit(&PictureEdit::AddLayer { above: 1, name: "Top".into() }).unwrap();
        draw(&mut p, 2, 0, vec![(100, 100), (103, 100)]);
        assert_eq!(p.layers[2].dots[100 * 160 + 101], 0);
        p.edit(&PictureEdit::Colors { background: Color::Brown, border: Color::Black }).unwrap();
        assert_eq!((p.layers[2].dots[100 * 160 + 101], p.dots[100 * 160 + 101], p.layers[0].dots[0]), (9, 9, 9));
        // Moved, renamed, merged: at last the picture has one layer again.
        p.edit(&PictureEdit::MoveLayer { layer: 2, to: 1 }).unwrap();
        assert_eq!(p.layers.iter().map(|l| l.name.as_str()).collect::<Vec<_>>(), ["", "Top", "Sun"]);
        p.edit(&PictureEdit::RenameLayer { layer: 1, name: "Flowers".into() }).unwrap();
        assert_eq!(p.layers[1].name, "Flowers");
        let seen = p.dots.clone();
        p.edit(&PictureEdit::MergeDown { layer: 2 }).unwrap();
        p.edit(&PictureEdit::MergeDown { layer: 1 }).unwrap();
        assert_eq!((p.layers.len(), &p.dots), (0, &seen));
        assert!(!p.write().contains("layers"));
        assert!(p.edit(&PictureEdit::DeleteLayer { layer: 0 }).is_err());
        assert!(Picture::new(Mode::Petscii).edit(&PictureEdit::AddLayer { above: 0, name: "x".into() }).is_err());
        // A row that is wrong is found in its layer.
        let mut q = sample(Mode::Hires);
        q.edit(&PictureEdit::AddLayer { above: 0, name: "Sky".into() }).unwrap();
        let t = q.write();
        let second = t.lines().enumerate().filter(|(_, l)| l.trim_start().starts_with("rows:")).nth(1).unwrap().0 + 1;
        let bad = t.replacen(&format!("\"{}\"", ".".repeat(320)), &format!("\"{}\"", "x".repeat(320)), 1);
        let e = Picture::read(&bad).unwrap_err();
        assert_eq!((e.line, e.text.contains("row 1 of the layer \"Sky\"")), (second + 1, true), "{e:?}");
    }

    #[test]
    fn ifli() {
        let mut p = Picture::new(Mode::Ifli);
        assert_eq!((p.dots.len(), p.backgrounds.len(), p.mode.width(), p.mode.wide()), (2 * 160 * 200, 200, 160, 2));
        let draw = |p: &mut Picture, which: usize, color: u8, points: Vec<Point>| {
            let e =
                PictureEdit::Draw { tool: Tool::Line, points, color: Some(color), code: None, mirror: Mirror::default(), stencil: vec![], pen: Pen::default() };
            p.edit_in(&e, which).unwrap();
        };
        let at = |frame: usize, x: usize, y: usize| frame * 32000 + y * 160 + x;
        // Both pictures, or one of them.
        draw(&mut p, 0, 2, vec![(40, 10), (60, 10)]);
        assert_eq!((p.dots[at(0, 50, 10)], p.dots[at(1, 50, 10)]), (2, 2));
        draw(&mut p, 2, 5, vec![(40, 20), (60, 20)]);
        assert_eq!((p.dots[at(0, 50, 20)], p.dots[at(1, 50, 20)]), (0, 5));
        // A fill stays in its picture.
        let fill = PictureEdit::Draw {
            tool: Tool::Fill,
            points: vec![(100, 100)],
            color: Some(6),
            code: None,
            mirror: Mirror::default(),
            stencil: vec![],
            pen: Pen::default(),
        };
        p.edit_in(&fill, 1).unwrap();
        assert_eq!((p.dots[at(0, 100, 150)], p.dots[at(1, 100, 150)]), (6, 0));
        // The colour RAM is the same for both: three colours in a line of the first picture and three others in the
        // second, in one field, and the rules keep it so the C64 can show it.
        p.edit_in(&PictureEdit::Turn { turn: Turn::Clear }, 0).unwrap();
        for (which, colors) in [(1, [1, 2, 3]), (2, [4, 5, 7])] {
            for (i, c) in colors.into_iter().enumerate() {
                draw(&mut p, which, c, vec![(80 + i as i32, 33)]);
            }
        }
        assert_eq!(p.clashes(), Vec::<usize>::new());
        let b = fli::encode(fli::Kind::Fli, &p.backgrounds, &p.dots).unwrap();
        assert_eq!(fli::decode(fli::Kind::Fli, &b), p.dots);
        // The file has both, and gives them back.
        let t = p.write();
        assert!(t.contains("    second: [\n") && t.contains("    backgrounds: \""), "{t}");
        assert_eq!(Picture::read(&t), Ok(p.clone()));
        let short = t.replacen(&format!("        \"{}\",\n    ],\n)", "0".repeat(160)), "    ],\n)", 1);
        assert!(Picture::read(&short).unwrap_err().text.contains("200 rows in `second`, and here are 199"));
        // Flipped, each picture stays itself.
        draw(&mut p, 2, 9, vec![(0, 0), (159, 0)]);
        p.edit(&PictureEdit::Turn { turn: Turn::FlipVertically }).unwrap();
        assert_eq!((p.dots[at(1, 70, 199)], p.dots[at(0, 70, 199)]), (9, 0));
        // A line's background changes in both.
        p.edit(&PictureEdit::LineBackgrounds { from: 5, to: 5, color: Color::Blue }).unwrap();
        assert_eq!((p.dots[at(0, 70, 5)], p.dots[at(1, 70, 5)]), (6, 6));
        assert!(p.edit(&PictureEdit::AddLayer { above: 0, name: "x".into() }).is_err());
        assert!(p.c64_file().is_err());
    }

    #[test]
    fn pictures_of_characters() {
        let draw = |p: &mut Picture, color: u8, points: Vec<Point>| {
            let e = PictureEdit::Draw {
                tool: Tool::Pencil,
                points,
                color: Some(color),
                code: None,
                mirror: Mirror::default(),
                stencil: vec![],
                pen: Pen::default(),
            };
            p.edit(&e).unwrap();
        };
        // Hires characters: a second colour in a field takes the place of the first.
        let mut p = sample(Mode::Characters);
        assert_eq!(p.clashes(), Vec::<usize>::new());
        let field = |p: &Picture, cell: usize| -> Vec<u8> {
            let k = p.mode.chars().unwrap();
            let mut c: Vec<u8> = k.dots(cell).map(|i| p.dots[i]).collect();
            c.sort();
            c.dedup();
            c
        };
        assert_eq!(field(&p, 0), [0, 5]);
        draw(&mut p, 3, vec![(2, 2)]);
        assert_eq!((field(&p, 0), p.clashes()), (vec![0, 3], vec![]));
        let e = p.char_bytes().unwrap();
        assert_eq!((e.screen.len(), e.colors.len(), e.set.len() % 8), (1000, 1000, 0));

        // Multicolour: the shared colours are everywhere; a change of them changes their dots.
        let mut p = sample(Mode::MulticolorCharacters);
        draw(&mut p, 12, vec![(1, 1)]);
        draw(&mut p, 15, vec![(2, 1)]);
        assert_eq!((field(&p, 0), p.clashes()), (vec![0, 5, 12, 15], vec![]));
        p.edit(&PictureEdit::Shared { colors: vec![Color::Cyan, Color::LightGray] }).unwrap();
        assert_eq!((field(&p, 0), p.shared.clone()), (vec![0, 3, 5, 15], vec![3, 15]));
        assert!(p.edit(&PictureEdit::Shared { colors: vec![Color::Cyan] }).is_err());
        // The field's own colour is one of the first eight: a light one becomes one of those.
        draw(&mut p, 13, vec![(3, 3)]);
        assert!(field(&p, 0).iter().all(|c| [0, 3, 15].contains(c) || *c < 8), "{:?}", field(&p, 0));
        assert_eq!(p.clashes(), Vec::<usize>::new());

        // ECM: 64 shapes at most. Noise has many more; Fix Colors makes them fit.
        let mut p = sample(Mode::Ecm);
        let mut seed = 7_u32;
        for d in p.dots.iter_mut() {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            *d = if seed >> 16 & 1 == 1 { 1 } else { 0 };
        }
        assert!(p.clashes().len() > 800, "{}", p.clashes().len());
        assert!(p.char_bytes().is_err());
        p.edit(&PictureEdit::Fix { palette: PaletteName::Colodore }).unwrap();
        assert_eq!(p.clashes(), Vec::<usize>::new());
        assert!(p.char_bytes().unwrap().set.len() <= 64 * 8);
        // The background changes with its dots, as on the C64.
        p.edit(&PictureEdit::Colors { background: Color::Blue, border: Color::Black }).unwrap();
        assert!(p.dots.iter().all(|d| [1, 6].contains(d)));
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
        let t = sample(Mode::Fli).write();
        let p = Picture::read(&t.replacen("backgrounds: \"06B", "backgrounds: \"6B", 1)).unwrap_err();
        assert_eq!((p.line, p.text.contains("200 lines, and here are 199")), (line_of(&t, "backgrounds:"), true));
        assert!(Picture::read(&t.replacen("backgrounds: \"06B", "backgrounds: \"X6B", 1)).unwrap_err().text.contains("digit"));
    }

    fn line_of(t: &str, what: &str) -> usize {
        t.lines().position(|l| l.contains(what)).unwrap() + 1
    }

    #[test]
    fn colours_for_every_line() {
        for mode in [Mode::Fli, Mode::Afli] {
            let k = mode.fli().unwrap();
            let mut p = Picture::new(mode);
            let w = mode.width();
            // An empty picture: FLI all background, AFLI light grey in the bug.
            assert!(p.clashes().is_empty());
            assert_eq!(p.dots[w], k.bug_color(&p.backgrounds, 1));
            // Lines in three colours down one piece: each line may have them, an 8 x 8 field couldn't.
            for (y, c) in (0..8).zip([2, 5, 7, 2, 5, 7, 3, 4]) {
                p.edit(&PictureEdit::Draw {
                    tool: Tool::Line,
                    points: vec![(40, y), (40 + k.piece() as i32 - 1, y)],
                    color: Some(c),
                    code: None,
                    mirror: Mirror::default(),
                    stencil: vec![],
                    pen: Pen::default(),
                })
                .unwrap();
            }
            assert!(p.clashes().is_empty(), "{mode:?}");
            assert_eq!(p.dots[7 * w + 40], 4);
            // Drawing in the bug changes nothing there.
            p.edit(&PictureEdit::Draw {
                tool: Tool::Pencil,
                points: vec![(0, 10)],
                color: Some(9),
                code: None,
                mirror: Mirror::default(),
                stencil: vec![],
                pen: Pen::default(),
            })
            .unwrap();
            assert_eq!(p.dots[10 * w], k.bug_color(&p.backgrounds, 10));
            // Flipped, what comes into the bug follows it; the file has the length the SDK wants.
            p.edit(&PictureEdit::Turn { turn: Turn::FlipHorizontally }).unwrap();
            assert!(p.clashes().is_empty(), "{mode:?}");
            assert_eq!(p.c64_file().unwrap().len(), if mode == Mode::Fli { fli::FLI_FILE } else { fli::AFLI_FILE });
            assert_eq!(p.mode.clash_height(), 1);
        }
        // Backgrounds of lines: their dots of the old background change with them.
        let mut p = sample(Mode::Fli);
        let before = p.dots[160 * 3 + 20];
        assert_eq!(before, p.backgrounds[3]);
        p.edit(&PictureEdit::LineBackgrounds { from: 5, to: 3, color: Color::Purple }).unwrap();
        assert_eq!((p.backgrounds[2], p.backgrounds[3], p.backgrounds[5], p.dots[160 * 3 + 20]), (11, 4, 4, 4));
        assert_eq!(p.dots[160 * 4], 4); // the bug shows the background
        assert!(p.edit(&PictureEdit::LineBackgrounds { from: 0, to: 200, color: Color::Purple }).is_err());
        assert!(sample(Mode::Afli).edit(&PictureEdit::LineBackgrounds { from: 0, to: 1, color: Color::Purple }).is_err());
        p.edit(&PictureEdit::Colors { background: Color::Blue, border: Color::Red }).unwrap();
        assert!(p.backgrounds.iter().all(|b| *b == 6));
        p.edit(&PictureEdit::Turn { turn: Turn::Clear }).unwrap();
        assert!(p.dots.iter().all(|d| *d == 6));
    }

    #[test]
    fn drawing_follows_the_rules() {
        let mut p = Picture::new(Mode::Hires);
        // White on black, then red in the same field: white becomes red, the field stays legal.
        p.edit(&PictureEdit::Draw {
            tool: Tool::Line,
            points: vec![(0, 0), (3, 0)],
            color: Some(1),
            code: None,
            mirror: Mirror::default(),
            stencil: vec![],
            pen: Pen::default(),
        })
        .unwrap();
        p.edit(&PictureEdit::Draw {
            tool: Tool::Pencil,
            points: vec![(5, 0)],
            color: Some(2),
            code: None,
            mirror: Mirror { across: true, down: true, wrap: false },
            stencil: vec![],
            pen: Pen::default(),
        })
        .unwrap();
        assert_eq!(p.dots[..6], [2, 2, 2, 2, 0, 2]);
        // Mirrored: at the right, the bottom, and both.
        assert_eq!((p.dots[314], p.dots[199 * 320 + 5], p.dots[199 * 320 + 314]), (2, 2, 2));
        assert!(p.clashes().is_empty());
        assert!(
            p.edit(&PictureEdit::Draw {
                tool: Tool::Pencil,
                points: vec![(0, 0)],
                color: None,
                code: None,
                mirror: Mirror::default(),
                stencil: vec![],
                pen: Pen::default()
            })
            .is_err()
        );
        // A brush with three colours in one field is made legal.
        p.edit(&PictureEdit::Stamp {
            places: vec![(8, 0)],
            width: 3,
            dots: vec![Some(1), None, Some(15)],
            colors: vec![],
            palette: PaletteName::Colodore,
            stencil: vec![],
        })
        .unwrap();
        assert_eq!(p.dots[8..11], [1, 0, 1]);
        p.edit(&PictureEdit::Spray { points: vec![(100, 100)], color: 5, radius: 6, seed: 1, mirror: Mirror::default(), stencil: vec![] }).unwrap();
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
    fn gradients_stencils_and_seams() {
        // Black to white over every colour by brightness; back the other way round.
        let ramp = Picture::ramp(0, 1, &COLODORE);
        assert_eq!((ramp.len(), ramp[0], ramp[15]), (16, 0, 1));
        let light = |c: u8| cc_vic::oklab(COLODORE[c as usize])[0];
        assert!(ramp.windows(2).all(|w| light(w[0]) <= light(w[1])), "{ramp:?}");
        assert_eq!(Picture::ramp(1, 0, &COLODORE), ramp.iter().rev().copied().collect::<Vec<_>>());
        assert_eq!(Picture::ramp(6, 6, &COLODORE), [6]);

        // A gradient fills the area of the first point and keeps the rules.
        for mode in [Mode::Multicolor, Mode::Hires, Mode::Fli, Mode::Afli] {
            let mut p = Picture::new(mode);
            let w = mode.width() as i32;
            let g = PictureEdit::Gradient {
                shape: cc_paint::Shape::Linear,
                points: vec![(0, 0), (w - 1, 0)],
                from: 0,
                to: 1,
                dither: cc_paint::Dither::Bayer,
                palette: PaletteName::Colodore,
                mirror: Mirror::default(),
                stencil: vec![],
            };
            p.edit(&g).unwrap();
            assert!(p.clashes().is_empty(), "{mode:?}");
            let colours: std::collections::HashSet<u8> = p.dots.iter().copied().collect();
            assert!(colours.len() > 4, "{mode:?}: {colours:?}");
            assert!(Picture::new(Mode::Petscii).edit(&g).is_err());
        }

        // The stencil keeps its colours: a line over a red dot leaves it red. (The C64's rules come first: in a hires
        // field with black, the red one would be a third colour.)
        let mut p = Picture::new(Mode::Multicolor);
        let line = |stencil: Vec<u8>, mirror: Mirror| PictureEdit::Draw {
            tool: Tool::Line,
            points: vec![(0, 0), (7, 0)],
            color: Some(1),
            code: None,
            mirror,
            stencil,
            pen: Pen::default(),
        };
        p.edit(&PictureEdit::Draw {
            tool: Tool::Pencil,
            points: vec![(3, 0)],
            color: Some(2),
            code: None,
            mirror: Mirror::default(),
            stencil: vec![],
            pen: Pen::default(),
        })
        .unwrap();
        p.edit(&line(vec![2], Mirror::default())).unwrap();
        assert_eq!(&p.dots[..8], &[1, 1, 1, 2, 1, 1, 1, 1]);
        // Without seams: what goes over the right edge comes in on the left.
        let mut p = Picture::new(Mode::Hires);
        let wrap = PictureEdit::Draw {
            tool: Tool::Line,
            points: vec![(318, 100), (321, 100)],
            color: Some(1),
            code: None,
            mirror: Mirror { wrap: true, ..Mirror::default() },
            stencil: vec![],
            pen: Pen::default(),
        };
        p.edit(&wrap).unwrap();
        assert_eq!((p.dots[100 * 320], p.dots[100 * 320 + 1], p.dots[100 * 320 + 319], p.dots[100 * 320 + 2]), (1, 1, 1, 0));
    }

    #[test]
    fn characters() {
        let mut p = Picture::new(Mode::Petscii);
        p.edit(&PictureEdit::Draw {
            tool: Tool::Box,
            points: vec![(0, 0), (1, 1)],
            color: Some(2),
            code: Some(0x51),
            mirror: Mirror::default(),
            stencil: vec![],
            pen: Pen::default(),
        })
        .unwrap();
        assert_eq!((p.dots[41], p.colors[41], p.dots[2]), (0x51, 2, SPACE));
        // Only the colour; filling what has the same colour.
        p.edit(&PictureEdit::Draw {
            tool: Tool::Fill,
            points: vec![(5, 5)],
            color: Some(7),
            code: None,
            mirror: Mirror::default(),
            stencil: vec![],
            pen: Pen::default(),
        })
        .unwrap();
        assert_eq!((p.colors[0], p.colors[2], p.dots[2]), (2, 7, SPACE));
        p.edit(&PictureEdit::Stamp {
            places: vec![(39, 0), (0, 24)],
            width: 2,
            dots: vec![Some(1), Some(2)],
            colors: vec![3, 3],
            palette: PaletteName::Colodore,
            stencil: vec![],
        })
        .unwrap();
        assert_eq!((p.dots[39], p.colors[39], p.dots[40], p.dots[961]), (1, 3, 0x51, 2));
        p.edit(&PictureEdit::Lower { on: true }).unwrap();
        p.edit(&PictureEdit::Turn { turn: Turn::FlipVertically }).unwrap();
        assert_eq!((p.lower, p.dots[24 * 40 + 39], p.colors[24 * 40 + 39]), (true, 1, 3));
    }

    #[test]
    fn pens_patterns_colours_and_shifts() {
        let draw = |tool, points: Vec<Point>, color, pen| PictureEdit::Draw {
            tool,
            points,
            color: Some(color),
            code: None,
            mirror: Mirror::default(),
            stencil: vec![],
            pen,
        };
        let mut p = Picture::new(Mode::Multicolor);
        let bg = p.background as u8;
        let at = |p: &Picture, x: usize, y: usize| p.dots[y * 160 + x];
        // Three dots thick.
        p.edit(&draw(Tool::Line, vec![(10, 10), (20, 10)], 2, Pen { size: 3, round: false, pattern: Pattern::Solid })).unwrap();
        assert_eq!([at(&p, 15, 9), at(&p, 15, 10), at(&p, 15, 11), at(&p, 15, 12)], [2, 2, 2, bg]);
        // Round: the corners stay.
        p.edit(&draw(Tool::Pencil, vec![(50, 50)], 3, Pen { size: 5, round: true, pattern: Pattern::Solid })).unwrap();
        assert_eq!([at(&p, 48, 48), at(&p, 50, 48), at(&p, 48, 50), at(&p, 52, 52)], [bg, 3, 3, bg]);
        // Every other dot of a filled box.
        p.edit(&draw(Tool::Box, vec![(0, 0), (3, 3)], 5, Pen { size: 1, round: true, pattern: Pattern::Half })).unwrap();
        assert_eq!([at(&p, 0, 0), at(&p, 1, 0), at(&p, 1, 1), at(&p, 3, 3)], [5, bg, 5, 5]);
        // A fill ignores the pen's size: it would spill over the edge.
        p.edit(&draw(Tool::Fill, vec![(1, 0)], 6, Pen { size: 5, round: false, pattern: Pattern::Solid })).unwrap();
        assert_eq!([at(&p, 1, 0), at(&p, 0, 0)], [6, 5]);

        // Only inside the area, then everywhere.
        p.edit(&PictureEdit::Replace { from: 2, to: 7, area: Some([0, 0, 15, 15]) }).unwrap();
        assert_eq!([at(&p, 12, 10), at(&p, 18, 10)], [7, 2]);
        p.edit(&PictureEdit::Replace { from: 2, to: 7, area: None }).unwrap();
        assert_eq!(at(&p, 18, 10), 7);
        assert!(p.edit(&PictureEdit::Replace { from: 2, to: 16, area: None }).is_err());

        // A field to the right and back; a dot to the left comes in on the right.
        let before = p.dots.clone();
        p.edit(&PictureEdit::Shift { x: 4, y: 8 }).unwrap();
        assert_eq!((at(&p, 4, 8), at(&p, 19, 18)), (5, 7));
        p.edit(&PictureEdit::Shift { x: -4, y: -8 }).unwrap();
        assert_eq!(p.dots, before);
        p.edit(&PictureEdit::Shift { x: -1, y: 0 }).unwrap();
        assert_eq!(at(&p, 159, 0), 5);
        assert!(p.clashes().is_empty(), "the rules decide what a field that got two halves shows");

        // Layers move with it.
        p.edit(&PictureEdit::AddLayer { above: 0, name: "Top".into() }).unwrap();
        p.edit_in(&draw(Tool::Pencil, vec![(80, 100)], 1, Pen::default()), 1).unwrap();
        p.edit(&PictureEdit::Shift { x: 0, y: 8 }).unwrap();
        assert_eq!((p.layers[1].dots[108 * 160 + 80], at(&p, 80, 108)), (1, 1));

        // PETSCII: the characters and their colours.
        let mut t = Picture::new(Mode::Petscii);
        t.edit(&PictureEdit::Draw {
            tool: Tool::Pencil,
            points: vec![(0, 0)],
            color: Some(7),
            code: Some(0x41),
            mirror: Mirror::default(),
            stencil: vec![],
            pen: Pen::default(),
        })
        .unwrap();
        t.edit(&PictureEdit::Shift { x: 1, y: 1 }).unwrap();
        assert_eq!((t.dots[41], t.colors[41], t.dots[0]), (0x41, 7, SPACE));
    }
}
