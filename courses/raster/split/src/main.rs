//! Line by line: change it as the lesson asks, then Build > Check Exercise.
#![no_std]
#![no_main]

use c64::prelude::*;

c64::main!(start);

fn start() {
    vic::BORDER.write(Color::Black);
    vic::BACKGROUND0.write(Color::Black);
    screen::clear();
    loop {
        vic::wait_line(150);
        vic::BACKGROUND0.write(Color::Blue);
    }
}
