//! Music and sound effects from the tracker: the tune plays, and keys 1, 2 and 3 play a coin, a jump
//! and a crash on top of it.
#![no_std]
#![no_main]

// The IDE writes src/assets.rs from the files in assets/: here music.song.ron.
mod assets;

use assets::music::{BOOM, COIN, JUMP, TITLE};
use c64::prelude::*;

c64::main!(start);

const SCREEN: u16 = 0x0400;
const BAR_ROW: u8 = 16;

fn start() {
    vic::BORDER.write(Color::Black);
    vic::BACKGROUND0.write(Color::Black);
    screen::set_text_color(Color::LightGreen);
    screen::clear();
    println!();
    println!(" The tune from the tracker plays.");
    println!();
    println!(" 1  coin");
    println!(" 2  jump");
    println!(" 3  crash");
    println!();
    println!(" The effects take voice 3 while they");
    println!(" sound; then the tune has it back.");
    screen::move_to(1, BAR_ROW - 2);
    print!("Voice 3, as loud as it is now:");

    // The player and the song go to $A000; the player runs 50 times a second by itself.
    TITLE.play();
    // Once at the start, so that the bar shows something before you press a key.
    BOOM.play();
    loop {
        vic::wait_frames(1);
        match keyboard::key() {
            Some(Key::Char('1')) => COIN.play(),
            Some(Key::Char('2')) => JUMP.play(),
            Some(Key::Char('3')) => BOOM.play(),
            _ => {}
        }
        // A bar as long as voice 3 is loud: 0 to 255 becomes 0 to 31 squares. Its envelope is the
        // only one the SID lets the processor read.
        let loud = sid::ENV3.read() / 8;
        for i in 0..32u8 {
            let place = screen::cell(4 + i, BAR_ROW);
            mem::ram_write(SCREEN + place, if i < loud { 160 } else { b' ' });
            color_ram::write(place, if i < 20 { Color::Green } else if i < 28 { Color::Yellow } else { Color::Red });
        }
    }
}
