//! Your first sprite: change it as the lesson asks, then Build > Check Exercise.
#![no_std]
#![no_main]

// The IDE writes src/assets.rs from the files in assets/: here game.sprites.ron.
mod assets;

use assets::game::BIRD;
use c64::prelude::*;

c64::main!(start);

fn start() {
    vic::BACKGROUND0.write(Color::LightBlue);
    screen::clear();
    // The bird's shapes go into memory, and sprite 1 shows them.
    let mut bird = BIRD.load().figure(Sprite::S1);
    bird.show_at(40, 30);
    loop {}
}
