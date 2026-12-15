//! Raster bars, colour cycling and a waving line of text: a new colour in every raster line, and the
//! picture changes 50 times a second although nothing on the screen moves in memory.
#![no_std]
#![no_main]

use c64::prelude::*;
use Color::*;

c64::main!(start);

/// A bar is 13 lines, one colour each. The rainbow is 13 + 15 colours long: a bar shows 13 of them,
/// beginning at another one in each step, so the colours run through the bar.
static RAINBOW: [Color; 28] = [
    Blue, Blue, Purple, Purple, LightRed, LightRed, Orange, Orange, Yellow, Yellow, White, Yellow, Yellow, Orange,
    Orange, LightRed, LightRed, Purple, Purple, Blue, Blue, Purple, Purple, LightRed, LightRed, Orange, Orange, Yellow,
];
static STEEL: [Color; 13] = [DarkGray, DarkGray, Gray, Gray, LightGray, LightGray, White, LightGray, LightGray, Gray, Gray, DarkGray, DarkGray];

/// How far each line of the text is pushed to the right, 0 to 7 dots: a sine, twice, so that 16 lines
/// can begin anywhere in it.
static WAVE: [u8; 32] = [3, 4, 5, 6, 6, 7, 7, 7, 7, 7, 6, 6, 5, 4, 3, 3, 3, 2, 1, 1, 0, 0, 0, 0, 0, 0, 1, 1, 2, 3, 3, 3];

/// The text's rows: 11 and 12, lines 51 + 8 * 11 = 139 to 154.
const TEXT_ROW: u8 = 11;
const TEXT_LINE: u16 = 51 + TEXT_ROW as u16 * 8;

// The copper list, sorted by line. Between two entries 8 lines at least, 10 before a bar or a wave.
static LIST: Copper<4> = Copper::new([
    copper::bar(70, &STEEL),
    copper::bar(100, &STEEL),
    copper::wave(TEXT_LINE, &WAVE),
    copper::bar(200, &STEEL),
]);

fn start() {
    vic::BORDER.write(Black);
    vic::BACKGROUND0.write(Black);
    screen::clear();
    screen::set_text_color(White);
    screen::move_to(9, TEXT_ROW);
    screen::print("Rust on the Commodore 64");
    screen::move_to(9, TEXT_ROW + 1);
    screen::set_text_color(LightBlue);
    screen::print("50 pictures per second");
    // From now on the C64 calls the list's entries at their lines, in every picture.
    LIST.start();

    let mut time = 0usize;
    loop {
        // Below the last bar: from here to the next picture's line 70 nothing changes colour.
        vic::wait_line(215);
        time += 1;
        // Colour cycling: each bar shows 13 of the rainbow's colours, from another one on.
        let colors = |from: usize| -> &'static [Color] { &RAINBOW[from % 16..][..13] };
        LIST.set(0, copper::bar(70, colors(time)));
        LIST.set(1, copper::bar(100, colors(time + 5)));
        // The wave runs down the text: 16 lines of it, from another place in each picture.
        LIST.set(2, copper::wave(TEXT_LINE, &WAVE[time / 2 % 16..][..16]));
        LIST.set(3, copper::bar(200, colors(time + 10)));
    }
}
