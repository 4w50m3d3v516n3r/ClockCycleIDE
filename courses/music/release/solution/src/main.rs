//! Notes that end: half a second, then it fades out.
#![no_std]
#![no_main]

use c64::prelude::*;
use sid::VoiceControl;

c64::main!(start);

fn start() {
    screen::clear();
    println!("A short note on voice 3");
    sid::set_volume(15);
    sid::set_envelope(Voice::V3, 0, 9, 15, 6);
    sid::start_note(Voice::V3, 7000, VoiceControl::SAWTOOTH);
    vic::wait_frames(25);
    sid::end_note(Voice::V3, VoiceControl::SAWTOOTH);
    loop {}
}
