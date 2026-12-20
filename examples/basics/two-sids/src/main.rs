//! Six voices on two SIDs, and a player that runs twice in each frame: the tune from the tracker plays voices 1
//! to 3 on the C64's SID and 4 to 6 on a second one at $D420, and a bar for each SID shows how loud its voice 3
//! is.
//!
//! Both are settings of the song in the tracker: Second SID ($D420) and Speed (twice a frame). README.md has
//! the drawings.
#![no_std]
#![no_main]

// The IDE writes src/assets.rs from the files in assets/: here music.song.ron.
mod assets;

use assets::music::TITLE;
use c64::prelude::*;
// A register that the processor may only read.
use c64::sys::reg::RO;

c64::main!(start);

/// The text screen's memory: one byte for each of the 40 x 25 places.
const SCREEN: u16 = 0x0400;
/// The second SID's voice 3 envelope: its $D41C, $20 higher. The SDK's `sid::ENV3` is the first SID's.
// SAFETY: a register that the processor may read; without a second SID it reads as the bus does.
const ENV6: RO<u8> = unsafe { RO::at(0xD43C) };

/// One raster entry below the picture, so that the SDK counts frames (irq::frames). It does nothing else.
extern "C" fn nothing() {}
static TICK: [Raster; 1] = [Raster::new(251, nothing)];

/// A bar in `row` as long as `loud` (0 to 255) is: 0 to 31 squares, from column 4.
fn bar(row: u8, loud: u8) {
    for i in 0..32u8 {
        let place = screen::cell(4 + i, row);
        // 160 is a full square (a reversed space), b' ' an empty place.
        mem::ram_write(SCREEN + place, if i < loud / 8 { 160 } else { b' ' });
        // Green for the first 20 squares, yellow up to 28, red for the loudest.
        color_ram::write(place, if i < 20 { Color::Green } else if i < 28 { Color::Yellow } else { Color::Red });
    }
}

fn start() {
    vic::BORDER.write(Color::Black);
    vic::BACKGROUND0.write(Color::Black);
    screen::set_text_color(Color::LightBlue);
    screen::clear();
    println!();
    println!(" Two SIDs: voices 1 to 3 on the C64's,");
    println!(" 4 to 6 on a second one at $D420.");
    println!();
    println!(" The player runs twice in each frame:");
    println!(" CIA 1's timer calls it, as its init");
    println!(" has set it.");
    screen::move_to(1, 10);
    print!("Voice 3, on the first SID:");
    screen::move_to(1, 14);
    print!("Voice 6, on the second SID:");

    // The player and the song go to $A000. The player's init sets CIA 1's timer A to half a frame, and the
    // SDK calls the player each time the timer runs out.
    TITLE.play();
    // From now on the SDK counts frames.
    irq::set_rasters(&TICK);
    // Both clocks now, to count from here: calls of the player, and frames.
    let (calls, frames) = (sound::music_time(), irq::frames());
    loop {
        vic::wait_frames(1);
        bar(12, sid::ENV3.read());
        bar(16, ENV6.read());
        // The music's clock counts the player's calls: twice as fast as the frames. After a second, print
        // how many calls came in a frame. `wrapping_sub`: both clocks start at 0 again after 65,535.
        let n = irq::frames().wrapping_sub(frames);
        if n >= 50 {
            screen::move_to(1, 20);
            print!("Calls of the player in a frame: {}", sound::music_time().wrapping_sub(calls) / n);
        }
    }
}
