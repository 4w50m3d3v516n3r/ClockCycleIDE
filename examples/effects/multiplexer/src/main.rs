//! A sprite multiplexer: 24 balls on the VIC's 8 sprites, in two rings that turn against each other.
//! The VIC draws a sprite on 21 lines; further down it draws the same sprite again, somewhere else,
//! if somebody has moved it in time.
#![no_std]
#![no_main]

// The IDE writes src/assets.rs from the files in assets/: here balls.sprites.ron.
mod assets;

use assets::balls::BALL;
use c64::prelude::*;
use Color::*;

c64::main!(start);

/// From line 8 down to the lower border the multiplexer moves the sprites, in its own interrupts.
static TABLE: [Raster; 1] = [fx::multiplexer(256)];

const BALLS: u8 = 24;
static COLORS: [Color; 8] = [Red, Orange, Yellow, LightGreen, Cyan, LightBlue, Purple, LightRed];

/// A circle, 64 steps: the sine from 0 to 1 in a quarter, times 64.
static SINE: [i8; 64] = {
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

fn sin(a: usize) -> i16 {
    SINE[a % 64] as i16
}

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
    let mut sprites = fx::Multiplexer::new();
    for n in 0..BALLS {
        sprites.set_shape(n, shapes, 0);
        sprites.set_color(n, COLORS[n as usize % 8]);
    }
    irq::start_stable_timer();
    irq::set_rasters(&TABLE);

    let mut time = 0usize;
    loop {
        vic::wait_frames(1);
        time += 1;
        for n in 0..BALLS as usize {
            // The outer ring: 16 balls, 80 dots across from the middle and 64 lines; the inner one:
            // 8 balls, turning the other way, half as big. Shifts, not divisions: the 6502 can't
            // divide, a division is a loop of hundreds of cycles.
            let (angle, shift) = if n < 16 { (time + n * 4, 2) } else { (128 - time % 64 + n * 8, 3) };
            let x = 148 + ((cos(angle) * 5) >> shift);
            let y = 90 + ((sin(angle) * 4) >> shift);
            sprites.move_to(n as u8, x, y);
        }
        // Sorts them from top to bottom for the next picture. Where more than 8 share lines, the
        // lowest are left out for this picture: they flicker.
        sprites.show();
    }
}
