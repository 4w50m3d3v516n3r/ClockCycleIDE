//! Fifty times a second: change it as the lesson asks, then Build > Check Exercise.
#![no_std]
#![no_main]

use c64::prelude::*;

c64::main!(start);

fn start() {
    vic::BACKGROUND0.write(Color::Black);
    screen::clear();
    println!("A new colour every second");
    let mut color = 0u8;
    loop {
        vic::wait_frames(1);
        color = (color + 1) % 16;
        vic::BORDER.write(Color::from_nibble(color));
    }
}
