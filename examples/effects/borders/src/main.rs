//! Open borders: sprites where the C64 can't show any. Eight balls fly through the border above and
//! below the text, from the left edge of the picture to the right one.
#![no_std]
#![no_main]

// The IDE writes src/assets.rs from the files in assets/: here balls.sprites.ron.
mod assets;

use assets::balls::BALL;
use c64::prelude::*;
use Color::*;

c64::main!(start);

// One entry: at the end of line 248 it tricks the VIC, so that it forgets to switch the border on, and
// keeps the side borders open for the most lines there are, down to line 47 of the next picture.
static TABLE: [Raster; 1] = [fx::open_borders(fx::MOST_SIDE_LINES)];

static COLORS: [Color; 8] = [Red, Orange, Yellow, LightGreen, Cyan, LightBlue, Purple, LightRed];

/// Up and down by 12 lines, as a sine; 64 steps.
static BOB: [u8; 64] = {
    let mut t = [0; 64];
    let quarter: [u8; 16] = [0, 1, 2, 3, 5, 6, 7, 8, 8, 9, 10, 10, 11, 11, 12, 12];
    let mut i = 0;
    while i < 16 {
        t[i] = 12 + quarter[i];
        t[31 - i] = 12 + quarter[i];
        t[32 + i] = 12 - quarter[i];
        t[63 - i] = 12 - quarter[i];
        i += 1;
    }
    t
};

const SPRITES: [Sprite; 8] = [Sprite::S0, Sprite::S1, Sprite::S2, Sprite::S3, Sprite::S4, Sprite::S5, Sprite::S6, Sprite::S7];

fn start() {
    // Black: in an open border the VIC shows the background colour, with a pattern of dots from the
    // last byte of its memory. On black nobody sees them.
    vic::BORDER.write(Blue);
    vic::BACKGROUND0.write(Black);
    let balls = BALL.load();
    screen::clear();
    screen::set_text_color(LightBlue);
    screen::move_to(5, 10);
    screen::print("The border is no wall: the VIC");
    screen::move_to(5, 11);
    screen::print("switches it on at line 251, and");
    screen::move_to(5, 12);
    screen::print("forgets it if a register changes");
    screen::move_to(5, 13);
    screen::print("in the right clock cycle.");
    for (sprite, color) in SPRITES.iter().zip(COLORS) {
        let mut ball = balls.figure(*sprite);
        ball.actor().set_color(color);
        // On, with its shape; the place comes below, straight into the VIC's registers: a figure's
        // place stops at the screen's edge.
        ball.show_at(0, 0);
    }
    irq::start_stable_timer();
    irq::set_rasters(&TABLE);

    let mut time = 0u16;
    loop {
        // In the text's area: the open border's work is done, and the next one is far.
        vic::wait_line(100);
        time += 1;
        for (k, sprite) in SPRITES.iter().enumerate() {
            // X 0 to 399, all of the picture's width. Y is 8 bits: a ball at Y 12 is drawn at line
            // 13, in the upper border, and at line 269, in the lower one.
            let x = (time * 2 + k as u16 * 50) % 400;
            let y = BOB[(time as usize + k * 8) % 64];
            vic::set_sprite_pos(*sprite, x, y);
        }
    }
}
