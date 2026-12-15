//! Flying: the bird crosses the screen again and again, flapping its wings.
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
        bird.move_by(2, 0);
        bird.animate();
        if bird.x() > 330 {
            bird.move_to(-24, 70);
        }
    }
}
