//! SpritePad's project files, version 1:
//!
//! | Bytes | |
//! |---|---|
//! | 3 | `SPD` |
//! | 1 | version: 1 |
//! | 1 | number of shapes - 1 |
//! | 1 | number of animations - 1 |
//! | 3 | background, the two shared colours |
//! | 64 each | shapes: 63 bytes and attributes (colour, $10 overlay, $80 multicolour) |
//! | 4 each | animations: first shape, last shape, time, attributes |
//!
//! Later versions are different, and are refused. With several animations, they aren't read:
//! all shapes are there, each as its own sprite.

use cc_assets::sheet::Sheet;
use cc_vic::Color;
use cc_vic::sprite::Shape;

use crate::{Found, blocks, sprite};

const HEAD: usize = 9;

pub fn read(data: &[u8]) -> Result<Found, String> {
    let Some([version, rest @ ..]) = data.strip_prefix(b"SPD") else { return Err(cc_lang::t!("this isn't a file from SpritePad")) };
    if *version != 1 {
        return Err(cc_lang::t!(
            "this is SpritePad's format version {version}, and only version 1 can be read. Save the sprites in SpritePad as version 1, as a picture (.png) or as bytes (.bin)"
        ));
    }
    let [shapes, animations, colors @ ..] = rest else { return Err(short()) };
    let (shapes, animations) = (usize::from(*shapes) + 1, usize::from(*animations) + 1);
    let colors: [u8; 3] = colors.first_chunk().copied().ok_or_else(short)?;
    let blocks = data.get(HEAD..HEAD + shapes * 64).ok_or_else(short)?;
    let all: Vec<(u8, Shape)> = blocks.chunks(64).map(|b| (b[63] & 0x8F, std::array::from_fn(|i| b[i]))).collect();
    let moves = match data.get(HEAD + shapes * 64..) {
        Some(&[first, last, ..]) if animations == 1 && first < last && usize::from(last) < shapes => usize::from(first)..usize::from(last) + 1,
        _ => 0..0,
    };
    let mut sprites = vec![];
    let mut i = 0;
    while i < shapes {
        // An animation is one sprite, as long as its shapes have the same colours.
        let n = if moves.contains(&i) { all[i..moves.end].iter().take_while(|s| s.0 == all[i].0).count() } else { 1 };
        let a = all[i].0;
        sprites.push(sprite(Color::from_nibble(a), a & 0x80 != 0, all[i..i + n].iter().map(|s| s.1)));
        i += n;
    }
    Ok(Found { sprites, shared: Some(colors.map(Color::from_nibble)) })
}

fn short() -> String {
    cc_lang::t!("the file ends too early")
}

/// The animation is that of the first sprite.
pub fn write(sheet: &Sheet) -> Result<Vec<u8>, String> {
    let all: Vec<u8> = sheet.sprites.iter().flat_map(blocks).collect();
    let n = all.len() / 64;
    if n > 256 {
        return Err(cc_lang::t!("SpritePad's files can have 256 shapes, and here are {n}"));
    }
    let first = &sheet.sprites[0];
    let mut data = b"SPD\x01".to_vec();
    data.extend([(n - 1) as u8, 0, sheet.background as u8, sheet.multicolor0 as u8, sheet.multicolor1 as u8]);
    data.extend(all);
    data.extend([0, (first.frames.len() - 1) as u8, first.hold, 0]);
    Ok(data)
}
