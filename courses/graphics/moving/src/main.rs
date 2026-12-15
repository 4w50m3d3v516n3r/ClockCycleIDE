//! Flying: change it as the lesson asks, then Build > Check Exercise.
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
    let mut bird = BIRD.load().figure(Sprite::S0);
    bird.show_at(0, 70);
    loop {
        vic::wait_frames(1);
    }
}
