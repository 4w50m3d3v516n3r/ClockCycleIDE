//! Hello C64: text, the 16 colours, the border and the background.
//!
//! The text screen is memory: 1000 places, 40 columns by 25 rows, each a byte in screen memory (from
//! $0400) for the character and a byte in colour memory (from $D800) for its colour. README.md shows it.

// No standard library and no `main` of Rust's own: the C64 has no operating system.
#![no_std]
#![no_main]

// The SDK's usual names: `vic`, `screen`, `mem`, `color_ram`, `keyboard`, `Color`, `print!` ...
use c64::prelude::*;

// The C64 starts the program with this function.
c64::main!(start);

/// The colours' names, in the order of their numbers 0 to 15.
///
/// `&str` is text that is part of the program; `[&str; 16]` is 16 of them. `static`: one copy that lives
/// as long as the program.
static NAMES: [&str; 16] = [
    "black", "white", "red", "cyan", "purple", "green", "blue", "yellow",
    "orange", "brown", "light red", "dark grey", "grey", "light green", "light blue", "light grey",
];

/// The screen begins at $0400: one byte for each of its 1000 places.
///
/// `0x0400` is Rust's way of writing the hexadecimal number $0400, which is 1024.
const SCREEN: u16 = 0x0400;
/// The character code of a full square: a space, shown the other way round.
///
/// The C64's characters 128 to 255 are 0 to 127 in reverse: their dots are swapped. 32 is a space, so
/// 128 + 32 = 160 is a space in reverse, all dots set.
const SQUARE: u8 = 160;

fn start() {
    // The frame around the text, and the paper behind it: the VIC's registers $D020 and $D021.
    vic::BORDER.write(Color::LightBlue);
    vic::BACKGROUND0.write(Color::Blue);

    // White for what is printed from now on; a screen full of spaces in that colour; the cursor to
    // column 14 of row 1, so that the 11 letters stand in the middle: 14 + 11 + 15 = 40.
    screen::set_text_color(Color::White);
    screen::clear();
    screen::move_to(14, 1);
    println!("Hello, C64!");

    // Two columns of 8 colours: a square in the colour, then its number and name.
    screen::set_text_color(Color::LightBlue);
    // `0..16u8`: n goes from 0 to 15, as a u8.
    for n in 0..16u8 {
        // Colours 0 to 7 in the left column (2), 8 to 15 in the right one (2 + 19 = 21);
        // `n / 8` is 0 or 1. Rows 5, 7, 9 … 19: `n % 8` (the rest, 0 to 7) times 2, an empty row between.
        let (column, row) = (2 + n / 8 * 19, 5 + n % 8 * 2);
        // The place's number, 0 to 999: row * 40 + column. The same in screen and colour memory.
        let place = screen::cell(column, row);
        // Two squares side by side, in screen memory ...
        mem::ram_write(SCREEN + place, SQUARE);
        mem::ram_write(SCREEN + place + 1, SQUARE);
        // ... and their colour, number n, in colour memory.
        color_ram::write(place, Color::from_nibble(n));
        color_ram::write(place + 1, Color::from_nibble(n));
        // The number and the name, a place after the squares. Numbers below 10 get a space before
        // them, so that the names stand in a line.
        screen::move_to(column + 3, row);
        if n < 10 {
            print!(" ");
        }
        // `{n}` prints the number, `{}` the next value: the name. `as usize`: an index is a usize.
        print!("{n} {}", NAMES[n as usize]);
    }

    screen::set_text_color(Color::White);
    screen::move_to(4, 23);
    print!("A key changes the border's colour");
    loop {
        // Waits until somebody presses a key; which one doesn't matter here.
        keyboard::wait_key();
        // After 15 comes 0 again: `from_nibble` keeps only the lower 4 bits, and 16 is 0001 0000.
        let next = vic::BORDER.read() as u8 + 1;
        vic::BORDER.write(Color::from_nibble(next));
    }
}
