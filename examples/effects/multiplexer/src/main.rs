//! A sprite multiplexer: 24 balls on the VIC's 8 sprites, in two rings that turn against each other.
//! The VIC draws a sprite on 21 lines; further down it draws the same sprite again, somewhere else,
//! if somebody has moved it in time.
//!
//! README.md has the drawings: which of the VIC's sprites draws which ball, and where the circles come from.
#![no_std]
#![no_main]

// The IDE writes src/assets.rs from the files in assets/: here balls.sprites.ron.
mod assets;

use assets::balls::BALL;
use c64::prelude::*;
// The colours by their names alone: `Red` instead of `Color::Red`.
use Color::*;

c64::main!(start);

/// From line 8 down to the lower border the multiplexer moves the sprites, in its own interrupts. 256: down
/// to the lower border; a smaller number leaves the lines below it for another entry of the table.
static TABLE: [Raster; 1] = [fx::multiplexer(256)];

/// How many balls: 16 in the outer ring, 8 in the inner one. `fx::MULTIPLEXED` (32) is the most.
const BALLS: u8 = 24;
/// Eight colours; ball n gets `COLORS[n % 8]`.
static COLORS: [Color; 8] = [Red, Orange, Yellow, LightGreen, Cyan, LightBlue, Purple, LightRed];

/// A circle, 64 steps: the sine from 0 to 1 in a quarter, times 64. Computed while the program is
/// compiled: `const` code with `while`, because `for` isn't allowed there.
static SINE: [i8; 64] = {
    // A quarter, 0 up to 64, written by hand; the loop mirrors it into the other three quarters.
    let quarter: [i8; 17] = [0, 6, 12, 18, 24, 30, 35, 40, 45, 49, 53, 56, 59, 61, 62, 63, 64];
    let mut t = [0; 64];
    let mut i = 0;
    while i < 16 {
        t[i] = quarter[i];
        t[16 + i] = quarter[16 - i];
        t[32 + i] = -quarter[i];
        t[48 + i] = -quarter[16 - i];
        i += 1;
    }
    t
};

/// The sine of step `a` (64 steps a circle), -64 to 64.
fn sin(a: usize) -> i16 {
    SINE[a % 64] as i16
}

/// The cosine: the sine a quarter (16 steps) further.
fn cos(a: usize) -> i16 {
    SINE[(a + 16) % 64] as i16
}

fn start() {
    vic::BORDER.write(Black);
    vic::BACKGROUND0.write(Black);
    // The shapes first: they can move the text to another place, and the multiplexer must know it.
    let shapes = BALL.load().shapes();
    screen::clear();
    screen::set_text_color(Gray);
    screen::move_to(8, 0);
    screen::print("24 balls, 8 sprites");
    // All 32 of the multiplexer's sprites hidden; ours get the ball's shape and a colour.
    let mut sprites = fx::Multiplexer::new();
    for n in 0..BALLS {
        sprites.set_shape(n, shapes, 0);
        sprites.set_color(n, COLORS[n as usize % 8]);
    }
    // The stable timer lets the multiplexer's interrupts wait for their line exactly.
    irq::start_stable_timer();
    irq::set_rasters(&TABLE);

    // Counts the pictures, 0 to 63 and again: both rings use it only as a step of the circle, `% 64`.
    // (Counting on forever would overflow: a `usize` has 16 bits on the C64.)
    let mut time = 0usize;
    loop {
        vic::wait_frames(1);
        time = (time + 1) % 64;
        for n in 0..BALLS as usize {
            // The outer ring: 16 balls, 80 dots across from the middle and 64 lines; the inner one:
            // 8 balls, turning the other way, half as big. Shifts, not divisions: the 6502 can't
            // divide, a division is a loop of hundreds of cycles.
            // `angle`: the outer balls 4 steps apart (16 x 4 = 64, a circle), the inner ones 8 apart and the
            // other way round (128 keeps it above 0). `>> 2` is a division by 4: 64 * 5 / 4 = 80 dots.
            let (angle, shift) = if n < 16 { (time + n * 4, 2) } else { (128 - time % 64 + n * 8, 3) };
            // Around (148, 90): a ball's middle is 12 dots right and 10 down from its place, (160, 100) is
            // the middle of the screen.
            let x = 148 + ((cos(angle) * 5) >> shift);
            let y = 90 + ((sin(angle) * 4) >> shift);
            sprites.move_to(n as u8, x, y);
        }
        // Sorts them from top to bottom for the next picture. Where more than 8 share lines, the
        // lowest are left out for this picture: they flicker. In these rings 6 at most share a line,
        // and all 24 are shown. `show()` returns how many it shows.
        sprites.show();
    }
}
