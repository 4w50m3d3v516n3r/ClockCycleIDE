//! Keyboard and joystick: a square that the joystick in port 2 moves, or the cursor keys, and the
//! letters that somebody types.
//!
//! The loop runs once per picture, 50 times a second: it asks the joystick and the keyboard, rubs the
//! square out, moves it one place at most, and draws it again. README.md shows it.
#![no_std]
#![no_main]

use c64::prelude::*;

c64::main!(start);

/// The screen begins at $0400.
const SCREEN: u16 = 0x0400;
/// A full square, and an empty place.
///
/// 160 is a space in reverse, all dots set; `b' '` is the byte of a space, 32.
const SQUARE: u8 = 160;
const EMPTY: u8 = b' ';
/// The field the square moves in, in columns and rows.
///
/// The square can be in columns 1 to 38 and rows 5 to 18. The frame is one place outside: columns 0
/// and 39, rows 4 and 19.
const LEFT: u8 = 1;
const RIGHT: u8 = 38;
const TOP: u8 = 5;
const BOTTOM: u8 = 18;
/// Where the typed letters go: row 21, after "You typed:", from column 12.
const TYPED_ROW: u8 = 21;

/// Puts one character in one colour at a place: into screen memory and colour memory.
fn put(column: u8, row: u8, code: u8, color: Color) {
    // The place's number, row * 40 + column; the same in both memories.
    let place = screen::cell(column, row);
    mem::ram_write(SCREEN + place, code);
    color_ram::write(place, color);
}

fn start() {
    vic::BORDER.write(Color::DarkGray);
    vic::BACKGROUND0.write(Color::Black);
    screen::set_text_color(Color::LightGray);
    screen::clear();
    // An empty row 0, then three rows of text. The space at the start keeps them off the edge.
    println!();
    println!(" Joystick in port 2 or the cursor keys:");
    println!(" the square moves. Fire or the space");
    println!(" bar: another colour.");
    // A frame around the field: two rows across, from column 0 to 39 ...
    for column in LEFT - 1..=RIGHT + 1 {
        put(column, TOP - 1, SQUARE, Color::DarkGray);
        put(column, BOTTOM + 1, SQUARE, Color::DarkGray);
    }
    // ... and two columns down, from row 5 to 18. `..=` includes the last number.
    for row in TOP..=BOTTOM {
        put(LEFT - 1, row, SQUARE, Color::DarkGray);
        put(RIGHT + 1, row, SQUARE, Color::DarkGray);
    }
    screen::move_to(1, TYPED_ROW);
    print!("You typed:");

    // The square's place, in the middle of the field, and its colour: 7, yellow.
    let (mut x, mut y, mut color) = (20u8, 11u8, 7u8);
    // How many letters were typed: they go to columns 12, 13, 14 …
    let mut typed = 0u8;
    // Whether fire was held in the picture before.
    let mut fire_before = false;
    put(x, y, SQUARE, Color::from_nibble(color));
    loop {
        // Once per picture: 50 times a second.
        vic::wait_frames(1);
        // The joystick's five switches as they are now.
        let stick = joystick::port2();
        let (mut left, mut right, mut up, mut down) = (stick.left(), stick.right(), stick.up(), stick.down());
        // Fire changes the colour when it is pressed, not as long as it is held.
        let mut next_color = stick.fire() && !fire_before;
        fire_before = stick.fire();
        // A key from the keyboard's buffer, if somebody pressed one: the cursor keys count as the
        // joystick, the space bar as fire, any other letter is printed.
        match keyboard::key() {
            Some(Key::Left) => left = true,
            Some(Key::Right) => right = true,
            Some(Key::Up) => up = true,
            Some(Key::Down) => down = true,
            Some(Key::Char(' ')) => next_color = true,
            // Columns 12 to 38: room for 27 letters.
            Some(Key::Char(c)) if typed < 27 => {
                screen::move_to(12 + typed, TYPED_ROW);
                print!("{c}");
                typed += 1;
            }
            // No key, another key, or the row is full.
            _ => {}
        }
        // Rub the square out at its old place ...
        put(x, y, EMPTY, Color::Black);
        // ... take a step, if the field goes on in that direction ...
        if left && x > LEFT {
            x -= 1;
        }
        if right && x < RIGHT {
            x += 1;
        }
        if up && y > TOP {
            y -= 1;
        }
        if down && y < BOTTOM {
            y += 1;
        }
        if next_color {
            // 1 to 15: black can't be seen here. 15 % 15 + 1 = 1: after light grey comes white.
            color = color % 15 + 1;
        }
        // ... and draw it at its new place.
        put(x, y, SQUARE, Color::from_nibble(color));
    }
}
