//! Disk I/O: three levels are files on the disk, loaded one after the other, and the high score is
//! saved there and read back.
#![no_std]
#![no_main]

use c64::prelude::*;

c64::main!(start);

/// The levels' names on the disk: Cargo.toml puts the files from levels/ there.
static LEVELS: [&str; 3] = ["level1", "level2", "level3"];
const BEST: &str = "best";
const SCREEN: u16 = 0x0400;

fn start() {
    vic::BORDER.write(Color::Brown);
    vic::BACKGROUND0.write(Color::Black);
    screen::set_text_color(Color::Yellow);
    screen::clear();
    println!("Loading the high score ...");
    // Two bytes, if there is a file. A new disk has none.
    let mut two = [0u8; 2];
    let best = match file::load(BEST, &mut two) {
        Ok(2) => u16::from_le_bytes(two),
        _ => 0,
    };
    println!("High score so far: {best}");

    // Each level: rows of 12 characters. # a wall, * a coin, @ where the player begins.
    let mut score = 0u16;
    for (n, name) in LEVELS.iter().enumerate() {
        let mut level = [0u8; 200];
        let length = match file::load(name, &mut level) {
            Ok(l) => l,
            Err(e) => {
                println!("{name}: {e}");
                continue;
            }
        };
        let coins = draw(&level[..length], 1 + n as u8 * 13, 4);
        score += coins as u16 * 10;
    }

    screen::move_to(0, 13);
    screen::set_text_color(Color::LightGreen);
    println!("All coins of the 3 levels: {score} points");
    if score > best {
        println!("A new high score: saving ...");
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

/// Draws a level from its text at a place of the screen; the number of its coins.
fn draw(text: &[u8], column: u8, row: u8) -> u8 {
    let (mut x, mut y, mut coins) = (0u8, 0u8, 0u8);
    for &c in text {
        if c == b'\n' {
            (x, y) = (0, y + 1);
            continue;
        }
        let (code, color) = match c {
            b'#' => (160, Color::Brown),
            b'*' => {
                coins += 1;
                (b'*', Color::Yellow)
            }
            // The screen code of @ is 0.
            b'@' => (0, Color::White),
            _ => (b' ', Color::Black),
        };
        if x < 12 && row + y < 25 {
            let place = screen::cell(column + x, row + y);
            mem::ram_write(SCREEN + place, code);
            color_ram::write(place, color);
        }
        x += 1;
    }
    coins
}
