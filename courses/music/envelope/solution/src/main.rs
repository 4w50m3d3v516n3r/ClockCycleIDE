//! The SID's voices: a note that stays loud.
#![no_std]
#![no_main]

use c64::prelude::*;
use sid::VoiceControl;

c64::main!(start);

fn start() {
    screen::clear();
    println!("A note on voice 3");
    sid::set_volume(15);
    // Attack, decay, sustain, release: it stays loud, like an organ.
    sid::set_envelope(Voice::V3, 0, 9, 15, 0);
    sid::start_note(Voice::V3, 7000, VoiceControl::SAWTOOTH);
    // The note is held for ever.
    loop {}
}
