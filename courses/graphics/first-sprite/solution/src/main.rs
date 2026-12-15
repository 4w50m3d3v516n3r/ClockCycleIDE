//! Your first sprite: the bird as sprite 1, the ball as sprite 0.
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
    // The bird's shapes go into memory, and sprite 1 shows them.
    let mut bird = BIRD.load().figure(Sprite::S1);
    bird.show_at(40, 30);
    let mut ball = BALL.load().figure(Sprite::S0);
    ball.show_at(100, 80);
    loop {}
}
