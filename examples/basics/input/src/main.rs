//! Keyboard and joystick: a square that the joystick in port 2 moves, or the cursor keys, and the
//! letters that somebody types.
#![no_std]
#![no_main]

use c64::prelude::*;

c64::main!(start);

/// The screen begins at $0400.
const SCREEN: u16 = 0x0400;
/// A full square, and an empty place.
const SQUARE: u8 = 160;
const EMPTY: u8 = b' ';
/// The field the square moves in, in columns and rows.
const LEFT: u8 = 1;
const RIGHT: u8 = 38;
const TOP: u8 = 5;
const BOTTOM: u8 = 18;
/// Where the typed letters go.
const TYPED_ROW: u8 = 21;

fn put(column: u8, row: u8, code: u8, color: Color) {
    let place = screen::cell(column, row);
    mem::ram_write(SCREEN + place, code);
    color_ram::write(place, color);
}

fn start() {
    vic::BORDER.write(Color::DarkGray);
    vic::BACKGROUND0.write(Color::Black);
    screen::set_text_color(Color::LightGray);
    screen::clear();
    println!();
    println!(" Joystick in port 2 or the cursor keys:");
    println!(" the square moves. Fire or the space");
    println!(" bar: another colour.");
    // A frame around the field.
    for column in LEFT - 1..=RIGHT + 1 {
        put(column, TOP - 1, SQUARE, Color::DarkGray);
        put(column, BOTTOM + 1, SQUARE, Color::DarkGray);
    }
    for row in TOP..=BOTTOM {
        put(LEFT - 1, row, SQUARE, Color::DarkGray);
        put(RIGHT + 1, row, SQUARE, Color::DarkGray);
    }
    screen::move_to(1, TYPED_ROW);
    print!("You typed:");

    let (mut x, mut y, mut color) = (20u8, 11u8, 7u8);
    let mut typed = 0u8;
    let mut fire_before = false;
    put(x, y, SQUARE, Color::from_nibble(color));
    loop {
        // Once per picture: 50 times a second.
        vic::wait_frames(1);
        let stick = joystick::port2();
        let (mut left, mut right, mut up, mut down) = (stick.left(), stick.right(), stick.up(), stick.down());
        // Fire changes the colour when it is pressed, not as long as it is held.
        let mut next_color = stick.fire() && !fire_before;
        fire_before = stick.fire();
        match keyboard::key() {
            Some(Key::Left) => left = true,
            Some(Key::Right) => right = true,
            Some(Key::Up) => up = true,
            Some(Key::Down) => down = true,
            Some(Key::Char(' ')) => next_color = true,
            Some(Key::Char(c)) if typed < 27 => {
                screen::move_to(12 + typed, TYPED_ROW);
                print!("{c}");
                typed += 1;
            }
            _ => {}
        }
        put(x, y, EMPTY, Color::Black);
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
            // 1 to 15: black can't be seen here.
            color = color % 15 + 1;
        }
        put(x, y, SQUARE, Color::from_nibble(color));
    }
}
