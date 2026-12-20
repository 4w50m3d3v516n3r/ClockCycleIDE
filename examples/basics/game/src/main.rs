//! Coin cave: a small game made with every editor of the IDE. The title picture comes from the image
//! editor, the cave from the map editor, the ship and the coins from the sprite editor, the tune and the
//! sounds from the tracker.
//!
//! Joystick in port 2: up and down. Without one the ship steers by itself.
//!
//! The work of a frame is shared out so that the cave moves by a dot in each: README.md has the
//! drawings and the numbers.
#![no_std]
#![no_main]

// The IDE writes src/assets.rs from the files in assets/: a module for each file.
mod assets;

// From cave.tiles.ron: the map, its objects of the kind COIN, and the characters' flags.
use assets::cave::{CAVE, CAVE_COIN, flags};
// From game.sprites.ron: the three sprites.
use assets::game::{BANG, COIN, SHIP};
// The types of the generated code, and music.song.ron (its COIN is music::COIN, not the sprite).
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
    // A PETSCII picture from the image editor: characters and colours on the text screen.
    assets::title::PICTURE.show();
    // Keys pressed during the last flight don't count.
    keyboard::clear();
    // 150 frames: three seconds.
    for _ in 0..150 {
        vic::wait_frames(1);
        if joystick::port2().fire() || keyboard::key().is_some() {
            break;
        }
    }
}

/// One flight through the cave: the coins' points, and whether the ship came through.
fn play() -> (u8, bool) {
    // The cave's characters and colours, its top left corner on the screen.
    let mut view = CAVE.show(0, 0);
    // The shapes go where the VIC sees the map: anew for each flight, the room of the last one is free.
    Shapes::free_all();
    let mut ship = SHIP.load().figure(Sprite::S0);
    let coin = COIN.load();
    let mut coins = [coin.figure(Sprite::S1), coin.figure(Sprite::S2)];
    let mut bang = BANG.load().figure(Sprite::S3);
    // Which coins the ship has taken: one for each coin in the map.
    let mut taken = [false; CAVE_COIN.len()];
    // x: the cave's dot at the screen's left edge. y: the ship's place from the top. The points: u8,
    // the cave's coins are worth 14.
    let (mut x, mut y, mut points) = (0u16, 80u16, 0u8);
    // Where the autopilot wants the ship.
    let mut goal = y;
    // The first coin that isn't behind the screen yet: they come in the order of x.
    let mut first = 0;
    // On; place() below only moves them.
    ship.show();
    // Through the cave: when the screen's left edge is 320 dots before its end. The last tile stays
    // behind the right border: the screen shows 304 dots while it scrolls.
    let end = CAVE.width() - 320;

    loop {
        // Steering: the joystick, or the autopilot.
        let stick = joystick::port2();
        if x % 8 == 4 {
            // Once for each column of characters: the map changes only there. Not in a frame with a
            // step of the map, see below.
            goal = autopilot(x + SHIP_X);
        }
        // Up or down by 2 dots a frame; the autopilot by as much as it needs, 2 at most.
        let dy = if stick.up() {
            -2
        } else if stick.down() {
            2
        } else {
            (goal as i16 - y as i16).clamp(-2, 2)
        };
        // i16 for the sum, which can be below 0 for a moment; then between the top and the lowest place.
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
        // The ship's place in the map: the screen's left edge and its place on the screen.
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
            // Hit: the crash on voice 3, the bang where the ship was, while the map stands still.
            music::BOOM.play();
            ship.hide();
            bang.set_frame(0);
            bang.show();
            view.place(&mut bang, ship_x, y);
            // scroll_to at the same place: nothing moves, but it waits for the next frame.
            while bang.animate() {
                view.scroll_to(x, 0);
            }
            // One second more.
            for _ in 0..50 {
                view.scroll_to(x, 0);
            }
            bang.hide();
            coins.iter_mut().for_each(Figure::hide);
            // Back to the normal text screen, for the title and the result.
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
    // The next two coins at most; `c.x`, `c.y`: the coin's place in the map, `c.value` its points.
    for (i, c) in CAVE_COIN.iter().enumerate().skip(*first).take(SHOWN) {
        // Not on the screen yet: the ones after it aren't either.
        if c.x > x + 320 {
            break;
        }
        if taken[i] {
            continue;
        }
        // Coin i on sprite i % 2: two coins on the screen never have the same.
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
    // Turn the coins that are shown; hide a sprite that has no coin now.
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
    // From the top down to the first place without rock, a tile at a time.
    let mut top = 0;
    while top < LOWEST && CAVE.flags_at(ahead, top) & flags::SOLID != 0 {
        top += 16;
    }
    // From the bottom (the cave's last line) up.
    let mut bottom = 191;
    while bottom > top && CAVE.flags_at(ahead, bottom) & flags::SOLID != 0 {
        bottom -= 16;
    }
    // The middle, 10 dots higher: the ship's place is its top, its middle is 10 dots lower.
    ((top + bottom) / 2).saturating_sub(10).min(LOWEST)
}

/// The points on the text screen, for three seconds.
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
    // Hundreds, tens and ones as the characters '0' to '9'.
    let digits = [b'0' + n / 100, b'0' + n / 10 % 10, b'0' + n % 10];
    // Without the zeros in front, but at least the last digit: 7, not 007.
    let first = digits.iter().position(|&d| d != b'0').unwrap_or(2);
    // Digits are ASCII, and so text.
    screen::print(core::str::from_utf8(&digits[first..]).unwrap_or("?"));
}
