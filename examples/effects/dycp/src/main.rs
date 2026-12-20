//! A scroll text on a wave: each letter at its own height, smoothly, 50 times a second. fx::Dycp draws
//! the letters into a character set in which every place of a band of 6 rows has a character of its
//! own; the fine scrolling ($D016) moves the band sideways dot by dot, and every 8 dots the text moves
//! on by one letter. The colours stand still on the screen, a rainbow the letters run through.
//!
//! The timing is the classic one: when the beam has left the band, the program draws, and it is done
//! before the band comes again; then it prepares the next letters and heights, and waits.
//!
//! README.md has the drawings: how a letter stands at any height, and one picture of the band.
//!
//! After the example `dycp` of the SDK's `c64-fx` (MIT or Apache-2.0).
#![no_std]
#![no_main]

use c64::prelude::*;

c64::main!(start);

/// The text, in capitals: in the font below they are 65 to 90, as in ASCII. The spaces at the end are the
/// pause between two rounds.
const MESSAGE: &[u8] = b"    HELLO FROM RUST! THIS IS A DYCP, A DIFFERENT Y CHARACTER POSITION SCROLLER: EVERY LETTER \
    HAS ITS OWN HEIGHT, AND NOT A BYTE OF THE SCREEN MOVES...        ";

/// The message with its first 40 letters once more at the end: 40 letters from any place, no copying.
static LOOPED: [u8; MESSAGE.len() + 40] = {
    let mut looped = [0u8; MESSAGE.len() + 40];
    let mut i = 0;
    while i < looped.len() {
        looped[i] = MESSAGE[i % MESSAGE.len()];
        i += 1;
    }
    looped
};

/// The colours of the screen: 5 columns each. They stand still; the letters run through them.
const RAINBOW: [Color; 8] = [Color::Red, Color::Orange, Color::Yellow, Color::LightGreen, Color::Cyan, Color::LightBlue, Color::Purple, Color::LightRed];

/// The heights: 0 to 40 lines, the band's 6 rows. 256 steps around 20, 20 up and down; made while compiling.
static WAVE: [u8; 256] = fx::sine(20, 20);

/// The VIC's bank $8000 to $BFFF: the font at $8000, the screen at $8800, the band's characters at $A000.
const SCREEN: u16 = 0x8800;
const SET: u16 = 0xA000;

fn start() {
    vic::BORDER.write(Color::Black);
    vic::BACKGROUND0.write(Color::Black);
    // The font: the C64's characters with lower case, where capitals are 65 to 90, as in ASCII.
    mem::copy_char_rom(mem::CharSet::LowerUpper, 0x8000);
    VideoLayout::text(SCREEN, SET).apply();
    // 38 columns: the border hides the columns where letters come in and go while the band scrolls.
    vic::CONTROL2.modify(|c| c - vic::Control2::COLS40);
    // A band of 6 rows, its characters at $A000, letters from the font at $8000; on the screen from row 8.
    let mut dycp = fx::Dycp::new(SET, 6, 0x8000);
    dycp.show(SCREEN, 8);
    for i in 0..1000u16 {
        let (row, column) = (i / 40, i % 40);
        // SAFETY: the screen at $8800 (above the program; show checked it) and the colour RAM.
        unsafe {
            if !(8..14).contains(&row) {
                // The rest of the screen: character 255, which the band never uses (it has 0 to 239).
                ((SCREEN + i) as *mut u8).write_volatile(255);
            }
            ((0xD800 + i) as *mut u8).write_volatile(RAINBOW[(column / 5) as usize] as u8);
        }
    }
    // SAFETY: character 255 of the band's set: empty.
    unsafe { core::ptr::write_bytes((SET + 8 * 255) as *mut u8, 0, 8) };
    // The KERNAL's 60 Hz tick (keyboard, clock) would take time from the drawing.
    irq::install();
    irq::set_kernal_tick(false);
    // The height of each column, 0 to 40, for the next picture.
    let mut heights = [0u8; 40];
    let mut first = 0usize; // the message's letter in the first column
    let mut fine = 0u8; // dots scrolled to the left, 0 to 7
    let mut phase = 0u8;
    loop {
        // After the drawing: the next letters and heights. Nothing here touches the character set, so the
        // band may be on the screen meanwhile (on NTSC it is). The wave belongs to the screen, not to the
        // letters: one step of its angle a dot, 8 a column, so one wave over 32 columns. A gentle
        // wave is a fast one: when the letters move on by a column, each column's height changes by
        // 8 + 3 steps, a few lines, and the drawing has little to clear (fx_dycp: 9,534 to 11,496 cycles,
        // done by line 54 of the next picture on PAL, 100 and 105 on the NTSC machines: the band is at 115).
        // 40 letters from `first` on; LOOPED has the beginning once more at its end.
        let text: &[u8; 40] = LOOPED[first..first + 40].try_into().unwrap();
        // heights[k] = WAVE[phase - fine + 8k]: `- fine` keeps the wave on the screen while the band moves.
        fx::sample(&WAVE, phase.wrapping_sub(fine), 8, &mut heights);
        // The band is rows 8 to 13, lines 115 to 162: draw below it.
        vic::wait_line(163);
        dycp.draw(text, &heights);
        // The band 7 - fine dots to the right: one dot further left in each picture.
        vic::set_scroll_x(7 - fine);
        fine += 1;
        if fine == 8 {
            fine = 0;
            first = if first + 1 == MESSAGE.len() { 0 } else { first + 1 };
        }
        // The wave moves 3 steps a picture; a u8 goes round at 256, as the table does.
        phase = phase.wrapping_add(3);
    }
}
