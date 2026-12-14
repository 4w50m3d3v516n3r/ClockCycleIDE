//! Does a plan of the screen fit the chip? It has eight sprites, and shows no more on one line.

use cc_vic::sprite::{HEIGHT, PER_LINE};
use serde::Serialize;

use crate::sheet::{Sheet, Sprite};

/// Lines of the screen, 0 is the upper one, that need too many sprites.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Crowd {
    pub first: i16,
    pub last: i16,
    /// The most on one of these lines.
    pub sprites: usize,
}

fn takes(s: &Sprite) -> usize {
    if s.overlay.is_some() { 2 } else { 1 }
}

/// Each actor: its first line, the line behind the last, and how many of the chip's sprites.
fn all(sheet: &Sheet) -> impl Iterator<Item = (i16, i16, usize)> {
    sheet.stage.iter().filter_map(|a| {
        let s = sheet.sprites.iter().find(|s| s.name == a.sprite)?;
        let height = HEIGHT as i16 * if s.tall { 2 } else { 1 };
        Some((a.y, a.y.saturating_add(height), takes(s)))
    })
}

/// So many of the chip's sprites are on the stage. With more than 8 a program must use them
/// again further down.
pub fn needed(sheet: &Sheet) -> usize {
    all(sheet).map(|a| a.2).sum()
}

/// The chip reads sprites also when they are beside the screen: they count as well.
pub fn crowded(sheet: &Sheet) -> Vec<Crowd> {
    let all: Vec<_> = all(sheet).collect();
    // The number changes only where one begins or ends.
    let mut lines: Vec<i16> = all.iter().flat_map(|a| [a.0, a.1]).collect();
    lines.sort_unstable();
    lines.dedup();
    let mut found: Vec<Crowd> = vec![];
    for p in lines.windows(2) {
        let sprites = all.iter().filter(|a| a.0 <= p[0] && p[0] < a.1).map(|a| a.2).sum();
        if sprites <= PER_LINE {
            continue;
        }
        match found.last_mut() {
            Some(c) if c.last + 1 == p[0] => (c.last, c.sprites) = (p[1] - 1, c.sprites.max(sprites)),
            _ => found.push(Crowd { first: p[0], last: p[1] - 1, sprites }),
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sheet::Actor;
    use cc_vic::Color;

    #[test]
    fn eight_on_a_line() {
        let mut both = Sprite::new("BOTH".into());
        both.overlay = Some(Color::Black);
        let mut tall = Sprite::new("TALL".into());
        tall.tall = true;
        let mut s = Sheet { sprites: vec![both, tall, Sprite::new("ONE".into())], ..Sheet::default() };
        let mut put = |sprite: &str, y| s.stage.push(Actor { sprite: sprite.into(), x: 0, y });
        for _ in 0..4 {
            put("BOTH", 100);
        }
        // Right below: this one can use a sprite again.
        put("ONE", 121);
        assert_eq!((needed(&s), crowded(&s)), (9, vec![]));
        s.stage.push(Actor { sprite: "ONE".into(), x: 500, y: 110 });
        assert_eq!(crowded(&s), [Crowd { first: 110, last: 120, sprites: 9 }]);
        s.stage.push(Actor { sprite: "TALL".into(), x: 0, y: 70 });
        assert_eq!(crowded(&s), [Crowd { first: 100, last: 120, sprites: 10 }]);
        s.stage.clear();
        assert_eq!((needed(&s), crowded(&s)), (0, vec![]));
    }
}
