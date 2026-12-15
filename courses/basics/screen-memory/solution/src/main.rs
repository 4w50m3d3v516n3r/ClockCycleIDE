//! The screen is memory: ten yellow squares in row 5.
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
    for column in 0..10 {
        let place = screen::cell(column, 5);
        mem::ram_write(SCREEN + place, SQUARE);
        color_ram::write(place, Color::Yellow);
    }
    loop {}
}
