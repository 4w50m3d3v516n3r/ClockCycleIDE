//! Raster bars: change it as the lesson asks, then Build > Check Exercise.
#![no_std]
#![no_main]

use c64::prelude::*;
use Color::*;

c64::main!(start);

/// A bar: one colour for each of its lines.
static RED: [Color; 8] = [Red; 8];
static LIST: Copper<1> = Copper::new([copper::bar(80, &RED)]);

fn start() {
    vic::BORDER.write(Black);
    vic::BACKGROUND0.write(Black);
    screen::clear();
    // From now on the C64 changes the colours at their lines, in every frame.
    LIST.start();
    loop {}
}
