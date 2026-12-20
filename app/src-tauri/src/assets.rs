//! Sprites and maps: new files, what other programs have made, the Rust code, and changes in the
//! program that runs.

use std::path::PathBuf;

use std::sync::atomic::Ordering;

use cc_assets::edit::{Change, difference};
use cc_assets::picture::{Mode, PaletteName, Picture};
use cc_assets::sheet::Sheet;
use cc_assets::world::World;
use cc_assets::{generate, live};
use cc_debug::Pieces;
use cc_project::{files, write_safely};
use cc_proto::Built;
use cc_vice::monitor::bank;

use crate::commands::{R, S, host, project, text};

/// A file without sprites.
#[tauri::command(async)]
pub fn assets_new(s: S, path: String) -> R<()> {
    let p = files::inside(&project(&s)?, &path).map_err(text)?;
    files::check_name(&p.file_name().unwrap_or_default().to_string_lossy()).map_err(text)?;
    if p.exists() {
        return Err(cc_lang::t!("{path} is there already"));
    }
    let first = if path.ends_with(generate::TILES) {
        World::default().write()
    } else if path.ends_with(generate::PICTURE) {
        Picture::new(Mode::Multicolor).write()
    } else if path.ends_with(generate::SONG) {
        cc_assets::song::Song::new().write()
    } else {
        Sheet::default().write()
    };
    write_safely(&p, first.as_bytes()).map_err(text)
}

/// For the language server: so it knows new sprites before the next build. Mistakes are told by
/// the build. true: the code has changed.
#[tauri::command(async)]
pub fn assets_generate(s: S) -> R<bool> {
    Ok(generate::update(&project(&s)?).unwrap_or(false))
}

fn sheet(t: &str) -> R<Sheet> {
    Sheet::read(t).map_err(text)
}

/// Sprites of another program. What changes in the text, and the number of the first new sprite.
#[tauri::command(async)]
pub fn sprites_import(contents: String, after: usize, file: PathBuf) -> R<(Option<Change>, usize)> {
    let mut all = sheet(&contents)?;
    let data = std::fs::read(&file).map_err(text)?;
    let first = cc_formats::import(&mut all, after, &file.to_string_lossy(), &data)?;
    Ok((difference(&contents, &all.write()), first))
}

#[tauri::command(async)]
pub fn sprites_export(contents: String, sprite: usize, file: PathBuf) -> R<()> {
    let data = cc_formats::export(&sheet(&contents)?, sprite, &file.to_string_lossy())?;
    write_safely(&file, &data).map_err(text)
}

/// Characters or a picture of another program, in a world of characters, tiles and maps: what
/// changes in the text.
#[tauri::command(async)]
pub fn tiles_import(contents: String, map: usize, file: PathBuf) -> R<Option<Change>> {
    let mut w = World::read(&contents).map_err(text)?;
    let data = std::fs::read(&file).map_err(text)?;
    cc_formats::tiles::import(&mut w, map, &file.to_string_lossy(), &data)?;
    Ok(difference(&contents, &w.write()))
}

#[tauri::command(async)]
pub fn tiles_export(contents: String, part: cc_formats::tiles::Part, map: usize, file: PathBuf) -> R<()> {
    let data = cc_formats::tiles::export(&World::read(&contents).map_err(text)?, part, map)?;
    write_safely(&file, &data).map_err(text)
}

/// A photo while it is being converted: red, green and blue for each dot.
pub struct Photo {
    width: usize,
    height: usize,
    rgb: Vec<u8>,
}

/// What a file of another program gave: the picture's new text, or a photo to convert.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Opened {
    Change(Option<Change>),
    Photo { width: usize, height: usize },
}

/// The C64's own characters, from VICE. None: VICE isn't there.
#[tauri::command(async)]
pub fn character_rom(s: S) -> Option<Vec<u8>> {
    cc_vice::find(s.config.get().vice.as_deref()).and_then(|v| cc_vice::characters(&v))
}

/// VICE's palettes for the C64; none without VICE.
#[tauri::command(async)]
pub fn vice_palettes(s: S) -> Vec<cc_vice::VicePalette> {
    cc_vice::find(s.config.get().vice.as_deref()).map(|v| cc_vice::palettes(&v)).unwrap_or_default()
}

fn characters(s: &S) -> Option<Vec<u8>> {
    let mut c = s.characters.lock().unwrap();
    if c.is_none() {
        *c = cc_vice::find(s.config.get().vice.as_deref()).and_then(|v| cc_vice::characters(&v));
    }
    c.clone()
}

fn keep_photo(s: &S, width: usize, height: usize, rgb: Vec<u8>) -> Opened {
    *s.photo.lock().unwrap() = Some(std::sync::Arc::new(Photo { width, height, rgb }));
    Opened::Photo { width, height }
}

/// A picture of another program in place of this one, or a photo, which the window converts next.
#[tauri::command(async)]
pub fn picture_open(s: S, contents: String, file: PathBuf) -> R<Opened> {
    let data = std::fs::read(&file).map_err(text)?;
    match cc_formats::bitmap::read(&file.to_string_lossy(), &data)? {
        cc_formats::bitmap::Found::Picture(p) => Ok(Opened::Change(difference(&contents, &p.write()))),
        cc_formats::bitmap::Found::Photo { width, height, rgb } => Ok(keep_photo(&s, width, height, rgb)),
    }
}

/// The picture itself becomes the photo: so it can be converted into another mode.
#[tauri::command(async)]
pub fn picture_as_photo(s: S, contents: String, palette: PaletteName) -> R<Opened> {
    let p = Picture::read(&contents).map_err(text)?;
    let (w, h, rgb) = cc_formats::bitmap::as_photo(&p, palette.colors(), characters(&s).as_deref())?;
    Ok(keep_photo(&s, w, h, rgb))
}

fn convert(s: &S, settings: &cc_vic::convert::Settings, palette: PaletteName, stop: &dyn Fn() -> bool) -> R<Option<cc_vic::convert::Converted>> {
    let photo = s.photo.lock().unwrap().clone().ok_or_else(|| cc_lang::t!("there is no photo to convert"))?;
    let chars = characters(s);
    if settings.target == cc_vic::convert::Target::Petscii && chars.is_none() {
        return Err(cc_lang::t!("PETSCII needs the C64's characters, and VICE has them: see Tools > Setup"));
    }
    let half = chars.as_ref().map(|c| if settings.lower { &c[2048..] } else { &c[..2048] });
    let p = cc_formats::bitmap::photo_of(photo.width, photo.height, &photo.rgb);
    Ok(cc_vic::convert::convert(&p, settings, palette.colors(), half, stop))
}

fn picture_of(c: cc_vic::convert::Converted, settings: &cc_vic::convert::Settings, border: cc_vic::Color) -> Picture {
    use cc_vic::convert::Converted;
    match c {
        Converted::Bitmap { mode, background, dots } => Picture {
            mode: if mode == cc_vic::bitmap::Mode::Hires { Mode::Hires } else { Mode::Multicolor },
            background: cc_vic::Color::from_nibble(background),
            border,
            lower: false,
            dots,
            colors: vec![],
            backgrounds: vec![],
            shared: vec![],
            layers: vec![],
        },
        Converted::Petscii { background, codes, colors } => Picture {
            mode: Mode::Petscii,
            background: cc_vic::Color::from_nibble(background),
            border,
            lower: settings.lower,
            dots: codes,
            colors,
            backgrounds: vec![],
            shared: vec![],
            layers: vec![],
        },
        // The converter has given the bug its colours already.
        Converted::Fli { kind, backgrounds, dots } => Picture {
            mode: if kind == cc_vic::fli::Kind::Fli { Mode::Fli } else { Mode::Afli },
            background: cc_vic::Color::Black,
            border,
            lower: false,
            dots,
            colors: vec![],
            backgrounds: if kind == cc_vic::fli::Kind::Fli { backgrounds } else { vec![] },
            shared: vec![],
            layers: vec![],
        },
        Converted::Ifli { backgrounds, dots } => Picture {
            mode: Mode::Ifli,
            background: cc_vic::Color::Black,
            border,
            lower: false,
            dots,
            colors: vec![],
            backgrounds,
            shared: vec![],
            layers: vec![],
        },
        Converted::Chars { kind, colors, dots } => Picture {
            mode: match kind {
                cc_vic::chars::Kind::Hires => Mode::Characters,
                cc_vic::chars::Kind::Multicolor => Mode::MulticolorCharacters,
                cc_vic::chars::Kind::Ecm => Mode::Ecm,
            },
            background: cc_vic::Color::from_nibble(colors[0]),
            border,
            lower: false,
            dots,
            colors: vec![],
            backgrounds: vec![],
            shared: colors[1..].to_vec(),
            layers: vec![],
        },
    }
}

/// How the photo looks with these settings, for the window to show. None: a newer question came
/// meanwhile, and this one was given up.
#[tauri::command(async)]
pub fn picture_convert(s: S, settings: cc_vic::convert::Settings, palette: PaletteName) -> R<Option<String>> {
    let mine = s.converting.fetch_add(1, Ordering::SeqCst) + 1;
    let stop = || s.converting.load(Ordering::SeqCst) != mine;
    let Some(c) = convert(&s, &settings, palette, &stop)? else { return Ok(None) };
    Ok(Some(picture_of(c, &settings, cc_vic::Color::Black).write()))
}

/// The converted photo in place of the picture: what changes in its text. The border stays.
#[tauri::command(async)]
pub fn picture_take(s: S, contents: String, settings: cc_vic::convert::Settings, palette: PaletteName) -> R<Option<Change>> {
    let old = Picture::read(&contents).map_err(text)?;
    let c = convert(&s, &settings, palette, &|| false)?.ok_or_else(|| cc_lang::t!("the conversion was stopped"))?;
    *s.photo.lock().unwrap() = None;
    Ok(difference(&contents, &picture_of(c, &settings, old.border).write()))
}

/// The photo, small enough for the window: width and height in two bytes each, then red, green, blue
/// and alpha for each dot.
#[tauri::command(async)]
pub fn picture_photo(s: S, width: usize, height: usize) -> R<tauri::ipc::Response> {
    let photo = s.photo.lock().unwrap().clone().ok_or_else(|| cc_lang::t!("there is no photo to convert"))?;
    Ok(tauri::ipc::Response::new(rgba(photo.width, photo.height, &photo.rgb, width, height)))
}

/// RGB at most `most_w` x `most_h`, smaller if needed: its width and height (2 bytes each), then RGBA.
fn rgba(width: usize, height: usize, rgb: &[u8], most_w: usize, most_h: usize) -> Vec<u8> {
    let k = (most_w as f32 / width as f32).min(most_h as f32 / height as f32).min(1.0);
    let (w, h) = (((width as f32 * k) as usize).max(1), ((height as f32 * k) as usize).max(1));
    let mut out = Vec::with_capacity(4 + w * h * 4);
    out.extend((w as u16).to_le_bytes());
    out.extend((h as u16).to_le_bytes());
    for y in 0..h {
        for x in 0..w {
            let (px, py) = ((x * width / w).min(width - 1), (y * height / h).min(height - 1));
            let at = (py * width + px) * 3;
            out.extend(&rgb[at..at + 3]);
            out.push(255);
        }
    }
    out
}

/// A picture to trace, under the drawing: a photo, or a picture of a C64 program. As `picture_photo` gives it,
/// at most 640 x 400. It stays in the window: nothing of it gets into the file.
#[tauri::command(async)]
pub fn picture_reference(s: S, file: PathBuf, palette: PaletteName) -> R<tauri::ipc::Response> {
    let data = std::fs::read(&file).map_err(text)?;
    let (w, h, rgb) = match cc_formats::bitmap::read(&file.to_string_lossy(), &data)? {
        cc_formats::bitmap::Found::Picture(p) => cc_formats::bitmap::as_photo(&p, palette.colors(), characters(&s).as_deref())?,
        cc_formats::bitmap::Found::Photo { width, height, rgb } => (width, height, rgb),
    };
    Ok(tauri::ipc::Response::new(rgba(w, h, &rgb, 640, 400)))
}

/// Stops a conversion that runs, and forgets the photo.
#[tauri::command(async)]
pub fn picture_forget(s: S) {
    s.converting.fetch_add(1, Ordering::SeqCst);
    *s.photo.lock().unwrap() = None;
}

/// Raw pictures are three files: `name-bitmap.bin`, `name-screen.bin`, `name-colors.bin`.
#[tauri::command(async)]
pub fn picture_export(s: S, contents: String, format: cc_formats::bitmap::Format, palette: PaletteName, file: PathBuf) -> R<()> {
    let p = Picture::read(&contents).map_err(text)?;
    write_files(&file, cc_formats::bitmap::write(&p, format, palette.colors(), characters(&s).as_deref())?)
}

/// A part of the picture: `area` is its left, top, right and bottom dot. PNG, or the C64's bytes of its fields.
#[tauri::command(async)]
pub fn picture_export_part(s: S, contents: String, format: cc_formats::bitmap::Format, palette: PaletteName, file: PathBuf, area: [usize; 4]) -> R<()> {
    let p = Picture::read(&contents).map_err(text)?;
    write_files(&file, cc_formats::bitmap::write_part(&p, format, palette.colors(), characters(&s).as_deref(), area)?)
}

/// Each file beside the chosen one, with its ending before the extension; "" is the chosen one.
fn write_files(file: &std::path::Path, files: Vec<(&str, Vec<u8>)>) -> R<()> {
    for (ending, bytes) in files {
        let path = if ending.is_empty() {
            file.to_path_buf()
        } else {
            let stem = file.file_stem().unwrap_or_default().to_string_lossy();
            file.with_file_name(format!("{stem}{ending}.{}", file.extension().unwrap_or_default().to_string_lossy()))
        };
        write_safely(&path, &bytes).map_err(text)?;
    }
    Ok(())
}

/// Where everything is in the C64's memory.
#[tauri::command(async)]
pub fn memory_plan(s: S, built: Built) -> R<cc_plan::Plan> {
    let elf = host(&s)?.to_local(&built.elf);
    let program = cc_dwarf::Program::load(&std::fs::read(elf).map_err(text)?, "").map_err(text)?;
    Ok(cc_plan::plan(&built.memory, cc_plan::Uses::of(&program)))
}

/// Puts changed shapes into the program that runs. How many have changed there? None: nothing
/// runs, or the number of frames is another one, so it must be built again.
#[tauri::command(async)]
pub fn assets_live(s: S) -> R<Option<usize>> {
    let Some(symbols) = s.running.lock().unwrap().clone() else { return Ok(None) };
    let new = generate::shapes(&project(&s)?);
    const CHIPS: std::ops::Range<usize> = 0xD000..0xE000;
    let pieces = move |ram: &[u8]| -> Option<Pieces> {
        let mut all = vec![];
        // Names that aren't there belong to sprites the program doesn't use.
        for x in symbols.iter().filter(|x| cc_plan::is_shapes(&x.name)) {
            let (_, shapes) = new.iter().find(|(n, _)| x.name.ends_with(n))?;
            let at = x.address as usize;
            let program = ram.get(at..at + x.size as usize)?;
            all.extend(live::patch(x.address as u16, program, shapes, CHIPS.start as u16, ram.get(CHIPS)?)?.into_iter().map(|(a, b)| (a, b.to_vec())));
        }
        Some(all)
    };
    // Each is there twice: in the program, which ends below the chips, and where the VIC sees it.
    let count = |all: Pieces| all.iter().filter(|p| usize::from(p.0) < CHIPS.start).count();
    let debugger = s.debugger.lock().unwrap().clone();
    if let Some(d) = debugger {
        return Ok(d.call(move |c| c.change_ram(pieces)).map_err(text)?.map(count));
    }
    let mut vice = s.vice.lock().unwrap();
    let Some(v) = vice.as_mut() else { return Ok(None) };
    if !v.is_running() {
        return Ok(None);
    }
    let mut m = v.monitor().map_err(text)?;
    let work = (|| {
        let all = pieces(&m.read_ram(0, u16::MAX)?);
        for (at, bytes) in all.iter().flatten() {
            m.write(bank::RAM, *at, bytes)?;
        }
        Ok::<_, cc_vice::Error>(all.map(count))
    })();
    // Also after a mistake: the C64 must go on.
    m.resume().map_err(text)?;
    work.map_err(text)
}
