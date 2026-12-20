//! A smooth scroller: one line of text runs from the right to the left, a dot at a time, while the rest
//! of the screen stands still. The demo scene's oldest effect.
//!
//! The VIC moves the whole screen 0 to 7 dots with a register; a copper list allows that only for one
//! row. After 8 dots the row's characters move one place. README.md has the drawings.
#![no_std]
#![no_main]

use c64::prelude::*;
// The colours by their names alone: `Blue` instead of `Color::Blue`.
use Color::*;

c64::main!(start);

/// The text. After its end it begins again: the spaces at the end are the pause between two rounds.
/// The `\` at the end of a line continues the string in the next one, without the spaces in front.
static TEXT: &str = "Hello from Rust! This line moves by one dot in each picture, 50 times a second. \
    The VIC moves the whole screen by 0 to 7 dots, and a raster interrupt allows that only for this row. \
    After 8 dots the characters move by one place in memory ...                ";

/// The scroller's row, and the lines it covers: 51 + 8 * 20 = 211 to 218. Row 0 begins at line 51, a row
/// is 8 lines high.
const ROW: u8 = 20;
const FIRST_LINE: u16 = 51 + ROW as u16 * 8;

/// The rows above stand still: the fine scrolling is 0 there. Two lines above the row it becomes the
/// scroller's, two lines below it 0 again. `scroll_x(line, dots)` writes the lowest three bits of $D016
/// at that line: the whole screen moves 0 to 7 dots to the right from there.
static LIST: Copper<2> = Copper::new([
    copper::scroll_x(FIRST_LINE - 2, 7),
    copper::scroll_x(FIRST_LINE + 10, 0),
]);

/// One colour for each column: bright in the middle, dark at the edges. The first 8 columns from each
/// edge get these, the rest white.
static SHADES: [Color; 8] = [DarkGray, Gray, LightGray, White, White, White, White, White];

fn start() {
    vic::BORDER.write(Blue);
    vic::BACKGROUND0.write(Black);
    screen::clear();
    screen::set_text_color(LightBlue);
    screen::move_to(4, 4);
    screen::print("These rows stand still.");
    screen::move_to(4, 6);
    screen::print("The one below moves.");
    // The row's colours, once: they belong to the places and don't move with the characters. Column 0 and
    // 39 get SHADES[0], 1 and 38 SHADES[1], and so on; from 7 on white.
    for column in 0..40u8 {
        let shade = SHADES[(column.min(39 - column) as usize).min(7)];
        color_ram::write(screen::cell(column, ROW), shade);
    }
    // The scroller in row 20; it starts with what is there now, an empty row.
    let mut scroller = screen::Scroller::new(TEXT, ROW);
    // From now on the C64 works through the list in every picture.
    LIST.start();
    loop {
        // Below the row: from here the change counts for the next picture.
        vic::wait_line(FIRST_LINE + 16);
        // 1 dot further. After 8 it moves the row's characters by one place, and the next one comes in.
        // `fine` counts down: 7, 6 ... 0, then 7 again with the characters one place further.
        let fine = scroller.advance(1);
        // The first entry with the new value, for the next picture.
        LIST.set(0, copper::scroll_x(FIRST_LINE - 2, fine));
    }
}
