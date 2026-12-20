//! A tech-tech: a big logo whose lines sway to the side, each one on its own, 50 times a second.
//!
//! The logo is "C64" from the C64's own letters, each dot of them a character: a ball. fx::TechTech
//! writes it into 7 character sets, each one 8 dots further right, and the entry fx::tech_tech changes
//! the set and the fine scrolling in every line of the band. So each line can stand anywhere from 0 to 55
//! dots to the right, while not a byte of the screen moves: the main program only fills 64 places.
//!
//! After the example `tech_tech` of the SDK's `c64-fx` (MIT or Apache-2.0).
//!
//! README.md has the drawings: the seven sets, and the logo as it sways.
#![no_std]
#![no_main]

use c64::prelude::*;

// The stack below $C000: the sets and the screen take all of $C000 to $FFFF, the VIC's last bank.
c64::main!(start, stack_top = 0xC000);
// The KERNAL off: its 8 KB of RAM hold two of the sets.
mem::prepare!(mem::Config::Io);

/// The 7 character sets, 2 KB each: set k has the logo 8k dots further right. Place p of a line is
/// set p >> 3 and fine scrolling p & 7. $D000 to $DFFF is under the chips: the VIC sees RAM there.
const SETS: [u16; 7] = [0xC000, 0xC800, 0xD000, 0xD800, 0xE000, 0xE800, 0xF000];
/// The screen, in the last 2 KB of the bank.
const SCREEN: u16 = 0xF800;
/// The logo's rows: 8 to 15, lines 115 to 178.
const ROW: u8 = 8;
/// The band: 8 rows of 8 lines, one place each.
const LINES: u8 = 64;

/// The raster table: the tech-tech's entry from line 115 for 64 lines. It comes 13 lines early, at 102.
static LIST: Copper<1> = Copper::new([fx::tech_tech(51 + 8 * ROW as u16, LINES)]);
/// Places 1 to 55: 7 sets reach 56 dots.
static WAVE: [u8; 256] = fx::sine(28, 27);
/// Two characters: empty, and a ball, 8 bytes each: $3C is ..####.., $7E .######., $FF ########.
static FONT: [u8; 16] = [0, 0, 0, 0, 0, 0, 0, 0, 0x3C, 0x7E, 0xFF, 0xFF, 0xFF, 0xFF, 0x7E, 0x3C];
/// A colour for each row of balls, in the colour RAM.
const RAINBOW: [Color; 8] = [Color::Red, Color::Orange, Color::Yellow, Color::LightGreen, Color::Cyan, Color::LightBlue, Color::Purple, Color::LightRed];

fn start() {
    vic::BORDER.write(Color::Black);
    vic::BACKGROUND0.write(Color::Black);
    // "C64" in the C64's letters, 3 × 8 dots wide and 8 high: a ball for each dot.
    mem::copy_char_rom(mem::CharSet::UpperGraphics, 0x8000);
    // 24 codes across, 8 rows: 1 where the letter has a dot (a ball), 0 elsewhere.
    let mut logo = [0u8; 8 * 24];
    // The screen codes of C, 6 and 4; each has 8 bytes in the copy, one for each of its lines.
    for (l, code) in [3u16, 54, 52].into_iter().enumerate() {
        for r in 0..8 {
            let dots = mem::ram_read(0x8000 + 8 * code + r as u16);
            for b in 0..8 {
                logo[24 * r + 8 * l + b] = dots >> (7 - b) & 1;
            }
        }
    }
    let mut tech = fx::TechTech::new(&SETS, SCREEN);
    // Code 0 everywhere: empty in all sets.
    mem::fill(SCREEN, 1000, 0);
    // The logo, 24 codes wide, into the 7 sets, and its codes into rows 8 to 15 from column 5: 30 codes a
    // row (24 + 6 for the room to move), 240 in all.
    tech.show(&FONT, &logo, 24, ROW, 5);
    for r in 0..8u16 {
        mem::fill(0xD800 + 40 * (ROW as u16 + r), 40, RAINBOW[r as usize] as u8);
    }
    // Outside the band: the screen and set 0, place 0.
    const LAYOUT: VideoLayout = VideoLayout::text(SCREEN, 0xC000);
    LAYOUT.apply();
    LIST.start();
    // One place for each line of the band, 1 to 55 dots.
    let mut places = [0u8; LINES as usize];
    // Where the wave begins in this picture: a u8 goes round at 256, as the table does.
    let mut angle = 0u8;
    loop {
        fx::sample(&WAVE, angle, 2, &mut places); // half a wave over the 64 lines
        tech.set(&places); // waits for the band: once a picture
        angle = angle.wrapping_add(2);
    }
}
