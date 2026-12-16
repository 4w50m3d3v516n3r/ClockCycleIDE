//! Pictures made of characters of their own: a set of up to 256 shapes of 8 x 8, a screen of 40 x 25 codes, a colour
//! for each place. Three kinds:
//!
//! - **Characters**: 320 x 200 dots; each field has the background and one colour of its own.
//! - **Multicolour characters**: 160 x 200 dots that are twice as wide; each field has the background, two colours
//!   that all share, and one of the first eight colours of its own.
//! - **ECM** (extended colour mode): 320 x 200 dots; each field has one of four backgrounds and one colour of its own,
//!   and there are only 64 different shapes.
//!
//! As with bitmaps a picture is a colour for each dot. The set, the codes and the colours are made from it
//! ([`encode`]); a field whose colours don't fit, or whose shape comes after the last one the set has room for, can't be.

use serde::{Deserialize, Serialize};

use crate::bitmap::{CELLS, COLUMNS, HEIGHT, distance};
use crate::{Palette, oklab};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Kind {
    Hires,
    Multicolor,
    Ecm,
}

impl Kind {
    pub const fn width(self) -> usize {
        match self {
            Kind::Multicolor => 160,
            _ => 320,
        }
    }

    pub const fn cell_width(self) -> usize {
        self.width() / COLUMNS
    }

    /// How many different shapes the set can have.
    pub const fn most(self) -> usize {
        match self {
            Kind::Ecm => 64,
            _ => 256,
        }
    }

    /// Colours that all fields share besides the background: two for multicolour, three more backgrounds for ECM.
    pub const fn shared(self) -> usize {
        match self {
            Kind::Hires => 0,
            Kind::Multicolor => 2,
            Kind::Ecm => 3,
        }
    }

    pub const fn cell(self, x: usize, y: usize) -> usize {
        y / 8 * COLUMNS + x / self.cell_width()
    }

    /// The dots of a field, as places in the picture.
    pub fn dots(self, cell: usize) -> impl Iterator<Item = usize> {
        let (w, cw) = (self.width(), self.cell_width());
        let (x, y) = (cell % COLUMNS * cw, cell / COLUMNS * 8);
        (0..8).flat_map(move |r| (0..cw).map(move |c| (y + r) * w + x + c))
    }

    pub const fn size(self) -> usize {
        self.width() * HEIGHT
    }

    /// The colours a field may have together: each set is one choice of the field's own colour (and, for ECM, of its
    /// background). `shared`: the background, then the shared colours.
    pub fn sets(self, shared: &[u8]) -> Vec<Vec<u8>> {
        let bg = shared.first().copied().unwrap_or(0);
        match self {
            Kind::Hires => (0..16).map(|c| vec![bg, c]).collect(),
            Kind::Multicolor => (0..8).map(|c| vec![bg, at(shared, 1), at(shared, 2), c]).collect(),
            Kind::Ecm => (0..4).flat_map(|b| (0..16).map(move |c| vec![at(shared, b), c])).collect(),
        }
    }
}

fn at(shared: &[u8], i: usize) -> u8 {
    shared.get(i).copied().unwrap_or(0)
}

/// What the VIC reads: the shapes (8 bytes each), a code and a colour for each of the 1000 places.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Encoded {
    pub set: Vec<u8>,
    pub screen: Vec<u8>,
    pub colors: Vec<u8>,
}

/// How often each colour is in a field.
fn count(kind: Kind, dots: &[u8], cell: usize) -> [u16; 16] {
    let mut n = [0; 16];
    kind.dots(cell).for_each(|i| n[(dots[i] & 15) as usize] += 1);
    n
}

/// Whether all colours of `n` are in `set`.
fn fits(n: &[u16; 16], set: &[u8]) -> bool {
    (0..16u8).all(|c| n[c as usize] == 0 || set.contains(&c))
}

/// The set the field fits into, if any: one whose own colour the field has, the first of those. A field of one
/// colour that isn't the background is then a full shape in it: all such fields share one character.
fn set_of(kind: Kind, shared: &[u8], n: &[u16; 16]) -> Option<Vec<u8>> {
    let sets = kind.sets(shared);
    // Prefer the colour that is there as the field's own: a field of the background alone has it at 0.
    let present = |s: &Vec<u8>| n[*s.last().unwrap_or(&0) as usize] > 0;
    sets.iter().filter(|s| fits(n, s)).max_by_key(|s| (present(s), std::cmp::Reverse(sets.iter().position(|x| x == *s)))).cloned()
}

/// One field's shape, its own colour and, for ECM, its background's number: or None if its colours don't fit.
fn shape(kind: Kind, shared: &[u8], dots: &[u8], cell: usize) -> Option<([u8; 8], u8, u8)> {
    let set = set_of(kind, shared, &count(kind, dots, cell))?;
    let mut shape = [0u8; 8];
    let cw = kind.cell_width();
    for (k, i) in kind.dots(cell).enumerate() {
        let (row, col) = (k / cw, k % cw);
        let d = dots[i];
        match kind {
            Kind::Multicolor => {
                // 00 background, 01 and 10 the shared ones, 11 the field's own.
                let bits = set.iter().position(|c| *c == d).unwrap_or(0) as u8;
                shape[row] |= bits << (6 - 2 * col);
            }
            _ => {
                if d != set[0] {
                    shape[row] |= 0x80 >> col;
                }
            }
        }
    }
    let own = set[set.len() - 1];
    let background = if kind == Kind::Ecm { shared.iter().take(4).position(|c| *c == set[0]).unwrap_or(0) as u8 } else { 0 };
    Some((shape, own, background))
}

/// A field as a character: the number of its shape, its own colour, and in ECM which background.
type Field = Option<(usize, u8, u8)>;

/// The shapes in the order the fields need them, and for each field the number of its shape; None where the colours
/// don't fit.
fn shapes(kind: Kind, shared: &[u8], dots: &[u8]) -> (Vec<[u8; 8]>, Vec<Field>) {
    let mut set: Vec<[u8; 8]> = vec![];
    let mut index = std::collections::HashMap::new();
    let fields = (0..CELLS)
        .map(|cell| {
            let (s, own, bg) = shape(kind, shared, dots, cell)?;
            let n = *index.entry(s).or_insert_with(|| {
                set.push(s);
                set.len() - 1
            });
            Some((n, own, bg))
        })
        .collect();
    (set, fields)
}

/// Fields whose colours don't fit, and those whose shape comes after the last the set has room for.
pub fn clashes(kind: Kind, shared: &[u8], dots: &[u8]) -> Vec<usize> {
    let (_, fields) = shapes(kind, shared, dots);
    fields.iter().enumerate().filter(|(_, f)| f.is_none_or(|(n, _, _)| n >= kind.most())).map(|(c, _)| c).collect()
}

/// How many different shapes the picture has.
pub fn used(kind: Kind, shared: &[u8], dots: &[u8]) -> usize {
    shapes(kind, shared, dots).0.len()
}

/// The set, the codes and the colours; Err: the fields of [`clashes`].
pub fn encode(kind: Kind, shared: &[u8], dots: &[u8]) -> Result<Encoded, Vec<usize>> {
    let wrong = clashes(kind, shared, dots);
    if !wrong.is_empty() {
        return Err(wrong);
    }
    let (set, fields) = shapes(kind, shared, dots);
    let (mut screen, mut colors) = (vec![0; CELLS], vec![0; CELLS]);
    for (cell, f) in fields.into_iter().enumerate() {
        let (n, own, bg) = f.unwrap_or_default();
        screen[cell] = n as u8 | bg << 6;
        colors[cell] = if kind == Kind::Multicolor { own | 8 } else { own };
    }
    Ok(Encoded { set: set.concat(), screen, colors })
}

/// The dots that a set, codes and colours show. Multicolour fields whose colour is below 8 are hires on the C64:
/// here each dot pair takes the colour of its left dot.
pub fn decode(kind: Kind, shared: &[u8], e: &Encoded) -> Vec<u8> {
    let mut dots = vec![0; kind.size()];
    let cw = kind.cell_width();
    for cell in 0..CELLS {
        let (code, color) = (e.screen[cell] as usize, e.colors[cell] & 15);
        let (n, bg) = if kind == Kind::Ecm { (code & 63, at(shared, code >> 6)) } else { (code, at(shared, 0)) };
        let shape = e.set.get(n * 8..n * 8 + 8).unwrap_or(&[0; 8]);
        for (k, i) in kind.dots(cell).enumerate() {
            let (row, col) = (k / cw, k % cw);
            dots[i] = match kind {
                Kind::Multicolor if color >= 8 => [bg, at(shared, 1), at(shared, 2), color & 7][(shape[row] >> (6 - 2 * col) & 3) as usize],
                Kind::Multicolor => {
                    if shape[row] & (0x80 >> (2 * col)) != 0 {
                        color
                    } else {
                        bg
                    }
                }
                _ => {
                    if shape[row] & (0x80 >> col) != 0 {
                        color
                    } else {
                        bg
                    }
                }
            };
        }
    }
    dots
}

/// The fields in which dots differ.
pub fn changed(kind: Kind, old: &[u8], new: &[u8]) -> Vec<usize> {
    let w = kind.width();
    let mut cells: Vec<usize> = old.iter().zip(new).enumerate().filter(|(_, (a, b))| a != b).map(|(i, _)| kind.cell(i % w, i / w)).collect();
    cells.sort_unstable();
    cells.dedup();
    cells
}

/// After drawing with `ink`: a field whose colours don't fit takes the set with `ink` that keeps the most dots, and
/// the others become `ink`, so shapes stay. Where no set has `ink`, the field becomes what [`fix`] makes of it.
pub fn keep(kind: Kind, shared: &[u8], dots: &mut [u8], cells: &[usize], ink: u8, palette: &Palette) {
    let sets = kind.sets(shared);
    for &cell in cells {
        let n = count(kind, dots, cell);
        if sets.iter().any(|s| fits(&n, s)) {
            continue;
        }
        let kept = |s: &Vec<u8>| s.iter().map(|c| n[*c as usize] as u32).sum::<u32>();
        match sets.iter().filter(|s| s.contains(&ink)).max_by_key(|s| kept(s)) {
            Some(best) => {
                for i in kind.dots(cell) {
                    if !best.contains(&dots[i]) {
                        dots[i] = ink;
                    }
                }
            }
            None => fix(kind, shared, dots, &[cell], palette),
        }
    }
}

/// Fields whose colours don't fit get the set that looks most like them; each dot takes the nearest colour of it.
pub fn fix(kind: Kind, shared: &[u8], dots: &mut [u8], cells: &[usize], palette: &Palette) {
    let lab = palette.map(oklab);
    let far = |a: u8, b: u8| distance(lab[a as usize & 15], lab[b as usize & 15]);
    let sets = kind.sets(shared);
    for &cell in cells {
        let n = count(kind, dots, cell);
        if sets.iter().any(|s| fits(&n, s)) {
            continue;
        }
        let nearest = |c: u8, set: &[u8]| set.iter().copied().min_by(|a, b| far(c, *a).total_cmp(&far(c, *b))).unwrap_or(c);
        let error = |set: &[u8]| -> f32 { (0..16u8).map(|c| n[c as usize] as f32 * far(c, nearest(c, set))).sum() };
        let Some(best) = sets.iter().min_by(|a, b| error(a).total_cmp(&error(b))) else { continue };
        for i in kind.dots(cell) {
            dots[i] = nearest(dots[i], best);
        }
    }
}

/// Fewer shapes, so that the set has room for all. The most used shapes stay at first; then, a few rounds as in
/// k-means, each field takes the kept shape that draws it nearest in its own colours, and each kept shape becomes
/// what suits its fields best. Each field keeps its colours; only which of them goes where changes. Fields whose
/// colours don't fit stay as they are.
///
/// A field that comes out in one colour has the shape of that colour (none or all dots set), not its kept one: if
/// that makes too many again, once more with fewer kept.
pub fn reduce(kind: Kind, shared: &[u8], dots: &mut [u8], palette: &Palette) {
    let mut room = kind.most();
    for _ in 0..4 {
        let n = used(kind, shared, dots);
        if n <= kind.most() {
            return;
        }
        merge(kind, shared, dots, palette, room);
        room = room.saturating_sub(used(kind, shared, dots).saturating_sub(kind.most())).max(1);
    }
}

/// [`reduce`] to `room` kept shapes.
fn merge(kind: Kind, shared: &[u8], dots: &mut [u8], palette: &Palette, room: usize) {
    let (set, fields) = shapes(kind, shared, dots);
    if set.len() <= room {
        return;
    }
    let lab = palette.map(oklab);
    let mut far = [[0.0_f32; 16]; 16];
    for (a, row) in far.iter_mut().enumerate() {
        for (b, d) in row.iter_mut().enumerate() {
            *d = distance(lab[a], lab[b]);
        }
    }
    let cw = kind.cell_width();
    let levels = if kind == Kind::Multicolor { 4 } else { 2 };
    let values = |s: &[u8; 8]| -> Vec<u8> {
        (0..8 * cw).map(|k| if kind == Kind::Multicolor { s[k / cw] >> (6 - 2 * (k % cw)) & 3 } else { s[k / cw] >> (7 - k % cw) & 1 }).collect()
    };
    // Each field that fits: the colour of each of its values, and the colours of its dots now.
    let cells: Vec<(usize, [u8; 4], Vec<u8>)> = fields
        .iter()
        .enumerate()
        .filter_map(|(cell, f)| {
            let (_, own, bg) = (*f)?;
            let map = match kind {
                Kind::Hires => [at(shared, 0), own, own, own],
                Kind::Multicolor => [at(shared, 0), at(shared, 1), at(shared, 2), own],
                Kind::Ecm => [at(shared, bg as usize), own, own, own],
            };
            Some((cell, map, kind.dots(cell).map(|i| dots[i]).collect()))
        })
        .collect();
    let cost = |map: &[u8; 4], now: &[u8], centre: &[u8]| -> f32 { now.iter().zip(centre).map(|(d, v)| far[*d as usize][map[*v as usize] as usize]).sum() };
    let mut uses = vec![0u32; set.len()];
    fields.iter().flatten().for_each(|(n, _, _)| uses[*n] += 1);
    let mut order: Vec<usize> = (0..set.len()).collect();
    order.sort_by_key(|i| (std::cmp::Reverse(uses[*i]), *i));
    let mut centres: Vec<Vec<u8>> = order[..room].iter().map(|i| values(&set[*i])).collect();
    let mut to = vec![0; cells.len()];
    for round in 0..6 {
        for (f, (_, map, now)) in cells.iter().enumerate() {
            to[f] = (0..centres.len()).min_by(|a, b| cost(map, now, &centres[*a]).total_cmp(&cost(map, now, &centres[*b]))).unwrap_or(0);
        }
        if round == 5 {
            break;
        }
        for (c, centre) in centres.iter_mut().enumerate() {
            let mine: Vec<&(usize, [u8; 4], Vec<u8>)> = cells.iter().zip(&to).filter(|(_, t)| **t == c).map(|(x, _)| x).collect();
            if mine.is_empty() {
                continue;
            }
            for (k, v) in centre.iter_mut().enumerate() {
                *v = (0..levels)
                    .min_by(|a, b| {
                        let e = |x: u8| mine.iter().map(|(_, map, now)| far[now[k] as usize][map[x as usize] as usize]).sum::<f32>();
                        e(*a).total_cmp(&e(*b))
                    })
                    .unwrap_or(0);
            }
        }
    }
    // Draw each field again with its shape and its own colours.
    for ((cell, map, _), t) in cells.iter().zip(&to) {
        for (k, i) in kind.dots(*cell).enumerate() {
            dots[i] = map[centres[*t][k] as usize];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::COLODORE;

    /// A field of `kind` with a diagonal of `ink` on `paper`.
    fn diagonal(kind: Kind, dots: &mut [u8], cell: usize, paper: u8, ink: u8) {
        let cw = kind.cell_width();
        for (k, i) in kind.dots(cell).enumerate() {
            dots[i] = if k % cw == (k / cw) % cw { ink } else { paper };
        }
    }

    #[test]
    fn there_and_back() {
        for (kind, shared) in [(Kind::Hires, vec![6]), (Kind::Multicolor, vec![0, 11, 12]), (Kind::Ecm, vec![0, 2, 5, 6])] {
            let mut dots = vec![shared[0]; kind.size()];
            for cell in 0..CELLS {
                let ink = [1, 7, 3, 4][cell % 4];
                let paper = if kind == Kind::Ecm { shared[cell % 4] } else { shared[0] };
                if cell % 3 > 0 {
                    diagonal(kind, &mut dots, cell, paper, ink);
                } else if kind == Kind::Multicolor {
                    // All four colours in one field.
                    for (k, i) in kind.dots(cell).enumerate() {
                        dots[i] = [shared[0], shared[1], shared[2], ink][k % 4];
                    }
                }
            }
            assert!(clashes(kind, &shared, &dots).is_empty(), "{kind:?}");
            let e = encode(kind, &shared, &dots).unwrap();
            assert!(e.set.len() / 8 <= kind.most(), "{kind:?}: {} shapes", e.set.len() / 8);
            assert_eq!(decode(kind, &shared, &e), dots, "{kind:?}");
            if kind == Kind::Multicolor {
                assert!(e.colors.iter().all(|c| *c >= 8));
            }
        }
    }

    #[test]
    fn colours_and_shapes_that_dont_fit() {
        // Hires: a third colour in a field.
        let shared = [0];
        let mut dots = vec![0; Kind::Hires.size()];
        dots[0] = 1;
        dots[1] = 2;
        assert_eq!(clashes(Kind::Hires, &shared, &dots), [0]);
        fix(Kind::Hires, &shared, &mut dots, &[0], &COLODORE);
        assert!(clashes(Kind::Hires, &shared, &dots).is_empty());
        // Multicolour: a colour of 8 or more of its own.
        let shared = [0, 11, 12];
        let mut dots = vec![0; Kind::Multicolor.size()];
        dots[0] = 9;
        assert_eq!(clashes(Kind::Multicolor, &shared, &dots), [0]);
        // Drawn with it: the nearest fitting colours instead.
        keep(Kind::Multicolor, &shared, &mut dots, &[0], 9, &COLODORE);
        assert!(clashes(Kind::Multicolor, &shared, &dots).is_empty());
        // ECM: a field on a background that isn't one of the four.
        let shared = [0, 2, 5, 6];
        let mut dots = vec![0; Kind::Ecm.size()];
        dots[0] = 1;
        dots[1] = 3;
        assert_eq!(clashes(Kind::Ecm, &shared, &dots), [0]);
        // Drawn with 1: it keeps 1 and its most dots on a background, the 3 becomes 1.
        keep(Kind::Ecm, &shared, &mut dots, &[0], 1, &COLODORE);
        assert_eq!((dots[0], dots[1], clashes(Kind::Ecm, &shared, &dots).len()), (1, 1, 0));

        // More than 64 shapes in ECM: the fields from the 65th on, until they are made fewer.
        let mut dots = vec![0; Kind::Ecm.size()];
        for cell in 0..100 {
            for (k, i) in Kind::Ecm.dots(cell).enumerate() {
                dots[i] = if k < cell % 64 || (cell >= 64 && k == 63) { 1 } else { 0 };
            }
        }
        assert_eq!(used(Kind::Ecm, &shared, &dots), 100);
        assert_eq!(clashes(Kind::Ecm, &shared, &dots), (64..100).collect::<Vec<_>>());
        reduce(Kind::Ecm, &shared, &mut dots, &COLODORE);
        assert!(used(Kind::Ecm, &shared, &dots) <= 64);
        assert!(clashes(Kind::Ecm, &shared, &dots).is_empty());
        // The shapes that stayed are those that were used most: here all once, so the first 64 come through.
        assert!(Kind::Ecm.dots(5).take(5).all(|i| dots[i] == 1));
    }
}
