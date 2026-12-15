//! The tracker's sound: songs play in the emulator (`cc-audio`), notes come from a MIDI keyboard.

use std::sync::Mutex;

use cc_assets::song::Song;
use cc_audio::{Audio, Command, Midi, MidiNote, Status};
use tauri::ipc::Channel;

use crate::commands::{R, S, text};

/// The sound starts with the first note: an IDE that only edits code keeps the device free.
#[derive(Default)]
pub struct Music {
    audio: Mutex<Option<Audio>>,
    /// The song the engine has, as text, and from where it plays.
    loaded: Mutex<Option<(String, Option<[usize; 3]>)>>,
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
    fn load(&self, song: &str, from: Option<[usize; 3]>) -> R<()> {
        let mut loaded = self.loaded.lock().unwrap();
        if loaded.as_ref().is_some_and(|(t, f)| t == song && *f == from) {
            return Ok(());
        }
        let s = Song::read(song).map_err(|p| format!("line {}: {}", p.line, p.text))?;
        let compiled = s.compile(from)?;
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
pub fn music_play(s: S, song: String, tune: u8, from: Option<[usize; 3]>) -> R<()> {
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

/// A file that other players play: PSID, with the player and the song.
#[tauri::command(async)]
pub fn music_export(song: String, file: std::path::PathBuf, title: String, author: String) -> R<()> {
    let s = Song::read(&song).map_err(|p| format!("line {}: {}", p.line, p.text))?;
    let bytes = s.psid(&title, &author)?;
    cc_project::write_safely(&file, &bytes).map_err(text)
}
