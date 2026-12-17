//! The tracker's sound: songs play in the emulator (`cc-audio`), notes come from a MIDI keyboard.

use std::sync::Mutex;

use std::path::{Path, PathBuf};

use cc_assets::song::Song;
use cc_audio::{Audio, Command, Midi, MidiNote, Status};
use cc_sid::analyse::Analysis;
use cc_sid::file::SidFile;
use serde::Serialize;
use tauri::ipc::Channel;

use crate::commands::{R, S, text};

/// The sound starts with the first note: an IDE that only edits code keeps the device free.
#[derive(Default)]
pub struct Music {
    audio: Mutex<Option<Audio>>,
    /// The song the engine has, as text, and from where it plays.
    loaded: Mutex<Option<(String, Option<Vec<usize>>)>>,
    midi: Mutex<Option<Midi>>,
}

impl Music {
    fn with<T>(&self, f: impl FnOnce(&Audio) -> T) -> R<T> {
        let mut a = self.audio.lock().unwrap();
        if a.is_none() {
            // Tests run where somebody works: they hear nothing.
            *a = Some(if std::env::var_os("CLOCKCYCLE_SILENT").is_some() { Audio::silent()? } else { Audio::start()? });
        }
        Ok(f(a.as_ref().unwrap()))
    }

    /// The song goes to the engine if it changed; what plays stops then.
    fn load(&self, song: &str, from: Option<Vec<usize>>) -> R<()> {
        let mut loaded = self.loaded.lock().unwrap();
        if loaded.as_ref().is_some_and(|(t, f)| t == song && *f == from) {
            return Ok(());
        }
        let s = Song::read(song).map_err(|p| format!("line {}: {}", p.line, p.text))?;
        let compiled = s.compile(from.as_deref())?;
        self.with(|a| a.send(Command::Load { song: Box::new(compiled), model: s.model, video: s.video }))?;
        *loaded = Some((song.to_string(), from));
        Ok(())
    }

    pub fn stop(&self) {
        *self.midi.lock().unwrap() = None;
        *self.audio.lock().unwrap() = None;
    }
}

/// Plays a tune from 0, from the beginning or from these entries of its voices' orderlists.
#[tauri::command(async)]
pub fn music_play(s: S, song: String, tune: u8, from: Option<Vec<usize>>) -> R<()> {
    // Once more from the beginning, also when nothing changed.
    *s.music.loaded.lock().unwrap() = None;
    s.music.load(&song, from)?;
    s.music.with(|a| a.send(Command::Play(tune)))
}

#[tauri::command(async)]
pub fn music_stop(s: S) -> R<()> {
    if s.music.audio.lock().unwrap().is_some() {
        s.music.with(|a| a.send(Command::Stop))?;
    }
    Ok(())
}

/// A note to try an instrument, on a voice from 0. While a tune plays, its song stays.
#[tauri::command(async)]
pub fn music_jam(s: S, song: String, note: u8, instrument: u8, voice: u8) -> R<()> {
    let playing = s.music.audio.lock().unwrap().as_ref().is_some_and(|a| a.status().tune.is_some());
    if !playing {
        s.music.load(&song, None)?;
    }
    s.music.with(|a| a.send(Command::Jam { note, instrument, voice }))
}

#[tauri::command(async)]
pub fn music_release(s: S) -> R<()> {
    s.music.with(|a| a.send(Command::Release))
}

/// A sound effect from 1, as the game plays it.
#[tauri::command(async)]
pub fn music_effect(s: S, song: String, effect: u8) -> R<()> {
    let playing = s.music.audio.lock().unwrap().as_ref().is_some_and(|a| a.status().tune.is_some());
    if !playing {
        s.music.load(&song, None)?;
    }
    s.music.with(|a| a.send(Command::Effect(effect)))
}

/// Voices to silence: 1, 2 and 4.
#[tauri::command(async)]
pub fn music_mute(s: S, voices: u8) -> R<()> {
    s.music.with(|a| a.send(Command::Mute(voices)))
}

/// What is heard now. Nothing before the first note.
#[tauri::command]
pub fn music_status(s: S) -> Status {
    s.music.audio.lock().unwrap().as_ref().map(Audio::status).unwrap_or_default()
}

#[tauri::command(async)]
pub fn midi_inputs() -> R<Vec<String>> {
    cc_audio::midi_inputs()
}

/// Notes of this input go to the window; None closes it.
#[tauri::command(async)]
pub fn midi_open(s: S, name: Option<String>, on: Channel<MidiNote>) -> R<()> {
    let mut midi = s.music.midi.lock().unwrap();
    *midi = None;
    if let Some(name) = name {
        *midi = Some(Midi::open(&name, move |n| {
            let _ = on.send(n);
        })?);
    }
    Ok(())
}

fn read_song(song: &str) -> R<Song> {
    Song::read(song).map_err(|p| format!("line {}: {}", p.line, p.text))
}

fn extension(file: &Path) -> String {
    file.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()
}

/// The song as another file, by its extension: `.sid` (PSID), `.prg` (a program that plays it), `.wav` (a tune's sound,
/// until it begins again), `.sng` (GoatTracker 2). What didn't come over is given back.
#[tauri::command(async)]
pub fn music_export(song: String, file: PathBuf, tune: Option<u8>) -> R<Vec<String>> {
    let s = read_song(&song)?;
    let (bytes, report) = match extension(&file).as_str() {
        "sid" => (s.psid()?, vec![]),
        "prg" => (s.prg()?, vec![]),
        "wav" => {
            let samples = cc_audio::render_song(s.compile(None)?, s.model, s.video, tune.unwrap_or(0), 10 * 60)?;
            (cc_audio::wav(&samples, cc_audio::RATE), vec![])
        }
        "sng" => cc_formats::goattracker::export(&s)?,
        e => return Err(cc_lang::t!("the tracker can't write .{e} files")),
    };
    cc_project::write_safely(&file, &bytes).map_err(text)?;
    Ok(report)
}

#[derive(Serialize)]
pub struct Imported {
    text: String,
    report: Vec<String>,
}

/// Another tracker's song as the text of ours, and what didn't come over.
#[tauri::command(async)]
pub fn music_import(file: PathBuf) -> R<Imported> {
    let bytes = std::fs::read(&file).map_err(text)?;
    let i = match extension(&file).as_str() {
        "sng" => cc_formats::goattracker::import(&bytes)?,
        "sf2" => cc_formats::sidfactory::import(&bytes)?,
        "ct" => cc_formats::cheesecutter::import(&bytes)?,
        e => return Err(cc_lang::t!("the tracker can't read .{e} files")),
    };
    Ok(Imported { text: i.song.write(), report: i.report })
}

/// A SID file's header, for the window.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SidShown {
    rsid: bool,
    version: u16,
    name: String,
    author: String,
    released: String,
    load: u16,
    end: u32,
    init: u16,
    play: u16,
    tunes: u16,
    /// From 0.
    start: u16,
    /// PAL, NTSC or both; 6581, 8580 or both; None: not known.
    video: Option<cc_sid::Video>,
    model: Option<cc_sid::Model>,
    /// For each tune: CIA timer instead of the picture.
    timer: Vec<bool>,
    second_sid: u16,
    third_sid: u16,
    /// Why it can't play here.
    problem: Option<String>,
}

/// A SID file, or a song of SID Factory II or CheeseCutter with its own player, which plays as a SID file would.
fn read_sid(file: &Path) -> R<SidFile> {
    let bytes = std::fs::read(file).map_err(text)?;
    let name = file.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    if extension(file) == "ct" {
        use cc_formats::cheesecutter::{Ct, INIT, LOAD, PLAY};
        let ct = Ct::read(&bytes)?;
        return Ok(SidFile {
            rsid: false,
            version: 2,
            load: LOAD,
            init: INIT,
            play: PLAY,
            songs: 1,
            start: 1,
            speed: 0,
            name: if ct.title.is_empty() { name } else { ct.title.clone() },
            author: ct.author.clone(),
            released: if ct.released.is_empty() { "CheeseCutter".into() } else { ct.released.clone() },
            flags: SidFile::flags_for(
                if ct.video == cc_assets::song::Video::Pal { cc_sid::Video::Pal } else { cc_sid::Video::Ntsc },
                if ct.model == cc_assets::song::Model::Mos6581 { cc_sid::Model::Mos6581 } else { cc_sid::Model::Mos8580 },
            ),
            start_page: 0,
            pages: 0,
            second_sid: 0,
            third_sid: 0,
            data: ct.program(),
        });
    }
    if extension(file) != "sf2" {
        return SidFile::read(&bytes);
    }
    let sf = cc_formats::sidfactory::Sf2::read(&bytes)?;
    Ok(SidFile {
        rsid: false,
        version: 2,
        load: sf.load,
        init: sf.init,
        play: sf.update,
        songs: 1,
        start: 1,
        speed: 0,
        name,
        author: String::new(),
        released: format!("SID Factory II, driver {}", sf.driver),
        flags: 0,
        start_page: 0,
        pages: 0,
        second_sid: 0,
        third_sid: 0,
        data: sf.program().to_vec(),
    })
}

#[tauri::command(async)]
pub fn sid_read(file: PathBuf) -> R<SidShown> {
    let f = read_sid(&file)?;
    let problem = if f.mus() {
        Some(cc_lang::t!("this SID file is for Compute!'s Sidplayer, which isn't here"))
    } else if f.basic() {
        Some(cc_lang::t!("this tune needs C64 BASIC, which isn't here"))
    } else {
        None
    };
    let address = |b: u8| if b == 0 { 0 } else { 0xD000 | (b as u16) << 4 };
    Ok(SidShown {
        rsid: f.rsid,
        version: f.version,
        name: f.name.clone(),
        author: f.author.clone(),
        released: f.released.clone(),
        load: f.load,
        end: f.end(),
        init: f.init,
        play: f.play,
        tunes: f.songs,
        start: f.start.saturating_sub(1),
        video: f.video(),
        model: f.model(),
        timer: (1..=f.songs.min(256)).map(|n| f.timer(n)).collect(),
        second_sid: address(f.second_sid),
        third_sid: address(f.third_sid),
        problem,
    })
}

/// Plays a tune (from 0) of a SID file. The tracker's song is loaded again when it plays next.
#[tauri::command(async)]
pub fn sid_play(s: S, file: PathBuf, tune: u8) -> R<()> {
    let f = read_sid(&file)?;
    *s.music.loaded.lock().unwrap() = None;
    s.music.with(|a| {
        a.send(Command::LoadSid(Box::new(f)));
        a.send(Command::Play(tune));
    })
}

/// What the tune's player does in its first `seconds`.
#[tauri::command(async)]
pub fn sid_analyse(file: PathBuf, tune: u8, seconds: u32) -> R<Analysis> {
    cc_sid::analyse::analyse_sid(&read_sid(&file)?, tune, seconds.min(600))
}

/// A tune of a SID file as a WAV file.
#[tauri::command(async)]
pub fn sid_export(file: PathBuf, tune: u8, seconds: u32, to: PathBuf) -> R<()> {
    let samples = cc_audio::render_sid(read_sid(&file)?, tune, seconds.clamp(1, 30 * 60))?;
    cc_project::write_safely(&to, &cc_audio::wav(&samples, cc_audio::RATE)).map_err(text)
}
