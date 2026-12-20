//! Sprites from the sprite editor: two birds fly, a ball falls and bounces, and where the ball meets a
//! bird there is a bang.
//!
//! A sprite is a picture of 24 x 21 dots that the VIC shows on top of the screen, anywhere, without
//! touching the screen's memory: moving it means writing two numbers. The C64 has eight of them.
#![no_std]
#![no_main]

// The IDE writes src/assets.rs from the files in assets/: here game.sprites.ron.
// Open assets/game.sprites.ron to see and change the three sprites in the sprite editor.
mod assets;

// The three sprites of that file, by the names they have in the editor.
use assets::game::{BALL, BANG, BIRD};
use c64::prelude::*;

c64::main!(start);

/// The ball's place and speed, in quarters of a dot: so it can be slower than a dot per picture.
///
/// `i16`: a whole number from -32,768 to 32,767, with a sign, because speeds go up and down and a place
/// can be left of or above the screen.
struct Ball {
    x: i16,
    y: i16,
    dx: i16,
    dy: i16,
}

/// The floor and the walls for the ball, in dots: the screen is 320 x 200, a sprite 24 x 21.
///
/// A place is a sprite's top left corner, so the ball stands on the floor when its corner is 21 dots
/// above the bottom, and touches the right wall when its corner is 24 dots left of the edge.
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
    // Where two overlap, the lower number is in front: the birds (0, 1) fly before the ball (2).
    let birds = BIRD.load();
    let mut first = birds.figure(Sprite::S0);
    let mut second = birds.figure(Sprite::S1);
    let mut ball = BALL.load().figure(Sprite::S2);
    let mut bang = BANG.load().figure(Sprite::S3);
    // Places in dots, from the screen's top left corner. The second bird starts with its third frame,
    // so the two don't flap in step.
    first.show_at(0, 70);
    second.show_at(200, 130);
    second.set_frame(2);
    // The ball starts at (150, 30), still, moving 5 quarters of a dot to the right per picture.
    let mut b = Ball { x: 150 * 4, y: 30 * 4, dx: 5, dy: 0 };
    ball.show_at(150, 30);
    // Whether the bang is being shown.
    let mut banging = false;

    loop {
        // Once per picture: everything below changes while the VIC draws the border, unseen.
        vic::wait_frames(1);
        // The birds: one flies to the right, the other to the left, and both flap their wings.
        // A bird that has left the screen starts again outside the other side: 24 dots is its width.
        first.move_by(2, 0);
        if first.x() > 330 {
            first.move_to(-24, 70);
        }
        second.move_by(-1, 0);
        if second.x() < -24 {
            second.move_to(330, 130);
        }
        // The next frame when its time has come, as set in the editor (hold, play).
        first.animate();
        second.animate();

        // The ball falls faster each picture, and bounces off the floor and the walls.
        // dy grows by a quarter dot per picture: that is gravity.
        b.dy += 1;
        b.x += b.dx;
        b.y += b.dy;
        if b.y > FLOOR * 4 {
            // On the floor, never in it; up again with 9/10 of the speed.
            b.y = FLOOR * 4;
            b.dy = -b.dy * 9 / 10;
            if b.dy > -20 {
                b.dy = -44; // a new jump before it lies still
            }
        }
        if b.x < 0 || b.x > WALL * 4 {
            // Off a wall: the other way, and back inside.
            b.dx = -b.dx;
            b.x = b.x.clamp(0, WALL * 4);
        }
        // From quarters to dots for the sprite.
        ball.move_to(b.x / 4, b.y / 4);

        // A bang where the ball touches a bird: dots on dots, not only the boxes.
        if !banging && (ball.touches(&first) || ball.touches(&second)) {
            // From its first frame, at the ball's place.
            bang.set_frame(0);
            bang.show_at(ball.x(), ball.y());
            banging = true;
        }
        // The bang plays once; `animate` gives false after its last frame.
        if banging && !bang.animate() {
            bang.hide();
            banging = false;
        }
    }
}
