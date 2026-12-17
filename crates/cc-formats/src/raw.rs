//! Only the shapes, as they are in the C64's memory: 63 bytes and one that the chip doesn't
//! look at. Some programs keep the colour in it.

use cc_vic::Color;
use cc_vic::sprite::{BYTES, Shape};

use crate::{Found, blocks, sprite};

pub fn read(data: &[u8]) -> Result<Found, String> {
    let n = data.len();
    // Two bytes before it: the address where it belongs.
    let (shapes, size) = if n > 0 && n.is_multiple_of(64) {
        (data, 64)
    } else if n > 2 && n % 64 == 2 {
        (&data[2..], 64)
    } else if n > 0 && n.is_multiple_of(BYTES) {
        (data, BYTES)
    } else {
        return Err(cc_lang::t!("shapes of sprites have 64 bytes each (or 63), and this file has {n}"));
    };
    // Without any information the dots are fine, and white.
    let a = if size == 64 && shapes[63] & 0x70 == 0 { shapes[63] } else { 0 };
    let color = if a == 0 { Color::White } else { Color::from_nibble(a) };
    let all = shapes.chunks(size).map(|c| -> Shape { std::array::from_fn(|i| c[i]) });
    Ok(Found { sprites: vec![sprite(color, a & 0x80 != 0, all)], shared: None })
}

pub fn write(s: &cc_assets::sheet::Sprite) -> Vec<u8> {
    blocks(s)
}
