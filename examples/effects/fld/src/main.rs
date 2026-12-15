//! Flexible line distance (FLD): a logo bounces, and not a byte of it moves in memory. The VIC is
//! told to begin its rows of text later: a gap above the logo pushes it down, a gap below it as big as
//! the rest keeps the text further down where it is.
#![no_std]
#![no_main]

use c64::prelude::*;
use Color::*;

c64::main!(start);

/// The letters R, U, S and T, 5 x 5 blocks each, in rows 0 to 4.
static LOGO: [&str; 5] = [
    "#### #   #  #### #####",
    "#  # #   # #       #  ",
    "#### #   #  ###    #  ",
    "# #  #   #     #   #  ",
    "#  #  ###  ####    #  ",
];
static LOGO_COLORS: [Color; 5] = [Red, Orange, Yellow, LightGreen, Cyan];

/// Both gaps together: 40 lines, 5 rows.
const GAPS: u8 = 40;
/// Where the screen's rows begin with the usual vertical scrolling: row 0 at line 51.
const ROW_0: u16 = 51;
/// The logo's height: 5 rows of 8 lines.
const LOGO_LINES: u16 = 40;

/// The gap above the logo in 32 pictures: a fall and a jump, as a ball's.
static HEIGHT: [u8; 32] = [0, 0, 1, 3, 5, 8, 11, 15, 19, 23, 28, 33, 38, 40, 38, 33, 28, 23, 19, 15, 11, 8, 5, 3, 1, 0, 0, 0, 0, 0, 0, 0];

// The gap above the logo, the gap below it, and the vertical scrolling put back for the next picture:
// a gap leaves it changed.
static LIST: Copper<3> = Copper::new([
    fx::fld(ROW_0, 0),
    fx::fld(ROW_0 + LOGO_LINES, GAPS),
    copper::scroll_y(258, 3),
]);

fn start() {
    vic::BORDER.write(Black);
    vic::BACKGROUND0.write(Black);
    screen::clear();
    for (row, (text, color)) in LOGO.iter().zip(LOGO_COLORS).enumerate() {
        for (column, c) in text.bytes().enumerate() {
            if c == b'#' {
                let place = screen::cell(9 + column as u8, row as u8);
                mem::ram_write(0x0400 + place, 160);
                color_ram::write(place, color);
            }
        }
    }
    screen::set_text_color(LightGray);
    screen::move_to(2, 7);
    screen::print("The logo stays in rows 0 to 4 of the");
    screen::move_to(2, 8);
    screen::print("screen's memory. The VIC begins a row");
    screen::move_to(2, 9);
    screen::print("only where the vertical scrolling");
    screen::move_to(2, 10);
    screen::print("says so; changed in every line, it");
    screen::move_to(2, 11);
    screen::print("begins none: a gap of empty lines.");
    screen::move_to(2, 13);
    screen::print("These rows don't move: the two gaps");
    screen::move_to(2, 14);
    screen::print("are always 40 lines together.");
    LIST.start();

    let mut time = 0usize;
    loop {
        // Below the screen: the changes count for the next picture.
        vic::wait_line(251);
        time += 1;
        let gap = HEIGHT[time % HEIGHT.len()];
        // The logo begins `gap` lines later, so its end too: the second gap begins there.
        LIST.set(0, fx::fld(ROW_0, gap));
        LIST.set(1, fx::fld(ROW_0 + gap as u16 + LOGO_LINES, GAPS - gap));
    }
}
