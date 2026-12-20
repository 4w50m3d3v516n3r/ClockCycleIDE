//! A sine scroller: a line of text that runs along a wave, and every one of its 320 columns of dots
//! rides at its own height, so the letters bend with the wave. fx::SineScroller writes a little program
//! for each letter at the start (in the RAM under the KERNAL), which sets only the dots the letter has.
//!
//! The timing: a picture takes about 25,000 cycles to draw, more than the VIC needs to show one. So the
//! scroller draws into one of two character sets while the VIC shows the other, and a raster interrupt
//! below the screen swaps them: once a new picture is ready and two pictures have passed since the last
//! swap. 25 pictures a second, evenly, on PAL and NTSC (the test fx_sine runs this schedule).
//!
//! After the example `sine_scroller` of the SDK's `c64-fx` (MIT or Apache-2.0).
//!
//! README.md has the drawings: letters that bend, and the two character sets.
#![no_std]
#![no_main]

use c64::prelude::*;
use c64::vic::MemoryPointers;

c64::main!(start);
// The KERNAL off: 8 KB of RAM under it for the letters' code.
mem::prepare!(mem::Config::Io);

/// The text, in capitals: in the font below they are 65 to 90, as in ASCII. Each different sign gets its
/// own code under the KERNAL, about 200 bytes: about 34 fit, so capitals only.
const MESSAGE: &[u8] = b"    HELLO FROM RUST! THIS IS A SINE SCROLLER: EVERY COLUMN OF DOTS HAS ITS OWN HEIGHT, \
    AND THE LETTERS BEND ALONG THE WAVE...        ";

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

/// Two waves over the 256 dots of the table: heights 0 to 40, the band's 6 rows. Every second step of
/// `fx::sine(20, 20)`, twice round: made while compiling.
static WAVE: [u8; 256] = {
    let sine = fx::sine(20, 20);
    let mut w = [0u8; 256];
    let mut i = 0;
    while i < 256 {
        w[i] = sine[2 * i % 256];
        i += 1;
    }
    w
};

/// The colours of the screen: 5 columns each. They stand still; the letters run through them.
const RAINBOW: [Color; 8] = [Color::Red, Color::Orange, Color::Yellow, Color::LightGreen, Color::Cyan, Color::LightBlue, Color::Purple, Color::LightRed];

/// The VIC's bank $8000 to $BFFF: the font at $8000, the screen at $8800, and two character sets: the
/// VIC shows one while the program draws into the other.
const SCREEN: u16 = 0x8800;
const SETS: [u16; 2] = [0xA000, 0xA800];

/// What the interrupt swaps in: the character set for $D018 and the fine scrolling, and whether they
/// are ready; the pictures since the last swap. In the zero page: the interrupt and the main program
/// share them, and the zero page is quick to reach.
static NEXT: mem::ZeroPage<MemoryPointers> = mem::ZeroPage::new(MemoryPointers::new(0x0800, 0x2000));
static SCROLL: mem::ZeroPage<u8> = mem::ZeroPage::new(0);
static READY: mem::ZeroPage<u8> = mem::ZeroPage::new(0);
static SINCE: mem::ZeroPage<u8> = mem::ZeroPage::new(0);

/// The raster interrupt at line 252, below the band: once a picture is ready and two pictures have
/// passed, the new character set and fine scrolling; else it only counts.
extern "C" fn below_screen() {
    let n = SINCE.get().saturating_add(1);
    if READY.get() != 0 && n >= 2 {
        vic::MEMORY.write(NEXT.get());
        vic::set_scroll_x(SCROLL.get());
        READY.set(0);
        SINCE.set(0);
    } else {
        SINCE.set(n);
    }
}

/// The raster table: one entry, `below_screen` at line 252.
static TABLE: [Raster; 1] = [Raster::new(252, below_screen)];

fn start() {
    vic::BORDER.write(Color::Black);
    vic::BACKGROUND0.write(Color::Black);
    // The font: the C64's characters with lower case, where capitals are 65 to 90, as in ASCII.
    mem::copy_char_rom(mem::CharSet::LowerUpper, 0x8000);
    // The 8 KB under the KERNAL, for the scroller's tables and the letters' code.
    let area = mem::claim_under_kernal().region();
    // A band of 6 rows in the two sets, letters from the font at $8000, the wave, and code for each sign
    // of the message. Writing the code takes a moment: about 20,000 cycles a letter.
    let mut scroller = fx::SineScroller::new(SETS, 6, 0x8000, &WAVE, MESSAGE, area);
    // SAFETY: the screen at $8800 (above the program; show checks it, too).
    unsafe { core::ptr::write_bytes(SCREEN as *mut u8, 255, 1000) };
    // The band's codes into rows 9 to 14; the rest of the screen shows character 255.
    scroller.show(SCREEN, 9);
    for set in SETS {
        // SAFETY: character 255 of both sets, which the band never uses (it has 0 to 239): empty.
        unsafe { core::ptr::write_bytes((set + 8 * 255) as *mut u8, 0, 8) };
    }
    for i in 0..1000u16 {
        // SAFETY: the colour RAM.
        unsafe { ((0xD800 + i) as *mut u8).write_volatile(RAINBOW[(i % 40 / 5) as usize] as u8) };
    }
    VideoLayout::text(SCREEN, scroller.shown()).apply();
    // 38 columns: the border hides the columns where letters come in and go while the band scrolls.
    vic::CONTROL2.modify(|c| c - vic::Control2::COLS40);
    irq::install();
    // The KERNAL's 60 Hz tick (keyboard, clock) would take time from the drawing.
    irq::set_kernal_tick(false);
    irq::set_rasters(&TABLE);
    let mut first = 0usize; // the message's letter in the first column
    let mut fine = 0u8; // dots scrolled to the left, 0 to 7
    let mut along = 0u8; // how far the wave has moved along the screen
    loop {
        // The letters 2 dots a picture to the left; the wave 1 step to the right. With the fine
        // scrolling s = 7 - fine the letters stand s dots to the right: the phase + s keeps the wave
        // where it is on the screen.
        let text: &[u8; 40] = LOOPED[first..first + 40].try_into().unwrap();
        let scroll = 7 - fine;
        // Into the set the VIC doesn't show: 16,000 to 27,000 cycles.
        scroller.draw(text, along.wrapping_add(scroll));
        // That set, and this fine scrolling, for the interrupt to swap in.
        NEXT.set(VideoLayout::text(SCREEN, scroller.flip()).pointers());
        SCROLL.set(scroll);
        READY.set(1);
        // The interrupt clears READY when it has swapped: then the other set is free to draw into.
        while READY.get() != 0 {}
        // 2 dots a picture; after 8 the text moves on by a letter.
        fine += 2;
        if fine == 8 {
            fine = 0;
            first = if first + 1 == MESSAGE.len() { 0 } else { first + 1 };
        }
        along = along.wrapping_sub(1);
    }
}
