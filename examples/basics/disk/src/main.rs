//! Disk I/O: three levels are files on the disk, loaded one after the other, and the high score is
//! saved there and read back.
//!
//! The levels are text files in levels/ on the PC; the build puts them on the program's disk, and
//! `file::load` reads them in the program. README.md has the drawings.
#![no_std]
#![no_main]

use c64::prelude::*;

c64::main!(start);

/// The levels' names on the disk: Cargo.toml puts the files from levels/ there.
static LEVELS: [&str; 3] = ["level1", "level2", "level3"];
/// The high score's file: two bytes, written by this program.
const BEST: &str = "best";
/// The text screen's memory: one byte for each of the 40 x 25 places.
const SCREEN: u16 = 0x0400;

fn start() {
    vic::BORDER.write(Color::Brown);
    vic::BACKGROUND0.write(Color::Black);
    screen::set_text_color(Color::Yellow);
    screen::clear();
    println!("Loading the high score ...");
    // Two bytes, if there is a file. A new disk has none: then `load` gives an error, and the high
    // score is 0. `Ok(2)` only if exactly two bytes came.
    let mut two = [0u8; 2];
    let best = match file::load(BEST, &mut two) {
        // The low byte first: [180, 0] is 180.
        Ok(2) => u16::from_le_bytes(two),
        _ => 0,
    };
    println!("High score so far: {best}");

    // Each level: rows of 12 characters. # a wall, * a coin, @ where the player begins.
    let mut score = 0u16;
    for (n, name) in LEVELS.iter().enumerate() {
        // Room for a level: 200 bytes; the levels have 78 and 91.
        let mut level = [0u8; 200];
        // How many bytes came; or what went wrong, as text: no disk, no such file, too big.
        let length = match file::load(name, &mut level) {
            Ok(l) => l,
            Err(e) => {
                println!("{name}: {e}");
                continue;
            }
        };
        // Level 0 at column 1, level 1 at 14, level 2 at 27: 12 places and a space between them.
        let coins = draw(&level[..length], 1 + n as u8 * 13, 4);
        score += coins as u16 * 10;
    }

    screen::move_to(0, 13);
    screen::set_text_color(Color::LightGreen);
    println!("All coins of the 3 levels: {score} points");
    if score > best {
        println!("A new high score: saving ...");
        // Deletes the old file, if there is one, and writes the new one: `to_le_bytes` gives the two
        // bytes, the low one first.
        match file::replace(BEST, &score.to_le_bytes()) {
            Ok(()) => println!("Saved."),
            Err(e) => println!("Not saved: {e}"),
        }
        // Read back from the disk, to be sure.
        let again = match file::load(BEST, &mut two) {
            Ok(2) => u16::from_le_bytes(two),
            _ => 0,
        };
        println!("On the disk now: {again}");
    } else {
        println!("Not more than before.");
    }
    println!();
    println!("Start it again: the high score");
    println!("comes from the disk then.");
    loop {}
}

/// Draws a level from its text at a place of the screen (its top left corner); the number of its coins.
fn draw(text: &[u8], column: u8, row: u8) -> u8 {
    // x, y: the place in the level; coins: how many * so far.
    let (mut x, mut y, mut coins) = (0u8, 0u8, 0u8);
    for &c in text {
        // The end of a row: back to the left, one down.
        if c == b'\n' {
            (x, y) = (0, y + 1);
            continue;
        }
        // The text has the PC's character codes; the screen wants the C64's screen codes.
        let (code, color) = match c {
            // 160: a full square, a reversed space.
            b'#' => (160, Color::Brown),
            b'*' => {
                coins += 1;
                (b'*', Color::Yellow)
            }
            // The screen code of @ is 0.
            b'@' => (0, Color::White),
            _ => (b' ', Color::Black),
        };
        // Only what fits: 12 places wide, and not below the screen's last row.
        if x < 12 && row + y < 25 {
            let place = screen::cell(column + x, row + y);
            mem::ram_write(SCREEN + place, code);
            color_ram::write(place, color);
        }
        x += 1;
    }
    coins
}
