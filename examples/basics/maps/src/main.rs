//! A map from the map editor: first one screen of it, then the whole map scrolls by, smoothly, to the
//! right and back.
//!
//! The map is made of tiles (2 x 2 characters), the tiles of characters (8 x 8 dots). The SDK moves the
//! screen by one dot with a register of the VIC and by eight with a second screen. README.md has the
//! drawings.
#![no_std]
#![no_main]

// The IDE writes src/assets.rs from the files in assets/: here world.tiles.ron.
// Open assets/world.tiles.ron to change the characters, tiles and map in the map editor.
mod assets;

// The map named MEADOW in the editor. The file could hold more maps with the same tiles.
use assets::world::MEADOW;

c64::main!(start);

/// How many dots of the map the screen shows across: 38 columns of 8. The VIC hides a column on the
/// left or right, where new characters appear while it scrolls.
const SHOWN: u16 = 38 * 8;

fn start() {
    // The map's characters, colours and the first screen of it; the map's top left corner (0, 0) in the
    // screen's top left corner. `view` is what moves it from now on.
    let mut view = MEADOW.show(0, 0);
    // Two seconds still: scroll_to waits for the next picture, 50 of them in a second.
    for _ in 0..100 {
        view.scroll_to(0, 0);
    }
    // Then to the right and back, one dot per picture. The map is 1600 dots wide (100 tiles of 16 dots);
    // at x = 1600 - 304 = 1296 its right edge is the screen's.
    let end = MEADOW.width() - SHOWN;
    // `x`: the map's dot in the screen's top left corner. `forward`: whether it goes to the right.
    let (mut x, mut forward) = (0u16, true);
    loop {
        if forward {
            x += 1;
            forward = x < end;
        } else {
            x -= 1;
            forward = x == 0;
        }
        // Moves the map and waits for the next picture: this loop runs 50 times a second.
        view.scroll_to(x, 0);
    }
}
