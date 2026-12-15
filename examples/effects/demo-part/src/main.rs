//! A demo part: music, raster bars that swing over the whole screen, a logo in colour, and a scroller
//! at the bottom. Everything at once, 50 times a second.
#![no_std]
#![no_main]

// The IDE writes src/assets.rs from the files in assets/: here music.song.ron.
mod assets;

use c64::prelude::*;
use Color::*;

c64::main!(start);

static TEXT: &str = "A demo part in Rust: the tune comes from the tracker, the bars from a copper list, \
    and this line from a fine scrolling that only its row has. Greetings to everybody who still \
    counts clock cycles ...                ";

static GOLD: [Color; 13] = [Brown, Brown, Orange, Orange, Yellow, Yellow, White, Yellow, Yellow, Orange, Orange, Brown, Brown];
static SEA: [Color; 13] = [Blue, Blue, LightBlue, LightBlue, Cyan, Cyan, White, Cyan, Cyan, LightBlue, LightBlue, Blue, Blue];

/// The scroller's row and its first line.
const ROW: u8 = 23;
const ROW_LINE: u16 = 51 + ROW as u16 * 8;
/// The gold bar swings from line 110 down to 146, the sea bar from 205 up to 169, against each other.
/// They never cross: the copper needs 10 lines before a bar, and the sea bar 8 before the scroller.
const GOLD_TOP: u16 = 110;
const SEA_BOTTOM: u16 = 205;

/// 0 to 36 lines and back, a cosine in 64 steps.
static SWING: [u8; 64] = [
    0, 0, 0, 1, 1, 2, 3, 4, 5, 7, 8, 10, 11, 13, 14, 16, 18, 20, 22, 23, 25, 26, 28, 29, 31, 32, 33, 34, 35, 35, 36, 36,
    36, 36, 36, 35, 35, 34, 33, 32, 31, 29, 28, 26, 25, 23, 22, 20, 18, 16, 14, 13, 11, 10, 8, 7, 5, 4, 3, 2, 1, 1, 0, 0,
];

// Sorted by line: two bars, then the scroller's fine scrolling, on and off.
static LIST: Copper<4> = Copper::new([
    copper::bar(GOLD_TOP, &GOLD),
    copper::bar(SEA_BOTTOM, &SEA),
    copper::scroll_x(ROW_LINE - 2, 7),
    copper::scroll_x(ROW_LINE + 10, 0),
]);

/// The logo, "RUST 64", in rows 2 to 6.
static LOGO: [&str; 5] = [
    "#### #  #  ### #####    ##  #  #",
    "#  # #  # #      #     #    #  #",
    "#### #  #  ##    #     ###  ####",
    "# #  #  #    #   #     #  #    #",
    "#  #  ##  ###    #      ##     #",
];

fn start() {
    vic::BORDER.write(Black);
    vic::BACKGROUND0.write(Black);
    screen::clear();
    for (row, text) in LOGO.iter().enumerate() {
        for (column, c) in text.bytes().enumerate() {
            if c == b'#' {
                let place = screen::cell(4 + column as u8, 2 + row as u8);
                mem::ram_write(0x0400 + place, 160);
                color_ram::write(place, LightGray);
            }
        }
    }
    for column in 0..40u8 {
        color_ram::write(screen::cell(column, ROW), if column < 3 || column > 36 { DarkGray } else { White });
    }
    let mut scroller = screen::Scroller::new(TEXT, ROW);
    assets::music::TITLE.play();
    LIST.start();

    // Colours that run through the logo: one per column, moving one column in each picture.
    static RUN: [Color; 16] = [Blue, LightBlue, Cyan, White, Cyan, LightBlue, Blue, Purple, LightRed, Orange, Yellow, White, Yellow, Orange, LightRed, Purple];
    let mut time = 0usize;
    loop {
        vic::wait_line(ROW_LINE + 16);
        time += 1;
        let s = SWING[time % 64] as u16;
        LIST.set(0, copper::bar(GOLD_TOP + s, &GOLD));
        LIST.set(1, copper::bar(SEA_BOTTOM - s, &SEA));
        LIST.set(2, copper::scroll_x(ROW_LINE - 2, scroller.advance(2)));
        for column in 0..32u8 {
            let color = RUN[(column as usize + time / 2) % 16];
            for row in 2..7u8 {
                color_ram::write(screen::cell(4 + column, row), color);
            }
        }
    }
}
