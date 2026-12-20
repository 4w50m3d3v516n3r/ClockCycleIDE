//! VSP, "variable screen position": the whole screen slides to the left, smoothly and without end, and not a
//! byte of it is copied. fx::vsp lets the VIC begin the screen 0 to 39 characters further on in its memory;
//! the fine scrolling ($D016) moves it by single dots in between. Copying 1,000 characters and 1,000
//! colours for each step would take about 20,000 cycles, more than a picture: here it is two writes.
//!
//! Every row flows into the one above: where a row ends, the beginning of the next one shows. So all 25
//! rows hold the same 40 characters, and the colour RAM, which moves along, the same 40 colours: then a
//! step from 39 back to 0 characters looks like one more step. The AGSP example scrolls a world of its own
//! instead.
//!
//! VSP can corrupt memory on some C64s (`docs/effects/vsp.md` in the SDK): here only the screen would
//! suffer. After the SDK's picture test `fx_vsp` (MIT or Apache-2.0).
//!
//! README.md has the drawings: the VSP line in cycles with the bytes each row shows, and the screen moving.
#![no_std]
#![no_main]

use c64::prelude::*;

c64::main!(start);

/// The screen in the VIC's bank 2: its last byte, $BFFF, is what the VIC shows where it begins no row, far
/// above the program. The C64's characters with small letters are at $9800 for the VIC.
const SCREEN: u16 = 0x8400;
const CHARS: u16 = 0x9800;

/// What every row shows: 40 characters, and a colour for each.
const FRIEZE: [u8; 40] = screen::codes(" Not a byte moves * VSP * DMA delay *   ", 0);
/// The colours, 5 columns each: they move with the characters, since the colour RAM is read the same way.
const RAINBOW: [Color; 8] = [Color::Red, Color::Orange, Color::Yellow, Color::LightGreen, Color::Cyan, Color::LightBlue, Color::Purple, Color::LightRed];

/// The raster table: the VSP entry. It comes at line 40 and writes $D011 in line 50, in cycle 53 − chars.
static LIST: Copper<1> = Copper::new([fx::vsp(0)]);

fn start() {
    vic::BORDER.write(Color::Black);
    vic::BACKGROUND0.write(Color::Black);
    // SAFETY: $BFFF lies above the program and below its stack.
    unsafe { core::ptr::write_volatile(0xBFFF as *mut u8, 0) };
    // All 1,024 bytes: the VIC reads past the 1,000th when the screen begins further on.
    for j in 0..1024u16 {
        mem::ram_write(SCREEN + j, FRIEZE[(j % 40) as usize]);
        // SAFETY: the colour RAM's 1,024 places.
        unsafe { ((0xD800 + j) as *mut u8).write_volatile(RAINBOW[(j % 40 / 5) as usize] as u8) };
    }
    // The VIC's bank 2, the screen, and the character ROM's second half as the VIC sees it at $9800.
    VideoLayout::text(SCREEN, CHARS).apply();
    // 38 columns hide the edges while the fine scrolling moves them.
    vic::CONTROL2.modify(|c| c - vic::Control2::COLS40);
    LIST.start();
    let mut chars = 0u8; // characters the screen begins further on, 0 to 39
    let mut fine = 7u8; // dots to the right, 7 to 0
    loop {
        // Below the screen: both change for the next picture together, or one picture would show them torn.
        vic::wait_line(251);
        // The entry with the new place: chars 0 to 39.
        LIST.set(0, fx::vsp(chars));
        vic::set_scroll_x(fine);
        // One dot a picture to the left: 7, 6, ... 0, then a character further on and 7 again.
        if fine == 0 {
            fine = 7;
            chars = if chars == 39 { 0 } else { chars + 1 };
        } else {
            fine -= 1;
        }
    }
}
