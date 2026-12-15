//! Line by line: black above line 150, blue below.
#![no_std]
#![no_main]

use c64::prelude::*;

c64::main!(start);

fn start() {
    vic::BORDER.write(Color::Black);
    vic::BACKGROUND0.write(Color::Black);
    screen::clear();
    loop {
        // Above the screen: from here on black, until line 150.
        vic::wait_line(0);
        vic::BACKGROUND0.write(Color::Black);
        vic::wait_line(150);
        vic::BACKGROUND0.write(Color::Blue);
    }
}
