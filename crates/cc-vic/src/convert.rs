//! Photos become C64 pictures: scaled with the C64's own shape of dots, compared as the eye sees colours
//! (OKLab), with the best colours for each field, and dithered between them.

use serde::{Deserialize, Serialize};

use crate::bitmap::{self, CELLS, COLUMNS, HEIGHT, Mode, distance, subsets};
use crate::fli::{self, Kind};
use crate::{Palette, oklab_linear};

/// What a picture becomes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Target {
    Hires,
    Multicolor,
    /// Characters of the C64's own set, one colour each on a shared background.
    Petscii,
    /// Colours for every line: multicolour (FLI) and hires (AFLI).
    Fli,
    Afli,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Dither {
    None,
    /// Patterns of 2 x 2, 4 x 4 and 8 x 8 (Bayer).
    Bayer2,
    Bayer4,
    Bayer8,
    /// Only a checkerboard between two colours.
    Checker,
    FloydSteinberg,
    Atkinson,
}

/// How the photo fills the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Fit {
    /// All of the screen; what is too much is cut off.
    Fill,
    /// All of the photo, with black around it.
    Whole,
    /// All of both: the photo is pulled into shape.
    Stretch,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub target: Target,
    pub fit: Fit,
    /// -1 to 1; 0 leaves it as it is.
    pub brightness: f32,
    pub contrast: f32,
    pub saturation: f32,
    pub dither: Dither,
    /// 0 to 1.
    pub strength: f32,
    /// None: the one that suits the photo best. Hires doesn't need one.
    pub background: Option<u8>,
    /// PETSCII: the set with small letters.
    pub lower: bool,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            target: Target::Multicolor,
            fit: Fit::Fill,
            brightness: 0.0,
            contrast: 0.0,
            saturation: 0.0,
            dither: Dither::Bayer4,
            strength: 1.0,
            background: None,
            lower: false,
        }
    }
}

/// A photo: red, green and blue for each dot, row by row.
pub struct Photo<'a> {
    pub width: usize,
    pub height: usize,
    pub rgb: &'a [u8],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Converted {
    /// The colour of each dot.
    Bitmap { mode: Mode, background: u8, dots: Vec<u8> },
    /// The code and the colour of each of the 40 x 25 characters.
    Petscii { background: u8, codes: Vec<u8>, colors: Vec<u8> },
    /// The colour of each dot, and a background for each line (FLI; AFLI has none).
    Fli { kind: Kind, backgrounds: Vec<u8>, dots: Vec<u8> },
}

/// A hires dot of a PAL C64 is a little narrower than high.
pub const ASPECT: f32 = 0.936;

/// None: `stop` said so. PETSCII needs the character set: 2048 bytes, 8 for each character.
pub fn convert(photo: &Photo, s: &Settings, palette: &Palette, characters: Option<&[u8]>, stop: &dyn Fn() -> bool) -> Option<Converted> {
    let width = match s.target {
        Target::Multicolor | Target::Fli => 160,
        _ => 320,
    };
    let lab = look(photo, s, width);
    let colors = palette.map(crate::oklab);
    match s.target {
        Target::Petscii => petscii(&lab, s, &colors, characters.unwrap_or(&[0; 2048]), stop),
        Target::Hires | Target::Multicolor => {
            let mode = if s.target == Target::Hires { Mode::Hires } else { Mode::Multicolor };
            let background = match mode {
                Mode::Hires => s.background.unwrap_or(0),
                Mode::Multicolor => s.background.unwrap_or_else(|| best_background(&lab, mode, &colors)),
            };
            let mut sets = Vec::with_capacity(CELLS);
            for cell in 0..CELLS {
                if cell % COLUMNS == 0 && stop() {
                    return None;
                }
                sets.push(best_set(&lab, mode, cell, background, &colors, s.dither != Dither::None));
            }
            let dots = dither(&lab, mode.width(), |x, y| mode.cell(x, y), &sets, &colors, s);
            debug_assert!(bitmap::clashes(mode, background, &dots).is_empty());
            Some(Converted::Bitmap { mode, background, dots })
        }
        Target::Fli | Target::Afli => {
            let kind = if s.target == Target::Fli { Kind::Fli } else { Kind::Afli };
            let backgrounds = match kind {
                Kind::Fli => line_backgrounds(&lab, s.background, &colors),
                Kind::Afli => vec![0; HEIGHT],
            };
            let sets = line_sets(&lab, kind, &backgrounds, &colors, s.dither != Dither::None, stop)?;
            let dots = dither(&lab, kind.width(), |x, y| kind.piece_of(x, y), &sets, &colors, s);
            debug_assert!(fli::clashes(kind, &backgrounds, &dots).is_empty());
            Some(Converted::Fli { kind, backgrounds, dots })
        }
    }
}

/// FLI: for each line the colour that most of its dots are nearest to, or the one that was chosen.
fn line_backgrounds(lab: &[[f32; 3]], chosen: Option<u8>, colors: &[[f32; 3]; 16]) -> Vec<u8> {
    let w = Kind::Fli.width();
    (0..HEIGHT)
        .map(|y| {
            chosen.unwrap_or_else(|| {
                let mut n = [0_u32; 16];
                (0..w).filter(|x| !Kind::Fli.in_bug(*x, y)).for_each(|x| n[nearest(lab[y * w + x], colors, 0..16) as usize] += 1);
                (0..16).max_by_key(|c| (n[*c as usize], std::cmp::Reverse(*c))).unwrap_or(0)
            })
        })
        .collect()
}

/// The colours of each piece of a line (40 x 200): the line's background, the line's two, and the field's
/// colour RAM (FLI); the line's two (AFLI). In the bug only the colour the C64 shows there.
fn line_sets(lab: &[[f32; 3]], kind: Kind, backgrounds: &[u8], colors: &[[f32; 3]; 16], mixing: bool, stop: &dyn Fn() -> bool) -> Option<Vec<Vec<u8>>> {
    let w = kind.width();
    let mut sets = vec![vec![]; COLUMNS * HEIGHT];
    for cell in 0..CELLS {
        if cell % COLUMNS == 0 && stop() {
            return None;
        }
        let (x0, top) = (cell % COLUMNS * kind.piece(), cell / COLUMNS * 8);
        // The groups of lines with the same two colours: 196 to 199 are one.
        let mut groups: Vec<Vec<usize>> = vec![];
        for y in top..top + 8 {
            match groups.last_mut() {
                Some(g) if y > fli::LAST_OWN && g[0] >= fli::LAST_OWN => g.push(y),
                _ => groups.push(vec![y]),
            }
        }
        let dots = |lines: &[usize]| -> Vec<(usize, [f32; 3])> {
            lines.iter().flat_map(|y| (x0..x0 + kind.piece()).filter(move |x| !kind.in_bug(*x, *y)).map(move |x| (*y, lab[y * w + x]))).collect()
        };
        let all = dots(&(top..top + 8).collect::<Vec<_>>());
        let mut fit: Vec<(f32, u8)> = (0..16u8).map(|c| (all.iter().map(|(_, p)| distance(*p, colors[c as usize])).sum(), c)).collect();
        fit.sort_by(|a, b| a.0.total_cmp(&b.0));
        let candidates: Vec<u8> = fit.iter().take(if kind == Kind::Fli { 6 } else { 7 }).map(|f| f.1).collect();
        let error = |dots: &[(usize, [f32; 3])], set: &[u8], shared: Option<u8>| -> f32 {
            dots.iter()
                .map(|(y, p)| {
                    let bg = (kind == Kind::Fli).then(|| backgrounds[*y]);
                    let s: Vec<u8> = set.iter().copied().chain(shared).chain(bg).collect();
                    let mut best = f32::MAX;
                    for (i, a) in s.iter().enumerate() {
                        best = best.min(distance(*p, colors[*a as usize]));
                        if mixing {
                            for b in &s[i + 1..] {
                                best = best.min(mix(*p, colors[*a as usize], colors[*b as usize]).0);
                            }
                        }
                    }
                    best
                })
                .sum()
        };
        // For each colour of the colour RAM (FLI), the best two for each group, and the sum of their errors.
        let pairs_for = |shared: Option<u8>| -> (f32, Vec<Vec<u8>>) {
            let own: Vec<u8> = candidates.iter().copied().filter(|c| Some(*c) != shared).collect();
            let mut total = (0.0, vec![]);
            for lines in &groups {
                let d = dots(lines);
                let (e, pair) = subsets(own.len(), 2)
                    .map(|s| s.iter().map(|i| own[*i]).collect::<Vec<u8>>())
                    .map(|p| (error(&d, &p, shared), p))
                    .min_by(|a, b| a.0.total_cmp(&b.0))
                    .unwrap_or((0.0, vec![]));
                total.0 += e;
                total.1.push(pair);
            }
            total
        };
        let choices: Vec<Option<u8>> = if kind == Kind::Fli { candidates.iter().copied().map(Some).collect() } else { vec![None] };
        let (shared, pairs) =
            choices.into_iter().map(|s| (s, pairs_for(s))).min_by(|a, b| a.1.0.total_cmp(&b.1.0)).map(|(s, (_, p))| (s, p)).unwrap_or((None, vec![]));
        for (lines, pair) in groups.iter().zip(pairs) {
            for &y in lines {
                let bg = (kind == Kind::Fli).then(|| backgrounds[y]);
                sets[y * COLUMNS + cell % COLUMNS] = pair.iter().copied().chain(shared).chain(bg).collect();
            }
        }
    }
    for y in 1..HEIGHT {
        for column in 0..fli::BUG_COLUMNS {
            sets[y * COLUMNS + column] = vec![kind.bug_color(backgrounds, y)];
        }
    }
    Some(sets)
}

/// The photo with `width` x 200 dots, as OKLab, with brightness, contrast and saturation.
fn look(photo: &Photo, s: &Settings, width: usize) -> Vec<[f32; 3]> {
    // The screen as it looks: 320 dots of 0.936, 200 high.
    let screen = 320.0 * ASPECT / HEIGHT as f32;
    let (pw, ph) = (photo.width.max(1) as f32, photo.height.max(1) as f32);
    let shape = pw / ph;
    // The part of the photo that is used, and where on the screen it goes, in parts of 1.
    let (mut from, mut to) = ([0.0, 0.0, pw, ph], [0.0, 0.0, 1.0, 1.0]);
    match s.fit {
        Fit::Stretch => {}
        Fit::Fill if shape > screen => {
            let w = ph * screen;
            from = [(pw - w) / 2.0, 0.0, w, ph];
        }
        Fit::Fill => {
            let h = pw / screen;
            from = [0.0, (ph - h) / 2.0, pw, h];
        }
        Fit::Whole if shape > screen => {
            let h = screen / shape;
            to = [0.0, (1.0 - h) / 2.0, 1.0, h];
        }
        Fit::Whole => {
            let w = shape / screen;
            to = [(1.0 - w) / 2.0, 0.0, w, 1.0];
        }
    }
    let linear: Vec<[f32; 3]> = photo.rgb.as_chunks::<3>().0.iter().map(|p| p.map(to_linear)).collect();
    let mut out = vec![[0.0; 3]; width * HEIGHT];
    for y in 0..HEIGHT {
        for x in 0..width {
            // Where this dot is on the screen, and in the photo.
            let (u0, u1) = (x as f32 / width as f32, (x + 1) as f32 / width as f32);
            let (v0, v1) = (y as f32 / HEIGHT as f32, (y + 1) as f32 / HEIGHT as f32);
            let inside = |a: f32, start: f32, len: f32| (a - start) / len;
            let (a0, a1) = (inside(u0, to[0], to[2]), inside(u1, to[0], to[2]));
            let (b0, b1) = (inside(v0, to[1], to[3]), inside(v1, to[1], to[3]));
            if a1 <= 0.0 || a0 >= 1.0 || b1 <= 0.0 || b0 >= 1.0 {
                continue;
            }
            let rect = [from[0] + a0.max(0.0) * from[2], from[0] + a1.min(1.0) * from[2], from[1] + b0.max(0.0) * from[3], from[1] + b1.min(1.0) * from[3]];
            out[y * width + x] = adjust(oklab_linear(average(&linear, photo.width, photo.height, rect)), s);
        }
    }
    out
}

fn to_linear(c: u8) -> f32 {
    let c = c as f32 / 255.0;
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

/// The mean of the photo in a rectangle (left, right, top, bottom), each dot by how much of it is inside.
fn average(linear: &[[f32; 3]], w: usize, h: usize, [l, r, t, b]: [f32; 4]) -> [f32; 3] {
    let (x0, x1) = ((l.floor() as usize).min(w - 1), (r.ceil() as usize).clamp(1, w));
    let (y0, y1) = ((t.floor() as usize).min(h - 1), (b.ceil() as usize).clamp(1, h));
    let mut sum = [0.0; 3];
    let mut all = 0.0;
    for y in y0..y1.max(y0 + 1) {
        let wy = ((y + 1) as f32).min(b) - (y as f32).max(t);
        for x in x0..x1.max(x0 + 1) {
            let wx = ((x + 1) as f32).min(r) - (x as f32).max(l);
            let k = wx.max(0.001) * wy.max(0.001);
            let p = linear[y * w + x];
            (0..3).for_each(|i| sum[i] += p[i] * k);
            all += k;
        }
    }
    sum.map(|v| v / all)
}

fn adjust([l, a, b]: [f32; 3], s: &Settings) -> [f32; 3] {
    let l = (l - 0.5) * (1.0 + s.contrast) + 0.5 + s.brightness * 0.3;
    let k = 1.0 + s.saturation;
    [l, a * k, b * k]
}

/// The colour that is among the four most fitting of most fields.
fn best_background(lab: &[[f32; 3]], mode: Mode, colors: &[[f32; 3]; 16]) -> u8 {
    let mut votes = [0_u32; 16];
    for cell in 0..CELLS {
        let mut n = [0_u32; 16];
        mode.dots(cell).for_each(|i| n[nearest(lab[i], colors, 0..16) as usize] += 1);
        let mut order: Vec<usize> = (0..16).filter(|c| n[*c] > 0).collect();
        order.sort_by_key(|c| std::cmp::Reverse(n[*c]));
        order.iter().take(4).for_each(|c| votes[*c] += 1);
    }
    (0..16).max_by_key(|c| (votes[*c as usize], std::cmp::Reverse(*c))).unwrap_or(0)
}

fn nearest(p: [f32; 3], colors: &[[f32; 3]; 16], among: impl IntoIterator<Item = u8>) -> u8 {
    among.into_iter().min_by(|a, b| distance(p, colors[*a as usize]).total_cmp(&distance(p, colors[*b as usize]))).unwrap_or(0)
}

/// How far `p` is from what a mix of `a` and `b` can look like, and how much of `b` that mix has. A mix
/// of colours far apart is grainy: that counts a little.
fn mix(p: [f32; 3], a: [f32; 3], b: [f32; 3]) -> (f32, f32) {
    let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let len = ab.iter().map(|v| v * v).sum::<f32>();
    if len < 1e-9 {
        return (distance(p, a), 0.0);
    }
    let t = ((0..3).map(|i| (p[i] - a[i]) * ab[i]).sum::<f32>() / len).clamp(0.0, 1.0);
    let m = [a[0] + t * ab[0], a[1] + t * ab[1], a[2] + t * ab[2]];
    (distance(p, m) + GRAIN * t * (1.0 - t) * len, t)
}

const GRAIN: f32 = 0.15;

/// The colours for a field: the background (multicolour) and those of its own.
fn best_set(lab: &[[f32; 3]], mode: Mode, cell: usize, background: u8, colors: &[[f32; 3]; 16], mixing: bool) -> Vec<u8> {
    let dots: Vec<[f32; 3]> = mode.dots(cell).map(|i| lab[i]).collect();
    let shared: Vec<u8> = if mode == Mode::Multicolor { vec![background] } else { vec![] };
    // The colours nearest to the field's dots come into question.
    let mut fit: Vec<(f32, u8)> = (0..16u8).filter(|c| !shared.contains(c)).map(|c| (dots.iter().map(|p| distance(*p, colors[c as usize])).sum(), c)).collect();
    fit.sort_by(|a, b| a.0.total_cmp(&b.0));
    let candidates: Vec<u8> = fit.iter().take(7).map(|f| f.1).collect();
    let error = |set: &[u8]| -> f32 {
        dots.iter()
            .map(|p| {
                let mut best = f32::MAX;
                for (i, a) in set.iter().enumerate() {
                    best = best.min(distance(*p, colors[*a as usize]));
                    if mixing {
                        for b in &set[i + 1..] {
                            best = best.min(mix(*p, colors[*a as usize], colors[*b as usize]).0);
                        }
                    }
                }
                best
            })
            .sum()
    };
    subsets(candidates.len(), mode.own())
        .map(|s| shared.iter().copied().chain(s.iter().map(|i| candidates[*i])).collect::<Vec<u8>>())
        .min_by(|a, b| error(a).total_cmp(&error(b)))
        .unwrap_or(shared)
}

/// The threshold for a place: 0 to 1.
fn pattern(d: Dither, x: usize, y: usize) -> f32 {
    fn bayer(n: usize, x: usize, y: usize) -> usize {
        if n == 1 {
            return 0;
        }
        let (h, x2, y2) = (n / 2, x % n, y % n);
        let q = [[0, 2], [3, 1]][y2 / h][x2 / h];
        4 * bayer(h, x2 % h, y2 % h) + q
    }
    let n = match d {
        Dither::Bayer2 => 2,
        Dither::Bayer4 => 4,
        Dither::Bayer8 => 8,
        Dither::Checker => return if (x + y).is_multiple_of(2) { 0.25 } else { 0.75 },
        _ => return 0.5,
    };
    (bayer(n, x, y) as f32 + 0.5) / (n * n) as f32
}

/// Each dot gets a colour of its piece's set (`piece`: which one).
fn dither(lab: &[[f32; 3]], w: usize, piece: impl Fn(usize, usize) -> usize, sets: &[Vec<u8>], colors: &[[f32; 3]; 16], s: &Settings) -> Vec<u8> {
    let set = |x: usize, y: usize| &sets[piece(x, y)];
    let mut dots = vec![0; w * HEIGHT];
    match s.dither {
        Dither::FloydSteinberg | Dither::Atkinson => {
            let mut error = vec![[0.0_f32; 3]; w * (HEIGHT + 2)];
            let spread: &[(i32, usize, f32)] = if s.dither == Dither::Atkinson {
                &[(1, 0, 0.125), (2, 0, 0.125), (-1, 1, 0.125), (0, 1, 0.125), (1, 1, 0.125), (0, 2, 0.125)]
            } else {
                &[(1, 0, 7.0 / 16.0), (-1, 1, 3.0 / 16.0), (0, 1, 5.0 / 16.0), (1, 1, 1.0 / 16.0)]
            };
            for y in 0..HEIGHT {
                // Every other row backwards: no diagonal stripes.
                let back = y % 2 == 1;
                for i in 0..w {
                    let x = if back { w - 1 - i } else { i };
                    let at = y * w + x;
                    let want = [0, 1, 2].map(|k| lab[at][k] + error[at][k]);
                    let want = [want[0].clamp(-0.2, 1.2), want[1].clamp(-0.5, 0.5), want[2].clamp(-0.5, 0.5)];
                    let c = nearest(want, colors, set(x, y).iter().copied());
                    dots[at] = c;
                    let e = [0, 1, 2].map(|k| (want[k] - colors[c as usize][k]) * s.strength);
                    for &(dx, dy, k) in spread {
                        let dx = if back { -dx } else { dx };
                        let nx = x as i32 + dx;
                        if (0..w as i32).contains(&nx) {
                            let to = (y + dy) * w + nx as usize;
                            (0..3).for_each(|j| error[to][j] += e[j] * k);
                        }
                    }
                }
            }
        }
        _ => {
            for y in 0..HEIGHT {
                for x in 0..w {
                    let p = lab[y * w + x];
                    let all = set(x, y);
                    // The two colours whose mix comes nearest, and how much of the second one.
                    let (mut best, mut pick) = (f32::MAX, (all[0], all[0], 0.0));
                    for (i, a) in all.iter().enumerate() {
                        let d = distance(p, colors[*a as usize]);
                        if d < best {
                            (best, pick) = (d, (*a, *a, 0.0));
                        }
                        if s.dither == Dither::None {
                            continue;
                        }
                        for b in &all[i + 1..] {
                            let (d, t) = mix(p, colors[*a as usize], colors[*b as usize]);
                            if d < best {
                                (best, pick) = (d, (*a, *b, t));
                            }
                        }
                    }
                    let threshold = 0.5 + (pattern(s.dither, x, y) - 0.5) * s.strength;
                    dots[y * w + x] = if pick.2 > threshold { pick.1 } else { pick.0 };
                }
            }
        }
    }
    dots
}

/// Each field becomes the character and colour that look most like it.
fn petscii(lab: &[[f32; 3]], s: &Settings, colors: &[[f32; 3]; 16], characters: &[u8], stop: &dyn Fn() -> bool) -> Option<Converted> {
    let background = s.background.unwrap_or_else(|| {
        let mut n = [0_u32; 16];
        lab.iter().for_each(|p| n[nearest(*p, colors, 0..16) as usize] += 1);
        (0..16).max_by_key(|c| n[*c as usize]).unwrap_or(0)
    });
    // Characters 128 to 255 are the first ones the other way round.
    let glyph = |code: usize| -> u64 {
        let rows = &characters[(code & 127) * 8..(code & 127) * 8 + 8];
        let g = rows.iter().fold(0_u64, |all, r| all << 8 | *r as u64);
        if code >= 128 { !g } else { g }
    };
    let glyphs: Vec<u64> = (0..256).map(glyph).collect();
    let (mut codes, mut cell_colors) = (vec![0; CELLS], vec![0; CELLS]);
    for cell in 0..CELLS {
        if cell % COLUMNS == 0 && stop() {
            return None;
        }
        // Dot 0 is the top left one, the highest bit of the glyph.
        let dots: Vec<[f32; 3]> = Mode::Hires.dots(cell).map(|i| lab[i]).collect();
        let far = |c: u8| -> Vec<f32> { dots.iter().map(|p| distance(*p, colors[c as usize])).collect() };
        let back = far(background);
        let empty: f32 = back.iter().sum();
        let mut fit: Vec<(f32, u8)> = (0..16u8).map(|c| (far(c).iter().sum(), c)).collect();
        fit.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut best = (f32::MAX, 32_u8, background);
        for &(_, c) in fit.iter().take(4) {
            let gain: Vec<f32> = far(c).iter().zip(&back).map(|(a, b)| a - b).collect();
            for (code, g) in glyphs.iter().enumerate() {
                let mut e = empty;
                let mut bits = *g;
                while bits != 0 {
                    let i = bits.leading_zeros() as usize;
                    e += gain[i];
                    bits &= !(1 << (63 - i));
                }
                if e < best.0 - 1e-6 {
                    best = (e, code as u8, c);
                }
            }
        }
        (codes[cell], cell_colors[cell]) = (best.1, best.2);
    }
    Some(Converted::Petscii { background, codes, colors: cell_colors })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{COLODORE, PEPTO};

    fn photo(w: usize, h: usize, f: impl Fn(usize, usize) -> [u8; 3]) -> Vec<u8> {
        (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).flat_map(|(x, y)| f(x, y)).collect()
    }

    fn bitmap(c: Option<Converted>) -> (Mode, u8, Vec<u8>) {
        match c {
            Some(Converted::Bitmap { mode, background, dots }) => (mode, background, dots),
            x => panic!("{x:?}"),
        }
    }

    #[test]
    fn colours_of_the_palette_stay() {
        // Each colour of the palette in a band: nothing to dither, nothing lost.
        let rgb = photo(320, 160, |x, _| COLODORE[x / 20]);
        for target in [Target::Hires, Target::Multicolor] {
            let s = Settings { target, fit: Fit::Stretch, background: Some(0), ..Settings::default() };
            let (mode, background, dots) = bitmap(convert(&Photo { width: 320, height: 160, rgb: &rgb }, &s, &COLODORE, None, &|| false));
            assert!(bitmap::clashes(mode, background, &dots).is_empty());
            let w = mode.width();
            for band in 0..16 {
                let x = band * w / 16 + w / 32;
                assert_eq!(dots[100 * w + x], band as u8, "{target:?}, band {band}");
            }
        }
    }

    #[test]
    fn every_dither_follows_the_rules() {
        // A gradient from black to white and across all colours: needs mixing.
        let rgb = photo(200, 120, |x, y| [(x * 255 / 199) as u8, (y * 255 / 119) as u8, ((x + y) * 255 / 318) as u8]);
        let p = Photo { width: 200, height: 120, rgb: &rgb };
        for dither in [Dither::None, Dither::Bayer2, Dither::Bayer4, Dither::Bayer8, Dither::Checker, Dither::FloydSteinberg, Dither::Atkinson] {
            for (target, fit) in [(Target::Multicolor, Fit::Fill), (Target::Hires, Fit::Whole)] {
                let s = Settings { target, fit, dither, ..Settings::default() };
                let (mode, background, dots) = bitmap(convert(&p, &s, &PEPTO, None, &|| false));
                assert_eq!(dots.len(), mode.size());
                assert!(bitmap::clashes(mode, background, &dots).is_empty(), "{dither:?} {target:?}");
            }
        }
        for dither in [Dither::Bayer2, Dither::Checker, Dither::FloydSteinberg, Dither::Atkinson] {
            for target in [Target::Fli, Target::Afli] {
                let s = Settings { target, dither, ..Settings::default() };
                let start = std::time::Instant::now();
                let (kind, backgrounds, dots) = lines(convert(&p, &s, &PEPTO, None, &|| false));
                assert!(fli::clashes(kind, &backgrounds, &dots).is_empty(), "{dither:?} {target:?}");
                assert!(start.elapsed().as_millis() < 3000, "{dither:?} {target:?}: {:?}", start.elapsed());
            }
        }
        // Stopped: nothing.
        assert_eq!(convert(&p, &Settings::default(), &PEPTO, None, &|| true), None);
        assert_eq!(convert(&p, &Settings { target: Target::Fli, ..Settings::default() }, &PEPTO, None, &|| true), None);
    }

    fn lines(c: Option<Converted>) -> (Kind, Vec<u8>, Vec<u8>) {
        match c {
            Some(Converted::Fli { kind, backgrounds, dots }) => (kind, backgrounds, dots),
            x => panic!("{x:?}"),
        }
    }

    #[test]
    fn colours_for_every_line() {
        // Bands of the palette across, and each line a little different: FLI keeps them all.
        let rgb = photo(320, 200, |x, y| COLODORE[(x / 20 + y / 50) % 16]);
        for (target, kind) in [(Target::Fli, Kind::Fli), (Target::Afli, Kind::Afli)] {
            for dither in [Dither::None, Dither::Bayer4, Dither::FloydSteinberg, Dither::Atkinson] {
                let s = Settings { target, fit: Fit::Stretch, dither, ..Settings::default() };
                let start = std::time::Instant::now();
                let (k, backgrounds, dots) = lines(convert(&Photo { width: 320, height: 200, rgb: &rgb }, &s, &COLODORE, None, &|| false));
                let took = start.elapsed();
                assert_eq!((k, dots.len(), backgrounds.len()), (kind, kind.size(), HEIGHT));
                assert!(fli::clashes(kind, &backgrounds, &dots).is_empty(), "{target:?} {dither:?}");
                // Far from the bug and the bands' edges, every colour as it was.
                let w = kind.width();
                for (x, y) in [(w / 2 + w / 32, 25), (w - w / 32, 120), (w / 4 + w / 32, 180)] {
                    let want = (x * 320 / w / 20 + y / 50) % 16;
                    assert_eq!(dots[y * w + x], want as u8, "{target:?} {dither:?} at {x}, {y}");
                }
                assert!(took.as_millis() < 3000, "{target:?} {dither:?} took {took:?}");
            }
        }
        // A background that was chosen is in every line.
        let s = Settings { target: Target::Fli, background: Some(6), ..Settings::default() };
        let (_, backgrounds, _) = lines(convert(&Photo { width: 320, height: 200, rgb: &rgb }, &s, &COLODORE, None, &|| false));
        assert!(backgrounds.iter().all(|b| *b == 6));
    }

    #[test]
    fn whole_photos_have_black_around_them() {
        // A tall photo, all white: the sides stay black.
        let rgb = photo(10, 40, |_, _| [255; 3]);
        let s = Settings { target: Target::Hires, fit: Fit::Whole, ..Settings::default() };
        let (_, _, dots) = bitmap(convert(&Photo { width: 10, height: 40, rgb: &rgb }, &s, &COLODORE, None, &|| false));
        assert_eq!((dots[100 * 320], dots[100 * 320 + 160]), (0, 1));
    }

    #[test]
    fn bayer_patterns() {
        let all: Vec<f32> = (0..16).map(|i| pattern(Dither::Bayer4, i % 4, i / 4)).collect();
        let mut sorted = all.clone();
        sorted.sort_by(f32::total_cmp);
        assert_eq!(sorted, (0..16).map(|i| (i as f32 + 0.5) / 16.0).collect::<Vec<_>>());
        assert_eq!(pattern(Dither::Bayer2, 1, 0), 2.5 / 4.0);
    }

    #[test]
    fn characters_that_fit() {
        // A set with an empty character (32) and a full one (160 is 32 the other way round).
        let set = [0_u8; 2048];
        // Left half white, right half blue: full characters in white, the background blue.
        let rgb = photo(320, 200, |x, _| if x < 160 { COLODORE[1] } else { COLODORE[6] });
        let s = Settings { target: Target::Petscii, fit: Fit::Stretch, dither: Dither::None, ..Settings::default() };
        let Some(Converted::Petscii { background, codes, colors }) =
            convert(&Photo { width: 320, height: 200, rgb: &rgb }, &s, &COLODORE, Some(&set), &|| false)
        else {
            panic!()
        };
        assert!(background == 1 || background == 6);
        // White on the left: a full character in white, or an empty one on a white background.
        let white = |cell: usize| if codes[cell] >= 128 { colors[cell] } else { background };
        assert_eq!((white(0), white(39)), (1, 6));
    }
}
