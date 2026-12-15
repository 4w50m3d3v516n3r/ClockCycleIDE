//! Sprites from the sprite editor: two birds fly, a ball falls and bounces, and where the ball meets a
//! bird there is a bang.
#![no_std]
#![no_main]

// The IDE writes src/assets.rs from the files in assets/: here game.sprites.ron.
mod assets;

use assets::game::{BALL, BANG, BIRD};
use c64::prelude::*;

c64::main!(start);

/// The ball's place and speed, in quarters of a dot: so it can be slower than a dot per picture.
struct Ball {
    x: i16,
    y: i16,
    dx: i16,
    dy: i16,
}

/// The floor and the walls for the ball, in dots: the screen is 320 x 200, a sprite 24 x 21.
const FLOOR: i16 = 200 - 21;
const WALL: i16 = 320 - 24;

fn start() {
    vic::BORDER.write(Color::Blue);
    vic::BACKGROUND0.write(Color::LightBlue);
    screen::set_text_color(Color::Blue);
    screen::clear();
    println!(" Two birds, a ball that bounces,");
    println!(" and a bang where they meet");

    // The shapes go into memory once; each figure is one of the VIC's eight sprites.
    let birds = BIRD.load();
    let mut first = birds.figure(Sprite::S0);
    let mut second = birds.figure(Sprite::S1);
    let mut ball = BALL.load().figure(Sprite::S2);
    let mut bang = BANG.load().figure(Sprite::S3);
    first.show_at(0, 70);
    second.show_at(200, 130);
    second.set_frame(2);
    let mut b = Ball { x: 150 * 4, y: 30 * 4, dx: 5, dy: 0 };
    ball.show_at(150, 30);
    let mut banging = false;

    loop {
        vic::wait_frames(1);
        // The birds: one flies to the right, the other to the left, and both flap their wings.
        first.move_by(2, 0);
        if first.x() > 330 {
            first.move_to(-24, 70);
        }
        second.move_by(-1, 0);
        if second.x() < -24 {
            second.move_to(330, 130);
        }
        first.animate();
        second.animate();

        // The ball falls faster each picture, and bounces off the floor and the walls.
        b.dy += 1;
        b.x += b.dx;
        b.y += b.dy;
        if b.y > FLOOR * 4 {
            b.y = FLOOR * 4;
            b.dy = -b.dy * 9 / 10;
            if b.dy > -20 {
                b.dy = -44; // a new jump before it lies still
            }
        }
        if b.x < 0 || b.x > WALL * 4 {
            b.dx = -b.dx;
            b.x = b.x.clamp(0, WALL * 4);
        }
        ball.move_to(b.x / 4, b.y / 4);

        // A bang where the ball touches a bird: dots on dots, not only the boxes.
        if !banging && (ball.touches(&first) || ball.touches(&second)) {
            bang.set_frame(0);
            bang.show_at(ball.x(), ball.y());
            banging = true;
        }
        if banging && !bang.animate() {
            bang.hide();
            banging = false;
        }
    }
}
