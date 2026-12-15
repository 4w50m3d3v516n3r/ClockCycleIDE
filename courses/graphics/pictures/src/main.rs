//! A whole picture: change it as the lesson asks, then Build > Check Exercise.
#![no_std]
#![no_main]

use c64::prelude::*;

c64::main!(start);

fn start() {
    screen::clear();
    println!("The picture should be here.");
    loop {}
}
