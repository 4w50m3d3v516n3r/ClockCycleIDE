//! Raster interrupts: one screen in three parts with colours of their own, and two bars of colour that
//! stand still to the dot while they swing up and down.
//!
//! The VIC draws the picture line by line. A copper list (`ZONES`) changes the colours at chosen lines,
//! in every picture, in interrupts; the main loop only moves the bars. README.md has the drawings.
#![no_std]
#![no_main]

use c64::prelude::*;
// The colours by their names alone: `Brown` instead of `Color::Brown`.
use Color::*;

c64::main!(start);

// One colour for each line of a bar: 13 lines, dark at the edges, white in the middle.
static GOLD: [Color; 13] = [Brown, Brown, Orange, Orange, Yellow, Yellow, White, Yellow, Yellow, Orange, Orange, Brown, Brown];
static ICE: [Color; 13] = [Blue, Blue, LightBlue, LightBlue, Cyan, Cyan, White, Cyan, Cyan, LightBlue, LightBlue, Blue, Blue];

/// Where the middle part begins and ends: lines of the picture. The text begins at line 51, a row
/// has 8 lines.
///
/// MIDDLE: row 7 begins at line 51 + 7 * 8 = 107. BOTTOM: row 18 begins at line 51 + 18 * 8 = 195.
const MIDDLE: u16 = 51 + 7 * 8;
const BOTTOM: u16 = 51 + 18 * 8;
/// Where the bars are at the top of their swing.
///
/// Gold: 14 lines below MIDDLE, line 121. Ice: 14 lines below the gold bar's 13 lines, line 148.
const GOLD_AT: u16 = MIDDLE + 14;
const ICE_AT: u16 = GOLD_AT + 13 + 14;
/// A PAL picture has 312 lines; a TV shows those from about 16 to 287.
///
/// At line 295, below what anyone sees, the colours of the top part come back for the next picture.
const LAST: u16 = 295;

// The list of changes, sorted by line. The C64 calls each one when the VIC reaches its line, 50
// times a second; nothing else changes the colours.
//
// `Copper<5>`: five entries. `border_and_background(line, border, background)` sets both colours from
// that line on; `bar(line, colours)` gives each line its own colour, as many lines as colours.
static ZONES: Copper<5> = Copper::new([
    copper::border_and_background(MIDDLE, Black, Black),
    copper::bar(GOLD_AT, &GOLD),
    copper::bar(ICE_AT, &ICE),
    copper::border_and_background(BOTTOM, DarkGray, Black),
    // Below what a screen shows: the top part's colours for the next picture.
    copper::border_and_background(LAST, LightBlue, Blue),
]);

// How the bars swing: 0 to 24 lines and back, slowly at the ends. The copper needs time between two
// changes: 8 lines from the end of one to the next, 10 before a bar. With some room to spare, the
// gold bar begins 14 lines below MIDDLE, the ice bar 14 below the gold one's end, and the ice bar
// ends at least 10 lines above BOTTOM.
//
// At the bottom of the swing the ice bar is lines 172 to 184, and BOTTOM is 195: 10 lines between.
static SWING: [u8; 32] = [0, 0, 1, 2, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 22, 23, 24, 23, 22, 21, 19, 17, 15, 13, 11, 9, 7, 5, 3, 2, 1, 0];

fn start() {
    // The top part: the colours at the start of each picture.
    vic::BORDER.write(LightBlue);
    vic::BACKGROUND0.write(Blue);
    screen::set_text_color(White);
    screen::clear();
    println!();
    println!(" One screen, three parts.");
    println!();
    println!(" Up here: blue. The VIC draws the");
    println!(" picture line by line, and a raster");
    println!(" interrupt changes its colours at a");
    println!(" line it chooses.");
    // Row 18: the first row of the bottom part.
    screen::move_to(0, 18);
    screen::set_text_color(LightGray);
    println!(" Down here: black and grey, from line");
    // `{BOTTOM}` prints the constant's value: 195.
    println!(" {BOTTOM} on. The bars above stand still");
    println!(" to the dot: their changes come in the");
    println!(" same clock cycle of a line in every");
    println!(" picture.");
    // From now on the C64 works through the list in every picture, by itself.
    ZONES.start();

    // Counts the pictures, 0 to 63 and again: the swing has 32 places, one every second picture.
    // (Counting on forever would overflow: a `usize` has 16 bits on the C64.)
    let mut time = 0usize;
    loop {
        // Below the bars, where a change does no harm.
        vic::wait_line(BOTTOM + 8);
        time = (time + 1) % 64;
        // How far down the bars are now: 0 to 24 lines. `as u16`: lines are u16.
        let swing = SWING[time / 2 % SWING.len()] as u16;
        // Entries 1 and 2 are the bars; the same colours, lower lines.
        ZONES.set(1, copper::bar(GOLD_AT + swing, &GOLD));
        ZONES.set(2, copper::bar(ICE_AT + swing, &ICE));
    }
}
