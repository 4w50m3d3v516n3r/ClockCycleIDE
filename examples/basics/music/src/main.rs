//! Music and sound effects from the tracker: the tune plays, and keys 1, 2 and 3 play a coin, a jump
//! and a crash on top of it.
//!
//! The SID has three voices. The tune plays all three; an effect takes voice 3 while it sounds, and a
//! bar shows how loud voice 3 is. README.md has the drawings.
#![no_std]
#![no_main]

// The IDE writes src/assets.rs from the files in assets/: here music.song.ron.
// Open assets/music.song.ron to change the tune and the effects in the tracker.
mod assets;

// The tune TITLE and the three effects of that file, by the names they have in the tracker.
use assets::music::{BOOM, COIN, JUMP, TITLE};
use c64::prelude::*;

c64::main!(start);

/// The text screen's memory: one byte for each of the 40 x 25 places.
const SCREEN: u16 = 0x0400;
/// The row of the bar: 16 of 0 to 24.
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
    // Two rows above the bar, from column 1.
    screen::move_to(1, BAR_ROW - 2);
    print!("Voice 3, as loud as it is now:");

    // The player and the song go to $A000; the player runs 50 times a second by itself, in an
    // interrupt, while this program goes on.
    TITLE.play();
    // Once at the start, so that the bar shows something before you press a key.
    BOOM.play();
    loop {
        // Once per picture: 50 times a second.
        vic::wait_frames(1);
        // A key from the keyboard's buffer, or None. An effect cuts off one that plays only with the
        // same or a higher priority: the coin and the jump have 1, the crash 2.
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
            // The place of column 4 + i in the bar's row: row * 40 + column.
            let place = screen::cell(4 + i, BAR_ROW);
            // 160 is a full square (a reversed space), b' ' an empty place.
            mem::ram_write(SCREEN + place, if i < loud { 160 } else { b' ' });
            // Green for the first 20 squares, yellow up to 28, red for the loudest.
            color_ram::write(place, if i < 20 { Color::Green } else if i < 28 { Color::Yellow } else { Color::Red });
        }
    }
}
