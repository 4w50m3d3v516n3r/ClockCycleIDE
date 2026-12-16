//! FLI and AFLI: colours for every line instead of every eighth, as the SDK's `c64::fx::Fli` shows them
//! (its `docs/effects/fli.md`).
//!
//! - FLI is multicolour, 160 x 200 dots. Each piece of 4 x 1 dots has two colours of its line, the field of
//!   4 x 8 dots one more (the colour RAM), and each line has a background of its own.
//! - AFLI is hires, 320 x 200 dots. Each piece of 8 x 1 dots has two colours.
//!
//! What the C64 can't do, the editor can't either:
//!
//! - **The FLI bug.** From line 1 on, the 24 dots at the left show light grey and other colours that the
//!   picture can't choose. Only FLI's background is right there; AFLI shows light grey. Those dots are that
//!   colour here, and drawing doesn't change them.
//! - **The last three lines** (197 to 199) keep the colours of line 196: the VIC reads no new ones there.
//!   Their dots are their own, their two colours are those of 196.

use serde::{Deserialize, Serialize};

use crate::bitmap::{CELLS, COLUMNS, DOTS_BYTES, HEIGHT, distance, subsets};
use crate::{Palette, oklab};

/// What AFLI shows in the bug.
pub const GREY: u8 = 15;
/// Columns of 8 small dots at the left that show the bug.
pub const BUG_COLUMNS: usize = 3;
/// The last line with colours of its own.
pub const LAST_OWN: usize = 196;
/// The places in a file of FLI Graph 2.2 (`.bml`, at $3B00) and of AFLI-editor 2.0 (`.afl`, at $4000), with
/// the two bytes of the address.
pub const FLI_FILE: usize = 17474;
pub const AFLI_FILE: usize = 16386;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Kind {
    Fli,
    Afli,
}

impl Kind {
    /// Dots in a row.
    pub const fn width(self) -> usize {
        match self {
            Kind::Fli => 160,
            Kind::Afli => 320,
        }
    }

    /// Dots in a piece: the dots of a line that share their colours.
    pub const fn piece(self) -> usize {
        self.width() / COLUMNS
    }

    pub const fn size(self) -> usize {
        self.width() * HEIGHT
    }

    /// Is this dot in the FLI bug?
    pub const fn in_bug(self, x: usize, y: usize) -> bool {
        y >= 1 && x < BUG_COLUMNS * self.piece()
    }

    /// What the C64 shows in the bug of line `y`.
    pub fn bug_color(self, backgrounds: &[u8], y: usize) -> u8 {
        match self {
            Kind::Fli => backgrounds.get(y).copied().unwrap_or(0) & 15,
            Kind::Afli => GREY,
        }
    }

    /// The field of 8 lines (40 x 25) of a dot.
    pub const fn cell(self, x: usize, y: usize) -> usize {
        y / 8 * COLUMNS + x / self.piece()
    }

    /// The piece (40 x 200) of a dot.
    pub const fn piece_of(self, x: usize, y: usize) -> usize {
        y * COLUMNS + x / self.piece()
    }

    /// Colours of its own besides those of the line: FLI's colour RAM.
    const fn shared(self) -> bool {
        matches!(self, Kind::Fli)
    }

    /// The background of a line counts as no colour of the piece.
    fn free(self, backgrounds: &[u8], y: usize, c: u8) -> bool {
        self == Kind::Fli && backgrounds.get(y).copied().unwrap_or(0) & 15 == c
    }
}

/// The lines whose two colours are the same: each line alone, but 196 to 199 together.
const fn pair_line(y: usize) -> usize {
    if y > LAST_OWN { LAST_OWN } else { y }
}

/// How many pictures `dots` holds, one after the other: FLI one, IFLI two. Their fields share the colour RAM.
pub fn frames(kind: Kind, dots: &[u8]) -> usize {
    (dots.len() / kind.size()).max(1)
}

/// The pieces of one picture (40 x 200): those of the second come after them.
pub const PIECES: usize = COLUMNS * HEIGHT;

/// A line of a field: its picture, and y.
type Line = (usize, usize);

/// The dots of a field that count, by line: their places, and how often each colour is there besides the
/// background and the bug. Lines with the same two colours are one group. With two pictures (IFLI) the field
/// has the lines of both: they share its colour RAM.
struct Field {
    /// For each group: its lines.
    groups: Vec<Vec<Line>>,
    /// For each line of the field, picture by picture from its top: how often each colour.
    counts: Vec<[u16; 16]>,
    top: usize,
}

impl Field {
    fn new(kind: Kind, backgrounds: &[u8], dots: &[u8], cell: usize) -> Field {
        let (x0, top) = (cell % COLUMNS * kind.piece(), cell / COLUMNS * 8);
        let frames = frames(kind, dots);
        let mut counts = vec![[0; 16]; 8 * frames];
        let mut groups: Vec<Vec<Line>> = vec![];
        for f in 0..frames {
            for r in 0..8 {
                let y = top + r;
                for x in x0..x0 + kind.piece() {
                    let c = dots[f * kind.size() + y * kind.width() + x] & 15;
                    if !kind.in_bug(x, y) && !kind.free(backgrounds, y, c) {
                        counts[f * 8 + r][c as usize] += 1;
                    }
                }
                match groups.last_mut() {
                    Some(g) if g[0].0 == f && pair_line(g[0].1) == pair_line(y) => g.push((f, y)),
                    _ => groups.push(vec![(f, y)]),
                }
            }
        }
        Field { groups, counts, top }
    }

    fn index(&self, (f, y): Line) -> usize {
        f * 8 + y - self.top
    }

    /// How often each colour is in a group.
    fn count(&self, group: &[Line]) -> [u16; 16] {
        let mut n = [0; 16];
        for l in group {
            (0..16).for_each(|c| n[c] += self.counts[self.index(*l)][c]);
        }
        n
    }

    /// The colours of a group, the most used first, without `shared`.
    fn own(&self, group: &[Line], shared: Option<u8>) -> Vec<u8> {
        let n = self.count(group);
        let mut c: Vec<u8> = (0..16).filter(|c| n[*c as usize] > 0 && Some(*c) != shared).collect();
        c.sort_by_key(|c| (std::cmp::Reverse(n[*c as usize]), *c));
        c
    }

    /// All colours of the field.
    fn colors(&self) -> Vec<u8> {
        let all: Vec<Line> = self.groups.iter().flatten().copied().collect();
        self.own(&all, None)
    }

    /// The groups that have too many colours with `shared` in the colour RAM.
    fn bad(&self, shared: Option<u8>) -> Vec<usize> {
        (0..self.groups.len()).filter(|g| self.own(&self.groups[*g], shared).len() > 2).collect()
    }

    /// The colour RAM's colour with the fewest bad groups (FLI); none for AFLI.
    fn best_shared(&self, kind: Kind) -> Option<u8> {
        if !kind.shared() {
            return None;
        }
        let colors = self.colors();
        colors.iter().copied().min_by_key(|c| (self.bad(Some(*c)).len(), colors.iter().position(|x| x == c))).or(Some(0))
    }
}

/// The pieces (40 x 200 for each picture) that the C64 can't show so: too many colours, or a colour in the bug.
pub fn clashes(kind: Kind, backgrounds: &[u8], dots: &[u8]) -> Vec<usize> {
    let mut bad = vec![];
    for cell in 0..CELLS {
        let f = Field::new(kind, backgrounds, dots, cell);
        for g in f.bad(f.best_shared(kind)) {
            bad.extend(f.groups[g].iter().map(|(fr, y)| fr * PIECES + y * COLUMNS + cell % COLUMNS));
        }
    }
    for fr in 0..frames(kind, dots) {
        for y in 1..HEIGHT {
            for column in 0..BUG_COLUMNS {
                let x0 = column * kind.piece();
                let bug = kind.bug_color(backgrounds, y);
                if (x0..x0 + kind.piece()).any(|x| dots[fr * kind.size() + y * kind.width() + x] & 15 != bug) {
                    bad.push(fr * PIECES + y * COLUMNS + column);
                }
            }
        }
    }
    bad.sort_unstable();
    bad.dedup();
    bad
}

/// The fields (40 x 25) in which dots differ, in any picture.
pub fn changed(kind: Kind, old: &[u8], new: &[u8]) -> Vec<usize> {
    let w = kind.width();
    let mut cells: Vec<usize> = old.iter().zip(new).enumerate().filter(|(_, (a, b))| a != b).map(|(i, _)| kind.cell(i % w, i / w % HEIGHT)).collect();
    cells.sort_unstable();
    cells.dedup();
    cells
}

/// The dots of the bug get what the C64 shows there.
pub fn mend_bug(kind: Kind, backgrounds: &[u8], dots: &mut [u8]) {
    let frames = frames(kind, dots);
    for picture in dots.chunks_mut(kind.size()).take(frames) {
        for y in 1..HEIGHT {
            let bug = kind.bug_color(backgrounds, y);
            picture[y * kind.width()..y * kind.width() + BUG_COLUMNS * kind.piece()].fill(bug);
        }
    }
}

/// After drawing with `ink`: in a field with too many colours `ink` stays, and the colours used most;
/// the dots of the others get `ink` too, as in [`crate::bitmap::keep`].
pub fn keep(kind: Kind, backgrounds: &[u8], dots: &mut [u8], cells: &[usize], ink: u8) {
    mend_bug(kind, backgrounds, dots);
    for &cell in cells {
        let f = Field::new(kind, backgrounds, dots, cell);
        let shared = f.best_shared(kind);
        if f.bad(shared).is_empty() {
            continue;
        }
        // With ink in the colour RAM if it is in more than one bad group; else the best one.
        let shared = match kind.shared() {
            true if f.bad(shared).iter().filter(|g| f.count(&f.groups[**g])[ink as usize] > 0).count() > 1 => Some(ink),
            _ => shared,
        };
        for g in f.bad(shared) {
            let lines = &f.groups[g];
            let own = f.own(lines, shared);
            let mut kept: Vec<u8> = own.iter().copied().filter(|c| *c == ink).collect();
            kept.extend(own.iter().copied().filter(|c| *c != ink).take(2 - kept.len()));
            let to = if kept.contains(&ink) || shared == Some(ink) { ink } else { kept[0] };
            change(kind, backgrounds, dots, cell, lines, |c| kept.contains(&c) || shared == Some(c), |_| to);
        }
    }
}

/// The dots of a field in `lines` that `stays` doesn't keep become `to` of their colour. Bug and background
/// stay.
fn change(kind: Kind, backgrounds: &[u8], dots: &mut [u8], cell: usize, lines: &[Line], stays: impl Fn(u8) -> bool, to: impl Fn(u8) -> u8) {
    let x0 = cell % COLUMNS * kind.piece();
    for &(fr, y) in lines {
        for x in x0..x0 + kind.piece() {
            let d = &mut dots[fr * kind.size() + y * kind.width() + x];
            if !kind.in_bug(x, y) && !kind.free(backgrounds, y, *d & 15) && !stays(*d & 15) {
                *d = to(*d & 15);
            }
        }
    }
}

/// Fields with too many colours get those that look most like them; each dot takes the nearest. The bug
/// gets its colour.
pub fn fix(kind: Kind, backgrounds: &[u8], dots: &mut [u8], cells: &[usize], palette: &Palette) {
    mend_bug(kind, backgrounds, dots);
    let lab = palette.map(oklab);
    let far = |a: u8, b: u8| distance(lab[a as usize & 15], lab[b as usize & 15]);
    for &cell in cells {
        let f = Field::new(kind, backgrounds, dots, cell);
        if f.bad(f.best_shared(kind)).is_empty() {
            continue;
        }
        // For each choice of the colour RAM, the best two colours of each group, and what that costs.
        let choices: Vec<Option<u8>> = if kind.shared() { f.colors().into_iter().map(Some).collect() } else { vec![None] };
        let best_pairs = |shared: Option<u8>| -> (f32, Vec<Vec<u8>>) {
            let mut all = (0.0, vec![]);
            for lines in &f.groups {
                let own = f.own(lines, shared);
                let error = |pair: &[u8]| -> f32 {
                    lines
                        .iter()
                        .map(|l| {
                            let n = f.counts[f.index(*l)];
                            let bg = (kind == Kind::Fli).then(|| backgrounds[l.1] & 15);
                            (0..16u8)
                                .filter(|c| n[*c as usize] > 0)
                                .map(|c| n[c as usize] as f32 * pair.iter().chain(&shared).chain(&bg).map(|s| far(c, *s)).fold(f32::MAX, f32::min))
                                .sum::<f32>()
                        })
                        .sum()
                };
                let (e, pair) = subsets(own.len(), 2)
                    .map(|s| s.iter().map(|i| own[*i]).collect::<Vec<u8>>())
                    .map(|p| (error(&p), p))
                    .min_by(|a, b| a.0.total_cmp(&b.0))
                    .unwrap_or((0.0, vec![]));
                all.0 += e;
                all.1.push(pair);
            }
            all
        };
        let (shared, pairs) =
            choices.into_iter().map(|s| (s, best_pairs(s))).min_by(|a, b| a.1.0.total_cmp(&b.1.0)).map(|(s, (_, p))| (s, p)).unwrap_or((None, vec![]));
        for (lines, pair) in f.groups.iter().zip(&pairs) {
            let x0 = cell % COLUMNS * kind.piece();
            for &(fr, y) in lines {
                let bg = (kind == Kind::Fli).then(|| backgrounds[y] & 15);
                for x in x0..x0 + kind.piece() {
                    let d = &mut dots[fr * kind.size() + y * kind.width() + x];
                    let c = *d & 15;
                    if kind.in_bug(x, y) || Some(c) == bg || Some(c) == shared || pair.contains(&c) {
                        continue;
                    }
                    *d = pair.iter().chain(&shared).chain(&bg).copied().min_by(|a, b| far(c, *a).total_cmp(&far(c, *b))).unwrap_or(c);
                }
            }
        }
    }
}

/// What the chip reads: the bitmap, a screen for each of the 8 lines of a row, and for FLI the colour RAM
/// and the backgrounds. IFLI: the second picture's bitmap after the first's, and its 8 screens after the
/// first's; the colour RAM and the backgrounds are the same for both.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bytes {
    pub bitmap: Vec<u8>,
    /// Screen `n` has the colours of the lines `y` with `y % 8 == n`.
    pub screens: Vec<Vec<u8>>,
    /// FLI: the colour RAM and the 200 backgrounds. AFLI: zeros.
    pub colors: Vec<u8>,
    pub backgrounds: Vec<u8>,
}

/// The bytes of a picture. Err: the pieces that the C64 can't show so ([`clashes`]).
///
/// The two colours of a piece go to its bits by their numbers, the lowest first: in AFLI to the 0 bits (the
/// lower half of the screen's byte) and the 1 bits (upper half); in FLI to the bits 01 (upper half) and 10
/// (lower half), the colour RAM's to 11. The bug's bits are 0.
pub fn encode(kind: Kind, backgrounds: &[u8], dots: &[u8]) -> Result<Bytes, Vec<usize>> {
    let bad = clashes(kind, backgrounds, dots);
    if !bad.is_empty() {
        return Err(bad);
    }
    let frames = frames(kind, dots);
    let mut b = Bytes {
        bitmap: vec![0; DOTS_BYTES * frames],
        screens: vec![vec![0; CELLS]; 8 * frames],
        colors: vec![0; CELLS],
        backgrounds: if kind == Kind::Fli { (0..HEIGHT).map(|y| backgrounds[y] & 15).collect() } else { vec![0; HEIGHT] },
    };
    for cell in 0..CELLS {
        let f = Field::new(kind, backgrounds, dots, cell);
        // The colour RAM's colour: one that a group needs as its third; else none.
        let shared =
            if kind.shared() { f.colors().into_iter().find(|c| f.bad(Some(*c)).is_empty() && f.groups.iter().any(|g| f.own(g, None).len() > 2)) } else { None };
        b.colors[cell] = shared.unwrap_or(0);
        let (x0, top) = (cell % COLUMNS * kind.piece(), cell / COLUMNS * 8);
        for lines in &f.groups {
            let mut pair = f.own(lines, shared);
            pair.sort_unstable();
            let screen = match (kind, pair.as_slice()) {
                (_, []) => 0,
                (Kind::Afli, [one]) => one << 4 | one,
                (Kind::Afli, [low, high, ..]) => high << 4 | low,
                (Kind::Fli, [one]) => one << 4,
                (Kind::Fli, [a, b2, ..]) => a << 4 | b2,
            };
            for &(fr, y) in lines {
                b.screens[fr * 8 + y % 8][cell] = screen;
                let row = y - top;
                for x in x0..x0 + kind.piece() {
                    let c = dots[fr * kind.size() + y * kind.width() + x] & 15;
                    let bits: u8 = match kind {
                        _ if kind.in_bug(x, y) => 0,
                        Kind::Afli => (pair.len() == 2 && c == pair[1]) as u8,
                        Kind::Fli if kind.free(backgrounds, y, c) => 0,
                        Kind::Fli if Some(c) == shared => 3,
                        Kind::Fli => pair.iter().position(|p| *p == c).map_or(0, |p| p as u8 + 1),
                    };
                    let per = 8 / kind.piece();
                    b.bitmap[fr * DOTS_BYTES + cell * 8 + row] |= bits << (8 - per * (x - x0 + 1));
                }
            }
        }
        // Lines 197 to 199 read nothing: their screens get the colours of 196, as a person would expect.
        if top + 8 > LAST_OWN {
            for fr in 0..frames {
                for y in LAST_OWN + 1..top + 8 {
                    b.screens[fr * 8 + y % 8][cell] = b.screens[fr * 8 + LAST_OWN % 8][cell];
                }
            }
        }
    }
    Ok(b)
}

/// The colour of each dot as the C64 shows it, from the chip's bytes; IFLI: both pictures, one after the other.
pub fn decode(kind: Kind, b: &Bytes) -> Vec<u8> {
    let w = kind.width();
    let per = 8 / kind.piece();
    let frames = (b.screens.len() / 8).max(1);
    let mut dots = vec![0; kind.size() * frames];
    for fr in 0..frames {
        for y in 0..HEIGHT {
            for x in 0..w {
                let cell = kind.cell(x, y);
                let at = fr * kind.size() + y * w + x;
                if kind.in_bug(x, y) {
                    dots[at] = kind.bug_color(&b.backgrounds, y);
                    continue;
                }
                let s = b.screens[fr * 8 + pair_line(y) % 8][cell];
                let column = x % kind.piece();
                let bits = b.bitmap[fr * DOTS_BYTES + cell * 8 + y % 8] >> (8 - per * (column + 1)) & ((1 << per) - 1);
                dots[at] = match (kind, bits) {
                    (Kind::Afli, 0) => s & 15,
                    (Kind::Afli, _) => s >> 4,
                    (Kind::Fli, 0) => b.backgrounds[y] & 15,
                    (Kind::Fli, 1) => s >> 4,
                    (Kind::Fli, 2) => s & 15,
                    (Kind::Fli, _) => b.colors[cell] & 15,
                };
            }
        }
    }
    dots
}

/// 1000 bytes, then 24 that nobody reads, as in a KB of the C64.
fn kilobyte(data: &[u8]) -> Vec<u8> {
    let mut k = data.to_vec();
    k.resize(1024, 0);
    k
}

/// A file as FLI Graph 2.2 (`.bml`) or AFLI-editor 2.0 (`.afl`) write it, and as the SDK's `fx::Fli` takes it.
///
/// FLI Graph: at $3B00 the 200 backgrounds, $3C00 the colour RAM, $4000 the 8 screens, $6000 the bitmap.
/// AFLI-editor: at $4000 the 8 screens, $6000 the bitmap.
pub fn file(kind: Kind, b: &Bytes) -> Vec<u8> {
    let mut f = match kind {
        Kind::Fli => {
            let mut f = vec![0x00, 0x3B];
            let mut backgrounds = b.backgrounds.clone();
            backgrounds.resize(256, 0);
            f.extend(backgrounds);
            f.extend(kilobyte(&b.colors));
            f
        }
        Kind::Afli => vec![0x00, 0x40],
    };
    b.screens.iter().for_each(|s| f.extend(kilobyte(s)));
    f.extend(&b.bitmap);
    if kind == Kind::Afli {
        f.resize(AFLI_FILE, 0);
    }
    f
}

/// The kind and the bytes of such a file, known by its length. None: no such file.
pub fn read_file(data: &[u8]) -> Option<(Kind, Bytes)> {
    let (kind, screens) = match data.len() {
        FLI_FILE => (Kind::Fli, 2 + 0x500),
        AFLI_FILE => (Kind::Afli, 2),
        _ => return None,
    };
    let part = |at: usize, len: usize| data[at..at + len].to_vec();
    Some((
        kind,
        Bytes {
            screens: (0..8).map(|n| part(screens + n * 0x400, CELLS)).collect(),
            bitmap: part(screens + 0x2000, DOTS_BYTES),
            colors: if kind == Kind::Fli { part(0x102, CELLS) } else { vec![0; CELLS] },
            backgrounds: if kind == Kind::Fli { part(2, HEIGHT).iter().map(|b| b & 15).collect() } else { vec![0; HEIGHT] },
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::COLODORE;

    /// Colours that change from line to line and from field to field, as the C64 can show them.
    pub(crate) fn sample(kind: Kind) -> (Vec<u8>, Vec<u8>) {
        let backgrounds: Vec<u8> = (0..HEIGHT).map(|y| (y / 3 % 16) as u8).collect();
        let w = kind.width();
        let mut dots = vec![0; kind.size()];
        for y in 0..HEIGHT {
            for x in 0..w {
                let (cell, l) = (kind.cell(x, y), pair_line(y));
                let c = |n: usize| (n % 16) as u8;
                // FLI: the field's colour RAM, two of the line, and the background. AFLI: two of the line.
                let colors = match kind {
                    Kind::Fli => [backgrounds[y], c(l + cell), c(l * 3 + cell + 5), c(cell * 7)],
                    Kind::Afli => [c(l + cell), c(l * 5 + cell + 1), c(l + cell), c(l * 5 + cell + 1)],
                };
                dots[y * w + x] = colors[(x * 3 + y) % 4];
            }
        }
        mend_bug(kind, &backgrounds, &mut dots);
        (backgrounds, dots)
    }

    #[test]
    fn places() {
        assert_eq!((Kind::Fli.width(), Kind::Afli.piece(), Kind::Fli.cell(159, 199), Kind::Afli.piece_of(319, 199)), (160, 8, 999, 7999));
        assert!(!Kind::Fli.in_bug(0, 0) && Kind::Fli.in_bug(11, 1) && !Kind::Fli.in_bug(12, 1) && Kind::Afli.in_bug(23, 199));
        assert_eq!((pair_line(195), pair_line(196), pair_line(199)), (195, 196, 196));
    }

    #[test]
    fn two_pictures_share_the_colour_ram() {
        // IFLI: two FLI pictures, the second other colours in each line, the colour RAM the same.
        let (backgrounds, first) = sample(Kind::Fli);
        let second: Vec<u8> =
            first.iter().enumerate().map(|(i, d)| if Kind::Fli.in_bug(i % 160, i / 160) || *d == backgrounds[i / 160] { *d } else { (*d + 5) % 16 }).collect();
        let mut both = [first.clone(), second].concat();
        mend_bug(Kind::Fli, &backgrounds, &mut both);
        assert_eq!(frames(Kind::Fli, &both), 2);
        // Each alone is right; together, many fields want two colours in their colour RAM.
        let bad = clashes(Kind::Fli, &backgrounds, &both);
        assert!(!bad.is_empty() && bad.iter().any(|p| *p >= PIECES), "{}", bad.len());
        fix(Kind::Fli, &backgrounds, &mut both, &(0..CELLS).collect::<Vec<_>>(), &COLODORE);
        assert_eq!(clashes(Kind::Fli, &backgrounds, &both), Vec::<usize>::new());
        // The bytes: two bitmaps, sixteen screens, one colour RAM; and back.
        let b = encode(Kind::Fli, &backgrounds, &both).unwrap();
        assert_eq!((b.bitmap.len(), b.screens.len(), b.colors.len()), (2 * DOTS_BYTES, 16, CELLS));
        assert_eq!(decode(Kind::Fli, &b), both);
        // The first picture alone is what it was where its fields had room.
        assert_eq!(&both[..32000], &decode(Kind::Fli, &Bytes { bitmap: b.bitmap[..DOTS_BYTES].to_vec(), screens: b.screens[..8].to_vec(), ..b.clone() })[..]);
        assert!(both[..32000].iter().zip(&first).filter(|(a, b)| a == b).count() > 25000);
    }

    #[test]
    fn bytes_files_and_back() {
        for kind in [Kind::Fli, Kind::Afli] {
            let (backgrounds, dots) = sample(kind);
            assert_eq!(clashes(kind, &backgrounds, &dots), Vec::<usize>::new(), "{kind:?}");
            let b = encode(kind, &backgrounds, &dots).unwrap();
            assert_eq!(decode(kind, &b), dots, "{kind:?}");
            let f = file(kind, &b);
            assert_eq!(f.len(), if kind == Kind::Fli { FLI_FILE } else { AFLI_FILE });
            let (k, back) = read_file(&f).unwrap();
            assert_eq!((k, &back), (kind, &b));
            assert_eq!(file(kind, &back), f);
        }
        assert!(read_file(&[0; 10003]).is_none());
    }

    #[test]
    fn where_the_bytes_are() {
        // FLI: a dot in line 9 of colour RAM's colour, one of each screen colour, and the background.
        let mut backgrounds = vec![6; HEIGHT];
        backgrounds[9] = 2;
        let mut dots = vec![6; Kind::Fli.size()];
        mend_bug(Kind::Fli, &backgrounds, &mut dots);
        let at = 9 * 160 + 40; // field 50, line 1 of it
        dots[at..at + 4].copy_from_slice(&[2, 5, 7, 1]);
        dots[at + 160] = 1; // line 10: the same third colour
        dots[at + 161] = 3;
        dots[at + 162] = 4;
        let b = encode(Kind::Fli, &backgrounds, &dots).unwrap();
        assert_eq!((b.bitmap[50 * 8 + 1], b.screens[1][50], b.colors[50]), (0b00_01_10_11, 0x57, 1));
        assert_eq!((b.bitmap[50 * 8 + 2], b.screens[2][50]), (0b11_01_10_00, 0x34));
        let f = file(Kind::Fli, &b);
        assert_eq!((f[0], f[1], f[2 + 9], f[2 + 0x100 + 50], f[2 + 0x500 + 0x400 + 50], f[2 + 0x2500 + 50 * 8 + 1]), (0, 0x3B, 2, 1, 0x57, 0b00_01_10_11));
        // AFLI: the higher colour goes to the 1 bits, the upper half of the screen's byte.
        let mut dots = vec![0; Kind::Afli.size()];
        mend_bug(Kind::Afli, &[], &mut dots);
        dots[8 * 320 + 40..8 * 320 + 48].copy_from_slice(&[9, 2, 2, 2, 2, 2, 2, 2]);
        let b = encode(Kind::Afli, &[], &dots).unwrap();
        assert_eq!((b.bitmap[45 * 8], b.screens[0][45]), (0b1000_0000, 0x92));
        assert_eq!((b.screens[1][0], file(Kind::Afli, &b)[2 + 0x400]), (0, 0));
        // The bug of line 1 is light grey; its bits are 0.
        assert_eq!((dots[320], b.bitmap[1]), (GREY, 0));
    }

    #[test]
    fn what_the_c64_cant_show() {
        let (backgrounds, mut dots) = sample(Kind::Fli);
        // A colour in the bug, and a fourth colour in a piece.
        dots[160] = (backgrounds[1] + 1) % 16;
        let at = 20 * 160 + 80;
        let new = (0..16).find(|c| !dots[at..at + 4].contains(c) && *c != backgrounds[20]).unwrap();
        dots[at] = new;
        let bad = clashes(Kind::Fli, &backgrounds, &dots);
        assert!(bad.contains(&40) && bad.contains(&(20 * 40 + 20)), "{bad:?}");
        assert!(encode(Kind::Fli, &backgrounds, &dots).is_err());
        // Lines 197 to 199 can't have two colours other than 196's.
        let (backgrounds, mut dots) = sample(Kind::Afli);
        let at = 198 * 320 + 160;
        let new = (0..16).find(|c| !dots[196 * 320 + 160..196 * 320 + 168].contains(c)).unwrap();
        dots[at] = new;
        assert_eq!(clashes(Kind::Afli, &backgrounds, &dots), (196..200).map(|y| y * 40 + 20).collect::<Vec<_>>());
    }

    #[test]
    fn drawing_keeps_shapes_and_fixing_finds_colours() {
        for kind in [Kind::Fli, Kind::Afli] {
            let (backgrounds, dots) = sample(kind);
            let w = kind.width();
            // A line from top to bottom in a colour, and a dot in the bug: the bug stays, the rest is legal.
            let mut d = dots.clone();
            (0..HEIGHT).for_each(|y| d[y * w + w / 2] = 4);
            d[50 * w] = 9;
            let touched = changed(kind, &dots, &d);
            keep(kind, &backgrounds, &mut d, &touched, 4);
            assert!(clashes(kind, &backgrounds, &d).is_empty(), "{kind:?}");
            assert_eq!((d[100 * w + w / 2], d[50 * w]), (4, kind.bug_color(&backgrounds, 50)));
            // Many colours by chance: fixing makes them right, and keeps colours that were already right.
            let mut d = dots.clone();
            for (i, v) in d.iter_mut().enumerate().filter(|(i, _)| i % 7 == 0) {
                *v = (i / 7 % 16) as u8;
            }
            let all: Vec<usize> = (0..CELLS).collect();
            fix(kind, &backgrounds, &mut d, &all, &COLODORE);
            assert!(clashes(kind, &backgrounds, &d).is_empty(), "{kind:?}");
            let same = d.iter().zip(&dots).filter(|(a, b)| a == b).count();
            assert!(same > dots.len() * 3 / 4, "{kind:?}: {same}");
        }
    }
}
