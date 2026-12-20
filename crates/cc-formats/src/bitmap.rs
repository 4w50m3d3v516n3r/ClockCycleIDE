//! Pictures of other programs: the C64's paint programs, PETSCII screens, raw bytes, and photos
//! that are converted first. And pictures for sharing, as PNG.

use cc_assets::picture::{Mode, Picture};
use cc_vic::bitmap::{self, Bytes, CELLS, DOTS_BYTES};
use cc_vic::convert::Photo;
use cc_vic::fli;
use cc_vic::{Color, Palette};
use serde::{Deserialize, Serialize};

use crate::kind;

/// Files of the C64. They are known by their length, as the SDK knows them; the extension only says
/// which kind is meant.
pub const C64: [&str; 12] = ["koa", "kla", "art", "ocp", "dd", "ddl", "ami", "bml", "fli", "afl", "bin", "pet"];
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
    /// Amica Paint, multicolour: Koala's bytes, packed.
    Amica,
    /// FLI Graph 2.2, 17474 bytes: what the SDK's `fx::Fli` takes.
    FliGraph,
    /// AFLI-editor 2.0, 16386 bytes: the SDK's `fx::Fli` takes it, too.
    Afli,
    /// The bitmap, the screen and the colour RAM, each in a file of its own, without a load address. FLI: 8 screens in
    /// one file, and the backgrounds of the lines. Characters: the set instead of the bitmap, and their colours with
    /// the background and the shared ones at the end.
    Raw,
    /// PETSCII: 1000 codes, 1000 colours, the border and the background.
    Petscii,
    /// PETSCII as Rust: the codes and the colours as tables for a program of the SDK.
    PetsciiRust,
    /// A C64 program that shows the picture: LOAD and RUN.
    Viewer,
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
            Format::Amica => "ami",
            Format::FliGraph => "bml",
            Format::Afli => "afl",
            Format::Raw | Format::Petscii => "bin",
            Format::PetsciiRust => "rs",
            Format::Viewer => "prg",
            Format::Png => "png",
        }
    }

    /// Which pictures it can hold.
    pub fn fits(self, mode: Mode) -> bool {
        match self {
            Format::Koala | Format::AdvancedArtStudio | Format::Amica => mode == Mode::Multicolor,
            Format::ArtStudio | Format::Doodle => mode == Mode::Hires,
            Format::FliGraph => mode == Mode::Fli,
            Format::Afli => mode == Mode::Afli,
            Format::Raw => mode != Mode::Petscii,
            Format::Petscii | Format::PetsciiRust => mode == Mode::Petscii,
            Format::Viewer | Format::Png => true,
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
    if k == "ami" {
        return amica(data).map(Found::Picture);
    }
    if let Some(p) = c64(data) {
        return Ok(Found::Picture(p));
    }
    if C64.contains(&k.as_str()) {
        return Err(cc_lang::t!(
            "a file with {} bytes isn't a picture I know. Koala has 10003, Advanced Art Studio 10018, Art Studio 9009, Doodle 9218, FLI Graph 17474, AFLI 16386, a PETSCII screen 2002",
            data.len()
        ));
    }
    Err(cc_lang::t!("these files can be read: {}, {}", C64.join(", "), PHOTOS.join(", ")))
}

/// Amica Paint: Koala's 10001 bytes after the load address, in runs: `$C2 count byte` is `count` times `byte`, every
/// other byte stands for itself. A run of 0 ends the file.
const AMICA_RUN: u8 = 0xC2;
const AMICA_LOAD: [u8; 2] = [0x00, 0x40];
const KOALA: usize = 10001;

fn amica(d: &[u8]) -> Result<Picture, String> {
    let mut out = Vec::with_capacity(KOALA);
    let mut i = 2;
    while out.len() < KOALA {
        match d.get(i..) {
            Some([AMICA_RUN, 0, ..]) => break,
            Some([AMICA_RUN, n, b, ..]) => {
                out.extend(std::iter::repeat_n(*b, *n as usize));
                i += 3;
            }
            Some([b, ..]) => {
                out.push(*b);
                i += 1;
            }
            _ => break,
        }
    }
    if out.len() < KOALA {
        return Err(cc_lang::t!("this Amica Paint file ends after {} of the picture's {KOALA} bytes", out.len()));
    }
    out.truncate(KOALA);
    c64(&[&[0x00, 0x60][..], &out, &[0, 0]].concat()[..10003]).ok_or_else(|| cc_lang::t!("this Amica Paint file can't be read"))
}

fn amica_file(koala: &[u8]) -> Vec<u8> {
    let mut f = AMICA_LOAD.to_vec();
    let mut i = 0;
    let data = &koala[2..];
    while i < data.len() {
        let b = data[i];
        let n = data[i..].iter().take(255).take_while(|&&x| x == b).count();
        if n > 3 || b == AMICA_RUN {
            f.extend([AMICA_RUN, n as u8, b]);
        } else {
            f.extend(std::iter::repeat_n(b, n));
        }
        i += n;
    }
    f.extend([AMICA_RUN, 0]);
    f
}

/// A picture of one of the C64's paint programs, known by its length.
fn c64(d: &[u8]) -> Option<Picture> {
    if let Some((kind, b)) = fli::read_file(d) {
        let mode = if kind == fli::Kind::Fli { Mode::Fli } else { Mode::Afli };
        let mut p = Picture::new(mode);
        if mode == Mode::Fli {
            p.backgrounds = b.backgrounds.clone();
        }
        p.dots = fli::decode(kind, &b);
        return Some(p);
    }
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
            backgrounds: vec![],
            shared: vec![],
            layers: vec![],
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
            backgrounds: vec![],
            shared: vec![],
            layers: vec![],
        }),
        _ => None,
    }
}

fn photo(data: &[u8]) -> Result<Found, String> {
    let img = image::load_from_memory(data).map_err(|e| cc_lang::t!("this picture can't be read: {e}"))?;
    let img = if img.width() > PHOTO_SIDE || img.height() > PHOTO_SIDE { img.thumbnail(PHOTO_SIDE, PHOTO_SIDE) } else { img };
    let rgba = img.to_rgba8();
    let (width, height) = (rgba.width() as usize, rgba.height() as usize);
    if width == 0 || height == 0 {
        return Err(cc_lang::t!("this picture has no dots"));
    }
    // What is transparent becomes black.
    let rgb = rgba.pixels().flat_map(|p| [0, 1, 2].map(|i| (p[i] as u32 * p[3] as u32 / 255) as u8)).collect();
    Ok(Found::Photo { width, height, rgb })
}

/// The file's bytes. Raw gives three files: `(ending of the name, bytes)`.
pub fn write(p: &Picture, f: Format, palette: &Palette, characters: Option<&[u8]>) -> Result<Vec<(&'static str, Vec<u8>)>, String> {
    if !f.fits(p.mode) {
        return Err(cc_lang::t!("a {:?} picture can't be saved as {f:?}", p.mode));
    }
    let bytes = || {
        bitmap::encode(p.mode.bitmap().expect("fits() said so"), p.background as u8, &p.dots)
            .map_err(|bad| cc_lang::t!("{} fields have more colors than the C64 can show there: Picture > Fix Colors makes them right", bad.len()))
    };
    let fli_bytes = |kind| {
        fli::encode(kind, &p.backgrounds, &p.dots)
            .map_err(|bad| cc_lang::t!("{} pieces of lines have colors that the C64 can't show there: Picture > Fix Colors makes them right", bad.len()))
    };
    let char_bytes = || {
        p.char_bytes()
            .map_err(|bad| cc_lang::t!("{} fields have colors or shapes that the C64 can't show there: Picture > Fix Colors makes them right", bad.len()))
    };
    let file = || match p.mode.fli() {
        Some(kind) => fli_bytes(kind).map(|b| fli::file(kind, &b)),
        None => p.c64_file().map_err(|_| bytes().err().unwrap_or_default()),
    };
    let (bg, border) = (p.background as u8, p.border as u8);
    Ok(match f {
        Format::Koala | Format::ArtStudio | Format::FliGraph | Format::Afli => vec![("", file()?)],
        Format::Amica => vec![("", amica_file(&file()?))],
        Format::AdvancedArtStudio => {
            let b = bytes()?;
            vec![("", [&[0x00, 0x20][..], &b.bitmap, &b.screen, &[border, bg], &[0; 14], &b.colors].concat())]
        }
        Format::Doodle => {
            let b = bytes()?;
            vec![("", [&[0x00, 0x5C][..], &b.screen, &[0; 24], &b.bitmap, &[0; 192]].concat())]
        }
        Format::Raw if p.mode.chars().is_some() => {
            let e = char_bytes()?;
            let colors = [&e.colors[..], &[bg], &p.shared].concat();
            vec![("-set", e.set), ("-screen", e.screen), ("-colors", colors)]
        }
        Format::Raw if p.mode.fli().is_some() => {
            let kind = p.mode.fli().expect("checked");
            let b = fli_bytes(kind)?;
            let mut all = vec![("-bitmap", b.bitmap), ("-screens", b.screens.concat())];
            if kind == fli::Kind::Fli {
                all.push(("-colors", b.colors));
                all.push(("-backgrounds", b.backgrounds));
            }
            all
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
        Format::PetsciiRust => vec![("", petscii_rust(p).into_bytes())],
        Format::Viewer => {
            use crate::viewer::{Data, program};
            let bytes = match p.mode.fli() {
                _ if p.mode == Mode::Petscii => (p.colors.clone(), vec![p.dots.clone()], vec![]),
                _ if p.mode.chars().is_some() => {
                    let e = char_bytes()?;
                    (e.colors, vec![e.screen], e.set)
                }
                Some(kind) => {
                    let b = fli_bytes(kind)?;
                    (b.colors, b.screens, b.bitmap)
                }
                None => {
                    let b = bytes()?;
                    (b.colors, vec![b.screen], b.bitmap)
                }
            };
            vec![("", program(p, &Data { colors: &bytes.0, screens: &bytes.1, bitmap: &bytes.2 })?)]
        }
        Format::Png => vec![("", png(p, palette, characters)?)],
    })
}

/// 320 x 200 dots: red, green and blue for each. PETSCII needs the character set: 4096 bytes, both halves.
pub fn render(p: &Picture, palette: &Palette, characters: Option<&[u8]>) -> Result<Vec<u8>, String> {
    let rgb = |c: u8| palette[c as usize & 15];
    Ok(match p.mode {
        Mode::Petscii => {
            let set =
                characters.filter(|c| c.len() >= 4096).ok_or_else(|| cc_lang::t!("the C64's characters are missing: VICE has them, see Tools > Setup"))?;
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
        // The eye sees the two pictures as one: each dot the mean of their light. The second is a dot further right.
        Mode::Ifli => {
            let light = |c: u8| rgb(c).map(|v| (v as f32 / 255.0).powf(2.2));
            (0..200)
                .flat_map(|y| (0..320).map(move |x| (x, y)))
                .flat_map(|(x, y)| {
                    let a = p.dots[y * 160 + x / 2];
                    let b = if x == 0 { p.backgrounds[y] } else { p.dots[32000 + y * 160 + (x - 1) / 2] };
                    let (a, b) = (light(a), light(b));
                    [0, 1, 2].map(|i| (((a[i] + b[i]) / 2.0).powf(1.0 / 2.2) * 255.0).round() as u8)
                })
                .collect()
        }
        mode => {
            let wide = mode.wide();
            let w = mode.width();
            (0..200).flat_map(|y| (0..320).map(move |x| (x, y))).flat_map(|(x, y)| rgb(p.dots[y * w + x / wide])).collect()
        }
    })
}

/// PETSCII for a program of the SDK: the tables and the colours, ready for `c64::screen` and `c64::color_ram`.
fn petscii_rust(p: &Picture) -> String {
    let table = |name: &str, what: &str, bytes: &[u8]| {
        let rows: Vec<String> = bytes.chunks(40).map(|r| format!("    {},", r.iter().map(|b| format!("0x{b:02X}")).collect::<Vec<_>>().join(", "))).collect();
        format!("/// {what}, row by row, 40 in each.\npub static {name}: [u8; {}] = [\n{}\n];\n", bytes.len(), rows.join("\n"))
    };
    format!(
        "// A PETSCII picture from ClockCycleIDE.\n\nuse c64::Color;\n\n{}\n{}\npub const BACKGROUND: Color = Color::{:?};\npub const BORDER: Color = Color::{:?};\n/// The set with small letters and capitals; else the one with capitals and graphics.\npub const LOWER: bool = {};\n",
        table("CODES", "The screen codes", &p.dots),
        table("COLORS", "The colour of each character", &p.colors),
        p.background,
        p.border,
        p.lower
    )
}

fn png(p: &Picture, palette: &Palette, characters: Option<&[u8]>) -> Result<Vec<u8>, String> {
    png_of(320, 200, &render(p, palette, characters)?)
}

/// A part of a picture: `area` is its left, top, right and bottom dot (PETSCII: character). PNG has these dots;
/// the C64's bytes are those of the fields that they touch, row by row, each field's 8 bytes of the bitmap together.
pub fn write_part(p: &Picture, f: Format, palette: &Palette, characters: Option<&[u8]>, area: [usize; 4]) -> Result<Vec<(&'static str, Vec<u8>)>, String> {
    let (w, h) = (p.mode.width(), p.mode.height());
    let [x0, y0, x1, y1] = area;
    let (x1, y1) = (x1.min(w - 1), y1.min(h - 1));
    if x0 > x1 || y0 > y1 {
        return Err(cc_lang::t!("the selection is empty"));
    }
    // In the screen's dots, 320 x 200, the right and bottom ones not with it.
    let (dw, dh) = (320 / w, 200 / h);
    let (sx0, sy0, sx1, sy1) = (x0 * dw, y0 * dh, (x1 + 1) * dw, (y1 + 1) * dh);
    let (c0, r0, c1, r1) = (sx0 / 8, sy0 / 8, (sx1 - 1) / 8, (sy1 - 1) / 8);
    let fields = |v: &[u8], each: usize| -> Vec<u8> {
        (r0..=r1).flat_map(|r| (c0..=c1).map(move |c| (r * 40 + c) * each)).flat_map(|i| v[i..i + each].to_vec()).collect()
    };
    let (bg, border) = (p.background as u8, p.border as u8);
    Ok(match f {
        Format::Png => {
            let rgb = render(p, palette, characters)?;
            let part: Vec<u8> = (sy0..sy1).flat_map(|y| rgb[(y * 320 + sx0) * 3..(y * 320 + sx1) * 3].to_vec()).collect();
            vec![("", png_of(sx1 - sx0, sy1 - sy0, &part)?)]
        }
        Format::Petscii if p.mode == Mode::Petscii => vec![("", [fields(&p.dots, 1), fields(&p.colors, 1), vec![border, bg]].concat())],
        Format::Raw if p.mode.bitmap().is_some() => {
            let b = bitmap::encode(p.mode.bitmap().expect("checked"), bg, &p.dots)
                .map_err(|bad| cc_lang::t!("{} fields have more colors than the C64 can show there: Picture > Fix Colors makes them right", bad.len()))?;
            let mut all = vec![("-bitmap", fields(&b.bitmap, 8)), ("-screen", fields(&b.screen, 1))];
            if p.mode == Mode::Multicolor {
                all.push(("-colors", [fields(&b.colors, 1), vec![bg]].concat()));
            }
            all
        }
        _ => return Err(cc_lang::t!("a part of a {:?} picture can be saved as PNG only", p.mode)),
    })
}

/// RGB, three bytes a dot, as a PNG file.
fn png_of(width: usize, height: usize, rgb: &[u8]) -> Result<Vec<u8>, String> {
    let mut file = vec![];
    let no = |e: png::EncodingError| e.to_string();
    let mut e = png::Encoder::new(&mut file, width as u32, height as u32);
    e.set_color(png::ColorType::Rgb);
    e.set_depth(png::BitDepth::Eight);
    let mut out = e.write_header().map_err(no)?;
    out.write_image_data(rgb).map_err(no)?;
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
        if let Some(kind) = mode.fli() {
            return fli_sample(kind);
        }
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

    /// Every line with colours of its own: from bytes that follow a pattern.
    fn fli_sample(kind: fli::Kind) -> Picture {
        let n = |i: usize, k: usize| ((i * k + i / 7) % 256) as u8;
        let fli = kind == fli::Kind::Fli;
        let b = fli::Bytes {
            bitmap: (0..DOTS_BYTES).map(|i| n(i, 37)).collect(),
            screens: (0..8).map(|s| (0..CELLS).map(|i| n(i + s * 1000, 11)).collect()).collect(),
            colors: (0..CELLS).map(|i| if fli { n(i, 5) & 15 } else { 0 }).collect(),
            backgrounds: (0..200).map(|y| if fli { (y % 16) as u8 } else { 0 }).collect(),
        };
        let mut p = Picture::new(if fli { Mode::Fli } else { Mode::Afli });
        if fli {
            p.backgrounds = b.backgrounds.clone();
        }
        p.dots = fli::decode(kind, &b);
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
            (Mode::Fli, Format::FliGraph, 17474),
            (Mode::Afli, Format::Afli, 16386),
            (Mode::Multicolor, Format::Amica, 0),
        ] {
            let p = sample(mode);
            let files = write(&p, format, &COLODORE, None).unwrap();
            let data = &files[0].1;
            if len > 0 {
                assert_eq!(data.len(), len, "{format:?}");
            }
            let mut back = read_picture(&format!("x.{}", format.extension()), data);
            assert_eq!(back.dots, p.dots, "{format:?}");
            assert_eq!(back.colors, p.colors);
            // Koala, Amica, Doodle and FLI don't keep the border; hires has no background.
            if matches!(format, Format::Koala | Format::Doodle | Format::Amica | Format::FliGraph | Format::Afli) {
                back.border = p.border;
            }
            if matches!(mode, Mode::Hires | Mode::Fli | Mode::Afli) {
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
    fn a_part_of_a_picture() {
        let p = sample(Mode::Multicolor);
        let whole = write(&p, Format::Raw, &COLODORE, None).unwrap();
        // The dots 4 to 9 of the lines 3 to 8: the fields 1 and 2 of the rows 0 and 1.
        let part = write_part(&p, Format::Raw, &COLODORE, None, [4, 3, 9, 8]).unwrap();
        let fields = |v: &[u8], each: usize| [1, 2, 41, 42].iter().flat_map(|f| v[f * each..(f + 1) * each].to_vec()).collect::<Vec<u8>>();
        assert_eq!(part[0], ("-bitmap", fields(&whole[0].1, 8)));
        assert_eq!(part[1], ("-screen", fields(&whole[1].1, 1)));
        assert_eq!(part[2], ("-colors", [fields(&whole[2].1, 1), vec![p.background as u8]].concat()));
        // PNG: just these dots, twice as wide on the screen.
        let png = write_part(&p, Format::Png, &COLODORE, None, [4, 3, 9, 8]).unwrap();
        assert_eq!(png[0].1[16..24], [0, 0, 0, 12, 0, 0, 0, 6]);
        let petscii = sample(Mode::Petscii);
        let codes = write_part(&petscii, Format::Petscii, &COLODORE, None, [39, 24, 39, 24]).unwrap();
        assert_eq!(codes[0].1, [petscii.dots[999], petscii.colors[999], Color::Cyan as u8, petscii.background as u8]);
        assert!(write_part(&sample(Mode::Fli), Format::Raw, &COLODORE, None, [0, 0, 3, 7]).unwrap_err().contains("PNG"));
        assert!(write_part(&p, Format::Png, &COLODORE, None, [5, 5, 4, 4]).is_err());
    }

    #[test]
    fn amica_packs() {
        // Runs of more than 3 bytes, and every $C2, become `$C2 count byte`; the end is `$C2 0`.
        let mut koala = vec![0x00, 0x60];
        koala.extend([1, 1, 1, 2, 2, 2, 2, 2, 0xC2, 3]);
        koala.resize(10003, 0);
        let f = amica_file(&koala);
        assert_eq!(&f[..12], &[0x00, 0x40, 1, 1, 1, 0xC2, 5, 2, 0xC2, 1, 0xC2, 3]);
        assert_eq!(&f[f.len() - 2..], &[0xC2, 0]);
        // 9991 zeros: 39 runs of 255 and one of 46.
        assert_eq!(f.len(), 12 + 40 * 3 + 2);
        let back = amica(&f).unwrap();
        assert_eq!(back.background, Color::Black);
        assert!(amica(&f[..20]).unwrap_err().contains("ends after"));
        // A run over 255 bytes, or one that goes past the end, is cut.
        let long = [&[0x00, 0x40][..], &[0xC2, 255, 7].repeat(40)].concat();
        assert!(amica(&long).is_ok());
    }

    #[test]
    fn fli_raw_and_rust() {
        let p = sample(Mode::Fli);
        let raw = write(&p, Format::Raw, &COLODORE, None).unwrap();
        assert_eq!(
            raw.iter().map(|(n, b)| (*n, b.len())).collect::<Vec<_>>(),
            [("-bitmap", 8000), ("-screens", 8000), ("-colors", 1000), ("-backgrounds", 200)]
        );
        assert_eq!(raw[3].1, p.backgrounds);
        let raw = write(&sample(Mode::Afli), Format::Raw, &COLODORE, None).unwrap();
        assert_eq!(raw.len(), 2);
        // A wrong piece stops the file.
        let mut bad = p.clone();
        bad.dots[50 * 160 + 20..][..4].copy_from_slice(&[1, 3, 4, 5]);
        assert!(write(&bad, Format::FliGraph, &COLODORE, None).unwrap_err().contains("pieces of lines"));
        assert!(write(&p, Format::Koala, &COLODORE, None).is_err());

        let mut t = sample(Mode::Petscii);
        t.lower = true;
        let rust = String::from_utf8(write(&t, Format::PetsciiRust, &COLODORE, None).unwrap().remove(0).1).unwrap();
        assert!(rust.contains("pub static CODES: [u8; 1000] = [\n    0x00, 0x07, 0x0E,"), "{rust}");
        assert!(rust.contains("pub const BACKGROUND: Color = Color::Blue;\npub const BORDER: Color = Color::Cyan;\n"));
        assert!(rust.contains("pub const LOWER: bool = true;"));
        assert_eq!(rust.matches("\n    0x").count(), 50);
    }

    #[test]
    fn programs_that_show_pictures() {
        // A BASIC line with SYS 2061, the viewer, then the data from $3C00: up to the bitmap's end, or the codes'.
        for (mode, end) in [(Mode::Multicolor, 0x7F40), (Mode::Hires, 0x7F40), (Mode::Fli, 0x7F40), (Mode::Afli, 0x7F40), (Mode::Petscii, 0x43E8)] {
            let prg = write(&sample(mode), Format::Viewer, &COLODORE, None).unwrap().remove(0).1;
            assert_eq!(&prg[..13], &[0x01, 0x08, 0x0B, 0x08, 0x0A, 0x00, 0x9E, b'2', b'0', b'6', b'1', 0, 0], "{mode:?}");
            assert_eq!(0x0801 + prg.len() - 2, end, "{mode:?}");
        }
        let p = sample(Mode::Petscii);
        let prg = write(&p, Format::Viewer, &COLODORE, None).unwrap().remove(0).1;
        let at = |a: usize| 2 + a - 0x0801;
        assert_eq!(&prg[at(0x4000)..at(0x43E8)], &p.dots[..]);
        assert_eq!(&prg[at(0x3C00)..at(0x3FE8)], &p.colors[..]);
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
