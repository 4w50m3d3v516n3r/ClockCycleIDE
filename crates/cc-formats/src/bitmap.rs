//! Pictures of other programs: the C64's paint programs, PETSCII screens, raw bytes, and photos
//! that are converted first. And pictures for sharing, as PNG.

use cc_assets::picture::{Mode, Picture};
use cc_vic::bitmap::{self, Bytes, CELLS, DOTS_BYTES};
use cc_vic::convert::Photo;
use cc_vic::{Color, Palette};
use serde::{Deserialize, Serialize};

use crate::kind;

/// Files of the C64. They are known by their length, as the SDK knows them; the extension only says
/// which kind is meant.
pub const C64: [&str; 9] = ["koa", "kla", "art", "ocp", "dd", "ddl", "bin", "pet", "prg"];
/// Photos and other pictures: they are converted.
pub const PHOTOS: [&str; 7] = ["png", "jpg", "jpeg", "gif", "bmp", "webp", "tga"];
/// The longest side a photo keeps before it is converted: more doesn't make the C64's 320 dots better.
const PHOTO_SIDE: u32 = 1600;

/// What a picture can be written as.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Format {
    /// Koala Painter, multicolour, 10003 bytes.
    Koala,
    /// Advanced Art Studio, multicolour, 10018 bytes.
    AdvancedArtStudio,
    /// Art Studio, hires, 9009 bytes.
    ArtStudio,
    /// Doodle, hires, 9218 bytes.
    Doodle,
    /// The bitmap, the screen and the colour RAM, each in a file of its own, without a load address.
    Raw,
    /// PETSCII: 1000 codes, 1000 colours, the border and the background.
    Petscii,
    /// For sharing: 320 x 200 dots.
    Png,
}

impl Format {
    pub fn extension(self) -> &'static str {
        match self {
            Format::Koala => "koa",
            Format::AdvancedArtStudio => "ocp",
            Format::ArtStudio => "art",
            Format::Doodle => "dd",
            Format::Raw | Format::Petscii => "bin",
            Format::Png => "png",
        }
    }

    /// Which pictures it can hold.
    pub fn fits(self, mode: Mode) -> bool {
        match self {
            Format::Koala | Format::AdvancedArtStudio => mode == Mode::Multicolor,
            Format::ArtStudio | Format::Doodle => mode == Mode::Hires,
            Format::Raw => mode != Mode::Petscii,
            Format::Petscii => mode == Mode::Petscii,
            Format::Png => true,
        }
    }
}

/// What a file holds: a picture as it is, or a photo that must be converted.
#[derive(Debug)]
pub enum Found {
    Picture(Picture),
    Photo { width: usize, height: usize, rgb: Vec<u8> },
}

/// Reads a file of another program.
pub fn read(file: &str, data: &[u8]) -> Result<Found, String> {
    let k = kind(file);
    if PHOTOS.contains(&k.as_str()) {
        return photo(data);
    }
    if let Some(p) = c64(data) {
        return Ok(Found::Picture(p));
    }
    if C64.contains(&k.as_str()) {
        return Err(format!(
            "a file with {} bytes isn't a picture I know. Koala has 10003, Advanced Art Studio 10018, Art Studio 9009, Doodle 9218, a PETSCII screen 2002",
            data.len()
        ));
    }
    Err(format!("these files can be read: {}, {}", C64.join(", "), PHOTOS.join(", ")))
}

/// A picture of one of the C64's paint programs, known by its length.
fn c64(d: &[u8]) -> Option<Picture> {
    let part = |at: usize, len: usize| d.get(at..at + len).map(<[u8]>::to_vec);
    let byte = |at: usize| d.get(at).copied().unwrap_or(0) & 15;
    let picture = |mode: Mode, background: u8, border: u8, b: Bytes| {
        let m = mode.bitmap()?;
        Some(Picture {
            mode,
            background: Color::from_nibble(background),
            border: Color::from_nibble(border),
            lower: false,
            dots: bitmap::decode(m, background, &b),
            colors: vec![],
        })
    };
    let hires = |dots: usize, screen: usize, border: u8| {
        let b = Bytes { bitmap: part(dots, DOTS_BYTES)?, screen: part(screen, CELLS)?, colors: vec![] };
        // Hires has no background; the colour of the 0 bits of the first field stands for it.
        picture(Mode::Hires, b.screen[0] & 15, border, b)
    };
    match d.len() {
        10003 | 10006 => {
            let b = Bytes { bitmap: part(2, DOTS_BYTES)?, screen: part(8002, CELLS)?, colors: part(9002, CELLS)? };
            picture(Mode::Multicolor, byte(10002), 0, b)
        }
        10018 => {
            let b = Bytes { bitmap: part(2, DOTS_BYTES)?, screen: part(8002, CELLS)?, colors: part(9018, CELLS)? };
            picture(Mode::Multicolor, byte(9003), byte(9002), b)
        }
        9002 | 9003 | 9009 => hires(2, 8002, if d.len() > 9002 { byte(9002) } else { 0 }),
        9026 | 9217 | 9218 | 9346 => hires(1026, 2, 0),
        2000 | 2002 => Some(Picture {
            mode: Mode::Petscii,
            background: Color::from_nibble(byte(2001)),
            border: Color::from_nibble(byte(2000)),
            lower: false,
            dots: part(0, CELLS)?,
            colors: part(CELLS, CELLS)?.into_iter().map(|c| c & 15).collect(),
        }),
        _ => None,
    }
}

fn photo(data: &[u8]) -> Result<Found, String> {
    let img = image::load_from_memory(data).map_err(|e| format!("this picture can't be read: {e}"))?;
    let img = if img.width() > PHOTO_SIDE || img.height() > PHOTO_SIDE { img.thumbnail(PHOTO_SIDE, PHOTO_SIDE) } else { img };
    let rgba = img.to_rgba8();
    let (width, height) = (rgba.width() as usize, rgba.height() as usize);
    if width == 0 || height == 0 {
        return Err("this picture has no dots".into());
    }
    // What is transparent becomes black.
    let rgb = rgba.pixels().flat_map(|p| [0, 1, 2].map(|i| (p[i] as u32 * p[3] as u32 / 255) as u8)).collect();
    Ok(Found::Photo { width, height, rgb })
}

/// The file's bytes. Raw gives three files: `(ending of the name, bytes)`.
pub fn write(p: &Picture, f: Format, palette: &Palette, characters: Option<&[u8]>) -> Result<Vec<(&'static str, Vec<u8>)>, String> {
    if !f.fits(p.mode) {
        return Err(format!("a {:?} picture can't be saved as {f:?}", p.mode));
    }
    let bytes = || {
        bitmap::encode(p.mode.bitmap().expect("fits() said so"), p.background as u8, &p.dots)
            .map_err(|bad| format!("{} fields have more colors than the C64 can show there: Picture > Fix Colors makes them right", bad.len()))
    };
    let (bg, border) = (p.background as u8, p.border as u8);
    Ok(match f {
        Format::Koala => vec![("", p.c64_file().map_err(|_| bytes().err().unwrap_or_default())?)],
        Format::ArtStudio => vec![("", p.c64_file().map_err(|_| bytes().err().unwrap_or_default())?)],
        Format::AdvancedArtStudio => {
            let b = bytes()?;
            vec![("", [&[0x00, 0x20][..], &b.bitmap, &b.screen, &[border, bg], &[0; 14], &b.colors].concat())]
        }
        Format::Doodle => {
            let b = bytes()?;
            vec![("", [&[0x00, 0x5C][..], &b.screen, &[0; 24], &b.bitmap, &[0; 192]].concat())]
        }
        Format::Raw => {
            let b = bytes()?;
            let mut all = vec![("-bitmap", b.bitmap), ("-screen", b.screen)];
            if p.mode == Mode::Multicolor {
                all.push(("-colors", [b.colors, vec![bg]].concat()));
            }
            all
        }
        Format::Petscii => vec![("", [&p.dots[..], &p.colors, &[border, bg]].concat())],
        Format::Png => vec![("", png(p, palette, characters)?)],
    })
}

/// 320 x 200 dots: red, green and blue for each. PETSCII needs the character set: 4096 bytes, both halves.
pub fn render(p: &Picture, palette: &Palette, characters: Option<&[u8]>) -> Result<Vec<u8>, String> {
    let rgb = |c: u8| palette[c as usize & 15];
    Ok(match p.mode {
        Mode::Petscii => {
            let set = characters.filter(|c| c.len() >= 4096).ok_or("the C64's characters are missing: VICE has them, see Tools > Setup")?;
            let half = if p.lower { 2048 } else { 0 };
            let mut out = Vec::with_capacity(320 * 200 * 3);
            for y in 0..200 {
                for x in 0..320 {
                    let cell = y / 8 * 40 + x / 8;
                    let code = p.dots[cell] as usize;
                    let row = set[half + (code & 127) * 8 + y % 8] ^ if code >= 128 { 0xFF } else { 0 };
                    let on = row >> (7 - x % 8) & 1 == 1;
                    out.extend(rgb(if on { p.colors[cell] } else { p.background as u8 }));
                }
            }
            out
        }
        mode => {
            let wide = mode.wide();
            let w = mode.width();
            (0..200).flat_map(|y| (0..320).map(move |x| (x, y))).flat_map(|(x, y)| rgb(p.dots[y * w + x / wide])).collect()
        }
    })
}

fn png(p: &Picture, palette: &Palette, characters: Option<&[u8]>) -> Result<Vec<u8>, String> {
    let rgb = render(p, palette, characters)?;
    let mut file = vec![];
    let no = |e: png::EncodingError| e.to_string();
    let mut e = png::Encoder::new(&mut file, 320, 200);
    e.set_color(png::ColorType::Rgb);
    e.set_depth(png::BitDepth::Eight);
    let mut out = e.write_header().map_err(no)?;
    out.write_image_data(&rgb).map_err(no)?;
    out.finish().map_err(no)?;
    Ok(file)
}

/// A picture as a photo, to convert it into another mode.
pub fn as_photo(p: &Picture, palette: &Palette, characters: Option<&[u8]>) -> Result<(usize, usize, Vec<u8>), String> {
    Ok((320, 200, render(p, palette, characters)?))
}

/// Borrowed for the converter.
pub fn photo_of(width: usize, height: usize, rgb: &[u8]) -> Photo<'_> {
    Photo { width, height, rgb }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cc_vic::COLODORE;

    fn sample(mode: Mode) -> Picture {
        let mut p = Picture::new(mode);
        let w = mode.width();
        p.border = Color::Cyan;
        p.background = if mode == Mode::Hires { Color::Black } else { Color::Blue };
        for (i, d) in p.dots.iter_mut().enumerate() {
            *d = match mode {
                Mode::Petscii => (i * 7 % 256) as u8,
                // Each field has its own colours, as many as it may.
                _ => {
                    let (x, y) = (i % w, i / w);
                    let cell = mode.bitmap().unwrap().cell(x, y) as u8;
                    let own = [cell % 16, (cell / 3 + 5) % 16, (cell / 7 + 9) % 16, p.background as u8];
                    own[(x + y * 3) % if mode == Mode::Hires { 2 } else { 4 }]
                }
            };
        }
        p.colors.iter_mut().enumerate().for_each(|(i, c)| *c = (i % 16) as u8);
        p
    }

    fn read_picture(name: &str, data: &[u8]) -> Picture {
        match read(name, data) {
            Ok(Found::Picture(p)) => p,
            Ok(Found::Photo { .. }) => panic!("a photo"),
            Err(e) => panic!("{e}"),
        }
    }

    #[test]
    fn there_and_back() {
        for (mode, format, len) in [
            (Mode::Multicolor, Format::Koala, 10003),
            (Mode::Multicolor, Format::AdvancedArtStudio, 10018),
            (Mode::Hires, Format::ArtStudio, 9009),
            (Mode::Hires, Format::Doodle, 9218),
            (Mode::Petscii, Format::Petscii, 2002),
        ] {
            let p = sample(mode);
            let files = write(&p, format, &COLODORE, None).unwrap();
            let data = &files[0].1;
            assert_eq!(data.len(), len, "{format:?}");
            let mut back = read_picture(&format!("x.{}", format.extension()), data);
            assert_eq!(back.dots, p.dots, "{format:?}");
            assert_eq!(back.colors, p.colors);
            // Koala and Doodle don't keep the border; hires has no background.
            if matches!(format, Format::Koala | Format::Doodle) {
                back.border = p.border;
            }
            if mode == Mode::Hires {
                back.background = p.background;
            }
            assert_eq!(back, p, "{format:?}");
            // Written again, the bytes are the same.
            assert_eq!(&write(&back, format, &COLODORE, None).unwrap()[0].1, data, "{format:?}");
        }
    }

    #[test]
    fn what_goes_where() {
        let p = sample(Mode::Multicolor);
        let koala = &write(&p, Format::Koala, &COLODORE, None).unwrap()[0].1;
        let aas = &write(&p, Format::AdvancedArtStudio, &COLODORE, None).unwrap()[0].1;
        // The same bitmap and screen; the colour RAM and the background elsewhere.
        assert_eq!(koala[..9002], aas[..9002].iter().enumerate().map(|(i, b)| if i == 1 { 0x60 } else { *b }).collect::<Vec<_>>());
        assert_eq!((koala[10002], aas[9002], aas[9003]), (6, 3, 6));
        assert_eq!(koala[9002..10002], aas[9018..]);
        let raw = write(&p, Format::Raw, &COLODORE, None).unwrap();
        assert_eq!(raw.iter().map(|(n, b)| (*n, b.len())).collect::<Vec<_>>(), [("-bitmap", 8000), ("-screen", 1000), ("-colors", 1001)]);
        assert!(write(&p, Format::ArtStudio, &COLODORE, None).is_err());
        let mut bad = p.clone();
        bad.dots[..4].copy_from_slice(&[1, 2, 3, 4]);
        assert!(write(&bad, Format::Koala, &COLODORE, None).unwrap_err().contains("Fix Colors"));
        assert!(read("x.koa", &[0; 10]).unwrap_err().contains("10 bytes"));
        assert!(read("x.doc", &[0; 10]).unwrap_err().contains("can be read"));
    }

    #[test]
    fn pictures_for_sharing() {
        let p = sample(Mode::Multicolor);
        let rgb = render(&p, &COLODORE, None).unwrap();
        // Multicolour dots are twice as wide.
        assert_eq!((rgb.len(), &rgb[..3], &rgb[3..6]), (320 * 200 * 3, &COLODORE[p.dots[0] as usize][..], &COLODORE[p.dots[0] as usize][..]));
        let png = write(&p, Format::Png, &COLODORE, None).unwrap().remove(0).1;
        let Found::Photo { width, height, rgb: back } = read("x.png", &png).unwrap() else { panic!() };
        assert_eq!((width, height, back), (320, 200, rgb));
        // PETSCII needs the characters; character 1 is full here, 129 empty.
        let mut set = vec![0; 4096];
        set[8..16].fill(0xFF);
        let mut t = Picture::new(Mode::Petscii);
        t.dots[0] = 1;
        t.dots[1] = 129;
        t.colors[1] = 2;
        assert!(render(&t, &COLODORE, None).is_err());
        let rgb = render(&t, &COLODORE, Some(&set)).unwrap();
        assert_eq!((&rgb[..3], &rgb[8 * 3..9 * 3], &rgb[16 * 3..17 * 3]), (&COLODORE[14][..], &COLODORE[6][..], &COLODORE[6][..]));
    }
}
