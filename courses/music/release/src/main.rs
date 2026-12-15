//! Notes that end: change it as the lesson asks, then Build > Check Exercise.
#![no_std]
#![no_main]

use c64::prelude::*;
use sid::VoiceControl;

c64::main!(start);

fn start() {
    screen::clear();
    println!("A short note on voice 3");
    sid::set_volume(15);
    sid::set_envelope(Voice::V3, 0, 9, 15, 0);
    sid::start_note(Voice::V3, 7000, VoiceControl::SAWTOOTH);
    loop {}
}
