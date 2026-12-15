//! Coin cave: a small game made with every editor of the IDE. The title picture comes from the image
//! editor, the cave from the map editor, the ship and the coins from the sprite editor, the tune and the
//! sounds from the tracker.
//!
//! Joystick in port 2: up and down. Without one the ship steers by itself.
#![no_std]
#![no_main]

// The IDE writes src/assets.rs from the files in assets/.
mod assets;

use assets::cave::{CAVE, CAVE_COIN, flags};
use assets::game::{BANG, COIN, SHIP};
use assets::{Figure, Scroller, music};
use c64::prelude::*;

c64::main!(start);

/// The ship stays at this place of the screen, from its left edge; the cave moves.
const SHIP_X: u16 = 48;
/// The cave is 192 dots high; a sprite 21.
const LOWEST: u16 = 192 - 21;
/// Coins on the screen at once at most: they are 256 dots apart in the map. A power of 2: then
/// `i % SHOWN` is one AND, else a division, and that costs the 6502 hundreds of cycles.
const SHOWN: usize = 2;
/// The frames in which the map moves by a character: x % 8 is this.
const STEP: u16 = 0;

fn start() {
    // Once: the tune then plays on, and the SDK keeps its memory at $A000 for it. (A second
    // play() after the map has taken memory finds that memory taken.)
    music::TITLE.play();
    loop {
        title();
        let (coins, through) = play();
        result(coins, through);
    }
}

/// The picture, for three seconds or until somebody presses fire or a key.
fn title() {
    assets::title::PICTURE.show();
    keyboard::clear();
    for _ in 0..150 {
        vic::wait_frames(1);
        if joystick::port2().fire() || keyboard::key().is_some() {
            break;
        }
    }
}

/// One flight through the cave: the coins' points, and whether the ship came through.
fn play() -> (u8, bool) {
    let mut view = CAVE.show(0, 0);
    // The shapes go where the VIC sees the map: anew for each flight, the room of the last one is free.
    Shapes::free_all();
    let mut ship = SHIP.load().figure(Sprite::S0);
    let coin = COIN.load();
    let mut coins = [coin.figure(Sprite::S1), coin.figure(Sprite::S2)];
    let mut bang = BANG.load().figure(Sprite::S3);
    let mut taken = [false; CAVE_COIN.len()];
    let (mut x, mut y, mut points) = (0u16, 80u16, 0u8);
    let mut goal = y;
    let mut first = 0;
    // On; place() below only moves them.
    ship.show();
    let end = CAVE.width() - 320;

    loop {
        // Steering: the joystick, or the autopilot.
        let stick = joystick::port2();
        if x % 8 == 4 {
            // Once for each column of characters: the map changes only there. Not in a frame with a
            // step of the map, see below.
            goal = autopilot(x + SHIP_X);
        }
        let dy = if stick.up() {
            -2
        } else if stick.down() {
            2
        } else {
            (goal as i16 - y as i16).clamp(-2, 2)
        };
        y = (y as i16 + dy).clamp(0, LOWEST as i16) as u16;

        // One dot further: scroll_to waits for the next picture.
        x += 1;
        view.scroll_to(x, 0);
        if x % 8 == STEP {
            // The map has moved by a character: scroll_to has copied the screen and its colours, and
            // that takes most of a frame. Everything else waits for the next one; for one frame the
            // sprites are a dot behind the map, nobody sees that.
            continue;
        }
        let ship_x = x + SHIP_X;
        view.place(&mut ship, ship_x, y);

        // A frame has 19,656 cycles, and scroll_to needs a good part of them to prepare the next
        // character step while it waits. So the rest is done in turns: the coins in one frame, the
        // rock in the next. A coin is a dot behind the map then, nobody sees that.
        if x % 2 == 1 {
            points += coins_near(&view, &mut coins, &ship, (x, y), &mut first, &mut taken);
            continue;
        }

        // The rock: where the map's characters have the flag SOLID. The nose, and the wings above and below.
        let solid = |px: u16, py: u16| CAVE.flags_at(px, py) & flags::SOLID != 0;
        if solid(ship_x + 23, y + 10) || solid(ship_x + 8, y + 3) || solid(ship_x + 8, y + 17) {
            music::BOOM.play();
            ship.hide();
            bang.set_frame(0);
            bang.show();
            view.place(&mut bang, ship_x, y);
            while bang.animate() {
                view.scroll_to(x, 0);
            }
            for _ in 0..50 {
                view.scroll_to(x, 0);
            }
            bang.hide();
            coins.iter_mut().for_each(Figure::hide);
            view.leave();
            return (points, false);
        }
        if x >= end {
            ship.hide();
            coins.iter_mut().for_each(Figure::hide);
            view.leave();
            return (points, true);
        }
    }
}

/// Shows the coins that are on the screen, each on one of two sprites; the points of one the ship
/// touches. `x`: the screen's left edge in the map, `y` the ship's place. `first`: the first coin
/// that isn't behind the screen yet.
fn coins_near<const N: usize>(view: &Scroller<N>, coins: &mut [Figure; SHOWN], ship: &Figure, (x, y): (u16, u16), first: &mut usize, taken: &mut [bool]) -> u8 {
    // In the map they come in the order of x: looking at all of them in each frame would cost
    // more time than we have.
    while CAVE_COIN.get(*first).is_some_and(|c| c.x + 24 < x) {
        *first += 1;
    }
    let ship_x = x + SHIP_X;
    let mut points = 0;
    let mut shown = [false; SHOWN];
    for (i, c) in CAVE_COIN.iter().enumerate().skip(*first).take(SHOWN) {
        if c.x > x + 320 {
            break;
        }
        if taken[i] {
            continue;
        }
        let figure = &mut coins[i % SHOWN];
        view.place(figure, c.x, c.y);
        if !figure.actor().is_shown() {
            // Only when it comes: show() sets its shape anew, and that costs time.
            figure.show();
        }
        // Dot by dot only when it is near: touches() compares the shapes.
        if c.x.abs_diff(ship_x) < 24 && c.y.abs_diff(y) < 21 && ship.touches(figure) {
            taken[i] = true;
            points += c.value;
            music::COIN.play();
        } else {
            shown[i % SHOWN] = true;
        }
    }
    for (on, figure) in shown.iter().zip(coins.iter_mut()) {
        if *on {
            figure.animate();
        } else {
            figure.hide();
        }
    }
    points
}

/// Where the ship wants to be: in the middle of the way 56 dots ahead. The rock in this cave is made
/// of whole tiles, so it asks every 16 dots, not every 8: each question costs time.
fn autopilot(x: u16) -> u16 {
    let ahead = x + 56;
    let mut top = 0;
    while top < LOWEST && CAVE.flags_at(ahead, top) & flags::SOLID != 0 {
        top += 16;
    }
    let mut bottom = 191;
    while bottom > top && CAVE.flags_at(ahead, bottom) & flags::SOLID != 0 {
        bottom -= 16;
    }
    ((top + bottom) / 2).saturating_sub(10).min(LOWEST)
}

fn result(points: u8, through: bool) {
    vic::BORDER.write(Color::Black);
    vic::BACKGROUND0.write(Color::Black);
    screen::set_text_color(Color::Yellow);
    screen::clear();
    screen::move_to(0, 10);
    screen::print(if through { "   Through the cave!\n\n" } else { "   The ship hit the rock.\n\n" });
    screen::print("   Coins: ");
    print_number(points);
    screen::print(" points");
    vic::wait_frames(150);
}

/// Without `println!`: Rust's formatting of numbers would take 4 KB, the music's place.
fn print_number(n: u8) {
    let digits = [b'0' + n / 100, b'0' + n / 10 % 10, b'0' + n % 10];
    let first = digits.iter().position(|&d| d != b'0').unwrap_or(2);
    // Digits are ASCII, and so text.
    screen::print(core::str::from_utf8(&digits[first..]).unwrap_or("?"));
}
