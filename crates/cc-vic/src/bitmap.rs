//! Pictures of dots. Hires: 320 x 200 dots, two colours in each field of 8 x 8. Multicolour:
//! 160 x 200 dots that are twice as wide, three colours in each field of 4 x 8 and a background that
//! all fields share.
//!
//! A picture is a colour for each dot, as a person sees it. What the chip needs, bits and colours
//! for each field, is made from that ([`encode`]), and a field with too many colours can't be.

use serde::{Deserialize, Serialize};

use crate::{Palette, oklab};

pub const HEIGHT: usize = 200;
/// Fields of 8 x 8 small dots: 40 across, 25 down.
pub const COLUMNS: usize = 40;
pub const ROWS: usize = 25;
pub const CELLS: usize = COLUMNS * ROWS;
/// The bitmap's bytes, and those of the screen and the colour RAM.
pub const DOTS_BYTES: usize = 8000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Mode {
    Hires,
    Multicolor,
}

impl Mode {
    /// Dots in a row.
    pub const fn width(self) -> usize {
        match self {
            Mode::Hires => 320,
            Mode::Multicolor => 160,
        }
    }

    /// Dots in a row of a field.
    pub const fn cell_width(self) -> usize {
        self.width() / COLUMNS
    }

    /// How many colours a field can have of its own. In multicolour the background comes on top.
    pub const fn own(self) -> usize {
        match self {
            Mode::Hires => 2,
            Mode::Multicolor => 3,
        }
    }

    /// The field of a dot.
    pub const fn cell(self, x: usize, y: usize) -> usize {
        y / 8 * COLUMNS + x / self.cell_width()
    }

    /// The dots of a field, as places in the picture.
    pub fn dots(self, cell: usize) -> impl Iterator<Item = usize> {
        let (w, cw) = (self.width(), self.cell_width());
        let (x, y) = (cell % COLUMNS * cw, cell / COLUMNS * 8);
        (0..8).flat_map(move |r| (0..cw).map(move |c| (y + r) * w + x + c))
    }

    /// The number of dots of a picture.
    pub const fn size(self) -> usize {
        self.width() * HEIGHT
    }
}

/// How often each colour is in a field.
fn count(mode: Mode, dots: &[u8], cell: usize) -> [u16; 16] {
    let mut n = [0; 16];
    mode.dots(cell).for_each(|i| n[(dots[i] & 15) as usize] += 1);
    n
}

/// The colours of a field that aren't the background, the most used first.
fn own_colors(mode: Mode, background: u8, n: &[u16; 16]) -> Vec<u8> {
    let mut c: Vec<u8> = (0..16).filter(|c| n[*c as usize] > 0 && (mode == Mode::Hires || *c != background)).collect();
    c.sort_by_key(|c| (std::cmp::Reverse(n[*c as usize]), *c));
    c
}

/// Fields with more colours than the C64 can show there.
pub fn clashes(mode: Mode, background: u8, dots: &[u8]) -> Vec<usize> {
    (0..CELLS).filter(|c| own_colors(mode, background, &count(mode, dots, *c)).len() > mode.own()).collect()
}

/// The fields in which dots differ.
pub fn changed(mode: Mode, old: &[u8], new: &[u8]) -> Vec<usize> {
    let mut cells: Vec<usize> =
        old.iter().zip(new).enumerate().filter(|(_, (a, b))| a != b).map(|(i, _)| mode.cell(i % mode.width(), i / mode.width())).collect();
    cells.dedup();
    cells.sort_unstable();
    cells.dedup();
    cells
}

/// After drawing with `ink`: a field with too many colours keeps `ink` and those that are used most;
/// the dots of the others get `ink` too. So shapes stay, and the person sees what the C64 does.
pub fn keep(mode: Mode, background: u8, dots: &mut [u8], cells: &[usize], ink: u8) {
    for &cell in cells {
        let own = own_colors(mode, background, &count(mode, dots, cell));
        if own.len() <= mode.own() {
            continue;
        }
        let mut kept: Vec<u8> = own.iter().copied().filter(|c| *c == ink).collect();
        kept.extend(own.iter().copied().filter(|c| *c != ink).take(mode.own() - kept.len()));
        let to = if kept.contains(&ink) { ink } else { kept[0] };
        for i in mode.dots(cell) {
            if !kept.contains(&dots[i]) && (mode == Mode::Hires || dots[i] != background) {
                dots[i] = to;
            }
        }
    }
}

/// Fields with too many colours get those that look most like them; each dot takes the nearest.
pub fn fix(mode: Mode, background: u8, dots: &mut [u8], cells: &[usize], palette: &Palette) {
    let lab = palette.map(oklab);
    let far = |a: u8, b: u8| distance(lab[a as usize & 15], lab[b as usize & 15]);
    for &cell in cells {
        let n = count(mode, dots, cell);
        let own = own_colors(mode, background, &n);
        if own.len() <= mode.own() {
            continue;
        }
        let shared: Vec<u8> = if mode == Mode::Multicolor { vec![background] } else { vec![] };
        let error =
            |set: &[u8]| -> f32 { own.iter().map(|c| n[*c as usize] as f32 * set.iter().chain(&shared).map(|s| far(*c, *s)).fold(f32::MAX, f32::min)).sum() };
        let best = subsets(own.len(), mode.own())
            .map(|s| s.iter().map(|i| own[*i]).collect::<Vec<_>>())
            .min_by(|a, b| error(a).total_cmp(&error(b)))
            .unwrap_or_default();
        for i in mode.dots(cell) {
            let d = dots[i];
            if !best.contains(&d) && !shared.contains(&d) {
                dots[i] = best.iter().chain(&shared).copied().min_by(|a, b| far(d, *a).total_cmp(&far(d, *b))).unwrap_or(d);
            }
        }
    }
}

pub(crate) fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    a.iter().zip(b).map(|(x, y)| (x - y).powi(2)).sum()
}

/// All ways to take `k` of `n`, as sorted places.
pub(crate) fn subsets(n: usize, k: usize) -> impl Iterator<Item = Vec<usize>> {
    let k = k.min(n);
    let mut next = Some((0..k).collect::<Vec<_>>());
    std::iter::from_fn(move || {
        let now = next.take()?;
        let mut s = now.clone();
        // The last place that can still move on.
        if let Some(i) = (0..k).rev().find(|i| s[*i] < n - k + i) {
            s[i] += 1;
            for j in i + 1..k {
                s[j] = s[j - 1] + 1;
            }
            next = Some(s);
        }
        Some(now)
    })
}

/// What the chip reads: 8 bytes for each field, row by row; the screen's byte for it; the colour RAM's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bytes {
    pub bitmap: Vec<u8>,
    pub screen: Vec<u8>,
    pub colors: Vec<u8>,
}

/// The bytes of a picture. Err: the fields with too many colours.
///
/// The colours of a field go to its bits by their numbers, the lowest first: in hires to the 0 bits
/// (lower half of the screen's byte) and the 1 bits (upper half); in multicolour to the bits 01 (upper
/// half), 10 (lower half) and 11 (colour RAM).
pub fn encode(mode: Mode, background: u8, dots: &[u8]) -> Result<Bytes, Vec<usize>> {
    let bad = clashes(mode, background, dots);
    if !bad.is_empty() {
        return Err(bad);
    }
    let mut b = Bytes { bitmap: vec![0; DOTS_BYTES], screen: vec![0; CELLS], colors: vec![0; CELLS] };
    for cell in 0..CELLS {
        let mut own = own_colors(mode, background, &count(mode, dots, cell));
        own.sort_unstable();
        let bits = |d: u8| -> u8 {
            match mode {
                Mode::Hires => (own.len() == 2 && d == own[1]) as u8,
                Mode::Multicolor if d == background => 0,
                Mode::Multicolor => own.iter().position(|c| *c == d).map_or(0, |p| p as u8 + 1),
            }
        };
        let per = 8 / mode.cell_width();
        for (n, i) in mode.dots(cell).enumerate() {
            let (row, column) = (n / mode.cell_width(), n % mode.cell_width());
            b.bitmap[cell * 8 + row] |= bits(dots[i] & 15) << (8 - per * (column + 1));
        }
        let at = |k: usize| own.get(k).copied().unwrap_or(0);
        (b.screen[cell], b.colors[cell]) = match mode {
            Mode::Hires if own.len() == 2 => (own[1] << 4 | own[0], 0),
            Mode::Hires => (at(0) << 4 | at(0), 0),
            Mode::Multicolor => (at(0) << 4 | at(1), at(2)),
        };
    }
    Ok(b)
}

/// The colour of each dot, from the chip's bytes. Only the lower half of colour RAM counts.
pub fn decode(mode: Mode, background: u8, b: &Bytes) -> Vec<u8> {
    let mut dots = vec![0; mode.size()];
    let per = 8 / mode.cell_width();
    for cell in 0..CELLS {
        let (s, c) = (b.screen[cell], b.colors.get(cell).copied().unwrap_or(0) & 15);
        for (n, i) in mode.dots(cell).enumerate() {
            let (row, column) = (n / mode.cell_width(), n % mode.cell_width());
            let bits = b.bitmap[cell * 8 + row] >> (8 - per * (column + 1)) & ((1 << per) - 1);
            dots[i] = match (mode, bits) {
                (Mode::Hires, 0) => s & 15,
                (Mode::Hires, _) => s >> 4,
                (Mode::Multicolor, 0) => background & 15,
                (Mode::Multicolor, 1) => s >> 4,
                (Mode::Multicolor, 2) => s & 15,
                (Mode::Multicolor, _) => c,
            };
        }
    }
    dots
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::COLODORE;

    fn sample(mode: Mode) -> Vec<u8> {
        // Two or three colours in each field, different everywhere.
        (0..mode.size())
            .map(|i| {
                let (x, y) = (i % mode.width(), i / mode.width());
                let c = mode.cell(x, y) as u8;
                [c % 16, (c / 3 + 5) % 16, (c / 7 + 9) % 16][(x * 7 + y * 3) % mode.own()]
            })
            .collect()
    }

    #[test]
    fn fields() {
        assert_eq!((Mode::Hires.cell(319, 199), Mode::Multicolor.cell(4, 8)), (999, 41));
        assert_eq!(Mode::Multicolor.dots(41).take(5).collect::<Vec<_>>(), [1284, 1285, 1286, 1287, 1444]);
        assert_eq!(subsets(4, 2).collect::<Vec<_>>(), [[0, 1], [0, 2], [0, 3], [1, 2], [1, 3], [2, 3]]);
        assert_eq!(subsets(2, 3).count(), 1);
    }

    #[test]
    fn bytes_and_back() {
        for mode in [Mode::Hires, Mode::Multicolor] {
            let dots = sample(mode);
            let b = encode(mode, 0, &dots).unwrap();
            assert_eq!(decode(mode, 0, &b), dots, "{mode:?}");
        }
        // One colour, and in multicolour only the background.
        let b = encode(Mode::Hires, 0, &[7; 64000]).unwrap();
        assert_eq!((b.bitmap[0], b.screen[0]), (0, 0x77));
        let b = encode(Mode::Multicolor, 6, &[6; 32000]).unwrap();
        assert_eq!((b.bitmap[0], b.screen[0], b.colors[0]), (0, 0, 0));
        // Multicolour: 01 is the upper half, 10 the lower one, 11 the colour RAM.
        let mut dots = vec![0; 32000];
        dots[..4].copy_from_slice(&[0, 2, 5, 9]);
        let b = encode(Mode::Multicolor, 0, &dots).unwrap();
        assert_eq!((b.bitmap[0], b.screen[0], b.colors[0]), (0b00_01_10_11, 0x25, 9));
    }

    #[test]
    fn too_many_colors() {
        let mut dots = vec![0; 64000];
        dots[..3].copy_from_slice(&[1, 2, 0]);
        assert_eq!(clashes(Mode::Hires, 0, &dots), [0]);
        assert_eq!(encode(Mode::Hires, 0, &dots).unwrap_err(), [0]);
        // In multicolour the background is free.
        let mut dots = vec![0; 32000];
        dots[..4].copy_from_slice(&[1, 2, 3, 0]);
        assert!(clashes(Mode::Multicolor, 0, &dots).is_empty());
        dots[160] = 4;
        assert_eq!(clashes(Mode::Multicolor, 0, &dots), [0]);
    }

    #[test]
    fn drawing_keeps_shapes() {
        // White on black, and one red dot: the least used colour, white, becomes red.
        let mut dots = vec![0; 64000];
        dots[..3].copy_from_slice(&[1, 1, 2]);
        keep(Mode::Hires, 0, &mut dots, &[0], 2);
        assert_eq!(dots[..4], [2, 2, 2, 0]);
        assert!(clashes(Mode::Hires, 0, &dots).is_empty());
        // Multicolour: the background stays.
        let mut dots = vec![0; 32000];
        dots[..4].copy_from_slice(&[1, 1, 2, 3]);
        dots[160] = 4;
        keep(Mode::Multicolor, 0, &mut dots, &[0], 4);
        assert_eq!((&dots[..4], dots[160]), (&[1, 1, 2, 4][..], 4));
    }

    #[test]
    fn fixing_takes_the_nearest() {
        // Black, white and light gray: light gray becomes white, the nearer one.
        let mut dots = vec![0; 64000];
        dots[..4].copy_from_slice(&[1, 1, 15, 0]);
        fix(Mode::Hires, 0, &mut dots, &[0], &COLODORE);
        assert_eq!(dots[..4], [1, 1, 1, 0]);
        let mut dots = vec![0; 32000];
        dots[..5].copy_from_slice(&[2, 2, 10, 1, 15]);
        fix(Mode::Multicolor, 0, &mut dots, &[0], &COLODORE);
        assert!(clashes(Mode::Multicolor, 0, &dots).is_empty());
        assert_eq!(dots[..2], [2, 2]);
        assert_eq!(
            changed(Mode::Hires, &[0; 64000], &{
                let mut d = vec![0; 64000];
                d[8] = 1;
                d[9] = 1;
                d
            }),
            [1]
        );
    }
}
