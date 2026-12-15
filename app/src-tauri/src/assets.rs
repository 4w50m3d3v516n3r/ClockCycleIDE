//! Sprites and maps: new files, what other programs have made, the Rust code, and changes in the
//! program that runs.

use std::path::PathBuf;

use cc_assets::edit::{Change, difference};
use cc_assets::sheet::Sheet;
use cc_assets::world::World;
use cc_assets::{generate, live};
use cc_debug::Pieces;
use cc_project::{files, write_safely};
use cc_proto::Built;
use cc_vice::monitor::bank;
use tauri::AppHandle;

use crate::commands::{R, S, host, project, text};

/// A file without sprites.
#[tauri::command(async)]
pub fn assets_new(s: S, path: String) -> R<()> {
    let p = files::inside(&project(&s)?, &path).map_err(text)?;
    files::check_name(&p.file_name().unwrap_or_default().to_string_lossy()).map_err(text)?;
    if p.exists() {
        return Err(format!("{path} is there already"));
    }
    let first = if path.ends_with(generate::TILES) { World::default().write() } else { Sheet::default().write() };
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

/// Where everything is in the C64's memory.
#[tauri::command(async)]
pub fn memory_plan(app: AppHandle, s: S, built: Built) -> R<cc_plan::Plan> {
    let elf = host(&app, &s)?.to_local(&built.elf);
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
