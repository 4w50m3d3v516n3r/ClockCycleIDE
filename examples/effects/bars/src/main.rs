//! Raster bars, colour cycling and a waving line of text: a new colour in every raster line, and the
//! picture changes 50 times a second although nothing on the screen moves in memory.
//!
//! The VIC draws the picture line by line, 312 lines from top to bottom, 50 times a second. A copper
//! list (`LIST` below) tells the C64 what to change at which line; it does that in every picture, in
//! interrupts, while `start`'s loop prepares the next picture. README.md explains it with drawings.

// No standard library and no `main` of Rust's own: the C64 has no operating system. `c64::main!` names
// the function the program starts with.
#![no_std]
#![no_main]

// The SDK's usual names: `vic`, `screen`, `copper`, `Copper`, `Color` and many more.
use c64::prelude::*;
// The colours by their names alone: `Blue` instead of `Color::Blue`.
use Color::*;

c64::main!(start);

/// A bar is 13 lines, one colour each. The rainbow is 13 + 15 colours long: a bar shows 13 of them,
/// beginning at another one in each step, so the colours run through the bar.
///
/// It rises from blue to white (place 10) and falls back to blue (place 20); each colour twice, so that
/// a colour is two lines high.
static RAINBOW: [Color; 28] = [
    Blue, Blue, Purple, Purple, LightRed, LightRed, Orange, Orange, Yellow, Yellow, White, Yellow, Yellow, Orange,
    Orange, LightRed, LightRed, Purple, Purple, Blue, Blue, Purple, Purple, LightRed, LightRed, Orange, Orange, Yellow,
];
/// The bars' colours before the loop runs for the first time: grey metal, light in the middle. Also 13,
/// one for each line of a bar.
static STEEL: [Color; 13] = [DarkGray, DarkGray, Gray, Gray, LightGray, LightGray, White, LightGray, LightGray, Gray, Gray, DarkGray, DarkGray];

/// How far each line of the text is pushed to the right, 0 to 7 dots: a sine, twice, so that 16 lines
/// can begin anywhere in it.
///
/// 7 is the most: the VIC's fine scrolling (`$D016`, bits 0 to 2) has three bits. 16 values are the 16
/// lines of two rows of text.
static WAVE: [u8; 32] = [3, 4, 5, 6, 6, 7, 7, 7, 7, 7, 6, 6, 5, 4, 3, 3, 3, 2, 1, 1, 0, 0, 0, 0, 0, 0, 1, 1, 2, 3, 3, 3];

/// The row of the screen (0 to 24) where the text begins; the second row of text is the one below it.
const TEXT_ROW: u8 = 11;
/// The same place in lines of the picture, which the copper list counts: lines 0 to 50 are the border
/// above the screen, row 0 begins at line 51, and each row is 8 lines high (a character has 8 rows of
/// dots). Row 11: 51 + 8 * 11 = 139, so the two rows are lines 139 to 154.
///
/// `as u16` first: the picture has 312 lines, more than a `u8` holds.
const TEXT_LINE: u16 = 51 + TEXT_ROW as u16 * 8;

// The copper list, sorted by line. Between two entries 8 lines at least, 10 before a bar or a wave.
//
// Each entry is a line and what happens there:
// - `copper::bar(line, colours)`: from `line` on, one colour per line for border and background, as
//   many lines as there are colours (13 here). Below it both are as before (black).
// - `copper::wave(line, dots)`: from `line` on, each line's fine scrolling from the table, 16 lines.
//
// `Copper<4>`: four entries. `Copper::new` checks the rules while the program is compiled; if two
// entries are too close, the program doesn't compile and the message says why. So moving the text
// (TEXT_ROW) may mean moving the bars, too: README.md, "Try this".
static LIST: Copper<4> = Copper::new([
    copper::bar(70, &STEEL),
    copper::bar(100, &STEEL),
    copper::wave(TEXT_LINE, &WAVE),
    copper::bar(200, &STEEL),
]);

fn start() {
    // Border ($D020) and background ($D021) black: the bars are the only colour.
    vic::BORDER.write(Black);
    vic::BACKGROUND0.write(Black);
    // 1000 spaces on the screen, and the cursor at the top left.
    screen::clear();
    // Two lines of text from column 9, about the middle: a row has 40 columns, the texts 24 and 22 characters.
    screen::set_text_color(White);
    screen::move_to(9, TEXT_ROW);
    screen::print("Rust on the Commodore 64");
    screen::move_to(9, TEXT_ROW + 1);
    screen::set_text_color(LightBlue);
    screen::print("50 pictures per second");
    // From now on the C64 calls the list's entries at their lines, in every picture.
    LIST.start();

    // Counts the pictures, 0 to 31 and again: the colours repeat after 16 pictures, the wave after 32.
    // (Counting on forever would overflow: a `usize` has 16 bits on the C64, and after 65,536 pictures,
    // 22 minutes, the program would stop with an error.)
    let mut time = 0usize;
    loop {
        // Below the last bar: from here to the next picture's line 70 nothing changes colour.
        // (The last bar ends at line 212; the first one gets ready 11 lines before line 70.)
        vic::wait_line(215);
        time = (time + 1) % 32;
        // Colour cycling: each bar shows 13 of the rainbow's colours, from another one on.
        // `% 16`: 16 places to begin at, 0 to 15; 15 + 13 = 28 is the rainbow's end.
        let colors = |from: usize| -> &'static [Color] { &RAINBOW[from % 16..][..13] };
        // Entry 0 is the first bar. Each bar begins at another colour: they don't look the same.
        LIST.set(0, copper::bar(70, colors(time)));
        LIST.set(1, copper::bar(100, colors(time + 5)));
        // The wave runs down the text: 16 lines of it, from another place in each picture.
        // `time / 2`: one place on every second picture, 25 a second: a calm wave.
        LIST.set(2, copper::wave(TEXT_LINE, &WAVE[time / 2 % 16..][..16]));
        LIST.set(3, copper::bar(200, colors(time + 10)));
    }
}
