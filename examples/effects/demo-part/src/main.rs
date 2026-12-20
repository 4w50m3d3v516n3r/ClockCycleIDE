//! A demo part: music, raster bars that swing over the whole screen, a logo in colour, and a scroller
//! at the bottom. Everything at once, 50 times a second.
//!
//! README.md has the drawings: the whole picture, and the two bars in all 64 pictures of their swing.
#![no_std]
#![no_main]

// The IDE writes src/assets.rs from the files in assets/: here music.song.ron.
mod assets;

use c64::prelude::*;
// The colours by their names alone: `Blue` instead of `Color::Blue`.
use Color::*;

c64::main!(start);

/// The scroller's text. After its end it begins again: the spaces are the pause between two rounds.
static TEXT: &str = "A demo part in Rust: the tune comes from the tracker, the bars from a copper list, \
    and this line from a fine scrolling that only its row has. Greetings to everybody who still \
    counts clock cycles ...                ";

/// The two bars, one colour for each line: 13 lines, dark at the edges, white in the middle.
static GOLD: [Color; 13] = [Brown, Brown, Orange, Orange, Yellow, Yellow, White, Yellow, Yellow, Orange, Orange, Brown, Brown];
static SEA: [Color; 13] = [Blue, Blue, LightBlue, LightBlue, Cyan, Cyan, White, Cyan, Cyan, LightBlue, LightBlue, Blue, Blue];

/// The scroller's row and its first line: 51 + 8 * 23 = 235.
const ROW: u8 = 23;
const ROW_LINE: u16 = 51 + ROW as u16 * 8;
/// The gold bar swings from line 110 down to 146, the sea bar from 205 up to 169, against each other.
/// They never cross: the copper needs 10 lines before a bar, and the sea bar 8 before the scroller.
const GOLD_TOP: u16 = 110;
const SEA_BOTTOM: u16 = 205;

/// 0 to 36 lines and back, a cosine in 64 steps. 36 is the most: with 37 the bars would be 8 lines apart,
/// and the copper needs 10.
static SWING: [u8; 64] = [
    0, 0, 0, 1, 1, 2, 3, 4, 5, 7, 8, 10, 11, 13, 14, 16, 18, 20, 22, 23, 25, 26, 28, 29, 31, 32, 33, 34, 35, 35, 36, 36,
    36, 36, 36, 35, 35, 34, 33, 32, 31, 29, 28, 26, 25, 23, 22, 20, 18, 16, 14, 13, 11, 10, 8, 7, 5, 4, 3, 2, 1, 1, 0, 0,
];

// Sorted by line: two bars, then the scroller's fine scrolling, on and off. The loop changes entries 0 to 2
// in every picture; entry 3 stays.
static LIST: Copper<4> = Copper::new([
    copper::bar(GOLD_TOP, &GOLD),
    copper::bar(SEA_BOTTOM, &SEA),
    copper::scroll_x(ROW_LINE - 2, 7),
    copper::scroll_x(ROW_LINE + 10, 0),
]);

/// The logo, "RUST 64", in rows 2 to 6. `#` is a block, a space nothing.
const LOGO: [&str; 5] = [
    "#### #  #  ### #####    ##  #  #",
    "#  # #  # #      #     #    #  #",
    "#### #  #  ##    #     ###  ####",
    "# #  #  #    #   #     #  #    #",
    "#  #  ##  ###    #      ##     #",
];

/// How many blocks the logo has: its `#`, counted while compiling (63).
const BLOCKS: usize = {
    let (mut n, mut row) = (0, 0);
    while row < LOGO.len() {
        let text = LOGO[row].as_bytes();
        let mut column = 0;
        while column < text.len() {
            if text[column] == b'#' {
                n += 1;
            }
            column += 1;
        }
        row += 1;
    }
    n
};

/// The logo's blocks, made while compiling: each one's column in the logo (0 to 31) and its cell on the
/// screen (rows 2 to 6, from column 4). Only they need a colour: on a space no colour shows.
static CELLS: [(u8, u16); BLOCKS] = {
    let mut cells = [(0u8, 0u16); BLOCKS];
    let (mut i, mut row) = (0, 0);
    while row < LOGO.len() {
        let text = LOGO[row].as_bytes();
        let mut column = 0;
        while column < text.len() {
            if text[column] == b'#' {
                cells[i] = (column as u8, screen::cell(4 + column as u8, 2 + row as u8));
                i += 1;
            }
            column += 1;
        }
        row += 1;
    }
    cells
};

fn start() {
    vic::BORDER.write(Black);
    vic::BACKGROUND0.write(Black);
    screen::clear();
    // The logo into rows 2 to 6: a full square (160) on each block. Its colours come in the loop.
    for &(_, cell) in CELLS.iter() {
        mem::ram_write(0x0400 + cell, 160);
        color_ram::write(cell, LightGray);
    }
    // The scroller's colours: dark gray in the first and last 3 columns, so that letters come in and go softly.
    for column in 0..40u8 {
        color_ram::write(screen::cell(column, ROW), if column < 3 || column > 36 { DarkGray } else { White });
    }
    let mut scroller = screen::Scroller::new(TEXT, ROW);
    // The song TITLE from assets/music.song.ron: it plays by itself from now on, in the SDK's timer interrupt.
    assets::music::TITLE.play();
    // The KERNAL's 60 Hz tick (keyboard, clock) would take time from the loop: nothing here reads the keyboard.
    irq::set_kernal_tick(false);
    // From now on the C64 works through the list in every picture.
    LIST.start();

    // Colours that run through the logo: one per column, moving one column to the left every second picture.
    static RUN: [Color; 16] = [Blue, LightBlue, Cyan, White, Cyan, LightBlue, Blue, Purple, LightRed, Orange, Yellow, White, Yellow, Orange, LightRed, Purple];
    // Counts the pictures, 0 to 63 and again: SWING has 64 steps, and RUN moves through its 16 colours in 32
    // pictures. (Counting on forever would overflow: a `usize` has 16 bits on the C64.)
    let mut time = 0usize;
    loop {
        // Line 251, below the scroller: everything changed now counts for the next picture.
        vic::wait_line(ROW_LINE + 16);
        time = (time + 1) % 64;
        // The gold bar `s` lines down, the sea bar `s` lines up, the scroller 2 dots further.
        let s = SWING[time] as u16;
        LIST.set(0, copper::bar(GOLD_TOP + s, &GOLD));
        LIST.set(1, copper::bar(SEA_BOTTOM - s, &SEA));
        LIST.set(2, copper::scroll_x(ROW_LINE - 2, scroller.advance(2)));
        // The logo's colours: block `column` takes colour (column + time / 2) % 16 of RUN. Only the 63 blocks,
        // not all 160 cells of the 32 x 5: all of them took most of a picture, and with the scroller's step
        // (every fourth picture) the work ran into the next one, which the loop then missed.
        for &(column, cell) in CELLS.iter() {
            color_ram::write(cell, RUN[(column as usize + time / 2) % 16]);
        }
    }
}
