//! Notes from a MIDI keyboard.

use midir::{Ignore, MidiInput, MidiInputConnection};
use serde::Serialize;

/// A key went down (with how hard, 1 to 127) or up (0).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct MidiNote {
    /// MIDI's numbers: 60 is middle C, C-4 in the tracker; the tracker's note is this minus 12.
    pub key: u8,
    pub velocity: u8,
}

impl MidiNote {
    /// From a message, if it is one about a key.
    pub fn from_message(m: &[u8]) -> Option<MidiNote> {
        match *m {
            [s, key, velocity] if s & 0xF0 == 0x90 => Some(MidiNote { key, velocity }),
            [s, key, _] if s & 0xF0 == 0x80 => Some(MidiNote { key, velocity: 0 }),
            _ => None,
        }
    }

    /// The tracker's note, C-0 to B-7.
    pub fn note(&self) -> Option<u8> {
        self.key.checked_sub(12).filter(|n| *n < cc_assets::song::NOTES)
    }
}

/// The names of the MIDI inputs.
pub fn midi_inputs() -> Result<Vec<String>, String> {
    let input = MidiInput::new("ClockCycleIDE").map_err(|e| e.to_string())?;
    Ok(input.ports().iter().filter_map(|p| input.port_name(p).ok()).collect())
}

/// An open input; closes when dropped.
pub struct Midi {
    _connection: MidiInputConnection<()>,
    pub name: String,
}

impl Midi {
    pub fn open(name: &str, mut notes: impl FnMut(MidiNote) + Send + 'static) -> Result<Midi, String> {
        let mut input = MidiInput::new("ClockCycleIDE").map_err(|e| e.to_string())?;
        input.ignore(Ignore::All);
        let port = input
            .ports()
            .into_iter()
            .find(|p| input.port_name(p).is_ok_and(|n| n == name))
            .ok_or_else(|| cc_lang::t!("there is no MIDI input \"{name}\" any more"))?;
        let connection = input
            .connect(
                &port,
                "ClockCycleIDE",
                move |_, message, _| {
                    if let Some(n) = MidiNote::from_message(message) {
                        notes(n);
                    }
                },
                (),
            )
            .map_err(|e| e.to_string())?;
        Ok(Midi { _connection: connection, name: name.into() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages() {
        assert_eq!(MidiNote::from_message(&[0x90, 60, 100]), Some(MidiNote { key: 60, velocity: 100 }));
        assert_eq!(MidiNote::from_message(&[0x93, 60, 0]), Some(MidiNote { key: 60, velocity: 0 }));
        assert_eq!(MidiNote::from_message(&[0x80, 61, 64]), Some(MidiNote { key: 61, velocity: 0 }));
        assert_eq!(MidiNote::from_message(&[0xB0, 7, 100]), None);
        assert_eq!(MidiNote { key: 60, velocity: 1 }.note(), Some(48));
        assert_eq!(MidiNote { key: 5, velocity: 1 }.note(), None);
    }
}
