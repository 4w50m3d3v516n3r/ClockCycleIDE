//! The screen is memory: change it as the lesson asks, then Build > Check Exercise.
#![no_std]
#![no_main]

use c64::prelude::*;

c64::main!(start);

/// The screen begins at $0400: a byte for each of its 1000 places.
const SCREEN: u16 = 0x0400;
/// A full square: a space, shown the other way round.
const SQUARE: u8 = 160;

fn start() {
    screen::clear();
    // One white square in column 0 of row 5.
    let place = screen::cell(0, 5);
    mem::ram_write(SCREEN + place, SQUARE);
    color_ram::write(place, Color::White);
    loop {}
}
