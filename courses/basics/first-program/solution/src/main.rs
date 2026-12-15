//! Your first program: a red border, a black background, and a line of text in row 2.
#![no_std]
#![no_main]

use c64::prelude::*;

c64::main!(start);

fn start() {
    vic::BORDER.write(Color::Red);
    vic::BACKGROUND0.write(Color::Black);
    screen::clear();
    screen::move_to(0, 2);
    println!("I can code");
    loop {}
}
