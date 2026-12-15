//! Your first program: change it as the lesson asks, then Build > Check Exercise.
#![no_std]
#![no_main]

use c64::prelude::*;

c64::main!(start);

fn start() {
    vic::BORDER.write(Color::LightBlue);
    vic::BACKGROUND0.write(Color::Blue);
    screen::clear();
    println!("Hello, C64!");
    loop {}
}
