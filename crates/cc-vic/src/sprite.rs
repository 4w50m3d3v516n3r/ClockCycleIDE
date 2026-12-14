//! Sprites: 24 x 21 dots in 63 bytes. In multicolour two bits are one dot that is twice as wide.

pub const WIDTH: usize = 24;
pub const HEIGHT: usize = 21;
pub const BYTES: usize = 63;
/// So many can be on one line of the picture.
pub const PER_LINE: usize = 8;

pub type Shape = [u8; BYTES];

/// How many dots a row has.
pub const fn columns(multicolor: bool) -> usize {
    if multicolor { WIDTH / 2 } else { WIDTH }
}

/// Row by row. Normal: 0 or 1. Multicolour: 0 to 3, the chip's bit pairs.
pub fn dots(shape: &Shape, multicolor: bool) -> Vec<u8> {
    let bits = if multicolor { 2 } else { 1 };
    shape.iter().flat_map(|b| (0..8 / bits).map(move |i| b >> (8 - bits * (i + 1)) & ((1 << bits) - 1))).collect()
}

/// The other way. Dots that are missing are empty.
pub fn shape(dots: &[u8], multicolor: bool) -> Shape {
    let (bits, n) = if multicolor { (2, 4) } else { (1, 8) };
    let mut s = [0; BYTES];
    for (i, d) in dots.iter().take(BYTES * n).enumerate() {
        s[i / n] |= (d & ((1 << bits) - 1)) << (8 - bits * (i % n + 1));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bytes_and_dots() {
        let s: Shape = std::array::from_fn(|i| (i * 37 + 11) as u8);
        for multi in [false, true] {
            let d = dots(&s, multi);
            assert_eq!(d.len(), columns(multi) * HEIGHT);
            assert_eq!(shape(&d, multi), s);
        }
        assert_eq!(dots(&[0b0001_1011; BYTES], true)[..4], [0, 1, 2, 3]);
        assert_eq!(shape(&[1], false)[0], 0x80);
    }
}
