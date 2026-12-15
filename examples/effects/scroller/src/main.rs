//! A smooth scroller: one line of text runs from the right to the left, a dot at a time, while the rest
//! of the screen stands still. The demo scene's oldest effect.
#![no_std]
#![no_main]

use c64::prelude::*;
use Color::*;

c64::main!(start);

static TEXT: &str = "Hello from Rust! This line moves by one dot in each picture, 50 times a second. \
    The VIC moves the whole screen by 0 to 7 dots, and a raster interrupt allows that only for this row. \
    After 8 dots the characters move by one place in memory ...                ";

/// The scroller's row, and the lines it covers: 51 + 8 * 20 = 211 to 218.
const ROW: u8 = 20;
const FIRST_LINE: u16 = 51 + ROW as u16 * 8;

/// The rows above stand still: the fine scrolling is 0 there. Two lines above the row it becomes the
/// scroller's, two lines below it 0 again.
static LIST: Copper<2> = Copper::new([
    copper::scroll_x(FIRST_LINE - 2, 7),
    copper::scroll_x(FIRST_LINE + 10, 0),
]);

/// One colour for each column: bright in the middle, dark at the edges.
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
    for column in 0..40u8 {
        let shade = SHADES[(column.min(39 - column) as usize).min(7)];
        color_ram::write(screen::cell(column, ROW), shade);
    }
    let mut scroller = screen::Scroller::new(TEXT, ROW);
    LIST.start();
    loop {
        // Below the row: from here the change counts for the next picture.
        vic::wait_line(FIRST_LINE + 16);
        // 1 dot further. After 8 it moves the row's characters by one place, and the next one comes in.
        let fine = scroller.advance(1);
        LIST.set(0, copper::scroll_x(FIRST_LINE - 2, fine));
    }
}
