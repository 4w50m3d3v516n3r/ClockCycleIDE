//! Collisions: the ball takes the bird away.
#![no_std]
#![no_main]

// The IDE writes src/assets.rs from the files in assets/: here game.sprites.ron.
mod assets;

use assets::game::{BALL, BIRD};
use c64::prelude::*;

c64::main!(start);

fn start() {
    vic::BACKGROUND0.write(Color::LightBlue);
    screen::clear();
    let mut ball = BALL.load().figure(Sprite::S0);
    let mut bird = BIRD.load().figure(Sprite::S1);
    ball.show_at(0, 100);
    bird.show_at(200, 100);
    loop {
        vic::wait_frames(1);
        ball.move_by(2, 0);
        if ball.touches(&bird) {
            bird.hide();
        }
    }
}
