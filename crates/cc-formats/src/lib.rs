//! Files of other programs. Reading gives sprites that fit into a sheet, or a sentence that
//! says why not; nothing is left out in silence.

pub mod bitmap;
pub mod cheesecutter;
pub mod goattracker;
mod picture;
mod raw;
pub mod sidfactory;
mod spritepad;
pub mod tiles;
pub mod viewer;

use cc_assets::sheet::{Frame, Sheet, Sprite};
use cc_assets::{free_name, to_name};
use cc_vic::Color;
use cc_vic::sprite::Shape;

/// A sprite shows one of so many frames: its number is a byte.
const FRAMES: usize = 256;

/// What files can have. `.prg` is `.bin` with the address it belongs to.
pub const EXTENSIONS: [&str; 4] = ["png", "spd", "bin", "prg"];

/// What a file has, before it goes into a sheet.
#[derive(Debug, Default, PartialEq)]
struct Found {
    sprites: Vec<Sprite>,
    /// Background and the two shared colours, if the file says something about them.
    shared: Option<[Color; 3]>,
}

fn kind(file: &str) -> String {
    file.rsplit_once('.').map(|(_, e)| e.to_lowercase()).unwrap_or_default()
}

/// Puts the sprites of a file behind the sprite with the number `after`. Answers with the number
/// of the first new one.
/// A picture of colour numbers as a PNG file, `width` dots wide.
pub fn colours_png(width: u32, dots: &[u8], palette: &cc_vic::Palette) -> Result<Vec<u8>, String> {
    let height = dots.len() as u32 / width.max(1);
    let mut out = vec![];
    let mut e = png::Encoder::new(&mut out, width, height);
    e.set_color(png::ColorType::Rgb);
    let mut w = e.write_header().map_err(|e| e.to_string())?;
    let data: Vec<u8> = dots[..(width * height) as usize].iter().flat_map(|c| palette[(c & 15) as usize]).collect();
    w.write_image_data(&data).map_err(|e| e.to_string())?;
    drop(w);
    Ok(out)
}

pub fn import(sheet: &mut Sheet, after: usize, file: &str, data: &[u8]) -> Result<usize, String> {
    let found = match kind(file).as_str() {
        "png" => picture::read(data, sheet)?,
        "spd" => spritepad::read(data)?,
        "bin" | "prg" => raw::read(data)?,
        _ => return Err(cc_lang::t!("these files can be read: {}", EXTENSIONS.join(", "))),
    };
    if let Some(s) = found.sprites.iter().find(|s| s.frames.len() > FRAMES) {
        return Err(cc_lang::t!("a sprite can have {FRAMES} frames, and here are {}", s.frames.len()));
    }
    if let Some([background, a, b]) = found.shared {
        let multi = |all: &[Sprite]| all.iter().any(|s| s.multicolor);
        if !multi(&sheet.sprites) {
            (sheet.multicolor0, sheet.multicolor1) = (a, b);
        } else if multi(&found.sprites) && [a, b] != [sheet.multicolor0, sheet.multicolor1] {
            return Err(cc_lang::t!(
                "its shared colors are {} and {}, those here are {} and {}. All multicolor sprites of a file have the same ones: use a new file for them",
                a.name(),
                b.name(),
                sheet.multicolor0.name(),
                sheet.multicolor1.name()
            ));
        }
        if sheet.sprites.is_empty() {
            sheet.background = background;
        }
    }
    let at = (after + 1).min(sheet.sprites.len());
    let name = to_name(file.rsplit(['/', '\\']).next().unwrap_or(file).rsplit_once('.').map_or(file, |(n, _)| n));
    let several = found.sprites.len() > 1;
    for (i, mut s) in found.sprites.into_iter().enumerate() {
        let name = if several { format!("{name}_{}", i + 1) } else { name.clone() };
        s.name = free_name(&name, sheet.sprites.iter().map(|s| s.name.as_str()));
        sheet.sprites.insert(at + i, s);
    }
    Ok(at)
}

/// One sprite as the file that its name asks for. SpritePad's has all sprites.
pub fn export(sheet: &Sheet, sprite: usize, file: &str) -> Result<Vec<u8>, String> {
    let s = sheet.sprites.get(sprite).ok_or_else(|| cc_lang::t!("there is no sprite"))?;
    match kind(file).as_str() {
        "png" => picture::write(sheet, s),
        "spd" => spritepad::write(sheet),
        "bin" => Ok(raw::write(s)),
        _ => Err(cc_lang::t!("these files can be written: png, spd, bin")),
    }
}

/// The byte behind the 63 of a shape: its colour, and whether it is multicolour.
fn attributes(color: Color, multicolor: bool) -> u8 {
    color as u8 | u8::from(multicolor) << 7
}

fn sprite(color: Color, multicolor: bool, shapes: impl IntoIterator<Item = Shape>) -> Sprite {
    let mut s = Sprite::new(String::new());
    s.color = color;
    s.multicolor = multicolor;
    s.frames = shapes.into_iter().map(|shape| Frame { shape, ..Frame::default() }).collect();
    s
}

/// All shapes of a sprite with their attributes: its frames, then those of its overlay.
fn blocks(s: &Sprite) -> Vec<u8> {
    let mut all = vec![];
    for f in &s.frames {
        all.extend(f.shape);
        all.push(attributes(s.color, s.multicolor));
    }
    if let Some(c) = s.overlay {
        for f in &s.frames {
            all.extend(f.overlay);
            all.push(attributes(c, false));
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shape(n: u8) -> Shape {
        std::array::from_fn(|i| (i as u8).wrapping_mul(n).wrapping_add(n))
    }

    fn sheet() -> Sheet {
        let mut run = sprite(Color::Green, true, [shape(3), shape(5), shape(7)]);
        run.name = "RUN".into();
        let mut ball = sprite(Color::Yellow, false, [shape(11)]);
        ball.name = "BALL".into();
        Sheet { background: Color::Blue, multicolor0: Color::Cyan, multicolor1: Color::Orange, sprites: vec![run, ball], ..Sheet::default() }
    }

    #[test]
    fn there_and_back() {
        let s = sheet();
        for kind in ["png", "bin"] {
            for (i, old) in s.sprites.iter().enumerate() {
                let data = export(&s, i, &format!("x.{kind}")).unwrap();
                let mut new = s.clone();
                assert_eq!(import(&mut new, i, &format!("C:\\my files\\Ro ck.{kind}"), &data), Ok(i + 1), "{kind}");
                let got = &new.sprites[i + 1];
                assert_eq!(got.name, "RO_CK");
                assert_eq!((got.color, got.multicolor, &got.frames), (old.color, old.multicolor, &old.frames), "{kind}");
            }
        }
        let mut new = Sheet::default();
        assert_eq!(import(&mut new, 0, "a.spd", &export(&s, 0, "a.spd").unwrap()), Ok(0));
        assert_eq!([new.background, new.multicolor0, new.multicolor1], [Color::Blue, Color::Cyan, Color::Orange]);
        assert_eq!(new.sprites.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["A_1", "A_2"]);
        assert_eq!(new.sprites[0].frames, s.sprites[0].frames);
        assert_eq!((new.sprites[1].color, &new.sprites[1].frames), (Color::Yellow, &s.sprites[1].frames));
    }

    #[test]
    fn an_empty_sheet_takes_the_colors_of_a_picture() {
        let s = sheet();
        let mut new = Sheet::default();
        import(&mut new, 0, "run.png", &export(&s, 0, "run.png").unwrap()).unwrap();
        // Which color is the shared one can't be seen in a picture. It looks the same.
        assert_eq!(export(&new, 0, "x.png").map(|p| picture::pixels(&p).unwrap()), export(&s, 0, "x.png").map(|p| picture::pixels(&p).unwrap()));
    }

    #[test]
    fn shared_colors_of_others_stay() {
        let s = sheet();
        let data = export(&s, 0, "a.spd").unwrap();
        let mut other = Sheet { multicolor0: Color::Red, ..sheet() };
        let before = other.clone();
        assert!(import(&mut other, 0, "a.spd", &data).unwrap_err().contains("Cyan and Orange, those here are Red"));
        assert_eq!(other, before);
    }

    #[test]
    fn other_files() {
        let mut s = Sheet::default();
        for (name, data, says) in [
            ("a.gif", &b"GIF89a"[..], "can be read"),
            ("a.bin", &[0; 65], "64 bytes"),
            ("a.bin", &[], "64 bytes"),
            ("a.png", b"nothing", "PNG"),
            ("a.spd", b"SPD\x05", "version 5"),
            ("a.spd", b"CTM\x05", "SpritePad"),
            ("a.spd", b"SPD\x01\x03\x00\x00\x00\x00", "ends too early"),
        ] {
            let e = import(&mut s, 0, name, data).unwrap_err();
            assert!(e.contains(says), "{name}: {e}");
        }
        assert_eq!(s, Sheet::default());
        assert!(import(&mut s, 0, "a.bin", &[0; 257 * 64]).unwrap_err().contains("257"));
    }
}
