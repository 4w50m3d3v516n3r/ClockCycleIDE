//! Keeping score: 10 points for each bounce.
#![no_std]
#![no_main]

// The IDE writes src/assets.rs from the files in assets/: here game.sprites.ron.
mod assets;

use assets::game::BALL;
use c64::prelude::*;

c64::main!(start);

/// Where the ball lies on the floor: its top, in dots from the screen's top.
const FLOOR: i16 = 170;

fn start() {
    vic::BACKGROUND0.write(Color::Black);
    screen::clear();
    let mut score: u16 = 0;
    print!("Score: {:05}", score);
    let mut ball = BALL.load().figure(Sprite::S0);
    // In eighths of a dot.
    let mut y: i16 = 0;
    let mut speed: i16 = 0;
    ball.show_at(150, 0);
    loop {
        vic::wait_frames(1);
        // Gravity: a little faster in each frame.
        speed += 1;
        y += speed;
        if y > FLOOR * 8 {
            y = FLOOR * 8;
            // The floor sends it up again, as fast as it came.
            speed = -speed;
            score += 10;
            screen::move_to(0, 0);
            print!("Score: {:05}", score);
        }
        ball.move_to(150, y / 8);
    }
}
