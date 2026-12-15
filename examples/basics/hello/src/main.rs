//! Hello C64: text, the 16 colours, the border and the background.
#![no_std]
#![no_main]

use c64::prelude::*;

// The C64 starts the program with this function.
c64::main!(start);

/// The colours' names, in the order of their numbers 0 to 15.
static NAMES: [&str; 16] = [
    "black", "white", "red", "cyan", "purple", "green", "blue", "yellow",
    "orange", "brown", "light red", "dark grey", "grey", "light green", "light blue", "light grey",
];

/// The screen begins at $0400: one byte for each of its 1000 places.
const SCREEN: u16 = 0x0400;
/// The character code of a full square: a space, shown the other way round.
const SQUARE: u8 = 160;

fn start() {
    // The frame around the text, and the paper behind it.
    vic::BORDER.write(Color::LightBlue);
    vic::BACKGROUND0.write(Color::Blue);

    screen::set_text_color(Color::White);
    screen::clear();
    screen::move_to(14, 1);
    println!("Hello, C64!");

    // Two columns of 8 colours: a square in the colour, then its number and name.
    screen::set_text_color(Color::LightBlue);
    for n in 0..16u8 {
        let (column, row) = (2 + n / 8 * 19, 5 + n % 8 * 2);
        let place = screen::cell(column, row);
        mem::ram_write(SCREEN + place, SQUARE);
        mem::ram_write(SCREEN + place + 1, SQUARE);
        color_ram::write(place, Color::from_nibble(n));
        color_ram::write(place + 1, Color::from_nibble(n));
        screen::move_to(column + 3, row);
        if n < 10 {
            print!(" ");
        }
        print!("{n} {}", NAMES[n as usize]);
    }

    screen::set_text_color(Color::White);
    screen::move_to(4, 23);
    print!("A key changes the border's colour");
    loop {
        keyboard::wait_key();
        // After 15 comes 0 again.
        let next = vic::BORDER.read() as u8 + 1;
        vic::BORDER.write(Color::from_nibble(next));
    }
}
